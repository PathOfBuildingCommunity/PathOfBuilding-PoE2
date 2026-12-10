//! Knockback chance and distance, enemy stun modifiers and Impale for a pass.

use pob_core::common::{round, round_to};
use pob_core::{ModFlag, ModType, Table};

use super::Scope;
use crate::breakdown::fmt;
use crate::calc_tools::{mod_mult, val};
use crate::mod_store::ModCfg;

/// "Calculate knockback chance/distance".
pub(super) fn knockback(scope: &Scope) {
    let ctx = scope.ctx;
    let self_chance = ctx.enemy_db.sum(ModType::Base, None, &["SelfKnockbackChance"]);
    let chance = {
        let out = scope.output().borrow();
        let crit_chance = out.num("CritChance");
        (out.num("KnockbackChanceOnHit") * (1.0 - crit_chance / 100.0) + out.num("KnockbackChanceOnCrit") * crit_chance / 100.0 + self_chance)
            .min(100.0)
    };
    scope.set_out("KnockbackChance", chance);
    if chance <= 0.0 {
        return;
    }
    let distance = round(4.0 * mod_mult(&ctx.skill_mod_list, Some(scope.cfg()), &["EnemyKnockbackDistance"]));
    scope.set_out("KnockbackDistance", distance);
    if let Some(b) = scope.breakdown() {
        b.borrow_mut().set("KnockbackDistance", Table::new().with("radius", distance));
    }
}

/// "Calculate enemy stun modifiers": the stun threshold modifier and stun duration.
pub(super) fn stun(scope: &Scope) {
    let ctx = scope.ctx;
    let sml = &ctx.skill_mod_list;
    let enemy_db = &ctx.enemy_db;
    let cfg = Some(scope.cfg());
    let threshold_reduction = -sml.sum(ModType::Inc, cfg, &["EnemyStunThreshold"]);
    let threshold_mod = if threshold_reduction > 75.0 {
        1.0 - (75.0 + (threshold_reduction - 75.0) * 25.0 / (threshold_reduction - 50.0)) / 100.0
    } else {
        1.0 - threshold_reduction / 100.0
    };
    scope.set_out("EnemyStunThresholdMod", threshold_mod);
    let base = ctx.skill.data_num("baseStunDuration").unwrap_or(0.35);
    let inc_dur = sml.sum(ModType::Inc, cfg, &["EnemyStunDuration"]);
    let inc_dur_crit = sml.sum(ModType::Inc, cfg, &["EnemyStunDurationOnCrit"]);
    let more_dur = sml.more(cfg, &["EnemyStunDuration"]);
    let chance_to_double = (sml.sum(ModType::Base, cfg, &["DoubleEnemyStunDurationChance"])
        + enemy_db.sum(ModType::Base, cfg, &["SelfDoubleStunDurationChance"]))
    .min(100.0);
    let inc_recov = enemy_db.sum(ModType::Inc, None, &["StunRecovery"]);
    let crit_chance = scope.out_num("CritChance");
    let mut minimum = base * more_dur / (1.0 + inc_recov / 100.0);
    let mut maximum = minimum;
    let mut duration;
    if inc_dur_crit != 0.0 && crit_chance != 0.0 {
        if crit_chance == 100.0 {
            minimum *= 1.0 + (inc_dur + inc_dur_crit) / 100.0;
            maximum = minimum;
            duration = minimum;
        } else {
            duration = minimum * (1.0 + (inc_dur + inc_dur_crit * crit_chance / 100.0) / 100.0);
            minimum *= 1.0 + inc_dur / 100.0;
            maximum *= 1.0 + (inc_dur + inc_dur_crit) / 100.0;
        }
    } else {
        minimum *= 1.0 + inc_dur / 100.0;
        maximum = minimum;
        duration = minimum;
    }
    if chance_to_double != 0.0 {
        if chance_to_double == 100.0 {
            minimum *= 2.0;
        }
        maximum *= 2.0;
        duration *= 1.0 + chance_to_double / 100.0;
    }
    scope.set_out("EnemyStunDuration", duration);
    let Some(b) = scope.breakdown() else { return };
    if duration == base {
        return;
    }
    let mut lines = vec![fmt("%.2fs ^8(base duration)", &[base.into()])];
    if inc_dur != 0.0 || (inc_dur_crit != 0.0 && crit_chance != 0.0) {
        lines.push(fmt(
            "x %.2f ^8(increased/reduced stun duration)",
            &[(1.0 + (inc_dur + inc_dur_crit * crit_chance / 100.0) / 100.0).into()],
        ));
    }
    if more_dur != 1.0 {
        lines.push(fmt("x %.2f ^8(more/less stun duration)", &[more_dur.into()]));
    }
    if chance_to_double != 0.0 {
        lines.push(fmt("x %.2f ^8(chance to double stun duration)", &[(1.0 + chance_to_double / 100.0).into()]));
    }
    if inc_recov != 0.0 {
        lines.push(fmt("/ %.2f ^8(increased/reduced enemy stun recovery)", &[(1.0 + inc_recov / 100.0).into()]));
    }
    lines.push(fmt("= %.2fs", &[duration.into()]));
    if minimum != maximum {
        lines.push(fmt("(minimum: %.2fs, maximum: %.2fs)", &[minimum.into(), maximum.into()]));
    }
    let enemy = ctx.actor.enemy().expect("actor has an enemy");
    let enemy_action_speed = crate::perform::action_speed_mod(&enemy);
    if enemy_action_speed != 1.0 {
        lines.push(fmt("/ %.2f ^8(enemy action speed)", &[enemy_action_speed.into()]));
        lines.push(fmt(
            "= %.2fs (note that for effects that care about duration this is ignored)",
            &[(duration / enemy_action_speed).into()],
        ));
        if minimum != maximum {
            lines.push(fmt(
                "(minimum: %.2fs, maximum: %.2fs)",
                &[(minimum / enemy_action_speed).into(), (maximum / enemy_action_speed).into()],
            ));
        }
    }
    b.borrow_mut().set_lines("EnemyStunDuration", lines);
}

