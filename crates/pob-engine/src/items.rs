//! Items tab: parsing the build's items with `pob-items`, snapshotting them as
//! [`CalcItem`]s, and the item slots in `itemsTab.orderedSlots` order.

use std::collections::BTreeMap;
use std::rc::Rc;

use pob_build::sections::{ItemSet as DocItemSet, ItemSetEntry, ItemsSection};
use pob_calc::model::{CalcItem, ItemGrantedSkill, ItemModLists, ItemRequirements, ItemSet, ItemSlot, ItemsTab, RuneChoice, table_ref};
use pob_core::Value;
use pob_items::{Item, ItemContext};

/// `baseSlots` from `Classes/ItemsTab.lua`.
const BASE_SLOTS: [&str; 20] = [
    "Weapon 1", "Weapon 2", "Helmet", "Body Armour", "Gloves", "Boots", "Amulet", "Ring 1", "Ring 2", "Ring 3", "Belt", "Charm 1",
    "Charm 2", "Charm 3", "Flask 1", "Flask 2", "Arm 1", "Arm 2", "Leg 1", "Leg 2",
];
/// `characterRuneSlotList`: slot name and the rune slot type it accepts.
const CHARACTER_RUNE_SLOTS: [(&str, &str); 5] = [
    ("Helmet Rune #1", "helmet"),
    ("Body Armour Rune #1", "body armour"),
    ("Body Armour Rune #2", "body armour"),
    ("Gloves Rune #1", "gloves"),
    ("Boots Rune #1", "boots"),
];
const JEWEL_SOCKET_PARENTS: [&str; 10] = ["Weapon 1", "Weapon 2", "Helmet", "Gloves", "Body Armour", "Boots", "Belt", "Ring 1", "Ring 2", "Ring 3"];

const ALT_VARIANT_LINES: [&str; 5] = [
    "Selected Alt Variant",
    "Selected Alt Variant Two",
    "Selected Alt Variant Three",
    "Selected Alt Variant Four",
    "Selected Alt Variant Five",
];

/// `ItemsTab:Load`: each item parsed from its raw text, with its variant selections,
/// and its mod lists built.
pub fn load_items(ctx: &ItemContext, section: &ItemsSection) -> BTreeMap<i64, Item> {
    let mut items = BTreeMap::new();
    for entry in &section.items {
        let Some(id) = entry.id else { continue };
        let mut item = Item::new(ctx, &entry.raw, None, false);
        item.id = Some(id as i64);
        // Lua presets the XML variants before parsing, so a "Selected ... Variant" line wins.
        if let Some(variant) = entry.variant.filter(|_| !entry.raw.contains("Selected Variant:")) {
            item.variant = Some(variant as i64);
        }
        for (i, alt) in entry.variant_alt.iter().enumerate() {
            let line = format!("{}:", ALT_VARIANT_LINES[i]);
            if let Some(alt) = alt.filter(|_| !entry.raw.contains(&line)) {
                item.has_alt_variant[i] = true;
                item.variant_alt[i] = Some(alt as i64);
            }
        }
        if item.base.is_none() {
            continue;
        }
        if item.jewel_socket_count == 0 {
            let fallback = match item.title.as_deref() {
                Some("Tabula Rasa") => 6,
                Some("Sekhema's Resolve") => 1,
                _ => 0,
            };
            if fallback > 0 {
                item.jewel_socket_count = fallback;
            }
        }
        item.build_mod_list(ctx);
        items.insert(id as i64, item);
    }
    items
}

