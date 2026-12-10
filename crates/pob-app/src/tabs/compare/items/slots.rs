//! The slots the Items view compares (`DrawItems` slot list, `GetItemJewelComparisonSlots`,
//! `GetJewelComparisonSlots`), parsed copies of their items, and copying an item into the
//! open build (`CopyCompareItemToPrimary`).

use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

use pob_build::sections::{ItemEntry, ItemsSection};
use pob_calc::model::{ItemRef, Override};
use pob_items::Item;
use pob_tree::{NodeId, NodeType, PassiveSpec};

use crate::build::state::BuildState;
use crate::tabs::import::character::doc_items::DocItems;
use crate::tabs::import::character::item_context;
use crate::tabs::tree::power::add_nodes;

const BASE_SLOTS: [&str; 17] = [
    "Weapon 1", "Weapon 2", "Weapon 1 Swap", "Weapon 2 Swap", "Helmet", "Body Armour", "Gloves", "Boots", "Amulet", "Ring 1", "Ring 2", "Belt",
    "Flask 1", "Flask 2", "Charm 1", "Charm 2", "Charm 3",
];
const CACHE_LIMIT: usize = 512;

/// One row of the comparison: a slot of each build.
#[derive(Clone)]
pub struct SlotRow {
    pub label: String,
    /// The compared build's slot the Copy button takes the item from.
    pub copy_slot: String,
    /// The open build's slot the Equip button puts it in.
    pub equip_slot: String,
    pub primary: Option<ItemRef>,
    pub compare: Option<ItemRef>,
    /// The open build lacks the slot, so the item can only be copied.
    pub slot_missing: bool,
    /// Tree sockets: whether each build's tree allocates the socket.
    pub primary_allocated: bool,
    pub compare_allocated: bool,
}

/// The equipment rows (item jewel sockets after their parent) and the tree jewel rows.
pub struct SlotRows {
    pub equipment: Vec<SlotRow>,
    pub jewels: Vec<SlotRow>,
}

pub fn slot_rows(primary: &BuildState, compare: &BuildState) -> SlotRows {
    let primary_ring3 = has_ring3(primary);
    let item_jewels = item_jewel_rows(primary, compare);
    let mut equipment = Vec::new();
    for name in base_slots(primary_ring3 || has_ring3(compare)) {
        equipment.push(SlotRow {
            label: name.to_string(),
            copy_slot: name.to_string(),
            equip_slot: name.to_string(),
            primary: primary.calc.items_tab.slot_item(name),
            compare: compare.calc.items_tab.slot_item(name),
            slot_missing: name == "Ring 3" && !primary_ring3,
            primary_allocated: true,
            compare_allocated: true,
        });
        equipment.extend(item_jewels.iter().filter(|(parent, _)| parent == name).map(|(_, row)| row.clone()));
    }
    SlotRows { equipment, jewels: tree_jewel_rows(primary, compare) }
}

/// The ring slot is only there with `AdditionalRingSlot`.
pub fn has_ring3(build: &BuildState) -> bool {
    build.env.as_ref().is_some_and(|env| env.mod_db.flag(None, &["AdditionalRingSlot"]))
}

/// `DrawItems`' slot list; Ring 3 goes after Ring 2.
pub fn base_slots(ring3: bool) -> Vec<&'static str> {
    let mut slots = BASE_SLOTS.to_vec();
    if ring3 {
        slots.insert(11, "Ring 3");
    }
    slots
}

