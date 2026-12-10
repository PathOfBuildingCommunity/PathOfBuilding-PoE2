//! `calcs.buildActiveSkillModList`: the skill's flags, config and modifier list.

use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

use pob_core::{KeywordFlag, Mod, ModFlag, ModTag, ModType, SkillType, TagType, Table, Value};
use pob_data::{SkillLevel, StatSet, StatSetLevel};

use super::buffs::separate_global_effects;
use super::merge::{ExtraStat, merge_skill_instance_mods};
use super::minion::create_minion;
use super::weapon::{apply_extra_empower_mods, get_weapon_flags, totem_base_stats, weapon_type_info};
use crate::calc_tools::{SkillInstance, build_skill_instance_stats, level_key, validate_effect_level};
use crate::model::{ActiveSkill, Env, SkillFlags, SkillFlagsRef, SkillRef, TableExt};
use crate::mod_store::{ModCfg, ModStore, SkillCond, StoreRef, Tabulated};

/// `calcs.buildActiveSkillModList(env, activeSkill)`.
pub fn build_active_skill_mod_list(env: &Env, skill: &SkillRef) {
    let calcs = env.is_calcs();
    let effect = skill.active_effect.clone();
    let granted = effect.granted_effect;
    let gem_tags = effect.gem_data.map(|g| &g.tags);
    let (stat_set, flags_ref) = {
        let sel = effect.stat_set_for(calcs);
        let sel = sel.as_ref().expect("stat set selected by createActiveSkill");
        (sel.stat_set, sel.skill_flags.clone())
    };
    let actor = skill.actor();
    let summoned = skill.summon_skill.is_some();

    let inherited_level = inherit_support_granted_level(env, skill);
    {
        let mut flags = flags_ref.borrow_mut();
        if env.mode_buffs.get() {
            flags.insert("buffs");
        }
        if env.mode_combat.get() {
            flags.insert("combat");
        }
        if env.mode_effective.get() {
            flags.insert("effective");
        }
    }

    // `grantedEffect.parts` is absent from the PoE2 data, so there are no multipart skills.
    if let Some(src) = &effect.src_instance {
        if !has_additional_effects(&effect) {
            let mut src = src.borrow_mut();
            src.skill_part = None;
            src.skill_part_calcs = None;
        }
    }

    let shield_attack = flags_ref.borrow().has("shieldAttack");
    if (skill.has_type(SkillType::RequiresShield) || shield_attack)
        && !summoned
        && actor.item("Weapon 2").is_none_or(|i| i.item_type != "Shield")
    {
        flags_ref.borrow_mut().insert("disable");
        *skill.disable_reason.borrow_mut() = Some("This skill requires a Shield".into());
    }

    skill.weapon1_flags.set(0);
    skill.weapon2_flags.set(0);
    let skill_mod_list = ModStore::new_list(Some(actor.mod_db()));
    *skill.skill_mod_list.borrow_mut() = Some(skill_mod_list.clone());
    *skill.base_skill_mod_list.borrow_mut() = Some(skill_mod_list.clone());

    if shield_attack {
        flags_ref.borrow_mut().insert("weapon2Attack");
        skill.weapon2_flags.set(0);
    } else {
        set_weapon_flags(skill, &mut flags_ref.borrow_mut(), gem_tags);
    }

    let instance_stats = stat_set.map(|set| build_skill_instance_stats(SkillInstance::from(&*effect), granted, set, env.use_alt_gem_quality_stats.get()));
    for (stat, value) in instance_stats.iter().flatten() {
        if *value == 0.0 {
            continue;
        }
        let Some(map) = pob_data::global().stat_map_entry(granted, None, stat) else { continue };
        if let Some(flag) = map.opt_str("skillFlag") {
            flags_ref.borrow_mut().insert(flag);
        }
    }

    let (mod_flags, keyword_flags) = skill_flag_sets(skill, &mut flags_ref.borrow_mut());

    if flags_ref.borrow().has("totem") {
        set_totem_data(skill);
    }

    let effective_range = env.config_input().value("enemyDistance").clone();
    let effective_range = if effective_range.is_nil() { env.config_placeholder().value("enemyDistance").clone() } else { effective_range };
    let skill_cfg = ModCfg {
        flags: mod_flags | skill.weapon1_flags.get(),
        keyword_flags,
        skill_name: Some(granted.name.strip_prefix("Vaal ").unwrap_or(&granted.name).to_string()),
        summon_skill_name: skill.summon_skill().map(|s| s.granted_effect().name.clone()),
        skill_gem: effect.gem_data,
        skill_granted_effect_id: Some(granted.id.clone()),
        skill_part: skill.skill_part.get(),
        skill_types: Some(skill.skill_types.clone()),
        skill_cond: SkillCond::new(),
        skill_dist: if env.mode_effective.get() { effective_range.as_num() } else { None },
        slot_name: skill.slot_name.borrow().clone(),
        ..Default::default()
    };
    if flags_ref.borrow().has("weapon1Attack") {
        *skill.weapon1_cfg.borrow_mut() = Some(hand_cfg(&skill_cfg, "MainHandAttack", mod_flags | skill.weapon1_flags.get()));
    }
    if flags_ref.borrow().has("weapon2Attack") {
        *skill.weapon2_cfg.borrow_mut() = Some(hand_cfg(&skill_cfg, "OffHandAttack", mod_flags | skill.weapon2_flags.get()));
    }
    *skill.skill_cfg.borrow_mut() = skill_cfg;

    if let Some(minion_data) = actor.minion_data() {
        // `minionData.damageFixup` is absent from the PoE2 data.
        if minion_data.damage != 1.0 {
            let tag = ModTag::new(TagType::SkillName)
                .with("skillNameList", Value::list(["Spectre", "Companion"]))
                .with("partialMatch", true)
                .with("summonSkill", true)
                .with("neg", true);
            let source = format!("{} Damage Multiplier", minion_data.name);
            skill_mod_list.add_mod(Mod::new("AddedDamage", ModType::More, (minion_data.damage - 1.0) * 100.0).with_flags(ModFlag::Attack).with_source(source).with_tag(tag));
        }
    }
    let cfg = skill.skill_cfg().clone();
    if skill_mod_list.flag(Some(&cfg), &["DisableSkill"]) && !skill_mod_list.flag(Some(&cfg), &["EnableSkill"]) {
        flags_ref.borrow_mut().insert("disable");
        *skill.disable_reason.borrow_mut() = Some("Skills of this type are disabled".into());
    }

    if flags_ref.borrow().has("disable") {
        let mut flags = flags_ref.borrow_mut();
        flags.clear();
        flags.insert("disable");
        drop(flags);
        validate_effect_level(&effect);
        *effect.granted_effect_level.borrow_mut() = Some(granted_effect_level(granted.levels.get(&level_key(effect.level()).unwrap_or(0)), stat_set, effect.level()));
        return;
    }

    add_support_mods(env, skill, &skill_mod_list, &flags_ref);
    add_gem_level_mods(env, skill, &skill_mod_list, inherited_level);

    effect.actor_level.set(actor.minion_data().map(|_| actor.level.get()));
    let extra_stats = ExtraStat::from_values(&skill_mod_list.list(Some(&cfg), &["ExtraSkillStat"]));
    merge_skill_instance_mods(env, &skill_mod_list, &effect, stat_set, &extra_stats);
    let mut level = granted_effect_level(granted.levels.get(&level_key(effect.level()).unwrap_or(0)), stat_set, effect.level());
    if effect.src_instance.as_ref().is_some_and(|s| s.borrow().no_reservation) {
        for resource in ["mana", "life", "spirit"] {
            level.set(format!("{resource}ReservationFlat"), 0.0);
            level.set(format!("{resource}ReservationPercent"), 0.0);
        }
    }
    *effect.granted_effect_level.borrow_mut() = Some(level.clone());
    apply_level_data(skill, &skill_mod_list, &level);

    for value in skill_mod_list.list(Some(&cfg), &["ExtraSkillMod"]) {
        let Some(m) = value.get("mod").as_mod() else { continue };
        let m = Rc::new(m.clone());
        skill_mod_list.add_mod(m.clone());
        skill.extra_skill_mod_list.borrow_mut().push(m);
    }

    apply_extra_empower_mods(skill);
    apply_mine_and_stage_counts(env, skill, &skill_mod_list, &mut flags_ref.borrow_mut());
    apply_hollow_palm(skill, &skill_mod_list);

    for value in env.mod_db.list(Some(&cfg), &["SkillData"]).into_iter().chain(skill_mod_list.list(Some(&cfg), &["SkillData"])) {
        let Some(key) = value.get("key").as_str() else { continue };
        skill.skill_data.borrow_mut().set(key, value.get("value").clone());
    }

    create_minion(env, skill, &mut flags_ref.borrow_mut());
    separate_global_effects(skill, &skill_mod_list);
    if !skill.buff_list.borrow().is_empty() {
        env.aux_skill_list.borrow_mut().push(skill.clone());
    }
}

