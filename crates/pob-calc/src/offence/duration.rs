//! Skill durations, uptime and detonation time (`CalcOffence.lua`, "Skill duration" to
//! "Calculate costs").

use pob_core::{ModType, SkillType};

use super::Ctx;
use super::helpers::calc_buff_expiration_mult;
use crate::breakdown::{Chain, ChainLink, fmt, mod_breakdown, multi_chain};
use crate::calc_tools::{mod_mult, mods};

pub(super) fn run(ctx: &mut Ctx) {
    ctx.debuff_duration_mult = if ctx.env.mode_effective.get() { calc_buff_expiration_mult(&ctx.enemy_db, Some(&ctx.skill_cfg)) } else { 1.0 };
    let duration_mod = primary_duration(ctx);
    extra_duration(ctx, "Secondary", duration_mod);
    extra_duration(ctx, "Tertiary", duration_mod);
    fixed_duration(ctx, "auraDuration", "AuraDuration");
    fixed_duration(ctx, "reserveDuration", "ReserveDuration");
    soul_gain_prevention_duration(ctx);
    totem_duration(ctx);
    if !ctx.skill.has_type(SkillType::Vaal) {
        skill_uptime(ctx);
    }
    if ctx.skill.has_type(SkillType::DetonatesAfterTime) {
        detonation_time(ctx);
    }
}

/// The duration mod names with the skill's own (`Primary`, `Secondary`, ...) duration and,
/// when mine duration applies to the skill, `MineDuration`.
fn duration_mod_names<'a>(ctx: &Ctx, own: &'a str) -> Vec<&'a str> {
    let mut names = vec!["Duration", own, "DamagingAilmentDuration"];
    if ctx.skill.data_flag("mineDurationAppliesToSkill") {
        names.push("MineDuration");
    }
    names
}

/// `ceil(duration * ServerTickRate) / ServerTickRate`.
fn round_up_to_tick(duration: f64) -> f64 {
    let tick = pob_data::global().misc_num("ServerTickRate");
    (duration * tick).ceil() / tick
}

/// `output.DurationMod` and `output.Duration`; returns `output.DurationMod`.
fn primary_duration(ctx: &Ctx) -> f64 {
    let skill = ctx.skill;
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let names = duration_mod_names(ctx, "PrimaryDuration");
    let duration_mod = mod_mult(sml, cfg, &names).max(0.0);
    ctx.output.borrow_mut().set("DurationMod", duration_mod);
    if let Some(b) = &ctx.breakdown {
        let mut lines = mod_breakdown(sml, cfg, &names);
        if let Some(lines) = &mut lines
            && skill.data_flag("durationSecondary")
        {
            lines.insert(0, "Primary duration:".into());
        }
        b.borrow_mut().set("DurationMod", lines);
    }
    let duration_base = skill.data_num("duration").unwrap_or(0.0) + sml.sum(ModType::Base, cfg, &["Duration", "PrimaryDuration"]);
    if duration_base <= 0.0 {
        return duration_mod;
    }
    let minion_type = skill.minion().and_then(|m| m.minion.as_ref().map(|i| i.minion_type.clone()));
    if minion_type.is_some_and(|t| sml.flag(cfg, &[&format!("{t}PermanentDuration")])) {
        return duration_mod;
    }
    let mut duration = duration_base * duration_mod;
    if skill.data_flag("debuff") {
        duration *= ctx.debuff_duration_mult;
    }
    let duration = round_up_to_tick(duration);
    ctx.output.borrow_mut().set("Duration", duration);
    let Some(b) = &ctx.breakdown else { return duration_mod };
    if duration == duration_base {
        return duration_mod;
    }
    let mut lines = vec![fmt("%.2fs ^8(base)", &[duration_base.into()])];
    if duration_mod != 1.0 {
        lines.push(fmt("x %.4f ^8(duration modifier)", &[duration_mod.into()]));
    }
    if skill.data_flag("debuff") && ctx.debuff_duration_mult != 1.0 {
        lines.push(fmt("/ %.3f ^8(debuff expires slower/faster)", &[(1.0 / ctx.debuff_duration_mult).into()]));
    }
    lines.push("rounded up to nearest server tick".into());
    lines.push(fmt("= %.3fs", &[duration.into()]));
    b.borrow_mut().set_lines("Duration", lines);
    duration_mod
}

