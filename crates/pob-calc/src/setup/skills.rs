//! Active skill creation in `calcs.initEnv`: weapon data, active skills with their
//! supports, the main skill, group display state and the skill mod lists.

use std::collections::HashMap;
use std::rc::Rc;

use pob_core::{Table, Value};

use super::supports::{GroupCfg, GroupKey, SupportLists, add_best_support, apply_gem_and_socket_mods, group_cfg, group_slot_name};
use crate::active_skill::{build_active_skill_mod_list, create_active_skill};
use crate::model::env::{MoteCount, Requirement};
use crate::model::{Env, GemRef, GroupRef, Mode, SkillEffect, SkillRef, StatSetSel, TableExt, table_ref};

/// `env.player.weaponData1/2` from the equipped weapons (or the class's unarmed data).
pub fn set_weapon_data(env: &Env) {
    let player = &env.player;
    let weapon1 = player.item("Weapon 1");
    let weapon2 = player.item("Weapon 2");
    let unarmed = || table_ref(unarmed_weapon_data(env.class_id));
    let wd1 = weapon1.as_ref().and_then(|w| w.weapon(1)).unwrap_or_else(unarmed);
    *player.weapon_data1.borrow_mut() = wd1.clone();
    if wd1.borrow().flag("countsAsDualWielding") {
        let wd2 = weapon1.as_ref().and_then(|w| w.weapon(2)).unwrap_or_else(|| table_ref(Table::new()));
        *player.weapon_data2.borrow_mut() = wd2;
        return;
    }
    if let Some(weapon2) = weapon2 {
        *player.weapon_data2.borrow_mut() = weapon2.weapon(2).unwrap_or_else(|| table_ref(Table::new()));
        return;
    }
    let mut wd2 = None;
    if weapon1.is_none() {
        let hollow_palm = env.mod_db.mods_named("Keystone").iter().any(|m| m.value.as_str() == Some("Hollow Palm Technique"));
        if hollow_palm {
            let second = unarmed();
            for wd in [&wd1, &second] {
                add_as_though_using(&mut wd.borrow_mut(), "Staff");
            }
            env.player.mod_db().set_condition("HollowPalm", true);
            wd2 = Some(second);
        }
        if env.mod_db.flag(None, &["CanAttackAsOneHandMaceUnarmed"]) {
            add_as_though_using(&mut wd1.borrow_mut(), "One Hand Mace");
        }
        if env.mod_db.flag(None, &["UseFacebreakerItemDamage"]) {
            let mut wd = wd1.borrow_mut();
            wd.set("FacebreakerItemDamage", true);
            for damage_type in ["Physical", "Lightning", "Cold", "Fire", "Chaos"] {
                for bound in ["Min", "Max"] {
                    let name = format!("Facebreaker{damage_type}{bound}");
                    wd.set(name.as_str(), env.mod_db.sum(pob_core::ModType::Base, None, &[&name]));
                }
            }
        }
    }
    *player.weapon_data2.borrow_mut() = wd2.unwrap_or_else(|| table_ref(Table::new()));
}

/// `data.unarmedWeaponData[classId]`.
pub fn unarmed_weapon_data(class_id: u32) -> Table {
    let by_class = pob_data::global().constants.value("unarmedWeaponData");
    let by_class = by_class.as_table();
    // The data dump stores the contiguous 1..n class ids as the sequence part.
    let entry = by_class
        .and_then(|t| t.get(&class_id.to_string()).or_else(|| (class_id as usize).checked_sub(1).and_then(|i| t.seq.get(i))));
    entry.and_then(Value::as_table).cloned().unwrap_or_default()
}

fn add_as_though_using(wd: &mut Table, weapon_type: &str) {
    let mut set = wd.value("asThoughUsing").as_table().cloned().unwrap_or_default();
    set.set(weapon_type, true);
    wd.set("asThoughUsing", Value::Table(Box::new(set)));
}

/// `env.crossLinkedSupportGroups`: source slot -> slots it supports, from `LinkedSupport`
/// mods of equipped items.
pub fn set_cross_linked_support_groups(env: &Env) {
    let mut map: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    for (slot, item) in env.player.item_list.borrow().iter() {
        for m in item.mod_list_for_slot(None).iter().filter(|m| m.name == "LinkedSupport") {
            if let Some(target) = m.value.get("targetSlotName").as_str() {
                map.entry(slot.clone()).or_default().push(target.to_string());
            }
        }
    }
    *env.cross_linked_support_groups.borrow_mut() = map;
}

