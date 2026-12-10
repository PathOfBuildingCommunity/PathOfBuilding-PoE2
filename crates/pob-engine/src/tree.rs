//! The passive spec: the tree for the build's version and `PassiveSpec:Load` with an
//! items view for jewels.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock};

use anyhow::{Context, Result};
use pob_build::BuildDocument;
use pob_build::sections::TreeSpec;
use pob_build::xml::{XmlChild, XmlNode};
use pob_core::Mod;
use pob_items::Item;
use pob_tree::spec::{GrantedPassive, ItemId, ItemSlot, JewelData, JewelItem, SpecItems, XmlElement};
use pob_tree::spec::XmlNode as TreeXmlNode;
use pob_tree::{PassiveSpec, PassiveTree, SpecContext, StatParser};

/// `treeVersionList`, oldest first; `treeVersions[v].display` is the version itself.
pub const TREE_VERSION_LIST: [&str; 5] = ["0_1", "0_2", "0_3", "0_4", "0_5"];

/// `latestTreeVersion`.
pub const LATEST_TREE_VERSION: &str = TREE_VERSION_LIST[TREE_VERSION_LIST.len() - 1];

/// `modLib.parseMod` for tree node stats.
pub fn stat_parser() -> Arc<dyn StatParser> {
    Arc::new(|line: &str| pob_modparser::parse_mod(line, false))
}

/// The passive tree of a version, loaded once per process.
pub fn tree(version: &str) -> Result<Arc<PassiveTree>> {
    static TREES: OnceLock<Mutex<BTreeMap<String, Arc<PassiveTree>>>> = OnceLock::new();
    let trees = TREES.get_or_init(Default::default);
    if let Some(tree) = trees.lock().expect("tree cache").get(version) {
        return Ok(tree.clone());
    }
    let tree = Arc::new(PassiveTree::load(version, pob_data::global(), stat_parser().as_ref()).with_context(|| format!("loading tree {version}"))?);
    trees.lock().expect("tree cache").insert(version.to_string(), tree.clone());
    Ok(tree)
}

/// The build's items as the passive spec sees them.
pub struct SpecItemsView {
    items: BTreeMap<ItemId, Arc<JewelItem>>,
    slots: Vec<ItemSlot>,
}

impl SpecItemsView {
    pub fn new(items: &BTreeMap<i64, Item>, slots: Vec<ItemSlot>) -> Self {
        let items = items.iter().map(|(id, item)| (*id as ItemId, Arc::new(jewel_item(item)))).collect();
        Self { items, slots }
    }
}

impl SpecItems for SpecItemsView {
    fn item(&self, item_id: ItemId) -> Option<Arc<JewelItem>> {
        self.items.get(&item_id).cloned()
    }

    fn ordered_slots(&self) -> Vec<ItemSlot> {
        self.slots.clone()
    }
}

fn jewel_item(item: &Item) -> JewelItem {
    let mods: &[Mod] = item.mod_list.as_deref().unwrap_or(&[]);
    let granted_passives = mods
        .iter()
        .filter(|m| m.name == "GrantedPassive")
        .filter_map(|m| GrantedPassive::from_mod_value(&m.value))
        .collect();
    JewelItem {
        title: item.title.clone().unwrap_or_else(|| item.name.clone()),
        is_jewel: item.item_type.as_deref() == Some("Jewel"),
        rarity: item.rarity.clone(),
        base_sub_type: item.base.and_then(|b| b.sub_type.clone()),
        limit: item.limit.map(|l| l as u32),
        jewel_radius_index: item.jewel_radius_index.as_ref().and_then(pob_core::Value::as_num).map(|n| n as usize),
        jewel_data: item.jewel_data.as_ref().map(JewelData::from_table),
        has_mod_list: item.mod_list.is_some(),
        granted_passives,
        cluster_jewel: None,
    }
}

/// `PassiveSpec:Load` of the build's active `<Spec>` element.
pub fn load_spec(xml_text: &str, items: Arc<dyn SpecItems>) -> Result<PassiveSpec> {
    let root = pob_build::xml::parse(xml_text)?
        .into_iter()
        .find_map(|c| match c {
            XmlChild::Node(n) => Some(n),
            XmlChild::Text(_) => None,
        })
        .context("build root element")?;
    let tree_node = root.nodes().find(|n| n.elem == "Tree");
    let specs: Vec<&XmlNode> = tree_node.map(|t| t.nodes().filter(|n| n.elem == "Spec").collect()).unwrap_or_default();
    let active = tree_node.and_then(|t| t.attr_num("activeSpec")).map_or(1, |n| n as usize);
    let spec_node = specs.get(active.saturating_sub(1)).or_else(|| specs.first()).copied();
    let version = spec_node.and_then(|s| s.attr("treeVersion")).unwrap_or(LATEST_TREE_VERSION);
    let mut ctx = SpecContext::new(stat_parser());
    ctx.items = items;
    let mut spec = PassiveSpec::new(tree(version)?, ctx);
    if let Some(node) = spec_node {
        spec.load(&tree_element(node), "build").map_err(anyhow::Error::msg)?;
    }
    Ok(spec)
}

/// `PassiveSpec:Load` of one saved spec, without an items view: jewels aren't resolved.
pub fn load_saved_spec(spec: &pob_build::sections::TreeSpec) -> Result<PassiveSpec> {
    let version = spec.tree_version.as_deref().unwrap_or(LATEST_TREE_VERSION);
    let mut loaded = PassiveSpec::new(tree(version)?, SpecContext::new(stat_parser()));
    loaded.load(&tree_element(&spec.save()), "build").map_err(anyhow::Error::msg)?;
    Ok(loaded)
}

/// `PassiveSpec:Save` as the document's saved spec.
pub fn saved_spec(spec: &PassiveSpec) -> TreeSpec {
    TreeSpec::load(&build_xml(&spec.save()))
}

/// Writes the live spec into the document's active tree spec and its class names into the
/// build section.
pub fn write_spec_to_doc(spec: &PassiveSpec, doc: &mut BuildDocument) {
    let saved = saved_spec(spec);
    let index = (doc.tree.active_spec.max(1.0) as usize).saturating_sub(1);
    match doc.tree.specs.get_mut(index) {
        Some(slot) => *slot = saved,
        None => doc.tree.specs.push(saved),
    }
    doc.build.class_name = Some(spec.cur_class_name.clone());
    doc.build.ascend_class_name = Some(spec.cur_ascend_class_name.clone());
}

fn build_xml(el: &XmlElement) -> XmlNode {
    XmlNode {
        elem: el.elem.clone(),
        attrib: el.attrib.clone(),
        children: el
            .children
            .iter()
            .map(|c| match c {
                TreeXmlNode::Element(e) => XmlChild::Node(build_xml(e)),
                TreeXmlNode::Text(t) => XmlChild::Text(t.clone()),
            })
            .collect(),
        empty: el.children.is_empty(),
    }
}

fn tree_element(node: &XmlNode) -> XmlElement {
    XmlElement {
        elem: node.elem.clone(),
        attrib: node.attrib.clone(),
        children: node
            .children
            .iter()
            .map(|c| match c {
                XmlChild::Node(n) => TreeXmlNode::Element(tree_element(n)),
                XmlChild::Text(t) => TreeXmlNode::Text(t.clone()),
            })
            .collect(),
    }
}
