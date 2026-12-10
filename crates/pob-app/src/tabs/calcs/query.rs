//! Reading the CALCS environment the way the Lua Calcs tab does: `CalcsTab:CheckFlag`,
//! nested output lookups and the modifier stores and configs a cell entry names.

use pob_calc::model::{ActorRef, ActiveSkill, Env, SkillFlags};
use pob_calc::mod_store::{ModCfg, StoreRef};
use pob_core::Value;

use super::sections::{Cond, Entry};

/// The actor the tab shows: the minion when "Show Minion Stats" is ticked and there is one.
pub fn shown_actor(env: &Env, show_minion: bool) -> ActorRef {
    match env.minion() {
        Some(minion) if show_minion => minion,
        _ => env.player.clone(),
    }
}

/// `CalcsTab:CheckFlag(obj, actor, player)`.
pub fn check_flag(cond: &Cond, actor: &ActorRef, player: &ActorRef) -> bool {
    let skill = actor.main_skill();
    let flags = skill.as_deref().map(calcs_flags).unwrap_or_default();
    let data_flag = |key: &str| skill.as_ref().is_some_and(|s| s.data_flag(key));
    if cond.flag.is_some_and(|f| !flags.has(f)) {
        return false;
    }
    if cond.skill_data.is_some_and(|k| !data_flag(k)) {
        return false;
    }
    if cond.flag_list.iter().any(|f| !flags.has(f)) {
        return false;
    }
    if let Some(flag) = cond.player_flag {
        let player_flags = player.main_skill().as_deref().map(calcs_flags).unwrap_or_default();
        if !player_flags.has(flag) {
            return false;
        }
    }
    if cond.not_flag.is_some_and(|f| flags.has(f)) {
        return false;
    }
    if cond.not_skill_data.is_some_and(data_flag) {
        return false;
    }
    if cond.not_flag_list.iter().any(|f| flags.has(f)) {
        return false;
    }
    match cond.have_output {
        Some(key) => nonzero(&output_value(actor, key)),
        None => true,
    }
}

/// `(activeEffect.statSetCalcs or activeEffect.statSet).skillFlags`.
pub fn calcs_flags(skill: &ActiveSkill) -> SkillFlags {
    let effect = &skill.active_effect;
    let calcs = effect.stat_set_calcs.borrow();
    let main = effect.stat_set.borrow();
    calcs.as_ref().or(main.as_ref()).map(|s| s.skill_flags.borrow().clone()).unwrap_or_default()
}

/// `actor.output[key]`, or `actor.output[ns][var]` for a `ns.var` key.
pub fn output_value(actor: &ActorRef, key: &str) -> Value {
    let output = actor.output();
    let output = output.borrow();
    let Some((ns, var)) = split_namespace(key) else {
        return output.value(key).clone();
    };
    if let Some(child) = output.child(ns) {
        return child.borrow().value(var).clone();
    }
    output.value(ns).get(var).clone()
}

/// `key:match("^(%a+)%.(%a+)$")`.
fn split_namespace(key: &str) -> Option<(&str, &str)> {
    let (ns, var) = key.split_once('.')?;
    let alpha = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphabetic());
    (alpha(ns) && alpha(var)).then_some((ns, var))
}

/// Neither nil, false nor 0.
fn nonzero(value: &Value) -> bool {
    value.truthy() && value.as_num() != Some(0.0)
}

/// `actor.mainSkill[cfg .. "Cfg"]`.
pub fn skill_cfg(skill: &ActiveSkill, name: &str) -> Option<ModCfg> {
    match name {
        "skill" => Some(skill.skill_cfg().clone()),
        "weapon1" => skill.weapon1_cfg.borrow().clone(),
        "weapon2" => skill.weapon2_cfg.borrow().clone(),
        other => skill.named_cfgs.borrow().get(other).cloned(),
    }
}

/// The store an entry queries: the enemy's, the main skill's mod list when the entry names a
/// cfg, or the actor's.
pub fn entry_store(entry: &Entry, actor: &ActorRef) -> Option<StoreRef> {
    if entry.enemy {
        return actor.enemy().map(|e| e.mod_db());
    }
    if entry.cfg.is_some() {
        return actor.main_skill().and_then(|s| s.skill_mod_list.borrow().clone());
    }
    Some(actor.mod_db())
}

/// The entry's cfg (a copy of the skill's, or empty), with `source` and `actor` applied.
pub fn entry_cfg(entry: &Entry, actor: &ActorRef) -> ModCfg {
    let skill = actor.main_skill();
    let mut cfg = entry.cfg.zip(skill.as_deref()).and_then(|(name, skill)| skill_cfg(skill, name)).unwrap_or_default();
    if let Some(source) = entry.mod_source {
        cfg.source = Some(source.to_string());
    }
    if let Some(name) = entry.actor {
        cfg.actor = Some(name.to_string());
    }
    cfg
}
