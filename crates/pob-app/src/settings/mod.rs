//! `Settings.xml`: the options `main:LoadSettings` / `main:SaveSettings` persist.
//!
//! Only the options this port uses are typed; every other `Misc` attribute and every
//! other section is kept as loaded and written back unchanged.

mod accounts;
mod changes;
mod shared;

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result, bail};
use pob_build::xml::{self, XmlChild, XmlNode};
use pob_core::lua_fmt::num_to_string;

use crate::format::NumberFormat;
pub use accounts::ApiTokens;
pub use changes::{SettingsChange, request, take_requests};
pub use shared::{SharedItemSet, SharedItems};

const ROOT_ELEM: &str = "PathOfBuilding2";

/// Why `Settings.xml` wasn't loaded.
#[derive(Debug)]
pub struct LoadError {
    pub message: String,
    /// The file exists but couldn't be read or parsed (`errorReadingSettings`): the settings
    /// mustn't be saved over it.
    pub unreadable: bool,
    /// The read failed because a cloud provider holds the file (`OpenCloudErrorPopup`).
    pub cloud: bool,
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for LoadError {}

/// A `<Mode>` argument.
#[derive(Clone, Debug, PartialEq)]
pub enum ModeArg {
    Number(f64),
    Str(String),
    Bool(bool),
}

/// The screen to restore on start (`<Mode mode="..."><Arg .../></Mode>`).
#[derive(Clone, Debug, PartialEq)]
pub struct SavedMode {
    pub mode: String,
    pub args: Vec<ModeArg>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub mode: Option<SavedMode>,
    pub build_sort_mode: String,
    /// Overrides the default builds folder.
    pub build_path: Option<String>,
    pub node_power_theme: String,
    pub color_positive: String,
    pub color_negative: String,
    pub color_highlight: String,
    pub number_format: NumberFormat,
    pub show_titlebar_name: bool,
    pub edge_search_highlight: bool,
    pub default_gem_quality: f64,
    pub default_item_quality: f64,
    /// Clamped to 1..=100; `None` until set, which keeps new builds in auto level mode.
    pub default_char_level: Option<f64>,
    pub default_item_affix_quality: f64,
    pub show_warnings: bool,
    pub slot_only_tooltips: bool,
    pub migrate_augments: bool,
    pub not_supported_mod_tooltips: bool,
    pub show_flavour_text: bool,
    pub show_animations: bool,
    pub show_all_item_affixes: bool,
    pub disable_scroll_control_interaction: bool,
    pub dpi_scale_override_percent: f64,
    /// `launch.connectionProtocol`: 0 auto, 1 IPv4, 2 IPv6; `None` until the options are saved.
    pub connection_protocol: Option<f64>,
    /// `launch.proxyURL`, `<scheme>://<host:port>`.
    pub proxy_url: Option<String>,
    /// Opt-in to beta builds; the update check then takes pre-releases too.
    pub beta_test: Option<bool>,
    pub invert_slider_scroll_direction: Option<bool>,
    pub disable_dev_auto_save: Option<bool>,
    /// `Misc` attributes not modelled above, as loaded.
    pub other_misc: BTreeMap<String, String>,
    pub shared_items: SharedItems,
    /// Sections other than `Mode`, `SharedItems` and `Misc`, as loaded.
    pub other_sections: Vec<XmlNode>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: None,
            build_sort_mode: "NAME".into(),
            build_path: None,
            node_power_theme: "RED/BLUE".into(),
            color_positive: "^x33FF77".into(),
            color_negative: "^xDD0022".into(),
            color_highlight: "^xFF0000".into(),
            number_format: NumberFormat::default(),
            show_titlebar_name: true,
            edge_search_highlight: true,
            default_gem_quality: 0.0,
            default_item_quality: 20.0,
            default_char_level: None,
            default_item_affix_quality: 0.5,
            show_warnings: true,
            slot_only_tooltips: true,
            migrate_augments: true,
            not_supported_mod_tooltips: true,
            show_flavour_text: true,
            show_animations: true,
            show_all_item_affixes: true,
            disable_scroll_control_interaction: false,
            dpi_scale_override_percent: 0.0,
            connection_protocol: None,
            proxy_url: None,
            beta_test: None,
            invert_slider_scroll_direction: None,
            disable_dev_auto_save: None,
            other_misc: BTreeMap::new(),
            shared_items: SharedItems::default(),
            other_sections: Vec::new(),
        }
    }
}

