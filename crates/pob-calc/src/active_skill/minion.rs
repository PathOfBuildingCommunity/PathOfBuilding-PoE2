//! Minion creation (`buildActiveSkillModList`) and `calcs.createMinionSkills`.

use std::rc::Rc;

use pob_core::common::round_to;
use pob_core::Table;
use pob_data::GrantedEffect;

use super::create::create_active_skill;
use super::mod_list::build_active_skill_mod_list;
use crate::calc_tools::level_key;
use crate::model::{Actor, ActorKind, ActorRef, Env, MinionInfo, SkillEffect, SkillFlags, SkillRef, StatSetSel, TableExt, table_ref};
use crate::mod_store::ModStore;

/// `grantedEffect.minionList` is truthy. The Spectre and Companion skills define an empty
/// list, which the data loader can't tell apart from a missing one.
pub fn has_minion_list(effect: &GrantedEffect) -> bool {
    !effect.minion_list.is_empty() || effect.name.starts_with("Spectre") || effect.name.starts_with("Companion")
}

/// The "Create minion" part of `buildActiveSkillModList`.
pub fn create_minion(env: &Env, skill: &SkillRef, flags: &mut SkillFlags) {
    let effect = &skill.active_effect;
    let granted = effect.granted_effect;
    let calcs_main = env.is_calcs() && env.player.main_skill().is_some_and(|m| Rc::ptr_eq(&m, skill));
    let has_list = has_minion_list(granted);
    let (minion_list, monster_damage) = if has_list && granted.name.starts_with("Spectre") {
        (env.build.spectre_list.clone(), true)
    } else if has_list && granted.name.starts_with("Companion") {
        (env.build.beast_list.clone(), true)
    } else {
        (granted.minion_list.clone(), false)
    };
    // `addMinionList` is absent from the PoE2 support data.
    *skill.minion_list.borrow_mut() = minion_list.clone();

    let actor = skill.actor();
    if minion_list.is_empty() || actor.minion_data().is_some() {
        reset_minion_selection(effect);
        return;
    }
    let Some(src) = effect.src_instance.as_ref() else { return };
    let minion_type = {
        let mut src = src.borrow_mut();
        let selected = if calcs_main { &mut src.skill_minion_calcs } else { &mut src.skill_minion };
        let index = selected.as_ref().and_then(|s| minion_list.iter().position(|m| m == s)).unwrap_or(0);
        let minion_type = minion_list[index].clone();
        *selected = Some(minion_type.clone());
        minion_type
    };

    let data = pob_data::global();
    let minion_data = data.minions.get(&minion_type);
    let hostile = false;
    flags.insert("haveMinion");
    let level = minion_level(env, skill, effect).clamp(1.0, 100.0);
    let table = |name: &str, level: f64| data.misc.get(name).map(|t| t.idx(level as usize).clone()).and_then(|v| v.as_num());
    let attack_time = minion_data.map_or(0.0, |m| m.attack_time);
    let damage_table = if monster_damage || hostile { "monsterDamageTable" } else { "monsterAllyDamageTable" };
    let hidden_damage_fixup = if monster_damage {
        let ratio = table("monsterAllyDamageTable", level).unwrap_or(f64::NAN) / table(damage_table, level).unwrap_or(f64::NAN);
        round_to(ratio * data.misc_num("SpectreBeastDamageFixup"), 2) - 1.0
    } else {
        0.0
    };
    let mut damage = table(damage_table, level).unwrap_or(f64::NAN).floor() * minion_data.map_or(f64::NAN, |m| m.damage);
    if !minion_data.is_some_and(|m| m.base_damage_ignores_attack_speed) {
        damage *= attack_time;
    }

    let item_set = if granted.minion_has_item_set {
        let items_tab = &env.build.items_tab;
        let mut src = src.borrow_mut();
        let selected = if calcs_main { &mut src.skill_minion_item_set_calcs } else { &mut src.skill_minion_item_set };
        let valid = selected.and_then(|id| items_tab.item_sets.get(&(id as u32))).is_some();
        if !valid {
            *selected = items_tab.item_set_order.first().map(|id| f64::from(*id));
        }
        selected.and_then(|id| items_tab.item_sets.get(&(id as u32)).cloned())
    } else {
        if !has_additional_effects(effect) {
            let mut src = src.borrow_mut();
            src.skill_minion_item_set_calcs = None;
            src.skill_minion_item_set = None;
        }
        None
    };

    let info = MinionInfo {
        minion_type: minion_type.clone(),
        minion_data,
        hostile,
        uses: (!granted.minion_uses.is_empty()).then(|| granted.minion_uses.clone()),
        life_table: "monsterAllyLifeTable",
        hidden_damage_fixup,
        item_set: item_set.clone(),
    };
    let minion = Actor::with_minion(ActorKind::Minion, ModStore::new_db(None), level, Some(info));
    minion.set_parent(&env.player);
    minion.set_enemy(&env.enemy);
    set_minion_weapons(env, skill, &minion, &minion_type, attack_time, damage);
    *skill.minion.borrow_mut() = Some(minion);
}

