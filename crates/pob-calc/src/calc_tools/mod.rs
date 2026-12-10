//! `Modules/CalcTools.lua` (`calcLib`).

mod skill;

use std::collections::BTreeSet;

use pob_core::common::round;
use pob_core::{ModTag, ModType, SkillType, TagType, Value};
use pob_data::Gem;

use crate::mod_store::{ModCfg, ModStore};

pub use skill::{
    SkillInstance, build_skill_instance_stats, can_granted_effect_support_active_skill, effect_is_type, level_key, sequence_len,
    validate_effect_level, validate_gem_level,
};

/// `calcLib.mods`: (1 + INC/100, MORE) for the given names.
pub fn mods(store: &ModStore, cfg: Option<&ModCfg>, names: &[&str]) -> (f64, f64) {
    (1.0 + store.sum(ModType::Inc, cfg, names) / 100.0, store.more(cfg, names))
}

/// `calcLib.mod`: combined INC and MORE multiplier.
pub fn mod_mult(store: &ModStore, cfg: Option<&ModCfg>, names: &[&str]) -> f64 {
    let (inc, more) = mods(store, cfg, names);
    inc * more
}

/// `calcLib.val`: BASE scaled by INC and MORE (0 without a base).
pub fn val(store: &ModStore, name: &str, cfg: Option<&ModCfg>) -> f64 {
    let base = store.sum(ModType::Base, cfg, &[name]);
    if base == 0.0 {
        return 0.0;
    }
    base * mod_mult(store, cfg, &[name])
}

/// `calcLib.doesTypeExpressionMatch`: evaluates a postfix skill type expression.
pub fn does_type_expression_match(check: &[SkillType], skill_types: &BTreeSet<SkillType>, minion_types: Option<&BTreeSet<SkillType>>) -> bool {
    let mut stack: Vec<bool> = Vec::new();
    for t in check {
        match *t {
            SkillType::OR => {
                let other = stack.pop().unwrap_or(false);
                if let Some(top) = stack.last_mut() {
                    *top = *top || other;
                }
            }
            SkillType::AND => {
                let other = stack.pop().unwrap_or(false);
                if let Some(top) = stack.last_mut() {
                    *top = *top && other;
                }
            }
            SkillType::NOT => {
                if let Some(top) = stack.last_mut() {
                    *top = !*top;
                }
            }
            _ => stack.push(skill_types.contains(t) || minion_types.is_some_and(|m| m.contains(t))),
        }
    }
    stack.into_iter().any(|b| b)
}

/// `calcLib.gemIsType(gem, type, includeTransfigured)` for gem data.
pub fn gem_is_type(gem: &Gem, ty: &str, include_transfigured: bool) -> bool {
    let tags = &gem.tags;
    let has = |t: &str| tags.contains(t);
    let name = gem.name.to_lowercase();
    let is_active_kw = matches!(ty, "active skill" | "grants_active_skill" | "skill");
    ty == "all"
        || (ty == "elemental" && (has("fire") || has("cold") || has("lightning")))
        || (ty == "aoe" && has("area"))
        || (ty == "trap or mine" && (has("trap") || has("mine")))
        || (is_active_kw && has("grants_active_skill") && !has("support"))
        || (ty == "non-vaal" && !has("vaal"))
        || ty == name
        || ty == name.strip_prefix("vaal ").unwrap_or(&name)
        || (include_transfigured && is_gem_id_same(&gem.name, ty))
        || (!is_active_kw && has(ty))
}

/// `calcLib.isGemIdSame`.
pub fn is_gem_id_same(gem_name: &str, type_name: &str) -> bool {
    let data = pob_data::global();
    match (data.game_id_from_gem_name(gem_name), data.game_id_from_gem_name(type_name)) {
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}

/// `calcLib.getGemStatRequirement` (in-game formula).
pub fn gem_stat_requirement(level: f64, multi: f64, is_support: bool) -> f64 {
    if multi == 0.0 || is_support {
        return 0.0;
    }
    let req = round((5.0 + (level - 3.0) * 1.7) * (multi / 100.0).powf(0.9)) + 4.0;
    if req < 8.0 { 0.0 } else { req }
}

/// `calcLib.getConvertedModTags`: copies a mod's tags for a converted mod, scaling
/// `limitTotal` limits and (for minion mods) turning parent actor conditions into
/// plain conditions.
pub fn converted_mod_tags(tags: &[ModTag], multiplier: f64, minion_mods: bool) -> Vec<ModTag> {
    tags.iter()
        .map(|tag| {
            if minion_mods && tag.ty == TagType::ActorCondition && tag.str("actor") == Some("parent") {
                let mut cond = ModTag::new(TagType::Condition);
                if let Some(var) = tag.str("var") {
                    cond.set("var", var);
                }
                return cond;
            }
            let mut copy = tag.clone();
            if tag.flag("limitTotal") {
                copy.set("limit", Value::Num(tag.num("limit").unwrap_or(0.0) * multiplier));
            }
            copy
        })
        .collect()
}