/// Active skills granted by support gems inherit the level of the skill the support
/// instance applies to. Returns that level.
fn inherit_support_granted_level(env: &Env, skill: &SkillRef) -> Option<f64> {
    let effect = &skill.active_effect;
    if !effect.gem_is_support() {
        return None;
    }
    for other in env.player.active_skills() {
        let other_effect = &other.active_effect;
        if Rc::ptr_eq(other_effect, effect) || !other.same_group(skill) || other_effect.gem_is_support() {
            continue;
        }
        let applied = other.effect_list.borrow().iter().any(|support| {
            support.granted_effect.support
                && match (&support.src_instance, &effect.src_instance) {
                    (Some(a), Some(b)) => Rc::ptr_eq(a, b),
                    (None, None) => true,
                    _ => false,
                }
        });
        if applied {
            let level = other_effect.level();
            effect.level.set(level);
            skill.set_data("inheritsGemLevel", true);
            return Some(level);
        }
    }
    None
}

fn has_additional_effects(effect: &crate::model::SkillEffect) -> bool {
    effect.gem_data.is_some_and(|g| !g.additional_granted_effects.is_empty())
}

/// The weapon part of `buildActiveSkillModList`: which hands the skill attacks with.
/// `SkillType.MainHandOnly` and `DualWieldRequiresDifferentTypes` don't exist in the
/// PoE2 data, so the Lua checks on them are always false and omitted.
fn set_weapon_flags(skill: &ActiveSkill, flags: &mut SkillFlags, gem_tags: Option<&BTreeSet<String>>) {
    let actor = skill.actor();
    let granted = skill.granted_effect();
    let summoned = skill.summon_skill.is_some();
    let mut weapon_types: Vec<&BTreeSet<String>> = granted.weapon_types.iter().collect();
    for support in skill.effect_list.borrow().iter() {
        if support.granted_effect.support {
            if let Some(types) = &support.granted_effect.weapon_types {
                weapon_types.push(types);
            }
        }
    }
    let wd1 = actor.weapon_data1();
    let (mut weapon1_flags, mut weapon1_info) = get_weapon_flags(&wd1.borrow(), &weapon_types, gem_tags);
    if weapon1_flags.is_none() && summoned {
        let none = weapon_type_info("None");
        weapon1_flags = none.map(|i| i.flag);
        weapon1_info = none;
    }
    let attack = flags.has("attack") || flags.has("dotFromAttack");
    if let Some(weapon1_flags) = weapon1_flags {
        if attack {
            skill.weapon1_flags.set(if flags.has("unarmed") { ModFlag::Unarmed } else { weapon1_flags });
            flags.insert("weapon1Attack");
            let melee = weapon1_info.is_some_and(|i| i.melee);
            if melee && flags.has("melee") {
                flags.remove("projectile");
            } else if !melee && flags.has("projectile") {
                flags.remove("melee");
            }
        }
    } else if (skill.has_type(SkillType::DualWieldOnly) || flags.has("forceMainHand") || weapon1_info.is_some()) && !summoned {
        flags.insert("disable");
        *skill.disable_reason.borrow_mut() = Some("Main Hand weapon is not usable with this skill".into());
    }
    if !flags.has("forceMainHand") {
        let wd2 = actor.weapon_data2();
        let (weapon2_flags, weapon2_info) = get_weapon_flags(&wd2.borrow(), &weapon_types, gem_tags);
        if let Some(weapon2_flags) = weapon2_flags {
            if flags.has("attack") || flags.has("dotFromAttack") {
                skill.weapon2_flags.set(if flags.has("unarmed") { ModFlag::Unarmed } else { weapon2_flags });
                flags.insert("weapon2Attack");
            }
        } else if (skill.has_type(SkillType::DualWieldOnly) || weapon2_info.is_some()) && !summoned {
            flags.insert("disable");
            skill.disable_reason.borrow_mut().get_or_insert_with(|| "Off Hand weapon is not usable with this skill".into());
        } else if flags.has("disable") {
            skill.disable_reason.borrow_mut().get_or_insert_with(|| "No usable weapon equipped".into());
        }
    }
    if flags.has("attack") {
        let both = flags.has("weapon1Attack") && flags.has("weapon2Attack");
        flags.set("bothWeaponAttack", both);
    }
}

