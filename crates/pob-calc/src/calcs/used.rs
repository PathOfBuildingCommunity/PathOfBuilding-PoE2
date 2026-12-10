//! The `*Used` tables of `calcs.buildOutput` (MAIN mode): which conditions,
//! multipliers, stats and mods the build's modifiers refer to.

use std::collections::BTreeMap;
use std::rc::Rc;

use pob_core::{ModTag, TagType};

use crate::model::env::UsedTables;
use crate::model::{ActorRef, Env};
use crate::mod_store::ModRef;

type UsedMap = BTreeMap<String, Vec<ModRef>>;

pub fn collect_used_tables(env: &Env) -> UsedTables {
    let mut used = UsedTables::default();
    for skill in env.player.active_skills() {
        for effect in skill.effect_list.borrow().iter() {
            used.skills_used.insert(effect.granted_effect.name.clone());
        }
        if let Some(minion) = skill.minion() {
            for minion_skill in minion.active_skills() {
                used.skills_used.insert(minion_skill.active_effect.granted_effect.id.clone());
            }
        }
    }
    let minion = env.minion();
    let actors: Vec<&ActorRef> = std::iter::once(&env.player).chain(minion.as_ref()).collect();
    for actor in actors {
        for m in actor.mod_db().mods() {
            add_mod_tags(env, &mut used, actor, &m);
        }
    }
    for skill in env.player.active_skills() {
        if let Some(list) = skill.base_skill_mod_list() {
            for m in list.mods() {
                add_mod_tags(env, &mut used, &env.player, &m);
            }
        }
        for m in skill.skill_mod_list().mods() {
            add_to(&mut used.mods_used, &m.name, &m);
            for tag in &m.tags {
                add_to(&mut used.tag_types_used, tag.ty.as_str(), &m);
            }
        }
        let (Some(minion_actor), Some(minion)) = (env.minion(), skill.minion()) else { continue };
        for minion_skill in minion.active_skills() {
            for m in minion_skill.base_skill_mod_list().map(|l| l.mods()).unwrap_or_default() {
                add_mod_tags(env, &mut used, &minion_actor, &m);
            }
        }
    }
    for m in env.enemy_db.mods() {
        add_enemy_mod_tags(&mut used, &m);
    }
    used
}

fn add_to(out: &mut UsedMap, var: &str, m: &ModRef) {
    if m.source.as_deref() == Some("Base") {
        return;
    }
    out.entry(var.to_string()).or_default().push(m.clone());
}

fn add_var_tag(out: &mut UsedMap, tag: &ModTag, m: &ModRef) {
    if tag.has("varList") {
        for var in tag.str_list("varList") {
            add_to(out, var, m);
        }
    } else if let Some(var) = tag.str("var") {
        add_to(out, var, m);
    }
}

/// `addStatTag`: the Lua checks `varList` but then iterates `statList`.
fn add_stat_tag(out: &mut UsedMap, tag: &ModTag, m: &ModRef) {
    if tag.has("varList") {
        for stat in tag.str_list("statList") {
            add_to(out, stat, m);
        }
    } else if let Some(stat) = tag.str("stat") {
        add_to(out, stat, m);
    }
}

fn add_mod_tags(env: &Env, used: &mut UsedTables, actor: &ActorRef, m: &ModRef) {
    add_to(&mut used.mods_used, &m.name, m);
    let lower = m.name.to_lowercase();
    if pob_lua_pattern::matches(&lower, "[fi][ig][rn][ei]t?e?").is_some() {
        for var in ["Ignited", "Burning"] {
            add_to(&mut used.enemy_conditions_used, var, m);
        }
    }
    if pob_lua_pattern::matches(&lower, "[cf][or][le][de]z?e?").is_some() {
        add_to(&mut used.enemy_conditions_used, "Frozen", m);
    }
    let is_player = Rc::ptr_eq(actor, &env.player);
    for tag in &m.tags {
        add_to(&mut used.tag_types_used, tag.ty.as_str(), m);
        match tag.ty {
            TagType::IgnoreCond => break,
            TagType::Condition => add_var_tag(if is_player { &mut used.conditions_used } else { &mut used.minion_conditions_used }, tag, m),
            TagType::ActorCondition if tag.has("var") => {
                let out = if tag.str("actor") == Some("enemy") { &mut used.enemy_conditions_used } else { &mut used.conditions_used };
                add_to(out, tag.str("var").unwrap_or(""), m);
            }
            TagType::Multiplier | TagType::MultiplierThreshold => match tag.str("actor") {
                None if is_player => add_var_tag(&mut used.multipliers_used, tag, m),
                Some("enemy") => add_var_tag(&mut used.enemy_multipliers_used, tag, m),
                _ => {}
            },
            TagType::PerStat | TagType::StatThreshold => match tag.str("actor") {
                None if is_player => add_stat_tag(&mut used.per_stats_used, tag, m),
                Some("enemy") => add_stat_tag(&mut used.enemy_per_stats_used, tag, m),
                _ => {}
            },
            _ => {}
        }
    }
}

fn add_enemy_mod_tags(used: &mut UsedTables, m: &ModRef) {
    for tag in &m.tags {
        match tag.ty {
            TagType::IgnoreCond => break,
            TagType::Condition => add_var_tag(&mut used.enemy_conditions_used, tag, m),
            TagType::ActorCondition if tag.has("var") => {
                let out = match tag.str("actor") {
                    Some("enemy" | "player") => &mut used.conditions_used,
                    _ => &mut used.enemy_conditions_used,
                };
                add_to(out, tag.str("var").unwrap_or(""), m);
            }
            TagType::Multiplier | TagType::MultiplierThreshold => match tag.str("actor") {
                None => add_var_tag(&mut used.enemy_multipliers_used, tag, m),
                Some("enemy" | "player") => add_var_tag(&mut used.multipliers_used, tag, m),
                _ => {}
            },
            _ => {}
        }
    }
}
