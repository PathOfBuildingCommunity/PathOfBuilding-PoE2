//! Combining the hands' crit and DPS stats, `DisplayDamage`, the `TotalDPS` breakdown,
//! summon speed and the combined leech (`CalcOffence.lua`, "Combine crit stats, average
//! damage and DPS" to "Leech (combined)").

use pob_core::{SkillType, Table, Value};

use super::{Combine, Ctx, DMG_TYPES, leech_combined};
use crate::breakdown::fmt;

const CRIT_STATS: [&str; 2] = ["PreEffectiveCritChance", "CritChance"];

const DPS_STATS: [&str; 14] = [
    "AverageDamage",
    "PvpAverageDamage",
    "DpsMultiplier",
    "TotalDPS",
    "PvpTotalDPS",
    "LifeOnHit",
    "LifeOnHitRate",
    "LifeOnKill",
    "EnergyShieldOnHit",
    "EnergyShieldOnHitRate",
    "EnergyShieldOnKill",
    "ManaOnHit",
    "ManaOnHitRate",
    "ManaOnKill",
];

const CROSSBOW_STATS: [&str; 9] = [
    "FiringRate",
    "ReloadTime",
    "EffectiveReloadTime",
    "ReloadRate",
    "BoltCount",
    "EffectiveBoltCount",
    "TotalFiringTime",
    "ChanceToNotConsumeAmmo",
    "ChanceToReloadInstantly",
];

pub(super) fn run(ctx: &mut Ctx) {
    if ctx.is_attack {
        combine_hands(ctx);
    }
    if ctx.calcs {
        set_display_damage(ctx);
    }
    if ctx.breakdown.is_some() {
        total_dps_breakdown(ctx);
    }
    if ctx.flag("minion") {
        let summon_speed = {
            let out = ctx.output.borrow();
            let speed = out.get("HitSpeed").unwrap_or_else(|| out.num("Speed"));
            out.num("SummonedMinionsPerCast") * speed * out.num("DpsMultiplier")
        };
        ctx.skill.set_data("summonSpeed", summon_speed);
    }
    leech_combined::run(ctx);
}

/// The `isAttack` block: combines the main and off hand stats and their breakdowns.
fn combine_hands(ctx: &Ctx) {
    ctx.combine_stat("PreEffectiveCritChance", Combine::Average);
    ctx.combine_stat("CritChance", Combine::Crit);
    ctx.combine_stat("PreEffectiveCritMultiplier", Combine::Average);
    ctx.combine_stat("CritMultiplier", Combine::Average);
    ctx.combine_stat("CritBifurcates", Combine::Average);
    for stat in DPS_STATS {
        ctx.combine_stat(stat, Combine::Dps);
    }
    for damage_type in DMG_TYPES {
        ctx.combine_stat(&format!("{damage_type}StoredCombinedAvg"), Combine::Dps);
    }
    if ctx.skill.has_type(SkillType::CrossbowSkill) && !ctx.skill.has_type(SkillType::Grenade) {
        combine_crossbow(ctx);
    }
    if ctx.breakdown.is_some() {
        crit_breakdown(ctx);
    }
    if ctx.flag("bothWeaponAttack") {
        average_damage_breakdown(ctx);
    }
}

