//! One entry of a player skill's `buffList`: buffs, guards, warcries, auras, debuffs,
//! curses and links, merged into the combined buff tables and the party exports.

use std::collections::BTreeSet;
use std::rc::Rc;

use pob_core::{Mod, ModType, SkillType, Value};

use super::actor::{determine_curse_priority, merge_buff};
use super::{Ctx, Curse, compact, scaled, scaled_with, src_mod, summed_extra_mods, to_refs};
use crate::breakdown::fmt;
use crate::calc_tools::mod_mult;
use crate::mod_store::{ModCfg, ModRef, ModStore, StoreRef};
use crate::model::{Buff, ExportedBuff, SkillRef};
use crate::offence::{calc_skill_cooldown, calc_skill_duration};

/// Records `activeSkill.<key> = true` (`buffSkill`, `minionBuffSkill`, ...).
pub(super) fn set_skill_mark(skill: &SkillRef, key: &str) {
    skill.extra.borrow_mut().set(key, true);
}

/// `skillCfg` when the buff is an active skill buff (`buff.activeSkillBuff and skillCfg`).
fn buff_cfg(buff: &Buff, cfg: &ModCfg) -> Option<ModCfg> {
    buff.active_skill_buff.then(|| cfg.clone())
}

/// One entry of a player skill's `buffList`.
pub(super) fn apply_skill_buff(ctx: &mut Ctx, skill: &SkillRef, buff: &Buff, warcry_list: &mut BTreeSet<String>) {
    let skill_list = skill.skill_mod_list();
    let skill_cfg = skill.skill_cfg().clone();
    if let Some(cond) = &buff.cond
        && !skill_list.get_condition(cond, Some(&skill_cfg), false)
    {
        return;
    }
    if let Some(cond) = &buff.enemy_cond
        && !ctx.enemy_db.get_condition(cond, None, false)
    {
        return;
    }
    match buff.ty.as_str() {
        "Buff" => buff_buff(ctx, skill, buff),
        "Guard" => guard_buff(ctx, skill, buff),
        "Warcry" => warcry_buff(ctx, skill, buff, warcry_list),
        "Aura" => aura_buff(ctx, skill, buff),
        "Debuff" | "AuraDebuff" => debuff_buff(ctx, skill, buff),
        "Curse" | "CurseBuff" => curse_buff(ctx, skill, buff),
        "Link" => link_buff(ctx, skill, buff),
        _ => {}
    }
}

fn buff_buff(ctx: &mut Ctx, skill: &SkillRef, buff: &Buff) {
    let env = ctx.env;
    if !env.mode_buffs.get() || (ctx.skill_flag(skill, "totem") && !buff.allow_totem_buff) {
        return;
    }
    let skill_list = skill.skill_mod_list();
    let cfg = buff_cfg(buff, &skill.skill_cfg());
    let cfg = cfg.as_ref();
    let mod_store = if buff.active_skill_buff { skill_list.clone() } else { ctx.mod_db.clone() };
    let effect_name = format!("{}Effect", compact(&buff.name));
    if !buff.apply_not_player {
        set_skill_mark(skill, "buffSkill");
        ctx.mod_db.set_condition(format!("AffectedBy{}", compact(&buff.name)), true);
        let inc = mod_store.sum(ModType::Inc, cfg, &["BuffEffect", "BuffEffectOnSelf", "BuffEffectOnPlayer"])
            + skill_list.sum(ModType::Inc, cfg, &[&effect_name]);
        let more = mod_store.more(cfg, &["BuffEffect", "BuffEffectOnSelf"]) * mod_mult(&mod_store, cfg, &["Magnitude"]);
        let src = scaled(&buff.mod_list, (1.0 + inc / 100.0) * more);
        merge_buff(&src, &mut ctx.buffs, &buff.name);
        if skill.data_flag("thisIsNotABuff") {
            ctx.not_buff.insert(buff.name.clone());
        }
    }
    if let Some(exports) = &mut ctx.exports
        && (buff.apply_allies || skill_list.flag(None, &["BuffAppliesToAllies"]) || skill_list.flag(None, &["BuffAppliesToPartyMembers"]))
    {
        let inc = mod_store.sum(ModType::Inc, cfg, &["BuffEffect"]) + skill_list.sum(ModType::Inc, cfg, &[&effect_name]);
        let more = mod_store.more(cfg, &["BuffEffect"]) * mod_mult(&mod_store, cfg, &["Magnitude"]);
        exports.push_other_effect(&buff.name, (1.0 + inc / 100.0) * more, &buff.mod_list);
    }
    let Some(minion) = ctx.minion() else { return };
    let hostile = minion.minion.as_ref().is_some_and(|m| m.hostile);
    let applies = buff.apply_minions
        || buff.apply_allies
        || (skill_list.flag(None, &["BuffAppliesToAllies"]) && !minion.mod_db().flag(None, &["HiddenMonster"]));
    if hostile || !applies {
        return;
    }
    set_skill_mark(skill, "minionBuffSkill");
    minion.mod_db().set_condition(format!("AffectedBy{}", compact(&buff.name)), true);
    let inc = mod_store.sum(ModType::Inc, cfg, &["BuffEffect"]) + minion.mod_db().sum(ModType::Inc, None, &["BuffEffectOnSelf"]);
    let more = mod_store.more(cfg, &["BuffEffect"]) * minion.mod_db().more(None, &["BuffEffectOnSelf"]) * mod_mult(&mod_store, cfg, &["Magnitude"]);
    let src = scaled(&buff.mod_list, (1.0 + inc / 100.0) * more);
    merge_buff(&src, &mut ctx.minion_buffs, &buff.name);
}

