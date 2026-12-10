//! Buffs, auras, curses and debuffs of the skills the player's minions use, and the
//! buffs imported from party members.

use pob_core::{ModType, SkillType};

use super::actor::{determine_curse_priority, merge_buff, set_spectre_source};
use super::skill_buffs::{set_skill_mark, stack_count, totem_aura_mods};
use super::party::AllyBuff;
use super::{Ctx, Curse, compact, scaled, src_mod, summed_extra_mods, to_refs};
use crate::calc_tools::mod_mult;
use crate::model::{ActorRef, Buff, ExportedBuff, SkillRef};

/// The buff list of every skill used by the minion `skill` summons.
pub(super) fn minion_skill_buffs(ctx: &mut Ctx, skill: &SkillRef) {
    let Some(casting_minion) = skill.minion() else { return };
    let minion_skills = casting_minion.active_skills();
    for minion_skill in &minion_skills {
        let buffs = minion_skill.buff_list.borrow().clone();
        for buff in &buffs {
            match buff.ty.as_str() {
                "Buff" => minion_buff(ctx, skill, minion_skill, &casting_minion, buff),
                "Aura" => minion_aura(ctx, skill, minion_skill, &casting_minion, buff),
                "Curse" => minion_curse(ctx, minion_skill, buff),
                "Debuff" | "AuraDebuff" => minion_debuff(ctx, skill, minion_skill, buff),
                _ => {}
            }
        }
    }
}

fn is_same(a: &Option<ActorRef>, b: &ActorRef) -> bool {
    a.as_ref().is_some_and(|a| std::rc::Rc::ptr_eq(a, b))
}

fn minion_buff(ctx: &mut Ctx, skill: &SkillRef, minion_skill: &SkillRef, casting_minion: &ActorRef, buff: &Buff) {
    if !ctx.env.mode_buffs.get() || !minion_skill.data_flag("enable") {
        return;
    }
    let mod_db = ctx.mod_db.clone();
    let skill_list = minion_skill.skill_mod_list();
    let cfg = buff.active_skill_buff.then(|| minion_skill.skill_cfg().clone());
    let cfg = cfg.as_ref();
    let mod_store = if buff.active_skill_buff { skill_list.clone() } else { casting_minion.mod_db() };
    let compact_name = compact(&buff.name);
    if buff.apply_allies {
        set_skill_mark(minion_skill, "buffSkill");
        mod_db.set_condition(format!("AffectedBy{compact_name}"), true);
        let inc = mod_store.sum(ModType::Inc, cfg, &["BuffEffect", "BuffEffectOnPlayer"]) + mod_db.sum(ModType::Inc, None, &["BuffEffectOnSelf"]);
        let more = mod_store.more(cfg, &["BuffEffect", "BuffEffectOnPlayer"])
            * mod_db.more(None, &["BuffEffectOnSelf"])
            * mod_mult(&skill_list, cfg, &["Magnitude"]);
        let src = scaled(&buff.mod_list, (1.0 + inc / 100.0) * more);
        merge_buff(&src, &mut ctx.buffs, &buff.name);
        merge_buff(&buff.mod_list, &mut ctx.buffs, &buff.name);
        if minion_skill.data_flag("thisIsNotABuff") {
            ctx.not_buff.insert(buff.name.clone());
        }
        if let Some(exports) = &mut ctx.exports {
            let inc = mod_store.sum(ModType::Inc, cfg, &["BuffEffect"]);
            let more = mod_store.more(cfg, &["BuffEffect"]);
            exports.push_other_effect(&buff.name, (1.0 + inc / 100.0) * more, &buff.mod_list);
        }
    }
    let env_minion = ctx.minion();
    let env_minion_check = env_minion
        .as_ref()
        .is_some_and(|m| !m.mod_db().flag(None, &["HiddenMonster"]) && (std::rc::Rc::ptr_eq(m, casting_minion) || buff.apply_allies));
    if !(buff.apply_minions || env_minion_check) {
        return;
    }
    set_skill_mark(minion_skill, "minionBuffSkill");
    let target = if env_minion_check { env_minion.clone() } else { skill.minion() };
    if let Some(target) = target {
        target.mod_db().set_condition(format!("AffectedBy{compact_name}"), true);
    }
    let names: &[&str] = if is_same(&env_minion, casting_minion) { &["BuffEffect", "BuffEffectOnSelf"] } else { &["BuffEffect"] };
    let inc = mod_store.sum(ModType::Inc, cfg, names);
    let more = mod_store.more(cfg, names) * mod_mult(&mod_store, cfg, &["Magnitude"]);
    let src = scaled(&buff.mod_list, (1.0 + inc / 100.0) * more);
    merge_buff(&src, &mut ctx.minion_buffs, &buff.name);
    merge_buff(&buff.mod_list, &mut ctx.minion_buffs, &buff.name);
    if minion_skill.data_flag("thisIsNotABuff") {
        ctx.not_buff.insert(buff.name.clone());
    }
}

