//! The item slots of `ItemsTab` (`orderedSlots`, labels, visibility) and
//! `IsItemValidForSlot`.

use std::collections::BTreeMap;

use pob_build::sections::{ItemSet, ItemsSection};
use pob_calc::setup::WeaponFlagState;
use pob_items::{Item, ItemContext};
use pob_tree::{NodeId, NodeType, PassiveSpec, TreeNode};

/// `baseSlots`.
pub const BASE_SLOTS: [&str; 20] = [
    "Weapon 1", "Weapon 2", "Helmet", "Body Armour", "Gloves", "Boots", "Amulet", "Ring 1", "Ring 2", "Ring 3", "Belt", "Charm 1",
    "Charm 2", "Charm 3", "Flask 1", "Flask 2", "Arm 1", "Arm 2", "Leg 1", "Leg 2",
];
const JEWEL_SOCKET_PARENTS: [&str; 10] = ["Weapon 1", "Weapon 2", "Helmet", "Gloves", "Body Armour", "Boots", "Belt", "Ring 1", "Ring 2", "Ring 3"];
/// `characterRuneSlotList`: slot name, rune slot type, label.
pub const RUNE_SLOTS: [(&str, &str, &str); 5] = [
    ("Helmet Rune #1", "helmet", "Helmet Rune 1"),
    ("Body Armour Rune #1", "body armour", "Body Rune 1"),
    ("Body Armour Rune #2", "body armour", "Body Rune 2"),
    ("Gloves Rune #1", "gloves", "Gloves Rune 1"),
    ("Boots Rune #1", "boots", "Boots Rune 1"),
];

/// An `ItemSlotControl` of the equipment list.
#[derive(Clone, Debug, PartialEq)]
pub struct SlotDef {
    pub name: String,
    pub label: String,
    pub weapon_set: Option<u8>,
    /// The item slot a jewel socket belongs to.
    pub parent: Option<String>,
    /// Tree jewel sockets.
    pub node_id: Option<NodeId>,
    pub slot_num: Option<usize>,
}

impl SlotDef {
    fn new(name: String, label: Option<String>, weapon_set: Option<u8>, parent: Option<String>, node_id: Option<NodeId>) -> Self {
        let slot_num = slot_num(&name);
        Self { label: label.unwrap_or_else(|| name.clone()), name, weapon_set, parent, node_id, slot_num }
    }

    pub fn is_flask_or_charm(&self) -> bool {
        self.name.contains("Flask") || self.name.contains("Charm")
    }
}

/// The equipment slots in `orderedSlots` order, without the tree sockets.
pub fn equipment_slots() -> Vec<SlotDef> {
    let mut out = Vec::new();
    for base in BASE_SLOTS {
        let is_weapon = base.starts_with("Weapon");
        let set = is_weapon.then_some(1);
        out.push(SlotDef::new(base.into(), None, set, None, None));
        let swap = format!("{base} Swap");
        if is_weapon {
            out.push(SlotDef::new(swap.clone(), Some(base.into()), Some(2), None, None));
        }
        if !JEWEL_SOCKET_PARENTS.contains(&base) {
            continue;
        }
        let parents: Vec<(String, Option<u8>)> = if is_weapon { vec![(base.into(), set), (swap, Some(2))] } else { vec![(base.into(), None)] };
        for (parent, weapon_set) in parents {
            for i in 1..=6 {
                out.push(SlotDef::new(format!("{parent} Jewel Socket {i}"), Some(format!("Jewel #{i}")), weapon_set, Some(parent.clone()), None));
            }
        }
    }
    out
}

/// Tree jewel sockets (`Socket` nodes and nodes that contain one), by node id.
pub fn tree_socket_slots(spec: &PassiveSpec) -> Vec<SlotDef> {
    spec.tree
        .nodes
        .values()
        .filter(|n| n.node_type == NodeType::Socket || n.contain_jewel_socket)
        .map(|n| SlotDef::new(format!("Jewel {}", n.id), Some("Socket".into()), None, None, Some(n.id)))
        .collect()
}