/// The skill's mod flags and keyword flags, and the flags derived alongside them.
fn skill_flag_sets(skill: &ActiveSkill, flags: &mut SkillFlags) -> (u64, u64) {
    let mut mod_flags = 0;
    if flags.has("hit") {
        mod_flags |= ModFlag::Hit;
    }
    if flags.has("attack") || flags.has("nonWeaponAttack") {
        mod_flags |= ModFlag::Attack;
    } else if flags.has("thorns") {
        mod_flags |= ModFlag::Thorns;
    } else {
        mod_flags |= ModFlag::Cast;
        if flags.has("spell") {
            mod_flags |= ModFlag::Spell;
        }
    }
    if flags.has("melee") {
        mod_flags |= ModFlag::Melee;
    } else if flags.has("projectile") {
        mod_flags |= ModFlag::Projectile;
        flags.insert("chaining");
    }
    if flags.has("area") {
        mod_flags |= ModFlag::Area;
    }

    let mut keyword_flags = 0;
    if flags.has("hit") {
        keyword_flags |= KeywordFlag::Hit;
    }
    let type_keywords = [
        (SkillType::Aura, KeywordFlag::Aura),
        (SkillType::AppliesCurse, KeywordFlag::Curse),
        (SkillType::Warcry, KeywordFlag::Warcry),
        (SkillType::Movement, KeywordFlag::Movement),
        (SkillType::Vaal, KeywordFlag::Vaal),
        (SkillType::Lightning, KeywordFlag::Lightning),
        (SkillType::Cold, KeywordFlag::Cold),
        (SkillType::Fire, KeywordFlag::Fire),
        (SkillType::Chaos, KeywordFlag::Chaos),
        (SkillType::Physical, KeywordFlag::Physical),
    ];
    for (ty, keyword) in type_keywords {
        if skill.has_type(ty) {
            keyword_flags |= keyword;
        }
    }
    if flags.has("weapon1Attack") && skill.weapon1_flags.get() & ModFlag::Bow != 0 {
        keyword_flags |= KeywordFlag::Bow;
    }
    if flags.has("brand") {
        keyword_flags |= KeywordFlag::Brand;
    }
    if flags.has("arrow") {
        keyword_flags |= KeywordFlag::Arrow;
    }
    if flags.has("totem") {
        keyword_flags |= KeywordFlag::Totem;
    } else if flags.has("trap") {
        keyword_flags |= KeywordFlag::Trap;
    } else if flags.has("mine") {
        keyword_flags |= KeywordFlag::Mine;
    } else if !skill.has_type(SkillType::Triggered) {
        flags.insert("selfCast");
    }
    if skill.has_type(SkillType::Attack) {
        keyword_flags |= KeywordFlag::Attack;
    }
    if skill.has_type(SkillType::Spell) && !flags.has("cast") {
        keyword_flags |= KeywordFlag::Spell;
    }
    (mod_flags, keyword_flags)
}