fn minion_aura(ctx: &mut Ctx, skill: &SkillRef, minion_skill: &SkillRef, casting_minion: &ActorRef, buff: &Buff) {
    if !ctx.env.mode_buffs.get() || !minion_skill.data_flag("enable") {
        return;
    }
    let Some(skill_minion) = skill.minion() else { return };
    let skill_minion_db = skill_minion.mod_db();
    let mod_db = ctx.mod_db.clone();
    let skill_list = minion_skill.skill_mod_list();
    let skill_cfg = minion_skill.skill_cfg().clone();
    let cfg = Some(&skill_cfg);
    let extra_aura = to_refs(summed_extra_mods(&skill_minion_db.list(cfg, &["ExtraAuraEffect"])));
    if skill_minion_db.flag(None, &["SelfAurasCannotAffectAllies"])
        || skill_minion_db.flag(None, &["SelfAurasOnlyAffectYou"])
        || skill_minion_db.flag(None, &["SelfAuraSkillsCannotAffectAllies"])
    {
        return;
    }
    let compact_name = compact(&buff.name);
    let affected_by = format!("AffectedBy{compact_name}");
    if !mod_db.flag(None, &["AlliesAurasCannotAffectSelf"]) && !mod_db.condition(&affected_by) {
        let inc = skill_list.sum(ModType::Inc, cfg, &["AuraEffect", "BuffEffect", "BuffEffectOnPlayer", "AuraBuffEffect"])
            + mod_db.sum(ModType::Inc, cfg, &["BuffEffectOnSelf", "AuraEffectOnSelf"]);
        let more = skill_list.more(cfg, &["AuraEffect", "BuffEffect", "AuraBuffEffect"])
            * mod_db.more(cfg, &["BuffEffectOnSelf", "AuraEffectOnSelf"])
            * mod_mult(&skill_list, cfg, &["Magnitude"]);
        let mult = (1.0 + inc / 100.0) * more;
        if ctx.party.aura_not_stronger(&buff.name, mult) {
            set_skill_mark(minion_skill, "buffSkill");
            mod_db.set_condition("AffectedByAura", true);
            if buff.name.starts_with("Vaal") {
                mod_db.set_condition(format!("AffectedBy{}", compact(buff.name.get(5..).unwrap_or(""))), true);
            }
            mod_db.set_condition(affected_by.clone(), true);
            let mut src = scaled(&buff.mod_list, mult);
            src.extend(scaled(&extra_aura, mult));
            set_spectre_source(&mut src, Some(&buff.name), skill, casting_minion);
            merge_buff(&src, &mut ctx.buffs, &buff.name);
        }
    }
    if let Some(env_minion) = ctx.minion() {
        let env_minion_db = env_minion.mod_db();
        let same = std::rc::Rc::ptr_eq(&env_minion, &skill_minion);
        if !env_minion_db.flag(None, &["HiddenMonster"])
            && !env_minion_db.condition(&affected_by)
            && (!same || !skill.data_flag("auraCannotAffectSelf"))
        {
            let inc = skill_list.sum(ModType::Inc, cfg, &["AuraEffect", "BuffEffect"])
                + env_minion_db.sum(ModType::Inc, cfg, &["BuffEffectOnSelf", "AuraEffectOnSelf"]);
            let more = skill_list.more(cfg, &["AuraEffect", "BuffEffect"])
                * env_minion_db.more(cfg, &["BuffEffectOnSelf", "AuraEffectOnSelf"])
                * mod_mult(&skill_list, cfg, &["Magnitude"]);
            let mult = (1.0 + inc / 100.0) * more;
            if ctx.party.aura_not_stronger(&buff.name, mult) {
                set_skill_mark(minion_skill, "minionBuffSkill");
                env_minion_db.set_condition(affected_by.clone(), true);
                env_minion_db.set_condition("AffectedByAura", true);
                let mut src = scaled(&buff.mod_list, mult);
                src.extend(scaled(&extra_aura, mult));
                set_spectre_source(&mut src, Some(&buff.name), skill, casting_minion);
                merge_buff(&src, &mut ctx.minion_buffs, &buff.name);
            }
        }
    }
    if let Some(exports) = &mut ctx.exports {
        let inc = skill_list.sum(ModType::Inc, cfg, &["AuraEffect", "BuffEffect"]);
        let more = skill_list.more(cfg, &["AuraEffect", "BuffEffect"]) * mod_mult(&skill_list, cfg, &["Magnitude"]);
        let mut mod_list = [buff.mod_list.as_slice(), &extra_aura].concat();
        set_spectre_source(&mut mod_list, Some(&buff.name), skill, casting_minion);
        exports.push_aura(&buff.name, ExportedBuff { effect_mult: (1.0 + inc / 100.0) * more, mod_list, is_mark: false });
    }
    let main_list = ctx.main_skill.skill_mod_list();
    if ctx.main_flag("totem") && !main_list.condition(&affected_by) {
        set_skill_mark(minion_skill, "totemBuffSkill");
        main_list.set_condition(affected_by, true);
        main_list.set_condition("AffectedByAura", true);
        let names = ["AuraEffect", "BuffEffect", "AuraBuffEffect"];
        let inc = skill_list.sum(ModType::Inc, cfg, &names);
        let more = skill_list.more(cfg, &names) * mod_mult(&skill_list, cfg, &["Magnitude"]);
        let mut src = totem_aura_mods(&extra_aura, &buff.mod_list, (1.0 + inc / 100.0) * more);
        set_spectre_source(&mut src, None, skill, casting_minion);
        merge_buff(&src, &mut ctx.buffs, &format!("Totem {}", buff.name));
    }
}

