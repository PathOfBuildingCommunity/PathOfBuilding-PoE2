//! The `<Tree>` section (`TreeTab` / `PassiveSpec` Load and Save) and `<TreeView>`.
//! Specs are kept as data; allocating nodes and resolving classes belongs to the
//! tree crate.

use pob_core::lua_fmt::num_to_string;
use pob_lua_pattern::{gmatch, try_match};

use crate::xml::XmlNode;

const SPEC_ATTRS: [&str; 9] = [
    "title",
    "treeVersion",
    "classId",
    "ascendClassId",
    "classInternalId",
    "ascendancyInternalId",
    "secondaryAscendClassId",
    "nodes",
    "masteryEffects",
];

#[derive(Clone, Debug, PartialEq)]
pub struct TreeSection {
    pub specs: Vec<TreeSpec>,
    /// 1-based index into `specs`.
    pub active_spec: f64,
}

/// What `PassiveSpec:Save` writes as the legacy `<URL>` of an empty spec; the spec
/// loader rejects an empty element.
pub const EMPTY_TREE_URL: &str = "https://www.pathofexile.com/passive-skill-tree/AAAABgAAAAAA";

impl Default for TreeSection {
    fn default() -> Self {
        let spec = TreeSpec { url: Some(EMPTY_TREE_URL.into()), ..TreeSpec::default() };
        Self { specs: vec![spec], active_spec: 1.0 }
    }
}

/// One passive spec. Attribute values are kept as written; the accessors parse them
/// the way `PassiveSpec:Load` does.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeSpec {
    pub title: Option<String>,
    pub tree_version: Option<String>,
    pub class_id: Option<String>,
    pub ascend_class_id: Option<String>,
    pub class_internal_id: Option<String>,
    pub ascendancy_internal_id: Option<String>,
    pub secondary_ascend_class_id: Option<String>,
    /// Comma separated allocated node ids.
    pub nodes: Option<String>,
    /// `{mastery,effect}` pairs, comma separated.
    pub mastery_effects: Option<String>,
    /// The legacy tree URL.
    pub url: Option<String>,
    /// (weapon set, comma separated node ids), from the `WeaponSetN` elements.
    pub weapon_sets: Vec<(u8, String)>,
    /// (node id, item id) of socketed jewels.
    pub sockets: Vec<(String, String)>,
    /// Attribute node overrides: Strength, Dexterity and Intelligence node lists.
    pub attribute_override: Option<[String; 3]>,
    /// (node id, note text).
    pub notes: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TreeView {
    pub zoom_level: f64,
    pub zoom_x: f64,
    pub zoom_y: f64,
    pub search_str: String,
    pub show_stat_differences: bool,
}

impl Default for TreeView {
    fn default() -> Self {
        Self { zoom_level: 3.0, zoom_x: 0.0, zoom_y: 0.0, search_str: String::new(), show_stat_differences: true }
    }
}

impl TreeSection {
    pub fn active(&self) -> Option<&TreeSpec> {
        self.specs.get((self.active_spec as usize).checked_sub(1)?)
    }

    /// Loads a `<Tree>` section, or a legacy top-level `<Spec>`.
    pub fn load(xml: &XmlNode) -> Self {
        if xml.elem == "Spec" {
            return Self { specs: vec![TreeSpec::load(xml)], active_spec: 1.0 };
        }
        let mut specs: Vec<TreeSpec> = xml.nodes().filter(|n| n.elem == "Spec").map(TreeSpec::load).collect();
        if specs.is_empty() {
            specs.push(TreeSpec::default());
        }
        let active = xml.attr_num("activeSpec").unwrap_or(1.0).min(specs.len() as f64);
        Self { specs, active_spec: active }
    }

    pub fn save(&self) -> XmlNode {
        let mut xml = XmlNode::new("Tree").with_attr("activeSpec", num_to_string(self.active_spec));
        for spec in &self.specs {
            xml.push(spec.save());
        }
        xml
    }
}

impl TreeSpec {
    pub fn load(xml: &XmlNode) -> Self {
        let attr = |k: &str| xml.attr(k).map(str::to_string);
        let mut spec = Self {
            title: attr("title"),
            tree_version: attr("treeVersion"),
            class_id: attr("classId"),
            ascend_class_id: attr("ascendClassId"),
            class_internal_id: attr("classInternalId"),
            ascendancy_internal_id: attr("ascendancyInternalId"),
            secondary_ascend_class_id: attr("secondaryAscendClassId"),
            nodes: attr("nodes"),
            mastery_effects: attr("masteryEffects"),
            ..Default::default()
        };
        for node in xml.nodes() {
            match node.elem.as_str() {
                "URL" => spec.url = node.first_text().map(str::to_string),
                "Sockets" => {
                    for socket in node.nodes().filter(|s| s.elem == "Socket") {
                        if let (Some(n), Some(i)) = (socket.attr("nodeId"), socket.attr("itemId")) {
                            spec.sockets.push((n.to_string(), i.to_string()));
                        }
                    }
                }
                "Overrides" => {
                    if let Some(o) = node.nodes().find(|c| c.elem == "AttributeOverride") {
                        let list = |k: &str| o.attr(k).unwrap_or_default().to_string();
                        spec.attribute_override = Some([list("strNodes"), list("dexNodes"), list("intNodes")]);
                    }
                }
                "Notes" => {
                    for note in node.nodes().filter(|n| n.elem == "Note") {
                        let Some(id) = note.attr("nodeId") else { continue };
                        let text = note.first_text().or_else(|| note.attr("text")).unwrap_or_default();
                        if !text.is_empty() {
                            spec.notes.push((id.to_string(), text.to_string()));
                        }
                    }
                }
                elem => {
                    let set = try_match(elem.as_bytes(), b"^WeaponSet(%d)", 1).ok().flatten();
                    if let (Some(set), Some(nodes)) = (set, node.attr("nodes")) {
                        let set: u8 = set.str(0).parse().unwrap_or_default();
                        spec.weapon_sets.push((set, nodes.to_string()));
                    }
                }
            }
        }
        spec
    }