/// Creates the active skills of every enabled group (and the main group).
pub fn create_group_skills(
    env: &Env,
    cfgs: &mut HashMap<GroupKey, GroupCfg>,
    lists: &SupportLists,
    motes: &mut MoteCount,
) -> HashMap<GroupKey, Vec<SkillRef>> {
    let mut skills_by_group: HashMap<GroupKey, Vec<SkillRef>> = HashMap::new();
    let mut processed: Vec<GemRef> = Vec::new();
    let mut counted: Vec<GemRef> = Vec::new();
    for (i, group) in env.build.socket_groups().iter().enumerate() {
        if i + 1 != env.main_socket_group.get() && !group.borrow().enabled {
            continue;
        }
        group_cfg(env, cfgs, group);
        let mut group_skills = Vec::new();
        let mut slot_has_active_skill = false;
        let gems: Vec<GemRef> = group.borrow().gem_list.clone();
        for (gem_index, gem) in gems.iter().enumerate() {
            let (enabled, gem_data, granted) = {
                let g = gem.borrow();
                (g.enabled, g.gem_data, g.granted_effect)
            };
            if !enabled || (gem_data.is_none() && granted.is_none()) {
                continue;
            }
            let data = pob_data::global();
            let effects: Vec<&'static pob_data::GrantedEffect> = match gem_data {
                Some(g) => g.granted_effect_list.iter().filter_map(|id| data.skills.get(id)).collect(),
                None => granted.into_iter().collect(),
            };
            for (index, effect) in effects.into_iter().enumerate() {
                if effect.support || effect.hide_from_side_bar || (effect.has_global_effect && !gem.borrow().enable_global(index + 1)) {
                    continue;
                }
                slot_has_active_skill = true;
                count_virtuous_mote_skill(gem, &mut counted, motes);
                let skill = create_gem_skill(env, cfgs, lists, group, gem, gem_index + 1, effect, &mut processed);
                group_skills.push(skill.clone());
                env.player.active_skill_list.borrow_mut().push(skill);
            }
            add_gem_requirement(env, gem);
        }
        if !slot_has_active_skill {
            group.borrow_mut().display_gem_list = None;
        }
        skills_by_group.insert(Rc::as_ptr(group), group_skills);
    }
    skills_by_group
}

