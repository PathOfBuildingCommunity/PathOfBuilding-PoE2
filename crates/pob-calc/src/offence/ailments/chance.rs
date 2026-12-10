//! Ailment and buildup chances of a pass: knockback, flat Bleed/Poison chance, the chill
//! threshold, poise buildups, Ignite/Shock chance and exposure.

use pob_core::ModType;
use pob_core::lua_fmt::num_to_string;

use super::{Scope, scales_from};
use crate::breakdown::fmt;
use crate::calc_tools::mod_mult;
use crate::model::TableExt;
use crate::offence::helpers::{game_constant, level_table};

/// The base knockback chances (`Knockback` skills always knock back).
pub(super) fn knockback_base(scope: &Scope) {
    let chance = if scope.ctx.skill_mod_list.flag(Some(scope.cfg()), &["Knockback"]) { 100.0 } else { 0.0 };
    scope.set_out("KnockbackChanceOnHit", chance);
    scope.set_out("KnockbackChanceOnCrit", chance);
}

/// "Calculate flat chance ailment (Poison, Bleed) chance on crit".
pub(super) fn flat_ailment_chances(scope: &Scope) {
    let ctx = scope.ctx;
    let sml = &ctx.skill_mod_list;
    for ailment in ["Bleed", "Poison"] {
        if !ctx.flag("hit") || sml.flag(Some(scope.cfg()), &[&format!("Cannot{ailment}")]) {
            scope.set_out(format!("{ailment}ChanceOnHit"), 0.0);
            scope.set_out(format!("{ailment}ChanceOnCrit"), 0.0);
            ctx.set_flag(&format!("inflict{ailment}"), false);
            continue;
        }
        let chance_name = format!("{ailment}Chance");
        let names = [chance_name.as_str(), "AilmentChance"];
        for val in ["OnHit", "OnCrit"] {
            // `copyTable(cfg, true)` is shallow: this writes `CriticalStrike` into the pass
            // cfg's shared `skillCond`, which keeps the last (`OnCrit`) value afterwards.
            let crit_cfg = scope.cfg().clone();
            crit_cfg.skill_cond.set("CriticalStrike", val == "OnCrit");
            let crit_cfg = Some(&crit_cfg);
            let base = sml.sum(ModType::Base, crit_cfg, &names) + ctx.enemy_db.sum(ModType::Base, None, &[&format!("Self{ailment}Chance")]);
            let inc = sml.sum(ModType::Inc, crit_cfg, &names);
            let more = sml.more(crit_cfg, &names);
            let chance = sml.override_num(crit_cfg, &[&chance_name]).unwrap_or(base * (1.0 + inc / 100.0) * more).min(100.0);
            scope.set_out(format!("{ailment}Chance{val}"), chance);
        }
        ctx.set_flag(&format!("inflict{ailment}"), true);
    }
}

/// Chill applies whenever the unmitigated cold damage beats the minimum threshold.
pub(super) fn chill_threshold(scope: &Scope) {
    let (unmitigated_cold_damage, _) =
        scope.calc_average_unmitigated_source_damage("Chill", scales_from("defaultAilmentDamageTypes", "Chill"));
    let chill_minimum_threshold = scope.enemy_threshold / game_constant("ChillEffectMultiplier");
    scope.set_out("chillMinimumThreshold", chill_minimum_threshold);
    let chills = unmitigated_cold_damage > chill_minimum_threshold;
    let chance = if chills { 100.0 } else { 0.0 };
    scope.set_out("ChillChanceOnHit", chance);
    scope.set_out("ChillChanceOnCrit", chance);
    scope.ctx.set_flag("inflictChill", chills);
}

