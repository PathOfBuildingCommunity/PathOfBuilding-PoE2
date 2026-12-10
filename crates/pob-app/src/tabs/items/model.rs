//! The build's items as the tab edits them: parsed items kept in step with the document's
//! `<Items>` section, which stays the source of truth. Every edit writes the document the
//! way `ItemsTab:Save` does.

use std::collections::BTreeMap;

use pob_build::sections::{ItemEntry, ItemSet, ItemsSection};
use pob_items::{Item, ItemContext};
use pob_tree::PassiveSpec;

use super::slots::{SlotCheck, SlotDef, WeaponFlags, equipment_slots, is_item_valid_for_slot, set_slot_item, slot_num, tree_socket_slots};

/// Calculation results the slot list depends on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EnvFlags {
    pub weapon: WeaponFlags,
    pub additional_ring_slot: bool,
    pub socket_runes_on_character: bool,
}

/// A slot as the list shows it this frame.
#[derive(Clone, Debug, PartialEq)]
pub struct SlotView {
    pub def: SlotDef,
    pub sel_item_id: i64,
    /// Jewel sockets past the parent item's socket count and unallocated tree sockets.
    pub inactive: bool,
    pub shown: bool,
    pub active: bool,
}

pub struct Model {
    /// Parsed items by id, in no particular order; the document holds the order.
    pub items: BTreeMap<i64, Item>,
    equipment: Vec<SlotDef>,
}

impl Model {
    /// `ItemsTab:Load`: parses every item of the section.
    pub fn load(ctx: &ItemContext, section: &ItemsSection) -> Self {
        Self { items: pob_engine::items::load_items(ctx, section), equipment: equipment_slots() }
    }

    /// Item ids in display order (`itemOrderList`).
    pub fn order(&self, doc: &ItemsSection) -> Vec<i64> {
        doc.items.iter().filter_map(|e| e.id.map(|id| id as i64)).filter(|id| self.items.contains_key(id)).collect()
    }