/// `GetItemJewelComparisonSlots`: the jewel sockets of equipped items shown in either build,
/// keyed by their parent slot.
fn item_jewel_rows(primary: &BuildState, compare: &BuildState) -> Vec<(String, SlotRow)> {
    let tab = &primary.calc.items_tab;
    let mut rows = Vec::new();
    for slot in &tab.ordered_slots {
        let Some(parent) = &slot.parent_slot else { continue };
        let primary_shown = item_jewel_shown(primary, &slot.slot_name, parent);
        let compare_shown = item_jewel_shown(compare, &slot.slot_name, parent);
        if !primary_shown && !compare_shown {
            continue;
        }
        let index = slot.slot_name.rsplit(' ').next().unwrap_or("1");
        rows.push((
            parent.clone(),
            SlotRow {
                label: format!("Jewel #{index}"),
                copy_slot: slot.slot_name.clone(),
                equip_slot: slot.slot_name.clone(),
                primary: primary_shown.then(|| tab.slot_item(&slot.slot_name)).flatten(),
                compare: compare_shown.then(|| compare.calc.items_tab.slot_item(&slot.slot_name)).flatten(),
                slot_missing: !primary_shown,
                primary_allocated: true,
                compare_allocated: true,
            },
        ));
    }
    rows
}

/// An item jewel socket is shown when the parent item has that many sockets and the parent
/// slot belongs to the active weapon set.
fn item_jewel_shown(build: &BuildState, slot_name: &str, parent: &str) -> bool {
    let tab = &build.calc.items_tab;
    let index: usize = slot_name.rsplit(' ').next().and_then(|n| n.parse().ok()).unwrap_or(1);
    let sockets = tab.slot_item(parent).map_or(0, |item| item.jewel_socket_count);
    let weapon_set_shown = !parent.starts_with("Weapon") || parent.ends_with("Swap") == tab.use_second_weapon_set;
    index <= sockets && weapon_set_shown
}

/// `GetJewelComparisonSlots`: every tree socket holding a jewel in either build, by node id.
fn tree_jewel_rows(primary: &BuildState, compare: &BuildState) -> Vec<SlotRow> {
    let (p_spec, c_spec) = (primary.spec(), compare.spec());
    let nodes: BTreeSet<NodeId> = p_spec.jewels.iter().chain(&c_spec.jewels).filter(|(_, item)| **item > 0).map(|(node, _)| *node).collect();
    let item = |build: &BuildState, spec: &PassiveSpec, node: NodeId| spec.jewels.get(&node).and_then(|id| build.calc.items_tab.item(i64::from(*id)));
    nodes
        .into_iter()
        .filter_map(|node| {
            let (p_item, c_item) = (item(primary, &p_spec, node), item(compare, &c_spec, node));
            if p_item.is_none() && c_item.is_none() {
                return None;
            }
            let slot = format!("Jewel {node}");
            Some(SlotRow {
                label: socket_label(&p_spec, node).or_else(|| socket_label(&c_spec, node)).unwrap_or_else(|| slot.clone()),
                copy_slot: slot.clone(),
                equip_slot: slot,
                primary: p_item,
                compare: c_item,
                slot_missing: false,
                primary_allocated: p_spec.alloc_nodes.contains(&node),
                compare_allocated: c_spec.alloc_nodes.contains(&node),
            })
        })
        .collect()
}

/// The Items tab's socket label: "Socket #n" by node id among the allocated sockets.
pub(in crate::tabs::compare) fn socket_label(spec: &PassiveSpec, node: NodeId) -> Option<String> {
    let is_socket = |id: &NodeId| spec.tree.nodes.get(id).is_some_and(|n| n.node_type == NodeType::Socket || n.contain_jewel_socket);
    if !is_socket(&node) {
        return None;
    }
    let index = spec.alloc_nodes.iter().filter(|id| is_socket(id)).position(|id| *id == node);
    Some(index.map_or_else(|| "Socket".into(), |i| format!("Socket #{}", i + 1)))
}

