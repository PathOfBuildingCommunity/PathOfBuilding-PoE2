//! Skill type stats, first part (`CalcOffence.lua`, `local isAttack = skillFlags.attack` to the
//! ice crystal life): minions, chains, projectiles, melee range, area, auras, reservation,
//! curses, marks, perfect timing, minion revival, warcries, hazards, links, remnants and ice
//! crystals. The rest is in `deployables`.

use pob_core::common::floor_to;
use pob_core::{Mod, ModFlag, ModTag, ModType, SkillType, TagType, Value};

use super::helpers::{calc_area_of_effect, calc_skill_cooldown, calc_skill_duration};
use super::{Ctx, deployables};
use crate::breakdown::{fmt, mod_breakdown};
use crate::calc_tools::{mod_mult, val};
use crate::model::{TableExt, TableRef};
use crate::mod_store::ModCfg;

pub(super) fn run(ctx: &mut Ctx) {
    ctx.is_attack = ctx.flag("attack");
    // `runSkillFunc("preSkillTypeFunc")`: no granted effect defines that hook.

    if ctx.flag("minion") {
        minion_stats(ctx);
    }
    if ctx.flag("chaining") {
        chain_stats(ctx);
    }
    if ctx.flag("projectile") {
        projectile_stats(ctx);
    }
    if ctx.flag("melee") {
        melee_stats(ctx);
    }
    let skill = ctx.skill;
    if ctx.flag("area") || skill.data_flag("radius") || (ctx.flag("mine") && skill.has_type(SkillType::Aura)) {
        calc_area_of_effect(ctx);
    }
    if skill.has_type(SkillType::Aura) {
        aura_stats(ctx);
    }
    if skill.has_type(SkillType::HasReservation) && !skill.has_type(SkillType::ReservationBecomesCost) {
        reservation_stats(ctx);
    }
    if skill.has_type(SkillType::AppliesCurse) {
        curse_stats(ctx);
    }
    if skill.has_type(SkillType::Mark) {
        set_mod_stat(ctx, "MarkEffectMod", &["MarkEffect"]);
    }
    if skill.has_type(SkillType::PerfectTiming) {
        perfect_timing(ctx);
    }
    if ctx.skill_mod_list.flag(Some(&ctx.skill_cfg), &["RevivingMinion"]) {
        minion_revival(ctx);
    }
    if skill.has_type(SkillType::Warcry) {
        warcry_effect(ctx);
    }
    if ctx.skill_mod_list.flag(Some(&ctx.skill_cfg), &["CanCreateHazards"]) {
        hazards(ctx);
    }
    if skill.has_type(SkillType::Link) {
        set_mod_stat(ctx, "LinkEffectMod", &["LinkEffect", "BuffEffect"]);
    }
    if skill.has_type(SkillType::GeneratesRemnants) {
        remnant_stats(ctx);
    }
    if skill.has_type(SkillType::IceCrystal) {
        ice_crystal_life(ctx);
    }
    deployables::run(ctx);
}

/// `output[stat] = calcLib.mod(skillModList, skillCfg, ...)` with its `breakdown.mod`.
fn set_mod_stat(ctx: &Ctx, stat: &str, names: &[&str]) -> f64 {
    let cfg = Some(&ctx.skill_cfg);
    let value = mod_mult(&ctx.skill_mod_list, cfg, names);
    ctx.output.borrow_mut().set(stat, value);
    if let Some(b) = &ctx.breakdown {
        b.borrow_mut().set(stat, mod_breakdown(&ctx.skill_mod_list, cfg, names));
    }
    value
}

fn minion_stats(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let limit = ctx.skill.minion().and_then(|m| m.minion_data()).and_then(|d| d.limit.as_deref());
    if let Some(limit) = limit {
        let value = ctx.env.mod_db.override_num(None, &[limit]).unwrap_or_else(|| val(sml, limit, cfg) + val(sml, "ActiveMinionLimit", cfg));
        ctx.output.borrow_mut().set("ActiveMinionLimit", value.floor());
    }
    let per_cast = val(sml, "MinionPerCastCount", cfg).floor();
    ctx.output.borrow_mut().set("SummonedMinionsPerCast", if per_cast == 0.0 { 1.0 } else { per_cast });
}