/// `Misc` attributes read into typed fields (and the legacy names they replace).
const TYPED_MISC: [&str; 31] = [
    "buildSortMode",
    "buildPath",
    "nodePowerTheme",
    "colorPositive",
    "colorNegative",
    "colorHighlight",
    "showThousandsCalcs",
    "showThousandsSidebar",
    "showThousandsSeparators",
    "thousandsSeparator",
    "decimalSeparator",
    "showTitlebarName",
    "edgeSearchHighlight",
    "defaultGemQuality",
    "defaultItemQuality",
    "defaultCharLevel",
    "defaultItemAffixQuality",
    "showWarnings",
    "slotOnlyTooltips",
    "migrateAugments",
    "notSupportedModTooltips",
    "showFlavourText",
    "showAnimations",
    "showAllItemAffixes",
    "disableScrollControlInteraction",
    "dpiScaleOverridePercent",
    "connectionProtocol",
    "proxyURL",
    "betaTest",
    "invertSliderScrollDirection",
    "disableDevAutoSave",
];

impl Settings {
    /// Loads `Settings.xml`; a missing file gives the defaults.
    pub fn load(path: &Path) -> Result<Self, LoadError> {
        let unreadable = |message: String| LoadError { message, unreadable: true, cloud: false };
        let text = match crate::cloud::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.downcast_ref::<std::io::Error>().is_some_and(|e| e.kind() == std::io::ErrorKind::NotFound) => return Ok(Self::default()),
            Err(e) => return Err(LoadError { cloud: e.downcast_ref::<crate::cloud::CloudReadError>().is_some(), ..unreadable(format!("{e:#}")) }),
        };
        if text.trim().is_empty() {
            return Err(unreadable(format!("{} is empty", path.display())));
        }
        if let Err(e) = xml::parse(&text) {
            return Err(unreadable(format!("Error parsing 'Settings.xml': {e:#}")));
        }
        Self::parse(&text).map_err(|e| LoadError { message: format!("{e:#}"), unreadable: false, cloud: false })
    }

    pub fn parse(text: &str) -> Result<Self> {
        let root = match xml::parse(text)?.into_iter().next() {
            Some(XmlChild::Node(root)) if root.elem == ROOT_ELEM => root,
            _ => bail!("Error parsing 'Settings.xml': '{ROOT_ELEM}' root element missing"),
        };
        let mut settings = Self::default();
        for node in root.nodes() {
            match node.elem.as_str() {
                "Mode" => settings.mode = load_mode(node),
                "Misc" => settings.load_misc(node),
                shared::ELEM => settings.shared_items = SharedItems::load(node),
                _ => settings.other_sections.push(node.clone()),
            }
        }
        Ok(settings)
    }

    fn load_misc(&mut self, node: &XmlNode) {
        let text = |key: &str| node.attr(key).map(str::to_string);
        let flag = |key: &str| node.attr(key).map(|v| v == "true");
        let num = |key: &str| node.attr_num(key);
        if let Some(v) = text("buildSortMode") {
            self.build_sort_mode = v;
        }
        self.build_path = text("buildPath");
        if let Some(v) = text("nodePowerTheme") {
            self.node_power_theme = v;
        }
        if let Some(v) = text("colorPositive") {
            self.color_positive = v;
        }
        if let Some(v) = text("colorNegative") {
            self.color_negative = v;
        }
        if let Some(v) = text("colorHighlight") {
            self.color_highlight = v;
        }
        let fmt = &mut self.number_format;
        if let Some(v) = flag("showThousandsCalcs").or_else(|| flag("showThousandsSidebar")) {
            fmt.show_thousands_separators = v;
        }
        if let Some(v) = flag("showThousandsSeparators") {
            fmt.show_thousands_separators = v;
        }
        if let Some(v) = text("thousandsSeparator") {
            fmt.thousands_separator = v;
        }
        if let Some(v) = text("decimalSeparator") {
            fmt.decimal_separator = v;
        }
        let bools: [(&str, &mut bool); 10] = [
            ("showTitlebarName", &mut self.show_titlebar_name),
            ("edgeSearchHighlight", &mut self.edge_search_highlight),
            ("showWarnings", &mut self.show_warnings),
            ("slotOnlyTooltips", &mut self.slot_only_tooltips),
            ("migrateAugments", &mut self.migrate_augments),
            ("notSupportedModTooltips", &mut self.not_supported_mod_tooltips),
            ("showFlavourText", &mut self.show_flavour_text),
            ("showAnimations", &mut self.show_animations),
            ("showAllItemAffixes", &mut self.show_all_item_affixes),
            ("disableScrollControlInteraction", &mut self.disable_scroll_control_interaction),
        ];
        for (key, target) in bools {
            if let Some(v) = flag(key) {
                *target = v;
            }
        }
        if node.attr("defaultGemQuality").is_some() {
            self.default_gem_quality = num("defaultGemQuality").unwrap_or(0.0).min(23.0);
        }
        if node.attr("defaultItemQuality").is_some() {
            self.default_item_quality = num("defaultItemQuality").unwrap_or(20.0).min(30.0);
        }
        if node.attr("defaultCharLevel").is_some() {
            self.default_char_level = Some(num("defaultCharLevel").unwrap_or(1.0).clamp(1.0, 100.0));
        }
        if node.attr("defaultItemAffixQuality").is_some() {
            self.default_item_affix_quality = num("defaultItemAffixQuality").unwrap_or(0.5).min(1.0);
        }
        if node.attr("dpiScaleOverridePercent").is_some() {
            self.dpi_scale_override_percent = num("dpiScaleOverridePercent").unwrap_or(0.0);
        }
        self.connection_protocol = num("connectionProtocol");
        self.proxy_url = text("proxyURL");
        self.beta_test = flag("betaTest");
        self.invert_slider_scroll_direction = flag("invertSliderScrollDirection");
        self.disable_dev_auto_save = flag("disableDevAutoSave");
        self.other_misc = node.attrib.iter().filter(|(k, _)| !TYPED_MISC.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect();
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, self.compose()).with_context(|| format!("writing {}", path.display()))
    }

    /// The `Settings.xml` text: `Mode` (when set), the preserved sections, `SharedItems`,
    /// then `Misc`.
    pub fn compose(&self) -> String {
        let mut root = XmlNode::new(ROOT_ELEM);
        if let Some(mode) = &self.mode {
            root.push(save_mode(mode));
        }
        for section in &self.other_sections {
            root.push(section.clone());
        }
        root.push(self.shared_items.save());
        root.push(self.save_misc());
        xml::compose(&root)
    }

    fn save_misc(&self) -> XmlNode {
        let mut node = XmlNode::new("Misc");
        node.attrib = self.other_misc.clone();
        let fmt = &self.number_format;
        let attrs = [
            ("buildSortMode", self.build_sort_mode.clone()),
            ("nodePowerTheme", self.node_power_theme.clone()),
            ("colorPositive", self.color_positive.clone()),
            ("colorNegative", self.color_negative.clone()),
            ("colorHighlight", self.color_highlight.clone()),
            ("showThousandsSeparators", fmt.show_thousands_separators.to_string()),
            ("thousandsSeparator", fmt.thousands_separator.clone()),
            ("decimalSeparator", fmt.decimal_separator.clone()),
            ("showTitlebarName", self.show_titlebar_name.to_string()),
            ("edgeSearchHighlight", self.edge_search_highlight.to_string()),
            ("defaultGemQuality", num_to_string(self.default_gem_quality)),
            ("defaultItemQuality", num_to_string(self.default_item_quality)),
            ("defaultCharLevel", num_to_string(self.default_char_level.unwrap_or(1.0))),
            ("defaultItemAffixQuality", num_to_string(self.default_item_affix_quality)),
            ("showWarnings", self.show_warnings.to_string()),
            ("slotOnlyTooltips", self.slot_only_tooltips.to_string()),
            ("migrateAugments", self.migrate_augments.to_string()),
            ("notSupportedModTooltips", self.not_supported_mod_tooltips.to_string()),
            ("showFlavourText", self.show_flavour_text.to_string()),
            ("showAnimations", self.show_animations.to_string()),
            ("showAllItemAffixes", self.show_all_item_affixes.to_string()),
            ("disableScrollControlInteraction", self.disable_scroll_control_interaction.to_string()),
            ("dpiScaleOverridePercent", num_to_string(self.dpi_scale_override_percent)),
            ("connectionProtocol", self.connection_protocol.map_or_else(|| "nil".into(), num_to_string)),
            ("betaTest", lua_bool(self.beta_test)),
            ("invertSliderScrollDirection", lua_bool(self.invert_slider_scroll_direction)),
            ("disableDevAutoSave", lua_bool(self.disable_dev_auto_save)),
        ];
        for (key, value) in attrs {
            node.attrib.insert(key.to_string(), value);
        }
        node.set_attr("buildPath", self.build_path.clone());
        node.set_attr("proxyURL", self.proxy_url.clone());
        node
    }
}

