//! What `PassiveSpec` needs from the rest of the build: parsed stats, items in jewel
//! sockets, the item slots that can grant passives, and other tree versions.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use pob_core::{Table, Value};

use crate::node::{NodeId, TreeNode};
use crate::stats::{NoParser, StatParser};
use crate::tree::PassiveTree;

pub type ItemId = u32;

/// `jewelData.conqueredBy` of a timeless jewel.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConqueredBy {
    /// The jewel seed.
    pub id: f64,
    pub conqueror: Conqueror,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Conqueror {
    /// Formatted as Lua's `tostring` would (it is concatenated into legion node ids).
    pub id: String,
    /// `conqueror.type`, e.g. `"abyss"` or `"kalguur"`.
    pub kind: String,
}

/// The fields of `item.jewelData` that the passive spec reads.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct JewelData {
    pub intuitive_leap_like: bool,
    pub conquered_by: Option<ConqueredBy>,
    pub from_nothing_keystone: bool,
    /// Keys of `fromNothingKeystones`.
    pub from_nothing_keystones: BTreeSet<String>,
    pub alternate_class_start: Option<String>,
    pub limit_disabled: bool,
    pub cluster_jewel_valid: bool,
    pub cluster_jewel_keystone: Option<String>,
    pub cluster_jewel_notables: Vec<String>,
    pub cluster_jewel_skill: Option<String>,
    pub cluster_jewel_socket_count: Option<u32>,
    pub cluster_jewel_socket_count_override: Option<u32>,
    pub cluster_jewel_node_count: Option<u32>,
    pub cluster_jewel_nothingness_count: Option<u32>,
    pub cluster_jewel_added_mods: Vec<String>,
    pub cluster_jewel_inc_effect: Option<f64>,
}

impl JewelData {
    /// Reads an item's `jewelData` table.
    pub fn from_table(data: &Table) -> Self {
        let value = |key: &str| data.get(key).unwrap_or(&Value::Nil);
        let string = |key: &str| value(key).as_str().map(str::to_string);
        let count = |key: &str| value(key).as_num().map(|n| n as u32);
        let strings = |key: &str| value(key).as_table().map(|t| t.seq.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default();
        Self {
            intuitive_leap_like: value("intuitiveLeapLike").truthy(),
            conquered_by: conquered_by(value("conqueredBy")),
            from_nothing_keystone: value("fromNothingKeystone").truthy(),
            from_nothing_keystones: value("fromNothingKeystones")
                .as_table()
                .map(|t| t.map.iter().filter(|(_, v)| v.truthy()).map(|(k, _)| k.clone()).collect())
                .unwrap_or_default(),
            alternate_class_start: string("alternateClassStart"),
            limit_disabled: value("limitDisabled").truthy(),
            cluster_jewel_valid: value("clusterJewelValid").truthy(),
            cluster_jewel_keystone: string("clusterJewelKeystone"),
            cluster_jewel_notables: strings("clusterJewelNotables"),
            cluster_jewel_skill: string("clusterJewelSkill"),
            cluster_jewel_socket_count: count("clusterJewelSocketCount"),
            cluster_jewel_socket_count_override: count("clusterJewelSocketCountOverride"),
            cluster_jewel_node_count: count("clusterJewelNodeCount"),
            cluster_jewel_nothingness_count: count("clusterJewelNothingnessCount"),
            cluster_jewel_added_mods: strings("clusterJewelAddedMods"),
            cluster_jewel_inc_effect: value("clusterJewelIncEffect").as_num(),
        }
    }
}

/// A `conqueredBy` value; `None` when the conqueror is unknown to the mod parser.
fn conquered_by(value: &Value) -> Option<ConqueredBy> {
    let conqueror = value.get("conqueror");
    let kind = conqueror.get("type").as_str()?;
    Some(ConqueredBy {
        id: value.get("id").arith_num()?,
        conqueror: Conqueror { id: conqueror.get("id").to_lua_string(), kind: kind.to_string() },
    })
}

/// `item.clusterJewel` (an entry of `data.clusterJewels.jewels`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClusterJewel {
    /// `"Small"`, `"Medium"` or `"Large"`.
    pub size: String,
    pub size_index: u32,
    pub total_indicies: u32,
    pub socket_indicies: Vec<u32>,
    pub notable_indicies: Vec<u32>,
    pub small_indicies: Vec<u32>,
    pub skills: BTreeMap<String, ClusterSkill>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClusterSkill {
    pub name: String,
    pub icon: Option<String>,
    pub stats: Vec<String>,
    pub mastery_icon: Option<String>,
}

/// The value of a `GrantedPassive` item mod.
#[derive(Clone, Debug, PartialEq)]
pub enum GrantedPassive {
    Name(String),
    SinisterJewelSockets { count: u32 },
}

impl GrantedPassive {
    /// A `GrantedPassive` mod value: a passive name or `{ count = n }` sinister sockets.
    pub fn from_mod_value(value: &pob_core::Value) -> Option<Self> {
        match value {
            pob_core::Value::Str(name) => Some(Self::Name(name.clone())),
            pob_core::Value::Table(t) => t.get("count").and_then(pob_core::Value::as_num).map(|c| Self::SinisterJewelSockets { count: c as u32 }),
            _ => None,
        }
    }
}

/// The view of an item (`build.itemsTab.items[id]`) used by the passive spec.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct JewelItem {
    pub title: String,
    /// `item.type == "Jewel"`.
    pub is_jewel: bool,
    pub rarity: String,
    pub base_sub_type: Option<String>,
    pub limit: Option<u32>,
    pub jewel_radius_index: Option<usize>,
    pub jewel_data: Option<JewelData>,
    /// Whether `item.modList` exists (granted passives are skipped otherwise).
    pub has_mod_list: bool,
    /// Values of the item's `GrantedPassive` mods, in mod list order.
    pub granted_passives: Vec<GrantedPassive>,
    pub cluster_jewel: Option<ClusterJewel>,
}

