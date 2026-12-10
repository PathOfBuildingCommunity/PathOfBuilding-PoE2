//! Trigger sources: which of the player's skills can trigger, and their cached calculations.

use pob_core::SkillType;

use crate::calcs::{CachedSkillData, build_active_skill, cache_skill_uuid, cached_data};
use crate::model::{Env, Mode, SkillRef};

/// `sourceCond`: which skills can be a trigger source.
pub(super) type SourceCond = fn(&SkillRef) -> bool;

/// `isUseSource(env, skill, sourceCond, allowTriggered)`: only skills used by the player
/// themselves, with the weapon set the triggered skill is used in, can trigger things.
pub(super) fn is_use_source(env: &Env, skill: &SkillRef, source_cond: Option<SourceCond>, allow_triggered: bool) -> bool {
    let flags = skill.skill_flags(env.is_calcs());
    // `SkillType.OtherThingUsesSkill` doesn't exist in PoE2, so the Lua's check of it is always nil
    let used_by_player =
        !(skill.has_type(SkillType::UsedByProxy) || flags.has("totem") || flags.has("trap") || flags.has("mine"));
    let weapon_set = skill.socket_group.as_ref().and_then(|g| g.borrow().using_skill_set);
    let in_weapon_set = weapon_set.is_none_or(|set| set == env.weapon_set.get());
    // Skills whose calculation is waiting on this one can't trigger it, so triggers can't feed each other forever
    let limited = env.limited_skills.borrow().contains(&cache_skill_uuid(skill, env));
    (allow_triggered || !is_triggered(skill))
        && used_by_player
        && in_weapon_set
        && !flags.has("disable")
        && !limited
        && source_cond.is_none_or(|cond| cond(skill))
}

/// `isHitSource(env, skill, sourceCond, allowFakeHit, allowTriggered)`: a use source that hits.
pub(super) fn is_hit_source(
    env: &Env,
    skill: &SkillRef,
    source_cond: Option<SourceCond>,
    allow_fake_hit: bool,
    allow_triggered: bool,
) -> bool {
    can_hit(skill)
        && (allow_fake_hit || !skill.skill_flags(env.is_calcs()).has("fakeHit"))
        && is_use_source(env, skill, source_cond, allow_triggered)
}

/// `getSourceData(env, skill)`: source skill calculations, shared by one calculator override's passes.
pub(super) fn get_source_data(env: &Env, skill: &SkillRef) -> Option<CachedSkillData> {
    let uuid = cache_skill_uuid(skill, env);
    let source_cache = env.trigger_source_cache.borrow().clone();
    if let Some(cached) = source_cache.as_ref().and_then(|c| c.borrow().get(&uuid).cloned()) {
        return Some(cached);
    }
    if cached_data(env.mode, &uuid).is_none() || env.mode == Mode::Calculator {
        let limited: Vec<String> = env.player.main_skill().map(|s| cache_skill_uuid(&s, env)).into_iter().collect();
        build_active_skill(env, env.mode, skill, Some(uuid.clone()), &limited);
    }
    let cached = cached_data(env.mode, &uuid);
    if let (Some(cache), Some(data)) = (&source_cache, &cached) {
        cache.borrow_mut().insert(uuid, data.clone());
    }
    cached
}

fn can_hit(skill: &SkillRef) -> bool {
    skill.has_type(SkillType::Attack) || skill.has_type(SkillType::Damage)
}

/// `isTriggered(skill)`. The Lua also checks `grantedEffect.triggered`, which no PoE2 skill sets.
fn is_triggered(skill: &SkillRef) -> bool {
    skill.data_flag("triggeredByUnique")
        || skill.data_flag("triggered")
        || skill.has_type(SkillType::InbuiltTrigger)
        || skill.has_type(SkillType::Triggered)
        || skill.active_effect.src_instance.as_ref().is_some_and(|g| g.borrow().triggered)
}
