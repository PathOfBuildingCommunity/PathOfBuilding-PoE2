//! Passives granted for free by items (e.g. jewel sockets granted by Voices-like uniques).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use super::{GrantedPassive, ItemSlot, JewelItem, PassiveSpec, SpecItems};
use crate::node::{NodeId, NodeType};
use crate::tree::KeystoneRef;

const VOICES_SINISTER_SOCKET_ALIASES: [&str; 5] =
    ["voices_jewel_slot1", "voices_jewel_slot2", "voices_jewel_slot3__", "voices_jewel_slot4", "voices_jewel_slot5"];

/// The `override` argument of `CollectGrantedPassiveNodesFromItems`: an item to evaluate in
/// place of whatever a slot holds (used for item comparison tooltips).
#[derive(Clone, Debug, Default)]
pub struct GrantedSlotOverride {
    pub rep_slot_name: Option<String>,
    pub rep_item: Option<Arc<JewelItem>>,
}

impl PassiveSpec {
    /// `PassiveSpec:ResolveGrantedPassiveNodes`: tree nodes named by a `GrantedPassive` mod value.
    pub fn resolve_granted_passive_nodes(&self, passive: &GrantedPassive) -> Vec<NodeId> {
        let name = match passive {
            GrantedPassive::SinisterJewelSockets { count } => return self.sinister_sockets(*count as usize),
            GrantedPassive::Name(name) => normalise_passive_name(name),
        };
        if let Some(&notable) = self.tree.notable_map.get(&name) {
            return vec![notable];
        }
        if let Some(keystone) = self.tree.keystone_map.get(&name) {
            return match keystone {
                KeystoneRef::Tree(id) => vec![*id],
                KeystoneRef::Legion(_) => Vec::new(),
            };
        }
        self.tree
            .sockets
            .iter()
            .copied()
            .find(|id| normalise_passive_name(&self.tree.nodes[id].content.dn) == name)
            .into_iter()
            .collect()
    }

    fn sinister_sockets(&self, count: usize) -> Vec<NodeId> {
        let by_alias: BTreeMap<&str, NodeId> = self
            .tree
            .sockets
            .iter()
            .filter_map(|id| {
                let node = &self.tree.nodes[id];
                let alias = node.alias_passive_socket.as_deref().filter(|_| node.sinister)?;
                Some((alias, *id))
            })
            .collect();
        VOICES_SINISTER_SOCKET_ALIASES.iter().take(count).filter_map(|alias| by_alias.get(alias).copied()).collect()
    }

    /// `PassiveSpec:SetGrantedPassiveNodes`: syncs free allocations with `granted`; rebuilds
    /// paths and returns true when anything changed.
    pub fn set_granted_passive_nodes(&mut self, granted: &BTreeSet<NodeId>) -> bool {
        let mut changed = false;
        let stale: Vec<NodeId> = self
            .alloc_nodes
            .iter()
            .copied()
            .filter(|id| {
                let node = &self.nodes[id];
                node.is_granted_passive && node.is_free_allocate() && !granted.contains(id)
            })
            .collect();
        for id in stale {
            let node = self.node_mut(id);
            node.alloc = false;
            node.is_granted_passive = false;
            node.granted_free_allocate = false;
            self.alloc_nodes.remove(&id);
            changed = true;
        }
        for &id in granted {
            if self.alloc_nodes.contains(&id) || !self.nodes.contains_key(&id) {
                continue;
            }
            let node = self.node_mut(id);
            node.alloc = true;
            node.alloc_mode = 0;
            node.is_granted_passive = true;
            node.granted_free_allocate = true;
            self.alloc_nodes.insert(id);
            changed = true;
        }
        if changed {
            self.build_all_depends_and_paths();
        }
        changed
    }