fn chain_stats(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let sum = |names: &[&str]| sml.sum(ModType::Base, cfg, names);
    if sml.flag(cfg, &["CannotChain"]) || sml.flag(cfg, &["NoAdditionalChains"]) {
        ctx.output.borrow_mut().set("ChainMaxString", "Cannot chain");
        return;
    }
    let max_names: &[&str] = if ctx.flag("projectile") { &["ChainCountMax"] } else { &["ChainCountMax", "BeamChainCountMax"] };
    let mut chain_max = (sum(max_names) + sum(&["ChainChance"]) / 100.0) * sml.more(cfg, max_names);
    let terrain_chain = sum(&["TerrainChainChance"]).min(100.0);
    if sml.flag(cfg, &["AdditionalProjectilesAddChainsInstead"]) {
        chain_max += (projectile_base(ctx) - 1.0) * sml.more(cfg, &["ProjectileCount"]);
    }
    let chain = chain_max.min(sum(&["ChainCount"]));
    let mut out = ctx.output.borrow_mut();
    out.set("ChainMax", chain_max);
    out.set("TerrainChain", terrain_chain);
    out.set("ChainMaxString", chain_max);
    out.set("Chain", chain);
    out.set("ChainRemaining", (chain_max - chain).max(0.0));
}

/// The base projectile count: `ProjectileCount` plus the chances of extra projectiles.
fn projectile_base(ctx: &Ctx) -> f64 {
    let sum = |name: &str| ctx.skill_mod_list.sum(ModType::Base, Some(&ctx.skill_cfg), &[name]);
    sum("ProjectileCount") + 2.0 * sum("TwoAdditionalProjectilesChance") / 100.0 + sum("SurpassingProjectileChance") / 100.0
}

fn projectile_stats(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let sum = |names: &[&str]| sml.sum(ModType::Base, cfg, names);
    let attack_projectile = ModFlag::Attack | ModFlag::Projectile;
    if sml.flag(None, &["PointBlank"]) {
        let ramp = distance_ramp(&[(10.0, 1.0), (35.0, 0.0), (120.0, -1.0)]);
        sml.add_mod(Mod::new("Damage", ModType::More, 30.0).with_source("Point Blank").with_flags(attack_projectile).with_tag(ramp));
    }
    if sml.flag(None, &["FarShot"]) {
        let ramp = distance_ramp(&[(10.0, -0.2), (25.0, 0.0), (70.0, 0.6)]);
        sml.add_mod(Mod::new("Damage", ModType::More, 100.0).with_source("Far Shot").with_flags(attack_projectile).with_tag(ramp));
    }
    let projectile_count = if sml.flag(cfg, &["NoAdditionalProjectiles"]) {
        1.0
    } else {
        projectile_base(ctx) * sml.more(cfg, &["ProjectileCount"])
    };
    ctx.output.borrow_mut().set("ProjectileCount", projectile_count);
    if sml.flag(cfg, &["AdditionalProjectilesAddBouncesInstead"]) {
        let bounces = (projectile_base(ctx) + sum(&["BounceCount"]) - 1.0) * sml.more(cfg, &["ProjectileCount"]);
        ctx.output.borrow_mut().set("BounceCount", bounces);
    }
    split_stats(ctx);
    fork_stats(ctx);
    pierce_stats(ctx);
    let speed_mod = mod_mult(sml, cfg, &["ProjectileSpeed"]);
    ctx.output.borrow_mut().set("ProjectileSpeedMod", speed_mod);
    if let Some(b) = &ctx.breakdown {
        b.borrow_mut().set("ProjectileSpeedMod", mod_breakdown(sml, cfg, &["ProjectileSpeed"]));
    }
    let two_additional = sum(&["TwoAdditionalProjectilesChance"]).min(100.0);
    ctx.output.borrow_mut().set("TwoAdditionalProjectiles", two_additional);
}

