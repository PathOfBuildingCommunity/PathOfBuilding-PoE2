//! The hit part of the damage pass loop (`CalcOffence.lua`, from the hit rate to the PvP
//! values): culling, the gain table, the base, converted and gained damage, and the
//! per-type summary after the hit passes. The hit passes, leech, averages and PvP are in
//! the sibling `hit_*` modules.

use pob_core::common::round;
use pob_core::{Mod, ModType, Table, Value};

use super::helpers::{calc_converted_damage, calc_gained_damage, game_constant};
use super::{Ctx, DMG_TYPES, Pass, dmg_index, hit_average, hit_damage, hit_leech, hit_pvp, is_elemental, push_line};
use crate::breakdown::fmt;
use crate::calc_tools::mod_mult;
use crate::model::TableExt;

pub(super) fn run_pass(ctx: &mut Ctx, pass: &Pass) {
    let hit_rate = {
        let out = pass.output.borrow();
        out.num("HitChance") / 100.0 * hit_speed(ctx) * out.num("DpsMultiplier")
    };
    calc_cull(ctx, pass, hit_rate);
    let reserved = ctx.enemy_db.sum(ModType::Base, None, &["LifeReservationPercent"]);
    ctx.output.borrow_mut().set("ReservationDpsMultiplier", 100.0 / (100.0 - reserved));
    ctx.gain_table = build_gain_table(ctx);
    calc_base_damage(ctx, pass);
    calc_summed_damage(ctx, pass);

    let totals = hit_damage::run(ctx, pass);
    {
        let mut out = pass.output.borrow_mut();
        out.set("TotalMin", totals.hit_min);
        out.set("TotalMax", totals.hit_max);
    }
    update_elemental_equilibrium(ctx, pass);
    mark_damage_types(ctx, pass, totals.hit_avg);
    hit_leech::run(ctx, pass, hit_rate, &totals);

    let cfg = Some(&pass.cfg);
    let regen = |name: &str| ctx.enemy_db.sum(ModType::Inc, cfg, &[name]);
    let (life, mana, energy_shield) = (regen("LifeRegen"), regen("ManaRegen"), regen("EnergyShieldRegen"));
    {
        let mut out = pass.output.borrow_mut();
        out.set("EnemyLifeRegen", life);
        out.set("EnemyManaRegen", mana);
        out.set("EnemyEnergyShieldRegen", energy_shield);
    }

    hit_average::run(ctx, pass, &totals);
    hit_pvp::run(ctx, pass, &totals);
}

/// `globalOutput.HitSpeed or globalOutput.Speed`.
pub(super) fn hit_speed(ctx: &Ctx) -> f64 {
    let global = ctx.output.borrow();
    global.get("HitSpeed").unwrap_or_else(|| global.num("Speed"))
}

/// Culling strike thresholds (`globalOutput.CullPercent`, `CullMultiplier`).
fn calc_cull(ctx: &Ctx, pass: &Pass, hit_rate: f64) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&pass.cfg);
    let enemy_rarity = if ctx.enemy_db.flag(None, &["Condition:Unique"]) {
        "Unique"
    } else if ctx.enemy_db.flag(None, &["Condition:RareOrUnique"]) {
        "Rare"
    } else {
        "Normal"
    };
    let threshold = |flag: &str| if sml.flag(cfg, &[flag]) { game_constant(&format!("CullingStrike{enemy_rarity}Threshold")) } else { 0.0 };
    let critical_override = sml.override_num(cfg, &["CriticalCullPercent"]);
    let mut critical_cull = critical_override.unwrap_or_else(|| threshold("CritCanCull"));
    if critical_cull > 0.0 {
        let crit_chance = pass.output.borrow().num("CritChance");
        critical_cull = critical_cull.min(critical_cull * (1.0 - (1.0 - crit_chance / 100.0).powf(hit_rate)));
    }
    let regular_override = sml.override_num(cfg, &["CullPercent"]);
    let regular_cull = regular_override.unwrap_or_else(|| threshold("CanCull"));
    let inc_cull_percent = 1.0 + sml.sum(ModType::Inc, cfg, &["CullPercent"]) / 100.0;
    let max_cull_percent = if ctx.flag("fakeHit") { 0.0 } else { critical_cull.max(regular_cull) * inc_cull_percent };
    {
        let mut global = ctx.output.borrow_mut();
        global.set("CullPercent", max_cull_percent);
        global.set("CullMultiplier", 100.0 / (100.0 - max_cull_percent));
    }

    if max_cull_percent > 0.0
        && let Some(b) = &ctx.breakdown
    {
        let mut lines = Vec::new();
        if regular_override.unwrap_or(0.0) > 0.0 {
            lines.push(fmt("%d%% ^8(cull override)", &[regular_cull.into()]));
        } else {
            lines.push(fmt("%d%% ^8(cull against %s enemy)", &[regular_cull.into(), enemy_rarity.to_lowercase().into()]));
        }
        if critical_cull > 0.0 {
            if critical_override.unwrap_or(0.0) > 0.0 {
                lines.push(fmt("%d%% ^8(critical cull override)", &[critical_cull.into()]));
            } else {
                lines.push(fmt("%d ^8(critical cull against %s enemy)", &[critical_cull.into(), enemy_rarity.into()]));
            }
        }
        lines.push(fmt("x %.2f ^8(increased cull threshold)", &[inc_cull_percent.into()]));
        lines.push(fmt("= %.2f%%", &[max_cull_percent.into()]));
        b.borrow_mut().set_lines("CullingStrike", lines);
    }
}

