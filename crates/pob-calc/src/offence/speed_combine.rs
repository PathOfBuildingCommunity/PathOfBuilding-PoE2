//! After the "Calculate how often you hit" pass loop of `CalcOffence.lua`: the
//! repeat/trauma multipliers, the hand combine of hit chance and speed, hit time, the
//! quantity multiplier and the movement speed while using the skill.

use pob_core::{Mod, ModType, SkillType, Value};

use super::color::CUSTOM;
use super::{Combine, Ctx};
use crate::breakdown::fmt;
use crate::calc_tools::mod_mult;
use crate::model::TableExt;

pub(super) fn run(ctx: &mut Ctx, trauma_breakdown: Vec<String>) {
    misc_multipliers(ctx, trauma_breakdown);
    if ctx.is_attack {
        combine_hands(ctx);
    }
    hit_time_breakdowns(ctx);
    ctx.quantity_multiplier = quantity_multiplier(ctx);
    movement_while_using(ctx);
}

/// "Other Misc DPS multipliers", sustainable trauma and the Mantra of Flames buff count.
fn misc_multipliers(ctx: &Ctx, trauma_breakdown: Vec<String>) {
    let sml = &ctx.skill_mod_list;
    let skill_cfg = Some(&ctx.skill_cfg);
    if ctx.env.config_input().opt_str("repeatMode") == Some("FINAL") || sml.flag(None, &["OnlyFinalRepeat"]) {
        let repeats = ctx.output.borrow().get("Repeats").unwrap_or(1.0);
        sml.add_mod(Mod::new("DPS", ModType::More, -100.0 / repeats).with_source("Only Final Repeat"));
    }
    if sml.flag(None, &["TriggeredBySnipe"]) {
        ctx.set_flag("channelRelease", true);
    }
    if let Some(b) = &ctx.breakdown {
        b.borrow_mut().set_lines("SustainableTrauma", trauma_breakdown);
    }
    // `Flag` returns nil when unset, so without trauma the output is nil.
    let sustainable = if sml.flag(None, &["HasTrauma"]) {
        Value::Num(sml.sum(ModType::Base, skill_cfg, &["Multiplier:SustainableTraumaStacks"]))
    } else {
        Value::Nil
    };
    ctx.output.borrow_mut().set("SustainableTrauma", sustainable);
    // `cfg` is an undefined global (nil) here.
    for name in ["Multiplier:TraumaStacks", "Multiplier:VoltaxicWaitingStages"] {
        let stacks = sml.sum(ModType::Base, None, &[name]);
        ctx.mod_db.set_multiplier("BuffOnSelf", ctx.mod_db.multiplier("BuffOnSelf") + stacks);
    }
}

