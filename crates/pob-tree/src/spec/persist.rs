//! Build XML `<Spec>` load/save, node list import and undo states.

use std::collections::BTreeMap;

use super::PassiveSpec;
use crate::node::{NodeContent, NodeId, NodeType};

/// A parsed XML element in PoB's `xml` module shape (`elem`, `attrib`, children).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct XmlElement {
    pub elem: String,
    pub attrib: BTreeMap<String, String>,
    pub children: Vec<XmlNode>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum XmlNode {
    Element(XmlElement),
    Text(String),
}

impl XmlElement {
    pub fn new(elem: impl Into<String>) -> Self {
        Self { elem: elem.into(), ..Default::default() }
    }

    pub fn with_attr(mut self, key: &str, value: impl Into<String>) -> Self {
        self.attrib.insert(key.to_string(), value.into());
        self
    }

    pub fn attr(&self, key: &str) -> Option<&str> {
        self.attrib.get(key).map(String::as_str)
    }

    pub fn elements(&self) -> impl Iterator<Item = &XmlElement> {
        self.children.iter().filter_map(|c| match c {
            XmlNode::Element(e) => Some(e),
            XmlNode::Text(_) => None,
        })
    }

    /// The first child, if it is text (`node[1]` being a string in Lua).
    pub fn text(&self) -> Option<&str> {
        match self.children.first() {
            Some(XmlNode::Text(t)) => Some(t),
            _ => None,
        }
    }
}

/// Arguments of `PassiveSpec:ImportFromNodeList`.
#[derive(Clone, Debug, Default)]
pub struct NodeListImport {
    /// Class or ascendancy name; overrides the ids when it resolves.
    pub class_name: Option<String>,
    pub class_id: u32,
    pub ascend_class_id: usize,
    pub secondary_ascend_class_id: Option<usize>,
    pub hash_list: Vec<NodeId>,
    /// Node id -> weapon set.
    pub weapon_sets: BTreeMap<NodeId, u8>,
    pub hash_overrides: BTreeMap<NodeId, NodeContent>,
    pub mastery_effects: BTreeMap<NodeId, u32>,
    /// Switches the spec to this tree version first (needs a `TreeSource`).
    pub tree_version: Option<String>,
}

/// `PassiveSpec:CreateUndoState` result.
#[derive(Clone, Debug, Default)]
pub struct SpecUndoState {
    pub class_internal_id: u32,
    pub ascendancy_internal_id: String,
    pub class_id: u32,
    pub ascend_class_id: usize,
    /// Always `None`: the Lua reads `self.secondaryAscendClassId`, which is never set.
    pub secondary_ascend_class_id: Option<usize>,
    pub hash_list: Vec<NodeId>,
    pub weapon_sets: BTreeMap<NodeId, u8>,
    pub hash_overrides: BTreeMap<NodeId, NodeContent>,
    pub mastery_effects: BTreeMap<NodeId, u32>,
    pub node_notes: BTreeMap<NodeId, String>,
    pub tree_version: String,
}

/// Class ids of builds saved before `classInternalId` existed, per tree version.
const LEGACY_CLASS_IDS: &[(&str, &[(i64, i64)])] = &[
    ("0_1", &[(0, 2), (1, 6), (2, 9), (3, 1), (4, 7), (5, 10)]),
    ("0_2", &[(0, 2), (1, 8), (2, 6), (3, 9), (4, 1), (5, 7), (6, 10)]),
    ("0_3", &[(0, 2), (1, 8), (2, 6), (3, 9), (4, 1), (5, 7), (6, 10)]),
];

impl PassiveSpec {
    /// `PassiveSpec:Load`. Errors carry the message Lua shows via `launch:ShowErrMsg`.
    pub fn load(&mut self, xml: &XmlElement, db_file_name: &str) -> Result<(), String> {
        self.title = xml.attr("title").map(str::to_string);
        let mut weapon_sets: BTreeMap<NodeId, u8> = BTreeMap::new();
        let mut url = None;
        for node in xml.elements() {
            match node.elem.as_str() {
                "URL" => {
                    let Some(text) = node.text() else {
                        return Err(format!("^1Error parsing '{db_file_name}': 'URL' element missing content"));
                    };
                    url = Some(text.to_string());
                }
                "Sockets" => self.load_sockets(node, db_file_name)?,
                "Notes" => self.load_notes(node),
                elem if elem.starts_with("WeaponSet") => {
                    let Some(nodes) = node.attr("nodes") else {
                        return Err(format!("^1Error parsing '{db_file_name}': 'WeaponSet1' element missing 'nodes' attribute"));
                    };
                    let set = elem.as_bytes().get(9).filter(|c| c.is_ascii_digit()).map(|c| c - b'0');
                    for id in digit_runs(nodes) {
                        weapon_sets.insert(id, set.unwrap_or(0));
                    }
                }
                _ => {}
            }
        }
        if let Some(nodes) = xml.attr("nodes") {
            self.load_node_list(xml, nodes, weapon_sets, db_file_name)?;
        } else if let Some(url) = url {
            // Decode errors are ignored here, as in Lua.
            let _ = self.decode_url(&url);
        }
        Ok(())
    }

