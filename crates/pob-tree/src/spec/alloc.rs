//! Allocating and deallocating nodes, including weapon set allocation paths.

use std::collections::{BTreeMap, BTreeSet};

use super::{PassiveSpec, SpecNode};
use crate::node::{NodeId, NodeType};

/// A path returned by `GetAllocationPath`: nodes from the target back towards `root`
/// (exclusive), and the allocated node it starts from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AllocationPath {
    pub nodes: Vec<NodeId>,
    pub root: Option<NodeId>,
}

/// `PassiveSpec:CountAllocNodes` results.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AllocCounts {
    pub used: u32,
    pub ascendancy: u32,
    pub secondary_ascendancy: u32,
    pub sockets: u32,
    pub weapon_set1: u32,
    pub weapon_set2: u32,
}

/// `PassiveSpec:CanPathThroughAllocMode`: normal allocation can only use normal nodes,
/// weapon set allocation can also use its own set.
pub(crate) fn can_path_through_alloc_mode(alloc_mode: u8, node: &SpecNode) -> bool {
    node.alloc_mode == 0 || alloc_mode > 0 && node.alloc_mode == alloc_mode
}

impl PassiveSpec {
    pub(crate) fn unlock_constraint_met(&self, node: &SpecNode) -> bool {
        let Some(constraint) = &node.base.unlock_constraint else { return true };
        constraint.nodes.iter().all(|id| self.is_allocated(*id))
    }

    fn path_has_unalloc_global_node(&self, path: &[NodeId]) -> bool {
        path.iter().any(|id| self.nodes[id].is_unalloc_global())
    }

    /// `PassiveSpec:GetAllocationPath`: shortest path to `target` that only roots at allocated
    /// nodes valid for `alloc_mode`. With `allocated_only`, only walks allocated nodes.
    pub fn get_allocation_path(&self, target: NodeId, alloc_mode: u8, allocated_only: bool, skip_root: Option<NodeId>) -> Option<AllocationPath> {
        let root_mode = if allocated_only { 0 } else { alloc_mode };
        let mut visited = BTreeSet::new();
        let mut prev: BTreeMap<NodeId, NodeId> = BTreeMap::new();
        let mut queue: Vec<NodeId> = Vec::new();
        for &id in &self.alloc_nodes {
            if Some(id) != skip_root && can_path_through_alloc_mode(root_mode, &self.nodes[&id]) {
                visited.insert(id);
                queue.push(id);
            }
        }
        let mut o = 0;
        while o < queue.len() {
            let id = queue[o];
            o += 1;
            if id == target {
                let mut nodes = Vec::new();
                let mut current = target;
                while let Some(&p) = prev.get(&current) {
                    nodes.push(current);
                    current = p;
                }
                return Some(AllocationPath { nodes, root: Some(current) });
            }
            let node = &self.nodes[&id];
            if !self.unlock_constraint_met(node) {
                continue;
            }
            for &other_id in &node.linked {
                let other = &self.nodes[&other_id];
                let other_start = other.node_type().is_start();
                let can_visit = if allocated_only {
                    other.alloc && can_path_through_alloc_mode(alloc_mode, other) && (other.alloc_mode > 0 || !other_start)
                } else {
                    (!other.alloc || can_path_through_alloc_mode(alloc_mode, other)) && !(alloc_mode > 0 && other.is_unalloc_global())
                };
                let same_area = node.ascendancy_name() == other.ascendancy_name() || (!prev.contains_key(&id) && other.ascendancy_name().is_none());
                if self.unlock_constraint_met(other)
                    && can_visit
                    && !visited.contains(&other_id)
                    && node.node_type() != NodeType::Mastery
                    && !other_start
                    && same_area
                {
                    visited.insert(other_id);
                    prev.insert(other_id, id);
                    queue.push(other_id);
                }
            }
        }
        None
    }

    /// `PassiveSpec:GetEffectiveAllocationPath`: the path `alloc_node` would allocate.
    pub fn get_effective_allocation_path(&self, id: NodeId, alt_path: Option<&[NodeId]>) -> Option<AllocationPath> {
        let node = &self.nodes[&id];
        if let Some(alt) = alt_path {
            if self.alloc_mode > 0 && self.path_has_unalloc_global_node(alt) {
                return None;
            }
            return Some(AllocationPath { nodes: alt.to_vec(), root: None });
        }
        let path = AllocationPath { nodes: node.path.clone().unwrap_or_default(), root: None };
        if !node.intuitive_leap_likes_affecting.is_empty() {
            return Some(path);
        }
        let root = node.path_root.and_then(|r| self.nodes.get(&r));
        let root_mode = root.map_or(0, |r| r.alloc_mode);
        if self.alloc_mode > 0 {
            if root_mode != 0 && root_mode != self.alloc_mode || self.path_has_unalloc_global_node(&path.nodes) {
                return self.get_allocation_path(id, self.alloc_mode, false, None);
            }
            return Some(path);
        }
        let Some(root) = root.filter(|r| root_mode != 0 && r.alloc) else { return Some(path) };
        // Allocating normally through a weapon set branch promotes that branch back to normal points.
        let root_id = root.id();
        let root_path = self.get_allocation_path(root_id, root_mode, true, Some(root_id));
        let mut nodes = path.nodes;
        let extra = root_path.as_ref().map_or_else(|| vec![root_id], |p| p.nodes.clone());
        for n in extra {
            if !nodes.contains(&n) {
                nodes.push(n);
            }
        }
        Some(AllocationPath { nodes, root: root_path.and_then(|p| p.root) })
    }

