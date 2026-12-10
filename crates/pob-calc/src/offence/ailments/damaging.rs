//! "Calculate damaging ailment values": Bleed, Poison and Ignite
//! (`calcDamagingAilmentOutputs`).

use std::collections::HashMap;

use pob_core::{KeywordFlag, Mod, ModFlag, ModType, Table, Value};

use super::{Scope, scales_from};
use crate::offence::color::{CUSTOM, NEGATIVE};
use crate::breakdown::{self, EffMultExtra, fmt};
use crate::calc_tools::mod_mult;
use crate::mod_store::{ModCfg, SkillCond};
use crate::offence::helpers::calc_resist_for_type;
use crate::offence::{DMG_TYPES, is_elemental, push_line};

pub(super) fn run(scope: &Scope) {
    let ctx = scope.ctx;
    let data = pob_data::global();
    for ailment in ["Bleed", "Poison", "Ignite"] {
        let damage_type = data.constant("defaultAilmentDamageTypes").get(ailment).get("DamageType").as_str().unwrap_or("");
        let default_types = scales_from("defaultAilmentDamageTypes", ailment);
        if ctx.can_deal(damage_type) {
            calc_damaging_ailment_outputs(scope, ailment, damage_type, default_types);
            continue;
        }
        for ty in DMG_TYPES {
            // e.g. Avatar of Fire + Blistering Bond: DealNoPhysical + FireCanBleed.
            if ctx.skill_mod_list.flag(Some(&ctx.skill_cfg), &[&format!("{ty}Can{ailment}")]) {
                calc_damaging_ailment_outputs(scope, ailment, ty, default_types);
            }
        }
    }
}

/// The base damage values of a damaging ailment, before effect and enemy modifiers.
struct AilmentBase {
    dot_cfg: ModCfg,
    max_stacks: f64,
    ailment_stacks: f64,
    rate_mod: f64,
    duration_base: f64,
    duration_mod: f64,
    /// `globalOutput[ailment .. "Duration"]`.
    duration: f64,
    application_val: f64,
    base_min_val: f64,
    base_max_val: f64,
    base_val: f64,
}

/// `calcDamagingAilmentOutputs(ailment, ailmentDamageType, defaultDamageTypes)`.
fn calc_damaging_ailment_outputs(scope: &Scope, ailment: &str, ailment_damage_type: &str, default_types: Option<&Value>) {
    if !scope.ctx.can_deal(ailment_damage_type) {
        return;
    }
    let total_chance = {
        let out = scope.output().borrow();
        out.num(&format!("{ailment}ChanceOnHit"))
            + out.num(&format!("{ailment}ChanceOnCrit"))
            + out.get(&format!("{ailment_damage_type}{ailment}Chance")).unwrap_or(0.0)
    };
    if total_chance <= 0.0 {
        return;
    }
    let base = calc_ailment_base(scope, ailment, ailment_damage_type, default_types);
    if base.base_val > 0.0 {
        apply_ailment_damage(scope, ailment, ailment_damage_type, &base);
    }
}

