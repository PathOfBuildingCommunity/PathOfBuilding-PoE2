//! `PassiveSpec`: node allocation, pathing and persistence for one passive tree spec.

mod alloc;
mod class;
mod cluster;
mod conquer;
mod context;
mod depends;
mod granted;
mod jewels;
mod overrides;
mod paths;
mod persist;
mod url;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::node::{NodeContent, NodeId, NodeType, TreeNode};
use crate::tree::PassiveTree;

pub use alloc::{AllocCounts, AllocationPath};
pub use cluster::{ImportedJewelData, ImportedSubgraph, ImportedSubgraphGroup, ImportedSubgraphNode, SubGraph};
pub use context::{
    ClusterJewel, ClusterSkill, ConqueredBy, Conqueror, GrantedPassive, ItemId, ItemSlot, JewelData, JewelItem, NoItems, SpecContext, SpecItems,
    TreeSource, jewel_fits_socket,
};
pub use granted::GrantedSlotOverride;
pub use jewels::IntuitiveLeapMap;
pub use persist::{NodeListImport, SpecUndoState, XmlElement, XmlNode};

/// `pathDist` of nodes that no root reaches.
pub const UNREACHABLE_DIST: u32 = 1000;

/// A node of the spec's own copy of the tree (`spec.nodes[id]`), layered over the tree node.
#[derive(Clone, Debug)]
pub struct SpecNode {
    pub base: Arc<TreeNode>,
    /// Neighbours present in this spec.
    pub linked: Vec<NodeId>,
    pub content: NodeContent,
    pub alloc: bool,
    /// 0 for normal points, 1 or 2 for a weapon set.
    pub alloc_mode: u8,
    /// Set while granted for free by an item (`isFreeAllocate` on the spec node).
    pub granted_free_allocate: bool,
    pub is_granted_passive: bool,
    /// Allocated nodes that are only connected through this node (itself first when allocated).
    pub depends: Vec<NodeId>,
    pub intuitive_leap_likes_affecting: Vec<NodeId>,
    pub conquered_by: Option<ConqueredBy>,
    pub connected_to_start: bool,
    pub distance_to_class_start: u32,
    /// Unallocated nodes to allocate to reach this node, starting with the node itself.
    pub path: Option<Vec<NodeId>>,
    pub path_dist: u32,
    pub path_root: Option<NodeId>,
    pub all_mastery_options: bool,
    pub(crate) visited: bool,
}

impl SpecNode {
    pub fn new(base: Arc<TreeNode>) -> Self {
        Self {
            content: base.content.clone(),
            base,
            linked: Vec::new(),
            alloc: false,
            alloc_mode: 0,
            granted_free_allocate: false,
            is_granted_passive: false,
            depends: Vec::new(),
            intuitive_leap_likes_affecting: Vec::new(),
            conquered_by: None,
            connected_to_start: false,
            distance_to_class_start: 0,
            path: None,
            path_dist: UNREACHABLE_DIST,
            path_root: None,
            all_mastery_options: false,
            visited: false,
        }
    }

    pub fn id(&self) -> NodeId {
        self.base.id
    }

    pub fn node_type(&self) -> NodeType {
        self.base.node_type
    }

    pub fn ascendancy_name(&self) -> Option<&str> {
        self.base.ascendancy_name.as_deref()
    }

    pub fn dn(&self) -> &str {
        &self.content.dn
    }

    pub fn sd(&self) -> &[String] {
        &self.content.sd
    }

    pub fn is_free_allocate(&self) -> bool {
        self.base.is_free_allocate || self.granted_free_allocate
    }

    /// Keystones and jewel sockets are always global, so weapon set allocation cannot path through them.
    pub(crate) fn is_unalloc_global(&self) -> bool {
        !self.alloc && (matches!(self.node_type(), NodeType::Keystone | NodeType::Socket) || self.base.contain_jewel_socket)
    }
}

pub struct PassiveSpec {
    pub tree: Arc<PassiveTree>,
    pub tree_version: String,
    pub title: Option<String>,
    pub nodes: BTreeMap<NodeId, SpecNode>,
    pub alloc_nodes: BTreeSet<NodeId>,
    /// Allocated nodes whose name changed when converting from an older tree; deallocated on the next rebuild.
    pub ignored_nodes: BTreeMap<NodeId, String>,
    pub ignore_allocating_subgraph: bool,
    /// 0 for normal points, 1 or 2 for a weapon set.
    pub alloc_mode: u8,
    pub intuitive_leap_like_nodes: Vec<IntuitiveLeapMap>,
    pub alloc_subgraph_nodes: Vec<NodeId>,
    pub alloc_extended_nodes: Vec<NodeId>,
    /// Socket node id -> item id.
    pub jewels: BTreeMap<NodeId, ItemId>,
    pub sub_graphs: BTreeMap<NodeId, SubGraph>,
    pub mastery_selections: BTreeMap<NodeId, u32>,
    /// Chosen attribute variants, keyed by node id.
    pub hash_overrides: BTreeMap<NodeId, NodeContent>,
    pub node_notes: BTreeMap<NodeId, String>,
    pub cur_class_id: Option<u32>,
    pub cur_class_name: String,
    pub cur_ascend_class_id: Option<usize>,
    pub cur_ascend_class_name: String,
    pub cur_ascend_class_base_name: Option<String>,
    pub cur_secondary_ascend_class_id: Option<usize>,
    pub cur_secondary_ascend_class_name: Option<String>,
    /// Attribute picked for attribute nodes allocated along a path (1 = Str, 2 = Dex, 3 = Int).
    pub attribute_index: Option<usize>,
    pub time_lost_jewel_radius_increase: f64,
    /// Switch option id -> spec node id.
    pub switchable_nodes: BTreeMap<NodeId, NodeId>,
    pub allocated_mastery_count: u32,
    pub allocated_notable_count: u32,
    pub allocated_smith_body_armour_node_count: u32,
    pub allocated_mastery_types: BTreeMap<String, u32>,
    pub allocated_mastery_type_count: u32,
    /// Cluster jewel layouts from a character import (`spec.jewel_data`).
    pub jewel_data: Option<ImportedJewelData>,
    /// Imported cluster node hashes (`spec.extended_hashes`).
    pub extended_hashes: Vec<NodeId>,
    pub ctx: SpecContext,
}

