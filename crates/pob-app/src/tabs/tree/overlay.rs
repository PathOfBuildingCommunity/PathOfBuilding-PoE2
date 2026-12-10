//! What the tree view paints on top of the plain allocation state: the comparison with
//! another spec (`PassiveTreeView.compareSpec`) and the node power heat map.

use std::collections::HashMap;
use std::sync::Arc;

use eframe::egui::Color32;
use pob_build::BuildDocument;
use pob_tree::spec::JewelItem;
use pob_tree::{NodeId, NodeType, PassiveSpec, SpecNode};

use super::power::{PowerMax, PowerResults};

/// The allocation state of one node of the compared spec.
#[derive(Clone, Debug, PartialEq)]
pub struct CompareNode {
    pub alloc: bool,
    pub alloc_mode: u8,
    pub sd: Vec<String>,
}

/// A jewel of the compared spec (`GetCompareJewel`) with its radius in that spec.
#[derive(Clone, Debug, PartialEq)]
pub struct CompareJewel {
    pub item: Arc<JewelItem>,
    /// `compareSpec:GetJewelRadiusIndex(jewel)`.
    pub radius_index: Option<usize>,
}

/// A snapshot of the spec the tree is compared against, and the raw text of its jewels.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CompareSpec {
    pub nodes: HashMap<NodeId, CompareNode>,
    pub jewels: HashMap<NodeId, String>,
    pub jewel_items: HashMap<NodeId, CompareJewel>,
}

impl CompareSpec {
    /// `jewel_raw` resolves an item id of the spec's build to its raw text.
    pub fn new(spec: &PassiveSpec, jewel_raw: impl Fn(u32) -> Option<String>) -> Self {
        let nodes = spec.nodes.values().map(|n| (n.id(), CompareNode { alloc: n.alloc, alloc_mode: n.alloc_mode, sd: n.sd().to_vec() })).collect();
        let jewels = spec.jewels.iter().filter_map(|(socket, item)| jewel_raw(*item).map(|raw| (*socket, raw))).collect();
        let jewel_items = spec
            .jewels
            .iter()
            .filter_map(|(socket, item)| spec.get_jewel(*item).map(|item| (*socket, CompareJewel { radius_index: spec.get_jewel_radius_index(&item), item })))
            .collect();
        Self { nodes, jewels, jewel_items }
    }
}

/// The raw text of item `id` in a build document.
pub fn item_raw(doc: &BuildDocument, id: u32) -> Option<String> {
    doc.items.items.iter().find(|i| i.id == Some(id as f64)).map(|i| i.raw.clone())
}

/// `PassiveTreeViewClass:GetCompareNodeColor`: green for nodes only the compared spec has,
/// red for nodes only this one has, blue for a different weapon set, mastery choice or jewel.
pub fn compare_node_color(node: &SpecNode, other: Option<&CompareNode>, own_jewel: Option<&str>, other_jewel: Option<&str>) -> Color32 {
    let Some(other) = other else { return Color32::WHITE };
    if other.alloc && !node.alloc {
        return Color32::from_rgb(0, 255, 0);
    }
    if !other.alloc && node.alloc {
        return Color32::from_rgb(255, 0, 0);
    }
    let both = other.alloc && node.alloc;
    let blue = both
        && (node.alloc_mode != other.alloc_mode
            || (node.node_type() == NodeType::Mastery && node.sd() != other.sd.as_slice())
            || (node.node_type() == NodeType::Socket && own_jewel != other_jewel));
    if blue { Color32::from_rgb(0, 0, 255) } else { Color32::WHITE }
}

/// Whether the compared spec draws the connector between two nodes as active.
pub fn compare_connector_active(spec: &CompareSpec, a: NodeId, b: NodeId) -> Option<bool> {
    let (n1, n2) = (spec.nodes.get(&a)?, spec.nodes.get(&b)?);
    let (m1, m2) = (n1.alloc_mode, n2.alloc_mode);
    Some(n1.alloc && n2.alloc && (m1 == 0 || m2 == 0 || m1 == m2))
}

/// The heat map's data for one frame.
pub struct HeatMap<'a> {
    pub results: &'a PowerResults,
    pub max: &'a PowerMax,
    /// A single stat is shown (red/green/blue by theme) rather than offence and defence.
    pub single: bool,
    pub theme: &'a str,
}

impl HeatMap<'_> {
    /// The base artwork tint of an unallocated node.
    pub fn color(&self, id: NodeId) -> Color32 {
        let power = self.results.nodes.get(&id);
        if self.single {
            let stat = power.and_then(|p| p.single_stat).unwrap_or(0.0).max(0.0);
            let col = channel(stat, self.max.single_stat);
            return match self.theme {
                "RED/GREEN" => rgb(0.0, col, 0.0),
                "GREEN/BLUE" => rgb(0.0, 0.0, col),
                _ => rgb(col, 0.0, 0.0),
            };
        }
        let offence = power.and_then(|p| p.offence).unwrap_or(0.0).max(0.0);
        let defence = power.and_then(|p| p.defence).unwrap_or(0.0).max(0.0);
        let dps = channel(offence, self.max.offence);
        let def = channel(defence, self.max.defence);
        let mix = ((dps - 0.5).max(0.0) + (def - 0.5).max(0.0)) / 2.0;
        match self.theme {
            "RED/GREEN" => rgb(dps, def, mix),
            "GREEN/BLUE" => rgb(mix, dps, def),
            _ => rgb(dps, mix, def),
        }
    }
}

/// `(value / max * 1.5) ^ 0.5`, which SimpleGraphic clamps to a colour channel.
fn channel(value: f64, max: f64) -> f32 {
    let c = (value / max * 1.5).powf(0.5);
    if c.is_nan() { 0.0 } else { c.clamp(0.0, 1.0) as f32 }
}

fn rgb(r: f32, g: f32, b: f32) -> Color32 {
    Color32::from_rgb((r * 255.0).round() as u8, (g * 255.0).round() as u8, (b * 255.0).round() as u8)
}
