//! `PassiveSpec:BuildAllDependsAndPaths`: node replacement, dependency tracking, orphan
//! pruning and path rebuilding after any allocation change.

use std::collections::{BTreeMap, BTreeSet};

use super::PassiveSpec;
use super::alloc::can_path_through_alloc_mode;
use super::jewels::IntuitiveLeapMap;
use crate::node::{NodeId, NodeType};

impl PassiveSpec {
    pub fn build_all_depends_and_paths(&mut self) {
        let alternate_starts = self.alternate_class_start_nodes();
        self.collect_ascendancy_radius_mods();
        self.apply_replacements_and_jewel_radii();
        self.apply_overrides_and_conquests();
        self.refresh_mastery_and_notable_counts();
        let (potential_deps, intuitive_leaps) = self.resolve_dependencies(&alternate_starts);
        self.add_intuitive_leap_dependencies(potential_deps, intuitive_leaps);
        self.rebuild_paths(&alternate_starts);
    }

    /// Class start nodes made available by jewels such as Impossible Escape-likes (`alternateClassStart`).
    fn alternate_class_start_nodes(&self) -> BTreeSet<NodeId> {
        let mut out = BTreeSet::new();
        for (&socket, &item_id) in &self.jewels {
            if !self.alloc_nodes.contains(&socket) {
                continue;
            }
            let Some(class_name) = self.get_jewel(item_id).and_then(|i| i.jewel_data.clone()?.alternate_class_start) else { continue };
            if let Some(&start) = self.tree.class_start_node_name_map.get(&class_name).filter(|id| self.nodes.contains_key(id)) {
                out.insert(start);
            }
        }
        out
    }

    /// Re-parses allocated ascendancy nodes and gathers their radius-allocation and
    /// Time-Lost radius effects.
    fn collect_ascendancy_radius_mods(&mut self) {
        self.intuitive_leap_like_nodes.clear();
        self.time_lost_jewel_radius_increase = 0.0;
        let parser = self.ctx.parser.clone();
        let ids: Vec<NodeId> = self.alloc_nodes.iter().copied().collect();
        for id in ids {
            let node = self.node_mut(id);
            if node.ascendancy_name().is_none() {
                continue;
            }
            let node_type = node.node_type();
            crate::stats::process_stats(&mut node.content, node_type, &id.to_string(), parser.as_ref(), 1);
            let mods = &node.content.mod_list;
            let leaps: Vec<IntuitiveLeapMap> = mods
                .iter()
                .filter(|m| m.name == "AllocateFromNodeRadius" && m.ty == pob_core::ModType::List)
                .filter_map(|m| IntuitiveLeapMap::from_value(&m.value))
                .collect();
            let increase: f64 = mods
                .iter()
                .filter(|m| m.name == "NonUniqueTimeLostJewelRadius" && m.ty == pob_core::ModType::Inc)
                .map(|m| m.num())
                .sum();
            self.intuitive_leap_like_nodes.extend(leaps);
            self.time_lost_jewel_radius_increase += increase;
        }
    }

    /// First pass over all nodes: resets per-build state, applies switchable variants and
    /// records which jewels affect each node.
    fn apply_replacements_and_jewel_radii(&mut self) {
        self.switchable_nodes.clear();
        let ids: Vec<NodeId> = self.nodes.keys().copied().collect();
        for id in ids {
            let node = self.node_mut(id);
            node.depends.clear();
            node.intuitive_leap_likes_affecting.clear();
            node.conquered_by = None;

            if let Some(tree_node) = self.tree.nodes.get(&id).cloned() {
                let mut replacement = &tree_node.content;
                if tree_node.is_switchable {
                    let option = tree_node
                        .options
                        .by_name(&self.cur_class_name)
                        .or_else(|| tree_node.options.by_name(&self.cur_ascend_class_name));
                    let switch_id = option.map_or(id, |o| o.id);
                    if let Some(option) = option {
                        replacement = &option.content;
                    }
                    self.switchable_nodes.insert(switch_id, id);
                }
                self.node_mut(id).content.replace_with(replacement);
            }

            let node = &self.nodes[&id];
            if !matches!(node.node_type(), NodeType::ClassStart | NodeType::Socket) && node.ascendancy_name().is_none() {
                let (affecting, conquered) = self.jewel_effects_on(id);
                let node = self.node_mut(id);
                node.intuitive_leap_likes_affecting.extend(affecting);
                if conquered.is_some() {
                    node.conquered_by = conquered;
                }
                let node_type = node.node_type();
                let keystone_leaps = self.keystone_leaps_affecting(id, node_type);
                self.node_mut(id).intuitive_leap_likes_affecting.extend(keystone_leaps);
            }
            let node = self.node_mut(id);
            if node.alloc {
                node.depends.push(id);
            }
        }
    }