/// `output.DurationSecondary` / `output.DurationTertiary` (`ordinal` is `"Secondary"` or
/// `"Tertiary"`).
fn extra_duration(ctx: &Ctx, ordinal: &str, primary_mod: f64) {
    let skill = ctx.skill;
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let own_duration = format!("{ordinal}Duration");
    let duration_base = skill.data_num(&format!("duration{ordinal}")).unwrap_or(0.0) + sml.sum(ModType::Base, cfg, &["Duration", &own_duration]);
    if duration_base <= 0.0 {
        return;
    }
    let names = duration_mod_names(ctx, &own_duration);
    let duration_mod = mod_mult(sml, cfg, &names).max(0.0);
    let debuff = skill.data_flag(&format!("debuff{ordinal}"));
    let mut duration = duration_base * duration_mod;
    if debuff {
        duration *= ctx.debuff_duration_mult;
    }
    let duration = round_up_to_tick(duration);
    let key = format!("Duration{ordinal}");
    ctx.output.borrow_mut().set(key.as_str(), duration);
    let Some(b) = &ctx.breakdown else { return };
    if duration == duration_base {
        return;
    }
    let mut mod_lines = mod_breakdown(sml, cfg, &names);
    if let Some(lines) = &mut mod_lines {
        lines.insert(0, format!("{ordinal} duration:"));
    }
    b.borrow_mut().set(format!("{ordinal}DurationMod"), mod_lines);
    let mut lines = vec![fmt("%.2fs ^8(base)", &[duration_base.into()])];
    // The Lua tests the primary `output.DurationMod` here but prints this duration's modifier.
    if primary_mod != 1.0 {
        lines.push(fmt("x %.4f ^8(duration modifier)", &[duration_mod.into()]));
    }
    if debuff && ctx.debuff_duration_mult != 1.0 {
        lines.push(fmt("/ %.3f ^8(debuff expires slower/faster)", &[(1.0 / ctx.debuff_duration_mult).into()]));
    }
    lines.push("rounded up to nearest server tick".into());
    lines.push(fmt("= %.3fs", &[duration.into()]));
    b.borrow_mut().set_lines(key, lines);
}

/// A duration scaled only by `Duration` and `DamagingAilmentDuration` (`AuraDuration`,
/// `ReserveDuration`).
fn fixed_duration(ctx: &Ctx, data_key: &str, key: &str) {
    let duration_base = ctx.skill.data_num(data_key).unwrap_or(0.0);
    if duration_base <= 0.0 {
        return;
    }
    let duration_mod = mod_mult(&ctx.skill_mod_list, Some(&ctx.skill_cfg), &["Duration", "DamagingAilmentDuration"]).max(0.0);
    let duration = round_up_to_tick(duration_base * duration_mod);
    ctx.output.borrow_mut().set(key, duration);
    if let Some(b) = &ctx.breakdown
        && duration != duration_base
    {
        b.borrow_mut().set_lines(key, tick_rounded_lines(duration_base, duration_mod, duration));
    }
}

/// Base, modifier, rounding and total lines of a tick-rounded duration.
fn tick_rounded_lines(duration_base: f64, duration_mod: f64, duration: f64) -> Vec<String> {
    vec![
        fmt("%.2fs ^8(base)", &[duration_base.into()]),
        fmt("x %.4f ^8(duration modifier)", &[duration_mod.into()]),
        "rounded up to nearest server tick".into(),
        fmt("= %.3fs", &[duration.into()]),
    ]
}