/// Reload and bolt stats of crossbow skills.
fn combine_crossbow(ctx: &Ctx) {
    for stat in CROSSBOW_STATS {
        ctx.combine_stat(stat, Combine::Average);
    }
    if let Some(b) = &ctx.breakdown {
        let out = ctx.output.borrow();
        if out.flag("ChanceToNotConsumeAmmo") {
            b.borrow_mut().set_lines(
                "EffectiveBoltCount",
                vec![
                    fmt("%d ^8(bolt count)", &[out.num("BoltCount").into()]),
                    fmt("/ (1 - %.2f) ^8(chance to not consume)", &[(out.num("ChanceToNotConsumeAmmo") / 100.0).min(1.0).into()]),
                    "\n".to_string(),
                    fmt("= %.2f ^8(effective bolt count)", &[out.get("EffectiveBoltCount").unwrap_or(f64::INFINITY).into()]),
                ],
            );
        }
        if out.flag("ChanceToReloadInstantly") {
            b.borrow_mut().set_lines(
                "EffectiveReloadTime",
                vec![
                    fmt("%.2f ^8(reload time)", &[out.num("ReloadTime").into()]),
                    fmt("* (1 - %.2f) ^8(chance to reload instantly)", &[(out.num("ChanceToReloadInstantly") / 100.0).min(1.0).into()]),
                    "\n".to_string(),
                    fmt("= %.2f ^8(effective reload time)", &[out.num("EffectiveReloadTime").into()]),
                ],
            );
        }
    }
    // The game data marks many crossbow skills as showing average damage, which PoB ignores.
    ctx.skill.set_data("showAverage", false);
    ctx.set_flag("showAverage", false);
    ctx.set_flag("notAverage", true);
}

/// The combined `PreEffectiveCritChance` and `CritChance` breakdowns.
fn crit_breakdown(ctx: &Ctx) {
    let Some(b) = &ctx.breakdown else { return };
    let weapon1 = ctx.flag("weapon1Attack");
    let source = if weapon1 { "MainHand.CritChance" } else { "OffHand.CritChance" };
    if ctx.flag("bothWeaponAttack") {
        for stat in CRIT_STATS {
            let mut combined = Table::new();
            combined.push("Both weapons:");
            for pass in ctx.passes.iter() {
                combined.push(format!("{}:", pass.label));
                let pass_lines = pass.breakdown.as_ref().and_then(|pb| pb.borrow().get(stat).and_then(Value::as_table).map(|t| t.seq.clone()));
                match pass_lines {
                    Some(lines) => combined.seq.extend(lines),
                    None => combined.push(fmt("%.2f%%", &[pass.output.borrow().num(stat).into()])),
                }
            }
            combined.push(fmt("= %.2f%% ^8(average)", &[ctx.output.borrow().num(stat).into()]));
            combined.set("breakdownSource", source);
            b.borrow_mut().set(stat, combined);
        }
        return;
    }
    let hand = if weapon1 { b.borrow().child("MainHand") } else { None }.or_else(|| b.borrow().child("OffHand"));
    for stat in CRIT_STATS {
        // The Lua shares the hand's table, so `breakdownSource` lands on the hand's entry too.
        let value = hand.as_ref().and_then(|h| {
            let mut h = h.borrow_mut();
            let entry = h.get_mut(stat)?;
            if let Some(t) = entry.as_table_mut() {
                t.set("breakdownSource", source);
            }
            Some(entry.clone())
        });
        b.borrow_mut().set(stat, value.unwrap_or(Value::Nil));
    }
}

/// The dual wielding `AverageDamage` and `PvpAverageDamage` breakdowns.
fn average_damage_breakdown(ctx: &Ctx) {
    let Some(b) = &ctx.breakdown else { return };
    let out = ctx.output.borrow();
    let hands = |stat: &str| -> [Value; 2] {
        let hand = |key: &str| out.child(key).map_or(0.0, |o| o.borrow().num(stat));
        [hand("MainHand").into(), hand("OffHand").into()]
    };
    let combines_hits = ctx.skill.data_flag("combinesHitsWhenDualWielding");
    let hits_line = if combines_hits {
        fmt("%.1f + %.1f ^8(skill hits with both weapons at once)", &hands("AverageDamage"))
    } else if ctx.skill.data_flag("doubleHitsWhenDualWielding") {
        fmt("(%.1f + %.1f) / 2 ^8(skill hits once with each weapon)", &hands("AverageDamage"))
    } else {
        fmt("(%.1f + %.1f) / 2 ^8(skill alternates weapons)", &hands("AverageDamage"))
    };
    b.borrow_mut().set_lines(
        "AverageDamage",
        vec!["Both weapons:".to_string(), hits_line, fmt("= %.1f", &[out.num("AverageDamage").into()])],
    );
    if !ctx.flag("isPvP") {
        return;
    }
    let pvp_line = if combines_hits {
        fmt("%.1f + %.1f ^8(skill hits with both weapons at once)", &hands("PvpAverageDamage"))
    } else {
        fmt("(%.1f + %.1f) / 2 ^8(skill alternates weapons)", &hands("PvpAverageDamage"))
    };
    b.borrow_mut().set_lines(
        "PvpAverageDamage",
        vec!["Both weapons:".to_string(), pvp_line, fmt("= %.1f", &[out.num("PvpAverageDamage").into()])],
    );
}

