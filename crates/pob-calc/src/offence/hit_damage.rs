//! The crit and non-crit hit passes of the damage pass loop (`CalcOffence.lua`,
//! "Calculate hit damage for each damage type"): per-type hit damage, the stored
//! pre-mitigation averages and enemy mitigation.

use pob_core::{ModType, Value};

use super::helpers::calc_damage;
use super::{Ctx, DMG_TYPES, Pass, hit_resist, is_elemental, push_line};
use crate::breakdown::fmt;

/// `totalHitMin`, `totalHitMax`, `totalHitAvg` and their crit counterparts.
#[derive(Default)]
pub(super) struct HitTotals {
    pub hit_min: f64,
    pub hit_max: f64,
    pub hit_avg: f64,
    pub crit_min: f64,
    pub crit_max: f64,
    pub crit_avg: f64,
}

pub(super) fn run(ctx: &Ctx, pass: &Pass) -> HitTotals {
    let mut totals = HitTotals::default();

    // Pass 1 is crit damage, pass 2 is non-crit damage.
    for crit in [true, false] {
        pass.cfg.skill_cond.set("CriticalStrike", crit);
        for damage_type in DMG_TYPES {
            let (min, max, avg) = if ctx.flag("hit") && ctx.can_deal(damage_type) {
                damage_type_hit(ctx, pass, damage_type, crit)
            } else {
                if let Some(b) = &pass.breakdown {
                    b.borrow_mut().set_lines(damage_type, vec![format!("You can't deal {damage_type} damage")]);
                }
                (0.0, 0.0, 0.0)
            };
            let mut out = pass.output.borrow_mut();
            if crit {
                out.set(format!("{damage_type}CritMin"), min);
                out.set(format!("{damage_type}CritMax"), max);
                out.set(format!("{damage_type}CritAverage"), avg);
                totals.crit_avg += avg;
                totals.crit_min += min;
                totals.crit_max += max;
            } else {
                out.set(format!("{damage_type}Min"), min);
                out.set(format!("{damage_type}Max"), max);
                out.set(format!("{damage_type}HitAverage"), avg);
                totals.hit_avg += avg;
                totals.hit_min += min;
                totals.hit_max += max;
            }
        }
    }
    totals
}

/// The min, max and average hit of one damage type in one hit pass, after the damage
/// multipliers, luck and (in effective mode) enemy mitigation.
fn damage_type_hit(ctx: &Ctx, pass: &Pass, damage_type: &'static str, crit: bool) -> (f64, f64, f64) {
    let sml = &ctx.skill_mod_list;
    let skill_cfg = Some(&ctx.skill_cfg);
    let breakdown = pass.breakdown.as_ref().filter(|_| !crit);
    let (mut min, mut max, row) = calc_damage(ctx, &pass.output, &pass.cfg, breakdown.is_some(), damage_type, 0, None);
    let warcry_max_hit = sml.flag(None, &["Condition:WarcryMaxHit"]);
    if let Some(b) = breakdown {
        if let Some(row) = row {
            let mut bd = b.borrow_mut();
            if let Some(types) = bd.entry(damage_type).map.get_mut("damageTypes").and_then(Value::as_table_mut) {
                types.push(row);
            }
        }
        for line in hit_damage_lines(ctx, pass, min, max, warcry_max_hit) {
            push_line(b, damage_type, line);
        }
    }

    let all_mult = {
        let out = pass.output.borrow();
        let global = ctx.output.borrow();
        let warcry = global.num(if warcry_max_hit { "MaxOffensiveWarcryEffect" } else { "OffensiveWarcryEffect" });
        out.num("ScaledDamageEffect")
            * out.num("FistOfWarDamageEffect")
            * out.num("AncestralCallDamageEffect")
            * out.num("AncestralEmpowermentDamageEffect")
            * out.num("AncestralEmpowermentCombinedDamageEffect")
            * warcry
    };
    pass.output.borrow_mut().set("allMult", all_mult);
    let all_mult = if crit { all_mult * pass.output.borrow().num("CritMultiplier") } else { all_mult };
    min *= all_mult;
    max *= all_mult;

    let lucky = sml.flag(skill_cfg, &["LuckyHits"])
        || (!crit && damage_type == "Lightning" && sml.flag(skill_cfg, &["LightningNoCritLucky"]))
        || (crit && sml.flag(skill_cfg, &["CritLucky"]))
        || (is_elemental(damage_type) && sml.flag(skill_cfg, &["ElementalLuckHits"]));
    let lucky_chance = if lucky {
        1.0
    } else {
        sml.sum(ModType::Base, skill_cfg, &[&format!("{damage_type}LuckyHitsChance"), "LuckyHitsChance"]).min(100.0) / 100.0
    };
    let avg_not_lucky = min / 2.0 + max / 2.0;
    let avg_lucky = min / 3.0 + 2.0 * max / 3.0;
    let mut avg = avg_not_lucky * (1.0 - lucky_chance) + avg_lucky * lucky_chance;

    store_pre_mitigation(pass, damage_type, crit, min, max, avg);

    if (min != 0.0 || max != 0.0) && ctx.env.mode_effective.get() {
        let eff_mult = hit_resist::effective_multiplier(ctx, pass, damage_type, avg, crit);
        min *= eff_mult;
        max *= eff_mult;
        avg *= eff_mult;
    }
    if let Some(b) = breakdown {
        push_line(b, damage_type, fmt("= %d to %d", &[min.into(), max.into()]));
    }
    (min, max, avg)
}

