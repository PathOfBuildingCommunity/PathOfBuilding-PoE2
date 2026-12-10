//! What item code needs from its surroundings: the mod line parser (`modLib.parseMod`),
//! the unique database and the user settings Lua reads from `main`.

use pob_core::Mod;

use crate::unique_db::UniqueDb;

/// `modLib.parseMod(line)`: the parsed mods (or `None` when the line is not
/// understood) and any unparsed remainder.
pub type ParsedMod = (Option<Vec<Mod>>, Option<String>);

/// The `main` settings item code reads.
#[derive(Clone, Debug)]
pub struct ItemSettings {
    /// `main.defaultItemAffixQuality`: the roll (0-1) used for ranges with no stored roll.
    pub default_item_affix_quality: f64,
    /// `main.defaultItemQuality`.
    pub default_item_quality: f64,
    /// `main.notSupportedModTooltips`.
    pub not_supported_mod_tooltips: bool,
    /// `main.notSupportedTooltipText`.
    pub not_supported_tooltip_text: String,
    /// `launch.devModeAlt`.
    pub dev_mode_alt: bool,
}

impl Default for ItemSettings {
    fn default() -> Self {
        Self {
            default_item_affix_quality: 0.5,
            default_item_quality: 20.0,
            not_supported_mod_tooltips: true,
            not_supported_tooltip_text: " ^8(Not supported in PoB yet)".into(),
            dev_mode_alt: false,
        }
    }
}

pub struct ItemContext<'a> {
    pub parse_mod: &'a dyn Fn(&str) -> ParsedMod,
    /// `main.uniqueDB`; `None` behaves like an empty database.
    pub unique_db: Option<&'a UniqueDb>,
    pub settings: ItemSettings,
}

impl<'a> ItemContext<'a> {
    pub fn new(parse_mod: &'a dyn Fn(&str) -> ParsedMod) -> Self {
        Self {
            parse_mod,
            unique_db: None,
            settings: ItemSettings::default(),
        }
    }

    pub fn with_unique_db(mut self, db: &'a UniqueDb) -> Self {
        self.unique_db = Some(db);
        self
    }

    pub fn parse_mod(&self, line: &str) -> ParsedMod {
        (self.parse_mod)(line)
    }

    /// The same parser and settings with a different unique database.
    pub fn with_db<'b>(&'b self, db: Option<&'b UniqueDb>) -> ItemContext<'b> {
        ItemContext {
            parse_mod: self.parse_mod,
            unique_db: db,
            settings: self.settings.clone(),
        }
    }
}