/// `tonumber(slotName:match("%d+$") or slotName:match("%d+"))`.
pub fn slot_num(name: &str) -> Option<usize> {
    let trailing: String = name.chars().rev().take_while(char::is_ascii_digit).collect::<Vec<_>>().into_iter().rev().collect();
    if !trailing.is_empty() {
        return trailing.parse().ok();
    }
    let start = name.find(|c: char| c.is_ascii_digit())?;
    name[start..].chars().take_while(char::is_ascii_digit).collect::<String>().parse().ok()
}

/// The keystone flags weapon 2 validity reads. Without a calculation Lua assumes all of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeaponFlags {
    pub giants_blood: bool,
    pub instruments_of_power: bool,
    pub lord_of_the_wilds: bool,
    pub arcane_archery: bool,
}

impl Default for WeaponFlags {
    fn default() -> Self {
        Self { giants_blood: true, instruments_of_power: true, lord_of_the_wilds: true, arcane_archery: true }
    }
}

impl From<WeaponFlagState> for WeaponFlags {
    fn from(state: WeaponFlagState) -> Self {
        Self {
            giants_blood: state.giants_blood,
            instruments_of_power: state.instruments_of_power,
            lord_of_the_wilds: state.lord_of_the_wilds,
            arcane_archery: state.arcane_archery,
        }
    }
}

/// The item selected in a slot of a set, 0 when empty.
pub fn set_slot_item(set: &ItemSet, name: &str) -> i64 {
    set.slot(name).and_then(|s| s.item_id).map_or(0, |id| id as i64)
}

/// What `IsItemValidForSlot` reads besides the item.
pub struct SlotCheck<'a> {
    pub items: &'a BTreeMap<i64, Item>,
    pub set: &'a ItemSet,
    pub flags: WeaponFlags,
    pub spec: Option<&'a PassiveSpec>,
}

/// `IsItemValidForSlot`.
pub fn is_item_valid_for_slot(item: &Item, slot_name: &str, check: &SlotCheck) -> bool {
    let Some(base) = item.base else { return false };
    let item_type = item.item_type.as_deref().unwrap_or("");
    let (slot_type, slot_id) = split_slot_name(slot_name);
    if slot_type == "Jewel" {
        let node = slot_id.and_then(|id| tree_node(check.spec, id));
        return node.is_some_and(|node| jewel_fits_socket(item, &node));
    }
    let sub_type = base.sub_type.as_deref();
    if item_type == "Flask" && slot_type == "Flask" {
        let base_name = item.base_name.as_deref().unwrap_or("");
        return (base_name.contains("Life Flask") && slot_name.contains("Flask 1")) || (base_name.contains("Mana Flask") && slot_name.contains("Flask 2"));
    }
    if (sub_type == Some("Transcendent Arm") && slot_type == "Arm") || (sub_type == Some("Transcendent Leg") && slot_type == "Leg") || item_type == slot_type {
        return true;
    }
    if item_type == "Jewel" && slot_name.contains("Jewel Socket") && item.rarity != "UNIQUE" {
        let parent = parent_slot_name(slot_name);
        let Some(parent_item) = check.items.get(&set_slot_item(check.set, &parent)) else { return false };
        let base_name = item.base_name.as_deref().unwrap_or("");
        return parent_item.can_socket_jewel_base.as_ref().is_none_or(|bases| bases.get(base_name).copied().unwrap_or(false));
    }
    if matches!(slot_name, "Weapon 1" | "Weapon 1 Swap" | "Weapon") {
        return base.tags.contains("onehand") || base.tags.contains("twohand");
    }
    if matches!(slot_name, "Weapon 2" | "Weapon 2 Swap") {
        return valid_off_hand(item, slot_name, check);
    }
    false
}

