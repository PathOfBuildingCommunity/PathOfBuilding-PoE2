//! The "Calculate how often you hit" pass loop of `CalcOffence.lua` (accuracy, attack and
//! cast speed, crossbow reloads, hit time), followed by the hand combine of those stats,
//! the quantity multiplier and the movement speed while using the skill.

use pob_core::common::round_to;
use pob_core::{Mod, ModType, SkillType, Value};

use super::{Ctx, Pass, accuracy, speed_combine, trauma};
use crate::breakdown::{Chain, ChainLink, fmt, multi_chain};
use crate::calc_tools::mod_mult;
use crate::mod_store::ModCfg;
use crate::model::TableExt;

pub(super) fn run(ctx: &mut Ctx) {
    let mut stored_accuracy = None;
    let mut stored_trauma_breakdown = Vec::new();
    for pass in ctx.passes.clone().iter() {
        average_burst_hits(ctx, pass);
        accuracy::run_pass(ctx, pass, &mut stored_accuracy);
        pass_speed(ctx, pass, &mut stored_trauma_breakdown);
        pass_hit_time(ctx, pass);
    }
    speed_combine::run(ctx, stored_trauma_breakdown);
}

fn average_burst_hits(ctx: &Ctx, pass: &Pass) {
    let burst_hits = ctx.skill.data_num("averageBurstHits");
    let mut out = pass.output.borrow_mut();
    if let Some(hits) = burst_hits {
        out.set("AverageBurstHits", hits);
    } else if let Some(repeats) = out.get("Repeats").filter(|r| *r > 1.0) {
        out.set("AverageBurstHits", repeats);
    }
}

/// Attack/cast speed of a pass.
fn pass_speed(ctx: &Ctx, pass: &Pass, trauma_breakdown: &mut Vec<String>) {
    let skill = ctx.skill;
    let cast_time = skill.granted_effect().cast_time;
    let triggered = skill.data_flag("triggered");
    let set_time = |time: f64, speed: f64| {
        let mut out = pass.output.borrow_mut();
        out.set("Time", time);
        out.set("Speed", speed);
    };
    if cast_time == Some(0.0) && !skill.data_flag("castTimeOverride") && !triggered {
        set_time(0.0, 0.0);
    } else if let Some(time) = skill.data_num("timeOverride") {
        set_time(time, 1.0 / time);
    } else if skill.data_flag("fixedCastTime") {
        let time = cast_time.unwrap_or(f64::NAN);
        set_time(time, 1.0 / time);
    } else if let Some(trigger_time) = skill.data_num("triggerTime").filter(|_| triggered) {
        let sml = &ctx.skill_mod_list;
        let cfg = Some(&pass.cfg);
        let linked = sml.sum(ModType::Base, cfg, &["ActiveSkillsLinkedToTrigger"]);
        let mut time = trigger_time / (1.0 + sml.sum(ModType::Inc, cfg, &["CooldownRecovery"]) / 100.0);
        if linked > 0.0 {
            time *= linked;
        }
        set_time(time, 1.0 / time);
        pass.output.borrow_mut().set("TriggerTime", time);
    } else if let Some(rate) = skill.data_num("triggerRate").filter(|_| triggered) {
        set_time(1.0 / rate, rate);
        pass.output.borrow_mut().set("TriggerTime", 1.0 / rate);
        skill.set_data("showAverage", false);
    } else {
        calculated_speed(ctx, pass, trauma_breakdown);
    }
}