/// A `DistanceRamp` tag with `ramp = { { distance, multiplier }, ... }`.
fn distance_ramp(ramp: &[(f64, f64)]) -> ModTag {
    ModTag::new(TagType::DistanceRamp).with("ramp", Value::list(ramp.iter().map(|&(d, m)| Value::list([d, m]))))
}

fn split_stats(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let base_split = || sml.sum(ModType::Base, cfg, &["SplitCount"]) + ctx.enemy_db.sum(ModType::Base, cfg, &["SelfSplitCount"]);
    if sml.flag(cfg, &["CannotSplit"]) || ctx.skill.has_type(SkillType::ProjectileNumber) {
        if ctx.breakdown.is_some() && base_split() > 0.0 {
            ctx.output.borrow_mut().set("SplitCountString", "Cannot split");
        }
        return;
    }
    let mut split = base_split();
    if sml.flag(cfg, &["AdditionalProjectilesAddSplitsInstead"]) {
        split += (projectile_base(ctx) - 1.0) * sml.more(cfg, &["ProjectileCount"]);
    }
    if sml.flag(cfg, &["AdditionalChainsAddSplitsInstead"]) {
        split += sml.sum(ModType::Base, cfg, &["ChainCountMax"]);
    }
    let mut out = ctx.output.borrow_mut();
    out.set("SplitCount", split);
    out.set("SplitCountString", split);
}

fn fork_stats(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    if sml.flag(cfg, &["CannotFork"]) {
        ctx.output.borrow_mut().set("ForkCountString", "Cannot fork");
        return;
    }
    if !sml.flag(cfg, &["ForkOnce"]) {
        ctx.output.borrow_mut().set("ForkCountString", "0");
        return;
    }
    ctx.set_flag("forking", true);
    let cap = if sml.flag(cfg, &["ForkTwice"]) { 2.0 } else { 1.0 };
    let fork_max = sml.sum(ModType::Base, cfg, &["ForkCountMax"]).min(cap);
    let forked = fork_max.min(sml.sum(ModType::Base, cfg, &["ForkedCount"]));
    let mut out = ctx.output.borrow_mut();
    out.set("ForkCountMax", fork_max);
    out.set("ForkedCount", forked);
    out.set("ForkCountString", fork_max);
    out.set("ForkRemaining", (fork_max - forked).max(0.0));
}

fn pierce_stats(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    if sml.flag(cfg, &["CannotPierce"]) {
        let mut out = ctx.output.borrow_mut();
        out.set("PierceCount", 0.0);
        out.set("PierceCountString", "Cannot pierce");
        return;
    }
    let (pierce, pierce_string): (f64, Value) = if sml.flag(cfg, &["PierceAllTargets"]) || ctx.enemy_db.flag(None, &["AlwaysPierceSelf"]) {
        (100.0, "All targets".into())
    } else {
        let count = sml.sum(ModType::Base, cfg, &["PierceCount"]) + sml.sum(ModType::Base, cfg, &["PierceChance"]) / 100.0;
        (count, count.into())
    };
    if pierce > 0.0 {
        ctx.set_flag("piercing", true);
    }
    let pierced = pierce.min(sml.sum(ModType::Base, cfg, &["PiercedCount"]));
    let mut out = ctx.output.borrow_mut();
    out.set("PierceCount", pierce);
    out.set("PierceCountString", pierce_string);
    out.set("PiercedCount", pierced);
}

fn melee_stats(ctx: &Ctx) {
    let skill = ctx.skill;
    let mut range1 = None;
    let mut range2 = None;
    if ctx.flag("weapon1Attack") {
        let range = weapon_range(ctx, &ctx.actor.weapon_data1(), skill.weapon1_cfg.borrow().as_ref());
        ctx.actor.extra.borrow_mut().set("weaponRange1", range);
        range1 = Some(range);
    }
    if ctx.flag("weapon2Attack") {
        let range = weapon_range(ctx, &ctx.actor.weapon_data2(), skill.weapon2_cfg.borrow().as_ref());
        ctx.actor.extra.borrow_mut().set("weaponRange2", range);
        range2 = Some(range);
    }
    if !skill.has_type(SkillType::MeleeSingleTarget) {
        return;
    }
    let range = [range1, range2].into_iter().flatten().fold(100.0, f64::min);
    let weapon_range = range + 2.0;
    let strike_targets = 1.0 + ctx.skill_mod_list.sum(ModType::Base, Some(&ctx.skill_cfg), &["AdditionalStrikeTarget"]);
    {
        let mut out = ctx.output.borrow_mut();
        out.set("WeaponRange", weapon_range);
        out.set("WeaponRangeMetre", weapon_range / 10.0);
        out.set("StrikeTargets", strike_targets);
    }
    if let Some(b) = &ctx.breakdown {
        b.borrow_mut().set("WeaponRange", pob_core::Table::new().with("radius", weapon_range));
    }
}