/// `calcDamagingAilmentOutputs` up to the base values: cfg, stacks, duration, roll and
/// the `calcAilmentDamage` calls.
fn calc_ailment_base(scope: &Scope, ailment: &str, ailment_damage_type: &str, default_types: Option<&Value>) -> AilmentBase {
    let ctx = scope.ctx;
    let sml = &ctx.skill_mod_list;
    let enemy_db = &ctx.enemy_db;
    let skill = ctx.skill;
    let cfg = Some(scope.cfg());
    let lower = ailment.to_lowercase();

    // The Lua also stores this cfg as `activeSkill.<ailment>Cfg` (`OH<ailment>Cfg` for the
    // off hand), which only the calcs tab reads.
    let mut dot_cfg = dot_cfg(scope, ailment, ailment_damage_type);
    scope.check_weapon1h_flags(&mut dot_cfg);
    if let Some(b) = scope.breakdown() {
        for damage_type in DMG_TYPES {
            b.borrow_mut().set(format!("{ailment}{damage_type}"), Table::new().with("damageTypes", Table::new()));
        }
    }

    let (chance_on_hit, chance_on_crit, crit_chance) =
        (scope.out_num(&format!("{ailment}ChanceOnHit")), scope.out_num(&format!("{ailment}ChanceOnCrit")), scope.out_num("CritChance"));
    scope.set_global(format!("{ailment}ChancePerHit"), chance_on_hit * (1.0 - crit_chance / 100.0) + chance_on_crit * crit_chance / 100.0);

    let stacks_name = format!("{ailment}Stacks");
    let mut max_stacks = 1.0;
    if sml.flag(Some(&ctx.skill_cfg), &[&format!("{ailment}CanStack")]) {
        ctx.set_flag(&format!("{lower}CanStack"), true);
        max_stacks = sml
            .override_num(cfg, &[&stacks_name])
            .unwrap_or_else(|| (max_stacks + sml.sum(ModType::Base, cfg, &[&stacks_name])) * sml.more(cfg, &[&stacks_name]));
    }
    scope.set_global(format!("{ailment}StacksMax"), max_stacks);

    let ailment_type_mod = if ailment_damage_type != "Physical" && ailment_damage_type != "Chaos" { "Elemental" } else { ailment_damage_type };
    let rate_mod = (mod_mult(sml, cfg, &[&format!("{ailment}Faster")]) + enemy_db.sum(ModType::Inc, None, &[&format!("Self{ailment}Faster")]) / 100.0)
        / mod_mult(sml, cfg, &[&format!("{ailment}Slower")]);
    let duration_is_skill_duration = skill.data_flag(&format!("{lower}DurationIsSkillDuration"));
    let duration_base = duration_is_skill_duration
        .then(|| skill.data_num("duration"))
        .flatten()
        .or_else(|| ctx.env.mod_db.override_num(None, &[&format!("{ailment}DurationBase")]))
        .unwrap_or_else(|| pob_data::global().misc_num(&format!("{ailment}DurationBase")));
    let enemy_duration = format!("Enemy{ailment}Duration");
    let enemy_type_duration = format!("Enemy{ailment_type_mod}AilmentDuration");
    let mut duration_names = vec![enemy_duration.as_str(), "EnemyAilmentDuration", enemy_type_duration.as_str(), "DamagingAilmentDuration"];
    if duration_is_skill_duration {
        duration_names.push("Duration");
    }
    let self_duration = format!("Self{ailment}Duration");
    let self_type_duration = format!("Self{ailment_type_mod}AilmentDuration");
    let duration_mod = (mod_mult(sml, Some(&dot_cfg), &duration_names)
        * mod_mult(enemy_db, None, &[&self_duration, "SelfAilmentDuration", &self_type_duration]))
    .max(0.0);
    let duration = duration_base * duration_mod / rate_mod * ctx.debuff_duration_mult;
    scope.set_global(format!("{ailment}Duration"), duration);

    // The chance any given hit applies the ailment.
    let ailment_chance = chance_on_hit / 100.0 * (1.0 - crit_chance / 100.0) + chance_on_crit / 100.0 * crit_chance / 100.0;
    let (accuracy, dps_multiplier, cooldown, hit_time) = {
        let out = scope.output().borrow();
        (out.num("HitChance"), out.num("DpsMultiplier"), out.get("Cooldown"), out.get("HitTime").unwrap_or_else(|| out.num("Time")))
    };
    // The average number of ailments active on the enemy at once.
    let mut ailment_stacks = accuracy / 100.0 * ailment_chance * dps_multiplier;
    let config_stacks = enemy_db.sum(ModType::Base, None, &[&format!("Multiplier:{ailment}Stacks")]);
    let triggered_on_death = skill.data_flag("triggeredOnDeath");
    if !triggered_on_death {
        if let Some(cooldown) = cooldown {
            ailment_stacks *= duration / cooldown.max(hit_time);
        } else if scope.global_hit_speed() > 0.0 {
            // Skills with no cast, attack or cooldown time are assumed to be cast once.
            ailment_stacks *= duration * scope.global_hit_speed();
        }
        let skill_cfg = Some(&ctx.skill_cfg);
        let active_totems = ctx.env.mod_db.override_num(None, &["TotemsSummoned"]).unwrap_or_else(|| {
            sml.sum(ModType::Base, skill_cfg, &["ActiveTotemLimit", "ActiveBallistaLimit"]) * mod_mult(sml, skill_cfg, &["ActiveTotemLimit"])
        });
        if ctx.flag("totem") {
            ailment_stacks *= active_totems;
        }
        if config_stacks > 0.0 {
            ailment_stacks = config_stacks;
        }
        if ailment_stacks <= 1.0 {
            sml.add_mod(Mod::flag(format!("Condition:Single{ailment}")).with_source(lower.clone()));
        }
    }

    // The ratio of ailments applied to the maximum effective ailments.
    let stack_potential = ailment_stacks / max_stacks;
    scope.set_global(format!("{ailment}StackPotential"), stack_potential);
    scope.set_global(format!("{ailment}StackPotentialPercent"), stack_potential * 100.0);
    if let Some(gb) = &ctx.breakdown {
        let mut lines = vec![
            format!("{CUSTOM}The percentage of your max stacks that are applied on average if you are attacking constantly"),
            String::new(),
        ];
        if config_stacks > 0.0 {
            lines.push(fmt("%.2f ^8(ailment stacks config override)", &[config_stacks.into()]));
        } else {
            lines.push(fmt("%.2f ^8(chance to hit)", &[(accuracy / 100.0).into()]));
            lines.push(fmt("* %.2f ^8(chance to apply)", &[ailment_chance.into()]));
            if triggered_on_death {
                lines.push("* 1 ^8Cast on Death override".to_string());
            } else if let Some(cooldown) = cooldown {
                lines.push(fmt(
                    "* (%.2f / max(%.2f, %.2f) ^8(Duration / max(Cooldown, Cast Time))",
                    &[duration.into(), cooldown.into(), hit_time.into()],
                ));
            } else if scope.global_hit_speed() > 0.0 {
                let global_hit_time = ctx.output.borrow().get("HitTime").unwrap_or_else(|| scope.out_num("Time"));
                lines.push(fmt("* (%.2f / %.2f) ^8(Duration / Attack Time)", &[duration.into(), global_hit_time.into()]));
            }
            if dps_multiplier != 1.0 {
                lines.push(fmt("* %g ^8(DPS multiplier for this skill)", &[dps_multiplier.into()]));
            }
        }
        lines.push(fmt("/ %d ^8(max number of stacks)", &[max_stacks.into()]));
        lines.push(fmt("= %.2f", &[stack_potential.into()]));
        gb.borrow_mut().set_lines(format!("{ailment}StackPotential"), lines);
    }

    // The damage of each application as a percentage of its maximum: only the strongest
    // applications deal damage when over-stacking, which shifts the roll up.
    let roll_average = if stack_potential > 1.0 { (ailment_stacks - (max_stacks - 1.0) / 2.0) / (ailment_stacks + 1.0) * 100.0 } else { 50.0 };
    scope.set_global(format!("{ailment}RollAverage"), roll_average);
    if let Some(gb) = &ctx.breakdown {
        let mut lines = vec![
            format!("{CUSTOM}This is the average roll of an ailment affecting the enemy if you are constantly attacking"),
            format!("{CUSTOM}Uses a weighted average formula when stack potential is over 100%"),
            fmt(&format!("{CUSTOM}If hitting constantly, your average strongest ailment currently achieves ^7%.2f%%{CUSTOM} of its max damage"), &[roll_average.into()]),
            String::new(),
            "Average Roll:".to_string(),
        ];
        if ailment_stacks >= max_stacks {
            lines.push(fmt("%.2f - (%.2f - 1)/2", &[ailment_stacks.into(), max_stacks.into()]));
            lines.push(fmt("/ (%.2f + 1)", &[ailment_stacks.into()]));
            lines.push(fmt("= %.2f%%", &[roll_average.into()]));
        } else {
            lines.push(fmt("50%% (averaging <= %d applications)", &[max_stacks.into()]));
        }
        gb.borrow_mut().set_lines(format!("{ailment}RollAverage"), lines);
    }

    let source = scope.calc_min_max_unmitigated_ailment_source_damage(ailment, default_types, false);
    let hit_avg = source.hit_min + (source.hit_max - source.hit_min) * roll_average / 100.0;
    let crit_avg = source.crit_min + (source.crit_max - source.crit_min) * roll_average / 100.0;
    if let Some(gb) = &ctx.breakdown {
        let mut lines = vec![
            "Non-Crit Dmg Derivation:".to_string(),
            fmt("%.0f + (%.0f - %.0f) * %.2f%%", &[source.hit_min.into(), source.hit_max.into(), source.hit_min.into(), roll_average.into()]),
            "^8min combined sources + (max combined sources - min combined sources) * average roll".to_string(),
            fmt("= %.2f", &[hit_avg.into()]),
        ];
        if hit_avg != crit_avg || scope.out_num("CritChance") > 0.0 {
            lines.push(String::new());
            lines.push("Crit Dmg Derivation:".to_string());
            lines.push(fmt(
                "%.0f + (%.0f - %.0f) * %.2f%%",
                &[source.crit_min.into(), source.crit_max.into(), source.crit_min.into(), roll_average.into()],
            ));
            lines.push("^8min combined sources + (max combined sources - min combined sources) * average roll".to_string());
            lines.push(fmt("= %.2f", &[crit_avg.into()]));
        }
        gb.borrow_mut().set_lines(format!("{ailment}DPS"), lines);
    }

    // Over-stacking increases the chance that a crit ailment is present.
    let crit_chance = scope.out_num("CritChance");
    let ailment_crit_chance = 100.0 * (1.0 - (1.0 - crit_chance / 100.0).powf(stack_potential.max(1.0)));
    let magnitude_effect = mod_mult(sml, Some(&dot_cfg), &["AilmentMagnitude"]);
    scope.set_global(format!("{ailment}MagnitudeEffect"), magnitude_effect);
    let percent_base = pob_data::global().misc_num(&format!("{ailment}PercentBase")) * magnitude_effect;
    // A single application, unlike `base_val` which favours the strongest of overlapping ailments.
    let application_val = scope.calc_ailment_damage(
        ailment,
        crit_chance,
        (source.hit_min + source.hit_max) / 2.0,
        (source.crit_min + source.crit_max) / 2.0,
        true,
    ) * percent_base;
    let base_min_val = scope.calc_ailment_damage(ailment, ailment_crit_chance, source.hit_min, 0.0, true) * percent_base;
    let base_max_val = scope.calc_ailment_damage(ailment, 100.0, source.hit_max, source.crit_max, true) * percent_base;
    let base_val = scope.calc_ailment_damage(ailment, ailment_crit_chance, hit_avg, crit_avg, false) * percent_base;

    AilmentBase {
        dot_cfg,
        max_stacks,
        ailment_stacks,
        rate_mod,
        duration_base,
        duration_mod,
        duration,
        application_val,
        base_min_val,
        base_max_val,
        base_val,
    }
}