/// `CopyCompareItemToPrimary`: adds the compared build's item in `slot_name` to the open
/// build, equipping it in the same slot when `and_use`.
pub fn copy_item_to_primary(primary: &mut BuildState, compare: &BuildState, items: &mut ItemCache, slot_name: &str, and_use: bool) {
    let Some(source) = compare.calc.items_tab.slot_item(slot_name) else { return };
    let Some(parsed) = items.get(&compare.doc.items, source.id) else { return };
    let ctx = item_context();
    let mut item = (*parsed).clone();
    item.normalise_quality(&ctx);
    item.build_and_parse_raw(&ctx);
    primary.sync_spec_to_doc();
    let calc = primary.calc.clone();
    {
        let mut spec = calc.spec.borrow_mut();
        let mut doc_items = DocItems { doc: &mut primary.doc, tree_jewels: &mut spec.jewels };
        let id = doc_items.add_or_replace(item.raw.clone(), None);
        if and_use {
            doc_items.equip(slot_name, id);
        }
    }
    primary.sync_spec_to_doc();
    primary.unsaved = true;
    primary.reload();
}

/// The calculation override of equipping the item in the open build's slot, allocating a
/// tree socket the open build has not.
pub fn equip_override(primary: &BuildState, slot_name: &str, item: &Item) -> Override {
    let ctx = item_context();
    let mut fresh = item.clone();
    fresh.normalise_quality(&ctx);
    fresh.build_mod_list(&ctx);
    let rep_item: ItemRef = Rc::new(pob_engine::items::calc_item(&ctx, &fresh));
    let spec = primary.spec();
    let socket = slot_name.strip_prefix("Jewel ").and_then(|n| n.parse::<NodeId>().ok()).filter(|n| !spec.alloc_nodes.contains(n));
    let base = socket.map_or_else(Override::default, |node| add_nodes(&spec, &[node]));
    Override { rep_slot_name: Some(slot_name.to_string()), rep_item: Some(rep_item), ..base }
}

/// Parsed copies of the builds' items (`pob_items::Item`), for their mod lines and
/// properties; keyed by the stored text and variant selections.
#[derive(Default)]
pub struct ItemCache {
    items: HashMap<String, Option<Rc<Item>>>,
}

impl ItemCache {
    pub fn get(&mut self, doc: &ItemsSection, id: i64) -> Option<Rc<Item>> {
        let entry = doc.items.iter().find(|e| e.id == Some(id as f64))?;
        let key = format!("{:?}|{:?}|{}", entry.variant, entry.variant_alt, entry.raw);
        if self.items.len() > CACHE_LIMIT {
            self.items.clear();
        }
        self.items.entry(key).or_insert_with(|| parse(entry, id)).clone()
    }
}

/// The item as `ItemsTab:Load` reads it, variant selections included.
fn parse(entry: &ItemEntry, id: i64) -> Option<Rc<Item>> {
    let section = ItemsSection { items: vec![entry.clone()], ..Default::default() };
    pob_engine::items::load_items(&item_context(), &section).remove(&id).map(Rc::new)
}

#[cfg(test)]
mod tests {
    use pob_build::BuildDocument;
    use pob_build::sections::{ItemSetEntry, ItemSlot};

    use super::*;

    const RING: &str = "Rarity: RARE\nGrim Loop\nEmerald Ring\n--\n+40 to maximum Life";

    fn build(items: &[(&str, &str)]) -> BuildState {
        let mut doc = BuildDocument::new();
        for (i, (slot, raw)) in items.iter().enumerate() {
            let id = (i + 1) as f64;
            doc.items.items.push(ItemEntry { id: Some(id), raw: raw.to_string(), ..Default::default() });
            let set = doc.items.item_sets.get_mut(&1).unwrap();
            set.entries.push(ItemSetEntry::Slot(ItemSlot { name: slot.to_string(), item_id: Some(id), ..Default::default() }));
        }
        BuildState::from_doc(doc, None, "test".into(), String::new()).unwrap()
    }