/// "Calculate poise-related debuffs": Freeze, Electrocute, Heavy Stun and Pin buildup.
pub(super) fn poise_buildups(scope: &Scope) {
    let ctx = scope.ctx;
    let sml = &ctx.skill_mod_list;
    let cfg = Some(scope.cfg());
    let env = ctx.env;
    for ailment in ["Freeze", "Electrocute", "HeavyStun", "Pin"] {
        let threshold_name = format!("{ailment}Threshold");
        let mut threshold_names = vec!["PoiseThreshold", threshold_name.as_str()];
        if ailment == "HeavyStun" {
            threshold_names.push("EnemyStunThreshold");
        }
        if ailment == "Freeze" || ailment == "Electrocute" {
            threshold_names.push("EnemyAilmentThreshold");
        }
        let level_poise = level_table("monsterPoiseThresholdTable", env.enemy_level).unwrap_or(f64::NAN);
        let enemy_poise_threshold = (level_poise * mod_mult(&ctx.enemy_db, None, &threshold_names)).floor();
        let damage = scope.calc_min_max_poise_source_damage(ailment, scales_from("buildupTypes", ailment));

        let enemy_buildup = format!("Enemy{ailment}Buildup");
        let mut inc_names = Vec::new();
        if !sml.flag(cfg, &[&format!("PinBuildupInsteadOf{ailment}Buildup")]) {
            inc_names.push(enemy_buildup.as_str());
        }
        inc_names.push("EnemyImmobilisationBuildup");
        let inc = sml.sum(ModType::Inc, cfg, &inc_names);
        let buildup_name = format!("{ailment}Buildup");
        let mut enemy_names = vec![buildup_name.as_str(), "ImmobilisationBuildup"];
        if ailment == "HeavyStun" {
            enemy_names.push("StunBuildup");
        }
        let more = sml.more(cfg, &[&enemy_buildup, "EnemyImmobilisationBuildup"]) * mod_mult(&ctx.enemy_db, None, &enemy_names);
        let poise_buildup = game_constant(&format!("{ailment}DamageScale")) / enemy_poise_threshold * (1.0 + inc / 100.0) * more * 100.0;
        let min_hit = damage.hit_min * poise_buildup;
        let max_hit = damage.hit_max * poise_buildup;
        let hit_poise_buildup = damage.hit_avg * poise_buildup;
        let min_crit = damage.crit_min * poise_buildup;
        let max_crit = damage.crit_max * poise_buildup;
        let crit_poise_buildup = damage.crit_avg * poise_buildup;
        let total_avg_poise_buildup = damage.avg * poise_buildup;

        let applies = ctx.flag("hit") && !ctx.flag("fakeHit") && !sml.flag(cfg, &[&format!("Cannot{ailment}")]);
        scope.set_global(format!("{ailment}BuildupAvg"), if applies { total_avg_poise_buildup } else { 0.0 });

        if scope.breakdown().is_none() {
            continue;
        }
        let Some(gb) = &ctx.breakdown else { continue };
        let level_note = if env.config_input().flag("enemyLevel") {
            // The missing closing parenthesis is in the Lua.
            " ^8(overridden from the Configuration tab"
        } else {
            " ^8(can be overridden in the Configuration tab)"
        };
        gb.borrow_mut().set_lines(
            format!("{ailment}Buildup"),
            vec![
                format!("Enemy level: {}{level_note}", num_to_string(env.enemy_level)),
                format!("Enemy poise: {}", num_to_string(enemy_poise_threshold)),
                String::new(),
                format!("Regular Hit {ailment} buildup"),
                fmt("Min: %.1f%%", &[min_hit.into()]),
                fmt("Max: %.1f%%", &[max_hit.into()]),
                fmt("Avg: %.1f%%", &[hit_poise_buildup.into()]),
                String::new(),
                format!("Crit {ailment} buildup"),
                fmt("Crit Min: %.1f%%", &[min_crit.into()]),
                fmt("Crit Max: %.1f%%", &[max_crit.into()]),
                fmt("Crit Avg: %.1f%%", &[crit_poise_buildup.into()]),
                String::new(),
                format!("Average {ailment} buildup"),
                fmt("= %.1f%%", &[total_avg_poise_buildup.into()]),
            ],
        );
    }
}