/// `activeSkill[ailment:lower() .. "Cfg"]`: the damage over time cfg of the ailment, whose
/// `skillCond` sets `CriticalStrike` and falls back to the skill's and the pass's conditions.
fn dot_cfg(scope: &Scope, ailment: &str, ailment_damage_type: &str) -> ModCfg {
    let skill_cfg = &scope.ctx.skill_cfg;
    let pass_cfg = scope.cfg();
    let melee_hit = if pass_cfg.flags & ModFlag::Melee != 0 { ModFlag::MeleeHit } else { 0 };
    let keyword = |name: &str| KeywordFlag::from_name(name).unwrap_or(0);
    ModCfg {
        skill_name: skill_cfg.skill_name.clone(),
        skill_part: skill_cfg.skill_part,
        skill_types: skill_cfg.skill_types.clone(),
        summon_skill_name: skill_cfg.summon_skill_name.clone(),
        slot_name: skill_cfg.slot_name.clone(),
        flags: ModFlag::Dot | ModFlag::Ailment | (pass_cfg.flags & ModFlag::WeaponMask) | melee_hit,
        keyword_flags: (pass_cfg.keyword_flags & !KeywordFlag::Hit)
            | keyword(ailment)
            | KeywordFlag::Ailment
            | keyword(&format!("{ailment_damage_type}Dot")),
        skill_cond: SkillCond::with_fallbacks(
            HashMap::from([("CriticalStrike".to_string(), true)]),
            vec![skill_cfg.skill_cond.clone(), pass_cfg.skill_cond.clone()],
        ),
        skill_dist: skill_cfg.skill_dist,
        ..Default::default()
    }
}