fn guard_buff(ctx: &mut Ctx, skill: &SkillRef, buff: &Buff) {
    let env = ctx.env;
    if !env.mode_buffs.get() || (ctx.skill_flag(skill, "totem") && !buff.allow_totem_buff) || buff.apply_not_player {
        return;
    }
    let cfg = buff_cfg(buff, &skill.skill_cfg());
    let cfg = cfg.as_ref();
    let mod_store = if buff.active_skill_buff { skill.skill_mod_list() } else { ctx.mod_db.clone() };
    set_skill_mark(skill, "buffSkill");
    let inc = mod_store.sum(ModType::Inc, cfg, &["BuffEffect", "BuffEffectOnSelf", "BuffEffectOnPlayer"]);
    let more = mod_store.more(cfg, &["BuffEffect", "BuffEffectOnSelf"]) * mod_mult(&mod_store, cfg, &["Magnitude"]);
    let src = scaled(&buff.mod_list, (1.0 + inc / 100.0) * more);
    merge_buff(&src, &mut ctx.guards, &buff.name);
}

/// `warcryBuff[1].warcryPowerBonus`: the Lua stores it on the mod's first tag; it is
/// computed here instead (`nil` when the tag isn't a scaling warcry tag).
fn warcry_power_bonus(m: &Mod, warcry_power: f64) -> Option<f64> {
    let tag = m.tags.first()?;
    if tag.str("effectType") != Some("Warcry") {
        return None;
    }
    let div = tag.num("div")?;
    let power = tag.num("limit").map_or(warcry_power, |limit| warcry_power.min(limit));
    Some((power / div).floor())
}

/// `srcList:ScaleAddList({warcryBuff}, mult * bonus)` for each mod of a warcry.
fn scaled_warcry(mods: &[ModRef], mult: f64, bonuses: &[Option<f64>]) -> Vec<ModRef> {
    let list = ModStore::new_list(None);
    for (m, bonus) in mods.iter().zip(bonuses) {
        list.scale_add_list(std::slice::from_ref(m), mult * bonus.unwrap_or(1.0), false);
    }
    list.mods()
}

