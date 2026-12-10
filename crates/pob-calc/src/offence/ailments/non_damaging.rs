//! "Calculate non-damaging ailments effect and duration modifiers": chilling areas,
//! Freeze, and the Chill and Shock effect tables (`nonDamagingAilmentsConfig`).

use pob_core::lua_fmt::num_to_string;
use pob_core::{ModType, SkillType, Table, Value};

use super::{Scope, ailment_data, scales_from};
use crate::breakdown::{Chain, ChainLink, fmt, multi_chain};
use crate::calc_tools::mod_mult;
use crate::model::TableExt;
use crate::offence::helpers::game_constant;
use crate::offence::push_line;

/// An entry of `nonDamagingAilmentsConfig`.
struct AilmentConfig {
    ailment: &'static str,
    eff_list: Vec<f64>,
    ramping: bool,
}

impl AilmentConfig {
    /// `val.effect(damage, effectMod)`: the ailment effect a hit of `damage` inflicts.
    fn effect(&self, damage: f64, effect_mod: f64, enemy_threshold: f64) -> f64 {
        match self.ailment {
            "Chill" => game_constant("ChillEffectMultiplier") * (damage / enemy_threshold) * effect_mod,
            _ => 50.0 * (damage / enemy_threshold).powf(0.4) * effect_mod,
        }
    }

    /// `val.thresh(damage, value, effectMod)`: the ailment threshold at which `damage`
    /// inflicts an effect of `value`.
    fn thresh(&self, damage: f64, value: f64, effect_mod: f64) -> f64 {
        match self.ailment {
            "Chill" => damage * (game_constant("ChillEffectMultiplier") * effect_mod / value),
            _ => damage * (50.0 * effect_mod / value).powf(2.5),
        }
    }
}

pub(super) fn run(scope: &Scope) {
    let ctx = scope.ctx;
    let sml = &ctx.skill_mod_list;
    let cfg = Some(scope.cfg());
    if ctx.skill.has_type(SkillType::ChillingArea) || ctx.skill.has_type(SkillType::NonHitChill) {
        chilling_area(scope);
    }
    let freeze_duration_mod = 1.0
        + sml.sum(ModType::Inc, cfg, &["EnemyFreezeDuration", "EnemyAilmentDuration", "EnemyElementalAilmentDuration"]) / 100.0
        + ctx.enemy_db.sum(ModType::Inc, None, &["SelfFreezeDuration", "SelfElementalAilmentDuration", "SelfAilmentDuration", "HoarfrostFreezeDuration"])
            / 100.0;
    scope.set_out("FreezeDurationMod", freeze_duration_mod);
    if scope.out_num("FreezeChanceOnHit") + scope.out_num("FreezeChanceOnCrit") > 0.0 {
        freeze(scope, freeze_duration_mod);
    }
    // `nonDamagingAilmentsConfig` is walked with `pairs`; the entries are independent.
    for config in [
        AilmentConfig { ailment: "Chill", eff_list: vec![10.0, 20.0], ramping: false },
        AilmentConfig { ailment: "Shock", eff_list: vec![10.0, 20.0, 40.0], ramping: true },
    ] {
        non_damaging_ailment(scope, config);
    }
}

/// Chill from skills that chill without hitting (chilling areas).
fn chilling_area(scope: &Scope) {
    let ctx = scope.ctx;
    let sml = &ctx.skill_mod_list;
    let cfg = Some(scope.cfg());
    let chill = ailment_data("Chill");
    ctx.set_flag("chill", true);
    let inc_chill = sml.sum(ModType::Inc, cfg, &["EnemyChillMagnitude", "AilmentMagnitude"]);
    let more_chill = sml.more(cfg, &["EnemyChillMagnitude"]);
    let effect_mod = (1.0 + inc_chill / 100.0) * more_chill;
    scope.set_out("ChillEffectMod", effect_mod);
    let duration_mod = 1.0 + sml.sum(ModType::Inc, cfg, &["EnemyChillDuration", "EnemyAilmentDuration", "EnemyElementalAilmentDuration"]) / 100.0;
    scope.set_out("ChillDurationMod", duration_mod);
    let chill_max = sml.override_num(None, &["ChillMax"]).unwrap_or_else(|| chill.num("max"));
    let source_effect = chill_max.min((chill.num("default") * effect_mod).floor());
    scope.set_out("ChillSourceEffect", source_effect);
    let Some(b) = scope.breakdown() else { return };
    let chill_max = sml.override_num(None, &["ChillMax"]).unwrap_or_else(|| chill.num("max"));
    let mut lines = Vec::new();
    // The Lua passes `base` as a string, whose `[2]` is nil, so the base line is not shown.
    multi_chain(
        &mut lines,
        &Chain {
            label: Some(fmt("Effect of Chill: ^8(capped at %d%%)", &[chill_max.into()])),
            base: None,
            links: vec![
                ChainLink::new("%.2f ^8(increased/reduced effect of chill)", 1.0 + inc_chill / 100.0),
                ChainLink::new("%.2f ^8(more/less effect of chill)", more_chill),
            ],
            total: Some(fmt("= %.0f%%", &[source_effect.into()])),
            ..Default::default()
        },
    );
    b.borrow_mut().set_lines("DotChill", lines);
}