    /// `TestCompareItemJewels_spec`: "lists jewels socketed in items".
    #[test]
    fn lists_jewels_socketed_in_items() {
        const BODY: &str = "Rarity: Rare\nSix Socket Body\nGarment\nSockets: J J";
        const JEWEL: &str = "Rarity: Rare\nSocketed Gleam\nSapphire\n+10 to Intelligence";
        let compare = build(&[("Body Armour", BODY), ("Body Armour Jewel Socket 1", JEWEL)]);
        let primary = build(&[("Body Armour", BODY), ("Body Armour Jewel Socket 1", JEWEL)]);
        let rows = slot_rows(&primary, &compare);
        let labels: Vec<&str> = rows.equipment.iter().map(|r| r.label.as_str()).collect();
        let at = |label: &str| labels.iter().position(|l| *l == label);
        assert_eq!(row(&rows, "Body Armour").compare.as_ref().map(|i| i.name.as_str()), Some("Six Socket Body, Garment"));
        let jewel = &rows.equipment[at("Jewel #1").expect("a row for the first item socket")];
        assert_eq!(jewel.compare.as_ref().map(|i| i.name.as_str()), Some("Socketed Gleam, Sapphire"));
        assert!(!jewel.slot_missing);
        assert!(at("Body Armour") < at("Jewel #1") && at("Jewel #1") < at("Gloves"), "item sockets follow their parent: {labels:?}");
        assert!(at("Jewel #2").is_some());
        assert!(at("Jewel #3").is_none());

        let primary = build(&[("Body Armour Jewel Socket 1", JEWEL)]);
        let rows = slot_rows(&primary, &compare);
        let jewel = rows.equipment.iter().find(|r| r.label == "Jewel #1").expect("the compared build's socket stays");
        assert_eq!(jewel.compare.as_ref().map(|i| i.name.as_str()), Some("Socketed Gleam, Sapphire"));
        assert!(jewel.slot_missing, "the open build lacks the parent item: Missing slot");
    }

    fn row<'a>(rows: &'a SlotRows, slot: &str) -> &'a SlotRow {
        rows.equipment.iter().find(|r| r.equip_slot == slot).unwrap()
    }

    #[test]
    fn rows_pair_slots_and_copy_equips_into_the_open_build() {
        let mut primary = build(&[]);
        let compare = build(&[("Ring 1", RING)]);
        let rows = slot_rows(&primary, &compare);
        assert!(rows.equipment.iter().all(|r| r.equip_slot != "Ring 3"), "no third ring slot without the flag");
        let ring = row(&rows, "Ring 1");
        assert!(ring.primary.is_none());
        assert_eq!(ring.compare.as_ref().map(|i| i.name.as_str()), Some("Grim Loop, Emerald Ring"));
        assert!(rows.jewels.is_empty());

        let mut cache = ItemCache::default();
        let parsed = cache.get(&compare.doc.items, 1).expect("parsed ring");
        let life = |t: &pob_core::Table| t.get("Life").and_then(pob_core::Value::as_num).unwrap_or(0.0);
        let base = primary.compare_base().expect("base output");
        let equipped = primary.compare(&equip_override(&primary, "Ring 1", &parsed)).expect("override output");
        assert!(life(&equipped) > life(&base), "the ring adds life");

        copy_item_to_primary(&mut primary, &compare, &mut cache, "Ring 2", false);
        assert!(primary.doc.items.items.is_empty(), "nothing in the compared build's Ring 2");
        copy_item_to_primary(&mut primary, &compare, &mut cache, "Ring 1", false);
        assert_eq!(primary.doc.items.items.len(), 1);
        assert!(primary.calc.items_tab.slot_item("Ring 1").is_none(), "Copy does not equip");
        copy_item_to_primary(&mut primary, &compare, &mut cache, "Ring 1", true);
        assert_eq!(primary.doc.items.items.len(), 2);
        let equipped = primary.calc.items_tab.slot_item("Ring 1").expect("equipped");
        assert_eq!(equipped.id, 2);
        assert_eq!(row(&slot_rows(&primary, &compare), "Ring 1").primary.as_ref().map(|i| i.id), Some(2));
    }
}