/// `actor.weaponRangeN`: the weapon's range plus melee range mods, or the unarmed range.
fn weapon_range(ctx: &Ctx, weapon_data: &TableRef, weapon_cfg: Option<&ModCfg>) -> f64 {
    let sml = &ctx.skill_mod_list;
    let base = weapon_data.borrow().opt_num("range");
    match base {
        Some(range) => {
            range + sml.sum(ModType::Base, weapon_cfg, &["MeleeWeaponRange"])
                + 10.0 * sml.sum(ModType::Base, weapon_cfg, &["MeleeWeaponRangeMetre"])
        }
        None => {
            let cfg = Some(&ctx.skill_cfg);
            6.0 + sml.sum(ModType::Base, cfg, &["UnarmedRange"]) + 10.0 * sml.sum(ModType::Base, cfg, &["UnarmedRangeMetre"])
        }
    }
}

fn aura_stats(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let affects_self = !ctx.skill.data_flag("auraCannotAffectSelf");
    let effect_names: &[&str] = if affects_self { &["AuraEffect", "SkillAuraEffectOnSelf"] } else { &["AuraEffect"] };
    let value = mod_mult(sml, cfg, effect_names) * mod_mult(sml, cfg, &["Magnitude"]);
    ctx.output.borrow_mut().set("AuraEffectMod", value);
    if let Some(b) = &ctx.breakdown {
        let names: &[&str] = if affects_self { &["AuraEffect", "Magnitude", "SkillAuraEffectOnSelf"] } else { &["AuraEffect", "Magnitude"] };
        b.borrow_mut().set("AuraEffectMod", mod_breakdown(sml, cfg, names));
    }
}

fn reservation_stats(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    for pool in ["Spirit"] {
        let reserved = format!("{pool}Reserved");
        let efficiency = format!("{pool}ReservationEfficiency");
        let reserved_names = [reserved.as_str(), "Reserved"];
        let efficiency_names = [efficiency.as_str(), "ReservationEfficiency"];
        let mut reserved_mod = 0.0;
        if mod_mult(sml, cfg, &["ReservationMultiplier"]) > 0.0 && mod_mult(sml, cfg, &reserved_names) > 0.0 {
            reserved_mod = mod_mult(sml, cfg, &reserved_names) * floor_to(mod_mult(sml, cfg, &["ReservationMultiplier"]), 4)
                / mod_mult(sml, cfg, &efficiency_names).max(0.0);
        }
        let key = format!("{pool}ReservedMod");
        ctx.output.borrow_mut().set(key.as_str(), reserved_mod);
        let Some(b) = &ctx.breakdown else { continue };
        let all_names = [reserved.as_str(), "Reserved", "ReservationMultiplier"];
        let inc = sml.sum(ModType::Inc, cfg, &all_names);
        let more = sml.more(cfg, &all_names);
        if inc != 0.0 && more != 1.0 {
            let lines = vec![
                fmt("%.2f ^8(increased/reduced)", &[(1.0 + inc / 100.0).into()]),
                fmt("x %.2f ^8(more/less)", &[more.into()]),
                fmt("/ %.2f ^8(reservation efficiency)", &[mod_mult(sml, cfg, &efficiency_names).into()]),
                fmt("= %.2f", &[reserved_mod.into()]),
            ];
            b.borrow_mut().set_lines(key, lines);
        }
    }
}