impl PassiveSpec {
    /// `new("PassiveSpec", build, treeVersion)`: an empty spec of the tree's default class.
    pub fn new(tree: Arc<PassiveTree>, ctx: SpecContext) -> Self {
        let mut spec = Self::empty(tree, ctx);
        spec.init(None);
        if let Some(&dex) = spec.tree.constants.classes.get("DexClass") {
            spec.select_class(dex);
        }
        spec
    }

    fn empty(tree: Arc<PassiveTree>, ctx: SpecContext) -> Self {
        Self {
            tree_version: tree.tree_version.clone(),
            tree,
            title: None,
            nodes: BTreeMap::new(),
            alloc_nodes: BTreeSet::new(),
            ignored_nodes: BTreeMap::new(),
            ignore_allocating_subgraph: false,
            alloc_mode: 0,
            intuitive_leap_like_nodes: Vec::new(),
            alloc_subgraph_nodes: Vec::new(),
            alloc_extended_nodes: Vec::new(),
            jewels: BTreeMap::new(),
            sub_graphs: BTreeMap::new(),
            mastery_selections: BTreeMap::new(),
            hash_overrides: BTreeMap::new(),
            node_notes: BTreeMap::new(),
            cur_class_id: None,
            cur_class_name: String::new(),
            cur_ascend_class_id: None,
            cur_ascend_class_name: String::new(),
            cur_ascend_class_base_name: None,
            cur_secondary_ascend_class_id: None,
            cur_secondary_ascend_class_name: None,
            attribute_index: None,
            time_lost_jewel_radius_increase: 0.0,
            switchable_nodes: BTreeMap::new(),
            allocated_mastery_count: 0,
            allocated_notable_count: 0,
            allocated_smith_body_armour_node_count: 0,
            allocated_mastery_types: BTreeMap::new(),
            allocated_mastery_type_count: 0,
            jewel_data: None,
            extended_hashes: Vec::new(),
            ctx,
        }
    }

    /// `PassiveSpec:Init(treeVersion, convert)`: rebuilds the node copies from `self.tree`.
    /// `previous` is the spec being converted, whose renamed allocated nodes get ignored.
    pub fn init(&mut self, previous: Option<&PassiveSpec>) {
        self.tree_version = self.tree.tree_version.clone();
        self.ignored_nodes.clear();
        self.ignore_allocating_subgraph = false;
        self.alloc_mode = 0;
        self.nodes = self
            .tree
            .nodes
            .values()
            .filter(|n| {
                let group_proxy = n.group.is_some_and(|g| self.tree.group_is_proxy(g));
                let expansion_child = n.expansion_jewel.as_ref().is_some_and(|e| e.parent.is_some());
                n.group.is_some() && !n.is_proxy && !group_proxy && !expansion_child
            })
            .map(|n| (n.id, SpecNode::new(n.clone())))
            .collect();
        let ids: Vec<NodeId> = self.nodes.keys().copied().collect();
        for id in ids {
            if let Some(prev) = previous.and_then(|p| p.nodes.get(&id).filter(|_| p.alloc_nodes.contains(&id)))
                && self.nodes[&id].base.name != prev.base.name {
                    self.ignored_nodes.insert(id, prev.base.name.clone());
                }
            let linked: Vec<NodeId> = self.nodes[&id].base.linked_ids.iter().copied().filter(|o| self.nodes.contains_key(o)).collect();
            self.nodes.get_mut(&id).unwrap().linked = linked;
        }
        self.intuitive_leap_like_nodes.clear();
        self.alloc_nodes.clear();
        self.alloc_subgraph_nodes.clear();
        self.alloc_extended_nodes.clear();
        self.jewels.clear();
        self.sub_graphs.clear();
        self.mastery_selections.clear();
        self.hash_overrides.clear();
        self.node_notes.clear();
    }

    pub fn node(&self, id: NodeId) -> Option<&SpecNode> {
        self.nodes.get(&id)
    }

    pub(crate) fn node_mut(&mut self, id: NodeId) -> &mut SpecNode {
        self.nodes.get_mut(&id).expect("spec node")
    }

    pub fn is_allocated(&self, id: NodeId) -> bool {
        self.nodes.get(&id).is_some_and(|n| n.alloc)
    }

    pub(crate) fn alloc_single(&mut self, id: NodeId, alloc_mode: u8) {
        let node = self.node_mut(id);
        node.alloc = true;
        node.alloc_mode = alloc_mode;
        self.alloc_nodes.insert(id);
    }

    /// Unallocates every node except class and ascendancy start nodes.
    pub fn reset_nodes(&mut self) {
        for (id, node) in self.nodes.iter_mut() {
            if !node.node_type().is_start() {
                node.alloc = false;
                self.alloc_nodes.remove(id);
            }
        }
        self.mastery_selections.clear();
    }
}