/// The minion level, from the first applicable `minionLevel*` skill data.
fn minion_level(env: &Env, skill: &SkillRef, effect: &SkillEffect) -> f64 {
    let data = pob_data::global();
    let level_table = |level: f64| level_key(level).and_then(|l| data.misc.get("minionLevelTable").map(|t| t.idx(l as usize).clone())).and_then(|v| v.as_num());
    if skill.data_flag("minionLevelIsEnemyLevel") {
        return env.enemy_level;
    }
    if skill.data_flag("minionLevelIsTriggeredSkillLevel") {
        let support_level = effect.src_instance.as_ref().and_then(|s| s.borrow().support_effect()).and_then(|e| e.active_skill_level.get());
        if let Some(level) = support_level.and_then(level_table) {
            return level;
        }
    }
    if let Some(cap) = skill.data_num("minionLevelIsPlayerLevel").filter(|_| skill.data_flag("minionLevelIsPlayerLevel")) {
        return env.build.character_level.min(cap);
    }
    if let Some(level) = skill.data_num("minionLevel") {
        return level;
    }
    level_table(effect.level()).unwrap_or(1.0)
}

fn set_minion_weapons(env: &Env, skill: &SkillRef, minion: &ActorRef, minion_type: &str, attack_time: f64, damage: f64) {
    let player_wd1 = env.player.weapon_data1();
    let minion_data = minion.minion_data();
    let use_bow = skill.data_flag("minionUseBowAndQuiver") && player_wd1.borrow().opt_str("type") == Some("Bow");
    if use_bow || (env.the_iron_mass.borrow().is_some() && minion_type == "RaisedSkeleton") {
        *minion.weapon_data1.borrow_mut() = player_wd1.clone();
    } else {
        let mut wd = Table::new();
        wd.set("type", minion_data.and_then(|m| m.weapon_type1.clone()).unwrap_or_else(|| "None".into()));
        wd.set("AttackRate", 1.0 / attack_time);
        wd.set("CritChance", minion_data.map(|m| m.crit_chance));
        let spread = minion_data.map_or(f64::NAN, |m| m.damage_spread);
        wd.set("PhysicalMin", (damage * (1.0 - spread)).floor());
        wd.set("PhysicalMax", (damage * (1.0 + spread)).floor());
        wd.set("range", minion_data.map(|m| m.attack_range));
        *minion.weapon_data1.borrow_mut() = table_ref(wd);
    }
    *minion.weapon_data2.borrow_mut() = table_ref(Table::new());
    let Some(info) = &minion.minion else { return };
    let Some(uses) = &info.uses else { return };
    for (slot, index) in [("Weapon 1", 1usize), ("Weapon 2", 2usize)] {
        if !uses.contains(slot) {
            continue;
        }
        let weapon = match &info.item_set {
            Some(set) => {
                let slot_name = if set.use_second_weapon_set { format!("{slot} Swap") } else { slot.to_string() };
                set.slots.get(&slot_name).and_then(|id| env.build.items_tab.item(*id)).filter(|item| item.weapon_data.is_some()).map(|item| item.weapon(index))
            }
            None => Some(Some(if index == 1 { env.player.weapon_data1() } else { env.player.weapon_data2() })),
        };
        let Some(weapon) = weapon else { continue };
        let target = if index == 1 { &minion.weapon_data1 } else { &minion.weapon_data2 };
        *target.borrow_mut() = weapon.unwrap_or_else(|| table_ref(Table::new()));
    }
}

fn reset_minion_selection(effect: &SkillEffect) {
    let Some(src) = effect.src_instance.as_ref() else { return };
    if has_additional_effects(effect) {
        return;
    }
    let mut src = src.borrow_mut();
    src.skill_minion_calcs = None;
    src.skill_minion = None;
    src.skill_minion_item_set_calcs = None;
    src.skill_minion_item_set = None;
    src.skill_minion_skill = None;
    src.skill_minion_skill_calcs = None;
}