    fn load_sockets(&mut self, node: &XmlElement, db_file_name: &str) -> Result<(), String> {
        for child in node.elements().filter(|c| c.elem == "Socket") {
            let Some(node_id) = child.attr("nodeId") else {
                return Err(format!("^1Error parsing '{db_file_name}': 'Socket' element missing 'nodeId' attribute"));
            };
            let Some(item_id) = child.attr("itemId") else {
                return Err(format!("^1Error parsing '{db_file_name}': 'Socket' element missing 'itemId' attribute"));
            };
            // Saved builds can reference items that no longer exist; those sockets are dropped.
            let (Some(node_id), Some(item_id)) = (lua_tonumber(node_id), lua_tonumber(item_id)) else { continue };
            if item_id > 0.0 && self.ctx.items.item(item_id as u32).is_some() {
                self.jewels.insert(node_id as NodeId, item_id as u32);
            }
        }
        Ok(())
    }

    fn load_notes(&mut self, node: &XmlElement) {
        for child in node.elements().filter(|c| c.elem == "Note") {
            let Some(id) = child.attr("nodeId").and_then(lua_tonumber) else { continue };
            let text = child.text().or_else(|| child.attr("text"));
            if let Some(text) = text.filter(|t| !t.is_empty()) {
                self.node_notes.insert(id as NodeId, text.to_string());
            }
        }
    }

    fn load_node_list(&mut self, xml: &XmlElement, nodes: &str, weapon_sets: BTreeMap<NodeId, u8>, db_file_name: &str) -> Result<(), String> {
        let mut class_id: i64 = xml.attr("classId").and_then(lua_tonumber).map_or(-1, |n| n as i64);
        let mut ascend_class_id: i64 = xml.attr("ascendClassId").and_then(lua_tonumber).map_or(-1, |n| n as i64);
        if let Some(internal) = xml.attr("classInternalId") {
            if let Some(&id) = lua_tonumber(internal).and_then(|n| self.tree.class_integer_id_map.get(&(n as u32))) {
                class_id = i64::from(id);
            }
        } else if class_id != -1
            && let Some((_, map)) = LEGACY_CLASS_IDS.iter().find(|(v, _)| *v == self.tree_version) {
                class_id = map.iter().find(|(from, _)| *from == class_id).map_or(class_id, |(_, to)| *to);
            }
        if let Some(internal) = xml.attr("ascendancyInternalId") {
            if internal.is_empty() {
                ascend_class_id = 0;
            } else if let Some(r) = self.tree.internal_ascend_name_map.get(internal) {
                ascend_class_id = r.ascend_class_id as i64;
            }
        }
        if class_id == -1 {
            return Err(format!("^1Error parsing '{db_file_name}': 'Spec' element missing 'classId' / 'classInternalId' attribute"));
        }
        if ascend_class_id == -1 {
            return Err(format!("^1Error parsing '{db_file_name}': 'Spec' element missing 'ascendClassId' / 'ascendancyInternalId' attribute"));
        }

        let hash_list = digit_runs(nodes);
        let mut mastery_effects = BTreeMap::new();
        if let Some(effects) = xml.attr("masteryEffects") {
            for caps in pob_lua_pattern::gmatch(effects, "{(%d+),(%d+)}") {
                if let (Ok(m), Ok(e)) = (caps.str(0).parse(), caps.str(1).parse()) {
                    mastery_effects.insert(m, e);
                }
            }
        }
        for over in xml.elements().filter(|e| e.elem == "Overrides").flat_map(|e| e.elements()) {
            if over.elem != "AttributeOverride" {
                continue;
            }
            for (attr, index) in [("strNodes", 1), ("dexNodes", 2), ("intNodes", 3)] {
                for id in digit_runs(over.attr(attr).unwrap_or_default()) {
                    self.switch_attribute_node(id, index);
                }
            }
        }
        let secondary = match xml.attr("secondaryAscendClassId") {
            Some(s) => lua_tonumber(s).map(|n| n as usize),
            None => Some(0),
        };
        self.import_from_node_list(NodeListImport {
            class_name: None,
            class_id: class_id as u32,
            ascend_class_id: ascend_class_id as usize,
            secondary_ascend_class_id: secondary,
            hash_list,
            weapon_sets,
            hash_overrides: self.hash_overrides.clone(),
            mastery_effects,
            tree_version: None,
        });
        Ok(())
    }