/// Totem base stats, totem level and totem id.
fn set_totem_data(skill: &ActiveSkill) {
    let base = totem_base_stats(skill);
    let complete = base.complete();
    *skill.totem_base.borrow_mut() = complete;
    let data = pob_data::global();
    let totem_level = base
        .skill_level
        .and_then(level_key)
        .and_then(|l| data.misc.get("minionLevelTable").map(|t| t.idx(l as usize)).and_then(Value::as_num))
        .unwrap_or(1.0);
    skill.set_data("totemLevel", totem_level);
    let granted = skill.granted_effect();
    let id = granted.skill_totem_id.or_else(|| complete.and_then(|b| b.granted_effect.skill_totem_id)).unwrap_or(match granted.color {
        Some(2) => 2.0,
        Some(3) => 3.0,
        _ => 1.0,
    });
    skill.skill_totem_id.set(Some(id));
}

/// `copyTable(activeSkill.skillCfg, true)` with `skillCond` falling back to the skill's.
fn hand_cfg(skill_cfg: &ModCfg, cond: &str, flags: u64) -> ModCfg {
    let mut cfg = skill_cfg.clone();
    cfg.skill_cond = SkillCond::with_fallbacks(HashMap::from([(cond.to_string(), true)]), vec![skill_cfg.skill_cond.clone()]);
    cfg.flags = flags;
    cfg
}