    pub fn check<'a>(&'a self, set: &'a ItemSet, flags: &EnvFlags, spec: Option<&'a PassiveSpec>) -> SlotCheck<'a> {
        SlotCheck { items: &self.items, set, flags: flags.weapon, spec }
    }

    /// `ItemSlotControl.items`: the items that fit the slot, in list order.
    pub fn slot_options(&self, doc: &ItemsSection, flags: &EnvFlags, spec: Option<&PassiveSpec>, slot: &str) -> Vec<(i64, &Item)> {
        let Some(set) = doc.active_item_set() else { return Vec::new() };
        let check = self.check(set, flags, spec);
        self.order(doc)
            .into_iter()
            .filter_map(|id| self.items.get(&id).map(|item| (id, item)))
            .filter(|(_, item)| is_item_valid_for_slot(item, slot, &check))
            .collect()
    }

    /// Every slot with its selection and visibility, equipment first, then the tree sockets.
    pub fn slot_views(&self, doc: &ItemsSection, flags: &EnvFlags, spec: Option<&PassiveSpec>) -> Vec<SlotView> {
        let Some(set) = doc.active_item_set() else { return Vec::new() };
        let mut views: Vec<SlotView> = Vec::new();
        for def in &self.equipment {
            let sel = set_slot_item(set, &def.name);
            let active = set.slot(&def.name).is_some_and(|s| s.active);
            let (inactive, parent_shown) = match &def.parent {
                Some(parent) => {
                    let count = self.items.get(&set_slot_item(set, parent)).map_or(0, |i| i.jewel_socket_count);
                    let index = slot_num(&def.name).unwrap_or(1);
                    let parent_shown = views.iter().find(|v| &v.def.name == parent).is_some_and(|v| v.shown);
                    (index > count, parent_shown)
                }
                None => (false, true),
            };
            let shown = !inactive && parent_shown && base_slot_shown(&def.name, set.use_second_weapon_set, flags);
            views.push(SlotView { def: def.clone(), sel_item_id: sel, inactive, shown, active });
        }
        let Some(spec) = spec else { return views };
        let mut index = 0;
        for mut def in tree_socket_slots(spec) {
            let node_id = def.node_id.expect("tree sockets have a node");
            let alloc = spec.alloc_nodes.contains(&node_id);
            if alloc {
                index += 1;
                def.label = format!("Socket #{index}");
            }
            let sel = spec.jewels.get(&node_id).map_or(0, |id| i64::from(*id));
            views.push(SlotView { def, sel_item_id: sel, inactive: !alloc, shown: alloc, active: false });
        }
        views
    }

    /// `AddItem`: gives the item the first free id, adds it to the list (at `index` when
    /// given) and, when `auto_equip` holds the slots, equips it in the first empty slot that
    /// takes it.
    pub fn add_item(&mut self, doc: &mut ItemsSection, ctx: &ItemContext, mut item: Item, index: Option<usize>, auto_equip: Option<(&EnvFlags, Option<&PassiveSpec>)>) -> i64 {
        let mut id = 1;
        while self.items.contains_key(&id) || doc.items.iter().any(|e| e.id == Some(id as f64)) {
            id += 1;
        }
        item.id = Some(id);
        let entry = item_entry(ctx, &mut item);
        match index {
            Some(i) if i <= doc.items.len() => doc.items.insert(i, entry),
            _ => doc.items.push(entry),
        }
        self.items.insert(id, item);
        if let Some((flags, spec)) = auto_equip {
            let target = self.slot_views(doc, flags, spec).into_iter().find(|v| {
                let set = doc.active_item_set().expect("an active set");
                v.def.node_id.is_none() && v.sel_item_id == 0 && v.shown && is_item_valid_for_slot(&self.items[&id], &v.def.name, &self.check(set, flags, spec))
            });
            if let Some(view) = target {
                set_selection(doc, &view.def.name, id);
            }
        }
        id
    }

    /// `AddItem` for an item that keeps its id: replaces the stored item.
    pub fn replace_item(&mut self, doc: &mut ItemsSection, ctx: &ItemContext, id: i64, mut item: Item) {
        item.id = Some(id);
        let entry = item_entry(ctx, &mut item);
        match doc.items.iter_mut().find(|e| e.id == Some(id as f64)) {
            Some(slot) => *slot = entry,
            None => doc.items.push(entry),
        }
        self.items.insert(id, item);
    }

    /// `DeleteItem`: unequips the item everywhere and removes it.
    pub fn delete_item(&mut self, doc: &mut ItemsSection, spec: Option<&mut PassiveSpec>, id: i64) {
        for set in doc.item_sets.values_mut() {
            for slot in set.entries.iter_mut().filter_map(slot_entry_mut) {
                if slot.item_id == Some(id as f64) {
                    slot.item_id = Some(0.0);
                }
            }
        }
        doc.items.retain(|e| e.id != Some(id as f64));
        self.items.remove(&id);
        if let Some(spec) = spec {
            remove_jewel(spec, id);
        }
    }

    /// The first slot (by `orderedSlots`) holding the item: in the active set (set `None`)
    /// or another set.
    pub fn equipped_slot(&self, doc: &ItemsSection, views: &[SlotView], id: i64) -> Option<(SlotView, Option<u32>)> {
        for view in views.iter().filter(|v| !v.inactive) {
            if view.sel_item_id == id {
                return Some((view.clone(), None));
            }
            for set_id in doc.item_set_order.iter().filter(|s| **s != doc.active_item_set_id) {
                let Some(set) = doc.item_sets.get(set_id) else { continue };
                if view.def.node_id.is_none() && set_slot_item(set, &view.def.name) == id {
                    return Some((view.clone(), Some(*set_id)));
                }
            }
        }
        None
    }

    /// `PopulateSlots`: clears selections that no longer fit their slot.
    pub fn populate(&self, doc: &mut ItemsSection, flags: &EnvFlags, spec: Option<&mut PassiveSpec>) -> bool {
        let mut changed = false;
        let names: Vec<String> = self.equipment.iter().map(|d| d.name.clone()).collect();
        for name in names {
            let Some(set) = doc.active_item_set() else { return changed };
            let sel = set_slot_item(set, &name);
            if sel == 0 {
                continue;
            }
            let valid = self.items.get(&sel).is_some_and(|item| is_item_valid_for_slot(item, &name, &self.check(set, flags, None)));
            if !valid {
                set_selection(doc, &name, 0);
                changed = true;
            }
        }
        let Some(spec) = spec else { return changed };
        let set = doc.active_item_set().cloned().unwrap_or_default();
        let invalid: Vec<u32> = spec
            .jewels
            .iter()
            .filter(|(_, id)| **id != 0)
            .filter(|(node, id)| {
                let item = self.items.get(&i64::from(**id));
                !item.is_some_and(|item| is_item_valid_for_slot(item, &format!("Jewel {node}"), &self.check(&set, flags, Some(spec))))
            })
            .map(|(node, _)| *node)
            .collect();
        for node in invalid {
            spec.jewels.insert(node, 0);
            changed = true;
        }
        changed
    }

    /// `SortItemList`: by primary slot, then equipped slot and set, then name.
    pub fn sort(&self, doc: &mut ItemsSection, views: &[SlotView]) {
        let order_of = |name: &str| views.iter().position(|v| v.def.name == name);
        let set_pos = |set: Option<u32>| set.and_then(|s| doc.item_set_order.iter().position(|o| *o == s));
        let key = |id: i64| {
            let item = &self.items[&id];
            let equipped = self.equipped_slot(doc, views, id);
            (item.get_primary_slot(), equipped.map(|(v, s)| (v.def.name, set_pos(s))), item.name.clone())
        };
        let mut keyed: Vec<(i64, _)> = self.order(doc).into_iter().map(|id| (id, key(id))).collect();
        keyed.sort_by(|(_, a), (_, b)| {
            use std::cmp::Ordering::*;
            if a.0 != b.0 {
                return match (order_of(&a.0), order_of(&b.0)) {
                    (None, _) => Greater,
                    (_, None) => Less,
                    (Some(x), Some(y)) => x.cmp(&y),
                };
            }
            match (&a.1, &b.1) {
                (Some((sa, seta)), Some((sb, setb))) => {
                    if sa != sb {
                        return order_of(sa).cmp(&order_of(sb));
                    }
                    match (seta, setb) {
                        (Some(x), Some(y)) if x != y => return x.cmp(y),
                        (Some(_), None) => return Greater,
                        (None, Some(_)) => return Less,
                        _ => {}
                    }
                }
                (Some(_), None) => return Less,
                (None, Some(_)) => return Greater,
                (None, None) => {}
            }
            a.2.cmp(&b.2)
        });
        let mut entries: BTreeMap<i64, ItemEntry> = doc.items.drain(..).filter_map(|e| e.id.map(|id| (id as i64, e))).collect();
        doc.items = keyed.into_iter().filter_map(|(id, _)| entries.remove(&id)).collect();
        doc.items.extend(entries.into_values());
    }
}

