//! Timeless jewel replacement nodes (`Data/TimelessJewelData/LegionPassives`).

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};

use crate::node::{NodeContent, NodeType};
use crate::raw::{RawLegion, RawLegionNode, RawLegionStat};
use crate::stats::{StatParser, process_stats};

#[derive(Clone, Debug, PartialEq)]
pub struct LegionStat {
    pub fmt: String,
    pub index: u32,
    pub min: f64,
    pub max: f64,
}

#[derive(Clone, Debug)]
pub struct LegionNode {
    pub id: String,
    pub node_type: NodeType,
    pub content: NodeContent,
    pub sorted_stats: Vec<String>,
    pub stats: BTreeMap<String, LegionStat>,
}

#[derive(Clone, Debug, Default)]
pub struct LegionData {
    /// Lua index `i` is `nodes[i - 1]`.
    pub nodes: Vec<LegionNode>,
    /// Unprocessed stat additions.
    pub additions: Vec<LegionNode>,
}

impl LegionData {
    pub fn load(path: &Path, parser: &dyn StatParser) -> Result<Self> {
        let text = std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        let raw: RawLegion = serde_json::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
        let nodes = raw
            .nodes
            .into_iter()
            .map(|n| {
                let node_type = legion_node_type(&n);
                let mut node = convert(n, node_type);
                process_stats(&mut node.content, node_type, &node.id, parser, 1);
                node
            })
            .collect();
        let additions = raw.additions.into_iter().map(|n| convert(n, NodeType::Normal)).collect();
        Ok(Self { nodes, additions })
    }

    pub fn find(&self, id: &str) -> Option<usize> {
        self.nodes.iter().position(|n| n.id == id)
    }
}

fn legion_node_type(n: &RawLegionNode) -> NodeType {
    if n.m {
        NodeType::Mastery
    } else if n.ks {
        NodeType::Keystone
    } else if n.notable {
        NodeType::Notable
    } else {
        NodeType::Normal
    }
}

fn convert(n: RawLegionNode, node_type: NodeType) -> LegionNode {
    let mut content = NodeContent::new(n.dn, n.sd);
    content.icon = n.icon;
    LegionNode {
        id: n.id,
        node_type,
        content,
        sorted_stats: n.sorted_stats,
        stats: n.stats.into_iter().map(|(k, v)| (k, legion_stat(v))).collect(),
    }
}

fn legion_stat(s: RawLegionStat) -> LegionStat {
    LegionStat { fmt: s.fmt, index: s.index, min: s.min, max: s.max }
}