fn count_virtuous_mote_skill(gem: &GemRef, counted: &mut Vec<GemRef>, motes: &mut MoteCount) {
    let g = gem.borrow();
    let Some(gem_data) = g.gem_data else { return };
    if counted.iter().any(|c| Rc::ptr_eq(c, gem)) || g.from_node || g.from_tree || g.from_item {
        return;
    }
    counted.push(gem.clone());
    let required: Vec<&str> = [("Str", gem_data.req_str), ("Dex", gem_data.req_dex), ("Int", gem_data.req_int)]
        .into_iter()
        .filter(|(_, req)| *req > 0.0)
        .map(|(attr, _)| attr)
        .collect();
    let value = if required.len() == 1 { 2.0 } else { 1.0 };
    for attr in required {
        match attr {
            "Str" => motes.str_count += value,
            "Dex" => motes.dex_count += value,
            _ => motes.int_count += value,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn create_gem_skill(
    env: &Env,
    cfgs: &mut HashMap<GroupKey, GroupCfg>,
    lists: &SupportLists,
    group: &GroupRef,
    gem: &GemRef,
    gem_index: usize,
    effect: &'static pob_data::GrantedEffect,
    processed: &mut Vec<GemRef>,
) -> SkillRef {
    let active = {
        let g = gem.borrow();
        let stat_sets = if env.mode == Mode::Calcs { &g.stat_set_calcs } else { &g.stat_set };
        let index = stat_sets.as_ref().and_then(|s| s.get(&effect.id)).map_or(1, |i| *i as usize);
        let level = (g.level + g.corrupt_level).max(1.0);
        let active = SkillEffect {
            quality_id: g.quality_id.clone(),
            corrupted: g.corrupted,
            corrupt_level: Some(g.corrupt_level),
            src_instance: Some(gem.clone()),
            gem_data: g.gem_data,
            ..SkillEffect::new(effect, level, g.quality)
        };
        let sel = if env.mode == Mode::Calcs { &active.stat_set_calcs } else { &active.stat_set };
        *sel.borrow_mut() = Some(StatSetSel::new(index));
        Rc::new(active)
    };
    let gem_data = gem.borrow().gem_data;
    if gem_data.is_some() {
        apply_gem_and_socket_mods(env, &active, gem, cfgs, group, gem_index, processed);
    }
    if env.mode == Mode::Main {
        gem.borrow_mut().display_effect = Some(Rc::downgrade(&active));
    }
    let applied = if group.borrow().no_supports { Vec::new() } else { applied_supports(env, lists, group) };
    let skill = create_active_skill(active, applied, env, &env.player, Some(group.clone()), None);
    if gem_data.is_some() {
        *skill.slot_name.borrow_mut() = cfgs.get(&Rc::as_ptr(group)).and_then(|c| c.cfg.slot_name.clone());
    }
    skill
}

/// The group's supports plus those of cross-linked slots, recording `displayGemList`.
fn applied_supports(env: &Env, lists: &SupportLists, group: &GroupRef) -> Vec<crate::model::EffectRef> {
    let mut applied = lists.list(group);
    let slot_name = group_slot_name(&group.borrow());
    let mut display: Vec<GemRef> = group.borrow().gem_list.clone();
    for (source_slot, targets) in env.cross_linked_support_groups.borrow().iter() {
        for target in targets {
            if slot_name.as_deref() != Some(target.as_str()) || !lists.has_slot(source_slot) {
                continue;
            }
            for other in env.build.socket_groups() {
                let other = other.borrow();
                if other.slot.as_deref() != Some(source_slot.as_str()) {
                    continue;
                }
                display.extend(other.gem_list.iter().filter(|g| g.borrow().gem_data.and_then(|d| pob_data::global().gem_effect(d)).is_some_and(|e| e.support)).cloned());
            }
            for support_group in lists.slot_groups(source_slot) {
                for support in lists.list(support_group) {
                    add_best_support(&support, &mut applied, env.mode);
                }
            }
        }
    }
    group.borrow_mut().display_gem_list = Some(display);
    applied
}

fn add_gem_requirement(env: &Env, gem: &GemRef) {
    let g = gem.borrow();
    if g.gem_data.is_none() || g.from_node || g.from_tree || g.from_item {
        return;
    }
    env.requirements_table_gems.borrow_mut().push(Requirement {
        source: "Gem".into(),
        source_gem: Some(gem.clone()),
        str_req: g.req_str,
        dex_req: g.req_dex,
        int_req: g.req_int,
        ..Default::default()
    });
}

/// `GroupProperty` mods, the main skill, and (in MAIN/CALCS) the group display state.
/// Returns true when an enabled Energy Blade requires restarting with
/// `AffectedByEnergyBlade`.
pub fn finish_groups(env: &Env, cfgs: &mut HashMap<GroupKey, GroupCfg>, skills_by_group: &HashMap<GroupKey, Vec<SkillRef>>) -> bool {
    for (i, group) in env.build.socket_groups().iter().enumerate() {
        let group_skills = skills_by_group.get(&Rc::as_ptr(group)).cloned().unwrap_or_default();
        let is_main = i + 1 == env.main_socket_group.get();
        if is_main || group.borrow().enabled {
            let cfg = group_cfg(env, cfgs, group).cfg.clone();
            for value in env.mod_db.list(Some(&cfg), &["GroupProperty"]) {
                if let Some(m) = value.get("value").as_mod() {
                    let mut m = m.clone();
                    m.set_source(cfg.slot_name.as_deref().unwrap_or(""));
                    env.player.mod_db().add_mod(m);
                }
            }
            if is_main && !group_skills.is_empty() {
                select_main_skill(env, group, &group_skills);
            }
        }
        update_group_display(env, group, &group_skills);
        if !env.mod_db.condition("AffectedByEnergyBlade") && group.borrow().enabled && has_enabled_energy_blade(group) {
            return true;
        }
    }
    false
}

fn select_main_skill(env: &Env, group: &GroupRef, group_skills: &[SkillRef]) {
    let count = group_skills.len() as f64;
    let mut g = group.borrow_mut();
    let index = if env.mode == Mode::Calcs {
        let index = count.min(g.main_active_skill_calcs.unwrap_or(1.0));
        g.main_active_skill_calcs = Some(index);
        index
    } else {
        let index = count.min(g.main_active_skill.unwrap_or(1.0));
        if env.mode == Mode::Main {
            g.main_active_skill = Some(index);
        }
        index
    };
    *env.player.main_skill.borrow_mut() = (index as usize).checked_sub(1).and_then(|i| group_skills.get(i)).cloned();
}

fn update_group_display(env: &Env, group: &GroupRef, group_skills: &[SkillRef]) {
    let mut g = group.borrow_mut();
    let current_set = g.using_skill_set == Some(env.weapon_set.get());
    let weak_list = || group_skills.iter().map(Rc::downgrade).collect::<Vec<_>>();
    match env.mode {
        Mode::Main => {
            g.display_label = Some(display_label(&g));
            if current_set {
                g.display_skill_list = Some(weak_list());
            } else if g.display_skill_list.is_none() {
                g.display_skill_list = Some(Vec::new());
            }
        }
        Mode::Calcs if current_set => g.display_skill_list_calcs = Some(weak_list()),
        _ => {}
    }
}

fn display_label(group: &crate::model::SocketGroup) -> String {
    if let Some(label) = group.label.as_deref().filter(|l| l.chars().any(|c| !c.is_whitespace())) {
        return label.to_string();
    }
    let mut names: Vec<String> = Vec::new();
    for gem in &group.gem_list {
        let gem = gem.borrow();
        let Some(effect) = gem.effect() else { continue };
        if effect.support || !gem.enabled {
            continue;
        }
        if effect.name.starts_with("Companion:") || effect.name.starts_with("Spectre:") {
            names.push(gem.name_spec.clone());
        } else {
            names.push(gem.gem_data.map_or_else(|| effect.name.clone(), |g| g.name.clone()));
        }
    }
    if names.is_empty() { "<No active skills>".into() } else { names.join(", ") }
}

fn has_enabled_energy_blade(group: &GroupRef) -> bool {
    group.borrow().gem_list.iter().any(|gem| {
        let gem = gem.borrow();
        gem.enabled && gem.effect().is_some_and(|e| !e.support && e.name == "Energy Blade")
    })
}

/// `MeleeUnarmedPlayer` when no group provided a main skill.
pub fn ensure_main_skill(env: &Env) {
    if env.player.main_skill().is_some() {
        return;
    }
    let Some(effect) = pob_data::global().skills.get("MeleeUnarmedPlayer") else { return };
    let default = SkillEffect::new(effect, 1.0, 0.0);
    *default.stat_set.borrow_mut() = Some(StatSetSel::new(1));
    *default.stat_set_calcs.borrow_mut() = Some(StatSetSel::new(1));
    let skill = create_active_skill(Rc::new(default), Vec::new(), env, &env.player, None, None);
    *env.player.main_skill.borrow_mut() = Some(skill.clone());
    env.player.active_skill_list.borrow_mut().push(skill);
}

/// Builds every skill mod list; skills granted by support gems go last because they
/// read the stats of other gems.
pub fn build_skill_mod_lists(env: &Env) {
    let skills = env.player.active_skills();
    let (deferred, first): (Vec<SkillRef>, Vec<SkillRef>) = skills.into_iter().partition(|s| s.active_effect.gem_is_support());
    for skill in first.iter().chain(deferred.iter()) {
        build_active_skill_mod_list(env, skill);
    }
}

/// `skillData` keys an accelerated pass carries over: the values `buildActiveSkillModList`
/// derived with expressions the `SkillData` mods cannot reproduce.
const KEPT_SKILL_DATA: [&str; 9] = [
    "manaReservationPercent",
    "cooldown",
    "storedUses",
    "CritChance",
    "attackTime",
    "attackSpeedMultiplier",
    "soulPreventionDuration",
    "totemLevel",
    "damageEffectiveness",
];

/// The accelerated `initEnv` keeps the skills and rebuilds each one's `skillData` from the
/// `SkillData` mods, so values from the previous pass do not accumulate.
pub(super) fn refresh_skill_data(env: &Env) {
    for skill in env.player.active_skills() {
        let previous = std::mem::take(&mut *skill.skill_data.borrow_mut());
        let cfg = skill.skill_cfg.borrow().clone();
        let skill_mod_list = skill.skill_mod_list.borrow().clone();
        let lists = [Some(skill.actor().mod_db()), skill_mod_list];
        for list in lists.iter().flatten() {
            let values = list.list(Some(&cfg), &["SkillData"]);
            let mut data = skill.skill_data.borrow_mut();
            for value in values {
                let Some(key) = value.get("key").as_str() else { continue };
                data.set(key, value.get("value").clone());
            }
        }
        let mut data = skill.skill_data.borrow_mut();
        for key in KEPT_SKILL_DATA {
            data.set(key, previous.get(key).cloned().unwrap_or(Value::Nil));
        }
    }
}
