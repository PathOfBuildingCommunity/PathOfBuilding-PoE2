//! The `<Build>` section (`buildMode:Load` / `buildMode:Save`).

use pob_core::lua_fmt::num_to_string;

use crate::xml::XmlNode;

pub const LEGACY_TARGET_VERSION: &str = "0_0";
pub const LIVE_TARGET_VERSION: &str = "0_1";

/// Elements written from calculation output, which loading ignores.
const CALC_OUTPUT_ELEMS: [&str; 4] = ["PlayerStat", "MinionStat", "FullDPSSkill", "Buffs"];

#[derive(Clone, Debug, PartialEq)]
pub struct BuildInfo {
    pub target_version: String,
    pub view_mode: String,
    /// Clamped to 1..=100.
    pub character_level: f64,
    pub character_level_auto_mode: bool,
    /// Saved from the active passive spec; kept as loaded until the tree owns it.
    pub class_name: Option<String>,
    pub ascend_class_name: Option<String>,
    /// 1-based index into the active skill set's socket groups.
    pub main_socket_group: f64,
    /// Minion ids; unknown ids are dropped on load.
    pub spectres: Vec<String>,
    pub beasts: Vec<String>,
    pub timeless_data: TimelessData,
    /// `PlayerStat`, `MinionStat`, `FullDPSSkill` and `Buffs` as loaded. Lua rebuilds
    /// them from the calculation output on every save.
    pub calc_outputs: Vec<XmlNode>,
}

impl Default for BuildInfo {
    fn default() -> Self {
        Self {
            target_version: LIVE_TARGET_VERSION.into(),
            view_mode: "TREE".into(),
            character_level: 1.0,
            character_level_auto_mode: true,
            class_name: None,
            ascend_class_name: None,
            main_socket_group: 1.0,
            spectres: Vec::new(),
            beasts: Vec::new(),
            timeless_data: TimelessData::default(),
            calc_outputs: Vec::new(),
        }
    }
}

/// The timeless jewel search settings.
#[derive(Clone, Debug, PartialEq)]
pub struct TimelessData {
    pub jewel_type_id: Option<f64>,
    pub conqueror_type_id: Option<f64>,
    pub devotion_variant1: f64,
    pub devotion_variant2: f64,
    pub jewel_socket_id: Option<f64>,
    pub fallback_weight_mode_idx: Option<f64>,
    pub socket_filter: bool,
    pub socket_filter_distance: Option<f64>,
    pub search_list: Option<String>,
    pub search_list_fallback: Option<String>,
}

impl Default for TimelessData {
    fn default() -> Self {
        Self {
            jewel_type_id: None,
            conqueror_type_id: None,
            devotion_variant1: 1.0,
            devotion_variant2: 1.0,
            jewel_socket_id: None,
            fallback_weight_mode_idx: None,
            socket_filter: false,
            socket_filter_distance: None,
            search_list: Some(String::new()),
            search_list_fallback: Some(String::new()),
        }
    }
}

impl BuildInfo {
    pub fn load(xml: &XmlNode) -> Self {
        let minions = &pob_data::global().minions;
        let known_minion = |n: &XmlNode| n.attr("id").filter(|id| minions.contains_key(*id)).map(str::to_string);
        let mut info = Self {
            target_version: xml.attr("targetVersion").unwrap_or(LEGACY_TARGET_VERSION).to_string(),
            character_level: xml.attr_num("level").unwrap_or(1.0).clamp(1.0, 100.0),
            character_level_auto_mode: xml.attr("characterLevelAutoMode") == Some("true"),
            class_name: xml.attr("className").map(str::to_string),
            ascend_class_name: xml.attr("ascendClassName").map(str::to_string),
            main_socket_group: xml
                .attr_num("mainSkillIndex")
                .or_else(|| xml.attr_num("mainSocketGroup"))
                .unwrap_or(1.0),
            ..Self::default()
        };
        if let Some(mode) = xml.attr("viewMode") {
            info.view_mode = mode.to_string();
        }
        for child in xml.nodes() {
            match child.elem.as_str() {
                "Spectre" => info.spectres.extend(known_minion(child)),
                "BeastCompanion" => info.beasts.extend(known_minion(child)),
                "TimelessData" => info.timeless_data = TimelessData::load(child),
                e if CALC_OUTPUT_ELEMS.contains(&e) => info.calc_outputs.push(child.clone()),
                _ => {}
            }
        }
        info
    }

    pub fn save(&self) -> XmlNode {
        let mut xml = XmlNode::new("Build")
            .with_attr("targetVersion", &self.target_version)
            .with_attr("viewMode", &self.view_mode)
            .with_attr("level", num_to_string(self.character_level))
            .with_attr("mainSocketGroup", num_to_string(self.main_socket_group))
            .with_attr("characterLevelAutoMode", self.character_level_auto_mode.to_string());
        xml.set_attr("className", self.class_name.clone());
        xml.set_attr("ascendClassName", self.ascend_class_name.clone());
        for id in &self.spectres {
            xml.push(XmlNode::new("Spectre").with_attr("id", id));
        }
        for id in &self.beasts {
            xml.push(XmlNode::new("BeastCompanion").with_attr("id", id));
        }
        for node in &self.calc_outputs {
            xml.push(node.clone());
        }
        xml.push(self.timeless_data.save());
        xml
    }
}

impl TimelessData {
    fn load(node: &XmlNode) -> Self {
        Self {
            jewel_type_id: node.attr_num("jewelTypeId"),
            conqueror_type_id: node.attr_num("conquerorTypeId"),
            devotion_variant1: node.attr_num("devotionVariant1").unwrap_or(1.0),
            devotion_variant2: node.attr_num("devotionVariant2").unwrap_or(1.0),
            jewel_socket_id: node.attr_num("jewelSocketId"),
            fallback_weight_mode_idx: node.attr_num("fallbackWeightModeIdx"),
            socket_filter: node.attr("socketFilter") == Some("true"),
            socket_filter_distance: Some(node.attr_num("socketFilterDistance").unwrap_or(0.0)),
            search_list: node.attr("searchList").map(str::to_string),
            search_list_fallback: node.attr("searchListFallback").map(str::to_string),
        }
    }

    fn save(&self) -> XmlNode {
        let mut xml = XmlNode::new("TimelessData")
            .with_attr("devotionVariant1", num_to_string(self.devotion_variant1))
            .with_attr("devotionVariant2", num_to_string(self.devotion_variant2));
        xml.set_attr("jewelTypeId", self.jewel_type_id.map(num_to_string));
        xml.set_attr("conquerorTypeId", self.conqueror_type_id.map(num_to_string));
        xml.set_attr("jewelSocketId", self.jewel_socket_id.map(num_to_string));
        xml.set_attr("fallbackWeightModeIdx", self.fallback_weight_mode_idx.map(num_to_string));
        xml.set_attr("socketFilter", self.socket_filter.then_some("true"));
        xml.set_attr("socketFilterDistance", self.socket_filter_distance.map(num_to_string));
        xml.set_attr("searchList", self.search_list.clone());
        xml.set_attr("searchListFallback", self.search_list_fallback.clone());
        xml
    }
}