    /// `PassiveSpec:AllocNode`: allocates the node and the path to it (or `alt_path`).
    pub fn alloc_node(&mut self, id: NodeId, alt_path: Option<&[NodeId]>) {
        let Some(node) = self.nodes.get(&id) else { return };
        if node.path.is_none() {
            return;
        }
        let Some(path) = self.get_effective_allocation_path(id, alt_path) else { return };

        let node = &self.nodes[&id];
        let target_ascendancy = node.ascendancy_name().is_some();
        if !node.intuitive_leap_likes_affecting.is_empty() {
            let mode = if target_ascendancy || self.is_global_node(node) { 0 } else { self.alloc_mode };
            self.alloc_single(id, mode);
        } else {
            for path_id in path.nodes {
                let path_node = &self.nodes[&path_id];
                let mode = if target_ascendancy || self.is_global_node(path_node) { 0 } else { self.alloc_mode };
                let is_attribute = path_node.base.is_attribute;
                self.alloc_single(path_id, mode);
                if is_attribute {
                    self.switch_attribute_node(path_id, self.attribute_index.unwrap_or(1));
                }
            }
        }

        if self.nodes[&id].base.is_multiple_choice_option {
            self.dealloc_other_choices(id);
        }
        self.build_all_depends_and_paths();
    }

    fn is_global_node(&self, node: &SpecNode) -> bool {
        matches!(node.node_type(), NodeType::Keystone | NodeType::Socket) || node.base.contain_jewel_socket
    }

    /// For multiple choice passives, only one option of the allocated parent may be allocated.
    fn dealloc_other_choices(&mut self, id: NodeId) {
        let parent = self.nodes[&id].linked.iter().copied().find(|&p| {
            let parent = &self.nodes[&p];
            parent.base.is_multiple_choice && parent.alloc && p != id
        });
        let Some(parent) = parent else { return };
        let options: Vec<NodeId> = self.nodes[&parent].linked.clone();
        for opt in options {
            let node = &self.nodes[&opt];
            if node.base.is_multiple_choice_option && node.alloc && opt != id {
                self.dealloc_single_node(opt);
            }
        }
    }

    /// `PassiveSpec:DeallocSingleNode`.
    pub fn dealloc_single_node(&mut self, id: NodeId) {
        let node = self.node_mut(id);
        node.alloc = false;
        node.alloc_mode = 0;
        let is_mastery = node.node_type() == NodeType::Mastery;
        self.alloc_nodes.remove(&id);
        if is_mastery {
            self.add_mastery_effect_options_to_node(id);
            self.mastery_selections.remove(&id);
        }
    }

    /// `PassiveSpec:DeallocNode`: deallocates the node and everything that depends on it.
    pub fn dealloc_node(&mut self, id: NodeId) {
        let Some(node) = self.nodes.get(&id) else { return };
        for dep in node.depends.clone() {
            if self.nodes[&dep].base.is_attribute {
                self.hash_overrides.remove(&dep);
            }
            self.dealloc_single_node(dep);
        }
        self.build_all_depends_and_paths();
    }

    /// `PassiveSpec:CountAllocNodes`.
    pub fn count_alloc_nodes(&self) -> AllocCounts {
        let mut counts = AllocCounts::default();
        for id in &self.alloc_nodes {
            let node = &self.nodes[id];
            if !node.node_type().is_start() && !node.is_free_allocate() {
                match node.ascendancy_name() {
                    // The tree never builds `secondaryAscendNameMap`, so every ascendancy point counts as primary.
                    Some(_) if !node.base.is_multiple_choice_option => counts.ascendancy += 1,
                    Some(_) => {}
                    None => counts.used += 1,
                }
                if node.node_type() == NodeType::Socket {
                    counts.sockets += 1;
                }
            }
            match node.alloc_mode {
                1 => counts.weapon_set1 += 1,
                2 => counts.weapon_set2 += 1,
                _ => {}
            }
        }
        counts
    }
}