/// A [`CalcItem`] snapshot of a parsed item, with its mod lists for both bonded states.
pub fn calc_item(ctx: &ItemContext, item: &Item) -> CalcItem {
    let mut item = item.clone();
    let mut calc = CalcItem::new(item.id.unwrap_or(0), item.name.clone(), item.item_type.clone().unwrap_or_default());
    calc.title = item.title.clone();
    calc.base_name = item.base_name.clone();
    calc.base = item.base;
    calc.rarity = item.rarity.clone();
    calc.corrupted = item.corrupted;
    calc.raw = item.raw.clone();
    calc.mod_source = item.mod_source.clone();
    calc.requirements = Some(ItemRequirements {
        str_mod: item.requirements.str_mod,
        dex_mod: item.requirements.dex_mod,
        int_mod: item.requirements.int_mod,
    });
    calc.runes = item.runes.clone();
    calc.item_socket_count = item.item_socket_count;
    calc.socket_count = item.sockets.len();
    calc.jewel_socket_count = item.jewel_socket_count;
    calc.socketed_jewel_effect_modifier = item.socketed_jewel_effect_modifier;
    calc.weapon_data = item.weapon_data.as_ref().map(|w| w.iter().map(|(k, v)| (*k, table_ref(v.clone()))).collect());
    calc.armour_data = item.armour_data.clone();
    calc.flask_data = item.flask_data.clone();
    calc.charm_data = item.charm_data.clone();
    calc.jewel_data = item.jewel_data.clone();
    calc.jewel_radius_index = item.jewel_radius_index.as_ref().and_then(Value::as_num).map(|n| n as usize);
    calc.limit = item.limit;
    calc.class_restriction = item.class_restriction.clone();
    calc.charm_limit = item.charm_limit;
    calc.spirit_value = item.spirit_value;
    calc.granted_skills = item.granted_skills.iter().map(granted_skill).collect();
    calc.buff_mod_list = item.buff_mod_list.iter().cloned().map(Rc::new).collect();
    calc.base_mod_list = item.base_mod_list.iter().cloned().map(Rc::new).collect();
    calc.affix_line_mods = item
        .implicit_mod_lines
        .iter()
        .chain(item.explicit_mod_lines.iter())
        .filter(|line| item.check_mod_line_variant(line))
        .flat_map(|line| line.mod_list.iter().cloned().map(Rc::new))
        .collect();
    let bonded = mod_lists(ctx, &mut item, true);
    let normal = mod_lists(ctx, &mut item, false);
    calc.mod_lists = [normal, bonded];
    calc.view = Some(Rc::new(item));
    calc
}

/// `item.modList` / `item.slotModList` as `GetActiveModListForSlotNum` leaves them.
fn mod_lists(ctx: &ItemContext, item: &mut Item, can_use_bonded: bool) -> ItemModLists {
    item.get_active_mod_list_for_slot_num(ctx, 1, can_use_bonded);
    let to_refs = |list: &Vec<pob_core::Mod>| list.iter().cloned().map(Rc::new).collect::<Vec<_>>();
    ItemModLists {
        mod_list: item.mod_list.as_ref().map(to_refs),
        slot_mod_list: item.slot_mod_list.as_ref().map(|slots| slots.iter().map(to_refs).collect()),
    }
}

fn granted_skill(skill: &pob_items::GrantedSkill) -> ItemGrantedSkill {
    ItemGrantedSkill {
        skill_id: skill.skill_id.as_str().unwrap_or("").to_string(),
        level: skill.level.as_num().unwrap_or(0.0),
        no_supports: skill.no_supports.truthy(),
        no_reservation: skill.no_reservation.unwrap_or(false),
        source: Some(skill.source.clone()),
        triggered: skill.triggered.truthy(),
        trigger_chance: skill.trigger_chance.as_num(),
    }
}