/// The speed of a skill without a fixed or triggered rate: base time, speed modifiers,
/// action speed, cooldown, server tick cap and crossbow reloads.
fn calculated_speed(ctx: &Ctx, pass: &Pass, trauma_breakdown: &mut Vec<String>) {
    let skill = ctx.skill;
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&pass.cfg);
    let skill_cfg = Some(&ctx.skill_cfg);
    let out = &pass.output;
    let set = |key: &str, value: f64| out.borrow_mut().set(key, value);
    let server_tick_rate = pob_data::global().misc_num("ServerTickRate");

    let base_time = base_time(ctx, pass);
    let more = sml.more(cfg, &["Speed"]);
    let repeats = ctx.output.borrow().get("Repeats").unwrap_or(1.0);
    set("Repeats", repeats);

    if sml.flag(None, &["HasTrauma"]) {
        trauma::sustainable_trauma(ctx, pass, base_time, more, repeats, trauma_breakdown);
    }
    if sml.sum(ModType::Base, skill_cfg, &["Multiplier:TraumaStacks"]) == 0.0 {
        let stacks = sml.sum(ModType::Base, skill_cfg, &["Multiplier:SustainableTraumaStacks"]);
        sml.add_mod(Mod::new("Multiplier:TraumaStacks", ModType::Base, stacks).with_source("Maximum Sustainable Trauma Stacks"));
    }
    let inc = sml.sum(ModType::Inc, cfg, &["Speed"]);

    let mut speed = if ctx.flag("warcry") {
        1.0 / out.borrow().num("WarcryCastTime")
    } else {
        let extra_time = sml.sum(ModType::Base, cfg, &["TotalAttackTime"]) + sml.sum(ModType::Base, cfg, &["TotalCastTime"]);
        1.0 / (base_time / round_to((1.0 + inc / 100.0) * more, 2) + extra_time)
    };
    set("Speed", speed);
    set("CastRate", speed);
    if ctx.flag("selfCast") {
        speed *= ctx.output.borrow().num("ActionSpeedMod");
        set("Speed", speed);
        set("CastRate", speed);
    }
    if let Some(multiplier) = skill.data_num("channelTimeMultiplier") {
        let min_time = skill.data_num("minChannelTime").unwrap_or(0.0);
        let channel_time = skill.data_num("channelTimeOverride").map_or(speed, |o| 1.0 / o);
        set("ChannelTime", (multiplier / channel_time).max(min_time));
        set("ChannelSpeed", speed);
    }
    if ctx.flag("totem") {
        let totem_action_speed = 1.0 + ctx.mod_db.sum(ModType::Inc, None, &["TotemActionSpeed"]) / 100.0;
        set("TotemActionSpeed", totem_action_speed);
        speed *= totem_action_speed;
        set("Speed", speed);
        set("CastRate", speed);
    }
    let global_cooldown = ctx.output.borrow().get("Cooldown");
    if let Some(cooldown) = global_cooldown {
        set("Cooldown", cooldown);
        if !sml.flag(skill_cfg, &["CooldownDoesNotLimitSkillSpeed"]) {
            speed = speed.min(1.0 / cooldown * repeats);
            set("Speed", speed);
        }
    }
    let has_cooldown = out.borrow().get("Cooldown").is_some();
    if has_cooldown && ctx.flag("selfCast") || skill.data_flag("maxHitRatePerEnemy") || skill.data_flag("hitTimeOverride") {
        ctx.set_flag("notAverage", true);
        ctx.set_flag("showAverage", false);
        skill.set_data("showAverage", false);
    }
    if !skill.has_type(SkillType::Channel) {
        speed = speed.min(server_tick_rate * repeats);
        set("Speed", speed);
    }
    if let Some(reload_time) = skill.data_num("reloadTime").filter(|t| *t > 0.0) {
        speed = crossbow_speed(ctx, pass, speed, reload_time);
    }
    set("Time", if speed == 0.0 { 0.0 } else { 1.0 / speed });

    let Some(b) = &pass.breakdown else { return };
    let lines = speed_breakdown(ctx, pass, base_time, inc, more);
    b.borrow_mut().set_lines("Speed", lines);
    let attack_time_mod = mod_mult(sml, skill_cfg, &["SkillAttackTime"]);
    if attack_time_mod > 0.0 {
        let time = out.borrow().num("Time");
        let mut lines = Vec::new();
        multi_chain(
            &mut lines,
            &Chain {
                base: Some(ChainLink::new("%.2f ^8(base)", 1.0 / (speed * attack_time_mod))),
                links: vec![ChainLink::new("%.2f ^8(total modifier)", attack_time_mod)],
                total: Some(fmt("= %.2f ^8seconds per attack", &[time.into()])),
                ..Default::default()
            },
        );
        b.borrow_mut().set_lines("Time", lines);
    }
}

