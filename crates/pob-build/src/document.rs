//! A whole build file (`buildMode:LoadDB` / `buildMode:SaveDB`).

use anyhow::{Result, bail};

use crate::config::{BuildEnv, ConfigTab, ModParser};
use crate::sections::{
    BuildInfo, CalcsSection, ImportSection, ItemsSection, PartySection, TreeSection, TreeView, load_notes, save_notes,
};
use crate::share;
use crate::skills::SkillsTab;
use crate::xml::{self, XmlChild, XmlNode};

const ROOT_ELEM: &str = "PathOfBuilding2";

/// Calcs tab inputs of old builds and the config inputs that replaced them.
const CALC_SETTINGS: [(&str, &str); 26] = [
    ("Cond_LowLife", "conditionLowLife"),
    ("Cond_FullLife", "conditionFullLife"),
    ("Cond_LowMana", "conditionLowMana"),
    ("Cond_FullMana", "conditionFullMana"),
    ("buff_power", "usePowerCharges"),
    ("buff_frenzy", "useFrenzyCharges"),
    ("buff_endurance", "useEnduranceCharges"),
    ("CondBuff_Onslaught", "buffOnslaught"),
    ("CondBuff_Phasing", "buffPhasing"),
    ("CondBuff_Fortify", "buffFortify"),
    ("CondBuff_UsingFlask", "conditionUsingFlask"),
    ("buff_pendulum", "usePendulum"),
    ("CondEff_EnemyCursed", "conditionEnemyCursed"),
    ("CondEff_EnemyBleeding", "conditionEnemyBleeding"),
    ("CondEff_EnemyPoisoned", "conditionEnemyPoisoned"),
    ("CondEff_EnemyBurning", "conditionEnemyBurning"),
    ("CondEff_EnemyIgnited", "conditionEnemyIgnited"),
    ("CondEff_EnemyChilled", "conditionEnemyChilled"),
    ("CondEff_EnemyFrozen", "conditionEnemyFrozen"),
    ("CondEff_EnemyShocked", "conditionEnemyShocked"),
    ("effective_physicalRed", "enemyPhysicalReduction"),
    ("effective_fireResist", "enemyFireResist"),
    ("effective_coldResist", "enemyColdResist"),
    ("effective_lightningResist", "enemyLightningResist"),
    ("effective_chaosResist", "enemyChaosResist"),
    ("effective_enemyIsBoss", "enemyIsBoss"),
];

pub struct BuildDocument {
    pub build: BuildInfo,
    pub calcs: CalcsSection,
    pub config: ConfigTab,
    pub import: ImportSection,
    pub items: ItemsSection,
    pub notes: String,
    pub party: PartySection,
    pub skills: SkillsTab,
    pub tree: TreeSection,
    pub tree_view: TreeView,
    /// Sections no loader knows, in file order. Lua drops them on save; they are
    /// written back after the known sections here.
    pub unknown_sections: Vec<XmlNode>,
}

impl Default for BuildDocument {
    fn default() -> Self {
        Self::new()
    }
}

impl BuildDocument {
    /// A new, empty build, with the config placeholders a new build starts with.
    pub fn new() -> Self {
        let mut doc = Self {
            build: BuildInfo::default(),
            calcs: CalcsSection::default(),
            config: ConfigTab::new(),
            import: ImportSection::default(),
            items: ItemsSection::default(),
            notes: String::new(),
            party: PartySection::default(),
            skills: SkillsTab::new(),
            tree: TreeSection::default(),
            tree_view: TreeView::default(),
            unknown_sections: Vec::new(),
        };
        doc.build_config_mod_list(None);
        doc
    }

    /// Loads a build file. The config mod lists are built without a mod parser, which
    /// settles the placeholders the enemy options derive; call
    /// [`BuildDocument::build_config_mod_list`] with one to get custom modifiers too.
    pub fn load(xml_text: &str) -> Result<Self> {
        let root = match xml::parse(xml_text)?.into_iter().next() {
            Some(XmlChild::Node(root)) if root.elem == ROOT_ELEM => root,
            _ => bail!("'{ROOT_ELEM}' root element missing"),
        };
        let mut doc = Self::new();
        if let Some(build) = root.nodes().find(|n| n.elem == "Build") {
            doc.build = BuildInfo::load(build);
        }
        for node in root.nodes() {
            match node.elem.as_str() {
                "Build" => {}
                "Calcs" => doc.calcs = CalcsSection::load(node),
                "Config" => {
                    doc.config.load(node)?;
                    doc.build_config_mod_list(None);
                }
                "Import" => doc.import = ImportSection::load(node),
                "Items" => doc.items = ItemsSection::load(node),
                "Notes" => doc.notes = load_notes(node),
                "Party" => doc.party = PartySection::load(node),
                "Skills" => doc.skills.load(node),
                "Tree" | "Spec" => doc.tree = TreeSection::load(node),
                "TreeView" => doc.tree_view = TreeView::load(node),
                _ => doc.unknown_sections.push(node.clone()),
            }
        }
        if doc.config.active().input.is_empty() {
            doc.import_calc_settings();
        }
        Ok(doc)
    }

    /// `ConfigTab:ImportCalcSettings`: moves the settings old builds kept in the Calcs tab
    /// into the active config set.
    fn import_calc_settings(&mut self) {
        for (old, new) in CALC_SETTINGS {
            let Some(value) = self.calcs.input.remove(old) else { continue };
            self.config.active_mut().input.insert(new.to_string(), value);
        }
        self.build_config_mod_list(None);
    }

    /// Writes the build file: `Build` first, then the sections in key order, then
    /// any unknown sections.
    pub fn save(&self) -> String {
        let mut root = XmlNode::new(ROOT_ELEM);
        root.push(self.build.save());
        root.push(self.calcs.save());
        root.push(self.config.save());
        root.push(self.import.save());
        root.push(self.items.save());
        root.push(save_notes(&self.notes));
        root.push(self.party.save());
        root.push(self.skills.save());
        root.push(self.tree.save());
        root.push(self.tree_view.save());
        for section in &self.unknown_sections {
            root.push(section.clone());
        }
        xml::compose(&root)
    }

    /// Loads a build sharing code.
    pub fn from_code(code: &str) -> Result<Self> {
        Self::load(&share::decode_build_code(code)?)
    }

    pub fn to_code(&self) -> Result<String> {
        share::encode_build_code(&self.save())
    }

    /// Rebuilds the config tab's player and enemy mod lists for this build.
    pub fn build_config_mod_list(&mut self, mod_parser: Option<&dyn ModParser>) {
        let env = BuildEnv { character_level: self.build.character_level, mod_parser };
        self.config.build_mod_list(&env);
    }
}