fn warcry_buff(ctx: &mut Ctx, skill: &SkillRef, buff: &Buff, warcry_list: &mut BTreeSet<String>) {
    let env = ctx.env;
    if !env.mode_buffs.get() {
        return;
    }
    let mod_db = ctx.mod_db.clone();
    let skill_list = skill.skill_mod_list();
    let skill_cfg = skill.skill_cfg().clone();
    let cfg = Some(&skill_cfg);
    let mod_store = skill_list.clone();
    let main_cfg = ctx.main_cfg();
    let warcry_power = mod_db.override_num(None, &["WarcryPower"]).unwrap_or_else(|| {
        (mod_db.sum(ModType::Base, None, &["WarcryPower"]) * (1.0 + mod_db.sum(ModType::Inc, None, &["WarcryPower"]) / 100.0))
            .max(mod_db.sum(ModType::Base, None, &["MinimumWarcryPower"]))
    });
    let power_cap = skill_list.sum(ModType::Base, None, &["WarcryPowerCap"]);
    let power_per = skill_list.sum(ModType::Base, None, &["WarcryPowerPer"]);
    let base_empowers = (warcry_power.min(power_cap) / power_per).floor();
    let warcry_name = buff.name.replace(" Cry", "").replace("'s", "").replace(' ', "");
    let base_empowers = mod_store.sum(ModType::Base, Some(&main_cfg), &[&format!("{warcry_name}EmpoweredAttacks")]) + base_empowers;
    if base_empowers > 0.0 {
        let extra_empowers = mod_store.sum(ModType::Base, None, &["ExtraEmpoweredAttacks"]);
        let empower_multiplier = mod_store.more(None, &["ExtraEmpoweredAttacks"]);
        let total_empowers = (base_empowers + extra_empowers) * empower_multiplier;
        env.player.mod_db().add_mod(Mod::new(format!("Num{warcry_name}Empowers"), ModType::Base, total_empowers));
        if warcry_list.insert(buff.name.clone()) {
            env.player.mod_db().add_mod(src_mod("Multiplier:EmpoweringWarcryCount", ModType::Base, 1.0, &buff.name));
        }
        if let Some(breakdown) = &ctx.breakdown {
            breakdown.borrow_mut().set_lines(
                format!("{warcry_name}EmpoweringWarcryCount"),
                vec![
                    fmt("(%d / %d) ^8(Power / per = base)", &[warcry_power.min(power_cap).into(), power_per.into()]),
                    fmt(
                        "= ((%.2f + %.2f) x %.2f) ^8((base + extra) x more)",
                        &[base_empowers.into(), extra_empowers.into(), empower_multiplier.into()],
                    ),
                    fmt("= %.2f", &[total_empowers.into()]),
                ],
            );
        }
    }
    if skill_list.flag(None, &["CannotShareWarcryBuffs"]) {
        return;
    }
    let bonuses: Vec<Option<f64>> = buff.mod_list.iter().map(|m| warcry_power_bonus(m, warcry_power)).collect();
    let skill_data = skill.skill_data.borrow().clone();
    let full_duration = calc_skill_duration(&mod_store, &skill_cfg, &skill_data, env, &ctx.enemy_db);
    let actual_cooldown = calc_skill_cooldown(&mod_store, &skill_cfg, &skill_data).cooldown;
    let uptime = if mod_db.flag(None, &["Condition:WarcryMaxHit"]) { 1.0 } else { (full_duration / actual_cooldown).min(1.0) };
    let rallying = skill.granted_effect().name == "Rallying Cry";
    let extra_warcry_mods = ModStore::new_list(None);
    if !mod_db.flag(None, &["CannotGainWarcryBuffs"]) && !buff.apply_not_player {
        set_skill_mark(skill, "buffSkill");
        mod_db.set_condition(format!("AffectedBy{warcry_name}"), true);
        let inc = mod_store.sum(ModType::Inc, cfg, &["BuffEffect", "BuffEffectOnSelf", "BuffEffectOnPlayer"]);
        let more = mod_store.more(cfg, &["BuffEffect", "BuffEffectOnSelf"]) * mod_mult(&mod_store, cfg, &["Magnitude"]);
        let src = scaled_warcry(&buff.mod_list, (1.0 + inc / 100.0) * more * uptime, &bonuses);
        merge_buff(&src, &mut ctx.buffs, &buff.name);
    }
    if let Some(minion) = ctx.minion().filter(|m| !m.mod_db().flag(None, &["HiddenMonster"])) {
        let minion_db = minion.mod_db();
        set_skill_mark(skill, "minionBuffSkill");
        minion_db.set_condition(format!("AffectedBy{warcry_name}"), true);
        let inc = skill_list.sum(ModType::Inc, cfg, &["BuffEffect"]) + minion_db.sum(ModType::Inc, cfg, &["BuffEffectOnSelf"]);
        let more = skill_list.more(cfg, &["BuffEffect"]) * minion_db.more(cfg, &["BuffEffectOnSelf"]) * mod_mult(&skill_list, cfg, &["Magnitude"]);
        let mut src = scaled_warcry(&buff.mod_list, (1.0 + inc / 100.0) * more * uptime, &bonuses);
        if rallying {
            let warcry_power_bonus = (warcry_power.min(30.0) / 5.0).floor();
            let weapon_effect =
                (skill_list.sum(ModType::Base, Some(&main_cfg), &["RallyingCryAllyDamageBonusPer5Power"]) * warcry_power_bonus).floor();
            let inc = mod_store.sum(ModType::Inc, cfg, &["BuffEffect"]) + minion_db.sum(ModType::Inc, cfg, &["BuffEffectOnSelf"]);
            let more_mult = 1.0 + skill_list.sum(ModType::Base, Some(&main_cfg), &["RallyingCryMinionDamageBonusMultiplier"]);
            let weapon = env.player.weapon_data1();
            let weapon = weapon.borrow();
            use crate::model::TableExt;
            for damage_type in ["Physical", "Lightning", "Cold", "Fire", "Chaos"] {
                for bound in ["Min", "Max"] {
                    let key = format!("{damage_type}{bound}");
                    let Some(value) = weapon.opt_num(&key) else { continue };
                    let tag = super::global_effect("Warcry").with("div", 5.0).with("limit", 30.0);
                    extra_warcry_mods.add_mod(
                        src_mod(key, ModType::Base, value * weapon_effect / 100.0, "Rallying Cry")
                            .with_keyword_flags(pob_core::KeywordFlag::Attack)
                            .with_tag(tag),
                    );
                }
            }
            src.extend(scaled(&extra_warcry_mods.mods(), (1.0 + inc / 100.0) * more_mult * uptime));
        }
        merge_buff(&src, &mut ctx.minion_buffs, &buff.name);
    }
    if let Some(exports) = &mut ctx.exports {
        let inc = skill_list.sum(ModType::Inc, cfg, &["BuffEffect"]);
        let more = skill_list.more(cfg, &["BuffEffect"]) * mod_mult(&skill_list, cfg, &["Magnitude"]);
        let mut mod_list = with_warcry_power_bonus(&buff.mod_list, &bonuses);
        mod_list.extend(extra_warcry_mods.mods());
        exports.warcry.insert(buff.name.clone(), ExportedBuff { effect_mult: (1.0 + inc / 100.0) * more * uptime, mod_list, is_mark: false });
    }
}

