//! Jewel lookups and radius queries used by allocation and dependency tracking.

use std::collections::BTreeSet;
use std::sync::Arc;

use pob_core::Value;

use super::{ItemId, JewelItem, PassiveSpec};
use crate::node::{NodeId, NodeType};

/// An `AllocateFromNodeRadius` mod value: nodes of the `to` types within `radius_index` of an
/// allocated `from` node can be allocated without a connection.
#[derive(Clone, Debug, PartialEq)]
pub struct IntuitiveLeapMap {
    pub from: String,
    pub radius_index: usize,
    pub to: Vec<String>,
}

impl IntuitiveLeapMap {
    pub fn from_value(v: &Value) -> Option<Self> {
        let t = v.as_table()?;
        Some(Self {
            from: t.get("from")?.as_str()?.to_string(),
            radius_index: t.get("radiusIndex")?.as_num()? as usize,
            to: t.get("to")?.as_table()?.seq.iter().filter_map(|v| v.as_str().map(str::to_string)).collect(),
        })
    }

    pub fn allows(&self, node_type: NodeType) -> bool {
        self.to.iter().any(|t| t == node_type.as_str())
    }
}

impl PassiveSpec {
    /// `PassiveSpec:GetJewel`: the item, if it exists and is a jewel.
    pub fn get_jewel(&self, item_id: ItemId) -> Option<Arc<JewelItem>> {
        if item_id == 0 {
            return None;
        }
        self.ctx.items.item(item_id).filter(|i| i.jewel_data.is_some())
    }

    /// `PassiveSpec:GetJewelRadiusIndex`: accounts for Time-Lost radius upgrades from allocated passives.
    pub fn get_jewel_radius_index(&self, item: &JewelItem) -> Option<usize> {
        let index = item.jewel_radius_index;
        let upgradable = item.base_sub_type.as_deref() == Some("Radius") && item.rarity != "UNIQUE" && item.rarity != "RELIC";
        if index.is_some() && upgradable {
            return self.tree.jewel_radii.resolve_time_lost_radius_index(index, self.time_lost_jewel_radius_increase);
        }
        index
    }

    /// `PassiveSpec:NodesInIntuitiveLeapLikeRadius`: allocated nodes held by the jewel in socket `id`.
    pub fn nodes_in_intuitive_leap_like_radius(&self, id: NodeId) -> Vec<NodeId> {
        let mut result = Vec::new();
        let Some(&item_id) = self.jewels.get(&id).filter(|&&i| i > 0) else { return result };
        let Some(item) = self.get_jewel(item_id) else { return result };
        let Some(data) = item.jewel_data.as_ref() else { return result };
        let radius_index = item.jewel_radius_index.unwrap_or(0);
        if data.intuitive_leap_like
            && let Some(set) = self.nodes.get(&id).and_then(|n| n.base.nodes_in_radius(radius_index)) {
                result.extend(set.iter().copied().filter(|n| self.is_allocated(*n)));
            }
        if data.from_nothing_keystone {
            for name in &data.from_nothing_keystones {
                let Some(&keystone) = self.tree.keystone_map.get(name) else { continue };
                if let Some(set) = self.tree.keystone_nodes_in_radius(keystone, radius_index) {
                    result.extend(set.iter().copied().filter(|n| self.is_allocated(*n)));
                }
            }
        }
        result
    }

    /// `PassiveSpec:NodeInKeystoneRadius`: whether `node_id` is within the radius of any keystone
    /// named in `keystone_names` (lowercase).
    pub fn node_in_keystone_radius(&self, keystone_names: &BTreeSet<String>, node_id: NodeId, radius_index: usize) -> bool {
        self.nodes.values().any(|n| {
            n.node_type() == NodeType::Keystone
                && keystone_names.contains(&n.base.name.to_ascii_lowercase())
                && n.base.nodes_in_radius(radius_index).is_some_and(|set| set.contains(&node_id))
        })
    }
}