/// Support gem mods, level data and trigger bookkeeping.
fn add_support_mods(env: &Env, skill: &ActiveSkill, mod_list: &StoreRef, flags: &SkillFlagsRef) {
    let data = pob_data::global();
    let effects = skill.effect_list.borrow().clone();
    for support in effects.iter().filter(|e| e.granted_effect.support) {
        merge_skill_instance_mods(env, mod_list, support, None, &[]);
        let granted = support.granted_effect;
        let source = granted.mod_source.clone();
        if granted.id == "SupportMetaTotemSpellTotemPlayer" {
            if let Some(totem_effect) = support.gem_data.and_then(|g| data.gem_effect(g)) {
                if let Some(set) = totem_effect.stat_sets.first() {
                    let stats = build_skill_instance_stats(SkillInstance::from(&**support), totem_effect, set, env.use_alt_gem_quality_stats.get());
                    let value = stats.get("base_number_of_totems_allowed").map_or(Value::Nil, |v| Value::Num(*v));
                    mod_list.add_mod(Mod::new("ActiveTotemLimit", ModType::Base, value).with_source(format!("Skill:{}", totem_effect.id)));
                }
            }
        }
        let Some(level) = level_key(support.level()).and_then(|l| granted.levels.get(&l)) else { continue };
        let more = |name: &str, value: Option<f64>| {
            if let Some(v) = value {
                mod_list.add_mod(Mod::new(name, ModType::More, v).with_source(source.clone()));
            }
        };
        more("SupportManaMultiplier", level.mana_multiplier);
        more("ReservationMultiplier", level.reservation_multiplier);
        if let Some(v) = level.spirit_reservation_flat {
            mod_list.add_mod(Mod::new("ExtraSpirit", ModType::Base, v).with_source(source.clone()));
        }
        if let Some(v) = level.cooldown {
            mod_list.add_mod(Mod::new("CooldownRecovery", ModType::Base, v).with_source(source.clone()));
        }
        // `addSkillTypes` is always a table, so only the disable flag gates this.
        if !flags.borrow().has("disable") && granted.is_trigger {
            let mut triggered_by = skill.triggered_by.borrow_mut();
            if triggered_by.is_some() {
                flags.borrow_mut().insert("disable");
                *skill.disable_reason.borrow_mut() = Some("This skill is supported by more than one trigger".into());
            } else {
                *triggered_by = Some(support.clone());
            }
        }
        if !granted.hidden {
            mod_list.add_mod(Mod::new("Multiplier:SupportCount", ModType::Base, 1.0).with_source("Support Count"));
        }
        more("PvpDamageMultiplier", level.pvp_damage_multiplier);
        if let Some(v) = level.stored_uses {
            skill.set_data("storedUses", v);
        }
    }
}

