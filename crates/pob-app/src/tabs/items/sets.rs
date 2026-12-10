//! Item set management (`NewItemSet`, `CopyItemSet`, `RenameItemSet`, `DeleteItemSet`,
//! `SetActiveItemSet`) and the set layout `ItemsTab:Save` writes.

use pob_build::sections::{ItemSet, ItemSetEntry, ItemSlot, ItemsSection, SocketUrl};
use pob_tree::{NodeType, PassiveSpec};

use super::slots::{RUNE_SLOTS, equipment_slots, set_slot_item};

/// `NewItemSet(nil, title)`: a set with every slot empty, under the first free id.
pub fn new_set(doc: &mut ItemsSection, title: &str) -> u32 {
    new_set_with_id(doc, None, title)
}

/// `ItemsTab:NewItemSet(itemSetId, title)`: a set with every slot empty under `id`, or
/// the first free id.
pub fn new_set_with_id(doc: &mut ItemsSection, id: Option<u32>, title: &str) -> u32 {
    let id = id.unwrap_or_else(|| {
        let mut free = 1;
        while doc.item_sets.contains_key(&free) {
            free += 1;
        }
        free
    });
    doc.item_sets.insert(id, ItemSet::new(id, title));
    doc.item_set_order.push(id);
    id
}

/// `CopyItemSet`: the copy takes id `#itemSets + 1`, the Lua length of the set table.
pub fn copy_set(doc: &mut ItemsSection, source: u32, title: &str) -> Option<u32> {
    let mut set = doc.item_sets.get(&source)?.clone();
    let mut len = 0;
    while doc.item_sets.contains_key(&(len + 1)) {
        len += 1;
    }
    set.id = len + 1;
    set.title = title.to_string();
    doc.item_set_order.push(set.id);
    doc.item_sets.insert(set.id, set);
    Some(len + 1)
}

pub fn rename_set(doc: &mut ItemsSection, id: u32, title: &str) {
    if let Some(set) = doc.item_sets.get_mut(&id) {
        set.title = title.to_string();
    }
}

/// `ItemSetService:DeleteItemSet`: keeps at least one set; deleting the active set
/// activates the one before it.
pub fn delete_set(doc: &mut ItemsSection, id: u32) {
    if doc.item_set_order.len() <= 1 {
        return;
    }
    let Some(index) = doc.item_set_order.iter().position(|s| *s == id) else { return };
    remove_set(doc, id, index);
    if doc.active_item_set_id == id {
        doc.active_item_set_id = doc.item_set_order[index.saturating_sub(1).min(doc.item_set_order.len() - 1)];
    }
}

/// `ItemsTab:DeleteItemSet(itemSetId, orderListIndex)`: removes the set and its order entry
/// with no guard, so the last set can go too.
pub fn remove_set(doc: &mut ItemsSection, id: u32, order_index: usize) {
    if order_index < doc.item_set_order.len() {
        doc.item_set_order.remove(order_index);
    }
    doc.item_sets.remove(&id);
}

/// `SetActiveItemSet`: an unknown id activates the first set of the order.
pub fn set_active(doc: &mut ItemsSection, id: u32) {
    if doc.item_sets.contains_key(&id) {
        doc.active_item_set_id = id;
        return;
    }
    if let Some(first) = doc.item_set_order.first() {
        doc.active_item_set_id = *first;
    }
}

/// Moves a set within the set order.
pub fn move_set(doc: &mut ItemsSection, from: usize, to: usize) {
    if from >= doc.item_set_order.len() || to >= doc.item_set_order.len() {
        return;
    }
    let id = doc.item_set_order.remove(from);
    doc.item_set_order.insert(to, id);
}

pub fn set_flask_active(doc: &mut ItemsSection, slot_name: &str, active: bool) {
    edit_slot(doc, slot_name, |slot| slot.active = active);
}

/// The slot's build planner note (`ItemSlotControl.note`); `None` removes it.
pub fn set_slot_note(doc: &mut ItemsSection, slot_name: &str, note: Option<String>) {
    edit_slot(doc, slot_name, |slot| slot.note = note.clone());
}

/// Edits the active set's entry for the slot, adding an empty one first when it has none.
fn edit_slot(doc: &mut ItemsSection, slot_name: &str, mut edit: impl FnMut(&mut ItemSlot)) {
    let set_id = doc.active_item_set_id;
    let Some(set) = doc.item_sets.get_mut(&set_id) else { return };
    if set.slot(slot_name).is_none() {
        super::model::set_set_slot(set, slot_name, 0);
    }
    for entry in &mut set.entries {
        if let ItemSetEntry::Slot(slot) = entry
            && slot.name == slot_name
        {
            edit(slot);
        }
    }
}

pub fn set_rune(doc: &mut ItemsSection, slot_name: &str, rune: &str) {
    let set_id = doc.active_item_set_id;
    let Some(set) = doc.item_sets.get_mut(&set_id) else { return };
    match set.rune_slots.iter_mut().find(|(n, _)| n == slot_name) {
        Some(entry) => entry.1 = rune.to_string(),
        None => set.rune_slots.push((slot_name.to_string(), rune.to_string())),
    }
}

pub fn selected_rune<'a>(set: &'a ItemSet, slot_name: &str) -> &'a str {
    set.rune_slots.iter().find(|(n, _)| n == slot_name).map_or("None", |(_, r)| r.as_str())
}

/// Rewrites every set in the layout `ItemsTab:Save` writes: each equipment slot (jewel
/// sockets only when filled), the allocated tree sockets of the active spec, then the
/// character rune slots.
pub fn normalize_sets(doc: &mut ItemsSection, spec: Option<&PassiveSpec>) {
    let equipment = equipment_slots();
    let sockets: Vec<u32> = spec
        .map(|spec| {
            spec.tree
                .nodes
                .values()
                .filter(|n| (n.node_type == NodeType::Socket || n.contain_jewel_socket) && spec.alloc_nodes.contains(&n.id))
                .map(|n| n.id)
                .collect()
        })
        .unwrap_or_default();
    for set in doc.item_sets.values_mut() {
        let mut entries = Vec::new();
        for def in &equipment {
            let sel = set_slot_item(set, &def.name);
            if def.parent.is_some() && sel == 0 {
                continue;
            }
            let old = set.slot(&def.name);
            entries.push(ItemSetEntry::Slot(ItemSlot {
                name: def.name.clone(),
                item_id: Some(sel as f64),
                pb_url: old.map(|s| s.pb_url.clone()).unwrap_or_default(),
                active: old.is_some_and(|s| s.active),
                note: old.and_then(|s| s.note.clone()),
            }));
        }
        for node in &sockets {
            let pb_url = set
                .entries
                .iter()
                .find_map(|e| match e {
                    ItemSetEntry::SocketUrl(u) if u.node_id == Some(f64::from(*node)) => Some(u.pb_url.clone()),
                    _ => None,
                })
                .unwrap_or_default();
            entries.push(ItemSetEntry::SocketUrl(SocketUrl { name: Some(format!("Jewel {node}")), node_id: Some(f64::from(*node)), pb_url }));
        }
        set.rune_slots = RUNE_SLOTS.iter().map(|(name, _, _)| (name.to_string(), selected_rune(set, name).to_string())).collect();
        set.entries = entries;
    }
}
