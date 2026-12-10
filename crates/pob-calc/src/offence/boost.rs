//! Ruthless blows, ancestral boosts (`calcAncestralBoost`, `calcCombinedAncestralBoost`)
//! and the empowered and ancestrally boosted attack uptimes of the damage pass loop
//! (`CalcOffence.lua`, the `env.mode_combat` block up to the Explosive Arrow fuses).

use pob_core::common::round;
use pob_core::{Mod, ModFlag, ModType, SkillType};

use super::helpers::calc_area_of_effect;
use super::warcry::{scale_global, warcry_max_hit};
use super::{Ctx, Pass};
use crate::breakdown::fmt;
use crate::calc_tools::mod_mult;
use crate::model::TableExt;

const WARCRY_UPTIME_RATIOS: [&str; 1] = ["InfernalCryUptimeRatio"];
const ANCESTRAL_BOOST_UPTIME_RATIOS: [&str; 4] = [
    "AncestralEmpowermentCombinedUptimeRatio",
    "AncestralEmpowermentUptimeRatio",
    "FistOfWarUptimeRatio",
    "AncestralCallUptimeRatio",
];

/// The `if env.mode_combat then` block: ruthless blows and the ancestral boosts.
pub(super) fn run_combat(ctx: &Ctx, pass: &Pass) {
    let skill = ctx.skill;
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&pass.cfg);
    ruthless_blows(ctx, pass);

    let more_dmg = sml.sum(ModType::Base, cfg, &["AncestralBoostMoreDamage"]) / 100.0;
    // `SkillType.OtherThingUsesSkill` doesn't exist, so its Lua checks always pass.
    let boostable_slam = skill.has_type(SkillType::Slam) && !skill.has_type(SkillType::Vaal);

    let fist_of_war_cooldown = sml.sum(ModType::Base, cfg, &["FistOfWarCooldown"]);
    ctx.output.borrow_mut().set("FistOfWarCooldown", fist_of_war_cooldown);
    if sml.flag(cfg, &["AncestralEmpowerment"]) && boostable_slam {
        if fist_of_war_cooldown != 0.0 {
            calc_ancestral_boost(ctx, "Fist Of War", more_dmg, None);
            {
                let mut global = ctx.output.borrow_mut();
                global.set("TheoreticalOffensiveWarcryEffect", 1.0);
                global.set("TheoreticalMaxOffensiveWarcryEffect", 1.0);
            }
            calc_combined_ancestral_boost(ctx, "Ancestral Empowerment", more_dmg, Some(50.0), "Fist Of War");
            ctx.output.borrow_mut().set("FistOfWarUptimeRatio", pob_core::Value::Nil);
        } else {
            calc_ancestral_boost(ctx, "Ancestral Empowerment", more_dmg, Some(50.0));
        }
    }
    if !sml.flag(cfg, &["AncestralEmpowerment"]) && fist_of_war_cooldown != 0.0 && boostable_slam {
        calc_ancestral_boost(ctx, "Fist Of War", more_dmg, None);
    } else {
        pass.output.borrow_mut().set("FistOfWarDamageEffect", 1.0);
    }

    let ancestral_call_cooldown = sml.sum(ModType::Base, cfg, &["AncestralCallCooldown"]);
    ctx.output.borrow_mut().set("AncestralCallCooldown", ancestral_call_cooldown);
    if ancestral_call_cooldown != 0.0 && !skill.has_type(SkillType::Vaal) && !skill.has_type(SkillType::Channel) {
        calc_ancestral_boost(ctx, "Ancestral Call", more_dmg, None);
    } else {
        pass.output.borrow_mut().set("AncestralCallDamageEffect", 1.0);
    }
}

