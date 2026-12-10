//! Moves mods with a `GlobalEffect` tag from the skill's mod list into its buff list.

use std::rc::Rc;

use pob_core::modifier::compare_mod_params;
use pob_core::{ModTag, ModType, TagType, Value};

use crate::model::{ActiveSkill, Buff};
use crate::mod_store::{ModRef, StoreRef};

/// The "Separate global effect modifiers" pass of `buildActiveSkillModList`.
pub fn separate_global_effects(skill: &ActiveSkill, mod_list: &StoreRef) {
    let granted = skill.granted_effect();
    let minion_name = skill.minion().and_then(|m| m.minion_data()).map(|d| d.name.clone());
    for m in mod_list.mods() {
        let Some(tag) = m.tags.iter().find(|t| t.ty == TagType::GlobalEffect) else { continue };
        let effect_name = effect_name(tag, &granted.name, minion_name.as_deref(), super::minion::has_minion_list(granted));
        if let Some(cond) = tag.str("modCond") {
            let cfg = skill.skill_cfg().clone();
            if !mod_list.get_condition(cond, Some(&cfg), false) {
                remove_first(mod_list, &m);
                continue;
            }
        }
        let Some(effect_type) = tag.str("effectType").map(str::to_string) else { continue };
        add_to_buff(skill, &m, tag, effect_type, effect_name);
        remove_first(mod_list, &m);
    }
}

/// `tag.effectName or grantedEffect.name`, with minion names substituted.
fn effect_name(tag: &ModTag, skill_name: &str, minion_name: Option<&str>, has_minion_list: bool) -> String {
    let name = tag.str("effectName").unwrap_or(skill_name).to_string();
    let Some(minion_name) = minion_name else { return name };
    if name.contains("{0}") {
        return name.replace("{0}", minion_name);
    }
    if has_minion_list && name.starts_with("Companion") {
        return format!("Companion: {minion_name}");
    }
    if has_minion_list && name.starts_with("Spectre") {
        return format!("Spectre: {minion_name}");
    }
    name
}

fn add_to_buff(skill: &ActiveSkill, m: &ModRef, tag: &ModTag, ty: String, name: String) {
    let mut buffs = skill.buff_list.borrow_mut();
    let index = match buffs.iter().position(|b| b.ty == ty && b.name == name) {
        Some(index) => index,
        None => {
            buffs.push(new_buff(skill, m, tag, ty, name));
            buffs.len() - 1
        }
    };
    let buff = &mut buffs[index];
    for dest in buff.mod_list.iter_mut() {
        if compare_mod_params(m, dest) && matches!(dest.ty, ModType::Base | ModType::Inc) {
            let mut merged = (**dest).clone();
            merged.value = Value::Num(dest.value.as_num().unwrap_or(0.0) + m.value.as_num().unwrap_or(0.0));
            *dest = Rc::new(merged);
            return;
        }
    }
    buff.mod_list.push(m.clone());
}

fn new_buff(skill: &ActiveSkill, m: &ModRef, tag: &ModTag, ty: String, name: String) -> Buff {
    let str_field = |k: &str| tag.str(k).map(str::to_string);
    let mut buff = Buff {
        ty,
        name,
        allow_totem_buff: tag.flag("allowTotemBuff"),
        cond: str_field("effectCond"),
        enemy_cond: str_field("effectEnemyCond"),
        stack_var: str_field("effectStackVar"),
        stack_limit: tag.num("effectStackLimit"),
        stack_limit_var: str_field("effectStackLimitVar"),
        apply_not_player: tag.flag("applyNotPlayer"),
        apply_minions: tag.flag("applyMinions"),
        ..Default::default()
    };
    if m.source.as_deref() == Some(skill.granted_effect().mod_source.as_str()) {
        buff.active_skill_buff = true;
        buff.apply_not_player = buff.apply_not_player || skill.data_flag("buffNotPlayer");
        buff.apply_minions = buff.apply_minions || skill.data_flag("buffMinions");
        buff.apply_allies = skill.data_flag("buffAllies");
        buff.allow_totem_buff = skill.data_flag("allowTotemBuff");
    }
    buff
}

/// `t_remove(skillModList, i)` for the mod at hand.
fn remove_first(mod_list: &StoreRef, m: &ModRef) {
    let mut removed = false;
    mod_list.retain(|x| {
        if !removed && Rc::ptr_eq(x, m) {
            removed = true;
            return false;
        }
        true
    });
}
