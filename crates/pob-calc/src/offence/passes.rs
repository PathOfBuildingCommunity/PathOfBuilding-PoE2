//! `passList` and `combineStat` (`CalcOffence.lua`, "Configure damage passes").

use std::cell::RefCell;
use std::rc::Rc;

use pob_core::{Table, Value};

use super::{Combine, Ctx, DMG_TYPES, Pass, PassSource, push_line};
use crate::breakdown::{Breakdown, fmt};
use crate::model::{Output, OutputRef, TableExt};

/// Builds `passList`: one pass per attacking weapon, or a single pass over the skill data.
pub(super) fn build(ctx: &mut Ctx) {
    let skill = ctx.skill;
    let actor = ctx.actor;
    let mut passes = Vec::new();
    if !ctx.is_attack {
        passes.push(Pass {
            label: "Skill",
            source: PassSource::SkillData,
            cfg: ctx.skill_cfg.clone(),
            output: ctx.output.clone(),
            breakdown: ctx.breakdown.clone(),
        });
        ctx.passes = Rc::from(passes);
        return;
    }
    let main_hand = Output::new_ref();
    let off_hand = Output::new_ref();
    {
        let mut out = ctx.output.borrow_mut();
        out.set_child("MainHand", main_hand.clone());
        out.set_child("OffHand", off_hand.clone());
        let precise = ctx.env.perform.borrow().keystones_added.contains("Precise Technique");
        out.set("PreciseTechnique", if precise { Value::Bool(true) } else { Value::Nil });
    }
    let crit_override = ctx.skill_mod_list.override_num(Some(&ctx.skill_cfg), &["WeaponBaseCritChance"]);
    let skill_data = skill.skill_data.borrow().clone();
    let unarmed_source = || {
        let data = pob_data::global();
        let classes = data.constant("unarmedWeaponData");
        let id = ctx.env.class_id as usize;
        let entry = match classes.get(&id.to_string()) {
            Value::Nil => classes.idx(id),
            v => v,
        };
        entry.as_table().cloned().unwrap_or_default()
    };
    let apply_crit = |source: &mut Table| {
        if let Some(crit) = crit_override
            && source.opt_str("type").is_some_and(|t| t != "None")
        {
            source.set("CritChance", crit);
        }
        if let Some(crit) = skill_data.opt_num("CritChance") {
            source.set("CritChance", crit);
        }
    };
    let new_breakdown = |key: &str| {
        let b = ctx.breakdown.as_ref()?;
        let child = Breakdown::new_ref(ctx.skill_mod_list.clone(), None);
        b.borrow_mut().set_child(key, child.clone());
        Some(child)
    };
    if ctx.flag("weapon1Attack") {
        let breakdown = new_breakdown("MainHand");
        let cfg = with_skill_stats(&skill.weapon1_cfg, &main_hand);
        let mut source = if ctx.flag("unarmed") { unarmed_source() } else { actor.weapon_data1().borrow().clone() };
        let one_hand_mace = skill.granted_effect().weapon_types.as_ref().is_some_and(|w| w.contains("One Hand Mace"));
        if source.flag("FacebreakerItemDamage") && one_hand_mace {
            for damage_type in DMG_TYPES {
                let min = source.num(&format!("Facebreaker{damage_type}Min"));
                let max = source.num(&format!("Facebreaker{damage_type}Max"));
                source.set(format!("{damage_type}Min"), min);
                source.set(format!("{damage_type}Max"), max);
            }
        }
        apply_crit(&mut source);
        passes.push(Pass { label: "Main Hand", source: PassSource::Weapon(RefCell::new(source)), cfg, output: main_hand.clone(), breakdown });
    }
    if ctx.flag("weapon2Attack") {
        let breakdown = new_breakdown("OffHand");
        let cfg = with_skill_stats(&skill.weapon2_cfg, &off_hand);
        let mut source = if ctx.flag("unarmed") { unarmed_source() } else { actor.weapon_data2().borrow().clone() };
        apply_crit(&mut source);
        for ty in ["Physical", "Fire", "Cold"] {
            let (min, max) = (skill_data.opt_num(&format!("setOffHand{ty}Min")), skill_data.opt_num(&format!("setOffHand{ty}Max")));
            if let (Some(min), Some(max)) = (min, max) {
                source.set(format!("{ty}Min"), min);
                source.set(format!("{ty}Max"), max);
            }
        }
        if let Some(attack_time) = skill_data.opt_num("attackTime") {
            source.set("AttackRate", 1000.0 / attack_time);
        }
        passes.push(Pass { label: "Off Hand", source: PassSource::Weapon(RefCell::new(source)), cfg, output: off_hand.clone(), breakdown });
    }
    ctx.passes = Rc::from(passes);
}

/// `activeSkill.weaponNCfg.skillStats = output.<Hand>`, returning the pass's cfg.
fn with_skill_stats(cfg: &RefCell<Option<crate::mod_store::ModCfg>>, output: &OutputRef) -> crate::mod_store::ModCfg {
    let mut cfg = cfg.borrow_mut();
    let cfg = cfg.get_or_insert_with(Default::default);
    cfg.skill_stats = Some(output.clone());
    cfg.clone()
}

