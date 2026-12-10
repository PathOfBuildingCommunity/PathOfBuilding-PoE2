//! Combined DPS, parry, impale DPS, culling and reservation DPS (`CalcOffence.lua`, from
//! "Calculate combined DPS estimate, including DoTs" to the end of `calcs.offence`).

use pob_core::ModType;

use super::Ctx;
use super::helpers::calc_buff_expiration_mult;
use crate::breakdown::fmt;
use crate::calc_tools::mod_mult;
use crate::model::Output;

pub(super) fn run(ctx: &mut Ctx) {
    combined_dps(ctx);
    parry(ctx);
    if ctx.flag("impale") {
        impale(ctx);
    }
    dot_cull_and_reservation(ctx);
}

/// `CombinedDPS`, `CombinedAvg` and the `With<Ailment>DPS` outputs.
fn combined_dps(ctx: &Ctx) {
    let show_average = ctx.skill.data_flag("showAverage");
    let mut out = ctx.output.borrow_mut();
    let base_dps = out.num(if show_average { "AverageDamage" } else { "TotalDPS" });
    out.set("CombinedDPS", base_dps);
    out.set("CombinedAvg", base_dps);
    if ctx.flag("dot") {
        let with_dot = base_dps + out.num("TotalDot");
        out.set("WithDotDPS", with_dot);
    }
    for ailment in ["Bleed", "Poison", "Ignite"] {
        let lower = ailment.to_lowercase();
        let with_key = format!("With{ailment}DPS");
        let damage = out.num(&format!("{ailment}Damage"));
        if !ctx.flag(&lower) {
            out.set(with_key, base_dps);
        } else if ctx.flag(&format!("{lower}CanStack")) {
            if show_average {
                // The Lua starts from `CombinedDPS`, dropping what earlier ailments added.
                let combined = out.num("CombinedDPS") + damage;
                out.set("CombinedAvg", combined);
            } else {
                let with = base_dps + out.num(&format!("Total{ailment}DPS"));
                out.set(with_key, with);
            }
        } else if show_average {
            out.set(with_key, base_dps + damage);
            out.add("CombinedAvg", damage);
        } else {
            let with = base_dps + out.num(&format!("{ailment}DPS"));
            out.set(with_key, with);
        }
    }
    if ctx.flag("monsterExplode") {
        let ratio = out.num("CombinedAvg") / ctx.monster_life * 100.0;
        out.set("CombinedAvgToMonsterLife", ratio);
    }
}

/// The parry debuff and parry range stats. The damage modifier itself is applied in
/// `CalcPerform`; these are for the skill's breakdowns.
fn parry(ctx: &Ctx) {
    parry_debuff_magnitude(ctx);
    parry_debuff_duration(ctx);
    parry_range(ctx);
}

fn parry_debuff_magnitude(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let magnitude_mod = mod_mult(sml, cfg, &["ParryDebuffMagnitude"]);
    let Some(base_magnitude) = ctx.skill.data_num("parryDebuffBaseMagnitude") else {
        return;
    };
    if magnitude_mod == 1.0 {
        return;
    }
    ctx.output.borrow_mut().set("ParryDebuffMagnitudeMod", magnitude_mod);
    let Some(b) = &ctx.breakdown else {
        return;
    };
    let inc = sml.sum(ModType::Inc, cfg, &["ParryDebuffMagnitude"]);
    let more = sml.more(cfg, &["ParryDebuffMagnitude"]) * mod_mult(sml, cfg, &["DebuffEffect"]);
    b.borrow_mut().set_lines(
        "ParryDebuffMagnitudeMod",
        vec![
            "Modifiers to Parry Debuff Magnitude:".into(),
            String::new(),
            fmt("x %.2f ^8(increased magnitude)", &[(1.0 + inc / 100.0).into()]),
            // The Lua prints `more + 1`.
            fmt("x %.2f ^8(more magnitude)", &[(more + 1.0).into()]),
            fmt("= %.2f", &[magnitude_mod.into()]),
            String::new(),
            "Resulting Parry Debuff Magnitude:".into(),
            fmt("%.2f%% more damage taken ^8(base magnitude)", &[base_magnitude.into()]),
            fmt("x %.2f", &[magnitude_mod.into()]),
            fmt("= %.2f%% more damage taken", &[(base_magnitude * magnitude_mod).into()]),
            "^8Note: Only the highest Parry Debuff magnitude will be counted".into(),
        ],
    );
}