/// The mods with `warcryPowerBonus` on their first tag, where the Lua stores it.
fn with_warcry_power_bonus(mods: &[ModRef], bonuses: &[Option<f64>]) -> Vec<ModRef> {
    let with_bonus = |(m, bonus): (&ModRef, &Option<f64>)| {
        let Some(bonus) = bonus else { return m.clone() };
        let mut m = (**m).clone();
        m.tags[0].set("warcryPowerBonus", *bonus);
        Rc::new(m)
    };
    mods.iter().zip(bonuses).map(with_bonus).collect()
}

/// `{ extraAuraModList, buff.modList }` mods copied as `Totem<name>` mods, scaled for the
/// main skill's totems.
pub(super) fn totem_aura_mods(extra: &[ModRef], mod_list: &[ModRef], scale: f64) -> Vec<ModRef> {
    let scale = scale.max(0.0);
    let mut out = Vec::new();
    for m in extra.iter().chain(mod_list) {
        let is_defence = m.name == "EnergyShield" || m.name == "Armour" || m.name == "Evasion";
        if !is_defence && pob_lua_pattern::matches(&m.name, "Resist?M?a?x?$").is_none() {
            continue;
        }
        let mut totem = (**m).clone();
        totem.name = format!("Totem{}", totem.name);
        if scale != 1.0 {
            let scale_value = |v: f64| if v.floor() == v { pob_core::common::round_to(v * scale, 2).trunc() } else { v * scale };
            match &mut totem.value {
                Value::Num(v) => *v = scale_value(*v),
                Value::Table(t) => {
                    if let Some(Value::Mod(inner)) = t.map.get_mut("mod") {
                        inner.value = Value::Num(scale_value(inner.num()));
                    }
                }
                _ => {}
            }
        }
        out.push(Rc::new(totem));
    }
    out
}

