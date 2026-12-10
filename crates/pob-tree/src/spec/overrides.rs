//! Node content replacement: attribute choices, mastery effects and stat additions.

use std::sync::Arc;

use pob_core::Mod;

use super::PassiveSpec;
use crate::node::{NodeContent, NodeId};
use crate::stats::{add_or_replace_from_string, process_stats};

const MASTERY_REMINDER: &str = "Tip: Right click to select a different effect";

impl PassiveSpec {
    /// `PassiveSpec:ReplaceNode`. Returns false when both already share their stats.
    pub fn replace_node(&mut self, id: NodeId, new: &NodeContent) -> bool {
        self.node_mut(id).content.replace_with(new)
    }

    /// `PassiveSpec:SwitchAttributeNode`: records the attribute variant (1 = Str, 2 = Dex,
    /// 3 = Int) to apply to an attribute node.
    pub fn switch_attribute_node(&mut self, id: NodeId, attribute_index: usize) {
        let Some(tree_node) = self.tree.nodes.get(&id).cloned() else { return };
        if !tree_node.is_attribute {
            return;
        }
        let Some(option) = tree_node.options.attribute(attribute_index) else { return };
        let mut content = tree_node.content.clone();
        content.replace_with(&option.content);
        process_stats(&mut content, tree_node.node_type, &id.to_string(), self.ctx.parser.as_ref(), 1);
        self.hash_overrides.insert(id, content);
    }

    /// `PassiveSpec:AddMasteryEffectOptionsToNode`: shows every available effect on an unselected mastery.
    pub fn add_mastery_effect_options_to_node(&mut self, id: NodeId) {
        let parser = self.ctx.parser.clone();
        let tree = self.tree.clone();
        let node = self.node_mut(id);
        let node_type = node.node_type();
        node.content.sd = Arc::new(Vec::new());
        let effects = node.base.mastery_effects.clone();
        if effects.is_empty() {
            process_stats(&mut node.content, node_type, &id.to_string(), parser.as_ref(), 1);
        }
        for effect in effects {
            let Some(effect) = tree.mastery_effects.get(&effect.effect) else { continue };
            let start_index = node.content.sd.len() + 1;
            Arc::make_mut(&mut node.content.sd).extend(effect.sd.iter().cloned());
            process_stats(&mut node.content, node_type, &id.to_string(), parser.as_ref(), start_index);
        }
        node.all_mastery_options = true;
    }

    /// Applies a selected mastery effect, or drops the selection (and allocation) when the
    /// tree does not know the effect or the node is not allocated.
    pub(super) fn apply_mastery_selection(&mut self, id: NodeId, effect_id: u32) {
        let effect = self.tree.mastery_effects.get(&effect_id).cloned();
        let Some(effect) = effect.filter(|_| self.alloc_nodes.contains(&id)) else {
            self.node_mut(id).alloc = false;
            self.alloc_nodes.remove(&id);
            self.mastery_selections.remove(&id);
            return;
        };
        self.set_mastery_effect(id, effect.sd);
        self.count_mastery_type(id);
    }

    pub(super) fn set_mastery_effect(&mut self, id: NodeId, sd: Vec<String>) {
        let parser = self.ctx.parser.clone();
        let node = self.node_mut(id);
        let node_type = node.node_type();
        node.content.sd = Arc::new(sd);
        node.all_mastery_options = false;
        node.content.reminder_text = vec![MASTERY_REMINDER.to_string()];
        process_stats(&mut node.content, node_type, &id.to_string(), parser.as_ref(), 1);
    }

    pub(super) fn count_mastery_type(&mut self, id: NodeId) {
        self.allocated_mastery_count += 1;
        let name = self.nodes[&id].base.name.clone();
        let count = self.allocated_mastery_types.entry(name).or_insert(0);
        if *count == 0 {
            self.allocated_mastery_type_count += 1;
        }
        *count += 1;
    }

    /// `PassiveSpec:ReconnectNodeToClassStart`: re-adds the `ConnectedTo<Class>Start` condition
    /// to a replaced normal node next to a class start (sourced from the start node, as in Lua).
    pub fn reconnect_node_to_class_start(&mut self, id: NodeId) {
        let node = &self.nodes[&id];
        if node.node_type() != crate::node::NodeType::Normal {
            return;
        }
        let mut mods = Vec::new();
        for &linked in &node.base.linked_ids {
            for class in self.tree.classes.values() {
                if class.start_node_id == Some(linked) {
                    mods.push(Mod::flag(format!("Condition:ConnectedTo{}Start", class.name)).with_source(format!("Tree:{linked}")));
                }
            }
        }
        self.node_mut(id).content.mod_list.extend(mods);
    }

    /// `PassiveSpec:NodeAdditionOrReplacementFromString`.
    pub fn node_addition_or_replacement_from_string(&mut self, id: NodeId, sd: &str, replacement: bool) {
        let parser = self.ctx.parser.clone();
        add_or_replace_from_string(&mut self.node_mut(id).content, &id.to_string(), sd, replacement, parser.as_ref());
    }
}