/// `activeSkill.gainTable`: the share of each damage type gained as each other type.
fn build_gain_table(ctx: &Ctx) -> [[Option<f64>; 5]; 5] {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let sum = |names: Vec<String>| {
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        sml.sum(ModType::Base, cfg, &names).max(0.0)
    };
    let cold = dmg_index("Cold");
    let mut table = [[None; 5]; 5];
    for (from, damage_type) in DMG_TYPES.iter().enumerate() {
        for (to, to_type) in DMG_TYPES.iter().enumerate() {
            let mut global_names = vec![
                format!("DamageAs{to_type}"),
                format!("DamageGainAs{to_type}"),
                format!("{damage_type}DamageAs{to_type}"),
                format!("{damage_type}DamageGainAs{to_type}"),
            ];
            let mut skill_names = vec![format!("SkillDamageGainAs{to_type}"), format!("Skill{damage_type}DamageGainAs{to_type}")];
            if is_elemental(damage_type) {
                global_names.push(format!("ElementalDamageAs{to_type}"));
                global_names.push(format!("ElementalDamageGainAs{to_type}"));
            }
            if *damage_type != "Chaos" {
                global_names.push(format!("NonChaosDamageAs{to_type}"));
                global_names.push(format!("NonChaosDamageGainAs{to_type}"));
            }
            if is_elemental(damage_type) {
                skill_names.push(format!("SkillElementalDamageGainAs{to_type}"));
            }
            if *damage_type != "Chaos" {
                skill_names.push(format!("SkillNonChaosDamageGainAs{to_type}"));
            }
            let global_gain = sum(global_names);
            let skill_gain = sum(skill_names);
            let target = if sml.flag(cfg, &["DamageGainIsOnlyCold"]) && *to_type != "Cold" { cold } else { to };
            let entry = &mut table[from][target];
            *entry = Some(entry.unwrap_or(0.0) + (global_gain + skill_gain) / 100.0);
        }
    }
    table
}

/// The `<Type>MinBase`/`<Type>MaxBase` outputs: source damage plus added damage, and the
/// start of each `breakdown[damageType]`.
fn calc_base_damage(ctx: &Ctx, pass: &Pass) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&pass.cfg);
    for damage_type in DMG_TYPES {
        let min_name = format!("{damage_type}Min");
        let max_name = format!("{damage_type}Max");
        let base_multiplier = ctx
            .skill
            .active_effect
            .granted_effect_level
            .borrow()
            .as_ref()
            .and_then(|l| l.opt_num("baseMultiplier"))
            .or_else(|| ctx.skill.data_num("baseMultiplier"))
            .unwrap_or(1.0);
        let added_min = sml.sum(ModType::Base, cfg, &[&min_name]) + ctx.enemy_db.sum(ModType::Base, cfg, &[&format!("Self{min_name}")]);
        let added_max = sml.sum(ModType::Base, cfg, &[&max_name]) + ctx.enemy_db.sum(ModType::Base, cfg, &[&format!("Self{max_name}")]);
        let added_mult = mod_mult(sml, cfg, &[&format!("Added{damage_type}Damage"), "AddedDamage"]);
        let (source_min, source_max, bonus_min, bonus_max, from_weapon) = {
            let source = pass.source(ctx.skill).borrow();
            (
                source.num(&min_name),
                source.num(&max_name),
                source.num(&format!("{damage_type}BonusMin")),
                source.num(&format!("{damage_type}BonusMax")),
                source.flag("type"),
            )
        };
        let base_min = (source_min + bonus_min + added_min * added_mult) * base_multiplier;
        let base_max = (source_max + bonus_max + added_max * added_mult) * base_multiplier;
        {
            let mut out = pass.output.borrow_mut();
            out.set(format!("{min_name}Base"), base_min);
            out.set(format!("{max_name}Base"), base_max);
        }
        let Some(b) = &pass.breakdown else { continue };
        let mut entry = Table::new().with("damageTypes", Table::new());
        if base_min != 0.0 || base_max != 0.0 {
            entry.push("Base damage:");
            if source_min != 0.0 || source_max != 0.0 {
                let from = if from_weapon { "weapon" } else { "skill" };
                entry.push(fmt("%d to %d ^8(damage from %s)", &[source_min.into(), source_max.into(), from.into()]));
            }
            if added_min != 0.0 || added_max != 0.0 {
                entry.push(fmt("%d to %d ^8(added damage)", &[added_min.into(), added_max.into()]));
                if added_mult != 1.0 {
                    entry.push(fmt("x %.2f ^8(added damage multiplier)", &[added_mult.into()]));
                }
            }
            if base_multiplier != 1.0 {
                entry.push(fmt("x %.2f ^8(base damage multiplier)", &[base_multiplier.into()]));
            }
        }
        b.borrow_mut().set(damage_type, Value::table(entry));
    }
}