/// `baseTime`: seconds per use before speed modifiers. Writes the attack speed
/// multiplier into the pass source.
fn base_time(ctx: &Ctx, pass: &Pass) -> f64 {
    let skill = ctx.skill;
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&pass.cfg);
    let cast_time = skill.granted_effect().cast_time;
    let added_time = || sml.sum(ModType::Base, cfg, &["Speed"]);
    if !ctx.is_attack {
        let time = skill.data_num("castTimeOverride").or(cast_time).unwrap_or(1.0);
        return time + added_time();
    }
    let source = pass.source(skill);
    let attack_speed_multiplier = skill.data_num("attackSpeedMultiplier");
    let attack_rate = source.borrow().opt_num("AttackRate");
    if let (Some(multiplier), Some(rate)) = (attack_speed_multiplier, attack_rate) {
        source.borrow_mut().set("AttackRate", rate * (1.0 + multiplier / 100.0));
    }
    if skill.data_flag("castTimeOverridesAttackTime") {
        let attack_speed_inc = source.borrow().num("AttackSpeedInc");
        return cast_time.unwrap_or(f64::NAN) / (1.0 + attack_speed_inc / 100.0);
    }
    let attack_rate = source.borrow().opt_num("AttackRate").unwrap_or(1.0);
    let attack_time_mod = mod_mult(sml, Some(&ctx.skill_cfg), &["SkillAttackTime"]);
    if attack_time_mod > 0.0 {
        (1.0 / attack_rate + added_time()) * attack_time_mod
    } else {
        1.0 / attack_rate + added_time()
    }
}

/// Crossbow skills that reload: the attack rate including reload time. Returns the new speed.
fn crossbow_speed(ctx: &Ctx, pass: &Pass, firing_rate: f64, reload_time: f64) -> f64 {
    let skill = ctx.skill;
    let sml = &ctx.skill_mod_list;
    let skill_cfg = Some(&ctx.skill_cfg);
    let out = &pass.output;
    let set = |key: &str, value: f64| out.borrow_mut().set(key, value);
    let bolt_count = skill.data_num("boltCount");
    {
        let mut out = out.borrow_mut();
        out.set("FiringRate", firing_rate);
        out.set("BoltCount", bolt_count.map_or(Value::Nil, Value::Num));
        out.set("EffectiveBoltCount", bolt_count.map_or(Value::Nil, Value::Num));
    }
    let no_consume_chance = sml.sum(ModType::Base, skill_cfg, &["ChanceToNotConsumeAmmo"]);
    set("ChanceToNotConsumeAmmo", no_consume_chance);
    let instant_reload_chance = sml.sum(ModType::Base, skill_cfg, &["InstantReloadChance"]).min(100.0);
    set("ChanceToReloadInstantly", instant_reload_chance);
    let bolt_count = bolt_count.unwrap_or(f64::NAN);
    let mut effective_bolt_count = bolt_count;
    if no_consume_chance > 0.0 {
        effective_bolt_count = if no_consume_chance < 100.0 { bolt_count / (1.0 - no_consume_chance / 100.0) } else { f64::INFINITY };
        set("EffectiveBoltCount", effective_bolt_count);
    }
    let never_consumes = no_consume_chance >= 100.0;
    let total_firing_time = 1.0 / firing_rate * if never_consumes { 0.0 } else { effective_bolt_count };
    let effective_reload_time = reload_time * (1.0 - instant_reload_chance / 100.0);
    let cycle_time = total_firing_time + effective_reload_time;
    let speed = if never_consumes { firing_rate } else { 1.0 / (cycle_time / effective_bolt_count) };
    set("TotalFiringTime", total_firing_time);
    set("ReloadRate", 1.0 / reload_time);
    set("ReloadTime", reload_time);
    set("EffectiveReloadTime", effective_reload_time);
    set("Speed", speed);

    // Average bolts reloaded over the window, for the Fresh Clip support damage bonus;
    // assumes none are reloaded when none are consumed.
    let config_cfg = ModCfg::source("Config");
    let bolts_reloaded = |name: &str, seconds: f64| {
        sml.override_num(Some(&config_cfg), &[name])
            .unwrap_or(if no_consume_chance > 100.0 { 0.0 } else { bolt_count * seconds / cycle_time })
    };
    let past_six = bolts_reloaded("Multiplier:BoltsReloadedPastSixSeconds", 6.0);
    let past_eight = bolts_reloaded("Multiplier:BoltsReloadedPastEightSeconds", 8.0);
    let source = &skill.granted_effect().name;
    if past_six > 0.0 {
        sml.replace_mod(Mod::new("Multiplier:BoltsReloadedPastSixSeconds", ModType::Base, past_six).with_source(source));
    }
    if past_eight > 0.0 {
        sml.replace_mod(Mod::new("Multiplier:BoltsReloadedPastEightSeconds", ModType::Base, past_eight).with_source(source));
    }
    speed
}