/// The Ruthless Support blows: their DPS penalty in max effect mode and their stun buildup.
fn ruthless_blows(ctx: &Ctx, pass: &Pass) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&pass.cfg);
    let ruthless_effect = ctx.env.config_input().opt_str("ruthlessSupportMode").unwrap_or("AVERAGE");
    let max_count = sml.sum(ModType::Base, cfg, &["RuthlessBlowMaxCount"]);
    let used_by_mirage = ctx.skill_cfg.skill_cond.get("usedByMirage");
    let chance = if max_count > 0.0 && (!used_by_mirage || ctx.skill.data_num("mirageUses").unwrap_or(0.0) > max_count) {
        match ruthless_effect {
            "AVERAGE" => round(100.0 / max_count),
            "MAX" => {
                sml.add_mod(Mod::new("DPS", ModType::More, -100.0 + 100.0 / max_count).with_source("Only Ruthless Blows"));
                100.0
            }
            // The config list only offers AVERAGE and MAX; the Lua leaves the chance nil otherwise.
            _ => f64::NAN,
        }
    } else {
        0.0
    };
    let stun_multiplier = sml.sum(ModType::Base, cfg, &["RuthlessBlowStunMultiplier"]) / 100.0;
    let stun_effect = (chance / 100.0) * stun_multiplier;
    sml.add_mod(Mod::new("EnemyHeavyStunBuildup", ModType::More, stun_effect * 100.0).with_source("Ruthless Blows"));
}

/// `calcAncestralBoost(skillName, moreDmg, uptimeOverride, combinedCalcs)`: the damage
/// effect of a single ancestral boost source. `uptimeOverride` is Ancestral
/// Empowerment's fixed uptime; the Lua never reads `combinedCalcs`.
fn calc_ancestral_boost(ctx: &Ctx, skill_name: &str, more_dmg: f64, uptime_override: Option<f64>) {
    let var = skill_name.replace(' ', "");
    let label = skill_name.to_lowercase();
    let (speed, cooldown, uptime) = {
        let mut global = ctx.output.borrow_mut();
        global.set("CreateWarcryOffensiveCalcSection", true);
        global.set(format!("{var}DamageMultiplier"), more_dmg);
        let speed = global.num("Speed");
        let cooldown = global.num(&format!("{var}Cooldown"));
        let uptime = uptime_override.unwrap_or_else(|| ((1.0 / speed) / cooldown).min(1.0) * 100.0);
        global.set(format!("{var}UptimeRatio"), uptime);
        (speed, cooldown, uptime)
    };
    let shown_cooldown = uptime_override.map_or(cooldown, |o| 1.0 / speed / (o / 100.0));
    let avg_effect = 1.0 + more_dmg * (uptime / 100.0);
    if let Some(b) = &ctx.breakdown {
        let mut b = b.borrow_mut();
        b.set_lines(format!("{var}UptimeRatio"), vec![
            fmt("min( (1 / %.2f) ^8(second per attack)", &[speed.into()]),
            fmt(&format!("/ %.2f, 1) ^8({label} cooldown)"), &[shown_cooldown.into()]),
            fmt("= %d%%", &[uptime.into()]),
        ]);
        b.set_lines(format!("Avg{var}DamageEffect"), vec![
            fmt(&format!("1 + (%.2f ^8({label} damage multiplier)"), &[more_dmg.into()]),
            fmt(&format!("x %.2f) ^8({label} uptime ratio)"), &[(uptime / 100.0).into()]),
            fmt("= %.2f", &[avg_effect.into()]),
        ]);
    }
    set_boost_effect(ctx, &var, more_dmg, avg_effect);
}