fn valid_off_hand(item: &Item, slot_name: &str, check: &SlotCheck) -> bool {
    let base = item.base.expect("checked by the caller");
    let item_type = item.item_type.as_deref().unwrap_or("");
    let main_slot = if slot_name == "Weapon 2" { "Weapon 1" } else { "Weapon 1 Swap" };
    let main_base = check.items.get(&set_slot_item(check.set, main_slot)).and_then(|i| i.base);
    let flags = check.flags;
    let is_unique = item.is_unique_or_relic();
    let has = |tag: &str| base.tags.contains(tag);
    let shield_like = || matches!(item_type, "Shield" | "Focus" | "Sceptre");
    let Some(main) = main_base else {
        return shield_like() || (has("one_hand_weapon") && item_type != "Spear") || (flags.giants_blood && (has("axe") || has("mace") || has("sword")));
    };
    let main_has = |tag: &str| main.tags.contains(tag);
    if main.item_type == "Bow" {
        return item_type == "Quiver" || (flags.arcane_archery && item_type == "Wand");
    }
    if main.item_type == "Talisman" && flags.lord_of_the_wilds {
        return item_type == "Sceptre" && !is_unique;
    }
    if main.item_type == "Staff" && flags.instruments_of_power {
        return item_type == "Focus";
    }
    if main_has("onehand") || (flags.giants_blood && (main_has("axe") || main_has("mace") || main_has("sword"))) {
        return shield_like()
            || (has("one_hand_weapon") && main.item_type != "Wand" && main.item_type != "Sceptre" && item_type != "Spear")
            || (flags.giants_blood && (has("axe") || has("mace") || has("sword")));
    }
    false
}

fn jewel_fits_socket(item: &Item, node: &TreeNode) -> bool {
    if item.item_type.as_deref() != Some("Jewel") {
        return false;
    }
    let sub_type = item.base.and_then(|b| b.sub_type.as_deref());
    if node.sinister && item.is_unique_or_relic() {
        return false;
    }
    if node.contain_jewel_socket {
        return !item.is_unique_or_relic() && sub_type.is_none();
    }
    if node.charm_socket || sub_type == Some("Charm") {
        return node.charm_socket && sub_type == Some("Charm");
    }
    true
}

fn tree_node(spec: Option<&PassiveSpec>, id: NodeId) -> Option<std::sync::Arc<TreeNode>> {
    let spec = spec?;
    spec.tree.nodes.get(&id).cloned().or_else(|| spec.nodes.get(&id).map(|n| n.base.clone()))
}

/// `ValidateWeaponSlots`: empties the off-hand slot of the active set's current weapon set
/// when its item no longer fits there with these flags. Returns whether it did.
pub fn validate_weapon_slots(doc: &mut ItemsSection, flags: WeaponFlagState) -> bool {
    let Some(set) = doc.active_item_set() else { return false };
    let (main_slot, off_slot) = if set.use_second_weapon_set { ("Weapon 1 Swap", "Weapon 2 Swap") } else { ("Weapon 1", "Weapon 2") };
    let off_id = set_slot_item(set, off_slot);
    if off_id == 0 {
        return false;
    }
    let mut ctx = ItemContext::new(&super::db::parse_line);
    ctx.unique_db = super::db::item_dbs().map(|d| &d.uniques);
    let items: BTreeMap<i64, Item> = [off_id, set_slot_item(set, main_slot)]
        .into_iter()
        .filter_map(|id| doc.items.iter().find(|e| e.id == Some(id as f64)).map(|e| (id, Item::new(&ctx, &e.raw, None, false))))
        .collect();
    let check = SlotCheck { items: &items, set, flags: flags.into(), spec: None };
    if items.get(&off_id).is_some_and(|item| is_item_valid_for_slot(item, off_slot, &check)) {
        return false;
    }
    super::model::set_selection(doc, off_slot, 0);
    true
}

/// `slotName:match("^([%a ]+) (%d+)$")`, falling back to the whole name.
fn split_slot_name(name: &str) -> (&str, Option<NodeId>) {
    if let Some((head, tail)) = name.rsplit_once(' ')
        && !tail.is_empty()
        && tail.bytes().all(|b| b.is_ascii_digit())
        && !head.is_empty()
        && head.bytes().all(|b| b.is_ascii_alphabetic() || b == b' ')
    {
        return (head, tail.parse().ok());
    }
    (name, None)
}

/// "Ring 1 Jewel Socket 2" -> "Ring 1".
pub fn parent_slot_name(slot_name: &str) -> String {
    match slot_name.find(" Jewel Socket ") {
        Some(i) => slot_name[..i].to_string(),
        None => slot_name.to_string(),
    }
}
