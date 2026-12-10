//! Class and ascendancy selection, and connecting to other classes' starting areas.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use super::PassiveSpec;
use crate::node::NodeId;

impl PassiveSpec {
    /// `PassiveSpec:SelectClass`: swaps the allocated class start node and resets the ascendancy.
    pub fn select_class(&mut self, class_id: u32) {
        let Some(class) = self.tree.class(class_id).cloned() else { return };
        if let Some(old_start) = self.cur_class_id.and_then(|c| self.tree.class(c)).and_then(|c| c.start_node_id) {
            self.unalloc_start(old_start);
        }
        self.reset_ascend_class();

        self.cur_class_id = Some(class_id);
        self.cur_class_name = class.name.clone();
        if let Some(start) = class.start_node_id.filter(|id| self.nodes.contains_key(id)) {
            self.alloc_start(start);
        }
        self.select_ascend_class(0);
    }

    /// `PassiveSpec:ResetAscendClass`: deallocates the current ascendancy start node.
    pub fn reset_ascend_class(&mut self) {
        let Some(ascend_id) = self.cur_ascend_class_id else { return };
        let Some(class) = self.cur_class_id.and_then(|c| self.tree.class(c)) else { return };
        let start = class.ascendancy(ascend_id).or_else(|| class.ascendancy(0)).and_then(|a| a.start_node_id);
        if let Some(start) = start {
            self.unalloc_start(start);
        }
    }

    /// `PassiveSpec:SelectAscendClass`; unknown ids fall back to "None" like the Lua.
    pub fn select_ascend_class(&mut self, ascend_class_id: usize) {
        self.reset_ascend_class();
        self.cur_ascend_class_id = Some(ascend_class_id);
        let Some(class) = self.cur_class_id.and_then(|c| self.tree.class(c)) else { return };
        let Some(ascend) = class.ascendancy(ascend_class_id).or_else(|| class.ascendancy(0)).cloned() else { return };
        self.cur_ascend_class_name = ascend.name.clone();
        self.cur_ascend_class_base_name = ascend.id.clone();
        if let Some(start) = ascend.start_node_id.filter(|id| self.nodes.contains_key(id)) {
            self.alloc_start(start);
        }
        self.build_all_depends_and_paths();
    }

    /// `PassiveSpec:SelectSecondaryAscendClass`; a no-op on trees without alternate ascendancies.
    pub fn select_secondary_ascend_class(&mut self, ascend_class_id: Option<usize>) {
        let Some(alternates) = self.tree.alternate_ascendancies.clone() else { return };
        let lookup = |id: usize| id.checked_sub(1).and_then(|i| alternates.get(i));
        if let Some(old_start) = self.cur_secondary_ascend_class_id.and_then(lookup).and_then(|a| a.start_node_id) {
            self.unalloc_start(old_start);
        }
        self.cur_secondary_ascend_class_id = ascend_class_id;
        match ascend_class_id {
            Some(0) => self.cur_secondary_ascend_class_name = Some("None".into()),
            Some(id) => {
                if let Some(ascend) = lookup(id) {
                    self.cur_secondary_ascend_class_name = Some(ascend.name.clone());
                    if let Some(start) = ascend.start_node_id.filter(|id| self.nodes.contains_key(id)) {
                        self.alloc_start(start);
                    }
                }
            }
            None => {}
        }
        self.build_all_depends_and_paths();
    }

    fn alloc_start(&mut self, id: NodeId) {
        self.node_mut(id).alloc = true;
        self.alloc_nodes.insert(id);
    }

    fn unalloc_start(&mut self, id: NodeId) {
        if let Some(node) = self.nodes.get_mut(&id) {
            node.alloc = false;
        }
        self.alloc_nodes.remove(&id);
    }

    /// `PassiveSpec:IsClassConnected`: whether an allocated neighbour of the class's start node
    /// leads back to the current class start without passing through ascendancy nodes.
    pub fn is_class_connected(&mut self, class_id: u32) -> bool {
        let Some(start) = self.tree.class(class_id).and_then(|c| c.start_node_id) else { return false };
        let Some(linked) = self.nodes.get(&start).map(|n| n.linked.clone()) else { return false };
        let no_alternates = BTreeSet::new();
        for other in linked {
            if !self.nodes[&other].alloc {
                continue;
            }
            self.node_mut(other).visited = true;
            let mut visited = Vec::new();
            let found = self.find_start_from_node(other, &mut visited, true, None, &no_alternates);
            for id in visited {
                self.node_mut(id).visited = false;
            }
            self.node_mut(other).visited = false;
            if found {
                return true;
            }
        }
        false
    }

    /// `PassiveSpec:ConnectToClass`: allocates the shortest main-tree path from the class's start
    /// node to the already connected tree. Returns whether a path was found.
    pub fn connect_to_class(&mut self, class_id: u32) -> bool {
        let Some(target) = self.tree.class(class_id).and_then(|c| c.start_node_id).filter(|id| self.nodes.contains_key(id)) else {
            return false;
        };
        let mut visited = BTreeSet::from([target]);
        let mut prev: BTreeMap<NodeId, NodeId> = BTreeMap::new();
        let mut queue = VecDeque::from([target]);
        let mut found = None;
        while let Some(id) = queue.pop_front() {
            let node = &self.nodes[&id];
            if id != target && node.alloc && node.connected_to_start && !node.node_type().is_start() {
                found = Some(id);
                break;
            }
            for &linked in &node.linked {
                let other = &self.nodes[&linked];
                let main_tree = !other.base.is_proxy && other.ascendancy_name().is_none() && !other.node_type().is_start();
                if main_tree && visited.insert(linked) {
                    prev.insert(linked, id);
                    queue.push_back(linked);
                }
            }
        }
        let Some(found) = found else { return false };

        let mut path_back = vec![found];
        let mut current = found;
        while current != target {
            let Some(&p) = prev.get(&current) else { return false };
            path_back.push(p);
            current = p;
        }
        let mut alt_path = vec![path_back[0]];
        for &id in &path_back[1..path_back.len() - 1] {
            alt_path.push(id);
            if !self.nodes[&id].alloc {
                self.alloc_node(id, Some(&alt_path));
            }
        }
        true
    }
}