/// `calcCombinedAncestralBoost(skillName, moreDmg, uptimeOverride, additionalSkillName)`:
/// Ancestral Empowerment combined with another ancestral boost source (Fist of War).
fn calc_combined_ancestral_boost(ctx: &Ctx, skill_name: &str, more_dmg: f64, uptime_override: Option<f64>, additional_skill_name: &str) {
    let base_var = skill_name.replace(' ', "");
    let label = skill_name.to_lowercase();
    let var = format!("{base_var}Combined");
    let additional_var = additional_skill_name.replace(' ', "");
    let additional_label = additional_skill_name.to_lowercase();
    let (speed, cooldown, additional_cooldown, uptime) = {
        let mut global = ctx.output.borrow_mut();
        global.set("CreateWarcryOffensiveCalcSection", true);
        global.set(format!("{base_var}DamageMultiplier"), more_dmg);
        global.set(format!("{var}DamageMultiplier"), more_dmg);
        let speed = global.num("Speed");
        let cooldown = global.num(&format!("{var}Cooldown"));
        let uptime = uptime_override.unwrap_or_else(|| ((1.0 / speed) / cooldown).min(1.0) * 100.0);
        let uptime = (uptime + global.num(&format!("{additional_var}UptimeRatio"))).min(100.0);
        global.set(format!("{var}UptimeRatio"), uptime);
        (speed, cooldown, global.num(&format!("{additional_var}Cooldown")), uptime)
    };
    let shown_cooldown = uptime_override.map_or(cooldown, |o| 1.0 / speed / (o / 100.0));
    let avg_effect = 1.0 + more_dmg * (uptime / 100.0);
    if let Some(b) = &ctx.breakdown {
        let mut b = b.borrow_mut();
        b.set_lines(format!("{var}UptimeRatio"), vec![
            fmt("min( (1 / %.2f) ^8(second per attack)", &[speed.into()]),
            fmt(&format!("/ %.2f, 1) ^8({label} cooldown)"), &[shown_cooldown.into()]),
            "+".into(),
            fmt("min( (1 / %.2f) ^8(second per attack)", &[speed.into()]),
            fmt(&format!("/ %.2f, 1) ^8({additional_label} cooldown)"), &[additional_cooldown.into()]),
            "capped at 100%".into(),
            fmt("= %d%%", &[uptime.into()]),
        ]);
        b.set_lines(format!("Avg{var}DamageEffect"), vec![
            fmt(
                "1 + (%.2f x %.2f) ^8(combined ancestral boost damage multiplier x uptime ratio)",
                &[more_dmg.into(), (uptime / 100.0).into()],
            ),
            fmt("= %.2f", &[avg_effect.into()]),
        ]);
    }
    set_boost_effect(ctx, &var, more_dmg, avg_effect);
}

/// The common tail of the ancestral boost functions: the average and max damage effects,
/// the area of effect and the theoretical warcry effects. Their `output` is the outer
/// function's (`actor.output`), not the pass output.
fn set_boost_effect(ctx: &Ctx, var: &str, more_dmg: f64, avg_effect: f64) {
    let max_effect = 1.0 + more_dmg;
    {
        let mut global = ctx.output.borrow_mut();
        global.set(format!("Avg{var}Damage"), more_dmg);
        global.set(format!("Avg{var}DamageEffect"), avg_effect);
        global.set(format!("Max{var}DamageEffect"), max_effect);
    }
    let effect = if warcry_max_hit(ctx) { max_effect } else { avg_effect };
    ctx.output.borrow_mut().set(format!("{var}DamageEffect"), effect);
    calc_area_of_effect(ctx);
    scale_global(ctx, "TheoreticalOffensiveWarcryEffect", avg_effect);
    scale_global(ctx, "TheoreticalMaxOffensiveWarcryEffect", max_effect);
}

/// Empowered attack uptime: the highest uptime among the warcries and ancestral boosts
/// (ancestrally boosted attacks are also empowered), and its damage.
pub(super) fn empowered_uptime(ctx: &Ctx, pass: &Pass) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&pass.cfg);
    let max_ratio =
        (sml.flag(cfg, &["MaxBoostedUptimeRatio"]) || sml.flag(cfg, &["MaxEmpoweredUptimeRatio"])).then_some(100.0);
    let ratios: Vec<&str> = WARCRY_UPTIME_RATIOS.iter().chain(&ANCESTRAL_BOOST_UPTIME_RATIOS).copied().collect();
    let ratio = max_uptime(ctx, "ExertedAttackUptimeRatio", &ratios, max_ratio);
    let pending = ratio > 0.0 && !ctx.output.borrow().flag("ExertedAttackUptimeRatioCalculated");
    if !pending {
        return;
    }
    let inc = sml.sum(ModType::Inc, cfg, &["EmpoweredIncrease"]);
    let damage = if warcry_max_hit(ctx) {
        Mod::new("Damage", ModType::Inc, inc).with_source("Empowered Attacks")
    } else {
        Mod::new("Damage", ModType::Inc, inc * ratio / 100.0).with_source("Uptime Scaled Empowered Attacks")
    };
    sml.add_mod(damage.with_flags(ModFlag::Attack));
    let avg_dmg = mod_mult(sml, Some(&ctx.skill_cfg), &["EmpoweredIncrease"]);
    set_attack_hit_effect(ctx, "ExertedAttack", "exerted", avg_dmg, ratio);
}