fn aura_buff(ctx: &mut Ctx, skill: &SkillRef, buff: &Buff) {
    let env = ctx.env;
    if !env.mode_buffs.get() {
        return;
    }
    let mod_db = ctx.mod_db.clone();
    let skill_list = skill.skill_mod_list();
    let skill_cfg = skill.skill_cfg().clone();
    let cfg = Some(&skill_cfg);
    let extra_aura = to_refs(summed_extra_mods(&mod_db.list(cfg, &["ExtraAuraEffect"])));
    let compact_name = compact(&buff.name);
    if !skill.data_flag("auraCannotAffectSelf") {
        let names = ["AuraEffect", "BuffEffect", "BuffEffectOnSelf", "AuraEffectOnSelf", "AuraBuffEffect", "SkillAuraEffectOnSelf"];
        let inc = skill_list.sum(ModType::Inc, cfg, &names);
        let more = skill_list.more(cfg, &names) * mod_mult(&skill_list, cfg, &["Magnitude"]);
        let mult = (1.0 + inc / 100.0) * more;
        if mod_db.flag(None, &["AlliesAurasCannotAffectSelf"]) || ctx.party.aura_not_stronger(&buff.name, mult) {
            set_skill_mark(skill, "buffSkill");
            mod_db.set_condition("AffectedByAura", true);
            if buff.name.starts_with("Vaal") {
                mod_db.set_condition(format!("AffectedBy{}", compact(buff.name.get(5..).unwrap_or(""))), true);
            }
            mod_db.set_condition(format!("AffectedBy{compact_name}"), true);
            let mut src = scaled(&buff.mod_list, mult);
            src.extend(scaled(&extra_aura, mult));
            merge_buff(&src, &mut ctx.buffs, &buff.name);
        }
    }
    let self_only = mod_db.flag(None, &["SelfAurasCannotAffectAllies"])
        || mod_db.flag(None, &["SelfAurasOnlyAffectYou"])
        || mod_db.flag(None, &["SelfAuraSkillsCannotAffectAllies"]);
    if !self_only
        && let Some(minion) = ctx.minion()
    {
        let minion_db = minion.mod_db();
        let hostile = minion.minion.as_ref().is_some_and(|m| m.hostile);
        if (!hostile || mod_db.flag(None, &["AurasAffectEnemies"])) && !minion_db.flag(None, &["HiddenMonster"]) {
            let inc = skill_list.sum(ModType::Inc, cfg, &["AuraEffect", "BuffEffect"])
                + minion_db.sum(ModType::Inc, cfg, &["BuffEffectOnSelf", "AuraEffectOnSelf"]);
            let more = skill_list.more(cfg, &["AuraEffect", "BuffEffect"])
                * minion_db.more(cfg, &["BuffEffectOnSelf", "AuraEffectOnSelf"])
                * mod_mult(&skill_list, cfg, &["Magnitude"]);
            let mult = (1.0 + inc / 100.0) * more;
            if ctx.party.aura_not_stronger(&buff.name, mult) {
                set_skill_mark(skill, "minionBuffSkill");
                minion_db.set_condition(format!("AffectedBy{compact_name}"), true);
                minion_db.set_condition("AffectedByAura", true);
                let mut src = scaled(&buff.mod_list, mult);
                src.extend(scaled(&extra_aura, mult));
                merge_buff(&src, &mut ctx.minion_buffs, &buff.name);
            }
        }
    }
    if !self_only && let Some(exports) = &mut ctx.exports {
        let inc = skill_list.sum(ModType::Inc, cfg, &["AuraEffect", "BuffEffect"]);
        let more = skill_list.more(cfg, &["AuraEffect", "BuffEffect"]) * mod_mult(&skill_list, cfg, &["Magnitude"]);
        let mod_list = [buff.mod_list.as_slice(), &extra_aura].concat();
        exports.push_aura(&buff.name, ExportedBuff { effect_mult: (1.0 + inc / 100.0) * more, mod_list, is_mark: false });
    }
    if ctx.main_flag("totem") && !(mod_db.flag(None, &["SelfAurasCannotAffectAllies"]) || mod_db.flag(None, &["SelfAuraSkillsCannotAffectAllies"])) {
        set_skill_mark(skill, "totemBuffSkill");
        let main_list = ctx.main_skill.skill_mod_list();
        main_list.set_condition(format!("AffectedBy{compact_name}"), true);
        main_list.set_condition("AffectedByAura", true);
        let names = ["AuraEffect", "BuffEffect", "AuraBuffEffect"];
        let inc = skill_list.sum(ModType::Inc, cfg, &names);
        let more = skill_list.more(cfg, &names) * mod_mult(&skill_list, cfg, &["Magnitude"]);
        let src = totem_aura_mods(&extra_aura, &buff.mod_list, (1.0 + inc / 100.0) * more);
        merge_buff(&src, &mut ctx.buffs, &format!("Totem {}", buff.name));
    }
    if env.mode_effective.get() && !mod_db.list(cfg, &["ExtraAuraDebuffEffect"]).is_empty() && !mod_db.flag(None, &["SelfAurasOnlyAffectYou"]) {
        let aura_debuff_found = skill.buff_list.borrow().iter().any(|b| b.ty == "AuraDebuff");
        if !aura_debuff_found {
            set_skill_mark(skill, "debuffSkill");
            let extra = to_refs(summed_extra_mods(&mod_db.list(cfg, &["ExtraAuraDebuffEffect"])));
            if let Some(exports) = &mut ctx.exports {
                let names = ["AuraEffect", "BuffEffect", "DebuffEffect"];
                let inc = skill_list.sum(ModType::Inc, cfg, &names);
                let more = skill_list.more(cfg, &names) * mod_mult(&skill_list, cfg, &["Magnitude"]);
                exports.push_aura_debuff(&buff.name, ExportedBuff { effect_mult: (1.0 + inc / 100.0) * more, mod_list: extra.clone(), is_mark: false });
            }
            // The multiplier only scales the export: the debuff is merged unscaled.
            merge_buff(&extra, &mut ctx.debuffs, &buff.name);
        }
    }
}

