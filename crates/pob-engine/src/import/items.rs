//! `ImportTab:ImportItem` and `ImportSocketedItems`: an item of the PoE API as PoB's item text,
//! added to the build and equipped.

use std::sync::OnceLock;

use pob_core::{Table, Value};
use pob_core::common::sanitise_text;
use pob_items::{Item, ItemContext, ModLine, ParsedMod, UniqueDb};
use pob_lua_pattern::matches;
use serde_json::Value as Json;

use super::doc_items::{DocItems, RUNE_SLOT_ORDER};
use super::json::{JsonExt, escape_ggg_string, lua_number};

const RARITY: [(i64, &str); 10] = [
    (0, "NORMAL"),
    (1, "MAGIC"),
    (2, "RARE"),
    (3, "UNIQUE"),
    (9, "RELIC"),
    (10, "RELIC"),
    (11, "NORMAL"),
    (12, "MAGIC"),
    (13, "RARE"),
    (14, "UNIQUE"),
];

const SLOTS: [(&str, &str); 17] = [
    ("Weapon", "Weapon 1"),
    ("Offhand", "Weapon 2"),
    ("Weapon2", "Weapon 1 Swap"),
    ("Offhand2", "Weapon 2 Swap"),
    ("Helm", "Helmet"),
    ("BodyArmour", "Body Armour"),
    ("Gloves", "Gloves"),
    ("Boots", "Boots"),
    ("Amulet", "Amulet"),
    ("Ring", "Ring 1"),
    ("Ring2", "Ring 2"),
    ("Ring3", "Ring 3"),
    ("Belt", "Belt"),
    ("IncursionArmLeft", "Arm 2"),
    ("IncursionArmRight", "Arm 1"),
    ("IncursionLegLeft", "Leg 2"),
    ("IncursionLegRight", "Leg 1"),
];

/// The item slot type of each `RUNE_SLOT_ORDER` slot.
const RUNE_SLOT_TYPES: [&str; 5] = ["helmet", "body armour", "body armour", "gloves", "boots"];

const SOCKETABLE_JEWELS: [&str; 4] = ["Diamond", "Emerald", "Ruby", "Sapphire"];

/// Imports items into the build document.
pub struct ItemImporter<'a, 'd> {
    pub items: &'a mut DocItems<'d>,
    /// `latestTree.jewelSlots`: tree socket node ids by inventory position.
    pub jewel_slots: &'a [u32],
    pub ignore_weapon_swap: bool,
}

impl ItemImporter<'_, '_> {
    /// `ImportItem(itemData[, slotName])`. Items that go into no known slot, or whose base
    /// is unknown, are skipped.
    pub fn import_item(&mut self, data: &Json, slot_name: Option<&str>) {
        if slot_name.is_none() && data.str("inventoryId") == Some("Chakra") {
            self.import_character_rune(data);
            return;
        }
        let Some(slot_name) = slot_name.map(str::to_string).or_else(|| self.slot_for(data)) else { return };
        let ctx = item_context();
        let Some(mut item) = new_item(data) else { return };
        if let Some(socketed) = data.get("socketedItems").and_then(Json::as_array) {
            self.import_socketed_items(&mut item, socketed, &slot_name, data.get("sockets"));
        }
        set_requirements(&ctx, &mut item, data);
        add_mod_lines(&ctx, &mut item, data, !is_energy_blade(data));
        // Same-named bases are resolved again from the imported implicits.
        item.base = None;
        item.build_and_parse_raw(&ctx);
        if item.base.is_none() {
            return;
        }
        let id = self.items.add_or_replace(item.raw.clone(), data.str("id"));
        self.items.equip(&slot_name, id);
    }

    /// A character rune (`Chakra`) goes into its rune slot when the slot accepts it.
    fn import_character_rune(&mut self, data: &Json) {
        let x = data.num("x").unwrap_or(0.0) as usize;
        let Some(slot) = RUNE_SLOT_ORDER.get(x) else { return };
        let Some(rune) = data.str("baseType").filter(|r| fits_character_slot(r, RUNE_SLOT_TYPES[x])) else { return };
        self.items.set_rune(slot, rune);
    }

    /// The slot an item goes into by its inventory position.
    fn slot_for(&self, data: &Json) -> Option<String> {
        let inventory = data.str("inventoryId")?;
        let x = data.num("x").unwrap_or(0.0) as usize;
        match inventory {
            "PassiveJewels" => self.jewel_slots.get(x).map(|node| format!("Jewel {node}")),
            "Flask" if x > 1 => Some(format!("Charm {}", x - 1)),
            "Flask" => Some(format!("Flask {}", x + 1)),
            "Weapon2" | "Offhand2" if self.ignore_weapon_swap => None,
            other => SLOTS.iter().find(|(id, _)| *id == other).map(|(_, slot)| slot.to_string()),
        }
    }

