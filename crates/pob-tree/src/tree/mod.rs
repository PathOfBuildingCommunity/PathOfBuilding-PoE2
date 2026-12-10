//! `PassiveTree`: the processed passive tree of one tree version.

mod load;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result};
use pob_data::GameData;

use crate::legion::{LegionData, LegionNode};
use crate::node::{NodeContent, NodeId, TreeNode};
use crate::radius::JewelRadii;
use crate::stats::{StatParser, process_stats};

#[derive(Clone, Debug, PartialEq)]
pub struct Ascendancy {
    pub id: Option<String>,
    pub name: String,
    pub internal_id: Option<String>,
    pub start_node_id: Option<NodeId>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TreeClass {
    pub integer_id: u32,
    pub name: String,
    pub base_str: f64,
    pub base_dex: f64,
    pub base_int: f64,
    /// Index 0 is the "None" ascendancy (`class.classes[0]` in Lua).
    pub ascendancies: Vec<Ascendancy>,
    pub start_node_id: Option<NodeId>,
}

impl TreeClass {
    pub fn ascendancy(&self, ascend_class_id: usize) -> Option<&Ascendancy> {
        self.ascendancies.get(ascend_class_id)
    }
}

/// `ascendNameMap` / `internalAscendNameMap` entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AscendRef {
    pub class_id: u32,
    pub ascend_class_id: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TreeGroup {
    pub x: f64,
    pub y: f64,
    pub orbits: Vec<u32>,
    pub nodes: Vec<NodeId>,
    pub is_proxy: bool,
    pub ascendancy_name: Option<String>,
    pub is_ascendancy_start: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TreeConstants {
    pub skills_per_orbit: Vec<u32>,
    pub orbit_radii: Vec<f64>,
    pub orbit_angles_by_orbit: Vec<Vec<f64>>,
    /// Class name constants such as `DexClass`.
    pub classes: BTreeMap<String, u32>,
    pub character_attributes: BTreeMap<String, u32>,
    pub pss_centre_inner_radius: f64,
}

/// A `keystoneMap` value: either a tree node or a legacy timeless jewel keystone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeystoneRef {
    Tree(NodeId),
    Legion(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub struct MasteryEffect {
    pub effect: u32,
    pub sd: Vec<String>,
}

pub struct PassiveTree {
    pub tree_version: String,
    pub tree: Option<String>,
    pub classes: BTreeMap<u32, TreeClass>,
    /// Lua index `i` is `alternate_ascendancies[i - 1]`.
    pub alternate_ascendancies: Option<Vec<Ascendancy>>,
    /// Indexed by Lua group index (slot 0 and missing groups are `None`).
    pub groups: Vec<Option<TreeGroup>>,
    pub nodes: BTreeMap<NodeId, Arc<TreeNode>>,
    pub jewel_slots: Vec<NodeId>,
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
    pub size: f64,
    pub constants: TreeConstants,
    pub class_name_map: BTreeMap<String, u32>,
    pub class_integer_id_map: BTreeMap<u32, u32>,
    pub ascend_name_map: BTreeMap<String, AscendRef>,
    pub internal_ascend_name_map: BTreeMap<String, AscendRef>,
    pub class_start_node_name_map: BTreeMap<String, NodeId>,
    pub class_notables: BTreeMap<String, Vec<String>>,
    pub ascendancy_map: BTreeMap<String, NodeId>,
    pub keystone_map: BTreeMap<String, KeystoneRef>,
    pub notable_map: BTreeMap<String, NodeId>,
    pub cluster_node_map: BTreeMap<String, NodeId>,
    pub sockets: BTreeSet<NodeId>,
    /// Never populated by the Lua tree loader; kept for the mastery code paths.
    pub mastery_effects: BTreeMap<u32, MasteryEffect>,
    pub legion: LegionData,
    pub jewel_radii: JewelRadii,
}

impl PassiveTree {
    /// `<data root>/tree/<version>.json`: the table `TreeData/<version>/tree.lua` returns,
    /// converted to JSON by `pob-export json`.
    pub fn default_tree_data_path(tree_version: &str) -> PathBuf {
        pob_data::paths::tree_data_file(tree_version)
    }

    /// Loads the tree data of `tree_version` from the data root, with the jewel radii and
    /// legion data from `data`.
    pub fn load(tree_version: &str, data: &GameData, parser: &dyn StatParser) -> Result<Self> {
        Self::load_from(&Self::default_tree_data_path(tree_version), tree_version, data, parser)
    }

    /// Loads the tree data JSON at `path`.
    pub fn load_from(path: &Path, tree_version: &str, data: &GameData, parser: &dyn StatParser) -> Result<Self> {
        let radii = JewelRadii::for_version(data, tree_version)?;
        let legion = LegionData::load(&data.dir.join("timeless_jewels/LegionPassives.json"), parser)?;
        load::build(path, tree_version, radii, legion, parser)
    }

    /// The tree data JSON at `path`.
    pub fn read_tree_data(path: &Path) -> Result<serde_json::Value> {
        let bytes = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
        serde_json::from_slice(&bytes).with_context(|| format!("parsing {}", path.display()))
    }

    pub fn node(&self, id: NodeId) -> Option<&Arc<TreeNode>> {
        self.nodes.get(&id)
    }

    pub fn class(&self, class_id: u32) -> Option<&TreeClass> {
        self.classes.get(&class_id)
    }

    pub fn group(&self, index: usize) -> Option<&TreeGroup> {
        self.groups.get(index).and_then(Option::as_ref)
    }

    pub fn group_is_proxy(&self, index: usize) -> bool {
        self.group(index).is_some_and(|g| g.is_proxy)
    }

    pub fn keystone_content(&self, keystone: KeystoneRef) -> Option<&NodeContent> {
        match keystone {
            KeystoneRef::Tree(id) => self.nodes.get(&id).map(|n| &n.content),
            KeystoneRef::Legion(i) => self.legion.nodes.get(i).map(|n| &n.content),
        }
    }

    /// Nodes within `radius_index` (1-based) of a keystone; legacy keystones have no radius data.
    pub fn keystone_nodes_in_radius(&self, keystone: KeystoneRef, radius_index: usize) -> Option<&BTreeSet<NodeId>> {
        let KeystoneRef::Tree(id) = keystone else { return None };
        self.nodes.get(&id)?.nodes_in_radius(radius_index)
    }

    pub fn keystone_id(&self, keystone: KeystoneRef) -> Option<NodeId> {
        match keystone {
            KeystoneRef::Tree(id) => Some(id),
            KeystoneRef::Legion(_) => None,
        }
    }

    pub fn legion_node(&self, index: usize) -> Option<&LegionNode> {
        self.legion.nodes.get(index)
    }

    /// `PassiveTree:ProcessNode` for nodes generated outside the tree data (cluster jewels):
    /// derives the position from the group and parses the node's stats.
    pub fn process_node(&self, node: &mut TreeNode, group_x: f64, group_y: f64, parser: &dyn StatParser) {
        self.position_node(node, group_x, group_y);
        process_stats(&mut node.content, node.node_type, &node.id.to_string(), parser, 1);
    }

    pub(crate) fn position_node(&self, node: &mut TreeNode, group_x: f64, group_y: f64) {
        let angle = self.constants.orbit_angles_by_orbit.get(node.orbit).and_then(|a| a.get(node.orbit_index)).copied();
        let radius = self.constants.orbit_radii.get(node.orbit).copied();
        let (Some(angle), Some(radius)) = (angle, radius) else { return };
        node.angle = Some(angle);
        node.x = Some(group_x + angle.sin() * radius);
        node.y = Some(group_y - angle.cos() * radius);
    }

    /// `PassiveTree:CalcOrbitAngles(nodesInOrbit)`, in radians.
    pub fn calc_orbit_angles(nodes_in_orbit: u32) -> Vec<f64> {
        let degrees: Vec<f64> = match nodes_in_orbit {
            16 => vec![0., 30., 45., 60., 90., 120., 135., 150., 180., 210., 225., 240., 270., 300., 315., 330.],
            40 => vec![
                0., 10., 20., 30., 40., 45., 50., 60., 70., 80., 90., 100., 110., 120., 130., 135., 140., 150., 160., 170., 180., 190.,
                200., 210., 220., 225., 230., 240., 250., 260., 270., 280., 290., 300., 310., 315., 320., 330., 340., 350.,
            ],
            n => (0..=n).map(|i| 360.0 * f64::from(i) / f64::from(n)).collect(),
        };
        degrees.into_iter().map(f64::to_radians).collect()
    }
}
