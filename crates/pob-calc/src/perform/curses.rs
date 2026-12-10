//! Extra curses, curse and mark slots, guard skills, and applying the combined buffs,
//! debuffs and curses to the actors' databases.

use std::collections::BTreeMap;

use pob_core::{ModType, SkillType, TagType};

use super::actor::{add_minion_modifiers, determine_curse_priority, do_actor_charges, merge_buff};
use super::{Ctx, Curse, compact, scaled_with};
use crate::active_skill::merge_skill_instance_mods;
use crate::mod_store::{ModCfg, ModStore, StoreRef};
use crate::model::SkillEffect;
use crate::model::env::CurseSlot;

/// From `doActorCharges(env, env.player)` to applying the curse slots.
pub(super) fn process(ctx: &mut Ctx) {
    let env = ctx.env;
    do_actor_charges(env, &env.player);
    extra_curses(ctx);
    let ally_curses = ally_curses(ctx);
    let curse_slots = curse_slots(ctx, &ally_curses);
    guard_slots(ctx);
    apply(ctx, &curse_slots);
    ctx.curse_slots = curse_slots;
}

/// `ExtraCurse` list mods of the player (into `curses`) and of the minion (into
/// `minionCurses`); the Lua visits the two in `pairs` order, player first here.
fn extra_curses(ctx: &mut Ctx) {
    let env = ctx.env;
    let enemy_db = ctx.enemy_db.clone();
    let mut sources: Vec<(bool, StoreRef)> = vec![(true, ctx.mod_db.clone())];
    if let Some(minion) = ctx.minion() {
        sources.push((false, minion.mod_db()));
    }
    let data = pob_data::global();
    for (from_player, db) in sources {
        for value in db.list(None, &["ExtraCurse"]) {
            let Some(granted_effect) = value.get("skillId").as_str().and_then(|id| data.skills.get(id)) else { continue };
            let gem_mod_list = ModStore::new_list(None);
            let effect = SkillEffect::new(granted_effect, value.get("level").num_or(0.0), 0.0);
            merge_skill_instance_mods(env, &gem_mod_list, &effect, None, &[]);
            let curse_mods: Vec<_> = gem_mod_list
                .mods()
                .into_iter()
                .filter(|m| m.tags.iter().any(|t| t.ty == TagType::GlobalEffect && t.str("effectType") == Some("Curse")))
                .collect();
            if value.get("applyToPlayer").truthy() {
                if db.sum(ModType::Base, None, &["AvoidCurse"]) >= 100.0 {
                    continue;
                }
                db.set_condition("Cursed", true);
                db.set_multiplier("CurseOnSelf", db.multiplier("CurseOnSelf") + 1.0);
                db.set_condition(format!("AffectedBy{}", compact(&granted_effect.name)), true);
                let cfg = ModCfg { skill_name: Some(granted_effect.name.clone()), ..Default::default() };
                let inc = db.sum(ModType::Inc, Some(&cfg), &["CurseEffectOnSelf"]) + gem_mod_list.sum(ModType::Inc, None, &["CurseEffectAgainstPlayer"]);
                let more = db.more(Some(&cfg), &["CurseEffectOnSelf"]) * gem_mod_list.more(None, &["CurseEffectAgainstPlayer"]);
                db.scale_add_list(&curse_mods, ((1.0 + inc / 100.0) * more).max(0.0), true);
                continue;
            }
            if enemy_db.flag(None, &["Hexproof"]) && !db.flag(None, &["CursesIgnoreHexproof"]) {
                continue;
            }
            let scale = (1.0 + enemy_db.sum(ModType::Inc, None, &["CurseEffectOnSelf"]) / 100.0) * enemy_db.more(None, &["CurseEffectOnSelf"]);
            let curse = Curse {
                name: granted_effect.name.clone(),
                priority: determine_curse_priority(Some(&granted_effect.name), None),
                mod_list: Some(scaled_with(&curse_mods, scale, true)),
                ..Default::default()
            };
            if from_player { ctx.curses.push(curse) } else { ctx.minion_curses.push(curse) }
        }
    }
}