/// The DPS values of an ailment that deals damage.
struct AilmentDps {
    effect_mod: f64,
    active_ailments: f64,
    eff_mult: f64,
    uncapped: f64,
    capped: f64,
    min_uncapped: f64,
    min_capped: f64,
    max_uncapped: f64,
    max_capped: f64,
}

/// The `baseVal > 0` branch of `calcDamagingAilmentOutputs`.
fn apply_ailment_damage(scope: &Scope, ailment: &str, ailment_damage_type: &str, base: &AilmentBase) {
    let ctx = scope.ctx;
    let lower = ailment.to_lowercase();
    ctx.set_flag(&lower, true);
    let mut eff_mult = 1.0;
    if ctx.env.mode_effective.get() {
        let sml = &ctx.skill_mod_list;
        let cfg = Some(scope.cfg());
        eff_mult = if sml.flag(cfg, &[&format!("{ailment}ToChaos")]) {
            enemy_eff_mult(scope, ailment, "Chaos", false, &base.dot_cfg)
        } else if sml.flag(cfg, &[&format!("{ailment}ToFire")]) {
            // The Lua leaves out `ElementalDamageTaken` for ailments converted to fire.
            enemy_eff_mult(scope, ailment, "Fire", false, &base.dot_cfg)
        } else {
            enemy_eff_mult(scope, ailment, ailment_damage_type, is_elemental(ailment_damage_type), &base.dot_cfg)
        };
    }

    let effect_mod = mod_mult(&ctx.skill_mod_list, Some(&base.dot_cfg), &["AilmentEffect"]);
    scope.set_global(format!("{ailment}UnmitigatedDamage"), base.application_val * effect_mod * base.rate_mod * base.duration);
    let active_ailments = base.ailment_stacks.min(base.max_stacks);
    let dps_cap = pob_data::global().misc_num("DotDpsCap");
    let scaled = |val: f64| val * effect_mod * base.rate_mod * active_ailments * eff_mult;
    let dps = AilmentDps {
        effect_mod,
        active_ailments,
        eff_mult,
        uncapped: scaled(base.base_val),
        capped: scaled(base.base_val).min(dps_cap),
        min_uncapped: scaled(base.base_min_val),
        min_capped: scaled(base.base_min_val).min(dps_cap),
        max_uncapped: scaled(base.base_max_val),
        max_capped: scaled(base.base_max_val).min(dps_cap),
    };
    scope.set_out(format!("{ailment}DPS"), dps.capped);

    match ailment {
        "Ignite" => ground_dps(scope, base, &dps, ["IgniteDpsAsBurningGround", "BurningGroundDPS", "BurningGroundFromIgnite"], "ignite damage per second", "Burning"),
        "Poison" => ground_dps(scope, base, &dps, ["PoisonDpsAsCausticGround", "CausticGroundDPS", "CausticGroundFromPoison"], "single poison damage per second", "Caustic"),
        _ => {}
    }

    let total_damage = scope.out_num(&format!("{ailment}DPS")) * base.duration;
    scope.set_global(format!("{ailment}Damage"), total_damage);
    let can_stack = ctx.flag(&format!("{lower}CanStack"));
    if can_stack {
        let ailment_dps = scope.out_num(&format!("{ailment}DPS"));
        scope.set_out(format!("{ailment}Damage"), ailment_dps * base.duration);
        scope.set_out(format!("{ailment}StacksMax"), base.max_stacks);
        scope.set_out(format!("Total{ailment}DPS"), ailment_dps);
    }

    if scope.breakdown().is_some() {
        dps_breakdown(scope, ailment, base, &dps, can_stack);
    }
}