fn minion_curse(ctx: &mut Ctx, minion_skill: &SkillRef, buff: &Buff) {
    let enemy_db = ctx.enemy_db.clone();
    let can_curse = !enemy_db.flag(None, &["Hexproof"]) || minion_skill.has_type(SkillType::Mark);
    if !ctx.env.mode_effective.get() || !minion_skill.data_flag("enable") || !can_curse {
        return;
    }
    let skill_list = minion_skill.skill_mod_list();
    let skill_cfg = minion_skill.skill_cfg().clone();
    let cfg = Some(&skill_cfg);
    let inc = skill_list.sum(ModType::Inc, cfg, &["CurseEffect"]) + enemy_db.sum(ModType::Inc, None, &["CurseEffectOnSelf"]);
    let more = skill_list.more(cfg, &["CurseEffect"]) * enemy_db.more(None, &["CurseEffectOnSelf"]) * mod_mult(&skill_list, cfg, &["Magnitude"]);
    ctx.minion_curses.push(Curse {
        name: buff.name.clone(),
        priority: determine_curse_priority(Some(&buff.name), Some(minion_skill)),
        mod_list: Some(scaled(&buff.mod_list, (1.0 + inc / 100.0) * more)),
        ..Default::default()
    });
}

fn minion_debuff(ctx: &mut Ctx, skill: &SkillRef, minion_skill: &SkillRef, buff: &Buff) {
    let skill_list = minion_skill.skill_mod_list();
    let skill_cfg = minion_skill.skill_cfg().clone();
    let cfg = Some(&skill_cfg);
    let stack_count = stack_count(&skill_list, &skill_cfg, minion_skill, buff);
    if !ctx.env.mode_effective.get() || stack_count <= 0.0 {
        return;
    }
    set_skill_mark(minion_skill, "debuffSkill");
    let enemy_db = ctx.enemy_db.clone();
    let affected_by = format!("AffectedBy{}", compact(&buff.name));
    let mut mult = 1.0;
    if buff.ty == "AuraDebuff" {
        mult = 0.0;
        if !skill_list.flag(None, &["SelfAurasOnlyAffectYou"]) {
            let names = ["AuraEffect", "BuffEffect", "DebuffEffect"];
            let inc = skill_list.sum(ModType::Inc, cfg, &names);
            let more = skill_list.more(cfg, &names) * mod_mult(&skill_list, cfg, &["Magnitude"]);
            mult = (1.0 + inc / 100.0) * more;
            if enemy_db.condition(&affected_by) {
                mult = 0.0;
            } else {
                if let Some(exports) = &mut ctx.exports {
                    exports.push_aura_debuff(&buff.name, ExportedBuff { effect_mult: mult, mod_list: buff.mod_list.clone(), is_mark: false });
                }
                if ctx.party.aura_debuff_stronger(&buff.name, mult) {
                    mult = 0.0;
                }
            }
        }
    }
    enemy_db.set_condition(affected_by.clone(), true);
    if let (Some(env_minion), Some(skill_minion)) = (ctx.minion(), skill.minion())
        && !env_minion.mod_db().flag(None, &["HiddenMonster"])
        && std::rc::Rc::ptr_eq(&env_minion, &skill_minion)
    {
        env_minion.mod_db().set_condition(affected_by, true);
    }
    if buff.ty == "Debuff" {
        let inc = skill_list.sum(ModType::Inc, cfg, &["DebuffEffect"]);
        let more = skill_list.more(cfg, &["DebuffEffect"]);
        mult = (1.0 + inc / 100.0) * more;
    }
    let mut src = scaled(&buff.mod_list, mult * stack_count);
    // The Lua adds `skillData.stackCount`, not the computed stack count; without it the
    // mod has a nil value and is left out here.
    if let Some(count) = minion_skill.data_num("stackCount") {
        src.push(std::rc::Rc::new(src_mod(format!("Multiplier:{}Stack", buff.name), ModType::Base, count, &buff.name)));
    }
    merge_buff(&src, &mut ctx.debuffs, &buff.name);
}