/// The items tab with slots selected from the active item set. Tree jewel sockets come
/// after the equipment slots, in node id order.
pub fn items_tab(section: &ItemsSection, items: BTreeMap<i64, Rc<CalcItem>>, jewels: &BTreeMap<u32, u32>) -> ItemsTab {
    let active = section.active_item_set();
    let selected = |name: &str| -> (i64, bool) {
        let slot = active.and_then(|set| set.slot(name));
        (slot.and_then(|s| s.item_id).map_or(0, |id| id as i64), slot.is_some_and(|s| s.active))
    };
    let mut ordered: Vec<ItemSlot> = Vec::new();
    let mut add = |name: String, weapon_set: Option<u8>, parent: Option<String>| {
        let (sel_item_id, active) = selected(&name);
        let slot_num = slot_num(&name);
        ordered.push(ItemSlot { slot_name: name, slot_num, weapon_set, node_id: None, sel_item_id, active, parent_slot: parent });
    };
    for base in BASE_SLOTS {
        let is_weapon = base.starts_with("Weapon");
        add(base.to_string(), is_weapon.then_some(1), None);
        let swap = format!("{base} Swap");
        if is_weapon {
            add(swap.clone(), Some(2), None);
        }
        if !JEWEL_SOCKET_PARENTS.contains(&base) {
            continue;
        }
        let parents: Vec<(String, Option<u8>)> =
            if is_weapon { vec![(base.to_string(), Some(1)), (swap, Some(2))] } else { vec![(base.to_string(), None)] };
        for (parent, set) in parents {
            for i in 1..=6 {
                add(format!("{parent} Jewel Socket {i}"), set, Some(parent.clone()));
            }
        }
    }
    for (node_id, item_id) in jewels {
        let name = format!("Jewel {node_id}");
        ordered.push(ItemSlot {
            slot_num: slot_num(&name),
            slot_name: name,
            node_id: Some(*node_id),
            sel_item_id: i64::from(*item_id),
            ..Default::default()
        });
    }
    let item_sets = section
        .item_sets
        .iter()
        .map(|(id, set)| {
            let slots = set
                .entries
                .iter()
                .filter_map(|e| match e {
                    ItemSetEntry::Slot(slot) => slot.item_id.map(|id| (slot.name.clone(), id as i64)),
                    ItemSetEntry::SocketUrl(_) => None,
                })
                .collect();
            (*id, ItemSet { use_second_weapon_set: set.use_second_weapon_set, slots })
        })
        .collect();
    ItemsTab {
        items,
        ordered_slots: ordered,
        rune_slots: rune_slots(active),
        item_sets,
        item_set_order: section.item_set_order.clone(),
        use_second_weapon_set: active.is_some_and(|s| s.use_second_weapon_set),
        last_weapon_flag_state: Default::default(),
    }
}

/// The character rune slots with the runes the item set selects (`runeSlot:GetSelValue()`).
fn rune_slots(set: Option<&DocItemSet>) -> Vec<(String, RuneChoice)> {
    let none = || RuneChoice { name: "None".into(), mods: Vec::new() };
    CHARACTER_RUNE_SLOTS
        .iter()
        .map(|(slot, slot_type)| {
            let name = set.and_then(|s| s.rune_slots.iter().find(|(n, _)| n == slot)).map(|(_, rune)| rune.as_str());
            let choice = name.and_then(|name| rune_choice(name, slot_type)).unwrap_or_else(none);
            (slot.to_string(), choice)
        })
        .collect()
}

/// The entry of `runeList[slotType]` named `name`: a rune usable in character slots,
/// for this slot type or any armour.
fn rune_choice(name: &str, slot_type: &str) -> Option<RuneChoice> {
    let runes = pob_data::global().item_mods.get("Runes")?.as_table()?.get(name)?.as_table()?;
    let usable = |entry: &&pob_core::Table| {
        entry.get("canSocketInChakraSlots").is_some_and(Value::truthy) && !entry.get("isSocketBound").is_some_and(Value::truthy)
    };
    let entry = [slot_type, "armour"].iter().filter_map(|key| runes.get(key).and_then(Value::as_table)).find(usable)?;
    let source = format!("Rune:{name}");
    let mods = entry
        .seq
        .iter()
        .filter_map(Value::as_str)
        .filter_map(|line| pob_modparser::parse_mod(line, false).0)
        .flatten()
        .map(|mut m| {
            m.set_source(&source);
            Rc::new(m)
        })
        .collect();
    Some(RuneChoice { name: name.to_string(), mods })
}

/// `tonumber(slotName:match("%d+$") or slotName:match("%d+"))`.
fn slot_num(name: &str) -> Option<usize> {
    let trailing: String = name.chars().rev().take_while(char::is_ascii_digit).collect::<Vec<_>>().into_iter().rev().collect();
    if !trailing.is_empty() {
        return trailing.parse().ok();
    }
    let start = name.find(|c: char| c.is_ascii_digit())?;
    name[start..].chars().take_while(char::is_ascii_digit).collect::<String>().parse().ok()
}