    /// `PassiveSpec:CollectGrantedPassiveNodesFromItems`: jewel sockets granted by equipped items,
    /// iterating until sockets granted by jewels in granted sockets settle.
    pub fn collect_granted_passive_nodes_from_items(
        &self,
        items: &dyn SpecItems,
        base_alloc_nodes: Option<&BTreeSet<NodeId>>,
        ignore_jewel_limits: bool,
        over: &GrantedSlotOverride,
        additional_ring_slot: bool,
        active_weapon_set: Option<u8>,
    ) -> BTreeSet<NodeId> {
        let mut alloc_nodes: BTreeSet<NodeId> = base_alloc_nodes
            .unwrap_or(&self.alloc_nodes)
            .iter()
            .copied()
            .filter(|id| self.nodes.get(id).is_none_or(|n| !(n.is_granted_passive && n.is_free_allocate())))
            .collect();
        let mut granted = BTreeSet::new();
        // Counted across passes, as in Lua.
        let mut jewel_limits: BTreeMap<String, u32> = BTreeMap::new();
        let slots = items.ordered_slots();
        let mut changed = true;
        let mut passes = 0;
        while changed && passes < 8 {
            changed = false;
            passes += 1;
            for slot in &slots {
                let Some(item) = self.item_for_granted_slot(items, slot, &alloc_nodes, over, additional_ring_slot, active_weapon_set) else {
                    continue;
                };
                if !item.has_mod_list {
                    continue;
                }
                if let Some(node_id) = slot.node_id
                    && !items.is_item_valid_for_slot(&item, &slot.slot_name, self.socket_node(node_id))
                {
                    continue;
                }
                if let (Some(_), Some(limit), false) = (slot.node_id, item.limit, ignore_jewel_limits) {
                    let key = if item.base_sub_type.as_deref() == Some("Timeless") { "Historic".to_string() } else { item.title.clone() };
                    let used = jewel_limits.entry(key).or_insert(0);
                    if *used >= limit {
                        continue;
                    }
                    *used += 1;
                }
                for passive in &item.granted_passives {
                    for id in self.resolve_granted_passive_nodes(passive) {
                        if self.tree.nodes[&id].node_type == NodeType::Socket && granted.insert(id) {
                            alloc_nodes.insert(id);
                            changed = true;
                        }
                    }
                }
            }
        }
        granted
    }

    fn item_for_granted_slot(
        &self,
        items: &dyn SpecItems,
        slot: &ItemSlot,
        alloc_nodes: &BTreeSet<NodeId>,
        over: &GrantedSlotOverride,
        additional_ring_slot: bool,
        active_weapon_set: Option<u8>,
    ) -> Option<Arc<JewelItem>> {
        let is_override = over.rep_slot_name.as_deref() == Some(slot.slot_name.as_str());
        if let Some(node_id) = slot.node_id {
            if !alloc_nodes.contains(&node_id) {
                return None;
            }
            if is_override {
                return over.rep_item.clone();
            }
            let mut item_id = self.jewels.get(&node_id).copied().unwrap_or(0);
            if item_id == 0 {
                item_id = items.socket_selected_item(node_id).unwrap_or(item_id);
            }
            return items.item(item_id);
        }
        if slot.weapon_set.is_some() && slot.weapon_set != active_weapon_set {
            return None;
        }
        if slot.slot_name == "Ring 3" && !additional_ring_slot {
            return None;
        }
        if is_override {
            return over.rep_item.clone();
        }
        items.item(slot.sel_item_id)
    }
}

/// Lowercases and trims like `name:lower():gsub("^%s+", ""):gsub("%s+$", "")`.
fn normalise_passive_name(name: &str) -> String {
    name.to_ascii_lowercase().trim_matches(|c: char| matches!(c, ' ' | '\t' | '\n' | '\x0b' | '\x0c' | '\r')).to_string()
}

impl PassiveSpec {
    /// `spec.tree.nodes[id] or spec.nodes[id]`.
    fn socket_node(&self, node_id: NodeId) -> Option<&crate::node::TreeNode> {
        self.tree.nodes.get(&node_id).map(|n| &**n).or_else(|| self.nodes.get(&node_id).map(|n| &*n.base))
    }
}