/// `GemLevel`, `GemQuality`, corruption and gem property mods.
fn add_gem_level_mods(env: &Env, skill: &SkillRef, mod_list: &StoreRef, inherited_level: Option<f64>) {
    let effect = &skill.active_effect;
    let src = effect.src_instance.as_ref().map(|s| s.borrow().clone());
    let max_level = inherited_level.or(src.as_ref().map(|s| s.level)).unwrap_or(effect.level());
    let max_level_source = if inherited_level.is_some() { "Inherited Max Level" } else { "Max Level" };
    mod_list.add_mod(Mod::new("GemLevel", ModType::Base, max_level).with_source(max_level_source));
    let quality = src.as_ref().map_or(effect.quality(), |s| s.quality);
    mod_list.add_mod(Mod::new("GemQuality", ModType::Base, quality).with_source("Gem Quality"));
    if let Some(src) = &src {
        let granted = effect.granted_effect;
        let granted_skill = src.from_item || src.from_tree || crate::data_patch::from_item(granted) || granted.from_tree;
        if src.corrupted && !granted_skill {
            mod_list.add_mod(Mod::new("GemCorruptionLevel", ModType::Base, src.corrupt_level).with_source("Corruption"));
            skill.skill_cfg().skill_cond.set("GemCorrupted", true);
        }
    }
    for property in source_gem_property_info(env, skill).iter() {
        let value = &property.value;
        if value.get("keyword").as_str() != Some("grants_active_skill") {
            continue;
        }
        let (Some(key), Some(amount)) = (value.get("key").as_str(), value.get("value").as_num()) else { continue };
        effect.add_property(key, amount);
        let gem_tag = property.m.tags.first().filter(|t| t.ty == TagType::GemTag).cloned();
        let mut m = Mod::new(format!("GemSupport{}", capitalise_first(key)), ModType::Base, amount);
        m.source = property.m.source.clone();
        m.tags.extend(gem_tag);
        mod_list.add_mod(m);
    }
    for property in effect.gem_property_info.borrow().iter().flatten() {
        let value = &property.value;
        let key = value.get("key").as_str().unwrap_or("");
        let mut m = Mod::new(format!("GemGlobal{}", capitalise_first(key)), ModType::Base, value.get("value").clone());
        m.source = property.m.source.clone();
        m.tags.extend(property.m.tags.first().cloned());
        mod_list.add_mod(m);
    }
}

/// `getSourceGemPropertyInfo`: `SupportedGemProperty` mods of the supports applied to
/// the skill's gem, cached per gem instance.
fn source_gem_property_info(env: &Env, skill: &SkillRef) -> Rc<Vec<Tabulated>> {
    let effect = &skill.active_effect;
    let (Some(src), Some(gem)) = (&effect.src_instance, effect.gem_data) else { return Rc::default() };
    if gem.tags.contains("support") {
        return Rc::default();
    }
    if let Some((_, cached)) = env.source_gem_property_info.borrow().iter().find(|(g, _)| Rc::ptr_eq(g, src)) {
        return cached.clone();
    }
    let mod_list = ModStore::new_list(Some(skill.actor().mod_db()));
    let mut support_count = 0.0;
    for support in &skill.support_list {
        if support.is_supporting(src) {
            merge_skill_instance_mods(env, &mod_list, support, None, &[]);
            if !support.granted_effect.hidden {
                support_count += 1.0;
            }
        }
    }
    mod_list.add_mod(Mod::new("Multiplier:SupportCount", ModType::Base, support_count).with_source("Support Count"));
    let cfg = ModCfg {
        skill_name: Some(gem.name.clone()),
        skill_gem: Some(gem),
        slot_name: skill.slot_name.borrow().clone(),
        ..Default::default()
    };
    let info = Rc::new(mod_list.tabulate(Some(ModType::List), Some(&cfg), &["SupportedGemProperty"]));
    env.source_gem_property_info.borrow_mut().push((src.clone(), info.clone()));
    info
}

