//! The end of `calcs.perform`: the defence pass, exposure, the EHP estimations, the
//! trigger and offence passes for the player and the minion, gem level and quality,
//! the gem warnings and caching the main skill's environment.

use std::collections::BTreeMap;

use pob_core::ModType;

use super::{Ctx, src_mod};
use crate::breakdown::fmt;
use crate::calcs::{cache_data, cache_skill_uuid};
use crate::defence::{build_defence_estimations, defence};
use crate::mod_store::ModCfg;
use crate::offence::offence;
use crate::triggers::triggers;

/// From `calcs.defence(env, env.player)` to `cacheData`.
pub(super) fn run(ctx: &mut Ctx) {
    let env = ctx.env;
    defence(env, &env.player);
    exposure(ctx);
    if !ctx.skip_ehp {
        build_defence_estimations(env, &env.player);
    }
    triggers(env, &env.player);
    offence(env, &env.player, &ctx.main_skill);
    if let Some(minion) = ctx.minion() {
        defence(env, &minion);
        if !ctx.skip_ehp {
            build_defence_estimations(env, &minion);
        }
        triggers(env, &minion);
        if let Some(main) = minion.main_skill() {
            offence(env, &minion, &main);
        }
    }
    super::exports::finish(ctx);
    gem_level_and_quality(ctx);
    gem_warnings(ctx);
    cache_data(&cache_skill_uuid(&ctx.main_skill, env), env);
}

/// Fire, cold and lightning exposure on the enemy: the strongest source of each.
fn exposure(ctx: &Ctx) {
    let mod_db = &ctx.mod_db;
    let enemy_db = &ctx.enemy_db;
    let equilibrium = mod_db.flag(None, &["ElementalEquilibrium"]);
    for element in ["Fire", "Cold", "Lightning"] {
        if equilibrium && enemy_db.flag(None, &[&format!("Condition:HitBy{element}Damage")]) {
            continue;
        }
        let mut magnitude = 0.0;
        let mut source = String::new();
        let extra = mod_db.sum(ModType::Base, None, &["ExtraExposure", &format!("Extra{element}Exposure")]);
        let global_effect = mod_db.sum(ModType::Inc, None, &[&format!("{element}ExposureEffect")]);
        let effect_on_self = enemy_db.more(None, &["ExposureEffectOnSelf"]);
        for row in enemy_db.tabulate(Some(ModType::Base), None, &[&format!("{element}Exposure")]) {
            let mod_source = row.m.source.clone().unwrap_or_default();
            let skill_effect = skill_exposure_effect(ctx, &mod_source, element);
            let value = ((row.value.num_or(0.0) + extra) * ((global_effect + skill_effect) / 100.0 + 1.0) * effect_on_self).floor();
            if value > magnitude {
                magnitude = value;
                source = mod_source;
            }
        }
        if magnitude <= 0.0 {
            continue;
        }
        if let Some(min) = mod_db.override_num(None, &["ExposureMin"]) {
            magnitude = magnitude.max(min);
        }
        enemy_db.add_mod(src_mod(format!("Condition:Has{element}Exposure"), ModType::Flag, true, ""));
        enemy_db.add_mod(src_mod("Condition:HasExposure", ModType::Flag, true, ""));
        enemy_db.add_mod(src_mod(format!("{element}Resist"), ModType::Base, -magnitude, &source));
        mod_db.add_mod(src_mod("Condition:AppliedExposureRecently", ModType::Flag, true, ""));
    }
}

/// `getSkillExposureEffect(source, element)`: the highest skill-specific exposure effect
/// among the skills that could have applied the exposure.
fn skill_exposure_effect(ctx: &Ctx, source: &str, element: &str) -> f64 {
    let skill_source = ModCfg::source("Skill");
    let effect_name = format!("{element}ExposureEffect");
    let mut effect: f64 = 0.0;
    for skill in ctx.env.player.active_skills() {
        let list = skill.skill_mod_list();
        let applies = if source == "Config" {
            let cfg = skill.skill_cfg();
            list.has_mod(ModType::Base, Some(&cfg), &[&format!("{element}ExposureChance")])
                || list.has_mod(ModType::Flag, Some(&cfg), &["InflictExposure"])
        } else {
            skill.effect_list.borrow().iter().any(|e| e.granted_effect.mod_source == source)
        };
        if applies {
            effect = effect.max(list.sum(ModType::Inc, Some(&skill_source), &[&effect_name]));
        }
    }
    effect
}