/// The enemy's resistance and damage taken multiplier for the ailment's damage type,
/// written to `globalOutput[ailment .. "EffMult"]`.
fn enemy_eff_mult(scope: &Scope, ailment: &str, damage_type: &str, elemental_taken: bool, dot_cfg: &ModCfg) -> f64 {
    let ctx = scope.ctx;
    let enemy_db = &ctx.enemy_db;
    let resist = calc_resist_for_type(ctx, damage_type, Some(dot_cfg));
    let type_taken = format!("{damage_type}DamageTaken");
    let type_taken_over_time = format!("{damage_type}DamageTakenOverTime");
    let mut names = vec!["DamageTaken", "DamageTakenOverTime", type_taken.as_str(), type_taken_over_time.as_str()];
    if elemental_taken {
        names.push("ElementalDamageTaken");
    }
    let taken_inc = enemy_db.sum(ModType::Inc, Some(dot_cfg), &names);
    let taken_more = enemy_db.more(Some(dot_cfg), &names);
    let eff_mult = (1.0 - resist / 100.0) * (1.0 + taken_inc / 100.0) * taken_more;
    scope.set_global(format!("{ailment}EffMult"), eff_mult);
    if scope.breakdown().is_none() || eff_mult == 1.0 {
        return eff_mult;
    }
    let equal_flag = format!("Enemy{damage_type}ResistEqualToYours");
    let source_res = if ctx.env.mod_db.flag(None, &[&equal_flag]) {
        format!("Your {damage_type} Resistance")
    } else if ctx.env.party_members().is_some_and(|p| p.mod_db().flag(None, &[&equal_flag])) {
        format!("Party Member {damage_type} Resistance")
    } else {
        damage_type.to_string()
    };
    if let Some(gb) = &ctx.breakdown {
        let lines = breakdown::eff_mult(damage_type, resist, 0.0, taken_inc, eff_mult, taken_more, Some(&source_res), true, EffMultExtra::default());
        gb.borrow_mut().set_lines(format!("{ailment}EffMult"), lines);
    }
    eff_mult
}