/// An entry of `itemsTab.orderedSlots`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemSlot {
    pub slot_name: String,
    /// Set for jewel socket slots.
    pub node_id: Option<NodeId>,
    pub weapon_set: Option<u8>,
    pub sel_item_id: ItemId,
}

/// Items known to the build (`build.itemsTab`).
pub trait SpecItems: Send + Sync {
    fn item(&self, item_id: ItemId) -> Option<Arc<JewelItem>>;

    /// `itemsTab.orderedSlots`.
    fn ordered_slots(&self) -> Vec<ItemSlot> {
        Vec::new()
    }

    /// `itemsTab.sockets[nodeId].selItemId`.
    fn socket_selected_item(&self, _node_id: NodeId) -> Option<ItemId> {
        None
    }

    /// `itemsTab:IsItemValidForSlot(item, slotName)` for a jewel socket slot; `node` is
    /// the socket from `spec.tree.nodes[id] or spec.nodes[id]`.
    fn is_item_valid_for_slot(&self, item: &JewelItem, _slot_name: &str, node: Option<&TreeNode>) -> bool {
        jewel_fits_socket(item, node)
    }

    /// `data.clusterJewels.notableSortOrder[name]`.
    fn cluster_notable_sort_order(&self, _name: &str) -> Option<u32> {
        None
    }
}

/// A build without items.
pub struct NoItems;

impl SpecItems for NoItems {
    fn item(&self, _item_id: ItemId) -> Option<Arc<JewelItem>> {
        None
    }
}

/// `main:LoadTree(treeVersion)`.
pub trait TreeSource: Send + Sync {
    fn tree(&self, tree_version: &str) -> Option<Arc<PassiveTree>>;
}

#[derive(Clone)]
pub struct SpecContext {
    pub parser: Arc<dyn StatParser>,
    pub items: Arc<dyn SpecItems>,
    pub trees: Option<Arc<dyn TreeSource>>,
}