/// `allyCurses`: the party members' curses.
fn ally_curses(ctx: &Ctx) -> Vec<Curse> {
    let mut out = Vec::new();
    for (name, curse) in ctx.party.curse.iter().flatten() {
        let mut mult = curse.effect_mult.unwrap_or(f64::NAN) / 100.0;
        if !curse.is_mark {
            mult *= ctx.enemy_db.more(None, &["CurseEffectOnSelf"]);
        }
        out.push(Curse {
            name: name.clone(),
            priority: 0.0,
            is_mark: curse.is_mark,
            mod_list: Some(scaled_with(&curse.mod_list, mult, true)),
            ..Default::default()
        });
    }
    out
}

/// The curse limits and the curse and mark slots, then the curses that ignore the limit.
fn curse_slots(ctx: &mut Ctx, ally_curses: &[Curse]) -> Vec<Curse> {
    let env = ctx.env;
    let mod_db = ctx.mod_db.clone();
    let curse_limit = if mod_db.flag(None, &["CurseLimitIsMaximumPowerCharges"]) {
        ctx.output.borrow().num("PowerChargesMax")
    } else {
        mod_db.sum(ModType::Base, None, &["EnemyCurseLimit"])
    };
    let mark_limit = mod_db.sum(ModType::Base, None, &["EnemyMarkLimit"]);
    {
        let mut out = ctx.output.borrow_mut();
        out.set("EnemyCurseLimit", curse_limit);
        out.set("EnemyMarkLimit", mark_limit);
    }
    if let Some(exports) = &mut ctx.exports {
        exports.curse_limit = Some(curse_limit + mark_limit);
    }

    let mut curse_slots: Vec<Option<Curse>> = Vec::new();
    let mut mark_slots: Vec<Option<Curse>> = Vec::new();
    let skills = env.player.active_skills();
    for curse in ctx.curses.iter().chain(&ctx.minion_curses).chain(ally_curses) {
        if curse.ignore_curse_limit || curse.socketed_curses_hex_limit {
            continue;
        }
        let aura_skill = skills.iter().find(|s| {
            let buffs = s.buff_list.borrow();
            buffs.first().is_some_and(|b| b.name == curse.name) && s.has_type(SkillType::Aura)
        });
        let skip = aura_skill.is_some() && mod_db.flag(None, &["SelfAurasOnlyAffectYou"]);
        let (slots, limit) = if curse.is_mark { (&mut mark_slots, mark_limit) } else { (&mut curse_slots, curse_limit) };
        let mut slot = None;
        let mut i = 1.0;
        while i <= limit {
            let idx = i as usize - 1;
            match slots.get(idx).and_then(Option::as_ref) {
                None => {
                    slot = Some(idx);
                    break;
                }
                Some(current) if current.name == curse.name => {
                    slot = (current.priority < curse.priority).then_some(idx);
                    break;
                }
                Some(current) => {
                    if current.priority < curse.priority {
                        slot = Some(idx);
                    }
                }
            }
            i += 1.0;
        }
        let Some(slot) = slot.filter(|_| !skip) else { continue };
        if slots.len() <= slot {
            slots.resize(slot + 1, None);
        }
        slots[slot] = Some(curse.clone());
    }

    // `tableConcat` walks each table with `ipairs`, stopping at the first gap.
    let mut out: Vec<Curse> = curse_slots.into_iter().map_while(|c| c).collect();
    out.extend(mark_slots.into_iter().map_while(|c| c));

    let hex_limit_value = mod_db.sum(ModType::Base, None, &["SocketedCursesHexLimitValue"]);
    for curse in ctx.curses.iter().chain(&ctx.minion_curses) {
        if curse.ignore_curse_limit {
            replace_or_push(&mut out, curse, None);
        }
        if curse.socketed_curses_hex_limit {
            replace_or_push(&mut out, curse, Some(hex_limit_value));
        }
    }
    out
}