/// `breakdown.Speed`, plus the crossbow entries of the global breakdown.
fn speed_breakdown(ctx: &Ctx, pass: &Pass, base_time: f64, inc: f64, more: f64) -> Vec<String> {
    let get = |key: &str| pass.output.borrow().get(key);
    let num = |key: &str| get(key).unwrap_or(0.0);
    let action_speed = ctx
        .flag("totem")
        .then(|| get("TotemActionSpeed"))
        .flatten()
        .or_else(|| ctx.flag("selfCast").then(|| ctx.output.borrow().get("ActionSpeedMod")).flatten())
        .unwrap_or(1.0);
    let speed_chain = |total: String| Chain {
        base: Some(ChainLink::new("%.2f ^8(base)", 1.0 / base_time)),
        links: vec![
            ChainLink::new("%.2f ^8(increased/reduced)", 1.0 + inc / 100.0),
            ChainLink::new("%.2f ^8(more/less)", more),
            ChainLink::new("%.2f ^8(action speed modifier)", action_speed),
        ],
        total: Some(total),
        ..Default::default()
    };
    let cast_rate = num("CastRate");
    let speed = num("Speed");
    let mut lines = Vec::new();
    multi_chain(&mut lines, &speed_chain(fmt("= %.2f ^8casts per second", &[cast_rate.into()])));

    let source_reload_time = pass.source(ctx.skill).borrow().opt_num("ReloadTime");
    if let (Some(_), Some(base_reload_time), Some(gb)) = (get("ReloadTime"), source_reload_time, &ctx.breakdown) {
        let firing_rate = num("FiringRate");
        let effective_bolt_count = num("EffectiveBoltCount");
        let total_firing_time = num("TotalFiringTime");
        let reload_rate = num("ReloadRate");
        let reload_time = num("ReloadTime");
        let effective_reload_time = num("EffectiveReloadTime");
        let mut firing_lines = Vec::new();
        multi_chain(&mut firing_lines, &speed_chain(fmt("= %.2f ^8bolts per second", &[firing_rate.into()])));
        gb.borrow_mut().set_lines("FiringRate", firing_lines);

        gb.borrow_mut().set_lines(
            "TotalFiringTime",
            vec![
                fmt("  1.00s / %.2f ^8(firing rate)", &[firing_rate.into()]),
                fmt("= %.2fs ^8(time per bolt)", &[(1.0 / firing_rate).into()]),
                "\n".to_string(),
                fmt("  %.2fs ^8(time per bolt)", &[(1.0 / firing_rate).into()]),
                fmt("x %.2f ^8(eff. bolt count)", &[effective_bolt_count.into()]),
                fmt("= %.2fs ^8(total firing time)", &[total_firing_time.into()]),
            ],
        );

        let sml = &ctx.skill_mod_list;
        let inc_reload_speed = sml.sum(ModType::Inc, Some(&ctx.skill_cfg), &["ReloadSpeed"]);
        let more_reload_speed = sml.more(Some(&ctx.skill_cfg), &["ReloadSpeed"]);
        gb.borrow_mut().set_lines(
            "ReloadTime",
            vec![
                fmt("  1.00s / %.2f ^8(base reload time)", &[base_reload_time.into()]),
                fmt("= %.2f ^8(base reload rate)", &[(1.0 / base_reload_time).into()]),
                "\n".to_string(),
                "^8Note: modifiers to attack speed also affect reload speed".to_string(),
                fmt("x %.2f ^8(increased/reduced)", &[(1.0 + inc_reload_speed / 100.0 + inc / 100.0).into()]),
                fmt("x %.2f ^8(more/less)", &[(more_reload_speed * more).into()]),
                fmt("= %.2f ^8(reload rate)", &[reload_rate.into()]),
                "\n".to_string(),
                fmt("   1.00s / %.2f ^8(reload rate)", &[reload_rate.into()]),
                fmt("= %.2fs ^8(reload time)", &[reload_time.into()]),
            ],
        );

        let attack_time = total_firing_time + effective_reload_time;
        lines = vec![
            fmt("  %.2fs ^8(total firing time)", &[total_firing_time.into()]),
            fmt("+ %.2fs ^8(eff. reload time)", &[effective_reload_time.into()]),
            fmt("= %.2fs ^8(total attack time)", &[attack_time.into()]),
            "\n".to_string(),
            fmt("  %.2fs ^8(total attack time)", &[attack_time.into()]),
            fmt("/ %.2f ^8(eff. bolt count)", &[effective_bolt_count.into()]),
            fmt("= %.2fs ^8(eff. attack time)", &[(1.0 / speed).into()]),
            "\n".to_string(),
            fmt(" 1 / %.2fs ^8(eff. attack time)", &[(1.0 / speed).into()]),
            fmt("= %.2f ^8(eff. attack rate)", &[speed.into()]),
        ];
    }

    let cooldown = get("Cooldown");
    if let Some(cooldown) = cooldown
        && 1.0 / cooldown < cast_rate
        && !ctx.skill_mod_list.flag(Some(&ctx.skill_cfg), &["CooldownDoesNotLimitSkillSpeed"])
    {
        let repeats = num("Repeats");
        lines.push("\n".to_string());
        lines.push(fmt("1 / %.2f ^8(skill cooldown)", &[cooldown.into()]));
        if repeats > 1.0 {
            lines.push(fmt("x %d ^8(repeat count)", &[repeats.into()]));
        }
        lines.push(fmt("= %.2f ^8(casts per second)", &[(repeats / cooldown).into()]));
        lines.push("\n".to_string());
        lines.push(fmt("= %.2f ^8(lower of cast rates)", &[speed.into()]));
    }
    lines
}