    /// Sockets whose intuitive-leap-like jewels reach `id`, and the conquest applied to it.
    fn jewel_effects_on(&self, id: NodeId) -> (Vec<NodeId>, Option<super::ConqueredBy>) {
        let mut affecting = Vec::new();
        let mut conquered = None;
        for (&socket, &item_id) in &self.jewels {
            let Some(item) = self.ctx.items.item(item_id) else { continue };
            let (Some(radius_index), Some(data)) = (item.jewel_radius_index, item.jewel_data.as_ref()) else { continue };
            if !self.alloc_nodes.contains(&socket) || data.limit_disabled {
                continue;
            }
            let socket_node = self.nodes.get(&socket).map(|n| n.base.clone());
            let in_radius = socket_node.as_ref().and_then(|s| s.nodes_in_radius(radius_index)).is_some_and(|set| set.contains(&id));
            if in_radius && item_id != 0 {
                if data.intuitive_leap_like {
                    affecting.push(socket);
                }
                if data.conquered_by.is_some() {
                    conquered = data.conquered_by.clone();
                }
            }
            if data.from_nothing_keystone {
                for (name, &keystone) in &self.tree.keystone_map {
                    if !data.from_nothing_keystones.contains(name) {
                        continue;
                    }
                    if self.tree.keystone_nodes_in_radius(keystone, radius_index).is_some_and(|set| set.contains(&id)) {
                        affecting.push(socket);
                    }
                }
            }
        }
        (affecting, conquered)
    }

    /// Allocated keystones whose radius lets `id` be allocated without a connection.
    fn keystone_leaps_affecting(&self, id: NodeId, node_type: NodeType) -> Vec<NodeId> {
        let mut out = Vec::new();
        for map in &self.intuitive_leap_like_nodes {
            if !map.allows(node_type) || map.from != "Keystone" {
                continue;
            }
            for &keystone in self.tree.keystone_map.values() {
                let Some(keystone_id) = self.tree.keystone_id(keystone) else { continue };
                let in_radius = self.tree.keystone_nodes_in_radius(keystone, map.radius_index).is_some_and(|set| set.contains(&id));
                if self.alloc_nodes.contains(&keystone_id) && in_radius {
                    out.push(keystone_id);
                }
            }
        }
        out
    }

    /// Second pass: unlock constraint dependencies, attribute overrides and timeless jewel conquests.
    fn apply_overrides_and_conquests(&mut self) {
        let ids: Vec<NodeId> = self.nodes.keys().copied().collect();
        for id in ids {
            if let Some(constraint) = self.nodes[&id].base.unlock_constraint.clone() {
                for required in constraint.nodes {
                    if let Some(node) = self.nodes.get_mut(&required) {
                        node.depends.push(id);
                    }
                }
            }
            if let Some(over) = self.hash_overrides.get(&id) {
                let over = over.clone();
                self.node_mut(id).content.replace_with(&over);
            }
            let node = &self.nodes[&id];
            if node.conquered_by.is_some() && node.node_type() != NodeType::Socket {
                self.apply_conquest(id);
            }
        }
    }

    /// Third pass: drops ignored (renamed) nodes, applies mastery selections and counts notables.
    fn refresh_mastery_and_notable_counts(&mut self) {
        self.allocated_mastery_count = 0;
        self.allocated_notable_count = 0;
        self.allocated_smith_body_armour_node_count = 0;
        self.allocated_mastery_types.clear();
        self.allocated_mastery_type_count = 0;
        let ids: Vec<NodeId> = self.nodes.keys().copied().collect();
        for id in ids {
            if self.ignored_nodes.contains_key(&id) && self.alloc_nodes.contains(&id) {
                self.node_mut(id).alloc = false;
                self.alloc_nodes.remove(&id);
                self.ignored_nodes.remove(&id);
                continue;
            }
            let node = &self.nodes[&id];
            match node.node_type() {
                NodeType::Mastery => match self.mastery_selections.get(&id) {
                    Some(&effect) => self.apply_mastery_selection(id, effect),
                    None => self.add_mastery_effect_options_to_node(id),
                },
                NodeType::Notable if node.alloc => {
                    self.allocated_notable_count += 1;
                    if node.base.apply_to_armour {
                        self.allocated_smith_body_armour_node_count += 1;
                    }
                }
                _ => {}
            }
        }
    }

