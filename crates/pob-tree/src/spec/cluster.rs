//! Cluster jewel subgraphs (`BuildClusterJewelGraphs` / `BuildSubgraph`). No PoE2 tree has
//! expansion sockets yet, so this only runs for trees that do.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use pob_core::{Mod, ModType};

use super::{ClusterJewel, ClusterSkill, JewelData, JewelItem, PassiveSpec, SpecNode};
use crate::node::{NodeContent, NodeId, NodeType, TreeNode};

const SUBGRAPH_ID_BASE: NodeId = 0x10000;

/// A generated cluster jewel group attached to a jewel socket.
#[derive(Clone, Debug, Default)]
pub struct SubGraph {
    pub nodes: Vec<NodeId>,
    pub entrance_node: Option<NodeId>,
    pub parent_socket: NodeId,
    pub group_x: f64,
    pub group_y: f64,
    pub group_orbits: BTreeSet<usize>,
}

/// Cluster layouts from a character import (`charPassiveData.jewel_data`).
#[derive(Clone, Debug, Default)]
pub struct ImportedJewelData {
    pub subgraphs: Vec<ImportedSubgraph>,
}

#[derive(Clone, Debug, Default)]
pub struct ImportedSubgraph {
    pub groups: BTreeMap<String, ImportedSubgraphGroup>,
    pub nodes: BTreeMap<NodeId, ImportedSubgraphNode>,
}

#[derive(Clone, Debug, Default)]
pub struct ImportedSubgraphGroup {
    pub proxy: Option<NodeId>,
    pub nodes: Vec<NodeId>,
}

#[derive(Clone, Debug, Default)]
pub struct ImportedSubgraphNode {
    pub group: String,
    pub orbit_index: usize,
    pub is_mastery: bool,
}

struct Imported {
    groups: BTreeMap<String, ImportedSubgraphGroup>,
    nodes: BTreeMap<NodeId, ImportedSubgraphNode>,
}

impl PassiveSpec {
    /// `PassiveSpec:PostLoad`.
    pub fn post_load(&mut self) {
        self.build_cluster_jewel_graphs();
    }

    /// Removes and regenerates every cluster jewel subgraph, keeping allocations of
    /// regenerated nodes.
    pub fn build_cluster_jewel_graphs(&mut self) {
        for sub_graph in std::mem::take(&mut self.sub_graphs).into_values() {
            for id in &sub_graph.nodes {
                self.nodes.remove(id);
                if self.alloc_nodes.remove(id) && !self.ignore_allocating_subgraph {
                    self.alloc_subgraph_nodes.push(*id);
                }
            }
            if let (Some(entrance), Some(parent)) = (sub_graph.entrance_node, self.nodes.get_mut(&sub_graph.parent_socket))
                && let Some(index) = parent.linked.iter().position(|&l| l == entrance) {
                    parent.linked.remove(index);
                }
        }
        self.ignore_allocating_subgraph = false;

        let mut imported = Imported { groups: BTreeMap::new(), nodes: BTreeMap::new() };
        for sub in self.jewel_data.iter().flat_map(|d| d.subgraphs.iter()) {
            imported.groups.extend(sub.groups.clone());
            imported.nodes.extend(sub.nodes.clone());
        }
        let sockets: Vec<NodeId> = self.tree.sockets.iter().copied().collect();
        for socket in sockets {
            let large = self.tree.nodes.get(&socket).and_then(|n| n.expansion_jewel.as_ref()).is_some_and(|e| e.size == 2);
            let Some(jewel) = self.jewels.get(&socket).and_then(|&i| self.get_jewel(i)) else { continue };
            if large && jewel.jewel_data.as_ref().is_some_and(|d| d.cluster_jewel_valid) && self.nodes.contains_key(&socket) {
                self.build_subgraph(&jewel, socket, None, 0, &imported);
            }
        }

        for id in std::mem::take(&mut self.alloc_subgraph_nodes) {
            let Some(node) = self.nodes.get_mut(&id) else { continue };
            node.alloc = true;
            if self.alloc_nodes.insert(id) {
                self.alloc_extended_nodes.push(id);
            }
        }
        self.build_all_depends_and_paths();
    }