fn debuff_buff(ctx: &mut Ctx, skill: &SkillRef, buff: &Buff) {
    let env = ctx.env;
    let mod_db = ctx.mod_db.clone();
    let skill_list = skill.skill_mod_list();
    let skill_cfg = skill.skill_cfg().clone();
    let cfg = Some(&skill_cfg);
    let stack_count = stack_count(&skill_list, &skill_cfg, skill, buff);
    if !env.mode_effective.get() || stack_count <= 0.0 {
        return;
    }
    set_skill_mark(skill, "debuffSkill");
    let compact_name = compact(&buff.name);
    ctx.enemy_db.set_condition(format!("AffectedBy{compact_name}"), true);
    mod_db.set_condition(format!("AffectedBy{compact_name}"), true);
    let mut mult = 1.0;
    let mut extra_aura = Vec::new();
    if buff.ty == "AuraDebuff" {
        extra_aura = to_refs(summed_extra_mods(&mod_db.list(cfg, &["ExtraAuraDebuffEffect"])));
        mult = 0.0;
        if !mod_db.flag(None, &["SelfAurasOnlyAffectYou"]) {
            let names = ["AuraEffect", "BuffEffect", "DebuffEffect"];
            let inc = skill_list.sum(ModType::Inc, cfg, &names);
            let more = skill_list.more(cfg, &names) * mod_mult(&skill_list, cfg, &["Magnitude"]);
            mult = (1.0 + inc / 100.0) * more;
            if let Some(exports) = &mut ctx.exports {
                let mod_list = [buff.mod_list.as_slice(), &extra_aura].concat();
                exports.push_aura_debuff(&buff.name, ExportedBuff { effect_mult: mult, mod_list, is_mark: false });
            }
            if ctx.party.aura_debuff_stronger(&buff.name, mult) {
                mult = 0.0;
            }
        }
    }
    if buff.ty == "Debuff" {
        let specific = mod_mult(&skill_list, cfg, &[&format!("{compact_name}Magnitude")]);
        let skill_magnitude = mod_mult(&skill_list, cfg, &["Magnitude"]);
        let inc = skill_list.sum(ModType::Inc, cfg, &["DebuffEffect"]);
        let more = skill_list.more(cfg, &["DebuffEffect"]) * skill_magnitude * specific;
        mult = (1.0 + inc / 100.0) * more;
    }
    let mut src = scaled(&buff.mod_list, mult * stack_count);
    src.extend(scaled(&extra_aura, mult * stack_count));
    if skill.data_num("stackCount").is_some() || buff.stack_var.is_some() {
        src.push(Rc::new(src_mod(format!("Multiplier:{}Stack", buff.name), ModType::Base, stack_count, &buff.name)));
    }
    merge_buff(&src, &mut ctx.debuffs, &buff.name);
}