fn curse_stats(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    set_mod_stat(ctx, "CurseEffectMod", &["CurseEffect"]);
    let activation_mod = mod_mult(sml, cfg, &["CurseActivation"]);
    let delay_mod = mod_mult(sml, cfg, &["CurseDelay"]);
    let delay_base = ctx.skill.data_num("curseDelay").unwrap_or(0.0) + sml.sum(ModType::Base, cfg, &["CurseDelayBase"]);
    let tick = pob_data::global().misc_num("ServerTickRate");
    let delay = (delay_base / activation_mod * delay_mod * tick).ceil() / tick;
    {
        let mut out = ctx.output.borrow_mut();
        out.set("CurseDelayBase", delay_base);
        out.set("CurseDelay", delay);
    }
    let Some(b) = &ctx.breakdown else { return };
    if delay == delay_base {
        return;
    }
    let mut lines = vec![fmt("%.2fs ^8(base)", &[delay_base.into()])];
    if delay_mod != 1.0 {
        lines.push(fmt("x %.4f ^8(delay modifier)", &[delay_mod.into()]));
    }
    if activation_mod != 1.0 {
        lines.push(fmt("/ %.4f ^8(activation modifier)", &[activation_mod.into()]));
    }
    lines.push("rounded up to nearest server tick".into());
    lines.push(fmt("= %.3fs", &[delay.into()]));
    b.borrow_mut().set_lines("CurseDelay", lines);
}

fn perfect_timing(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let timing_mod = mod_mult(sml, cfg, &["PerfectTiming"]);
    let base_timing = sml.sum(ModType::Base, cfg, &["PerfectTimingBase"]);
    let timing = base_timing * timing_mod;
    ctx.output.borrow_mut().set("PerfectTiming", timing);
    if let Some(b) = &ctx.breakdown {
        let lines = vec![
            fmt("%.3fs ^8(Base Timing)", &[base_timing.into()]),
            fmt("x %.2f ^8(effect modifiers)", &[timing_mod.into()]),
            "\n".into(),
            fmt("= %.3fs ^8(Perfect Timing Window)", &[timing.into()]),
        ];
        b.borrow_mut().set_lines("PerfectTiming", lines);
    }
}

fn minion_revival(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let speed_mod = mod_mult(sml, cfg, &["MinionRevivalSpeed"]);
    let base_time = sml.override_num(cfg, &["BaseReviveTime"]).unwrap_or_else(|| pob_data::global().misc_num("MinionRevivalTimeBase"));
    let revival = base_time * (1.0 / speed_mod);
    ctx.output.borrow_mut().set("MinionRevivalSpeed", revival);
    if let Some(b) = &ctx.breakdown {
        let lines = vec![
            fmt("%.3fs ^8(Base Revival Time)", &[base_time.into()]),
            fmt("x 1 / %.2f ^8(effect modifiers)", &[speed_mod.into()]),
            "\n".into(),
            fmt("= %.3fs ^8(Total Revival Time)", &[revival.into()]),
        ];
        b.borrow_mut().set_lines("MinionRevivalSpeed", lines);
    }
}

fn warcry_effect(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let cfg = &ctx.skill_cfg;
    let (full_duration, actual_cooldown) = {
        let skill_data = ctx.skill.skill_data.borrow();
        (calc_skill_duration(sml, cfg, &skill_data, ctx.env, &ctx.enemy_db), calc_skill_cooldown(sml, cfg, &skill_data).cooldown)
    };
    let max_hit = ctx.env.mod_db.flag(None, &["Condition:WarcryMaxHit"]);
    let uptime = if max_hit { 1.0 } else { (full_duration / actual_cooldown).min(1.0) };
    let unscaled_effect = mod_mult(sml, Some(cfg), &["WarcryEffect", "BuffEffect"]);
    let effect = unscaled_effect * uptime;
    ctx.output.borrow_mut().set("WarcryEffectMod", effect);
    let Some(b) = &ctx.breakdown else { return };
    let mut lines = vec![fmt("%.2f ^8(effect modifiers)", &[unscaled_effect.into()])];
    if max_hit || uptime != 1.0 {
        if max_hit {
            lines.push("* 100% uptime (WarcryMaxHit Override)".into());
        } else {
            lines.push(fmt("* %.2f%% ^8(uptime)", &[(uptime * 100.0).into()]));
        }
        lines.push(fmt("= %.1f%%", &[(effect * 100.0).into()]));
    }
    b.borrow_mut().set_lines("WarcryEffectMod", lines);
}