/// Hit time and hit rate of a pass, for skills that hit on their own schedule.
fn pass_hit_time(ctx: &Ctx, pass: &Pass) {
    let skill = ctx.skill;
    let out = &pass.output;
    let triggered_on_death = skill.data_flag("triggeredOnDeath");
    let max_hit_rate = skill.data_num("maxHitRatePerEnemy");
    let hit_time_override = skill.data_num("hitTimeOverride");
    if hit_time_override.is_some() && !triggered_on_death || max_hit_rate.is_some() {
        let mut hit_time = hit_time_override;
        if let Some(max) = max_hit_rate
            && hit_time.is_none_or(|t| t < max)
        {
            hit_time = Some(max);
            skill.set_data("hitTimeOverride", max);
        }
        let hit_time = hit_time.unwrap_or(f64::NAN);
        let hit_speed = 1.0 / hit_time;
        {
            let mut out = out.borrow_mut();
            out.set("HitTime", hit_time);
            out.set("HitSpeed", hit_speed);
        }
        if ctx.flag("brand") && !ctx.skill_mod_list.flag(None, &["UnlimitedBrandDuration"]) {
            let duration = out.borrow().num("Duration");
            out.borrow_mut().set("BrandTicks", (duration * hit_speed).floor());
        }
        return;
    }
    let time = out.borrow().get("Time");
    let (Some(multiplier), Some(time), false) = (skill.data_num("hitTimeMultiplier"), time, triggered_on_death) else { return };
    let channel_release = ctx.flag("channelRelease");
    let mut hit_time = time * multiplier;
    if channel_release && let Some(min_time) = skill.data_num("minChannelTime") {
        hit_time = hit_time.max(min_time);
    }
    let mut out = out.borrow_mut();
    let hit_speed = match out.get("Cooldown") {
        Some(cooldown) if skill.data_flag("triggered") => 1.0 / hit_time.max(cooldown),
        Some(cooldown) if !channel_release => 1.0 / (hit_time + cooldown),
        _ => 1.0 / hit_time,
    };
    out.set("HitTime", hit_time);
    out.set("HitSpeed", hit_speed);
}
