//! The items tab operations an import needs, on the build document: adding, replacing and
//! deleting items and equipping them in slots (`ItemsTab:AddItem`, `DeleteItem`,
//! `slots[name]:SetSelItemId`).

use std::collections::BTreeMap;

use pob_build::BuildDocument;
use pob_build::sections::{ItemEntry, ItemSetEntry, ItemSlot};
use pob_tree::NodeId;
use pob_tree::spec::ItemId;

/// `characterRuneSlotList` order (`itemsTab.runeSlotOrder`).
pub const RUNE_SLOT_ORDER: [&str; 5] =
    ["Helmet Rune #1", "Body Armour Rune #1", "Body Armour Rune #2", "Gloves Rune #1", "Boots Rune #1"];

const UNIQUE_ID_PREFIX: &str = "Unique ID: ";

/// The build's items and the active spec's tree jewels.
pub struct DocItems<'a> {
    pub doc: &'a mut BuildDocument,
    pub tree_jewels: &'a mut BTreeMap<NodeId, ItemId>,
}

impl DocItems<'_> {
    /// Adds an item, or replaces the item with the same `Unique ID`, keeping its id.
    pub fn add_or_replace(&mut self, raw: String, unique_id: Option<&str>) -> u32 {
        let existing = unique_id.and_then(|uid| self.doc.items.items.iter_mut().find(|e| item_unique_id(&e.raw) == Some(uid)));
        if let Some(entry) = existing {
            entry.raw = raw;
            return entry.id.unwrap_or(0.0) as u32;
        }
        let id = self.free_id();
        self.doc.items.items.push(ItemEntry { id: Some(id as f64), raw, ..Default::default() });
        id
    }

    /// `ItemsTab:AddItem`: the lowest unused id.
    fn free_id(&self) -> u32 {
        let used: Vec<u32> = self.doc.items.items.iter().filter_map(|e| e.id).map(|id| id as u32).collect();
        (1..).find(|id| !used.contains(id)).expect("an unused id")
    }

    /// `slots[name]:SetSelItemId(id)`; `Jewel <node id>` slots are the tree's jewel sockets.
    pub fn equip(&mut self, slot_name: &str, id: u32) {
        if let Some(node) = slot_name.strip_prefix("Jewel ").and_then(|n| n.parse::<NodeId>().ok()) {
            self.tree_jewels.insert(node, id);
            return;
        }
        let set_id = self.doc.items.active_item_set_id;
        let Some(set) = self.doc.items.item_sets.get_mut(&set_id) else { return };
        let slot = set.entries.iter_mut().find_map(|e| match e {
            ItemSetEntry::Slot(s) if s.name == slot_name => Some(s),
            _ => None,
        });
        match slot {
            Some(slot) => slot.item_id = Some(id as f64),
            None => set.entries.push(ItemSetEntry::Slot(ItemSlot { name: slot_name.to_string(), item_id: Some(id as f64), ..Default::default() })),
        }
    }

    /// The item equipped in a slot of the active item set.
    pub fn equipped(&self, slot_name: &str) -> Option<&ItemEntry> {
        let id = self.doc.items.active_item_set()?.slot(slot_name)?.item_id.filter(|id| *id != 0.0)?;
        self.doc.items.items.iter().find(|e| e.id == Some(id))
    }

    /// Ids of the items equipped in the active item set's slots (not the tree sockets).
    pub fn equipped_ids(&self) -> Vec<u32> {
        let Some(set) = self.doc.items.active_item_set() else { return Vec::new() };
        set.slots().filter_map(|s| s.item_id).filter(|id| *id != 0.0).map(|id| id as u32).collect()
    }

    /// `ItemsTab:DeleteItem`: removes the item and unequips it everywhere.
    pub fn delete(&mut self, id: u32) {
        self.doc.items.items.retain(|e| e.id != Some(id as f64));
        for set in self.doc.items.item_sets.values_mut() {
            for entry in &mut set.entries {
                if let ItemSetEntry::Slot(slot) = entry
                    && slot.item_id == Some(id as f64)
                {
                    slot.item_id = Some(0.0);
                }
            }
        }
        self.tree_jewels.retain(|_, item| *item != id);
        let id_text = id.to_string();
        for spec in &mut self.doc.tree.specs {
            spec.sockets.retain(|(_, item)| *item != id_text);
        }
    }

    /// Selects a rune in one of the character rune slots of the active item set.
    pub fn set_rune(&mut self, slot_name: &str, rune: &str) {
        let set_id = self.doc.items.active_item_set_id;
        let Some(set) = self.doc.items.item_sets.get_mut(&set_id) else { return };
        match set.rune_slots.iter_mut().find(|(name, _)| name == slot_name) {
            Some((_, current)) => *current = rune.to_string(),
            None => set.rune_slots.push((slot_name.to_string(), rune.to_string())),
        }
    }
}

/// The `Unique ID:` line of a raw item.
pub fn item_unique_id(raw: &str) -> Option<&str> {
    raw.lines().find_map(|l| l.strip_prefix(UNIQUE_ID_PREFIX)).map(str::trim)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_replace_equip_and_delete() {
        let mut doc = BuildDocument::new();
        let mut jewels = BTreeMap::new();
        let mut items = DocItems { doc: &mut doc, tree_jewels: &mut jewels };
        let a = items.add_or_replace("Rarity: RARE\nA\nGold Ring\nUnique ID: one".into(), Some("one"));
        let b = items.add_or_replace("Rarity: RARE\nB\nGold Ring\nUnique ID: two".into(), Some("two"));
        assert_eq!((a, b), (1, 2));
        assert_eq!(items.add_or_replace("Rarity: RARE\nA2\nGold Ring\nUnique ID: one".into(), Some("one")), 1);
        assert!(items.doc.items.items[0].raw.contains("A2"));
        items.equip("Ring 1", a);
        items.equip("Jewel 26725", b);
        assert_eq!(items.equipped("Ring 1").map(|e| e.id), Some(Some(1.0)));
        assert_eq!(items.tree_jewels.get(&26725), Some(&2));
        assert_eq!(items.equipped_ids(), [1]);
        items.delete(a);
        items.delete(b);
        assert!(items.doc.items.items.is_empty());
        assert!(items.equipped("Ring 1").is_none());
        assert!(items.tree_jewels.is_empty());
        assert_eq!(items.add_or_replace("x".into(), None), 1);
        items.set_rune("Helmet Rune #1", "Desert Rune");
        items.set_rune("Helmet Rune #1", "None");
        assert_eq!(items.doc.items.active_item_set().unwrap().rune_slots, [("Helmet Rune #1".to_string(), "None".to_string())]);
    }
}