/// Combines hit chance and attack speed of both hands.
fn combine_hands(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    ctx.combine_stat("AccuracyHitChance", Combine::Average);
    ctx.combine_stat("HitChance", Combine::Average);
    ctx.combine_stat("AccuracyHitChanceUncapped", Combine::Average);
    ctx.combine_stat("Speed", Combine::HarmonicMean);
    ctx.combine_stat("HitSpeed", Combine::Or);
    ctx.combine_stat("HitTime", Combine::Or);
    ctx.combine_stat("TriggerTime", Combine::Or);
    let get = |key: &str| ctx.output.borrow().get(key);
    let set = |key: &str, value: Value| ctx.output.borrow_mut().set(key, value);
    let hand = |hand: &str| ctx.output.borrow().child(hand).unwrap_or_default();
    let speed = get("Speed").unwrap_or(0.0);
    let time = if speed == 0.0 { 0.0 } else { 1.0 / speed };
    set("Time", time.into());

    if time > 1.0 {
        ctx.mod_db.add_mod(Mod::flag("Condition:OneSecondAttackTime"));
    }
    let both = ctx.flag("bothWeaponAttack");
    if sml.flag(None, &["UseOffhandAttackSpeed"]) {
        let (off_speed, off_time) = {
            let off_hand = hand("OffHand");
            let off_hand = off_hand.borrow();
            (off_hand.value("Speed").clone(), off_hand.value("Time").clone())
        };
        set("Speed", off_speed);
        set("Time", off_time);
        if let Some(b) = &ctx.breakdown {
            let lines = vec!["Use Offhand Weapon Attack Speed:".to_string(), fmt("= %.2f", &[get("Speed").unwrap_or(0.0).into()])];
            b.borrow_mut().set_lines("Speed", lines);
        }
    } else if both && let Some(b) = &ctx.breakdown {
        let main_speed = hand("MainHand").borrow().num("Speed");
        let off_speed = hand("OffHand").borrow().num("Speed");
        let speed = get("Speed").unwrap_or(0.0);
        let speeds = [main_speed.into(), off_speed.into()];
        let lines = if ctx.skill.data_flag("combinesHitsWhenDualWielding") {
            vec![
                "Combined hit from both weapons:".to_string(),
                fmt("1 / (1 / %.2f + 1 / %.2f)", &speeds),
                fmt("= %.2f", &[speed.into()]),
            ]
        } else if ctx.skill.data_flag("doubleHitsWhenDualWielding") {
            vec![
                "Simultaneous hits from each weapon:".to_string(),
                fmt("2 / (1 / %.2f + 1 / %.2f)", &speeds),
                fmt("%.2f ^8(hits twice per attack)", &[speed.into()]),
                fmt("= %.2f", &[speed.into()]),
            ]
        } else {
            vec![
                "Alternating both weapons:".to_string(),
                fmt("2 / (1 / %.2f + 1 / %.2f)", &speeds),
                fmt("= %.2f", &[speed.into()]),
            ]
        };
        b.borrow_mut().set_lines("Speed", lines);
    }

    let skill = ctx.skill;
    if let Some(multiplier) = skill.data_num("channelTimeMultiplier") {
        let min_time = skill.data_num("minChannelTime").unwrap_or(0.0);
        let speed = get("Speed");
        let channel_time = skill.data_num("channelTimeOverride").map_or(speed.unwrap_or(0.0), |o| 1.0 / o);
        set("ChannelTime", (multiplier / channel_time).max(min_time).into());
        let channel_speed = ctx.output.borrow().value(if speed.is_some() { "Speed" } else { "Time" }).clone();
        set("ChannelSpeed", channel_speed);
    }

    if let Some(b) = &ctx.breakdown {
        if both {
            let main_hit_chance = hand("MainHand").borrow().num("HitChance");
            let off_hit_chance = hand("OffHand").borrow().num("HitChance");
            let lines = vec![
                "Both weapons:".to_string(),
                fmt("%.2f%% ^8(main hand)", &[main_hit_chance.into()]),
                fmt("%.2f%% ^8(off hand)", &[off_hit_chance.into()]),
                fmt("= %.2f%% ^8(average)", &[get("HitChance").unwrap_or(0.0).into()]),
            ];
            b.borrow_mut().set_lines("HitChance", lines);
        } else {
            let hand_key = if ctx.flag("weapon1Attack") { "MainHand" } else { "OffHand" };
            let hand_breakdown = b.borrow().child(hand_key);
            if let Some(hand_breakdown) = hand_breakdown {
                let (hit_chance, hand_speed) = {
                    let hand_breakdown = hand_breakdown.borrow();
                    let hit_chance = hand_breakdown.get("HitChance").or_else(|| hand_breakdown.get("AccuracyHitChance"));
                    (hit_chance.cloned().unwrap_or_default(), hand_breakdown.get("Speed").cloned().unwrap_or_default())
                };
                let mut b = b.borrow_mut();
                b.set("HitChance", hit_chance);
                if b.get("Speed").is_none() {
                    b.set("Speed", hand_speed);
                }
            }
        }
    }

    let triggered_on_death = skill.data_flag("triggeredOnDeath");
    if let Some(hit_time) = skill.data_num("hitTimeOverride").filter(|_| !triggered_on_death) {
        set("HitTime", hit_time.into());
        set("HitSpeed", (1.0 / hit_time).into());
    } else if let Some(time) = skill.data_num("timeOverride").filter(|_| !triggered_on_death) {
        set("Time", time.into());
    } else if let (Some(multiplier), Some(time), false) = (skill.data_num("hitTimeMultiplier"), get("Time"), triggered_on_death) {
        let mut hit_time = time * multiplier;
        if ctx.flag("channelRelease")
            && let Some(min_time) = skill.data_num("minChannelTime")
        {
            hit_time = hit_time.max(min_time);
        }
        let hit_speed = match get("Cooldown") {
            Some(cooldown) if skill.data_flag("triggered") => 1.0 / hit_time.max(cooldown),
            Some(cooldown) => 1.0 / (hit_time + cooldown),
            None => (1.0 / hit_time).min(pob_data::global().misc_num("ServerTickRate")),
        };
        set("HitTime", hit_time.into());
        set("HitSpeed", hit_speed.into());
    }
}