/// Freeze from its hit and crit chances. Never reached: the poise section sets both
/// chances to 0, and `defaultAilmentDamageTypes` has no Freeze entry (a nil index in Lua).
fn freeze(scope: &Scope, freeze_duration_mod: f64) {
    let ctx = scope.ctx;
    if let Some(gb) = &ctx.breakdown {
        gb.borrow_mut().set_lines("FreezeDurationMod", vec![scope.ailment_mode_line()]);
    }
    let (hit, crit) = scope.calc_average_unmitigated_source_damage("Freeze", scales_from("defaultAilmentDamageTypes", "Freeze"));
    let base_val = scope.calc_ailment_damage("Freeze", scope.out_num("CritChance"), hit, crit, false)
        * ctx.skill_mod_list.more(Some(scope.cfg()), &["FreezeAsThoughDealing"]);
    if base_val <= 0.0 {
        return;
    }
    ctx.set_flag("freeze", true);
    if let Some(b) = scope.breakdown() {
        push_line(
            b,
            "FreezeDPS",
            fmt(
                "For freeze to apply for the minimum of 0.3 seconds, target must have no more than %.0f Ailment Threshold.",
                &[(base_val * 20.0 * freeze_duration_mod).into()],
            ),
        );
    }
}

/// One `nonDamagingAilmentsConfig` entry: duration, effect modifier and the effect table.
fn non_damaging_ailment(scope: &Scope, mut config: AilmentConfig) {
    let ctx = scope.ctx;
    let sml = &ctx.skill_mod_list;
    let enemy_db = &ctx.enemy_db;
    let cfg = Some(scope.cfg());
    let ailment = config.ailment;
    if scope.out_num(&format!("{ailment}ChanceOnHit")) + scope.out_num(&format!("{ailment}ChanceOnCrit")) <= 0.0 {
        return;
    }
    if let Some(gb) = &ctx.breakdown {
        gb.borrow_mut().set_lines(format!("{ailment}EffectMod"), vec![scope.ailment_mode_line()]);
    }
    let (hit, crit) = scope.calc_average_unmitigated_source_damage(ailment, scales_from("defaultAilmentDamageTypes", ailment));
    let damage = scope.calc_ailment_damage(ailment, scope.out_num("CritChance"), hit, crit, false)
        * sml.more(cfg, &[&format!("{ailment}AsThoughDealing")]);
    if damage <= 0.0 {
        return;
    }
    ctx.set_flag(&ailment.to_lowercase(), true);
    let data = ailment_data(ailment);
    let enemy_duration = format!("Enemy{ailment}Duration");
    let self_duration = format!("Self{ailment}Duration");
    let enemy_names = [enemy_duration.as_str(), "EnemyElementalAilmentDuration", "EnemyAilmentDuration"];
    let self_names = [self_duration.as_str(), "SelfElementalAilmentDuration", "SelfAilmentDuration"];
    let inc_dur = sml.sum(ModType::Inc, cfg, &enemy_names) + enemy_db.sum(ModType::Inc, None, &self_names);
    let more_dur = sml.more(cfg, &enemy_names) * enemy_db.more(None, &self_names);
    let base_duration = data.num("duration");
    let duration = base_duration * (1.0 + inc_dur / 100.0) * more_dur * ctx.debuff_duration_mult;
    scope.set_out(format!("{ailment}Duration"), duration);
    let effect_mod = mod_mult(sml, cfg, &[&format!("Enemy{ailment}Magnitude"), "AilmentMagnitude"])
        * mod_mult(enemy_db, cfg, &[&format!("Self{ailment}Magnitude"), "AilmentMagnitude"]);
    scope.set_out(format!("{ailment}EffectMod"), effect_mod);
    let Some(b) = scope.breakdown() else { return };
    effect_table(scope, &mut config, damage, effect_mod);

    if duration == base_duration {
        return;
    }
    let mut lines = Vec::new();
    if ctx.is_attack {
        lines.push(format!("{}:", scope.pass.label));
    }
    lines.push(fmt("%.2fs ^8(base duration)", &[base_duration.into()]));
    if inc_dur != 0.0 {
        lines.push(fmt("x %.2f ^8(increased/reduced duration)", &[(1.0 + inc_dur / 100.0).into()]));
    }
    if more_dur != 1.0 {
        lines.push(fmt("x %.2f ^8(more/less duration)", &[more_dur.into()]));
    }
    if ctx.debuff_duration_mult != 1.0 {
        lines.push(fmt("/ %.2f ^8(debuff expires slower/faster)", &[(1.0 / ctx.debuff_duration_mult).into()]));
    }
    lines.push(fmt("= %.2fs", &[duration.into()]));
    b.borrow_mut().set_lines(format!("{ailment}Duration"), lines);
}