fn parry_debuff_duration(ctx: &Ctx) {
    let Some(base_duration) = ctx.skill.data_num("parryDebuffDuration").filter(|d| *d > 0.0) else {
        return;
    };
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let expiration_mult = calc_buff_expiration_mult(&ctx.enemy_db, cfg);
    let duration_mod = mod_mult(sml, cfg, &["ParryDebuffDuration"]);
    let duration = base_duration * duration_mod * expiration_mult;
    ctx.output.borrow_mut().set("ParryDebuffDuration", duration);
    let Some(b) = &ctx.breakdown else {
        return;
    };
    let mut lines = vec![
        "Duration of parry debuff on enemy:\n".into(),
        String::new(),
        fmt("%.2fs ^8(base duration)", &[base_duration.into()]),
        fmt("x %.2f ^8(modifier)", &[duration_mod.into()]),
    ];
    if expiration_mult != 1.0 {
        lines.push(fmt("x %.2f ^8(buff expiration multiplier)", &[expiration_mult.into()]));
    }
    lines.push(fmt("= %.2fs", &[duration.into()]));
    b.borrow_mut().set_lines("ParryDebuffDuration", lines);
}

fn parry_range(ctx: &Ctx) {
    let non_proj = ctx.skill.data_num("parryRangeNonProj");
    let proj = ctx.skill.data_num("parryRangeProj");
    if non_proj.is_none() && proj.is_none() {
        return;
    }
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let non_proj = non_proj.unwrap_or(0.0);
    let proj = proj.unwrap_or(0.0);
    let non_proj_mod = mod_mult(sml, cfg, &["ParryRangeNonProj"]);
    let proj_mod = mod_mult(sml, cfg, &["ParryRangeProj"]);
    let non_proj_range = non_proj * non_proj_mod;
    let proj_range = proj * proj_mod;
    {
        let mut out = ctx.output.borrow_mut();
        out.set("ParryRangeNonProj", non_proj_range);
        out.set("ParryRangeProj", proj_range);
    }
    let Some(b) = &ctx.breakdown else {
        return;
    };
    let mut b = b.borrow_mut();
    if non_proj_range > 0.0 {
        b.set_lines(
            "ParryRangeNonProj",
            vec![
                "Max Parry distance vs. non-projectiles:".into(),
                String::new(),
                fmt("%.1f m ^8(base parry range for non-projectiles)", &[non_proj.into()]),
                fmt("x %.1f ^8(modifier)", &[non_proj_mod.into()]),
                fmt("= %.1f m", &[non_proj_range.into()]),
            ],
        );
    }
    if proj_range > 0.0 {
        b.set_lines(
            "ParryRangeProj",
            vec![
                "Max Parry distance vs. projectiles:\n".into(),
                String::new(),
                fmt("%.1f m ^8(base parry range for projectiles)", &[proj.into()]),
                fmt("x %.1f ^8(modifier)", &[proj_mod.into()]),
                fmt("= %.1f m", &[proj_range.into()]),
            ],
        );
    }
}

