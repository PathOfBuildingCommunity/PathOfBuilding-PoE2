//! The skill-related helpers of `Modules/CalcTools.lua`.

use std::collections::BTreeMap;

use pob_core::Value;
use pob_core::common::{modf_int, round};
use pob_data::{Gem, GrantedEffect, StatSet};

use super::does_type_expression_match;
use crate::model::{ActiveSkill, SkillEffect};

/// The fields of a skill instance `buildSkillInstanceStats` reads.
#[derive(Clone, Copy, Debug)]
pub struct SkillInstance {
    pub level: f64,
    pub quality: f64,
    pub actor_level: Option<f64>,
}

impl From<&SkillEffect> for SkillInstance {
    fn from(effect: &SkillEffect) -> Self {
        Self { level: effect.level(), quality: effect.quality(), actor_level: effect.actor_level.get() }
    }
}

/// `calcLib.buildSkillInstanceStats`: stat id -> value for a skill instance and stat set.
pub fn build_skill_instance_stats(
    instance: SkillInstance,
    granted_effect: &GrantedEffect,
    stat_set: &StatSet,
    include_alt_quality_stats: bool,
) -> BTreeMap<String, f64> {
    let mut stats: BTreeMap<String, f64> = BTreeMap::new();
    if instance.quality > 0.0 {
        add_quality_stats(&mut stats, &granted_effect.quality_stats, instance.quality);
        if include_alt_quality_stats {
            add_quality_stats(&mut stats, &granted_effect.alt_quality_stats, instance.quality);
        }
    }
    let level_requirement = level_key(instance.level).and_then(|l| granted_effect.levels.get(&l)).map(|l| l.level_requirement);
    let stat_set_level = level_key(instance.level).and_then(|l| stat_set.levels.get(&l)).or_else(|| stat_set.levels.get(&1));
    let mut actor_level = instance.actor_level.or(level_requirement).unwrap_or(1.0);
    let mut available_effectiveness: Option<f64> = None;
    for (index, stat) in stat_set.stats.iter().enumerate() {
        let level_value = stat_set_level.and_then(|l| l.values.get(index).copied());
        let mut stat_value = level_value.unwrap_or(1.0);
        let interpolation = stat_set_level.and_then(|l| l.stat_interpolation.get(index).copied());
        // Linear interpolation (2) reads per-level values PoE2 skill levels don't have, and
        // the data never uses it, so only effectiveness interpolation (3) is handled.
        if interpolation == Some(3.0) {
            let effectiveness = *available_effectiveness.get_or_insert_with(|| {
                let set_level_actor = stat_set_level.map(|l| l.actor_level);
                actor_level = if sequence_len(&stat_set.levels) < 5 { instance.actor_level } else { None }
                    .or(set_level_actor)
                    .unwrap_or(actor_level);
                skill_effectiveness(stat_set, actor_level)
            });
            stat_value = round(effectiveness * level_value.unwrap_or(f64::NAN));
        }
        *stats.entry(stat.clone()).or_insert(0.0) += stat_value;
    }
    for (stat, value) in &stat_set.constant_stats {
        *stats.entry(stat.clone()).or_insert(0.0) += value;
    }
    stats
}

/// `calcLib.validateGemLevel`: clamps a level to one the granted effect defines.
pub fn validate_gem_level(granted_effect: &GrantedEffect, level: f64, gem_data: Option<&Gem>) -> f64 {
    let has = |l: f64| level_key(l).is_some_and(|k| granted_effect.levels.contains_key(&k));
    let mut level = level;
    if !has(level) {
        level = level.max(1.0);
        let count = sequence_len(&granted_effect.levels);
        if count > 0 {
            level = level.min(count as f64);
        }
    }
    if !has(level) {
        if let Some(max) = gem_data.map(|g| g.natural_max_level) {
            level = max;
        }
    }
    if !has(level) {
        if let Some(first) = granted_effect.levels.keys().next() {
            level = f64::from(*first);
        }
    }
    level
}

