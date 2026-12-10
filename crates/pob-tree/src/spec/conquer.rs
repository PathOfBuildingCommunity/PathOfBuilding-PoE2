//! Timeless jewel conquests (`conqueredBy` handling in `BuildAllDependsAndPaths`).

use super::PassiveSpec;
use crate::node::{NodeId, NodeType};

const ATTRIBUTE_NAMES: [&str; 4] = ["Dexterity", "Intelligence", "Strength", "Attribute"];
/// `legionNodes[201]` in Lua.
const ABYSS_SMALL_TRIBUTE_INDEX: usize = 200;

impl PassiveSpec {
    /// Replaces or extends a node conquered by a timeless jewel. Only keystones and Abyss
    /// small passives are implemented; notables and other conquerors await seed data.
    pub(super) fn apply_conquest(&mut self, id: NodeId) {
        let Some(conquered_by) = self.nodes[&id].conquered_by.clone() else { return };
        let tree = self.tree.clone();
        match self.nodes[&id].node_type() {
            NodeType::Keystone => {
                let match_id = format!("{}_keystone_{}", conquered_by.conqueror.kind, conquered_by.conqueror.id);
                if let Some(legion) = tree.legion.nodes.iter().find(|n| n.id == match_id) {
                    self.replace_node(id, &legion.content);
                }
            }
            NodeType::Normal if conquered_by.conqueror.kind == "abyss" => {
                if ATTRIBUTE_NAMES.contains(&self.nodes[&id].dn()) {
                    self.node_addition_or_replacement_from_string(id, " \n+3 to Tribute", false);
                } else if let Some(legion) = tree.legion.nodes.get(ABYSS_SMALL_TRIBUTE_INDEX) {
                    self.replace_node(id, &legion.content);
                }
            }
            _ => {}
        }
        self.reconnect_node_to_class_start(id);
    }
}