/// `copyTable(grantedEffect.levels[level])` overlaid with the stat set's level.
pub fn granted_effect_level(level: Option<&SkillLevel>, stat_set: Option<&StatSet>, level_num: f64) -> Table {
    let mut t = level.map(skill_level_table).unwrap_or_default();
    if let Some(set_level) = stat_set.and_then(|s| level_key(level_num).and_then(|l| s.levels.get(&l))) {
        overlay_stat_set_level(&mut t, set_level);
    }
    t
}

fn skill_level_table(level: &SkillLevel) -> Table {
    let mut t = Table::new();
    t.set("levelRequirement", level.level_requirement);
    let opt = |t: &mut Table, k: &str, v: Option<f64>| {
        if let Some(v) = v {
            t.set(k, v);
        }
    };
    opt(&mut t, "spiritReservationFlat", level.spirit_reservation_flat);
    opt(&mut t, "cooldown", level.cooldown);
    opt(&mut t, "storedUses", level.stored_uses);
    opt(&mut t, "baseMultiplier", level.base_multiplier);
    opt(&mut t, "critChance", level.crit_chance);
    opt(&mut t, "attackSpeedMultiplier", level.attack_speed_multiplier);
    opt(&mut t, "PvPDamageMultiplier", level.pvp_damage_multiplier);
    opt(&mut t, "manaMultiplier", level.mana_multiplier);
    opt(&mut t, "reservationMultiplier", level.reservation_multiplier);
    opt(&mut t, "attackTime", level.attack_time);
    opt(&mut t, "damageEffectiveness", level.damage_effectiveness);
    if !level.cost.is_empty() {
        let mut cost = Table::new();
        for (k, v) in &level.cost {
            cost.set(k.clone(), *v);
        }
        t.set("cost", cost);
    }
    t
}

fn overlay_stat_set_level(t: &mut Table, level: &StatSetLevel) {
    t.seq = level.values.iter().map(|v| Value::Num(*v)).collect();
    t.set("actorLevel", level.actor_level);
    if !level.stat_interpolation.is_empty() {
        t.set("statInterpolation", Value::list(level.stat_interpolation.iter().copied()));
    }
    if let Some(v) = level.base_multiplier {
        t.set("baseMultiplier", v);
    }
    if let Some(v) = level.crit_chance {
        t.set("critChance", v);
    }
    for (k, v) in &level.extra {
        t.set(k.clone(), v.clone());
    }
}

/// Mods and skill data from the granted effect level.
fn apply_level_data(skill: &ActiveSkill, mod_list: &StoreRef, level: &Table) {
    let source = skill.granted_effect().mod_source.clone();
    if let Some(v) = level.opt_num("reservationMultiplier") {
        mod_list.add_mod(Mod::new("ReservationMultiplier", ModType::More, v).with_source(source.clone()));
    }
    skill.set_data("CritChance", level.value("critChance").clone());
    if let Some(v) = level.opt_num("damageMultiplier") {
        mod_list.add_mod(Mod::new("Damage", ModType::More, v).with_source(source.clone()).with_flags(ModFlag::Attack));
    }
    for key in ["attackTime", "attackSpeedMultiplier", "cooldown", "storedUses", "soulPreventionDuration"] {
        if level.has(key) {
            skill.set_data(key, level.value(key).clone());
        }
    }
    if let Some(v) = level.opt_num("PvPDamageMultiplier") {
        mod_list.add_mod(Mod::new("PvpDamageMultiplier", ModType::More, v).with_source(source));
    }
}