    /// `PassiveSpec:Save`: the `<Spec>` element (without the `elem` name set by the caller).
    pub fn save(&self) -> XmlElement {
        let mut alloc_list = Vec::new();
        let mut weapon_sets: BTreeMap<u8, Vec<NodeId>> = BTreeMap::new();
        for &id in &self.alloc_nodes {
            let node = &self.nodes[&id];
            if !(node.is_granted_passive && node.is_free_allocate()) {
                alloc_list.push(id.to_string());
            }
            if node.alloc_mode != 0 {
                weapon_sets.entry(node.alloc_mode).or_default().push(id);
            }
        }
        let mastery: Vec<String> = self.mastery_selections.iter().map(|(m, e)| format!("{{{m},{e}}}")).collect();
        let class = self.cur_class_id.and_then(|c| self.tree.class(c));
        let ascendancy_internal_id = class
            .zip(self.cur_ascend_class_id)
            .and_then(|(c, a)| c.ascendancy(a))
            .and_then(|a| a.internal_id.clone())
            .unwrap_or_default();

        let mut xml = XmlElement::default();
        if let Some(title) = &self.title {
            xml.attrib.insert("title".into(), title.clone());
        }
        let attrs = [
            ("treeVersion", self.tree_version.clone()),
            ("classId", lua_tostring(self.cur_class_id)),
            ("ascendClassId", lua_tostring(self.cur_ascend_class_id)),
            ("classInternalId", lua_tostring(class.map(|c| c.integer_id))),
            ("ascendancyInternalId", ascendancy_internal_id),
            ("secondaryAscendClassId", lua_tostring(self.cur_secondary_ascend_class_id)),
            ("nodes", alloc_list.join(",")),
            ("masteryEffects", mastery.join(",")),
        ];
        for (k, v) in attrs {
            xml.attrib.insert(k.into(), v);
        }
        let url = self.encode_url("https://www.pathofexile.com/passive-skill-tree/");
        xml.children.push(XmlNode::Element(XmlElement { elem: "URL".into(), children: vec![XmlNode::Text(url)], ..Default::default() }));

        for (set, ids) in &weapon_sets {
            let el = XmlElement::new(format!("WeaponSet{set}")).with_attr("nodes", join_ids(ids));
            xml.children.push(XmlNode::Element(el));
        }

        let mut sockets = XmlElement::new("Sockets");
        for (&node_id, &item_id) in self.jewels.iter().filter(|(_, i)| **i > 0) {
            let socket = XmlElement::new("Socket").with_attr("nodeId", node_id.to_string()).with_attr("itemId", item_id.to_string());
            sockets.children.push(XmlNode::Element(socket));
        }
        xml.children.push(XmlNode::Element(sockets));
        xml.children.push(XmlNode::Element(self.save_overrides()));

        let notes: Vec<XmlNode> = self
            .node_notes
            .iter()
            .filter(|(_, n)| !n.is_empty())
            .map(|(id, note)| {
                let el = XmlElement { elem: "Note".into(), children: vec![XmlNode::Text(note.clone())], ..Default::default() };
                XmlNode::Element(el.with_attr("nodeId", id.to_string()))
            })
            .collect();
        if !notes.is_empty() {
            xml.children.push(XmlNode::Element(XmlElement { elem: "Notes".into(), children: notes, ..Default::default() }));
        }
        xml
    }

    fn save_overrides(&self) -> XmlElement {
        let mut lists: [Vec<NodeId>; 3] = Default::default();
        for (&id, content) in &self.hash_overrides {
            if !self.tree.nodes.get(&id).is_some_and(|n| n.is_attribute) {
                continue;
            }
            match content.dn.as_str() {
                "Strength" => lists[0].push(id),
                "Dexterity" => lists[1].push(id),
                "Intelligence" => lists[2].push(id),
                _ => {}
            }
        }
        let attr = XmlElement::new("AttributeOverride")
            .with_attr("strNodes", join_ids(&lists[0]))
            .with_attr("dexNodes", join_ids(&lists[1]))
            .with_attr("intNodes", join_ids(&lists[2]));
        XmlElement { elem: "Overrides".into(), children: vec![XmlNode::Element(attr)], ..Default::default() }
    }

