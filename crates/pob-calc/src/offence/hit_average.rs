//! Average hit, average damage, hit DPS and burst damage of a damage pass
//! (`CalcOffence.lua`, "Calculate average damage and final DPS").

use super::hit::hit_speed;
use super::hit_damage::HitTotals;
use super::{Ctx, Pass};
use crate::breakdown::fmt;
use crate::calc_tools::mod_mult;

pub(super) fn run(ctx: &Ctx, pass: &Pass, totals: &HitTotals) {
    let sml = &ctx.skill_mod_list;
    let fake_hit = ctx.flag("fakeHit");
    let monster_explode = ctx.flag("monsterExplode");
    let hit_chance_is_explode_chance = ctx.skill.data_flag("hitChanceIsExplodeChance");
    let (crit_chance, average_hit, average_damage, hit_chance, average_burst_hits) = {
        let mut out = pass.output.borrow_mut();
        let crit_chance = out.num("CritChance");
        let mut average_hit = totals.hit_avg * (1.0 - crit_chance / 100.0) + totals.crit_avg * crit_chance / 100.0;
        if fake_hit {
            average_hit = 0.0;
        }
        out.set("AverageHit", average_hit);
        if monster_explode {
            out.set("AverageHitToMonsterLifePercentage", average_hit / ctx.monster_life * 100.0);
            if hit_chance_is_explode_chance {
                let explode_chance = out.value("ExplodeChance").clone();
                out.set("HitChance", explode_chance);
            }
        }
        let hit_chance = out.num("HitChance");
        let average_damage = average_hit * hit_chance / 100.0;
        out.set("AverageDamage", average_damage);
        (crit_chance, average_hit, average_damage, hit_chance, out.get("AverageBurstHits").unwrap_or(1.0))
    };
    ctx.output.borrow_mut().set("AverageBurstHits", average_burst_hits);
    let repeat_penalty = if sml.flag(None, &["HasSeals"]) && sml.flag(None, &["DamageSeal"]) && !sml.flag(None, &["NoRepeatBonuses"]) {
        mod_mult(sml, Some(&ctx.skill_cfg), &["SealRepeatPenalty"])
    } else {
        1.0
    };
    let average_burst_damage = average_damage + average_damage * (average_burst_hits - 1.0) * repeat_penalty;
    {
        let mut global = ctx.output.borrow_mut();
        global.set("AverageBurstDamage", average_burst_damage);
        global.set("ShowBurst", average_burst_hits > 1.0);
    }
    let speed = hit_speed(ctx);
    {
        let mut out = pass.output.borrow_mut();
        let total_dps = average_damage * speed * out.num("DpsMultiplier") * ctx.quantity_multiplier;
        out.set("TotalDPS", total_dps);
    }

    if let Some(b) = &pass.breakdown {
        let crit_effect = pass.output.borrow().get("CritEffect");
        if crit_effect != Some(1.0) && !fake_hit {
            let skill_cfg = Some(&ctx.skill_cfg);
            let lucky_hits = sml.flag(skill_cfg, &["LuckyHits"]);
            let mut lines = Vec::new();
            if lucky_hits {
                lines.push(fmt(
                    "(1/3) x %d + (2/3) x %d = %.1f ^8(average from non-crits)",
                    &[totals.hit_min.into(), totals.hit_max.into(), totals.hit_avg.into()],
                ));
            }
            if sml.flag(skill_cfg, &["CritLucky"]) || lucky_hits {
                lines.push(fmt(
                    "(1/3) x %d + (2/3) x %d = %.1f ^8(average from crits)",
                    &[totals.crit_min.into(), totals.crit_max.into(), totals.crit_avg.into()],
                ));
                lines.push(String::new());
            }
            lines.push(fmt("%.1f x (1 - %.4f) ^8(damage from non-crits)", &[totals.hit_avg.into(), (crit_chance / 100.0).into()]));
            lines.push(fmt("+ %.1f x %.4f ^8(damage from crits)", &[totals.crit_avg.into(), (crit_chance / 100.0).into()]));
            lines.push(fmt("= %.1f", &[average_hit.into()]));
            b.borrow_mut().set_lines("AverageHit", lines);
        }
        if hit_chance < 100.0 {
            let lines = vec![
                fmt("%s:", &[pass.label.into()]),
                fmt("%.1f ^8(average hit)", &[average_hit.into()]),
                fmt("x %.2f ^8(chance to hit)", &[(hit_chance / 100.0).into()]),
                fmt("= %.1f", &[average_damage.into()]),
            ];
            b.borrow_mut().set_lines("AverageDamage", lines);
        }
    }

    if average_burst_damage > 0.0
        && let Some(b) = &ctx.breakdown
    {
        let mut lines = vec![fmt("%.1f ^8(average hit)", &[average_hit.into()])];
        if hit_chance < 100.0 {
            lines.push(fmt("x %.2f ^8(chance to hit)", &[(hit_chance / 100.0).into()]));
        }
        if repeat_penalty < 1.0 {
            lines.push(fmt("x %.2f ^8(number of repeats)", &[(average_burst_hits - 1.0).into()]));
            lines.push(fmt("x %.2f ^8(repeat penalty)", &[repeat_penalty.into()]));
            lines.push(fmt("= %.1f ^8(repeat damage total)", &[(average_burst_damage - average_damage).into()]));
            lines.push(String::new());
            lines.push(fmt("+ %.1f ^8(first hit)", &[average_hit.into()]));
            if hit_chance < 100.0 {
                lines.push(fmt("x %.2f ^8(chance to hit)", &[(hit_chance / 100.0).into()]));
            }
        } else {
            lines.push(fmt("x %.2f ^8(number of hits)", &[average_burst_hits.into()]));
        }
        lines.push(fmt("= %.1f ^8(total burst damage)", &[average_burst_damage.into()]));
        b.borrow_mut().set_lines("AverageBurstDamage", lines);
    }
}