    fn build_subgraph(&mut self, jewel: &JewelItem, parent_socket: NodeId, id: Option<NodeId>, up_size: u32, imported: &Imported) {
        let (Some(cluster), Some(data)) = (jewel.cluster_jewel.as_ref(), jewel.jewel_data.as_ref()) else { return };
        let Some(expansion) = self.nodes[&parent_socket].base.expansion_jewel.clone() else { return };
        let mut id = id.unwrap_or(SUBGRAPH_ID_BASE);
        match expansion.size {
            2 => id += expansion.index << 6,
            1 => id += expansion.index << 9,
            _ => {}
        }
        let node_id = id + (cluster.size_index << 4);

        let tree = self.tree.clone();
        let Some(mut proxy_node) = expansion.proxy.and_then(|p| tree.nodes.get(&p)).cloned() else { return };
        let Some(group) = proxy_node.group.and_then(|g| tree.group(g)) else { return };
        let mut sub_graph = SubGraph { parent_socket, group_x: group.x, group_y: group.y, ..Default::default() };
        let mut proxy_group = proxy_node.group;
        let proxy = expansion.proxy;

        if let Some(keystone_name) = &data.cluster_jewel_keystone {
            let Some(keystone) = tree.cluster_node_map.get(keystone_name).and_then(|k| tree.nodes.get(k)) else { return };
            let mut node = generated_node(NodeType::Keystone, node_id, &keystone.content.dn, (*keystone.content.sd).clone(), 0, 1);
            node.content.icon = keystone.content.icon.clone();
            node.expansion_skill = true;
            tree.process_node(&mut node, group.x, group.y, self.ctx.parser.as_ref());
            sub_graph.nodes.push(node_id);
            sub_graph.entrance_node = Some(node_id);
            let alloc = self.in_imported_allocation(&node, proxy, imported);
            self.insert_subgraph_node(node, &[parent_socket]);
            self.node_mut(parent_socket).linked.push(node_id);
            if alloc {
                self.alloc_subgraph_nodes.push(node_id);
                self.alloc_extended_nodes.push(node_id);
            }
            self.sub_graphs.insert(node_id, sub_graph);
            return;
        }

        let mut group_size = expansion.size;
        let mut up_size = up_size;
        while cluster.size_index < group_size {
            let Some(socket) = find_socket(&tree, proxy_group, 1).or_else(|| find_socket(&tree, proxy_group, 0)) else { return };
            let Some(next) = socket.expansion_jewel.as_ref().and_then(|e| e.proxy).and_then(|p| tree.nodes.get(&p)).cloned() else { return };
            group_size = socket.expansion_jewel.as_ref().map_or(0, |e| e.size);
            proxy_group = next.group;
            proxy_node = next;
            up_size += 1;
        }

        let node_orbit = cluster.size_index as usize + 1;
        sub_graph.group_orbits.insert(node_orbit);
        let Some(notables) = self.sorted_cluster_notables(data) else { return };
        let skill = data.cluster_jewel_skill.as_ref().and_then(|s| cluster.skills.get(s)).cloned().unwrap_or_else(nothingness);
        let socket_count = data.cluster_jewel_socket_count_override.or(data.cluster_jewel_socket_count).unwrap_or(0);
        let notable_count = notables.len() as u32;
        let node_count = data.cluster_jewel_node_count.unwrap_or(socket_count + notable_count + data.cluster_jewel_nothingness_count.unwrap_or(0));
        let small_count = node_count.saturating_sub(socket_count + notable_count);

        let mut generated: Vec<TreeNode> = Vec::new();
        if let Some(icon) = &skill.mastery_icon {
            sub_graph.group_orbits.insert(0);
            let mut node = generated_node(NodeType::Mastery, node_id + 12, "Nothingness", Vec::new(), 0, 0);
            node.content.icon = Some(icon.clone());
            generated.push(node);
        }
        // Nodes placed on the ring, keyed by cluster-relative index.
        let mut ring: BTreeMap<u32, TreeNode> = BTreeMap::new();
        let make_jewel = |ring: &mut BTreeMap<u32, TreeNode>, node_index: u32, jewel_index: u32| {
            let socket = find_socket(&tree, proxy_group, jewel_index)?;
            let mut node = generated_node(NodeType::Socket, socket.id, &socket.content.dn, Vec::new(), node_orbit, node_index as usize);
            node.content.icon = socket.content.icon.clone();
            node.expansion_jewel = socket.expansion_jewel.clone();
            ring.insert(node_index, node);
            Some(())
        };
        if cluster.size == "Large" && socket_count == 1 {
            make_jewel(&mut ring, 6, 1);
        } else {
            for (i, jewel_index) in [0, 2, 1].into_iter().enumerate().take(socket_count as usize) {
                let Some(&node_index) = cluster.socket_indicies.get(i) else { break };
                make_jewel(&mut ring, node_index, jewel_index);
            }
        }

        let notable_indices = notable_slots(cluster, &ring, socket_count, notable_count, node_count);
        for (base, &node_index) in notables.iter().zip(&notable_indices) {
            let mut node = generated_node(NodeType::Notable, node_id + node_index, &base.content.dn, (*base.content.sd).clone(), node_orbit, node_index as usize);
            node.content.icon = base.content.icon.clone();
            node.expansion_skill = true;
            ring.insert(node_index, node);
        }
        let small_indices = small_slots(cluster, &ring, small_count, node_count);
        for &node_index in small_indices.iter().take(small_count as usize) {
            let mut sd = skill.stats.clone();
            sd.extend(data.cluster_jewel_added_mods.iter().cloned());
            let mut node = generated_node(NodeType::Normal, node_id + node_index, &skill.name, sd, node_orbit, node_index as usize);
            node.content.icon = skill.icon.clone();
            node.expansion_skill = true;
            ring.insert(node_index, node);
        }
        let Some(entrance) = ring.get(&0).map(|n| n.id) else { return };
        sub_graph.entrance_node = Some(entrance);

        // Cluster indices are relative to `totalIndicies`; tree positions use the proxy orbit's `skillsPerOrbit`.
        let tree_per_orbit = tree.constants.skills_per_orbit.get(proxy_node.orbit).copied().unwrap_or(0);
        let total = cluster.total_indicies.max(1);
        let proxy_offset = translate_oidx(proxy_node.orbit_index as u32, tree_per_orbit, total);
        for node in ring.values_mut() {
            node.orbit_index = translate_oidx((node.orbit_index as u32 + proxy_offset) % total, total, tree_per_orbit) as usize;
        }

        let mut links: Vec<(NodeId, NodeId)> = Vec::new();
        let ring_ids: Vec<NodeId> = (0..cluster.total_indicies).filter_map(|i| ring.get(&i).map(|n| n.id)).collect();
        for pair in ring_ids.windows(2) {
            links.push((pair[1], pair[0]));
        }
        if let (Some(&first), Some(&last)) = (ring_ids.first(), ring_ids.last())
            && first != last && cluster.size != "Small" {
                links.push((first, last));
            }
        generated.extend(ring.into_values());

        let parser = self.ctx.parser.clone();
        let mut new_sockets = Vec::new();
        for mut node in generated {
            tree.process_node(&mut node, sub_graph.group_x, sub_graph.group_y, parser.as_ref());
            if let Some(inc) = data.cluster_jewel_inc_effect.filter(|_| node.node_type == NodeType::Normal) {
                node.content.mod_list.push(Mod::new("PassiveSkillEffect", ModType::Inc, inc));
            }
            sub_graph.nodes.push(node.id);
            let neighbours: Vec<NodeId> = links.iter().filter_map(|&(a, b)| if a == node.id { Some(b) } else if b == node.id { Some(a) } else { None }).collect();
            let alloc = self.in_imported_allocation(&node, proxy, imported);
            if node.node_type == NodeType::Socket {
                new_sockets.push(node.id);
            }
            let id = node.id;
            self.insert_subgraph_node(node, &neighbours);
            if id == entrance {
                self.node_mut(id).linked.push(parent_socket);
                self.node_mut(parent_socket).linked.push(id);
            }
            if alloc {
                self.alloc_subgraph_nodes.push(id);
            }
        }
        self.sub_graphs.insert(node_id, sub_graph);
        for socket in new_sockets {
            let Some(jewel) = self.jewels.get(&socket).and_then(|&i| self.get_jewel(i)) else { continue };
            if jewel.jewel_data.as_ref().is_some_and(|d| d.cluster_jewel_valid) {
                self.build_subgraph(&jewel, socket, Some(id), up_size, imported);
            }
        }
    }