    /// `PassiveSpec:ImportFromNodeList`: replaces class, ascendancy and allocation.
    pub fn import_from_node_list(&mut self, import: NodeListImport) {
        if let Some(version) = import.tree_version.as_deref().filter(|v| *v != self.tree_version)
            && let Some(tree) = self.ctx.trees.as_ref().and_then(|t| t.tree(version)) {
                self.tree = tree;
                self.init(None);
            }
        self.reset_nodes();
        let (mut class_id, mut ascend_class_id) = (import.class_id, import.ascend_class_id);
        if let Some(name) = &import.class_name {
            let asc = self.tree.ascend_name_map.get(name).or_else(|| self.tree.internal_ascend_name_map.get(name)).copied();
            class_id = self.tree.class_name_map.get(name).copied().or(asc.map(|a| a.class_id)).unwrap_or(class_id);
            ascend_class_id = asc.map_or(0, |a| a.ascend_class_id);
        }
        self.select_class(class_id);
        self.select_ascend_class(ascend_class_id);
        self.select_secondary_ascend_class(import.secondary_ascend_class_id);
        self.hash_overrides = import.hash_overrides;
        self.mastery_selections = import.mastery_effects.into_iter().filter(|(_, e)| *e < 65536).collect();
        let overrides: Vec<(NodeId, NodeContent)> = self.hash_overrides.iter().map(|(k, v)| (*k, v.clone())).collect();
        for (id, over) in overrides {
            if self.nodes.contains_key(&id) {
                self.replace_node(id, &over);
            }
        }
        for id in import.hash_list {
            let Some(node) = self.nodes.get(&id) else {
                self.alloc_subgraph_nodes.push(id);
                continue;
            };
            if node.node_type() != NodeType::Mastery || self.mastery_selections.contains_key(&id) {
                self.alloc_single(id, import.weapon_sets.get(&id).copied().unwrap_or(0));
            }
        }
        for id in self.alloc_extended_nodes.clone() {
            if self.nodes.contains_key(&id) {
                self.alloc_single(id, import.weapon_sets.get(&id).copied().unwrap_or(0));
            }
        }
        self.build_all_depends_and_paths();
    }

    /// `PassiveSpec:CreateUndoState`.
    pub fn create_undo_state(&self) -> SpecUndoState {
        let class = self.cur_class_id.and_then(|c| self.tree.class(c));
        SpecUndoState {
            class_internal_id: class.map_or(0, |c| c.integer_id),
            ascendancy_internal_id: class
                .zip(self.cur_ascend_class_id)
                .and_then(|(c, a)| c.ascendancy(a))
                .and_then(|a| a.internal_id.clone())
                .unwrap_or_default(),
            class_id: self.cur_class_id.unwrap_or(0),
            ascend_class_id: self.cur_ascend_class_id.unwrap_or(0),
            secondary_ascend_class_id: None,
            hash_list: self.alloc_nodes.iter().copied().collect(),
            weapon_sets: self.alloc_nodes.iter().map(|id| (*id, self.nodes[id].alloc_mode)).filter(|(_, m)| *m != 0).collect(),
            hash_overrides: self.hash_overrides.clone(),
            mastery_effects: self.mastery_selections.clone(),
            node_notes: self.node_notes.clone(),
            tree_version: self.tree_version.clone(),
        }
    }

    /// `PassiveSpec:RestoreUndoState`. With a different `tree_version`, classes are matched by internal id.
    pub fn restore_undo_state(&mut self, state: &SpecUndoState, tree_version: Option<&str>) {
        let (mut class_id, mut ascend_class_id) = (state.class_id, state.ascend_class_id);
        if tree_version.is_some_and(|v| v != state.tree_version) {
            class_id = self.tree.class_integer_id_map.get(&state.class_internal_id).copied().unwrap_or(class_id);
            ascend_class_id = self.tree.internal_ascend_name_map.get(&state.ascendancy_internal_id).map_or(0, |r| r.ascend_class_id);
        }
        self.import_from_node_list(NodeListImport {
            class_name: None,
            class_id,
            ascend_class_id,
            secondary_ascend_class_id: state.secondary_ascend_class_id,
            hash_list: state.hash_list.clone(),
            weapon_sets: state.weapon_sets.clone(),
            hash_overrides: state.hash_overrides.clone(),
            mastery_effects: state.mastery_effects.clone(),
            tree_version: Some(tree_version.unwrap_or(&state.tree_version).to_string()),
        });
        self.node_notes = state.node_notes.clone();
    }
}

/// Every `%d+` run as a node id.
fn digit_runs(s: &str) -> Vec<NodeId> {
    s.split(|c: char| !c.is_ascii_digit()).filter(|r| !r.is_empty()).filter_map(|r| r.parse().ok()).collect()
}

fn join_ids(ids: &[NodeId]) -> String {
    ids.iter().map(NodeId::to_string).collect::<Vec<_>>().join(",")
}

fn lua_tonumber(s: &str) -> Option<f64> {
    s.trim().parse().ok()
}

fn lua_tostring<T: ToString>(v: Option<T>) -> String {
    v.map_or_else(|| "nil".to_string(), |v| v.to_string())
}