/// Ancestrally boosted attack uptime and its damage and area of effect.
pub(super) fn boosted_uptime(ctx: &Ctx, pass: &Pass) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&pass.cfg);
    let max_ratio = sml.flag(cfg, &["MaxBoostedUptimeRatio"]).then_some(100.0);
    let ratio = max_uptime(ctx, "BoostedAttackUptimeRatio", &ANCESTRAL_BOOST_UPTIME_RATIOS, max_ratio);
    let pending = ratio > 0.0 && !ctx.output.borrow().flag("BoostedAttackUptimeRatioCalculated");
    if !pending {
        return;
    }
    let inc_damage = sml.sum(ModType::Inc, cfg, &["AncestralBoostDamage"]);
    let inc_area = sml.sum(ModType::Inc, cfg, &["AncestralBoostAreaOfEffect"]);
    if warcry_max_hit(ctx) {
        sml.add_mod(
            Mod::new("Damage", ModType::Inc, inc_damage).with_source("Ancestrally Boosted Attacks").with_flags(ModFlag::Attack),
        );
        sml.add_mod(Mod::new("AreaOfEffect", ModType::Inc, inc_area).with_source("Ancestrally Boosted Attacks"));
    } else {
        sml.add_mod(
            Mod::new("Damage", ModType::Inc, inc_damage * ratio / 100.0)
                .with_source("Uptime Scaled Ancestrally Boosted Attacks")
                .with_flags(ModFlag::Attack),
        );
        sml.add_mod(
            Mod::new("AreaOfEffect", ModType::Inc, inc_area * ratio / 100.0).with_source("Uptime Scaled Ancestrally Boosted AoE"),
        );
    }
    calc_area_of_effect(ctx);
    let avg_dmg = mod_mult(sml, Some(&ctx.skill_cfg), &["AncestralBoostDamage"]);
    set_attack_hit_effect(ctx, "BoostedAttack", "Boosted", avg_dmg, ratio);
}

/// Sets `globalOutput[key]` to the highest of the `ratios` outputs (and its previous
/// value), or to `max_ratio` when set, with its breakdown. Returns the new value.
fn max_uptime(ctx: &Ctx, key: &str, ratios: &[&str], max_ratio: Option<f64>) -> f64 {
    let (value, present) = {
        let mut global = ctx.output.borrow_mut();
        for ratio in ratios {
            let value = max_ratio.unwrap_or_else(|| global.num(key).max(global.num(ratio)));
            global.set(key, value);
        }
        let present: Vec<(&str, f64)> =
            ratios.iter().filter(|r| global.flag(r)).map(|r| (*r, global.num(r))).collect();
        (global.num(key), present)
    };
    if let Some(b) = &ctx.breakdown {
        let mut lines = vec!["Maximum of:".to_string()];
        for (ratio, ratio_value) in present {
            let source = if max_ratio.is_some() { "Override" } else { uptime_source(ratio) };
            lines.push(fmt("%d%% ^8(%s Uptime)", &[max_ratio.unwrap_or(ratio_value).into(), source.into()]));
        }
        lines.push(fmt("= %d%%", &[value.into()]));
        b.borrow_mut().set_lines(key, lines);
    }
    value
}

/// Sets the `<prefix>AvgDmg`, `<prefix>HitEffect` and `<prefix>MaxHitEffect` outputs, marks
/// the uptime as calculated and builds the hit effect breakdown.
fn set_attack_hit_effect(ctx: &Ctx, prefix: &str, label: &str, avg_dmg: f64, ratio: f64) {
    let hit_effect = avg_dmg * ratio / 100.0;
    {
        let mut global = ctx.output.borrow_mut();
        global.set(format!("{prefix}AvgDmg"), avg_dmg);
        global.set(format!("{prefix}HitEffect"), hit_effect);
        global.set(format!("{prefix}MaxHitEffect"), avg_dmg);
    }
    if let Some(b) = &ctx.breakdown {
        b.borrow_mut().set_lines(format!("{prefix}HitEffect"), vec![
            fmt(&format!("(%.2f ^8(average {label} damage)"), &[avg_dmg.into()]),
            fmt("x %.2f) ^8(uptime %%)", &[(ratio / 100.0).into()]),
            fmt("= %.2f", &[hit_effect.into()]),
        ]);
    }
    ctx.output.borrow_mut().set(format!("{prefix}UptimeRatioCalculated"), true);
}

/// `ratio:match("(.+)Up.*")`: the source name before the last "Up". Every uptime key
/// contains one.
fn uptime_source(ratio: &str) -> &str {
    &ratio[..ratio.rfind("Up").expect("uptime ratio key")]
}
