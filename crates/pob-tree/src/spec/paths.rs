//! Shortest allocation paths from the allocated tree (`BuildNodePathsToRootNodes`) and
//! jewel socket distances to the class start.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use super::alloc::can_path_through_alloc_mode;
use super::{PassiveSpec, UNREACHABLE_DIST};
use crate::node::{NodeId, NodeType};

impl PassiveSpec {
    pub(super) fn rebuild_paths(&mut self, alternate_starts: &BTreeSet<NodeId>) {
        for node in self.nodes.values_mut() {
            node.path_dist = if node.alloc && node.intuitive_leap_likes_affecting.is_empty() { 0 } else { UNREACHABLE_DIST };
            node.path = None;
            node.path_root = None;
            if node.base.is_jewel_socket || node.base.expansion_jewel.is_some() {
                node.distance_to_class_start = 0;
            }
        }
        let roots: Vec<NodeId> = self
            .alloc_nodes
            .iter()
            .copied()
            .filter(|id| {
                let node = &self.nodes[id];
                node.intuitive_leap_likes_affecting.is_empty() || node.connected_to_start
            })
            .collect();
        self.build_node_paths_to_root_nodes(&roots);
        for &id in &roots {
            let base = &self.nodes[&id].base;
            if base.is_jewel_socket || base.expansion_jewel.is_some() {
                self.set_node_distance_to_class_start(id);
            }
        }
        let alternates: Vec<NodeId> = alternate_starts.iter().copied().collect();
        self.build_node_paths_to_root_nodes(&alternates);
    }

    /// Multi-source 0-1 BFS: allocated nodes cost nothing to pass through, others cost one point.
    pub fn build_node_paths_to_root_nodes(&mut self, roots: &[NodeId]) {
        let mut queue: VecDeque<NodeId> = VecDeque::new();
        for &id in roots {
            let node = self.node_mut(id);
            node.path_dist = 0;
            node.path = Some(Vec::new());
            node.path_root = Some(id);
            queue.push_back(id);
        }
        while let Some(id) = queue.pop_front() {
            let node = &self.nodes[&id];
            if !self.unlock_constraint_met(node) {
                continue;
            }
            let node_dist = node.path_dist;
            let node_mode = node.alloc_mode;
            let node_type = node.node_type();
            let node_ascendancy = node.base.ascendancy_name.clone();
            let root = node.path_root;
            let root_mode = root.and_then(|r| self.nodes.get(&r)).map_or(0, |r| r.alloc_mode);
            let node_path = node.path.clone().unwrap_or_default();
            for other_id in node.linked.clone() {
                let other = &self.nodes[&other_id];
                let weight = u32::from(!other.alloc);
                let dist_via = node_dist + weight;
                let other_root_mode = other.path_root.and_then(|r| self.nodes.get(&r)).map(|r| r.alloc_mode);
                let prefer_normal_root = dist_via == other.path_dist && root_mode == 0 && other_root_mode.is_some_and(|m| m != 0);
                let same_area = node_ascendancy.as_deref() == other.ascendancy_name() || (node_dist == 0 && other.ascendancy_name().is_none());
                let passable = (dist_via < other.path_dist || prefer_normal_root)
                    && node_type != NodeType::Mastery
                    && !other.node_type().is_start()
                    && (!other.alloc || can_path_through_alloc_mode(node_mode, other))
                    && same_area
                    && self.unlock_constraint_met(other);
                if !passable {
                    continue;
                }
                if weight == 0 {
                    queue.push_front(other_id);
                } else {
                    queue.push_back(other_id);
                }
                let other = self.node_mut(other_id);
                other.path_dist = dist_via;
                let mut path = Vec::with_capacity(node_path.len() + 1);
                path.push(other_id);
                path.extend_from_slice(&node_path);
                other.path = Some(path);
                other.path_root = root;
            }
        }
    }

    /// `PassiveSpec:SetNodeDistanceToClassStart`: allocated-node distance to the class start.
    pub fn set_node_distance_to_class_start(&mut self, root: NodeId) {
        let node = self.node_mut(root);
        node.distance_to_class_start = 0;
        if !node.alloc || !node.connected_to_start {
            return;
        }
        let Some(target) = self.cur_class_id.and_then(|c| self.tree.class(c)).and_then(|c| c.start_node_id) else { return };
        let mut dist: BTreeMap<NodeId, u32> = BTreeMap::from([(root, 0)]);
        let mut queue = VecDeque::from([root]);
        while let Some(id) = queue.pop_front() {
            let cur_dist = dist[&id] + 1;
            let node = &self.nodes[&id];
            for &other_id in &node.linked {
                if other_id == target {
                    self.node_mut(root).distance_to_class_start = cur_dist - 1;
                    return;
                }
                let other = &self.nodes[&other_id];
                if other.alloc && node.node_type() != NodeType::Mastery && !other.node_type().is_start() && !dist.contains_key(&other_id) {
                    dist.insert(other_id, cur_dist);
                    queue.push_back(other_id);
                }
            }
        }
    }
}