/// The impale part of `CombinedDPS`.
fn impale(ctx: &Ctx) {
    let show_average = ctx.skill.data_flag("showAverage");
    let separate_hands = ctx.flag("attack") && ctx.skill.data_flag("combinesHitsWhenDualWielding") && ctx.flag("bothWeaponAttack");
    let quantity_multiplier = ctx.quantity_multiplier;
    let mut out = ctx.output.borrow_mut();
    let dps_multiplier = out.num("DpsMultiplier");
    let hands = separate_hands.then(|| {
        let hand = |key: &str| out.child(key).unwrap_or_else(Output::new_ref);
        [hand_impale(&hand("MainHand").borrow(), dps_multiplier), hand_impale(&hand("OffHand").borrow(), dps_multiplier)]
    });
    let mut impale_dps = match &hands {
        Some([main, off]) => main.dps + off.dps,
        None => out.num("PhysicalStoredCombinedAvg") * (out.get("ImpaleModifier").unwrap_or(1.0) - 1.0) * out.num("HitChance") / 100.0 * dps_multiplier,
    };
    if show_average {
        let with_impale = out.num("AverageDamage") + impale_dps;
        out.set("WithImpaleDPS", with_impale);
        out.add("CombinedAvg", impale_dps);
    } else {
        ctx.set_flag("notAverage", true);
        impale_dps *= out.get("HitSpeed").unwrap_or_else(|| out.num("Speed"));
        let with_impale = out.num("TotalDPS") + impale_dps;
        out.set("WithImpaleDPS", with_impale);
    }
    if quantity_multiplier > 1.0 {
        impale_dps *= quantity_multiplier;
    }
    out.set("ImpaleDPS", impale_dps);
    out.add("CombinedDPS", impale_dps);
    let Some(b) = &ctx.breakdown else {
        return;
    };
    let mut lines = Vec::new();
    match &hands {
        Some([main, off]) => {
            lines.push("Main Hand:".into());
            lines.push(fmt("%.2f ^8(MH average physical hit before mitigation)", &[main.stored_hit_avg.into()]));
            lines.push(fmt("x %.2f ^8(MH chance to hit)", &[(main.hit_chance / 100.0).into()]));
            lines.push(fmt("x %.2f ^8(MH impale damage multiplier)\n", &[main.modifier.into()]));
            lines.push(fmt("= %.2f", &[main.dps.into()]));
            lines.push("Off Hand:".into());
            lines.push(fmt("%.2f ^8(OH average physical hit before mitigation)", &[off.stored_hit_avg.into()]));
            lines.push(fmt("x %.2f ^8(OH chance to hit)", &[(off.hit_chance / 100.0).into()]));
            lines.push(fmt("x %.2f ^8(OH impale damage multiplier)", &[off.modifier.into()]));
            lines.push(fmt("= %.2f", &[off.dps.into()]));
            lines.push("Combined total:".into());
            lines.push(fmt("%.2f + %.2f", &[main.dps.into(), off.dps.into()]));
        }
        None => {
            lines.push(fmt("%.2f ^8(average physical hit before mitigation)", &[out.num("PhysicalStoredCombinedAvg").into()]));
            lines.push(fmt("x %.2f ^8(chance to hit)", &[(out.num("HitChance") / 100.0).into()]));
            lines.push(fmt("x %.2f ^8(impale damage multiplier)", &[(out.get("ImpaleModifier").unwrap_or(1.0) - 1.0).into()]));
        }
    }
    if ctx.flag("notAverage") {
        lines.push(match out.get("HitSpeed") {
            Some(hit_speed) => fmt("x %.2f ^8(hit rate)", &[hit_speed.into()]),
            None => fmt("x %.2f ^8(%s rate)", &[out.num("Speed").into(), (if ctx.flag("attack") { "attack" } else { "cast" }).into()]),
        });
    }
    if dps_multiplier != 1.0 {
        lines.push(fmt("x %g ^8(dps multiplier for this skill)", &[dps_multiplier.into()]));
    }
    if quantity_multiplier > 1.0 {
        lines.push(fmt("x %g ^8(quantity multiplier for this skill)", &[quantity_multiplier.into()]));
    }
    lines.push(fmt("= %.1f", &[impale_dps.into()]));
    b.borrow_mut().set_lines("ImpaleDPS", lines);
}

/// One hand's impale values when dual wielded hits are combined separately.
struct HandImpale {
    stored_hit_avg: f64,
    hit_chance: f64,
    /// `(ImpaleModifier or 1) - 1`.
    modifier: f64,
    dps: f64,
}

fn hand_impale(hand: &Output, dps_multiplier: f64) -> HandImpale {
    let stored_hit_avg = hand.num("impaleStoredHitAvg");
    let hit_chance = hand.num("HitChance");
    let modifier = hand.get("ImpaleModifier").unwrap_or(1.0) - 1.0;
    HandImpale { stored_hit_avg, hit_chance, modifier, dps: stored_hit_avg * modifier * hit_chance / 100.0 * dps_multiplier }
}

/// `TotalDotDPS`, then the culling and reservation multipliers of `CombinedDPS`.
fn dot_cull_and_reservation(ctx: &Ctx) {
    let cap = pob_data::global().misc_num("DotDpsCap");
    let mut out = ctx.output.borrow_mut();
    let first = |keys: &[&str]| keys.iter().find_map(|k| out.get(k)).unwrap_or(0.0);
    let total_dot_dps = first(&["TotalDot"])
        + first(&["TotalPoisonDPS", "PoisonDPS"])
        + first(&["CausticGroundDPS"])
        + first(&["TotalIgniteDPS", "IgniteDPS"])
        + first(&["BurningGroundDPS"])
        + first(&["TotalBleedDPS", "BleedDPS"])
        + first(&["CorruptingBloodDPS"])
        + first(&["DecayDPS"]);
    let capped = total_dot_dps.min(cap);
    out.set("TotalDotDPS", capped);
    if capped != total_dot_dps {
        out.set("showTotalDotDPS", true);
    }
    if !ctx.skill.data_flag("showAverage") {
        out.add("CombinedDPS", capped);
    }
    let best_cull = out.num("CullMultiplier").max(1.0);
    let combined = out.num("CombinedDPS");
    let reservation_mult = out.num("ReservationDpsMultiplier");
    out.set("CullingDPS", combined * (best_cull - 1.0));
    out.set("ReservationDPS", combined * (reservation_mult - 1.0));
    out.set("CombinedDPS", combined * best_cull * reservation_mult);
}