    /// Notables named by the jewel, in `notableSortOrder`; `None` when one is missing from this tree.
    fn sorted_cluster_notables(&self, data: &JewelData) -> Option<Vec<Arc<TreeNode>>> {
        let mut list = Vec::new();
        for name in &data.cluster_jewel_notables {
            let node = self.tree.cluster_node_map.get(name).and_then(|id| self.tree.nodes.get(id))?;
            list.push(node.clone());
        }
        list.sort_by_key(|n| self.ctx.items.cluster_notable_sort_order(&n.content.dn).unwrap_or(u32::MAX));
        Some(list)
    }

    fn insert_subgraph_node(&mut self, node: TreeNode, linked: &[NodeId]) {
        let id = node.id;
        let mut spec_node = SpecNode::new(Arc::new(node));
        spec_node.linked = linked.to_vec();
        self.nodes.insert(id, spec_node);
    }

    /// Whether an imported character had this generated node allocated (`addToAllocatedSubgraphNodes`).
    fn in_imported_allocation(&self, node: &TreeNode, proxy: Option<NodeId>, imported: &Imported) -> bool {
        let Some((group_id, group)) = imported.groups.iter().find(|(_, g)| g.proxy.is_some() && g.proxy == proxy) else { return false };
        let Some((&id, _)) = imported.nodes.iter().find(|(_, d)| &d.group == group_id && d.orbit_index == node.orbit_index && !d.is_mastery) else {
            return false;
        };
        group.nodes.contains(&id) && self.extended_hashes.contains(&id)
    }
}

