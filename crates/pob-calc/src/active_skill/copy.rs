//! `calcs.copyActiveSkill(env, mode, skill)`.

use std::rc::Rc;

use super::create::create_active_skill;
use super::minion::create_minion_skills;
use super::mod_list::build_active_skill_mod_list;
use crate::model::{Env, Mode, SkillEffect, SkillRef};
use crate::mod_store::ModStore;
use crate::setup::init_env;

/// A fresh copy of a gem skill, with its mod lists built in a new environment for `mode`.
/// Returns `None` for skills without a source gem (the Lua raises there).
pub fn copy_active_skill(env: &Env, mode: Mode, skill: &SkillRef) -> Option<(SkillRef, Env)> {
    let src = skill.active_effect.src_instance.clone()?;
    let active = {
        let gem = src.borrow();
        SkillEffect { src_instance: Some(src.clone()), gem_data: gem.gem_data, ..SkillEffect::new(skill.active_effect.granted_effect, gem.level, gem.quality) }
    };
    let summon = skill.summon_skill();
    let new_skill = create_active_skill(Rc::new(active), skill.support_list.clone(), env, &env.player, skill.socket_group.clone(), summon.as_ref());
    let new_env = init_env(&env.build, mode, env.over.borrow().clone(), None).env;
    build_active_skill_mod_list(&new_env, &new_skill);
    *new_skill.skill_mod_list.borrow_mut() = Some(ModStore::new_list(new_skill.base_skill_mod_list()));
    if let Some(minion) = new_skill.minion() {
        minion.set_mod_db(ModStore::new_db(None));
        create_minion_skills(env, &new_skill);
        let main_name = minion.main_skill().map(|m| m.active_effect.granted_effect.name.clone());
        *new_skill.skill_part_name.borrow_mut() = main_name;
    }
    Some((new_skill, new_env))
}