/// `breakdown.ChannelTime`, `breakdown.HitTime` and `breakdown.HitSpeed`.
fn hit_time_breakdowns(ctx: &Ctx) {
    let Some(b) = &ctx.breakdown else { return };
    let skill = ctx.skill;
    let get = |key: &str| ctx.output.borrow().get(key);
    let num = |key: &str| get(key).unwrap_or(0.0);
    let triggered_on_death = skill.data_flag("triggeredOnDeath");
    let has_time = get("Time").is_some();
    let action = if ctx.is_attack { "attack" } else { "cast" };
    if let Some(multiplier) = skill.data_num("channelTimeMultiplier")
        && has_time
        && !triggered_on_death
    {
        let mut lines = Vec::new();
        if let Some(min_time) = skill.data_num("minChannelTime") {
            lines.push(fmt("%.2fs ^8(minimum channel time)", &[min_time.into()]));
            lines.push(String::new());
        }
        lines.push(fmt(&format!("%.2f ^8({action} time per stage)"), &[(1.0 / num("ChannelSpeed")).into()]));
        lines.push(fmt("x %.2f ^8(channel time multiplier)", &[multiplier.into()]));
        lines.push(fmt("= %.2f", &[num("ChannelTime").into()]));
        b.borrow_mut().set_lines("ChannelTime", lines);
    }
    let hit_time = num("HitTime");
    let hit_speed = num("HitSpeed");
    if skill.data_flag("hitTimeOverride") && !triggered_on_death {
        let lines = vec![fmt("1 / %.2f ^8(hit time override)", &[hit_time.into()]), fmt("= %.2f", &[hit_speed.into()])];
        b.borrow_mut().set_lines("HitSpeed", lines);
        return;
    }
    let Some(multiplier) = skill.data_num("hitTimeMultiplier").filter(|_| has_time && !triggered_on_death) else { return };
    let mut lines = Vec::new();
    if multiplier.floor() != multiplier {
        lines.push(fmt(
            &format!("{CUSTOM}NOTE: First stage has a %.2fx channel time multiplier"),
            &[(multiplier - multiplier.floor()).into()],
        ));
    }
    lines.push(fmt(&format!("%.2f ^8({action} time)"), &[num("Time").into()]));
    lines.push(fmt("x %.2f ^8(channel time multiplier)", &[multiplier.into()]));
    lines.push(fmt("= %.2f", &[hit_time.into()]));
    b.borrow_mut().set_lines("HitTime", lines);

    let mut lines = Vec::new();
    match get("Cooldown") {
        Some(cooldown) if skill.data_flag("triggered") => {
            lines.push(fmt("1 / min(%.2f, %.2f) ^8min(hit time, cooldown)", &[hit_time.into(), cooldown.into()]))
        }
        Some(cooldown) => lines.push(fmt("1 / (%.2f + %.2f) ^8(hit time + cooldown)", &[hit_time.into(), cooldown.into()])),
        None => lines.push(fmt("1 / %.2f ^8(hit time)", &[hit_time.into()])),
    }
    lines.push(fmt("= %.2f", &[hit_speed.into()]));
    b.borrow_mut().set_lines("HitSpeed", lines);
}

fn quantity_multiplier(ctx: &Ctx) -> f64 {
    let quantity = ctx.skill_mod_list.sum(ModType::Base, Some(&ctx.skill_cfg), &["QuantityMultiplier"]).max(1.0);
    if quantity > 1.0 {
        ctx.output.borrow_mut().set("QuantityMultiplier", quantity);
    }
    quantity
}

fn movement_while_using(ctx: &Ctx) {
    if !ctx.skill.has_type(SkillType::UsableWhileMoving) {
        return;
    }
    let sml = &ctx.skill_mod_list;
    let skill_cfg = Some(&ctx.skill_cfg);
    let inc = sml.sum(ModType::Inc, skill_cfg, &["MovementSpeedPenalty"]);
    let more = sml.more(skill_cfg, &["MovementSpeedPenalty"]);
    let penalty_mod = sml.override_num(skill_cfg, &["MovementSpeedPenalty"]).unwrap_or((1.0 + inc / 100.0) * more).max(0.0);
    let base = mod_mult(sml, skill_cfg, &["SkillMovementSpeed"]);
    let total = (1.0 - base) * penalty_mod;
    let percent = (1.0 - total) * 100.0;
    {
        let mut out = ctx.output.borrow_mut();
        let movement_speed_mod = out.num("MovementSpeedMod");
        out.set("MovementSpeedWhileUsingSkill", (1.0 - total) * movement_speed_mod);
        out.set("MovementSpeedWhileUsingSkillPercent", percent);
    }
    let Some(b) = &ctx.breakdown else { return };
    let lines = vec![
        "Minimum Movement Speed while using this skill".to_string(),
        "^8(This is the lowest movement speed you will reach while using this skill,".to_string(),
        "^8subject to acceleration and deceleration)".to_string(),
        String::new(),
        fmt("%d%% ^8(movement speed penalty from using skill)", &[(100.0 - base * 100.0).into()]),
        fmt("x %.2f) ^8(increased/reduced penalty)", &[(1.0 + inc / 100.0).into()]),
        fmt("x %.2f) ^8(more/less penalty)", &[more.into()]),
        fmt("= %.1f%% ^8(movement speed penalty)", &[(100.0 - percent).into()]),
        String::new(),
        fmt("100%% - %.1f%% ^8(100 - movement speed penalty)", &[(100.0 - percent).into()]),
        fmt("= %.1f%% ^8(movement speed while casting)", &[percent.into()]),
    ];
    b.borrow_mut().set_lines("MovementSpeedWhileUsingSkill", lines);
}