    /// Main pass: for every allocated node, finds which other allocated nodes only reach a
    /// start node through it, and prunes nodes that reach no start at all.
    fn resolve_dependencies(&mut self, alternate_starts: &BTreeSet<NodeId>) -> (BTreeMap<NodeId, Vec<NodeId>>, BTreeMap<NodeId, Vec<NodeId>>) {
        let mut potential_deps: BTreeMap<NodeId, Vec<NodeId>> = BTreeMap::new();
        let mut intuitive_leaps: BTreeMap<NodeId, Vec<NodeId>> = BTreeMap::new();
        let mut visited: Vec<NodeId> = Vec::new();
        let ids: Vec<NodeId> = self.alloc_nodes.iter().copied().collect();
        for id in ids {
            if !self.alloc_nodes.contains(&id) {
                continue;
            }
            let node = self.node_mut(id);
            node.visited = true;
            node.connected_to_start = false;
            let free = node.is_free_allocate();
            let mut any_start_found = node.node_type().is_start() || free;
            if free {
                node.connected_to_start = true;
            }
            let alloc_mode = node.alloc_mode;
            for other in node.linked.clone() {
                let other_node = &self.nodes[&other];
                let other_alloc = other_node.alloc || alternate_starts.contains(&other);
                if !other_alloc || !can_path_through_alloc_mode(alloc_mode, other_node) || self.nodes[&id].depends.contains(&other) {
                    continue;
                }
                if other_node.node_type().is_start() {
                    any_start_found = true;
                    self.node_mut(id).connected_to_start = true;
                } else if self.find_start_from_node(other, &mut visited, false, Some(alloc_mode), alternate_starts) {
                    any_start_found = true;
                    self.node_mut(id).connected_to_start = true;
                    for v in visited.drain(..) {
                        self.node_mut(v).visited = false;
                    }
                } else {
                    self.record_unreachable(id, &mut visited, &mut potential_deps, &mut intuitive_leaps);
                }
            }
            self.node_mut(id).visited = false;
            if !any_start_found {
                self.prune_orphans(id, &mut intuitive_leaps);
            }
        }
        (potential_deps, intuitive_leaps)
    }

    /// No start was found through a neighbour, so everything visited depends on `id`
    /// (except masteries with another allocated link, and nodes held by intuitive leap-likes).
    fn record_unreachable(
        &mut self,
        id: NodeId,
        visited: &mut Vec<NodeId>,
        potential_deps: &mut BTreeMap<NodeId, Vec<NodeId>>,
        intuitive_leaps: &mut BTreeMap<NodeId, Vec<NodeId>>,
    ) {
        let dep_ids: BTreeSet<NodeId> = visited.iter().copied().filter(|v| self.nodes[v].intuitive_leap_likes_affecting.is_empty()).collect();
        for n in std::mem::take(visited) {
            let n_node = &self.nodes[&n];
            if n_node.node_type() == NodeType::Mastery {
                let mode = n_node.alloc_mode;
                let allocated_links: Vec<NodeId> =
                    n_node.linked.iter().copied().filter(|l| self.nodes[l].alloc && can_path_through_alloc_mode(mode, &self.nodes[l])).collect();
                let other_path = allocated_links.len() > 1 && allocated_links.iter().any(|l| !dep_ids.contains(l));
                if !other_path {
                    self.node_mut(id).depends.push(n);
                }
            } else {
                if n_node.intuitive_leap_likes_affecting.is_empty() {
                    self.node_mut(id).depends.push(n);
                } else {
                    potential_deps.entry(n).or_default().push(id);
                }
                // The Lua also walks `n.nodesInRadius` for radius-allocation mods here, but tests
                // `alloc` on the tree's node objects, which never have it, so that adds nothing.
                let affected = self.nodes_in_intuitive_leap_like_radius(n);
                intuitive_leaps.entry(id).or_default().extend(affected);
            }
            self.node_mut(n).visited = false;
        }
    }