/// `tostring(flag)`: Lua writes an unset flag as `nil`, which reads back as false.
fn lua_bool(flag: Option<bool>) -> String {
    flag.map_or_else(|| "nil".into(), |b| b.to_string())
}

fn load_mode(node: &XmlNode) -> Option<SavedMode> {
    let mode = node.attr("mode")?.to_string();
    let args = node
        .nodes()
        .filter(|c| c.elem == "Arg")
        .filter_map(|c| {
            if let Some(n) = c.attr("number") {
                return Some(ModeArg::Number(pob_build::lua::lua_tonumber(n).unwrap_or(0.0)));
            }
            if let Some(s) = c.attr("string") {
                return Some(ModeArg::Str(s.to_string()));
            }
            c.attr("boolean").map(|b| ModeArg::Bool(b == "true"))
        })
        .collect();
    Some(SavedMode { mode, args })
}

fn save_mode(mode: &SavedMode) -> XmlNode {
    let mut node = XmlNode::new("Mode").with_attr("mode", &mode.mode);
    for arg in &mode.args {
        let (key, value) = match arg {
            ModeArg::Number(n) => ("number", num_to_string(*n)),
            ModeArg::Str(s) => ("string", s.clone()),
            ModeArg::Bool(b) => ("boolean", b.to_string()),
        };
        node.push(XmlNode::new("Arg").with_attr(key, value));
    }
    node
}