/// The number of stacks of a debuff (`stackVar`, `stackLimit`, `skillData.stackCount`).
pub(super) fn stack_count(skill_list: &StoreRef, skill_cfg: &ModCfg, skill: &SkillRef, buff: &Buff) -> f64 {
    let Some(var) = &buff.stack_var else { return skill.data_num("stackCount").unwrap_or(1.0) };
    let count = skill_list.sum(ModType::Base, Some(skill_cfg), &[&format!("Multiplier:{var}")]);
    if let Some(limit) = buff.stack_limit {
        return count.min(limit);
    }
    if let Some(limit_var) = &buff.stack_limit_var {
        return count.min(skill_list.sum(ModType::Base, Some(skill_cfg), &[&format!("Multiplier:{limit_var}")]));
    }
    count
}

fn curse_buff(ctx: &mut Ctx, skill: &SkillRef, buff: &Buff) {
    let env = ctx.env;
    let mod_db = ctx.mod_db.clone();
    let enemy_db = ctx.enemy_db.clone();
    let skill_list = skill.skill_mod_list();
    let skill_cfg = skill.skill_cfg().clone();
    let cfg = Some(&skill_cfg);
    let mark = skill.has_type(SkillType::Mark);
    mod_db.set_condition(
        format!("SelfCast{}", compact(&buff.name)),
        !(skill.has_type(SkillType::Triggered) || skill.has_type(SkillType::Aura)),
    );
    let can_curse = !enemy_db.flag(None, &["Hexproof"])
        || mod_db.flag(None, &["CursesIgnoreHexproof"])
        || skill.data_flag("ignoreCurseLimit")
        || skill.data_flag("ignoreHexproof");
    if !(env.mode_effective.get() && can_curse || mark) {
        return;
    }
    let ignore = mod_db.flag(cfg, &["CursesIgnoreCurseLimit"]) || skill.data_flag("ignoreCurseLimit") || skill_list.flag(None, &["CursesIgnoreCurseLimit"]);
    let mut curse = Curse {
        name: buff.name.clone(),
        priority: determine_curse_priority(Some(&buff.name), Some(skill)),
        is_mark: mark,
        ignore_curse_limit: ignore && !mark,
        socketed_curses_hex_limit: mod_db.flag(cfg, &["SocketedCursesAdditionalLimit"]),
        ..Default::default()
    };
    let mut inc = skill_list.sum(ModType::Inc, cfg, &["CurseEffect"]) + enemy_db.sum(ModType::Inc, None, &["CurseEffectOnSelf"]);
    if skill.has_type(SkillType::Aura) {
        inc += skill_list.sum(ModType::Inc, cfg, &["AuraEffect"]);
    }
    let mut more = skill_list.more(cfg, &["CurseEffect"]) * mod_mult(&skill_list, cfg, &["Magnitude"]);
    let more_mark = more;
    if !curse.is_mark {
        more *= enemy_db.more(None, &["CurseEffectOnSelf"]);
    }
    let mut mult = 0.0;
    if !(mod_db.flag(None, &["SelfAurasOnlyAffectYou"]) && skill.has_type(SkillType::Aura)) {
        mult = (1.0 + inc / 100.0) * more;
    }
    if buff.ty == "Curse" {
        curse.mod_list = Some(scaled_with(&buff.mod_list, mult, true));
        if let Some(exports) = &mut ctx.exports {
            let effect_mult = if curse.is_mark { mult } else { (1.0 + inc / 100.0) * more_mark };
            exports.curse.insert(buff.name.clone(), ExportedBuff { effect_mult, mod_list: buff.mod_list.clone(), is_mark: curse.is_mark });
        }
    } else {
        let temp = scaled_with(&buff.mod_list, mult, true);
        let buff_inc = mod_db.sum(ModType::Inc, cfg, &["BuffEffectOnSelf"]);
        let buff_more = mod_db.more(cfg, &["BuffEffectOnSelf"]);
        curse.buff_mod_list = Some(scaled_with(&temp, (1.0 + buff_inc / 100.0) * buff_more, true));
        if let Some(minion) = ctx.minion() {
            let buff_inc = minion.mod_db().sum(ModType::Inc, None, &["BuffEffectOnSelf"]);
            let buff_more = minion.mod_db().more(None, &["BuffEffectOnSelf"]);
            curse.minion_buff_mod_list = Some(scaled_with(&temp, (1.0 + buff_inc / 100.0) * buff_more, true));
        }
    }
    ctx.curses.push(curse);
}

