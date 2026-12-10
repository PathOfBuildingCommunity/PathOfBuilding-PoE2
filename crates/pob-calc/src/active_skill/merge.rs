//! `calcs.mergeSkillInstanceMods`: turns a skill effect's stats into mods.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use pob_core::{Mod, ModType, TagType, Table, Value};
use pob_data::StatSet;

use crate::calc_tools::{SkillInstance, build_skill_instance_stats, validate_effect_level};
use crate::model::{Env, SkillEffect};
use crate::mod_store::StoreRef;

/// An `ExtraSkillStat` list value: `{ key = stat, value = n }`.
#[derive(Clone, Debug)]
pub struct ExtraStat {
    pub key: String,
    pub value: f64,
}

impl ExtraStat {
    pub fn from_values(values: &[Value]) -> Vec<ExtraStat> {
        values
            .iter()
            .filter_map(|v| Some(ExtraStat { key: v.get("key").as_str()?.to_string(), value: v.get("value").as_num()? }))
            .collect()
    }
}

/// `calcs.mergeSkillInstanceMods(env, modList, skillEffect, statSet, extraStats)`.
/// With a stat set, only that set's mods are merged, plus the global effects of the others.
pub fn merge_skill_instance_mods(
    env: &Env,
    mod_list: &StoreRef,
    effect: &SkillEffect,
    stat_set: Option<&'static StatSet>,
    extra_stats: &[ExtraStat],
) {
    validate_effect_level(effect);
    let granted_effect = effect.granted_effect;
    if let Some(set) = stat_set {
        if !granted_effect.stat_sets.iter().any(|s| std::ptr::eq(s, set)) {
            return;
        }
    }
    let mut selected_global_stats = BTreeSet::new();
    let sets: Vec<&'static StatSet> = match stat_set {
        Some(set) => vec![set],
        None => granted_effect.stat_sets.iter().collect(),
    };
    for set in sets {
        merge_stat_set(env, set, false, effect, extra_stats, mod_list, &mut selected_global_stats);
        mod_list.add_mods(set.base_mods.iter().cloned());
    }
    let Some(selected) = stat_set else { return };
    for set in granted_effect.stat_sets.iter().filter(|s| !std::ptr::eq(*s, selected)) {
        merge_stat_set(env, set, true, effect, extra_stats, mod_list, &mut selected_global_stats);
        for base_mod in set.base_mods.iter().filter(|m| has_global_tag(m)) {
            mod_list.add_mod(base_mod.clone());
        }
    }
}

fn merge_stat_set(
    env: &Env,
    set: &'static StatSet,
    only_globals: bool,
    effect: &SkillEffect,
    extra_stats: &[ExtraStat],
    mod_list: &StoreRef,
    selected_global_stats: &mut BTreeSet<String>,
) {
    let granted_effect = effect.granted_effect;
    let mut stats: BTreeMap<String, f64> =
        build_skill_instance_stats(SkillInstance::from(effect), granted_effect, set, env.use_alt_gem_quality_stats.get());
    for stat in extra_stats {
        *stats.entry(stat.key.clone()).or_insert(0.0) += stat.value;
    }
    let source = format!("Skill:{}", granted_effect.id);
    let data = pob_data::global();
    for (stat, stat_value) in &stats {
        let Some(map) = data.stat_map_entry(granted_effect, Some(set), stat) else { continue };
        for mod_or_group in &map.seq {
            let is_global = is_global_effect(mod_or_group);
            if is_global && !only_globals {
                selected_global_stats.insert(stat.clone());
            }
            if (only_globals && !is_global) || (only_globals && selected_global_stats.contains(stat)) {
                continue;
            }
            let scalar = scalar_multiplier(mod_or_group, mod_list);
            match mod_or_group {
                Value::Mod(m) => {
                    let value = map_value(&map, *stat_value, scalar);
                    merge_level_mod(mod_list, m, &source, value);
                }
                Value::Table(group) => {
                    for inner in &group.seq {
                        let Value::Mod(m) = inner else { continue };
                        let scalar = scalar_multiplier(inner, mod_list);
                        // The Lua reads the group's own value/mult/div/base here, not the stat map's.
                        let value = map_value(group, *stat_value, scalar);
                        merge_level_mod(mod_list, m, &source, value);
                    }
                }
                _ => {}
            }
        }
    }
}

/// `map.value or statValue * (map.mult or 1) * scalar / (map.div or 1) + (map.base or 0)`.
fn map_value(map: &Table, stat_value: f64, scalar: f64) -> f64 {
    let num = |k: &str| map.get(k).and_then(Value::as_num);
    num("value").unwrap_or_else(|| stat_value * num("mult").unwrap_or(1.0) * scalar / num("div").unwrap_or(1.0) + num("base").unwrap_or(0.0))
}

/// `mergeLevelMod`: adds a copy of the stat map mod carrying the level's value (in the
/// nested `value.mod.value` or `value.value` for table values). The Lua stores the
/// `Skill:<id>` source on the shared stat map mod itself before copying.
fn merge_level_mod(mod_list: &StoreRef, m: &Mod, source: &str, value: f64) {
    let mut new_mod = m.clone();
    new_mod.source = Some(source.to_string());
    match &mut new_mod.value {
        Value::Table(t) => {
            if let Some(Value::Mod(inner)) = t.map.get_mut("mod") {
                inner.value = Value::Num(value);
            } else {
                t.set("value", value);
            }
        }
        other => *other = Value::Num(value),
    }
    mod_list.add_mod(Rc::new(new_mod));
}

/// `checkForScalarMultiplier`: `1 + Multiplier:<scalar> / 100` for the first tag naming a
/// scalar (groups never carry one, their mods are checked individually).
fn scalar_multiplier(mod_or_group: &Value, mod_list: &StoreRef) -> f64 {
    let Value::Mod(m) = mod_or_group else { return 1.0 };
    let Some(scalar) = m.tags.iter().find_map(|t| t.str("scalar")) else { return 1.0 };
    let scale = mod_list.sum(ModType::Base, None, &[&format!("Multiplier:{scalar}")]);
    1.0 + scale / 100.0
}

fn is_global_effect(mod_or_group: &Value) -> bool {
    match mod_or_group {
        Value::Mod(m) => has_global_tag(m),
        Value::Table(group) => group.seq.iter().any(|v| v.as_mod().is_some_and(has_global_tag)),
        _ => false,
    }
}

fn has_global_tag(m: &Mod) -> bool {
    m.tags.iter().any(|t| t.ty == TagType::GlobalEffect)
}