    pub fn save(&self) -> XmlNode {
        let mut xml = XmlNode::new("Spec");
        let values = [
            &self.title,
            &self.tree_version,
            &self.class_id,
            &self.ascend_class_id,
            &self.class_internal_id,
            &self.ascendancy_internal_id,
            &self.secondary_ascend_class_id,
            &self.nodes,
            &self.mastery_effects,
        ];
        for (key, value) in SPEC_ATTRS.iter().zip(values) {
            xml.set_attr(key, value.clone());
        }
        // An empty `<URL>` fails `PassiveSpec:Load`, while a missing one is fine.
        if let Some(text) = &self.url {
            let mut url = XmlNode::new("URL");
            url.children.push(crate::xml::XmlChild::Text(text.clone()));
            xml.push(url);
        }
        let mut weapon_sets = self.weapon_sets.clone();
        weapon_sets.sort_by_key(|(set, _)| *set);
        for (set, nodes) in weapon_sets {
            xml.push(XmlNode::new(format!("WeaponSet{set}")).with_attr("nodes", nodes));
        }
        let mut sockets = XmlNode::new("Sockets");
        for (node_id, item_id) in &self.sockets {
            sockets.push(XmlNode::new("Socket").with_attr("nodeId", node_id).with_attr("itemId", item_id));
        }
        xml.push(sockets);
        let mut overrides = XmlNode::new("Overrides");
        let [str_nodes, dex_nodes, int_nodes] = self.attribute_override.clone().unwrap_or_default();
        overrides.push(
            XmlNode::new("AttributeOverride")
                .with_attr("strNodes", str_nodes)
                .with_attr("dexNodes", dex_nodes)
                .with_attr("intNodes", int_nodes),
        );
        xml.push(overrides);
        if !self.notes.is_empty() {
            let mut notes = XmlNode::new("Notes");
            for (node_id, text) in &self.notes {
                let mut note = XmlNode::new("Note").with_attr("nodeId", node_id);
                note.push_text(text);
                notes.push(note);
            }
            xml.push(notes);
        }
        xml
    }

    /// The allocated node ids (`nodes:gmatch("%d+")`).
    pub fn node_ids(&self) -> Vec<u32> {
        number_list(self.nodes.as_deref().unwrap_or_default())
    }

    /// (mastery node, effect) pairs.
    pub fn mastery_effect_pairs(&self) -> Vec<(u32, u32)> {
        let text = self.mastery_effects.as_deref().unwrap_or_default();
        gmatch(text, "{(%d+),(%d+)}").filter_map(|c| Some((c.str(0).parse().ok()?, c.str(1).parse().ok()?))).collect()
    }

    /// Node id -> weapon set for nodes allocated to a weapon set.
    pub fn weapon_set_nodes(&self) -> Vec<(u32, u8)> {
        self.weapon_sets.iter().flat_map(|(set, nodes)| number_list(nodes).into_iter().map(|n| (n, *set))).collect()
    }
}

impl TreeView {
    pub fn load(xml: &XmlNode) -> Self {
        let mut view = Self::default();
        if let Some(level) = xml.attr_num("zoomLevel") {
            view.zoom_level = level;
        }
        if let (Some(x), Some(y)) = (xml.attr_num("zoomX"), xml.attr_num("zoomY")) {
            view.zoom_x = x;
            view.zoom_y = y;
        }
        if let Some(search) = xml.attr("searchStr") {
            view.search_str = search.to_string();
        }
        if let Some(show) = xml.attr("showStatDifferences") {
            view.show_stat_differences = show == "true";
        }
        view
    }

    pub fn save(&self) -> XmlNode {
        XmlNode::new("TreeView")
            .with_attr("zoomLevel", num_to_string(self.zoom_level))
            .with_attr("zoomX", num_to_string(self.zoom_x))
            .with_attr("zoomY", num_to_string(self.zoom_y))
            .with_attr("searchStr", &self.search_str)
            .with_attr("showStatDifferences", self.show_stat_differences.to_string())
    }
}

fn number_list(text: &str) -> Vec<u32> {
    gmatch(text, "%d+").filter_map(|c| c.str(0).parse().ok()).collect()
}