/// "Calculate impale chance and modifiers".
pub(super) fn impale(scope: &Scope) {
    let ctx = scope.ctx;
    let (impale_chance_on_hit, impale_chance_on_crit, crit_chance) =
        (scope.out_num("ImpaleChance"), scope.out_num("ImpaleChanceOnCrit"), scope.out_num("CritChance") / 100.0);
    if !ctx.can_deal("Physical") || impale_chance_on_hit + impale_chance_on_crit <= 0.0 {
        return;
    }
    let sml = &ctx.skill_mod_list;
    let enemy_db = &ctx.enemy_db;
    let cfg = Some(scope.cfg());
    ctx.set_flag("impale", true);
    let impale_chance = (impale_chance_on_hit / 100.0).min(1.0) * (1.0 - crit_chance) + (impale_chance_on_crit / 100.0).min(1.0) * crit_chance;
    let max_stacks = sml.sum(ModType::Base, cfg, &["ImpaleStacksMax"]) * (1.0 + sml.sum(ModType::Base, cfg, &["ImpaleAdditionalDurationChance"]) / 100.0);
    let config_stacks = enemy_db.sum(ModType::Base, cfg, &["Multiplier:ImpaleStacks"]);
    let impale_stacks = max_stacks.min(config_stacks);

    let data = pob_data::global();
    let base_stored_damage = data.misc_num("ImpaleStoredDamageBase");
    let stored_inc_on_bleed = sml.sum(ModType::Inc, cfg, &["ImpaleEffectOnBleed"]) * sml.sum(ModType::Base, cfg, &["BleedChance"]) / 100.0;
    let stored_inc = (sml.sum(ModType::Inc, cfg, &["ImpaleEffect"]) + stored_inc_on_bleed) / 100.0;
    let stored_more = round_to(sml.more(cfg, &["ImpaleEffect"]), 2);
    let stored_modifier = (1.0 + stored_inc) * stored_more;
    let impale_stored_damage = base_stored_damage * stored_modifier;
    let impale_hit_damage_mod = impale_stored_damage * impale_stacks;

    let enemy_armour = val(enemy_db, "Armour", None).max(0.0);
    let physical_avg = ctx.output.borrow().num("PhysicalStoredCombinedAvg");
    let armour_reduction = crate::defence::armour_reduction_f(enemy_armour, impale_hit_damage_mod * physical_avg);
    let mut impale_resist = (enemy_db.sum(ModType::Base, None, &["PhysicalDamageReduction"])
        + sml.sum(ModType::Base, cfg, &["EnemyImpalePhysicalDamageReduction"])
        + armour_reduction)
        .max(0.0)
        .min(data.misc_num("EnemyPhysicalDamageReductionCap"));
    if sml.flag(cfg, &["IgnoreEnemyImpalePhysicalDamageReduction"]) {
        impale_resist = 0.0;
    }
    let taken_cfg = Some(ModCfg::flags(ModFlag::Hit));
    let taken_names = ["DamageTaken", "PhysicalDamageTaken", "ReflectedDamageTaken"];
    let impale_taken = (1.0 + enemy_db.sum(ModType::Inc, taken_cfg.as_ref(), &taken_names) / 100.0) * enemy_db.more(taken_cfg.as_ref(), &taken_names);
    let impale_dmg_modifier = impale_hit_damage_mod * (1.0 - impale_resist / 100.0) * impale_chance * impale_taken;

    scope.set_global("ImpaleStacksMax", max_stacks);
    scope.set_global("ImpaleStacks", impale_stacks);
    scope.set_out("ImpaleStoredDamage", impale_stored_damage * 100.0);
    scope.set_out("ImpaleModifier", 1.0 + impale_dmg_modifier);

    let Some(b) = scope.breakdown() else { return };
    let mut bd = b.borrow_mut();
    bd.set_lines(
        "ImpaleStoredDamage",
        vec![
            "10% ^8(base value)".to_string(),
            fmt("x %.2f ^8(increased effectiveness)", &[stored_modifier.into()]),
            fmt("= %.1f%%", &[(impale_stored_damage * 100.0).into()]),
        ],
    );
    let mut lines = vec![
        fmt("%d ^8(number of stacks, can be overridden in the Configuration tab)", &[impale_stacks.into()]),
        fmt("x %.3f ^8(stored damage)", &[impale_stored_damage.into()]),
        fmt("x %.2f ^8(impale chance)", &[impale_chance.into()]),
        fmt("x %.2f ^8(impale enemy physical damage reduction)", &[(1.0 - impale_resist / 100.0).into()]),
    ];
    if impale_taken != 1.0 {
        lines.push(fmt("x %.2f ^8(impale enemy damage taken)", &[impale_taken.into()]));
    }
    lines.push(fmt("= %.3f ^8(impale damage multiplier)", &[impale_dmg_modifier.into()]));
    bd.set_lines("ImpaleModifier", lines);
}