/// "Calculate scaling threshold ailment chance": Ignite (Flammability) and Shock.
pub(super) fn scaling_threshold_chances(scope: &Scope) {
    let ctx = scope.ctx;
    let sml = &ctx.skill_mod_list;
    let enemy_db = &ctx.enemy_db;
    let cfg = Some(scope.cfg());
    for ailment in ["Ignite", "Shock"] {
        // Flammability uses damage before mitigation, but shock chance uses damage after it.
        let damage = scope.calc_min_max_unmitigated_ailment_source_damage(
            ailment,
            scales_from("defaultAilmentDamageTypes", ailment),
            ailment == "Shock",
        );
        let hit_avg = damage.hit_min + (damage.hit_max - damage.hit_min) / 2.0;
        let crit_avg = damage.crit_min + (damage.crit_max - damage.crit_min) / 2.0;
        let enemy_chance = format!("Enemy{ailment}Chance");
        let self_chance = format!("Self{ailment}Chance");
        let names = [enemy_chance.as_str(), "AilmentChance"];
        let base = sml.sum(ModType::Base, cfg, &names) + enemy_db.sum(ModType::Base, None, &[&self_chance]);
        let inc = sml.sum(ModType::Inc, cfg, &names) + enemy_db.sum(ModType::Inc, None, &[&self_chance]);
        let more = sml.more(cfg, &names) * enemy_db.more(None, &[&self_chance]);
        let chance_multiplier = game_constant(&format!("{ailment}ChanceMultiplier"));
        let scale = |avg: f64| (avg / scope.enemy_threshold * chance_multiplier + base) * (1.0 + inc / 100.0) * more;
        let mut hit_chance = scale(hit_avg);
        let mut crit_chance = scale(crit_avg);
        if ailment == "Ignite" {
            // Each hit inflicts Flammability of this magnitude, and the chance to Ignite is
            // the total Flammability on the target, including stacks from other hits in the
            // last 8 seconds.
            let (accuracy, dps_multiplier, own_crit_chance) =
                (scope.out_num("HitChance"), scope.out_num("DpsMultiplier"), scope.out_num("CritChance"));
            let hit_rate = accuracy / 100.0 * scope.global_hit_speed() * dps_multiplier;
            let average_flammability = hit_chance * (1.0 - own_crit_chance / 100.0) + crit_chance * own_crit_chance / 100.0;
            let other_flammability = average_flammability * (hit_rate * game_constant("BaseFlammabilityDuration") - 1.0).max(0.0);
            hit_chance += other_flammability;
            crit_chance += other_flammability;
        }

        let applies = ctx.flag("hit") && !(ctx.flag("fakeHit") && ailment == "Shock") && !sml.flag(cfg, &[&format!("Cannot{ailment}")]);
        let (on_hit, on_crit) = if applies { (hit_chance.min(100.0), crit_chance.min(100.0)) } else { (0.0, 0.0) };
        scope.set_out(format!("{ailment}ChanceOnHit"), on_hit);
        scope.set_out(format!("{ailment}ChanceOnCrit"), on_crit);

        let crit_part = if sml.flag(cfg, &["NeverCrit"]) { 0.0 } else { on_crit };
        if on_hit + crit_part > 0.0 {
            ctx.set_flag(&format!("inflict{ailment}"), true);
        }
    }
}

/// "Apply elemental exposure from skill".
pub(super) fn exposure(scope: &Scope) {
    let sml = &scope.ctx.skill_mod_list;
    let cfg = Some(scope.cfg());
    for element in ["Fire", "Cold", "Lightning"] {
        if sml.sum(ModType::Base, cfg, &[&format!("{element}ExposureChance")]) > 0.0 || sml.flag(cfg, &["InflictExposure"]) {
            scope.ctx.set_flag(&format!("apply{element}Exposure"), true);
        }
    }
}