/// `combineStat(stat, mode, ...)`.
pub(super) fn combine_stat(ctx: &Ctx, stat: &str, mode: Combine) {
    let (main, off) = {
        let out = ctx.output.borrow();
        (out.child("MainHand").unwrap_or_else(Output::new_ref), out.child("OffHand").unwrap_or_else(Output::new_ref))
    };
    let main = main.borrow();
    let off = off.borrow();
    let both = ctx.flag("bothWeaponAttack");
    let combines_hits = ctx.skill.data_flag("combinesHitsWhenDualWielding");
    let sum = || main.num(stat) + off.num(stat);
    let value: Value = match mode {
        _ if matches!(mode, Combine::Or) || !both => {
            if main.value(stat).truthy() { main.value(stat).clone() } else { off.value(stat).clone() }
        }
        Combine::Average => (sum() / 2.0).into(),
        Combine::Crit => {
            if both && combines_hits {
                (sum() - main.num(stat) * off.num(stat) / 100.0).into()
            } else {
                (sum() / 2.0).into()
            }
        }
        Combine::HarmonicMean => {
            if main.num(stat) == 0.0 || off.num(stat) == 0.0 {
                0.0.into()
            } else {
                (2.0 / ((1.0 / main.num(stat)) + (1.0 / off.num(stat)))).into()
            }
        }
        Combine::Chance(chance_stat) => {
            let (Some(main_val), Some(off_val)) = (main.get(stat), off.get(stat)) else {
                drop((main, off));
                return combine_stat(ctx, stat, Combine::Or);
            };
            let main_chance = main.num(chance_stat) * main.num("HitChance");
            let off_chance = off.num(chance_stat) * off.num("HitChance");
            let main_portion = main_chance / (main_chance + off_chance);
            let off_portion = off_chance / (main_chance + off_chance);
            let total = main_val * main_portion + off_val * off_portion;
            ctx.output.borrow_mut().set(stat, total);
            if let Some(b) = &ctx.breakdown {
                let lines = [
                    "Contribution from Main Hand:".to_string(),
                    fmt("%.1f", &[main_val.into()]),
                    fmt("x %.3f ^8(portion of instances created by main hand)", &[main_portion.into()]),
                    fmt("= %.1f", &[(main_val * main_portion).into()]),
                    "Contribution from Off Hand:".to_string(),
                    fmt("%.1f", &[off_val.into()]),
                    fmt("x %.3f ^8(portion of instances created by off hand)", &[off_portion.into()]),
                    fmt("= %.1f", &[(off_val * off_portion).into()]),
                    "Total:".to_string(),
                    fmt("%.1f + %.1f", &[(main_val * main_portion).into(), (off_val * off_portion).into()]),
                    fmt("= %.1f", &[total.into()]),
                ];
                for line in lines {
                    push_line(b, stat, line);
                }
            }
            return;
        }
        Combine::ChanceAilment(chance_stat) => {
            let (Some(main_val), Some(off_val)) = (main.get(stat), off.get(stat)) else {
                let from_main = main.value(stat).truthy();
                drop((main, off));
                combine_stat(ctx, stat, Combine::Or);
                if let Some(b) = &ctx.breakdown {
                    let hand = if from_main { "Main Hand" } else { "Off Hand" };
                    push_line(b, stat, fmt("All ailment stacks comes from %s", &[hand.into()]));
                }
                return;
            };
            let main_chance = main.num(chance_stat) * main.num("HitChance");
            let off_chance = off.num(chance_stat) * off.num("HitChance");
            // The Lua computes the portions but does not use them here.
            let _ = (main_chance, off_chance);
            let max_instance = main_val.max(off_val);
            let min_instance = main_val.min(off_val);
            let stack_name = format!("{}Stacks", stat.replace("DPS", ""));
            let (stacks, stacks_max) = {
                let out = ctx.output.borrow();
                (out.get(&stack_name).unwrap_or(1.0), out.get(&format!("{stack_name}Max")).unwrap_or(1.0))
            };
            let max_instance_stacks = (stacks / stacks_max).min(1.0);
            let total = max_instance * max_instance_stacks + min_instance * (1.0 - max_instance_stacks);
            ctx.output.borrow_mut().set(stat, total);
            if let Some(b) = &ctx.breakdown {
                let mut lines = vec![
                    String::new(),
                    fmt("%.2f%% of ailment stacks use maximum damage", &[(max_instance_stacks * 100.0).into()]),
                    fmt("Max Damage comes from %s", &[(if main_val >= off_val { "Main Hand" } else { "Off Hand" }).into()]),
                    fmt("= %.1f", &[(max_instance * max_instance_stacks).into()]),
                ];
                if max_instance_stacks < 1.0 {
                    lines.push(fmt("%.2f%% of ailment stacks use non-maximum damage", &[((1.0 - max_instance_stacks) * 100.0).into()]));
                    lines.push(fmt("= %.1f", &[(min_instance * (1.0 - max_instance_stacks)).into()]));
                }
                lines.push(String::new());
                lines.push("Total:".to_string());
                if max_instance_stacks < 1.0 {
                    lines.push(fmt(
                        "%.1f + %.1f",
                        &[(max_instance * max_instance_stacks).into(), (min_instance * (1.0 - max_instance_stacks)).into()],
                    ));
                }
                lines.push(fmt("= %.1f", &[total.into()]));
                for line in lines {
                    push_line(b, stat, line);
                }
            }
            return;
        }
        Combine::Dps => {
            let total = sum();
            (if combines_hits { total } else { total / 2.0 }).into()
        }
        Combine::Or => unreachable!(),
    };
    drop((main, off));
    ctx.output.borrow_mut().set(stat, value);
}