/// The `<ailment>DPS` breakdown table: the ailment threshold needed for each effect value.
fn effect_table(scope: &Scope, config: &mut AilmentConfig, damage: f64, effect_mod: f64) {
    let Some(b) = scope.breakdown() else { return };
    let ctx = scope.ctx;
    let ailment = config.ailment;
    let data = ailment_data(ailment);
    let (maximum, current) = {
        let out = ctx.output.borrow();
        let maximum = out.get(&format!("Maximum{ailment}")).unwrap_or_else(|| data.num("max"));
        (maximum, out.get(&format!("Current{ailment}")).unwrap_or(0.0).min(maximum).max(0.0))
    };
    let desired = ctx.enemy_db.sum(ModType::Base, None, &[&format!("Desired{ailment}Val")]).min(maximum).max(0.0);
    let minimum = data.num("min");
    let hit_effect = (scope.enemy_threshold > 0.0).then(|| config.effect(damage, effect_mod, scope.enemy_threshold));
    let eff_list = &mut config.eff_list;
    if minimum != 0.0 {
        eff_list.push(minimum);
    }
    if let Some(hit_effect) = hit_effect {
        eff_list.push(hit_effect);
    }
    if !eff_list.contains(&maximum) {
        eff_list.push(maximum);
    }
    if current > 0.0 && !eff_list.contains(&current) {
        eff_list.push(current);
    }
    if desired > 0.0 && !eff_list.contains(&desired) && current == 0.0 {
        eff_list.push(desired);
    }
    eff_list.sort_by(f64::total_cmp);

    let label = if current > 0.0 && config.ramping {
        format!(
            "Resulting ailment effect{}",
            fmt(" ^8(with a ^7%s%% ^8%s on the enemy)^7", &[current.into(), ailment.into()])
        )
    } else {
        "Resulting ailment effect".to_string()
    };
    let precision = data.num("precision");
    let scale = 10f64.powf(precision);
    let value_format = format!("%.{}f%%", num_to_string(precision));
    let enemy_is_boss = ctx.env.config_input().value("enemyIsBoss").clone();
    let mut rows = Vec::new();
    for &raw_value in config.eff_list.iter() {
        let thresh = config.thresh(damage, raw_value, effect_mod);
        let dec_check = raw_value / raw_value.floor();
        let value = (raw_value * scale).floor() / scale;
        let mut thresh_string = fmt("%d", &[thresh.into()]);
        if (thresh + 0.5).floor() == (scope.enemy_threshold + 0.5).floor() {
            thresh_string.push_str(&fmt(" ^8(%s)", std::slice::from_ref(&enemy_is_boss)));
        }
        let mut labels = Vec::new();
        if dec_check == 1.0 && value != 0.0 {
            if value == current {
                labels.push("current");
            }
            if value == desired {
                labels.push("desired");
            }
            if value == maximum {
                labels.push("maximum");
            }
            if value == minimum {
                labels.push("minimum");
            }
        }
        let mut effect = fmt(&value_format, &[value.into()]);
        if !labels.is_empty() {
            effect.push_str(&format!(" ^8({})", labels.join(", ")));
        }
        rows.push(Value::table(Table::new().with("effect", effect).with("thresh", thresh_string)));
    }
    let col = |label: String, key: &str| Value::table(Table::new().with("label", label).with("key", key));
    let mut bd = b.borrow_mut();
    let entry = bd.entry(&format!("{ailment}DPS"));
    entry.set("label", label);
    entry.set("rowList", Value::list(rows));
    entry.set("colList", Value::list([col("Ailment Threshold".to_string(), "thresh"), col(format!("{ailment} Effect"), "effect")]));
}