/// The `<Type>SummedMinBase`/`<Type>SummedMaxBase` outputs: unconverted base damage plus
/// damage converted and gained from the other types.
fn calc_summed_damage(ctx: &Ctx, pass: &Pass) {
    for (i, damage_type) in DMG_TYPES.iter().enumerate() {
        let conv_mult = ctx.conversion_table[i].mult;
        let (converted_min, converted_max) = calc_converted_damage(ctx, &pass.output, damage_type);
        let (gained_min, gained_max) = calc_gained_damage(ctx, &pass.output, damage_type);
        let mut out = pass.output.borrow_mut();
        let base_min = out.num(&format!("{damage_type}MinBase"));
        let base_max = out.num(&format!("{damage_type}MaxBase"));
        let summed_min = base_min * conv_mult + converted_min + gained_min;
        let summed_max = base_max * conv_mult + converted_max + gained_max;
        out.set(format!("{damage_type}SummedMinBase"), summed_min);
        out.set(format!("{damage_type}SummedMaxBase"), summed_max);
        if let Some(b) = &pass.breakdown {
            if base_min != 0.0 || base_max != 0.0 {
                if conv_mult != 1.0 {
                    let line =
                        fmt("x %g ^8(%g%% converted to other damage types)", &[conv_mult.into(), ((1.0 - conv_mult) * 100.0).into()]);
                    push_line(b, damage_type, line);
                }
            } else {
                push_line(b, damage_type, "Base damage:");
            }
            if converted_min != 0.0 || converted_max != 0.0 {
                let line = fmt(
                    "+ %d to %d ^8(damage converted from other damage types)",
                    &[round(converted_min).into(), round(converted_max).into()],
                );
                push_line(b, damage_type, line);
            }
            if gained_min != 0.0 || gained_max != 0.0 {
                let line =
                    fmt("+ %d to %d ^8(damage gained from other damage types)", &[round(gained_min).into(), round(gained_max).into()]);
                push_line(b, damage_type, line);
            }
            push_line(b, damage_type, fmt("= %.1f to %.1f", &[summed_min.into(), summed_max.into()]));
        }
        out.set(format!("{damage_type}StoredCombinedAvg"), 0.0);
    }
}

/// Elemental Equilibrium: the enemy's `HitBy<Element>Damage` conditions.
fn update_elemental_equilibrium(ctx: &Ctx, pass: &Pass) {
    if !ctx.skill_mod_list.flag(Some(&ctx.skill_cfg), &["ElementalEquilibrium"]) || ctx.env.config_input().flag("EEIgnoreHitDamage") {
        return;
    }
    let (fire, cold, lightning) = {
        let out = pass.output.borrow();
        (out.num("FireHitAverage"), out.num("ColdHitAverage"), out.num("LightningHitAverage"))
    };
    if fire + cold + lightning > 0.0 {
        ctx.enemy_db.set_condition("HitByFireDamage", fire > 0.0);
        ctx.enemy_db.set_condition("HitByColdDamage", cold > 0.0);
        ctx.enemy_db.set_condition("HitByLightningDamage", lightning > 0.0);
    }
}

/// The `Condition:<Type>HasDamage` and `Condition:<Type>IsHighestDamageType` mods, and
/// each type's portion of the total damage.
fn mark_damage_types(ctx: &Ctx, pass: &Pass, total_hit_avg: f64) {
    let sml = &ctx.skill_mod_list;
    let mut highest_type = "Physical";
    for damage_type in DMG_TYPES {
        let (hit_avg, highest_avg) = {
            let out = pass.output.borrow();
            (out.num(&format!("{damage_type}HitAverage")), out.num(&format!("{highest_type}HitAverage")))
        };
        if hit_avg > 0.0 {
            let portion = hit_avg / total_hit_avg * 100.0;
            sml.add_mod(Mod::flag(format!("Condition:{damage_type}HasDamage")).with_source("Config"));
            if hit_avg > highest_avg {
                highest_type = damage_type;
            }
            if let Some(b) = &pass.breakdown {
                push_line(b, damage_type, fmt("Portion of total damage: %d%%", &[portion.into()]));
            }
        }
    }
    if !sml.flag(None, &["IsHighestDamageTypeOVERRIDE"]) {
        sml.add_mod(Mod::flag(format!("Condition:{highest_type}IsHighestDamageType")).with_source("Config"));
    }
}