impl SpecContext {
    pub fn new(parser: Arc<dyn StatParser>) -> Self {
        Self { parser, items: Arc::new(NoItems), trees: None }
    }

    pub fn with_items(mut self, items: Arc<dyn SpecItems>) -> Self {
        self.items = items;
        self
    }

    pub fn with_trees(mut self, trees: Arc<dyn TreeSource>) -> Self {
        self.trees = Some(trees);
        self
    }
}

impl Default for SpecContext {
    fn default() -> Self {
        Self::new(Arc::new(NoParser))
    }
}

/// The jewel socket clause of `ItemsTab:IsItemValidForSlot`.
pub fn jewel_fits_socket(item: &JewelItem, node: Option<&TreeNode>) -> bool {
    let Some(node) = node else {
        return false;
    };
    if !item.is_jewel {
        return false;
    }
    let unique = item.rarity == "UNIQUE" || item.rarity == "RELIC";
    if node.sinister && unique {
        return false;
    }
    if node.contain_jewel_socket {
        return !unique && item.base_sub_type.is_none();
    }
    let charm = item.base_sub_type.as_deref() == Some("Charm");
    if node.charm_socket || charm {
        return node.charm_socket && charm;
    }
    match (&item.cluster_jewel, &node.expansion_jewel) {
        (Some(_), None) => false,
        (_, None) => true,
        (_, Some(socket)) if socket.size == 2 => true,
        (None, Some(_)) => true,
        (Some(cluster), Some(socket)) => cluster.size_index <= socket.size,
    }
}

#[cfg(test)]
mod tests {
    use super::{ClusterJewel, JewelItem, jewel_fits_socket};
    use crate::node::{ExpansionJewel, TreeNode};

    fn jewel(rarity: &str, sub_type: Option<&str>) -> JewelItem {
        JewelItem { is_jewel: true, rarity: rarity.into(), base_sub_type: sub_type.map(Into::into), ..JewelItem::default() }
    }

    #[test]
    fn socket_rules_follow_items_tab() {
        let plain = TreeNode::default();
        let sinister = TreeNode { sinister: true, ..TreeNode::default() };
        let lich = TreeNode { contain_jewel_socket: true, ..TreeNode::default() };
        let charm_socket = TreeNode { charm_socket: true, ..TreeNode::default() };
        let medium = TreeNode { expansion_jewel: Some(ExpansionJewel { size: 1, index: 0, proxy: None, parent: None }), ..TreeNode::default() };
        let cluster = |size_index| JewelItem { cluster_jewel: Some(ClusterJewel { size_index, ..ClusterJewel::default() }), ..jewel("RARE", None) };

        assert!(!jewel_fits_socket(&jewel("RARE", None), None));
        assert!(!jewel_fits_socket(&JewelItem { is_jewel: false, ..jewel("RARE", None) }, Some(&plain)));
        assert!(jewel_fits_socket(&jewel("UNIQUE", None), Some(&plain)));
        assert!(!jewel_fits_socket(&jewel("UNIQUE", None), Some(&sinister)));
        assert!(jewel_fits_socket(&jewel("RARE", None), Some(&sinister)));
        assert!(!jewel_fits_socket(&jewel("RARE", Some("Timeless")), Some(&lich)));
        assert!(jewel_fits_socket(&jewel("MAGIC", None), Some(&lich)));
        assert!(jewel_fits_socket(&jewel("MAGIC", Some("Charm")), Some(&charm_socket)));
        assert!(!jewel_fits_socket(&jewel("MAGIC", None), Some(&charm_socket)));
        assert!(!jewel_fits_socket(&jewel("MAGIC", Some("Charm")), Some(&plain)));
        assert!(!jewel_fits_socket(&cluster(0), Some(&plain)));
        assert!(jewel_fits_socket(&cluster(1), Some(&medium)));
        assert!(!jewel_fits_socket(&cluster(2), Some(&medium)));
    }
}