#[cfg(test)]
mod tests {
    use super::*;

    const LUA_WRITTEN: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<PathOfBuilding2>
	<Mode mode="BUILD">
		<Arg string="C:\Builds\spark.xml"/>
		<Arg string="spark"/>
		<Arg number="3"/>
		<Arg boolean="true"/>
	</Mode>
	<Accounts lastAccountName="someone" lastRealm="PC">
		<Account accountName="someone"/>
	</Accounts>
	<SharedItems>
		<Item>Rarity: NORMAL
Iron Hat</Item>
		<ItemSet title="Boss">
			<Item slotName="Helmet">Rarity: NORMAL
Iron Hat</Item>
		</ItemSet>
	</SharedItems>
	<Misc buildSortMode="EDITED" nodePowerTheme="RED/GREEN" showThousandsSeparators="false" thousandsSeparator="." decimalSeparator="," defaultCharLevel="250" defaultGemQuality="40" showWarnings="false" betaTest="true" connectionProtocol="nil" lastExportedWebsite="pastebin"/>
</PathOfBuilding2>
"#;

    #[test]
    fn parses_lua_settings() {
        let s = Settings::parse(LUA_WRITTEN).unwrap();
        let mode = s.mode.as_ref().unwrap();
        assert_eq!(mode.mode, "BUILD");
        assert_eq!(mode.args, vec![ModeArg::Str(r"C:\Builds\spark.xml".into()), ModeArg::Str("spark".into()), ModeArg::Number(3.0), ModeArg::Bool(true)]);
        assert_eq!(s.build_sort_mode, "EDITED");
        assert_eq!(s.node_power_theme, "RED/GREEN");
        assert!(!s.number_format.show_thousands_separators);
        assert_eq!(s.number_format.thousands_separator, ".");
        assert_eq!(s.number_format.decimal_separator, ",");
        assert_eq!(s.default_char_level, Some(100.0));
        assert_eq!(s.default_gem_quality, 23.0);
        assert!(!s.show_warnings);
        assert_eq!(s.other_misc.get("lastExportedWebsite").map(String::as_str), Some("pastebin"));
        assert_eq!(s.other_sections.iter().map(|n| n.elem.as_str()).collect::<Vec<_>>(), ["Accounts"]);
        assert_eq!(s.shared_items.items, ["Rarity: NORMAL\nIron Hat"]);
        assert_eq!((s.beta_test, s.connection_protocol), (Some(true), None));
        let set = &s.shared_items.sets[0];
        assert_eq!((set.title.as_deref(), set.slots.as_slice()), (Some("Boss"), [("Helmet".to_string(), "Rarity: NORMAL\nIron Hat".to_string())].as_slice()));
    }