/// `GemLevel` and `GemQuality` of the main skill.
fn gem_level_and_quality(ctx: &Ctx) {
    let main = &ctx.main_skill;
    if main.active_effect.src_instance.is_none() {
        return;
    }
    let list = main.skill_mod_list();
    let cfg = main.skill_cfg().clone();
    let sum = |name: &str| list.sum(ModType::Base, Some(&cfg), &[name]);
    let breakdown = ctx.env.player.breakdown.borrow().clone();

    let base_level = sum("GemLevel");
    let item_level = sum("GemGlobalLevel");
    let support_level = sum("GemSupportLevel");
    let corruption_level = sum("GemCorruptionLevel");
    let inherits_level = main.data_flag("inheritsGemLevel");
    let level = (if inherits_level { base_level } else { base_level + support_level + item_level + corruption_level }).max(1.0);
    {
        let mut out = ctx.output.borrow_mut();
        out.set("GemHasLevel", true);
        out.set("GemLevel", level);
    }
    if let Some(breakdown) = &breakdown {
        let mut lines = vec![fmt("%d ^8(level from gem)", &[base_level.into()])];
        if !inherits_level {
            if support_level > 0.0 {
                lines.push(fmt("+ %d ^8(level from support)", &[support_level.into()]));
            }
            if item_level > 0.0 {
                lines.push(fmt("+ %d ^8(level from items)", &[item_level.into()]));
            }
            if corruption_level > 0.0 {
                lines.push(fmt("+ %d ^8(level from corruption)", &[corruption_level.into()]));
            } else if corruption_level < 0.0 {
                lines.push(fmt("%d ^8(level from corruption)", &[corruption_level.into()]));
            }
        }
        lines.push(fmt("= %d", &[level.into()]));
        breakdown.borrow_mut().set_lines("GemLevel", lines);
    }

    let base_quality = sum("GemQuality");
    let global_quality = sum("GemGlobalQuality");
    let support_quality = sum("GemSupportQuality");
    let quality = base_quality + support_quality + global_quality;
    ctx.output.borrow_mut().set("GemQuality", quality);
    if let Some(breakdown) = &breakdown {
        let mut lines = vec![fmt("%d ^8(quality from gem)", &[base_quality.into()])];
        if support_quality > 0.0 {
            lines.push(fmt("+ %d ^8(quality from supports)", &[support_quality.into()]));
        }
        if global_quality > 0.0 {
            lines.push(fmt("+ %d ^8(quality from global modifiers)", &[global_quality.into()]));
        }
        lines.push(fmt("= %d", &[quality.into()]));
        breakdown.borrow_mut().set_lines("GemQuality", lines);
    }
}

/// One gem name's entry of `GlobalGemAssignments`.
struct GemAssignment {
    count: f64,
    support: bool,
    lineage: bool,
    groups: Vec<String>,
}

/// The gem group count and lineage support warnings, from `GlobalGemAssignments` as
/// `SkillsTabClass:UpdateGlobalGemCountAssignments` fills it. The warnings are stored as
/// the lines the build's warning list shows.
fn gem_warnings(ctx: &Ctx) {
    let env = ctx.env;
    let (assignments, group_count) = global_gem_assignments(env);
    let mut warnings = env.item_warnings.borrow_mut();
    let allowed_groups = env.mod_db.sum(ModType::Base, None, &["SkillSlots"]);
    if group_count > allowed_groups {
        warnings.entry("gemGroupCountWarning".into()).or_default().push(format!(
            "You have too many gem groups allocated. Max allowed is {}. You have {} non-item/non-granted gem groups allocated.",
            num(allowed_groups),
            num(group_count)
        ));
    }
    let max_lineage = ctx.mod_db.sum(ModType::Base, None, &["MaxLineageCount"]);
    for (name, info) in assignments {
        if !(info.support && info.lineage && info.count > max_lineage) {
            continue;
        }
        warnings.entry("lineageSupportGemLimitWarning".into()).or_default().push(format!(
            "You have too many {name} lineage support gems allocated. Max allowed is {}. Locations: {}",
            num(max_lineage),
            info.groups.join(", ")
        ));
    }
}

fn num(value: f64) -> String {
    pob_core::lua_fmt::num_to_string(value)
}

/// `GlobalGemAssignments["GemGroupCount"]`: the enabled groups that take a skill slot.
pub fn gem_group_count(env: &crate::model::Env) -> f64 {
    global_gem_assignments(env).1
}

/// `GlobalGemAssignments`: the enabled gems of enabled groups by name, and the number of
/// groups whose skill isn't granted by an item or the tree.
fn global_gem_assignments(env: &crate::model::Env) -> (BTreeMap<String, GemAssignment>, f64) {
    let data = pob_data::global();
    let mut assignments: BTreeMap<String, GemAssignment> = BTreeMap::new();
    let mut group_count = 0.0;
    for group in env.build.socket_groups() {
        let group = group.borrow();
        if !group.enabled {
            continue;
        }
        let mut count_group = false;
        for gem in &group.gem_list {
            let gem = gem.borrow();
            let gem_effect = gem.gem_data.and_then(|g| data.skills.get(&g.granted_effect_id));
            if gem.enabled && !count_group {
                let granted_effect = gem.granted_effect.or(gem_effect);
                if !granted_effect.is_some_and(|e| e.support) {
                    let provided = gem.from_item || gem.from_tree || granted_effect.is_some_and(|e| e.from_item || e.from_tree);
                    count_group = !provided;
                }
            }
            let Some(gem_data) = gem.gem_data.filter(|_| gem.enabled) else { continue };
            let entry = assignments.entry(gem_data.name.clone()).or_insert_with(|| GemAssignment {
                count: 0.0,
                support: gem_effect.is_some_and(|e| e.support),
                lineage: gem_effect.is_some_and(|e| e.is_lineage),
                groups: Vec::new(),
            });
            entry.count += 1.0;
            if let Some(label) = &group.display_label {
                entry.groups.push(label.clone());
            }
        }
        if count_group {
            group_count += 1.0;
        }
    }
    (assignments, group_count)
}