/// Burning ground from Ignite and caustic ground from Poison. `keys` are the mod name,
/// the DPS output and the source flag output.
fn ground_dps(scope: &Scope, base: &AilmentBase, dps: &AilmentDps, keys: [&str; 3], per_second_label: &str, ground: &str) {
    let ctx = scope.ctx;
    let [mod_name, dps_key, from_key] = keys;
    let player_mult = ctx.skill_mod_list.max(None, &[mod_name]).unwrap_or(0.0);
    let enemy_mult = ctx.enemy_db.max(None, &[mod_name]).unwrap_or(0.0);
    let ground_mult = player_mult.max(enemy_mult);
    if ground_mult <= 0.0 {
        return;
    }
    let per_second = base.base_val * dps.effect_mod * base.rate_mod;
    let ground_dps = (per_second * dps.eff_mult * ground_mult / 100.0).min(pob_data::global().misc_num("DotDpsCap"));
    scope.set_global(dps_key, ground_dps);
    scope.set_global(from_key, true);
    if let Some(gb) = &ctx.breakdown {
        gb.borrow_mut().set_lines(
            dps_key,
            vec![
                fmt(&format!("%.1f ^8({per_second_label})"), &[per_second.into()]),
                fmt(&format!("* %.1f%% ^8(percent as {ground} ground)"), &[ground_mult.into()]),
                fmt("* %.3f ^8(effective DPS modifier)", &[dps.eff_mult.into()]),
                fmt("= %.1f ^8per second", &[ground_dps.into()]),
            ],
        );
    }
}