fn soul_gain_prevention_duration(ctx: &Ctx) {
    let skill = ctx.skill;
    let duration_base = skill.data_num("soulPreventionDuration").unwrap_or(0.0);
    if duration_base <= 0.0 {
        return;
    }
    let scaling = if skill.data_flag("skillEffectAppliesToSoulGainPrevention") { "Duration" } else { "DamagingAilmentDuration" };
    let mut names = vec!["SoulGainPreventionDuration", scaling];
    if skill.data_flag("mineDurationAppliesToSkill") {
        names.push("MineDuration");
    }
    let duration_mod = mod_mult(&ctx.skill_mod_list, Some(&ctx.skill_cfg), &names).max(0.0);
    let tick = pob_data::global().misc_num("ServerTickRate");
    let duration = (duration_base * duration_mod * tick).ceil().max(1.0) / tick;
    ctx.output.borrow_mut().set("SoulGainPreventionDuration", duration);
    if let Some(b) = &ctx.breakdown
        && duration != duration_base
    {
        b.borrow_mut().set_lines("SoulGainPreventionDuration", tick_rounded_lines(duration_base, duration_mod, duration));
    }
}

fn totem_duration(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let duration_mod = mod_mult(sml, cfg, &["TotemDuration"]).max(0.0);
    let duration_base = sml.sum(ModType::Base, cfg, &["TotemDuration"]);
    let duration = round_up_to_tick(duration_base * duration_mod);
    {
        let mut out = ctx.output.borrow_mut();
        out.set("TotemDurationMod", duration_mod);
        out.set("TotemDuration", duration);
    }
    let Some(b) = &ctx.breakdown else { return };
    let mut lines = vec![fmt("%.2fs ^8(base)", &[duration_base.into()])];
    if duration_mod != 1.0 {
        lines.push(fmt("x %.4f ^8(duration modifier)", &[duration_mod.into()]));
    }
    lines.push("rounded up to nearest server tick".into());
    lines.push(fmt("= %.3fs", &[duration.into()]));
    let mut b = b.borrow_mut();
    b.set("TotemDurationMod", mod_breakdown(sml, cfg, &["TotemDuration"]));
    b.set_lines("TotemDuration", lines);
}

/// `output[durationType .. "Uptime"]` for each duration of a skill with a cooldown.
fn skill_uptime(ctx: &Ctx) {
    let cfg = Some(&ctx.skill_cfg);
    let cooldown = ctx.output.borrow().get("Cooldown").unwrap_or(0.0);
    // `reserveDuration` never matches the `ReserveDuration` output, so it has no uptime.
    for duration_type in ["Duration", "DurationSecondary", "DurationTertiary", "AuraDuration", "reserveDuration"] {
        let duration = ctx.output.borrow().get(duration_type).unwrap_or(0.0);
        if duration == 0.0 || cooldown == 0.0 {
            continue;
        }
        let no_recovery_in_duration = ctx.skill_mod_list.flag(cfg, &["NoCooldownRecoveryInDuration"]);
        let uptime = if no_recovery_in_duration { duration / (cooldown + duration) } else { duration / cooldown }.min(1.0);
        let key = format!("{duration_type}Uptime");
        ctx.output.borrow_mut().set(key.as_str(), uptime * 100.0);
        let Some(b) = &ctx.breakdown else { continue };
        let first = if no_recovery_in_duration {
            fmt("%.2fs / (%.2fs + %.2fs)", &[duration.into(), cooldown.into(), duration.into()])
        } else {
            fmt("%.2fs / %.2fs", &[duration.into(), cooldown.into()])
        };
        b.borrow_mut().set_lines(key, vec![first, fmt("= %d%%", &[(uptime * 100.0).into()])]);
    }
}

fn detonation_time(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let base = sml.sum(ModType::Base, cfg, &["DetonationTime"]);
    let (inc, more) = mods(sml, cfg, &["DetonationTime"]);
    let time = base * inc * more;
    ctx.output.borrow_mut().set("DetonationTime", time);
    let Some(b) = &ctx.breakdown else { return };
    let mut lines = Vec::new();
    multi_chain(
        &mut lines,
        &Chain {
            base: Some(ChainLink::new("%.2fs ^8(base)", base)),
            links: vec![
                ChainLink::new("%.2f ^8(increased/reduced detonation time)", inc),
                ChainLink::new("%.2f ^8(more/less detonation time)", more),
            ],
            total: Some(fmt("= %.2fs", &[time.into()])),
            ..Default::default()
        },
    );
    b.borrow_mut().set_lines("DetonationTime", lines);
}
