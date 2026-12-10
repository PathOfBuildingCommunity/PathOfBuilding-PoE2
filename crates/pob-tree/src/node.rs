//! Passive tree nodes as produced by `PassiveTree` (static data plus parsed stats).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use pob_core::Mod;

pub type NodeId = u32;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum NodeType {
    ClassStart,
    AscendClassStart,
    OnlyImage,
    Socket,
    Keystone,
    Notable,
    #[default]
    Normal,
    Mastery,
}

impl NodeType {
    pub fn as_str(self) -> &'static str {
        match self {
            NodeType::ClassStart => "ClassStart",
            NodeType::AscendClassStart => "AscendClassStart",
            NodeType::OnlyImage => "OnlyImage",
            NodeType::Socket => "Socket",
            NodeType::Keystone => "Keystone",
            NodeType::Notable => "Notable",
            NodeType::Normal => "Normal",
            NodeType::Mastery => "Mastery",
        }
    }

    pub fn parse(s: &str) -> Option<NodeType> {
        Some(match s {
            "ClassStart" => NodeType::ClassStart,
            "AscendClassStart" => NodeType::AscendClassStart,
            "OnlyImage" => NodeType::OnlyImage,
            "Socket" => NodeType::Socket,
            "Keystone" => NodeType::Keystone,
            "Notable" => NodeType::Notable,
            "Normal" => NodeType::Normal,
            "Mastery" => NodeType::Mastery,
            _ => return None,
        })
    }

    pub fn is_start(self) -> bool {
        matches!(self, NodeType::ClassStart | NodeType::AscendClassStart)
    }
}

/// One entry of `node.mods`: the parse result of the stat line at the same index.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StatLine {
    pub list: Option<Vec<Mod>>,
    pub extra: Option<String>,
    /// Placeholder for a line that was merged into the preceding one.
    pub combined: bool,
}

/// The part of a node that `PassiveSpec:ReplaceNode` swaps between nodes
/// (attribute choices, switchable ascendancy nodes, conquered nodes).
#[derive(Clone, Debug, Default)]
pub struct NodeContent {
    pub dn: String,
    /// Shared so that "same stat table" checks in `ReplaceNode` can compare identity.
    pub sd: Arc<Vec<String>>,
    /// Indexed like `sd`; `None` where no line has been parsed yet.
    pub mods: Vec<Option<StatLine>>,
    pub mod_key: String,
    pub mod_list: Vec<Mod>,
    pub keystone_mod: Option<Mod>,
    pub icon: Option<String>,
    pub active_effect_image: Option<String>,
    pub reminder_text: Vec<String>,
    /// Some line could not be parsed at all.
    pub unknown: bool,
    /// Some line was only partially understood.
    pub extra: bool,
}

impl NodeContent {
    pub fn new(dn: impl Into<String>, sd: Vec<String>) -> Self {
        Self { dn: dn.into(), sd: Arc::new(sd), ..Default::default() }
    }

    pub fn same_stats(&self, other: &NodeContent) -> bool {
        Arc::ptr_eq(&self.sd, &other.sd)
    }