/// Replaces a lower-priority slot of the same curse, or appends the curse; with a
/// `limit`, the curse is skipped once the slots reach it.
fn replace_or_push(slots: &mut Vec<Curse>, curse: &Curse, limit: Option<f64>) {
    let mut skip = false;
    for (i, slot) in slots.iter_mut().enumerate() {
        if slot.name == curse.name {
            if slot.priority < curse.priority {
                *slot = curse.clone();
            }
            skip = true;
            break;
        }
        if limit.is_some_and(|l| (i + 1) as f64 >= l) {
            skip = true;
        }
    }
    if !skip {
        slots.push(curse.clone());
    }
}

/// Guard skills: one non-Vaal guard plus the Vaal ones, or only Vaal Molten Shell.
fn guard_slots(ctx: &mut Ctx) {
    let mut slots: Vec<(String, Vec<_>)> = Vec::new();
    let mut non_vaal = false;
    for (name, list) in &ctx.guards {
        if name == "Vaal Molten Shell" {
            slots.clear();
            non_vaal = false;
            slots.push((name.clone(), list.clone()));
            break;
        }
        if name.starts_with("Vaal") {
            slots.push((name.clone(), list.clone()));
        } else if !non_vaal {
            slots.push((name.clone(), list.clone()));
            non_vaal = true;
        }
    }
    if non_vaal {
        ctx.mod_db.set_condition("AffectedByNonVaalGuardSkill", true);
    }
    for (name, list) in slots {
        ctx.mod_db.set_condition("AffectedByGuardSkill", true);
        ctx.mod_db.set_condition(format!("AffectedBy{}", compact(&name)), true);
        merge_buff(&list, &mut ctx.buffs, &name);
    }
}

/// Adds the buffs, minion buffs, debuffs and curse slots to the databases and records
/// them on `env`.
fn apply(ctx: &Ctx, curse_slots: &[Curse]) {
    let env = ctx.env;
    let mod_db = &ctx.mod_db;
    let enemy_db = &ctx.enemy_db;
    let minion = ctx.minion();
    let main_cfg = ctx.main_cfg();
    for (name, list) in &ctx.buffs {
        mod_db.add_list(list);
        if !ctx.not_buff.contains(name) {
            mod_db.set_multiplier("BuffOnSelf", mod_db.multiplier("BuffOnSelf") + 1.0);
        }
        if let Some(minion) = &minion {
            let store = ModStore::new_list(None);
            store.add_list(list);
            add_minion_modifiers(&store, &main_cfg, minion);
        }
    }
    if let Some(minion) = &minion {
        for list in ctx.minion_buffs.values() {
            minion.mod_db().add_list(list);
        }
    }
    let mut debuffs = BTreeMap::new();
    for (name, list) in &ctx.debuffs {
        enemy_db.add_list(list);
        let store = ModStore::new_list(None);
        store.add_list(list);
        debuffs.insert(name.clone(), store);
    }
    let curse_count = curse_slots.iter().filter(|c| !c.is_mark).count();
    mod_db.set_multiplier("CurseOnEnemy", curse_count as f64);
    for slot in curse_slots {
        enemy_db.set_condition("Cursed", true);
        if slot.is_mark {
            enemy_db.set_condition("Marked", true);
        }
        if let Some(list) = &slot.mod_list {
            enemy_db.add_list(list);
        }
        if let Some(list) = &slot.buff_mod_list {
            mod_db.add_list(list);
        }
        if let (Some(list), Some(minion)) = (&slot.minion_buff_mod_list, &minion) {
            minion.mod_db().add_list(list);
        }
    }

    let mut perform = env.perform.borrow_mut();
    perform.buffs = ctx.buffs.clone();
    perform.minion_buffs = ctx.minion_buffs.clone();
    perform.debuffs = debuffs;
    perform.curse_slots = curse_slots.iter().map(|c| CurseSlot { name: c.name.clone(), mod_list: c.mod_list.clone() }).collect();
}