/// Whether a base slot is visible: weapon slots follow the weapon set, Ring 3 needs the
/// extra ring slot.
fn base_slot_shown(name: &str, second_set: bool, flags: &EnvFlags) -> bool {
    let base = name.split(" Jewel Socket").next().unwrap_or(name);
    if base.starts_with("Weapon") {
        return base.ends_with("Swap") == second_set;
    }
    if base == "Ring 3" {
        return flags.additional_ring_slot;
    }
    true
}

/// `ItemsTab:Save` for one item: the rebuilt raw text, the variant selections and the
/// `ModRange` entries of every line with a roll.
pub fn item_entry(ctx: &ItemContext, item: &mut Item) -> ItemEntry {
    item.build_and_parse_raw(ctx);
    item.build_mod_list(ctx);
    let mut entry = ItemEntry { id: item.id.map(|id| id as f64), variant: item.variant.map(|v| v as f64), raw: item.raw.clone(), ..Default::default() };
    for (slot, value) in entry.variant_alt.iter_mut().zip(item.variant_alt) {
        *slot = value.map(|v| v as f64);
    }
    let lines = item.enchant_mod_lines.iter().chain(&item.rune_mod_lines).chain(&item.implicit_mod_lines).chain(&item.explicit_mod_lines);
    for (id, line) in (item.buff_mod_lines.len() + 1..).zip(lines) {
        if let Some(range) = line.range {
            entry.mod_ranges.push((id as f64, range));
        }
    }
    entry
}

/// Selects an item in a slot of the active set.
pub fn set_selection(doc: &mut ItemsSection, slot_name: &str, id: i64) {
    let set_id = doc.active_item_set_id;
    let Some(set) = doc.item_sets.get_mut(&set_id) else { return };
    set_set_slot(set, slot_name, id);
}

pub fn set_set_slot(set: &mut ItemSet, slot_name: &str, id: i64) {
    match set.entries.iter_mut().filter_map(slot_entry_mut).find(|s| s.name == slot_name) {
        Some(slot) => slot.item_id = Some(id as f64),
        None => set.entries.push(pob_build::sections::ItemSetEntry::Slot(pob_build::sections::ItemSlot {
            name: slot_name.to_string(),
            item_id: Some(id as f64),
            ..Default::default()
        })),
    }
}

pub fn slot_entry_mut(entry: &mut pob_build::sections::ItemSetEntry) -> Option<&mut pob_build::sections::ItemSlot> {
    match entry {
        pob_build::sections::ItemSetEntry::Slot(slot) => Some(slot),
        pob_build::sections::ItemSetEntry::SocketUrl(_) => None,
    }
}

/// Unsockets a deleted jewel from the tree and unallocates its socket.
fn remove_jewel(spec: &mut PassiveSpec, id: i64) {
    let nodes: Vec<u32> = spec.jewels.iter().filter(|(_, item)| i64::from(**item) == id).map(|(node, _)| *node).collect();
    for node in nodes {
        spec.jewels.insert(node, 0);
        if spec.alloc_nodes.contains(&node) {
            spec.dealloc_node(node);
        }
    }
    if !spec.jewels.is_empty() {
        spec.build_cluster_jewel_graphs();
    }
}