    /// `PassiveSpec:ReplaceNode`: copies the replaceable fields unless both already share their stats.
    pub fn replace_with(&mut self, new: &NodeContent) -> bool {
        self.icon = new.icon.clone();
        if self.same_stats(new) {
            return false;
        }
        self.dn = new.dn.clone();
        self.sd = new.sd.clone();
        self.mods = new.mods.clone();
        self.mod_key = new.mod_key.clone();
        self.mod_list = new.mod_list.clone();
        self.keystone_mod = new.keystone_mod.clone();
        self.active_effect_image = new.active_effect_image.clone();
        self.reminder_text = new.reminder_text.clone();
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Connection {
    pub id: NodeId,
    pub orbit: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct UnlockConstraint {
    pub ascendancy: Option<String>,
    pub nodes: Vec<NodeId>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExpansionJewel {
    pub size: u32,
    pub index: u32,
    pub proxy: Option<NodeId>,
    pub parent: Option<NodeId>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MasteryEffectRef {
    pub effect: u32,
    pub stats: Vec<String>,
}

/// A variant of a switchable or attribute node (`node.options[...]`).
#[derive(Clone, Debug)]
pub struct NodeOption {
    pub id: NodeId,
    pub name: String,
    pub ascendancy_name: Option<String>,
    pub content: NodeContent,
}

#[derive(Clone, Debug, Default)]
pub enum NodeOptions {
    #[default]
    None,
    /// Keyed by class or ascendancy name.
    Switch(BTreeMap<String, NodeOption>),
    /// Strength, Dexterity, Intelligence (Lua indices 1..3).
    Attribute(Vec<NodeOption>),
}

impl NodeOptions {
    pub fn by_name(&self, name: &str) -> Option<&NodeOption> {
        match self {
            NodeOptions::Switch(map) => map.get(name),
            _ => None,
        }
    }

    /// 1-based, like `node.options[attributeIndex]`.
    pub fn attribute(&self, index: usize) -> Option<&NodeOption> {
        match self {
            NodeOptions::Attribute(list) => index.checked_sub(1).and_then(|i| list.get(i)),
            _ => None,
        }
    }

    pub fn iter(&self) -> Box<dyn Iterator<Item = &NodeOption> + '_> {
        match self {
            NodeOptions::None => Box::new(std::iter::empty()),
            NodeOptions::Switch(map) => Box::new(map.values()),
            NodeOptions::Attribute(list) => Box::new(list.iter()),
        }
    }
}

/// A processed node of the passive tree (`tree.nodes[id]`).
#[derive(Clone, Debug, Default)]
pub struct TreeNode {
    pub id: NodeId,
    pub string_id: Option<String>,
    pub name: String,
    pub node_type: NodeType,
    /// Lua group index (into `PassiveTree::groups`).
    pub group: Option<usize>,
    pub orbit: usize,
    pub orbit_index: usize,
    pub angle: Option<f64>,
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub connections: Vec<Connection>,
    /// Neighbours in connection order, one entry per connection side (duplicates kept as in Lua).
    pub linked_ids: Vec<NodeId>,
    pub ascendancy_name: Option<String>,
    pub classes_start: Vec<String>,
    pub alias_passive_socket: Option<String>,
    pub unlock_constraint: Option<UnlockConstraint>,
    pub expansion_jewel: Option<ExpansionJewel>,
    pub mastery_effects: Vec<MasteryEffectRef>,
    pub recipe: Vec<String>,
    pub flavour_text: Option<String>,
    pub connection_art: Option<String>,
    pub options: NodeOptions,
    pub content: NodeContent,
    /// Per jewel radius index (0-based here, 1-based in Lua): nodes within that radius.
    pub nodes_in_radius: Option<Vec<BTreeSet<NodeId>>>,
    pub charm_socket: bool,
    pub is_notable: bool,
    pub is_keystone: bool,
    pub is_jewel_socket: bool,
    pub is_mastery: bool,
    pub is_only_image: bool,
    pub is_ascendancy_start: bool,
    pub is_multiple_choice: bool,
    pub is_multiple_choice_option: bool,
    pub is_attribute: bool,
    pub is_switchable: bool,
    pub is_free_allocate: bool,
    pub is_proxy: bool,
    pub is_blighted: bool,
    pub apply_to_armour: bool,
    pub no_radius: bool,
    pub sinister: bool,
    pub contain_jewel_socket: bool,
    /// Generated from a cluster jewel rather than read from the tree data.
    pub expansion_skill: bool,
}

impl TreeNode {
    pub fn dn(&self) -> &str {
        &self.content.dn
    }

    pub fn sd(&self) -> &[String] {
        &self.content.sd
    }

    pub fn nodes_in_radius(&self, radius_index: usize) -> Option<&BTreeSet<NodeId>> {
        self.nodes_in_radius.as_ref()?.get(radius_index.checked_sub(1)?)
    }
}