    /// `id` reaches no start node: deallocates it and its dependents unless an intuitive
    /// leap-like jewel or keystone radius may still support them.
    fn prune_orphans(&mut self, id: NodeId, intuitive_leaps: &mut BTreeMap<NodeId, Vec<NodeId>>) {
        for dep in self.nodes[&id].depends.clone() {
            let mut prune = true;
            for (&socket, &item_id) in &self.jewels {
                if !self.alloc_nodes.contains(&socket) || item_id == 0 {
                    continue;
                }
                let Some(item) = self.ctx.items.item(item_id) else { continue };
                let Some(data) = item.jewel_data.as_ref() else { continue };
                let leap_in_radius = data.intuitive_leap_like
                    && item.jewel_radius_index.is_some_and(|r| {
                        self.nodes.get(&socket).and_then(|s| s.base.nodes_in_radius(r)).is_some_and(|set| set.contains(&dep))
                    });
                let keystone_in_radius = !data.from_nothing_keystones.is_empty()
                    && item.jewel_radius_index.is_some_and(|r| self.node_in_keystone_radius(&data.from_nothing_keystones, dep, r));
                if leap_in_radius || keystone_in_radius {
                    prune = false;
                    intuitive_leaps.entry(socket).or_default().push(dep);
                    break;
                }
            }
            let dep_type = self.nodes[&dep].node_type();
            for map in &self.intuitive_leap_like_nodes {
                if !map.allows(dep_type) || map.from != "Keystone" {
                    continue;
                }
                for &keystone in self.tree.keystone_map.values() {
                    if self.tree.keystone_nodes_in_radius(keystone, map.radius_index).is_some_and(|set| set.contains(&dep)) {
                        prune = false;
                        if let Some(keystone_id) = self.tree.keystone_id(keystone) {
                            intuitive_leaps.entry(keystone_id).or_default().push(dep);
                        }
                    }
                }
            }
            if prune {
                self.dealloc_single_node(dep);
            }
        }
    }

    /// Nodes held only by intuitive leap-like effects depend on the nodes that connect the
    /// jewel sockets (and keystones) providing that effect.
    fn add_intuitive_leap_dependencies(&mut self, potential_deps: BTreeMap<NodeId, Vec<NodeId>>, intuitive_leaps: BTreeMap<NodeId, Vec<NodeId>>) {
        for (id, deps) in potential_deps {
            let providers = self.nodes[&id].intuitive_leap_likes_affecting.clone();
            let mut seen = BTreeSet::new();
            for node in deps {
                let all_dep = providers.iter().all(|p| self.nodes[&node].depends.contains(p));
                if all_dep && seen.insert(node) {
                    self.node_mut(node).depends.push(id);
                }
            }
        }
        for (id, deps) in intuitive_leaps {
            if !self.nodes.contains_key(&id) {
                continue;
            }
            let mut seen = BTreeSet::new();
            for dep in deps {
                let dep_node = &self.nodes[&dep];
                if dep_node.connected_to_start {
                    continue;
                }
                let all_dep = dep_node.intuitive_leap_likes_affecting.iter().all(|p| self.nodes[&id].depends.contains(p));
                if all_dep && seen.insert(dep) {
                    self.node_mut(id).depends.push(dep);
                }
            }
        }
    }

    /// `PassiveSpec:FindStartFromNode`: depth-first search over allocated nodes for a class or
    /// ascendancy start. Visited nodes are flagged and appended to `visited`.
    pub(crate) fn find_start_from_node(
        &mut self,
        id: NodeId,
        visited: &mut Vec<NodeId>,
        no_ascend: bool,
        alloc_mode: Option<u8>,
        alternate_starts: &BTreeSet<NodeId>,
    ) -> bool {
        let node = self.node_mut(id);
        let alloc_mode = alloc_mode.unwrap_or(node.alloc_mode);
        node.visited = true;
        visited.push(id);
        let node_ascendancy = node.ascendancy_name().is_some();
        let node_type = node.node_type();
        for other in node.linked.clone() {
            let start_index = visited.len();
            let other_node = &self.nodes[&other];
            let other_alloc = other_node.alloc || alternate_starts.contains(&other);
            if !other_alloc || !can_path_through_alloc_mode(alloc_mode, other_node) {
                continue;
            }
            let other_type = other_node.node_type();
            let other_ascendancy = other_node.ascendancy_name().is_some();
            let found = other_type.is_start()
                || (!other_node.visited
                    && node_type != NodeType::Mastery
                    && self.find_start_from_node(other, visited, no_ascend, Some(alloc_mode), alternate_starts));
            if !found {
                continue;
            }
            if node_ascendancy && !other_ascendancy {
                // Pathing out of an ascendancy: un-visit the outside nodes.
                for v in visited.drain(start_index..) {
                    self.node_mut(v).visited = false;
                }
            } else if !no_ascend || other_type != NodeType::AscendClassStart {
                return true;
            }
        }
        false
    }
}
