//! The trade data files: `Data/QueryMods.lua` (trade stats per mod type with the value
//! ranges each item category can roll), `Data/TradeSiteStats.lua` (the trade site's
//! `api/trade2/data/stats`) and `Data/CurrencyNames.lua`, read from their JSON dumps.
//!
//! The mod table and the trade stats are read from the user data folder when
//! [`crate::init_mods`] wrote them there, else from the shipped data.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{OnceLock, RwLock};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

pub const QUERY_MODS_FILE: &str = "query_mods.json";
pub const TRADE_STATS_FILE: &str = "trade_site_stats.json";

/// A trade site stat (`tradeMod`, or an entry of `TradeSiteStats`).
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct TradeStat {
    pub id: String,
    pub text: String,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
}

/// `specialCaseData`: replacement texts for stats whose singular or plural form differs
/// from the trade text.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpecialCase {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub override_mod_line_singular: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub override_mod_line_plural: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub override_mod_line: Option<String>,
}

/// The rollable range of a mod in one item category.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct ModRange {
    pub min: f64,
    pub max: f64,
}

/// An entry of `QueryMods[modType]`.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryMod {
    pub trade_mod: TradeStat,
    #[serde(default)]
    pub special_case_data: SpecialCase,
    #[serde(default, skip_serializing_if = "is_false")]
    pub invert_on_negative: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub use_positive_sign: bool,
    /// The item categories (`tradeCategoryNames` keys) the mod rolls on.
    #[serde(flatten)]
    pub ranges: BTreeMap<String, ModRange>,
}

/// `QueryMods`: mod type (`Explicit`, `Implicit`, ...) -> trade hash -> mod.
pub type QueryMods = BTreeMap<String, BTreeMap<String, QueryMod>>;

/// A category of `TradeSiteStats` (`explicit`, `implicit`, `pseudo`, ...).
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct StatCategory {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub entries: Vec<TradeStat>,
}

static USER_DIR: OnceLock<PathBuf> = OnceLock::new();
static QUERY_MODS: Installed<QueryMods> = Installed::new();
static TRADE_STATS: Installed<Vec<StatCategory>> = Installed::new();

/// Where [`crate::init_mods`] writes the files and where they are read from first. Takes
/// effect for the first call only.
pub fn set_user_data_dir(dir: PathBuf) {
    let _ = USER_DIR.set(dir);
}

pub fn user_data_dir() -> Option<&'static Path> {
    USER_DIR.get().map(PathBuf::as_path)
}

/// The mod table searches are generated from: the installed one, else the user data
/// folder's, else the shipped one, else (until [`crate::init_mods`] makes one) an empty table.
pub fn query_mods() -> &'static QueryMods {
    QUERY_MODS.get_or_load(QUERY_MODS_FILE)
}

/// Whether there is a mod table to search with.
pub fn query_mods_available() -> bool {
    !query_mods().is_empty()
}

pub fn install_query_mods(mods: QueryMods) {
    QUERY_MODS.install(mods);
}

/// `tradeHelpers.getTradeStats()`, from the same places as [`query_mods`].
pub fn trade_stats() -> &'static [StatCategory] {
    TRADE_STATS.get_or_load(TRADE_STATS_FILE)
}

pub fn install_trade_stats(stats: Vec<StatCategory>) {
    TRADE_STATS.install(stats);
}

/// A data file loaded on first use and replaceable later. Values are leaked so the
/// references a running search holds into a replaced one stay valid.
struct Installed<T: 'static>(RwLock<Option<&'static T>>);

impl<T: serde::de::DeserializeOwned + Default + Send + Sync> Installed<T> {
    const fn new() -> Self {
        Self(RwLock::new(None))
    }

    fn get_or_load(&self, name: &str) -> &'static T {
        if let Some(value) = *self.0.read().expect("data lock") {
            return value;
        }
        let mut current = self.0.write().expect("data lock");
        if let Some(value) = *current {
            return value;
        }
        let value = match data_file(name) {
            Some(path) => read(&path).unwrap_or_else(|e| panic!("loading {name}: {e:#}")),
            None => T::default(),
        };
        let value: &'static T = Box::leak(Box::new(value));
        *current = Some(value);
        value
    }

    fn install(&self, value: T) {
        *self.0.write().expect("data lock") = Some(Box::leak(Box::new(value)));
    }
}

/// The user data folder's copy of a file, else the shipped one, if either exists.
fn data_file(name: &str) -> Option<PathBuf> {
    let user = user_data_dir().map(|dir| dir.join(name));
    let shipped = pob_data::global().dir.join(name);
    user.into_iter().chain([shipped]).find(|p| p.is_file())
}

/// `Data/CurrencyNames.lua`: base type id -> currency name.
pub fn currency_names() -> &'static BTreeMap<String, String> {
    static CELL: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    CELL.get_or_init(|| read(&pob_data::global().dir.join("currency_names.json")).expect("loading currency_names.json"))
}

/// `getStatEntries(modType)`: the trade site stats of the category a mod type searches.
pub fn stat_entries(mod_type: &str) -> Option<&'static [TradeStat]> {
    stat_entries_in(trade_stats(), mod_type)
}

/// [`stat_entries`] over the given stats.
pub fn stat_entries_in<'a>(stats: &'a [StatCategory], mod_type: &str) -> Option<&'a [TradeStat]> {
    let category = match mod_type {
        "Explicit" | "HeartOfTheWell" | "AgainstTheDarkness" => "explicit",
        "Implicit" => "implicit",
        "Corrupted" | "AllocatesXEnchant" | "Enchant" => "enchant",
        "Rune" => "rune",
        "pseudo" => "pseudo",
        _ => return None,
    };
    stats.iter().find(|c| c.id == category).map(|c| c.entries.as_slice())
}

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let text = std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("parsing {}", path.display()))
}

fn is_false(b: &bool) -> bool {
    !b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_query_mods() {
        let mods = query_mods();
        let explicit = &mods["Explicit"];
        assert!(explicit.len() > 100);
        let melee = &explicit["1002362373"];
        assert_eq!(melee.trade_mod.id, "explicit.stat_1002362373");
        assert_eq!(melee.ranges["AnyJewel"], ModRange { min: 5.0, max: 15.0 });
        assert!(!melee.ranges.contains_key("tradeMod"));
        assert!(mods["AllocatesXEnchant"].len() > 100);
    }

    #[test]
    fn stat_entries_by_mod_type() {
        assert!(stat_entries("Explicit").is_some_and(|e| e.iter().all(|s| s.id.starts_with("explicit."))));
        assert!(stat_entries("Corrupted").is_some_and(|e| e.iter().all(|s| s.id.starts_with("enchant."))));
        assert!(stat_entries("Unknown").is_none());
    }
}
