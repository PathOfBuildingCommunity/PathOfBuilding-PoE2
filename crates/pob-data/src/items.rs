//! Gems, item bases and minions.

use std::collections::{BTreeMap, BTreeSet};

use pob_core::{Mod, Value};
use serde::Deserialize;

use crate::serde_util::{lua_array, string_set};

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Gem {
    /// Key in `data.gems`; filled in by the loader.
    #[serde(skip)]
    pub id: String,
    pub name: String,
    pub game_id: String,
    pub variant_id: String,
    pub granted_effect_id: String,
    #[serde(default)]
    pub base_type_name: Option<String>,
    #[serde(default)]
    pub secondary_granted_effect_id: Option<String>,
    #[serde(default)]
    pub secondary_effect_name: Option<String>,
    #[serde(default)]
    pub gem_family: Option<String>,
    pub gem_type: String,
    #[serde(rename = "Tier")]
    pub tier: f64,
    pub tag_string: String,
    #[serde(deserialize_with = "string_set")]
    pub tags: BTreeSet<String>,
    pub req_str: f64,
    pub req_dex: f64,
    pub req_int: f64,
    pub natural_max_level: f64,
    #[serde(default)]
    pub weapon_requirements: Option<String>,
    #[serde(default, deserialize_with = "lua_array")]
    pub granted_effect_display_order: Vec<u32>,
    #[serde(default)]
    pub additional_granted_effect_id1: Option<String>,
    #[serde(default)]
    pub additional_granted_effect_id2: Option<String>,
    #[serde(default)]
    pub additional_granted_effect_id3: Option<String>,
    #[serde(default)]
    pub additional_stat_set1: Option<String>,
    #[serde(default)]
    pub additional_stat_set2: Option<String>,
    #[serde(default)]
    pub additional_stat_set3: Option<String>,

    /// Resolved by the loader: the primary granted effect followed by additional ones,
    /// in display order (skill ids).
    #[serde(skip)]
    pub granted_effect_list: Vec<String>,
    #[serde(skip)]
    pub additional_granted_effects: Vec<String>,
    /// A unique item's own triggered version of a skill gem, which shares the gem's name.
    #[serde(skip)]
    pub unique_triggered: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemBase {
    /// GGG base type id (the key in `data.itemBases`); filled in by the loader.
    #[serde(skip)]
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub item_type: String,
    #[serde(default)]
    pub sub_type: Option<String>,
    #[serde(default, deserialize_with = "string_set")]
    pub tags: BTreeSet<String>,
    #[serde(default)]
    pub implicit: Option<String>,
    /// `implicit` split into lines; filled in by the loader.
    #[serde(skip)]
    pub implicit_lines: Vec<String>,
    #[serde(default)]
    pub implicit_mod_types: Value,
    #[serde(default)]
    pub req: Requirements,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub quality: Option<f64>,
    #[serde(default)]
    pub socket_limit: Option<f64>,
    #[serde(default)]
    pub charm_limit: Option<f64>,
    #[serde(default)]
    pub spirit: Option<f64>,
    #[serde(default)]
    pub weapon: Option<BTreeMap<String, f64>>,
    #[serde(default)]
    pub armour: Option<BTreeMap<String, f64>>,
    #[serde(default)]
    pub flask: Option<BTreeMap<String, Value>>,
    #[serde(default)]
    pub charm: Option<BTreeMap<String, Value>>,
    #[serde(default)]
    pub granted_skills_have_no_reservation: bool,
    #[serde(default)]
    pub variant_list: Value,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Requirements {
    #[serde(default)]
    pub level: Option<f64>,
    #[serde(default)]
    pub str: Option<f64>,
    #[serde(default)]
    pub dex: Option<f64>,
    #[serde(default)]
    pub int: Option<f64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MinionData {
    /// Key in `data.minions`; filled in by the loader.
    #[serde(skip)]
    pub id: String,
    pub name: String,
    pub life: f64,
    #[serde(default)]
    pub energy_shield: Option<f64>,
    #[serde(default)]
    pub armour: Option<f64>,
    #[serde(default)]
    pub evasion: Option<f64>,
    pub fire_resist: f64,
    pub cold_resist: f64,
    pub lightning_resist: f64,
    pub chaos_resist: f64,
    #[serde(default)]
    pub companion_fire_resist: f64,
    #[serde(default)]
    pub companion_cold_resist: f64,
    #[serde(default)]
    pub companion_lightning_resist: f64,
    #[serde(default)]
    pub companion_chaos_resist: f64,
    pub damage: f64,
    pub damage_spread: f64,
    pub attack_time: f64,
    pub attack_range: f64,
    pub accuracy: f64,
    pub crit_chance: f64,
    #[serde(default)]
    pub base_damage_ignores_attack_speed: bool,
    #[serde(default)]
    pub base_movement_speed: f64,
    #[serde(default)]
    pub companion_reservation: Option<f64>,
    #[serde(default)]
    pub spectre_reservation: Option<f64>,
    #[serde(default)]
    pub monster_category: Option<String>,
    #[serde(default, deserialize_with = "lua_array")]
    pub monster_tags: Vec<String>,
    #[serde(default, deserialize_with = "lua_array")]
    pub skill_list: Vec<String>,
    #[serde(default, deserialize_with = "lua_array")]
    pub mod_list: Vec<Mod>,
    #[serde(default)]
    pub spawn_location: Value,
    /// Limit multiplier name; spectres get `ActiveSpectreLimit` from the loader.
    #[serde(default)]
    pub limit: Option<String>,
    #[serde(default)]
    pub weapon_type1: Option<String>,
    #[serde(default)]
    pub weapon_type2: Option<String>,
    /// `extraFlags` (`recommendedSpectre`, `recommendedBeast`).
    #[serde(default)]
    pub extra_flags: BTreeMap<String, bool>,
}