/// Active mine and stage multipliers.
fn apply_mine_and_stage_counts(env: &Env, skill: &ActiveSkill, mod_list: &StoreRef, flags: &mut SkillFlags) {
    let effect = &skill.active_effect;
    let calcs = env.is_calcs();
    let resets = effect.src_instance.as_ref().filter(|_| !has_additional_effects(effect));
    if flags.has("mine") {
        let count = effect.src_instance.as_ref().and_then(|s| {
            let s = s.borrow();
            if calcs { s.skill_mine_count_calcs } else { s.skill_mine_count }
        });
        skill.active_mine_count.set(count);
        if let Some(count) = count.filter(|c| *c > 0.0) {
            mod_list.add_mod(Mod::new("Multiplier:ActiveMineCount", ModType::Base, count).with_source("Base"));
            let enemy_db = env.enemy.mod_db();
            let current = enemy_db.multipliers.borrow().get("ActiveMineCount").copied().unwrap_or(0.0);
            enemy_db.set_multiplier("ActiveMineCount", count.max(current));
        }
    } else if let Some(src) = resets {
        let mut src = src.borrow_mut();
        src.skill_mine_count_calcs = None;
        src.skill_mine_count = None;
    }

    let name = skill.granted_effect().name.split_whitespace().collect::<String>();
    let cfg = skill.skill_cfg().clone();
    let max_stages = mod_list.sum(ModType::Base, Some(&cfg), &[&format!("Multiplier:{name}MaxStages")]);
    if max_stages > 0.0 {
        flags.insert("multiStage");
        let selected = effect.src_instance.as_ref().and_then(|s| {
            let s = s.borrow();
            if calcs { s.skill_stage_count_calcs } else { s.skill_stage_count }
        });
        let minimum = 1.0 + mod_list.sum(ModType::Base, Some(&cfg), &[&format!("Multiplier:{name}MinimumStage")]);
        let mut stages = selected.unwrap_or(1.0).max(minimum);
        if stages > 0.0 {
            mod_list.add_mod(Mod::new(format!("Multiplier:{name}Stage"), ModType::Base, max_stages.min(stages)).with_source("Base"));
            stages -= 1.0;
            mod_list.add_mod(Mod::new(format!("Multiplier:{name}StageAfterFirst"), ModType::Base, (max_stages - 1.0).min(stages)).with_source("Base"));
        }
        skill.active_stage_count.set(Some(stages));
    } else if let Some(src) = resets {
        // `grantedEffect.parts` is absent, so no skill can have a potential stage.
        let mut src = src.borrow_mut();
        src.skill_stage_count_calcs = None;
        src.skill_stage_count = None;
    }
}

/// Hollow Palm Technique added phys for skills that would use a Quarterstaff.
fn apply_hollow_palm(skill: &ActiveSkill, mod_list: &StoreRef) {
    let actor = skill.actor();
    if !actor.mod_db().condition("HollowPalm") {
        return;
    }
    let granted = skill.granted_effect();
    let weapon_type = |t: &str| granted.weapon_types.as_ref().is_some_and(|w| w.contains(t));
    let cfg = skill.skill_cfg().clone();
    if mod_list.flag(None, &["UseFacebreakerItemDamage"]) && weapon_type("One Hand Mace") {
        return;
    }
    if !weapon_type("Staff") && !mod_list.flag(Some(&cfg), &["UseHollowPalmDamage"]) {
        return;
    }
    let level = level_key(skill.active_effect.level()).unwrap_or(1) as usize;
    let entry = pob_data::global().misc.get("hollowPalmAddedPhys").map(|t| t.idx(level).clone()).unwrap_or_default();
    let tag = ModTag::new(TagType::Condition).with("var", "HollowPalm");
    for (name, index) in [("PhysicalMin", 1), ("PhysicalMax", 2)] {
        let value = entry.idx(index).clone();
        mod_list.add_mod(Mod::new(name, ModType::Base, value).with_source("Hollow Palm Technique").with_flags(ModFlag::Attack).with_tag(tag.clone()));
    }
}

fn capitalise_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if c.is_ascii_lowercase() => c.to_ascii_uppercase().to_string() + chars.as_str(),
        Some(c) => c.to_string() + chars.as_str(),
        None => String::new(),
    }
}
