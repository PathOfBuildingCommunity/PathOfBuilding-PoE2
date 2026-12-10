//! PvP hit damage of a damage pass (`CalcOffence.lua`, "Calculate PvP values").

use super::hit::hit_speed;
use super::hit_damage::HitTotals;
use super::{Ctx, Pass};
use crate::breakdown::fmt;
use crate::model::TableExt;

const PVP_FLAGS: [&str; 6] = ["isPvP", "notAttackPvP", "attackPvP", "weapon1AttackPvP", "weapon2AttackPvP", "notAveragePvP"];

pub(super) fn run(ctx: &Ctx, pass: &Pass, totals: &HitTotals) {
    for flag in PVP_FLAGS {
        ctx.set_flag(flag, false);
    }
    if !ctx.env.config_input().flag("PvpScaling") {
        return;
    }
    ctx.set_flag("isPvP", true);
    ctx.set_flag("attackPvP", ctx.flag("attack"));
    ctx.set_flag("notAttackPvP", !ctx.flag("attack"));
    ctx.set_flag("weapon1AttackPvP", ctx.flag("weapon1Attack"));
    ctx.set_flag("weapon2AttackPvP", ctx.flag("weapon2Attack"));
    ctx.set_flag("notAveragePvP", ctx.flag("notAverage"));

    let tvalue = pvp_tvalue(ctx, pass);
    let multiplier = ctx.skill_mod_list.more(Some(&pass.cfg), &["PvpDamageMultiplier"]);
    let data = pob_data::global();
    let non_elemental1 = data.misc_num("PvpNonElemental1");
    let non_elemental2 = data.misc_num("PvpNonElemental2");
    let elemental1 = data.misc_num("PvpElemental1");
    let elemental2 = data.misc_num("PvpElemental2");

    let (average_hit, hit_chance, dps_multiplier, non_elemental_avg) = {
        let out = pass.output.borrow();
        (out.num("AverageHit"), out.num("HitChance"), out.num("DpsMultiplier"), out.num("PhysicalHitAverage") + out.num("ChaosHitAverage"))
    };
    let percentage_non_elemental = non_elemental_avg / (totals.hit_min + totals.hit_max) * 2.0;
    let percentage_elemental = 1.0 - percentage_non_elemental;
    let portion_non_elemental =
        (average_hit / tvalue / non_elemental2).powf(non_elemental1) * tvalue * non_elemental2 * percentage_non_elemental;
    let portion_elemental = (average_hit / tvalue / elemental2).powf(elemental1) * tvalue * elemental2 * percentage_elemental;
    let pvp_average_hit = (portion_non_elemental + portion_elemental) * multiplier;
    let pvp_average_damage = pvp_average_hit * hit_chance / 100.0;
    let pvp_total_dps = pvp_average_damage * hit_speed(ctx) * dps_multiplier;
    let not_nan = |v: f64| if v.is_nan() { 0.0 } else { v };
    let (pvp_average_hit, pvp_average_damage) = (not_nan(pvp_average_hit), not_nan(pvp_average_damage));
    {
        let mut out = pass.output.borrow_mut();
        out.set("PvpAverageHit", pvp_average_hit);
        out.set("PvpAverageDamage", pvp_average_damage);
        out.set("PvpTotalDPS", not_nan(pvp_total_dps));
    }

    let Some(b) = &pass.breakdown else { return };
    let percent_both = percentage_non_elemental > 0.0 && percentage_elemental > 0.0;
    let mut lines = vec![
        fmt(
            "Pvp Formula is (D/(T*M))^E*T*%s, where D is the damage, T is the time taken,",
            &[(if percent_both { "M*P" } else { "M" }).into()],
        ),
        fmt(
            " M is the multiplier%s",
            &[(if percent_both {
                ", E is the exponent and P is the percentage of that type (ele or non ele)"
            } else {
                " and E is the exponent"
            })
            .into()],
        ),
    ];
    if percent_both {
        lines.push(fmt(
            "(M= %.1f for ele and %.1f for non-ele)(E= %.2f for ele and %.2f for non-ele)",
            &[elemental2.into(), non_elemental2.into(), elemental1.into(), non_elemental1.into()],
        ));
        for (m, e, percentage, portion) in [
            (non_elemental2, non_elemental1, percentage_non_elemental, portion_non_elemental),
            (elemental2, elemental1, percentage_elemental, portion_elemental),
        ] {
            lines.push(fmt(
                "(%.1f / (%.2f * %.1f)) ^ %.2f * %.2f * %.1f * %.2f = %.1f",
                &[average_hit.into(), tvalue.into(), m.into(), e.into(), tvalue.into(), m.into(), percentage.into(), portion.into()],
            ));
        }
        lines
            .push(fmt("(portionNonElemental + portionElemental)%s", &[(if multiplier != 1.0 { " * PvP multiplier" } else { " " }).into()]));
        if multiplier != 1.0 {
            lines.push(fmt("(%.1f + %.1f) * %g", &[portion_non_elemental.into(), portion_elemental.into(), multiplier.into()]));
        } else {
            lines.push(fmt("%.1f + %.1f", &[portion_non_elemental.into(), portion_elemental.into()]));
        }
    } else if percentage_elemental <= 0.0 {
        lines.push(fmt("(M= %.1f for non-ele)(E= %.2f for non-ele)", &[non_elemental2.into(), non_elemental1.into()]));
        lines.push(fmt(
            "(%.1f / (%.2f * %.1f)) ^ %.2f * %.2f * %.1f = %.1f",
            &[
                average_hit.into(),
                tvalue.into(),
                non_elemental2.into(),
                non_elemental1.into(),
                tvalue.into(),
                non_elemental2.into(),
                portion_non_elemental.into(),
            ],
        ));
        if multiplier != 1.0 {
            lines.push(fmt("%.1f * %g ^8(portionNonElemental * PvP multiplier)", &[portion_non_elemental.into(), multiplier.into()]));
        }
    } else if percentage_non_elemental <= 0.0 {
        lines.push(fmt("(M= %.1f for ele)(E= %.2f for ele)", &[elemental2.into(), elemental1.into()]));
        lines.push(fmt(
            "(%.1f / (%.2f * %.1f)) ^ %.2f * %.2f * %.1f = %.1f",
            &[
                average_hit.into(),
                tvalue.into(),
                elemental2.into(),
                elemental1.into(),
                tvalue.into(),
                elemental2.into(),
                portion_elemental.into(),
            ],
        ));
        if multiplier != 1.0 {
            lines.push(fmt("%.1f * %g ^8(portionElemental * PvP multiplier)", &[portion_elemental.into(), multiplier.into()]));
        }
    }
    lines.push(fmt("= %.1f", &[pvp_average_hit.into()]));
    b.borrow_mut().set_lines("PvpAverageHit", lines);
    if ctx.is_attack {
        let lines = vec![
            fmt("%s:", &[pass.label.into()]),
            fmt("%.1f ^8(average pvp hit)", &[pvp_average_hit.into()]),
            fmt("x %.2f ^8(chance to hit)", &[(hit_chance / 100.0).into()]),
            fmt("= %.1f", &[pvp_average_damage.into()]),
        ];
        b.borrow_mut().set_lines("PvpAverageDamage", lines);
    }
}

/// `PvpTvalue`: the time a use takes, from the config override, the cooldown, the
/// mine/trap throwing time or the hit rate.
fn pvp_tvalue(ctx: &Ctx, pass: &Pass) -> f64 {
    if let Some(tvalue) = ctx.env.config_input().opt_num("multiplierPvpTvalueOverride") {
        return tvalue / 1000.0;
    }
    let action_speed_mod = ctx.output.borrow().num("ActionSpeedMod");
    let tvalue = if let Some(cooldown) = ctx.skill.data_num("cooldown") {
        cooldown
    } else if ctx.flag("mine") {
        pass.output.borrow().get("MineLayingTime").unwrap_or(1.0) / action_speed_mod
    } else if ctx.flag("trap") {
        pass.output.borrow().get("TrapThrowingTime").unwrap_or(1.0) / action_speed_mod
    } else {
        1.0 / (hit_speed(ctx) / action_speed_mod) * ctx.skill_mod_list.more(Some(&pass.cfg), &["PvpTvalueMultiplier"])
    };
    if tvalue > 2147483647.0 { 1.0 } else { tvalue }
}