fn hazards(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let rearm_chance = sml.sum(ModType::Base, cfg, &["HazardRearmChance"]).min(100.0);
    ctx.output.borrow_mut().set("HazardRearmChance", rearm_chance);
    sml.add_mod(Mod::new("DPS", ModType::More, rearm_chance).with_source("Chance To Rearm"));
    if ctx.breakdown.is_some() {
        // With a breakdown the Lua overwrites the capped chance with the uncapped sum.
        let uncapped = sml.sum(ModType::Base, cfg, &["HazardRearmChance"]);
        ctx.output.borrow_mut().set("HazardRearmChance", uncapped);
    }
}

fn remnant_stats(ctx: &Ctx) {
    let effect_mod = set_mod_stat(ctx, "RemnantEffectMod", &["RemnantEffect"]);
    let gain = |stat, key, mult, base_line, total_line| remnant_gain(ctx, stat, key, effect_mod, mult, base_line, total_line);
    gain("LifeGainPerRemnant", "LifeGainPerRemnant", 1.0, "%d ^8(base life per remnant)", "= %d ^8(life per remnant)");
    gain("ManaGainPerRemnant", "ManaGainPerRemnant", 1.0, "%d ^8(base mana per remnant)", "= %d ^8(mana per remnant)");
    let doubled = if ctx.mod_db.flag(None, &["BreachFlameEffectDoubled"]) { 2.0 } else { 1.0 };
    gain("BreachFlameChaosGain", "ChaosGainPerFlame", doubled, "%d%% ^8(base chaos gain per flame)", "= %d%% ^8(damage gained as chaos per flame)");
    gain("BreachFlameLifeLeech", "BreachFlameLifeLeech", 1.0, "%d%% ^8(base life leech per flame)", "= %d%% ^8(life leech per flame)");
    gain("BreachFlameManaLeech", "BreachFlameManaLeech", 1.0, "%d%% ^8(base mana leech per flame)", "= %d%% ^8(mana leech per flame)");
}

/// A per-remnant (or per-flame) gain: the base scaled by the remnant effect and `mult`, floored.
/// The breakdown shows only the remnant effect modifier, even with the Breach flame doubling.
fn remnant_gain(ctx: &Ctx, stat: &str, key: &str, effect_mod: f64, mult: f64, base_line: &str, total_line: &str) {
    let base = ctx.skill_mod_list.sum(ModType::Base, Some(&ctx.skill_cfg), &[stat]);
    if base <= 0.0 {
        return;
    }
    let value = (base * effect_mod * mult).floor();
    ctx.output.borrow_mut().set(key, value);
    let Some(b) = &ctx.breakdown else { return };
    let lines = vec![
        fmt(base_line, &[base.into()]),
        fmt("x %.2f ^8(remnant effect modifier)", &[effect_mod.into()]),
        fmt(total_line, &[value.into()]),
    ];
    b.borrow_mut().set_lines(key, lines);
}

fn ice_crystal_life(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let life_mod = mod_mult(sml, cfg, &["IceCrystalLife"]);
    let base = sml.sum(ModType::Base, cfg, &["IceCrystalLifeBase"]);
    let life = base * life_mod;
    ctx.output.borrow_mut().set("IceCrystalLife", life);
    if let Some(b) = &ctx.breakdown {
        let lines = vec![
            fmt("%.f ^8(Base Crystal Life)", &[base.into()]),
            fmt("x %.2f ^8(effect modifiers)", &[life_mod.into()]),
            "\n".into(),
            fmt("= %.f ^8(Ice Crystal Life)", &[life.into()]),
        ];
        b.borrow_mut().set_lines("IceCrystalLife", lines);
    }
}