    /// `ImportSocketedItems`: socketed jewels go into the item's jewel socket slots (numbered
    /// among the jewel sockets only); anything else is a rune.
    fn import_socketed_items(&mut self, item: &mut Item, socketed: &[Json], slot_name: &str, sockets: Option<&Json>) {
        let sockets = sockets.and_then(Json::as_array);
        for socketed_item in socketed {
            let base_type = socketed_item.str("baseType").unwrap_or_default();
            if !SOCKETABLE_JEWELS.contains(&base_type) {
                item.runes.push(base_type.to_string());
                continue;
            }
            let socket = socketed_item.num("socket").unwrap_or(0.0) as usize;
            let rune_sockets_before =
                sockets.map_or(0, |s| s.iter().take(socket + 1).filter(|s| s.str("type") != Some("jewel")).count());
            let index = socket + 1 - rune_sockets_before;
            self.import_item(socketed_item, Some(&format!("{slot_name} Jewel Socket {index}")));
        }
    }
}

/// The item's name, rarity, base and properties (the first half of `ImportItem`).
fn new_item(data: &Json) -> Option<Item> {
    let mut item = Item::default();
    let frame = data.num("frameType").map(|f| f as i64);
    item.rarity = RARITY.iter().find(|(f, _)| Some(*f) == frame)?.1.to_string();
    let name = data.str("name").unwrap_or_default();
    let type_line = sanitise_text(data.str("typeLine").unwrap_or_default());
    let pob = pob_data::global();
    if !name.is_empty() {
        let title = sanitise_text(name);
        let base_name = type_line.replace("Synthesised ", "");
        item.name = format!("{title}, {base_name}");
        item.title = Some(title);
        item.base = pob.get_item_base(&base_name);
        item.base_name = Some(base_name);
    } else {
        item.name = type_line;
        if is_energy_blade(data) {
            let weapon_types = pob.constant("weaponTypeInfo");
            let one_handed = data.array("properties").iter().any(|p| weapon_types.get(p.str("name").unwrap_or_default()).get("oneHand").truthy());
            item.name = if one_handed { "Energy Blade One Handed" } else { "Energy Blade Two Handed" }.into();
            item.rarity = "NORMAL".into();
        }
        // Lua takes whichever base name `pairs()` finds first; the longest match is the
        // deterministic equivalent (a magic "Sapphire Ring" is not a "Sapphire").
        let found = pob.item_bases_by_name.keys().filter_map(|base| item.name.find(base.as_str()).map(|s| (s, base))).max_by_key(|(_, b)| b.len());
        if let Some((start, base)) = found {
            item.name_prefix = item.name[..start].to_string();
            item.name_suffix = item.name[start + base.len()..].to_string();
            item.base_name = Some(base.clone());
        }
        item.base = item.base_name.as_deref().and_then(|b| pob.get_item_base(b));
    }
    let base = item.base?;
    item.item_type = Some(base.item_type.clone());
    item.unique_id = data.str("id").map(str::to_string);
    item.item_level = data.num("ilvl").filter(|l| *l > 0.0);
    if base.quality.is_some() {
        item.quality = Some(0.0);
    }
    for property in data.array("properties") {
        apply_property(&mut item, property);
    }
    item.mirrored = data.flag("duplicated") || data.flag("mirrored");
    item.corrupted = data.flag("corrupted");
    item.sanctified = data.flag("sanctified");
    item.double_corrupted = data.flag("doubleCorrupted");
    item.fractured = data.flag("fractured");
    item.desecrated = data.flag("desecrated");
    item.mutated = data.flag("mutated");
    let sockets = data.array("sockets");
    item.jewel_socket_count = sockets.iter().filter(|s| s.str("type") == Some("jewel")).count();
    item.item_socket_count = sockets.len() - item.jewel_socket_count;
    item.sockets = (1..=item.item_socket_count).collect();
    Some(item)
}

/// Energy Blades are imported as the plain base, without the mods of the skill granting them.
fn is_energy_blade(data: &Json) -> bool {
    data.str("name").unwrap_or_default().is_empty() && data.str("typeLine").is_some_and(|t| t.contains("Energy Blade"))
}

fn apply_property(item: &mut Item, property: &Json) {
    let name = escape_ggg_string(property.str("name").unwrap_or_default());
    let values = property.array("values");
    let first = values.first().and_then(|v| v.get(0)).map(lua_string).unwrap_or_default();
    match name.as_str() {
        "Quality" => item.quality = matches(&first, "%d+").and_then(|c| c.str(0).parse().ok()),
        "Radius" => item.jewel_radius_label = Some(first.clone()),
        "Limited to" => item.limit = lua_number(&first),
        _ => {}
    }
    let defence = match name.as_str() {
        "Energy Shield" => "EnergyShield",
        "Runic Ward" => "Ward",
        "Armour" => "Armour",
        "Evasion Rating" => "Evasion",
        _ => return,
    };
    let armour = item.armour_data.get_or_insert_with(Table::new);
    for value in values {
        let v = value.get(0).map(lua_string).and_then(|s| lua_number(&s)).unwrap_or(0.0);
        let current = armour.get(defence).and_then(Value::as_num).unwrap_or(0.0);
        armour.set(defence, current + v);
    }
}

