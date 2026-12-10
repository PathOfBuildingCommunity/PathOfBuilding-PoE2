//! Granted effects (skills and supports) from `data/skills/*.json`.

use std::collections::{BTreeMap, BTreeSet};

use pob_core::{Mod, SkillType, Table, Value};
use serde::Deserialize;

use crate::serde_util::{int_map, lua_array, opt_skill_type_set, opt_string_set, skill_type_list, skill_type_set, string_set};

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrantedEffect {
    /// Key in `data.skills`; filled in by the loader.
    #[serde(skip)]
    pub id: String,
    /// `"Skill:<id>"`; filled in by the loader.
    #[serde(skip)]
    pub mod_source: String,
    /// Whether any mod carries a `GlobalEffect` tag; filled in by the loader.
    #[serde(skip)]
    pub has_global_effect: bool,

    pub name: String,
    #[serde(default)]
    pub base_type_name: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub color: Option<u8>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "skill_type_set")]
    pub skill_types: BTreeSet<SkillType>,
    #[serde(default, deserialize_with = "opt_skill_type_set")]
    pub minion_skill_types: Option<BTreeSet<SkillType>>,
    #[serde(default, deserialize_with = "skill_type_list")]
    pub require_skill_types: Vec<SkillType>,
    #[serde(default, deserialize_with = "skill_type_list")]
    pub add_skill_types: Vec<SkillType>,
    #[serde(default, deserialize_with = "skill_type_list")]
    pub exclude_skill_types: Vec<SkillType>,
    #[serde(default)]
    pub ignore_minion_types: bool,
    /// Allowed weapon types; `None` means the skill has no weapon restriction.
    #[serde(default, deserialize_with = "opt_string_set")]
    pub weapon_types: Option<BTreeSet<String>>,
    #[serde(default)]
    pub cast_time: Option<f64>,
    #[serde(default)]
    pub quality_stats: Value,
    #[serde(default)]
    pub alt_quality_stats: Value,
    #[serde(deserialize_with = "int_map")]
    pub levels: BTreeMap<u32, SkillLevel>,
    #[serde(default, deserialize_with = "lua_array")]
    pub stat_sets: Vec<StatSet>,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub support: bool,
    #[serde(default)]
    pub from_item: bool,
    #[serde(default)]
    pub from_tree: bool,
    #[serde(default)]
    pub is_trigger: bool,
    #[serde(default)]
    pub grants_thorns_damage: bool,
    #[serde(default)]
    pub cannot_be_supported: bool,
    #[serde(default)]
    pub legacy: bool,
    #[serde(default)]
    pub is_lineage: bool,
    #[serde(default)]
    pub hide_from_side_bar: bool,
    #[serde(default)]
    pub minion_has_item_set: bool,
    #[serde(default, deserialize_with = "lua_array")]
    pub minion_list: Vec<String>,
    #[serde(default, deserialize_with = "string_set")]
    pub minion_uses: BTreeSet<String>,
    #[serde(default, deserialize_with = "string_set")]
    pub add_flags: BTreeSet<String>,
    #[serde(default)]
    pub skill_totem_id: Option<f64>,
    #[serde(default)]
    pub flavour_text: Value,
    #[serde(default)]
    pub gem_family: Value,
    /// Present when the Lua data defines a `preDamageFunc`; the hook itself is
    /// implemented in the calculation crate, keyed by skill id.
    #[serde(default, rename = "preDamageFunc")]
    pub pre_damage_func_marker: Value,
}

impl GrantedEffect {
    pub fn has_pre_damage_func(&self) -> bool {
        !self.pre_damage_func_marker.is_nil()
    }

    pub fn has_skill_type(&self, t: SkillType) -> bool {
        self.skill_types.contains(&t)
    }

    /// Number of levels (`#grantedEffect.levels`).
    pub fn level_count(&self) -> usize {
        let mut n = 0;
        while self.levels.contains_key(&(n as u32 + 1)) {
            n += 1;
        }
        n
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillLevel {
    #[serde(default)]
    pub level_requirement: f64,
    #[serde(default)]
    pub spirit_reservation_flat: Option<f64>,
    #[serde(default)]
    pub cooldown: Option<f64>,
    #[serde(default)]
    pub stored_uses: Option<f64>,
    /// Cost per resource, e.g. `Mana`, `ManaPerMinute`, `Life`.
    #[serde(default)]
    pub cost: BTreeMap<String, f64>,
    #[serde(default)]
    pub base_multiplier: Option<f64>,
    #[serde(default)]
    pub crit_chance: Option<f64>,
    #[serde(default)]
    pub attack_speed_multiplier: Option<f64>,
    #[serde(default, rename = "PvPDamageMultiplier")]
    pub pvp_damage_multiplier: Option<f64>,
    #[serde(default)]
    pub mana_multiplier: Option<f64>,
    #[serde(default)]
    pub reservation_multiplier: Option<f64>,
    #[serde(default)]
    pub attack_time: Option<f64>,
    #[serde(default)]
    pub damage_effectiveness: Option<f64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatSet {
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub incremental_effectiveness: Option<f64>,
    #[serde(default)]
    pub damage_incremental_effectiveness: Option<f64>,
    #[serde(default)]
    pub base_effectiveness: Option<f64>,
    #[serde(default)]
    pub stat_description_scope: Option<String>,
    #[serde(default, deserialize_with = "string_set")]
    pub base_flags: BTreeSet<String>,
    #[serde(default, deserialize_with = "lua_array")]
    pub base_mods: Vec<Mod>,
    /// `{ { statId, value }, ... }`.
    #[serde(default, deserialize_with = "lua_array")]
    pub constant_stats: Vec<(String, f64)>,
    #[serde(default, deserialize_with = "lua_array")]
    pub stats: Vec<String>,
    #[serde(default, deserialize_with = "lua_array")]
    pub not_minion_stat: Vec<String>,
    #[serde(default, deserialize_with = "int_map")]
    pub levels: BTreeMap<u32, StatSetLevel>,
    /// Per-skill stat map overrides: stat id -> list of mods (or groups of mods) plus
    /// optional scalar parameters (`value`, `div`, `mult`, ...). Missing stats fall back
    /// to the global skill stat map.
    #[serde(default)]
    pub stat_map: BTreeMap<String, Table>,
}

/// Per-level values of a stat set: positional stat values (matching the non-constant
/// `stats` in order) and their interpolation modes.
#[derive(Clone, Debug, Default)]
pub struct StatSetLevel {
    pub actor_level: f64,
    pub values: Vec<f64>,
    pub stat_interpolation: Vec<f64>,
    pub base_multiplier: Option<f64>,
    pub crit_chance: Option<f64>,
    pub extra: BTreeMap<String, Value>,
}

impl<'de> Deserialize<'de> for StatSetLevel {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let mut t = Table::deserialize(d)?;
        let nums = |v: Option<Value>| -> Vec<f64> {
            v.and_then(|v| v.as_table().map(|t| t.seq.iter().filter_map(Value::as_num).collect())).unwrap_or_default()
        };
        Ok(StatSetLevel {
            actor_level: t.map.remove("actorLevel").and_then(|v| v.as_num()).unwrap_or(1.0),
            values: t.seq.iter().filter_map(Value::as_num).collect(),
            stat_interpolation: nums(t.map.remove("statInterpolation")),
            base_multiplier: t.map.remove("baseMultiplier").and_then(|v| v.as_num()),
            crit_chance: t.map.remove("critChance").and_then(|v| v.as_num()),
            extra: t.map,
        })
    }
}