    #[test]
    fn round_trips_through_compose() {
        // Unset flags are written as `nil` and read back as false, as in Lua, so the first
        // save settles them.
        let original = Settings::parse(&Settings::parse(LUA_WRITTEN).unwrap().compose()).unwrap();
        let reparsed = Settings::parse(&original.compose()).unwrap();
        assert_eq!(reparsed, original);

        let mut changed = Settings { build_path: Some(r"D:\My Builds".into()), default_char_level: Some(42.0), ..Settings::default() };
        changed.number_format.thousands_separator = " ".into();
        changed.mode = Some(SavedMode { mode: "LIST".into(), args: vec![ModeArg::Str("folder/".into())] });
        changed.connection_protocol = Some(2.0);
        changed.proxy_url = Some("socks5://localhost:1080".into());
        changed.beta_test = Some(true);
        changed.invert_slider_scroll_direction = Some(false);
        changed.disable_dev_auto_save = Some(false);
        assert_eq!(Settings::parse(&changed.compose()).unwrap(), changed);
    }

    #[test]
    fn save_and_load_file() {
        let dir = std::env::temp_dir().join(format!("pob-app-settings-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("Settings.xml");
        assert_eq!(Settings::load(&path).unwrap(), Settings::default());
        let settings = Settings::parse(&Settings::parse(LUA_WRITTEN).unwrap().compose()).unwrap();
        settings.save(&path).unwrap();
        assert_eq!(Settings::load(&path).unwrap(), settings);
        std::fs::write(&path, "").unwrap();
        assert!(Settings::load(&path).unwrap_err().unreadable);
        std::fs::write(&path, "<PathOfBuilding2><Misc").unwrap();
        assert!(Settings::load(&path).unwrap_err().unreadable);
        std::fs::write(&path, "<Other/>").unwrap();
        assert!(!Settings::load(&path).unwrap_err().unreadable);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