/// The pass's `<ailment>DPS`, `<ailment>Damage` and the global `<ailment>Duration` breakdowns.
fn dps_breakdown(scope: &Scope, ailment: &str, base: &AilmentBase, dps: &AilmentDps, can_stack: bool) {
    let Some(b) = scope.breakdown() else { return };
    let key = format!("{ailment}DPS");
    let push = |line: String| push_line(b, &key, line);
    let percent_base = pob_data::global().misc_num(&format!("{ailment}PercentBase"));
    let magnitude_effect = scope.ctx.output.borrow().num(&format!("{ailment}MagnitudeEffect"));
    push(fmt("x %.2f ^8(ailment deals %d%% per second)", &[percent_base.into(), (percent_base * 100.0).into()]));
    push(fmt("x %.2f ^8(ailment magnitude effect)", &[magnitude_effect.into()]));
    push(fmt("= %.1f", &[base.base_val.into()]));
    push(String::new());
    push(format!("Average DPS for all {ailment}s:"));
    if base.base_val != dps.uncapped {
        push(fmt("%.1f ^8(base damage per second)", &[base.base_val.into()]));
    }
    if dps.effect_mod != 1.0 {
        push(fmt("x %.2f ^8(ailment effect modifier)", &[dps.effect_mod.into()]));
    }
    if base.rate_mod != 1.0 {
        push(fmt("x %.2f ^8(rate modifier)", &[base.rate_mod.into()]));
    }
    if dps.active_ailments != 1.0 {
        push(fmt("x %.2f ^8(avg ailment stacks)", &[dps.active_ailments.into()]));
    }
    if dps.eff_mult != 1.0 {
        push(fmt("x %.3f ^8(effective DPS modifier from enemy debuffs)", &[dps.eff_mult.into()]));
    }
    let output_dps = scope.out_num(&format!("{ailment}DPS"));
    let overcap = |label: &str, uncapped: f64, capped: f64| {
        fmt(
            &format!("^8(Raw {label}ailment DPS is {NEGATIVE}overcapped ^8by^7 %.0f ^8:^7 %.1f%%^8)"),
            &[(uncapped - capped).into(), ((uncapped - capped) / capped * 100.0).into()],
        )
    };
    if output_dps != dps.uncapped {
        push(fmt("= %.1f ^8(Uncapped raw ailment DPS)", &[dps.uncapped.into()]));
        push(overcap("", dps.uncapped, dps.capped));
        push(fmt("= %d ^8(Capped ailment DPS)", &[dps.capped.into()]));
    } else {
        push(fmt("= %.1f ^8per second", &[output_dps.into()]));
    }
    push(fmt("%.2f%% of Maximum ailment DPS", &[(output_dps / dps.max_capped * 100.0).into()]));
    push(String::new());
    push("DPS Range:".to_string());
    let range = [dps.min_uncapped.into(), dps.max_uncapped.into()];
    if dps.max_capped == dps.max_uncapped && dps.min_capped == dps.min_uncapped {
        push(fmt("%.0f to %.0f ^8(ailment DPS Range)", &range));
    } else {
        push(fmt("%.0f to %.0f ^8(Uncapped ailment DPS Range)", &range));
    }
    if dps.min_capped != dps.min_uncapped {
        push(overcap("Min ", dps.min_uncapped, dps.min_capped));
    }
    if dps.max_capped != dps.max_uncapped {
        push(overcap("Max ", dps.max_uncapped, dps.max_capped));
    }
    if dps.max_capped != dps.max_uncapped || dps.min_capped != dps.min_uncapped {
        push(fmt("%.0f to %.0f ^8(Capped ailment DPS Range)", &[dps.min_capped.into(), dps.max_capped.into()]));
    }

    if can_stack {
        let mut lines = Vec::new();
        if scope.ctx.is_attack {
            lines.push(format!("{}:", scope.pass.label));
        }
        lines.push(fmt("%.1f ^8(DPS of all stacks)", &[base.base_val.into()]));
        lines.push(fmt("x %.2fs ^8(ailment duration)", &[base.duration.into()]));
        lines.push(fmt("= %.1f ^8total damage of all stacks", &[scope.out_num(&format!("{ailment}Damage")).into()]));
        b.borrow_mut().set_lines(format!("{ailment}Damage"), lines);
    }
    if base.duration == base.duration_base {
        return;
    }
    let Some(gb) = &scope.ctx.breakdown else { return };
    let mut lines = vec![fmt("%.2fs ^8(base duration)", &[base.duration_base.into()])];
    if base.duration_mod != 1.0 {
        lines.push(fmt("x %.2f ^8(duration modifier)", &[base.duration_mod.into()]));
    }
    if base.rate_mod != 1.0 {
        lines.push(fmt("/ %.2f ^8(burn rate modifier)", &[base.rate_mod.into()]));
    }
    let debuff_duration_mult = scope.ctx.debuff_duration_mult;
    if debuff_duration_mult != 1.0 {
        lines.push(fmt("/ %.2f ^8(debuff expires slower/faster)", &[(1.0 / debuff_duration_mult).into()]));
    }
    lines.push(fmt("= %.2fs", &[base.duration.into()]));
    gb.borrow_mut().set_lines(format!("{ailment}Duration"), lines);
}