fn has_additional_effects(effect: &SkillEffect) -> bool {
    effect.gem_data.is_some_and(|g| !g.additional_granted_effects.is_empty())
}

/// `calcs.createMinionSkills(env, activeSkill)`: the minion's skills and main skill.
pub fn create_minion_skills(env: &Env, skill: &SkillRef) {
    let Some(minion) = skill.minion() else { return };
    let Some(minion_data) = minion.minion_data() else { return };
    let data = pob_data::global();
    let mut skill_ids: Vec<String> = minion_data.skill_list.iter().filter(|id| data.skills.contains_key(*id)).cloned().collect();
    let cfg = skill.skill_cfg().clone();
    let minion_type = minion.minion.as_ref().map(|m| m.minion_type.clone()).unwrap_or_default();
    for value in skill.skill_mod_list().list(Some(&cfg), &["ExtraMinionSkill"]) {
        let allowed = match value.get("minionList").as_table() {
            Some(list) => list.seq.iter().any(|m| m.as_str() == Some(minion_type.as_str())),
            None => true,
        };
        if let (true, Some(id)) = (allowed, value.get("skillId").as_str()) {
            skill_ids.push(id.to_string());
        }
    }
    if skill_ids.is_empty() {
        skill_ids.push("MeleeAtAnimationSpeed".into());
    }
    let effect = &skill.active_effect;
    let lookup = |calcs: bool| -> Option<std::collections::BTreeMap<usize, f64>> {
        let src = effect.src_instance.as_ref()?.borrow();
        let table = if calcs { &src.skill_minion_skill_stat_set_index_lookup_calcs } else { &src.skill_minion_skill_stat_set_index_lookup };
        table.as_ref()?.get(&effect.granted_effect.id).cloned()
    };
    let (lookup_main, lookup_calcs) = (lookup(false), lookup(true));
    let calcs = env.is_calcs();
    let mut skills = Vec::new();
    for (i, id) in skill_ids.iter().enumerate() {
        let Some(granted) = data.skills.get(id) else { continue };
        let index_for = |l: &Option<std::collections::BTreeMap<usize, f64>>| l.as_ref().and_then(|l| l.get(&(i + 1))).map_or(1, |v| *v as usize);
        let minion_effect = SkillEffect::new(granted, 1.0, 0.0);
        *minion_effect.stat_set.borrow_mut() = Some(StatSetSel::new(index_for(&lookup_main)));
        *minion_effect.stat_set_calcs.borrow_mut() = Some(StatSetSel::new(index_for(&lookup_calcs)));
        if granted.level_count() > 1 {
            for level in 1..=granted.level_count() as u32 {
                if granted.levels[&level].level_requirement > minion.level.get() {
                    break;
                }
                minion_effect.level.set(f64::from(level));
            }
        }
        let minion_skill = create_active_skill(Rc::new(minion_effect), skill.support_list.clone(), env, &minion, None, Some(skill));
        build_active_skill_mod_list(env, &minion_skill);
        {
            let flags_ref = minion_skill.skill_flags_ref(calcs);
            let mut flags = flags_ref.borrow_mut();
            flags.insert("minion");
            flags.insert("minionSkill");
            flags.insert("haveMinion");
        }
        let effectiveness = 1.0 + skill.data_num("minionDamageEffectiveness").unwrap_or(0.0) / 100.0;
        minion_skill.set_data("damageEffectiveness", effectiveness);
        skills.push(minion_skill);
    }
    *minion.active_skill_list.borrow_mut() = skills.clone();
    let Some(src) = effect.src_instance.as_ref() else {
        *minion.main_skill.borrow_mut() = skills.first().cloned();
        return;
    };
    let count = skills.len() as f64;
    let mut src = src.borrow_mut();
    let selected = if calcs { src.skill_minion_skill_calcs } else { src.skill_minion_skill };
    let index = selected.unwrap_or(1.0).min(count).max(1.0);
    if calcs {
        src.skill_minion_skill_calcs = Some(index);
    } else if env.mode == crate::model::Mode::Main {
        src.skill_minion_skill = Some(index);
    }
    *minion.main_skill.borrow_mut() = skills.get(index as usize - 1).cloned();
}