fn link_buff(ctx: &mut Ctx, skill: &SkillRef, buff: &Buff) {
    let env = ctx.env;
    let mod_db = ctx.mod_db.clone();
    let minion = ctx.minion().filter(|minion| {
        let minion_db = minion.mod_db();
        let summon_undamageable = minion
            .main_skill()
            .and_then(|s| s.summon_skill())
            .is_some_and(|s| s.has_type(SkillType::MinionsAreUndamagable));
        !minion_db.flag(None, &["HiddenMonster"])
            && mod_db.flag(None, &["Condition:CanLinkToMinions"])
            && mod_db.flag(None, &["Condition:LinkedToMinion"])
            && !minion_db.flag(None, &["Condition:CannotBeDamaged"])
            && !summon_undamageable
    });
    if !(env.mode_buffs.get() && ctx.link_skills.is_empty() && (ctx.exports.is_some() || minion.is_some())) {
        return;
    }
    let skill_list = skill.skill_mod_list();
    let skill_cfg = skill.skill_cfg().clone();
    let cfg = Some(&skill_cfg);
    let mut extra_link: Vec<Mod> = Vec::new();
    for value in mod_db.list(cfg, &["ExtraLinkEffect"]) {
        let Some(m) = super::list_mod(&value) else { continue };
        if let Some(existing) = extra_link.iter_mut().find(|e| pob_core::modifier::compare_mod_params(e, &m)) {
            existing.value = Value::Num(existing.value.num_or(0.0) + m.num());
            continue;
        }
        if m.name == "ParentNonUniqueFlasksAppliedToYou" {
            ctx.non_unique_flasks_apply_to_minion = true;
        }
        extra_link.push(m);
    }
    let extra_link = to_refs(extra_link);
    let mut inc = skill_list.sum(ModType::Inc, cfg, &["LinkEffect", "BuffEffect"]);
    let mut more = skill_list.more(cfg, &["LinkEffect", "BuffEffect"]) * mod_mult(&skill_list, cfg, &["Magnitude"]);
    if let Some(exports) = &mut ctx.exports {
        let mod_list = [buff.mod_list.as_slice(), &extra_link].concat();
        exports.link.insert(buff.name.clone(), ExportedBuff { effect_mult: (1.0 + inc / 100.0) * more, mod_list, is_mark: false });
    }
    let Some(minion) = minion else { return };
    let minion_db = minion.mod_db();
    set_skill_mark(skill, "minionBuffSkill");
    minion_db.set_condition(format!("AffectedBy{}", compact(&buff.name)), true);
    minion_db.set_condition("AffectedByLink", true);
    inc += minion_db.sum(ModType::Inc, None, &["BuffEffectOnSelf", "LinkEffectOnSelf"]);
    more *= minion_db.more(None, &["BuffEffectOnSelf", "LinkEffectOnSelf"]);
    let mult = (1.0 + inc / 100.0) * more;
    let mut src = scaled(&buff.mod_list, mult);
    src.extend(scaled(&extra_link, mult));
    merge_buff(&src, &mut ctx.minion_buffs, &buff.name);
    ctx.link_skills = vec![buff.name.clone()];
}
