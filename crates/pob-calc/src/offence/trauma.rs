//! The maximum number of trauma stacks you can sustain (`CalcOffence.lua`, inside the
//! attack/cast speed part of the "Calculate how often you hit" pass loop).

use pob_core::{Mod, ModType};

use super::color::NEGATIVE;
use super::{Ctx, Pass};
use crate::breakdown::{Chain, ChainLink, fmt, multi_chain};
use crate::calc_tools::mod_mult;

/// Adds `Multiplier:SustainableTraumaStacks` and, with a breakdown, replaces
/// `storedSustainedTraumaBreakdown`.
pub(super) fn sustainable_trauma(ctx: &Ctx, pass: &Pass, base_time: f64, more: f64, repeats: f64, stored_breakdown: &mut Vec<String>) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&pass.cfg);
    let skill_cfg = Some(&ctx.skill_cfg);
    let effective_attack_rate_cap = pob_data::global().misc_num("ServerTickRate") * repeats;
    let duration = sml.sum(ModType::Base, cfg, &["TraumaDuration"]) * mod_mult(sml, skill_cfg, &["Duration", "DamagingAilmentDuration"]);
    let trauma_per_attack = 1.0 + sml.sum(ModType::Base, cfg, &["ExtraTrauma"]).min(100.0) / 100.0;
    let inc_per_trauma = sml.sum(ModType::Inc, skill_cfg, &["SpeedPerTrauma"]);
    // The exact form needs the attack speed without the trauma the config adds.
    let config_trauma = sml.sum(ModType::Base, skill_cfg, &["Multiplier:TraumaStacks"]);
    let inc = sml.sum(ModType::Inc, cfg, &["Speed"]) - inc_per_trauma * config_trauma;
    let action_speed_mod = ctx.output.borrow().num("ActionSpeedMod");
    let speed_before_inc = 1.0 / base_time * action_speed_mod * more;
    let inc_per_trauma_cap = (effective_attack_rate_cap - speed_before_inc * (1.0 + inc / 100.0)) / speed_before_inc * 100.0;
    let hit_chance = pass.output.borrow().num("HitChance") / 100.0;
    let rate_before_inc = trauma_per_attack * hit_chance * speed_before_inc / repeats;
    let trauma_divisor = 1.0 / duration - rate_before_inc * inc_per_trauma / 100.0;
    let mut trauma = rate_before_inc * (1.0 + inc / 100.0) / trauma_divisor;
    let exact_trauma = trauma;
    // Attacks are capped at one per server tick, which bounds long term trauma generation.
    let invalid = trauma < 0.0 || inc_per_trauma * trauma > inc_per_trauma_cap;
    if invalid {
        trauma = trauma_per_attack * hit_chance * effective_attack_rate_cap / repeats * duration;
    }
    // Each hand runs this, so dual wielding halves it to not double the trauma rate.
    if ctx.flag("bothWeaponAttack") {
        trauma /= 2.0;
    }
    sml.add_mod(Mod::new("Multiplier:SustainableTraumaStacks", ModType::Base, trauma).with_source("Maximum Sustainable Trauma Stacks"));
    if pass.breakdown.is_none() {
        return;
    }

    let lines = stored_breakdown;
    lines.clear();
    let repeats_line = |lines: &mut Vec<String>| {
        if repeats != 1.0 {
            lines.push(fmt("/ %.2f ^8(repeats)", &[repeats.into()]));
        }
    };
    if inc_per_trauma == 0.0 {
        multi_chain(
            lines,
            &Chain {
                label: Some("Trauma".into()),
                base: Some(ChainLink::new("%.2f ^8(attack speed)", speed_before_inc * (1.0 + inc / 100.0))),
                links: vec![
                    ChainLink::new("%.2f ^8(trauma per attack)", trauma_per_attack),
                    ChainLink::new("%.2f ^8(chance to hit)", hit_chance),
                    ChainLink::new("%.2f ^8(duration)", duration),
                ],
                no_total: true,
                ..Default::default()
            },
        );
        repeats_line(lines);
    } else {
        multi_chain(
            lines,
            &Chain {
                label: Some("Attack Speed before increased Attack Speed".into()),
                base: Some(ChainLink::new("%.2f ^8(base)", 1.0 / base_time)),
                links: vec![
                    ChainLink::new("%.2f ^8(more/less)", more),
                    ChainLink::new("%.2f ^8(action speed modifier)", action_speed_mod),
                ],
                total: Some(fmt("= %.2f ^8attacks per second", &[speed_before_inc.into()])),
                ..Default::default()
            },
        );
        lines.push(String::new());
        multi_chain(
            lines,
            &Chain {
                label: Some("Trauma per second before increased Attack Speed".into()),
                base: Some(ChainLink::new("%.2f ^8(base)", speed_before_inc)),
                links: vec![
                    ChainLink::new("%.2f ^8(trauma per attack)", trauma_per_attack),
                    ChainLink::new("%.2f ^8(chance to hit)", hit_chance),
                ],
                no_total: true,
                ..Default::default()
            },
        );
        repeats_line(lines);
        lines.push(fmt("= %.2f ^8trauma per second", &[rate_before_inc.into()]));
        lines.push(String::new());
        lines.push("Trauma".to_string());
        lines.push(fmt("%.2f ^8(base)", &[rate_before_inc.into()]));
        lines.push(fmt("x %.2f ^8(increased/reduced)", &[(1.0 + inc / 100.0).into()]));
        lines.push(fmt(
            "/ %.4f ^8(1 / duration - trauma per second * increased attack speed per trauma / 100)",
            &[trauma_divisor.into()],
        ));
    }
    let color = if invalid { NEGATIVE } else { "" };
    lines.push(fmt(&format!("= {color}%d ^8trauma"), &[exact_trauma.into()]));
    if invalid {
        lines.push(String::new());
        lines.push("Attack Speed exceeds cap; Recalculating".to_string());
        multi_chain(
            lines,
            &Chain {
                base: Some(ChainLink::new("%.2f ^8(base)", effective_attack_rate_cap)),
                links: vec![
                    ChainLink::new("%.2f ^8(trauma per attack)", trauma_per_attack),
                    ChainLink::new("%.2f ^8(chance to hit)", hit_chance),
                    ChainLink::new("%.2f ^8(duration)", duration),
                ],
                no_total: true,
                ..Default::default()
            },
        );
        repeats_line(lines);
        lines.push(fmt("= %d ^8trauma", &[trauma.into()]));
    }
}