fn generated_node(node_type: NodeType, id: NodeId, dn: &str, sd: Vec<String>, orbit: usize, orbit_index: usize) -> TreeNode {
    TreeNode { id, name: dn.to_string(), node_type, orbit, orbit_index, content: NodeContent::new(dn, sd), ..Default::default() }
}

fn nothingness() -> ClusterSkill {
    ClusterSkill {
        name: "Nothingness".into(),
        icon: Some("Art/2DArt/SkillIcons/passives/MasteryBlank.png".into()),
        stats: Vec::new(),
        mastery_icon: None,
    }
}

fn find_socket(tree: &crate::tree::PassiveTree, group: Option<usize>, index: u32) -> Option<Arc<TreeNode>> {
    let group = tree.group(group?)?;
    group
        .nodes
        .iter()
        .filter_map(|id| tree.nodes.get(id))
        .find(|n| n.expansion_jewel.as_ref().is_some_and(|e| e.index == index))
        .cloned()
}

fn notable_slots(cluster: &ClusterJewel, ring: &BTreeMap<u32, TreeNode>, socket_count: u32, notable_count: u32, node_count: u32) -> Vec<u32> {
    let mut out = Vec::new();
    for &index in &cluster.notable_indicies {
        if out.len() as u32 == notable_count {
            break;
        }
        let mut index = index;
        if cluster.size == "Medium" {
            if socket_count == 0 && notable_count == 2 {
                index = match index {
                    6 => 4,
                    10 => 8,
                    i => i,
                };
            } else if node_count == 4 {
                index = match index {
                    10 => 9,
                    2 => 3,
                    i => i,
                };
            }
        }
        if !ring.contains_key(&index) {
            out.push(index);
        }
    }
    out.sort_unstable();
    out
}

fn small_slots(cluster: &ClusterJewel, ring: &BTreeMap<u32, TreeNode>, small_count: u32, node_count: u32) -> Vec<u32> {
    let mut out = Vec::new();
    for &index in &cluster.small_indicies {
        if out.len() as u32 == small_count {
            break;
        }
        let mut index = index;
        if cluster.size == "Medium" {
            if node_count == 5 && index == 4 {
                index = 3;
            } else if node_count == 4 {
                index = match index {
                    8 => 9,
                    4 => 3,
                    i => i,
                };
            }
        }
        if !ring.contains_key(&index) {
            out.push(index);
        }
    }
    out
}

/// Maps an orbit index between 12- and 16-node orbits (skilltree-export 3.17 README).
fn translate_oidx(src: u32, src_per_orbit: u32, dest_per_orbit: u32) -> u32 {
    const TO_16: [u32; 12] = [0, 1, 3, 4, 5, 7, 8, 9, 11, 12, 13, 15];
    const TO_12: [u32; 16] = [0, 1, 1, 2, 3, 4, 4, 5, 6, 7, 7, 8, 9, 10, 10, 11];
    match (src_per_orbit, dest_per_orbit) {
        (a, b) if a == b => src,
        (12, 16) => TO_16.get(src as usize).copied().unwrap_or(0),
        (16, 12) => TO_12.get(src as usize).copied().unwrap_or(0),
        _ => (src * dest_per_orbit).checked_div(src_per_orbit).unwrap_or(0),
    }
}