/// Level, class and charm slot requirements; socketed gems change the requirements the API
/// reports, so they are only trusted without them. A unique's database level wins.
fn set_requirements(ctx: &ItemContext, item: &mut Item, data: &Json) {
    let has_socketed = !data.array("socketedItems").is_empty();
    if !has_socketed {
        for req in data.array("requirements") {
            let value = req.array("values").first().and_then(|v| v.get(0)).map(lua_string).unwrap_or_default();
            match req.str("name") {
                Some("Level") => item.requirements.level = lua_number(&value),
                Some("Class:") => item.class_restriction = Some(value),
                Some("Charm Slots:") => item.charm_limit = lua_number(&value),
                _ => {}
            }
        }
    }
    if let Some(db_item) = item.get_unique_db_item(ctx) {
        item.requirements.level = db_item.requirements.natural_level.or(db_item.requirements.level);
    }
}

fn add_mod_lines(ctx: &ItemContext, item: &mut Item, data: &Json, with_item_mods: bool) {
    for text in data.array("enchantMods") {
        for line in lines(&lua_string(text)) {
            let mut mod_line = ModLine::new(line);
            mod_line.enchant = true;
            item.enchant_mod_lines.push(mod_line);
        }
    }
    for text in data.array("runeMods") {
        for line in lines(&lua_string(text)) {
            let mut mod_line = ModLine::new(line);
            mod_line.enchant = true;
            mod_line.rune = true;
            item.rune_mod_lines.push(mod_line);
        }
    }
    let item_mods = |key| if with_item_mods { data.array(key) } else { &[] };
    for item_mod in item_mods("implicitMods") {
        let text = item_mod.get("description").unwrap_or(item_mod);
        item.implicit_mod_lines.extend(lines(&lua_string(text)).map(ModLine::new));
    }
    for item_mod in item_mods("explicitMods") {
        let text = item_mod.get("description").unwrap_or(item_mod);
        let flags = item_mod.get("flags").unwrap_or(item_mod);
        for line in lines(&lua_string(text)) {
            let mut mod_line = ModLine::new(line);
            mod_line.fractured = flags.flag("fractured");
            mod_line.crafted = flags.flag("crafted");
            mod_line.mutated = flags.flag("mutated");
            mod_line.desecrated = flags.flag("desecrated");
            item.explicit_mod_lines.push(mod_line);
        }
    }
    for granted in data.array("grantedSkills") {
        let level = granted.array("values").first().and_then(|v| v.get(0)).map(lua_string).unwrap_or_else(|| "unknown".into());
        let line = format!("{}: {level}", granted.str("name").unwrap_or("nil"));
        item.implicit_mod_lines.push(ModLine::new(line));
    }
    // Flavour text can hold mods PoB uses ("{This item can be anointed by Cassia}").
    for text in data.array("flavourText") {
        for line in lines(&lua_string(text)) {
            let line = match (line.find('{'), line.find('}')) {
                (Some(start), Some(end)) if end > start => &line[start + 1..end],
                _ => line,
            };
            if ctx.parse_mod(line).0.is_some() {
                item.explicit_mod_lines.push(ModLine::new(line));
            }
        }
    }
}

/// `text:gmatch("[^\n]+")`.
fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.split('\n').filter(|l| !l.is_empty())
}

/// `tostring` of a JSON scalar as Lua sees it after `dkjson.decode`.
fn lua_string(value: &Json) -> String {
    match value {
        Json::String(s) => s.clone(),
        Json::Number(n) => n.as_f64().map_or_else(|| n.to_string(), pob_core::lua_fmt::num_to_string),
        Json::Bool(b) => b.to_string(),
        _ => String::new(),
    }
}

/// Whether a character rune slot of `slot_type` lists the rune (`ItemsTab` `runeList`).
fn fits_character_slot(name: &str, slot_type: &str) -> bool {
    let runes = pob_data::global().item_mods.get("Runes").and_then(Value::as_table);
    let Some(by_slot) = runes.and_then(|r| r.get(name)).and_then(Value::as_table) else { return false };
    by_slot.map.iter().any(|(slot, rune)| {
        let flag = |key: &str| rune.as_table().and_then(|r| r.get(key)).is_some_and(Value::truthy);
        (slot == slot_type || slot == "armour") && flag("canSocketInChakraSlots") && !flag("isSocketBound")
    })
}

/// The item context of the import: the item line parser and the unique database, loaded on
/// first use.
pub fn item_context() -> ItemContext<'static> {
    static UNIQUES: OnceLock<UniqueDb> = OnceLock::new();
    let uniques = UNIQUES.get_or_init(|| UniqueDb::load(&ItemContext::new(&parse_line)));
    ItemContext::new(&parse_line).with_unique_db(uniques)
}

fn parse_line(line: &str) -> ParsedMod {
    crate::parse_item_line(line)
}