/// The "Hit damage:" lines of `breakdown[damageType]`.
fn hit_damage_lines(ctx: &Ctx, pass: &Pass, min: f64, max: f64, warcry_max_hit: bool) -> Vec<String> {
    let out = pass.output.borrow();
    let global = ctx.output.borrow();
    let mut lines = vec!["Hit damage:".to_string(), fmt("%d to %d ^8(total damage)", &[min.into(), max.into()])];
    let double = out.num("DoubleDamageEffect");
    let triple = out.num("TripleDamageEffect");
    let double_chance = out.num("DoubleDamageChance");
    let triple_chance = out.num("TripleDamageChance");
    if double != 0.0 {
        if triple != 0.0 {
            lines.push(fmt(
                "x %.2f ^8(1 + %.2f + %.2f multiplier from %.1f%% chance to deal double damage and %d%% chance to deal triple damage)",
                &[(1.0 + double + triple).into(), double.into(), triple.into(), double_chance.into(), triple_chance.into()],
            ));
        } else {
            lines.push(fmt("x %.2f ^8(multiplier from %d%% chance to deal double damage)", &[(1.0 + double).into(), double_chance.into()]));
        }
    } else if triple != 0.0 {
        lines.push(fmt("x %.2f ^8(multiplier from %d%% chance to deal triple damage)", &[(1.0 + triple).into(), triple_chance.into()]));
    }
    let effects = [
        ("FistOfWarDamageEffect", "x %.2f ^8(fist of war effect modifier)"),
        ("AncestralCallDamageEffect", "x %.2f ^8(ancestral call effect modifier)"),
        ("AncestralEmpowermentDamageEffect", "x %.2f ^8(ancestral empowerment effect modifier)"),
        ("AncestralEmpowermentCombinedDamageEffect", "x %.2f ^8(ancestral empowerment combined effect modifier)"),
    ];
    for (stat, line) in effects {
        let effect = out.num(stat);
        if effect != 1.0 {
            lines.push(fmt(line, &[effect.into()]));
        }
    }
    let warcry = global.num("OffensiveWarcryEffect");
    if warcry != 1.0 && !warcry_max_hit {
        lines.push(fmt("x %.2f ^8(aggregated warcry exerted effect modifier)", &[warcry.into()]));
    }
    let max_warcry = global.num("MaxOffensiveWarcryEffect");
    if max_warcry != 1.0 && warcry_max_hit {
        lines.push(fmt("x %.2f ^8(aggregated max warcry exerted effect modifier)", &[max_warcry.into()]));
    }
    lines
}

/// The pre-resist/armour/penetration hit damage kept for the ailment calculations.
fn store_pre_mitigation(pass: &Pass, damage_type: &str, crit: bool, min: f64, max: f64, avg: f64) {
    let mut out = pass.output.borrow_mut();
    let crit_chance = out.num("CritChance") / 100.0;
    let (portion, kind) = if crit { (crit_chance, "Crit") } else { (1.0 - crit_chance, "Hit") };
    let combined = format!("{damage_type}StoredCombinedAvg");
    let stored = out.num(&combined) + avg * portion;
    out.set(combined, stored);
    out.set(format!("{damage_type}Stored{kind}Avg"), avg);
    out.set(format!("{damage_type}Stored{kind}Min"), min);
    out.set(format!("{damage_type}Stored{kind}Max"), max);
}