/// `output.DisplayDamage` (CALCS mode).
fn set_display_damage(ctx: &Ctx) {
    let display = {
        let out = ctx.output.borrow();
        if ctx.skill.data_flag("showAverage") {
            format!("{} average damage", format_num_sep(&fmt("%.1f", &[out.num("AverageDamage").into()])))
        } else {
            format!("{} DPS", format_num_sep(&fmt("%.1f", &[out.num("TotalDPS").into()])))
        }
    };
    ctx.output.borrow_mut().set("DisplayDamage", display);
}

/// The `TotalDPS` and `PvpTotalDPS` breakdowns.
fn total_dps_breakdown(ctx: &Ctx) {
    let Some(b) = &ctx.breakdown else { return };
    let out = ctx.output.borrow();
    let rate_type = if ctx.is_attack {
        "attack"
    } else if ctx.skill.data_flag("triggered") {
        "trigger"
    } else {
        "cast"
    };
    let rate_line = || match out.get("HitSpeed") {
        Some(hit_speed) => fmt("x %.2f ^8(hit rate)", &[hit_speed.into()]),
        None => fmt("x %.2f ^8(%s rate)", &[out.num("Speed").into(), rate_type.into()]),
    };
    let hit_label = if rate_type == "cast" { "%.1f ^8(average hit)" } else { "%.1f ^8(average damage)" };
    let dps_multiplier = out.num("DpsMultiplier");
    let quantity_multiplier = ctx.quantity_multiplier;
    let multiplier_lines = |lines: &mut Vec<String>| {
        if dps_multiplier != 1.0 {
            lines.push(fmt("x %g ^8(DPS multiplier for this skill)", &[dps_multiplier.into()]));
        }
        if quantity_multiplier > 1.0 {
            lines.push(fmt("x %g ^8(quantity multiplier for this skill)", &[quantity_multiplier.into()]));
        }
    };
    let mut lines = vec![fmt(hit_label, &[out.num("AverageDamage").into()]), rate_line()];
    multiplier_lines(&mut lines);
    lines.push(fmt("= %.1f", &[out.num("TotalDPS").into()]));
    b.borrow_mut().set_lines("TotalDPS", lines);
    if !ctx.flag("isPvP") {
        return;
    }
    let mut lines = vec![fmt("%.1f ^8(average pvp hit)", &[out.num("PvpAverageDamage").into()]), rate_line()];
    multiplier_lines(&mut lines);
    lines.push(fmt("= %.1f", &[out.num("PvpTotalDPS").into()]));
    b.borrow_mut().set_lines("PvpTotalDPS", lines);
}

/// `formatNumSep` for a `%.1f` number, with the default `main` settings (`,` between
/// thousands, `.` as the decimal separator).
fn format_num_sep(text: &str) -> String {
    let (minus, rest) = text.strip_prefix('-').map_or(("", text), |r| ("-", r));
    let (integer, fraction) = rest.split_once('.').map_or((rest, ""), |(i, f)| (i, f));
    if integer.is_empty() || !integer.bytes().all(|c| c.is_ascii_digit()) {
        return text.to_string();
    }
    let mut grouped = String::new();
    for (i, c) in integer.chars().enumerate() {
        if i > 0 && (integer.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(c);
    }
    if fraction.is_empty() { format!("{minus}{grouped}") } else { format!("{minus}{grouped}.{fraction}") }
}
