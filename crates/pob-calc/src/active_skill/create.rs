//! `calcs.createActiveSkill`, `calcs.copyActiveSkill` and `calcs.getActiveSkillDisplayName`.

use std::rc::Rc;

use pob_core::SkillType;

use crate::calc_tools::can_granted_effect_support_active_skill;
use crate::model::{ActiveSkill, ActorRef, EffectRef, Env, GroupRef, SkillFlags, SkillRef, StatSetSel};
use crate::mod_store::skill_types;

/// `calcs.createActiveSkill(activeEffect, supportList, env, actor, socketGroup, summonSkill)`:
/// sets up the skill types and stat set flags, and collects the supports that apply.
pub fn create_active_skill(
    active_effect: EffectRef,
    support_list: Vec<EffectRef>,
    env: &Env,
    actor: &ActorRef,
    socket_group: Option<GroupRef>,
    summon_skill: Option<&SkillRef>,
) -> SkillRef {
    let granted = active_effect.granted_effect;
    let mut skill = ActiveSkill::new(
        active_effect.clone(),
        support_list,
        actor,
        socket_group,
        summon_skill,
        skill_types(granted.skill_types.iter().copied()),
    );
    skill.minion_skill_types = granted.minion_skill_types.clone();

    let calcs = env.is_calcs();
    let sel_cell = if calcs { &active_effect.stat_set_calcs } else { &active_effect.stat_set };
    let index = sel_cell.borrow().as_ref().map_or(1, |s| s.index);
    let stat_set = index.checked_sub(1).and_then(|i| granted.stat_sets.get(i));
    let mut flags: SkillFlags = stat_set.map(|s| s.base_flags.iter().cloned().collect()).unwrap_or_default();
    let hit = flags.has("hit")
        || skill.has_type(SkillType::Attack)
        || skill.has_type(SkillType::Damage)
        || skill.has_type(SkillType::Projectile);
    flags.set("hit", hit);
    let flags_ref = Rc::new(std::cell::RefCell::new(flags));
    *sel_cell.borrow_mut() = Some(StatSetSel { index, stat_set, skill_flags: flags_ref.clone() });

    skill.effect_list.get_mut().push(active_effect.clone());
    let skill = Rc::new(skill);
    add_support_skill_types(&skill);

    for support in &skill.support_list {
        if !can_granted_effect_support_active_skill(support.granted_effect, &skill) {
            continue;
        }
        skill.effect_list.borrow_mut().push(support.clone());
        if let (Some(list), Some(src)) = (&support.is_supporting, &active_effect.src_instance) {
            if !list.borrow().iter().any(|g| Rc::ptr_eq(g, src)) {
                list.borrow_mut().push(src.clone());
            }
            let same_instance = support.src_instance.as_ref().is_some_and(|s| Rc::ptr_eq(s, src));
            if !same_instance || !active_effect.gem_is_support() {
                support.active_skill_level.set(Some(active_effect.level()));
            }
        }
        if summon_skill.is_none() {
            let mut flags = flags_ref.borrow_mut();
            for flag in &support.granted_effect.add_flags {
                flags.insert(flag.clone());
            }
        }
    }
    skill
}

/// Pass 1 of `createActiveSkill`: add the skill types of compatible supports, retrying
/// rejected ones until no more become compatible.
fn add_support_skill_types(skill: &SkillRef) {
    let mut rejected = Vec::new();
    for (index, support) in skill.support_list.iter().enumerate() {
        if can_granted_effect_support_active_skill(support.granted_effect, skill) {
            add_types(skill, support);
        } else {
            rejected.push(Some(index));
        }
    }
    loop {
        let mut added = false;
        // `ipairs` over the list stops at the first index cleared by an earlier pass.
        for slot in rejected.iter_mut() {
            let Some(index) = *slot else { break };
            let support = &skill.support_list[index];
            if can_granted_effect_support_active_skill(support.granted_effect, skill) {
                added = true;
                *slot = None;
                add_types(skill, support);
            }
        }
        if !added {
            break;
        }
    }
}

fn add_types(skill: &SkillRef, support: &EffectRef) {
    skill.skill_types.borrow_mut().extend(support.granted_effect.add_skill_types.iter().copied());
}

/// `calcs.getActiveSkillDisplayName`.
pub fn get_active_skill_display_name(skill: &ActiveSkill) -> String {
    let name = &skill.active_effect.granted_effect.name;
    let minion_name = skill.minion().and_then(|m| m.minion_data()).map(|d| d.name.clone());
    match minion_name {
        Some(minion) if name.starts_with("Companion:") => format!("Companion: {minion}"),
        Some(minion) if name.starts_with("Spectre:") => format!("Spectre: {minion}"),
        _ => name.clone(),
    }
}