/// `calcLib.validateGemLevel(effect)` applied to a skill effect in place.
pub fn validate_effect_level(effect: &SkillEffect) {
    let level = validate_gem_level(effect.granted_effect, effect.level(), effect.gem_data);
    effect.level.set(level);
}

/// `calcLib.canGrantedEffectSupportActiveSkill`.
pub fn can_granted_effect_support_active_skill(granted_effect: &GrantedEffect, skill: &ActiveSkill) -> bool {
    let active = &skill.active_effect;
    if active.granted_effect.cannot_be_supported {
        return false;
    }
    let item_granted = crate::data_patch::from_item(granted_effect);
    let active_from_item = crate::data_patch::from_item(active.granted_effect)
        || active.granted_effect.mod_source.starts_with("Item")
        || active.src_instance.as_ref().is_some_and(|g| g.borrow().from_item);
    if item_granted && granted_effect.support && active_from_item {
        return false;
    }
    let summon = skill.summon_skill();
    let skill_types = match &summon {
        Some(s) => s.skill_types.borrow().clone(),
        None => skill.skill_types.borrow().clone(),
    };
    let minion_types = if granted_effect.ignore_minion_types {
        None
    } else {
        match &summon {
            Some(s) => s.minion_skill_types.clone(),
            None => skill.minion_skill_types.clone(),
        }
    };
    if !granted_effect.exclude_skill_types.is_empty() && does_type_expression_match(&granted_effect.exclude_skill_types, &skill_types, None) {
        return false;
    }
    if granted_effect.is_trigger {
        let actor = skill.actor();
        let enemy_player = actor.enemy().and_then(|e| e.player());
        if !enemy_player.is_some_and(|p| std::rc::Rc::ptr_eq(&p, &actor)) {
            return false;
        }
    }
    granted_effect.require_skill_types.is_empty()
        || does_type_expression_match(&granted_effect.require_skill_types, &skill_types, minion_types.as_ref())
}

/// `calcLib.gemIsType(effect, type, includeTransfigured)` for a skill effect with gem data.
pub fn effect_is_type(effect: &SkillEffect, ty: &str, include_transfigured: bool) -> bool {
    if ty == "corrupted" && effect.corrupted {
        return true;
    }
    effect.gem_data.is_some_and(|gem| super::gem_is_type(gem, ty, include_transfigured))
}

/// The table key of a level: Lua only finds integral numeric keys.
pub fn level_key(level: f64) -> Option<u32> {
    (level >= 1.0 && level.fract() == 0.0 && level <= f64::from(u32::MAX)).then_some(level as u32)
}

/// Lua's `#t` for a table keyed by consecutive integers from 1.
pub fn sequence_len<V>(levels: &BTreeMap<u32, V>) -> usize {
    let mut n = 0;
    while levels.contains_key(&(n as u32 + 1)) {
        n += 1;
    }
    n
}

fn add_quality_stats(stats: &mut BTreeMap<String, f64>, quality_stats: &Value, quality: f64) {
    let Some(list) = quality_stats.as_table() else { return };
    for entry in &list.seq {
        let (Some(stat), Some(per)) = (entry.idx(1).as_str(), entry.idx(2).as_num()) else { continue };
        *stats.entry(stat.to_string()).or_insert(0.0) += modf_int(per * quality);
    }
}

fn skill_effectiveness(stat_set: &StatSet, actor_level: f64) -> f64 {
    let base = pob_data::global().misc.get("gameConstants").map(|g| g.get("SkillDamageBaseEffectiveness")).and_then(Value::as_num).unwrap_or(0.0);
    base * stat_set.base_effectiveness.unwrap_or(1.0)
        * (1.0 + stat_set.incremental_effectiveness.unwrap_or(0.0) * (actor_level - 1.0))
        * (1.0 + stat_set.damage_incremental_effectiveness.unwrap_or(0.0)).powf(actor_level - 1.0)
}