/// Buffs imported from party members (`allyBuffs` and `env.partyMembers` warcries/links).
pub(super) fn ally_buffs(ctx: &mut Ctx) {
    let mod_db = ctx.mod_db.clone();
    let minion = ctx.minion().filter(|m| !m.mod_db().flag(None, &["HiddenMonster"]));
    let party = ctx.party.clone();
    for (name, buff) in party.other_effects.iter().flatten() {
        mod_db.set_condition(format!("AffectedBy{}", compact(name)), true);
        let mult = |db: &crate::mod_store::StoreRef| {
            let inc = db.sum(ModType::Inc, None, &["BuffEffectOnSelf", "AuraEffectOnSelf"]);
            let more = db.more(None, &["BuffEffectOnSelf", "AuraEffectOnSelf"]);
            (buff.effect_mult.unwrap_or(f64::NAN) + inc) / 100.0 * more
        };
        merge_buff(&scaled(&buff.mod_list, mult(&mod_db)), &mut ctx.buffs, name);
        if let Some(minion) = &minion {
            minion.mod_db().set_condition(format!("AffectedBy{}", compact(name)), true);
            merge_buff(&scaled(&buff.mod_list, mult(&minion.mod_db())), &mut ctx.minion_buffs, name);
        }
    }
    let ally_aura = |ctx: &mut Ctx, name: &str, aura: &AllyBuff, vaal: bool| {
        let compressed = compact(name);
        let mult = aura.effect_mult.unwrap_or(f64::NAN) / 100.0;
        if !mod_db.flag(None, &["AlliesAurasCannotAffectSelf"]) && !mod_db.condition(&format!("AffectedBy{compressed}")) {
            mod_db.set_condition("AffectedByAura", true);
            if vaal {
                mod_db.set_condition(format!("AffectedBy{}", compact(name.get(5..).unwrap_or(""))), true);
            }
            mod_db.set_condition(format!("AffectedBy{compressed}"), true);
            merge_buff(&scaled(&aura.mod_list, mult), &mut ctx.buffs, name);
        }
        if let Some(minion) = &minion {
            let db = minion.mod_db();
            if !db.condition(&format!("AffectedBy{compressed}")) {
                db.set_condition("AffectedByAura", true);
                db.set_condition(format!("AffectedBy{compressed}"), true);
                merge_buff(&scaled(&aura.mod_list, mult), &mut ctx.minion_buffs, name);
            }
        }
    };
    if party.aura.is_some() {
        for (name, aura) in party.aura.iter().flatten() {
            ally_aura(ctx, name, aura, false);
        }
        for (name, aura) in party.aura_vaal.iter().flatten() {
            ally_aura(ctx, name, aura, true);
        }
    }
    if party.aura_debuff.is_some() && ctx.env.mode_effective.get() {
        for (name, aura) in party.aura_debuff.iter().flatten().chain(party.aura_debuff_vaal.iter().flatten()) {
            let affected_by = format!("AffectedBy{}", compact(name));
            if ctx.enemy_db.condition(&affected_by) {
                continue;
            }
            ctx.enemy_db.set_condition(affected_by.clone(), true);
            mod_db.set_condition(affected_by, true);
            merge_buff(&scaled(&aura.mod_list, aura.effect_mult.unwrap_or(f64::NAN) / 100.0), &mut ctx.debuffs, name);
        }
    }
    // `warcryBuff[1].warcryPowerBonus` is only set on the player's own warcry mods.
    let scaled_warcry = |warcry: &AllyBuff| scaled(&warcry.mod_list, warcry.effect_mult.unwrap_or(100.0) / 100.0);
    for (name, warcry) in party.warcry.iter().flatten() {
        let affected_by = format!("AffectedBy{}", compact(name));
        if !mod_db.condition(&affected_by) {
            mod_db.set_condition("AffectedByWarcry", true);
            mod_db.set_condition(affected_by.clone(), true);
            merge_buff(&scaled_warcry(warcry), &mut ctx.buffs, name);
        }
        if let Some(minion) = &minion {
            let db = minion.mod_db();
            if !db.condition(&affected_by) {
                db.set_condition("AffectedByWarcry", true);
                db.set_condition(affected_by, true);
                merge_buff(&scaled_warcry(warcry), &mut ctx.minion_buffs, name);
            }
        }
    }
    for (name, link) in party.link.iter().flatten() {
        let affected_by = format!("AffectedBy{}", compact(name));
        if mod_db.condition(&affected_by) {
            continue;
        }
        mod_db.set_condition("AffectedByLink", true);
        mod_db.set_condition(affected_by, true);
        merge_buff(&scaled(&link.mod_list, link.effect_mult.unwrap_or(100.0) / 100.0), &mut ctx.buffs, name);
    }
}
