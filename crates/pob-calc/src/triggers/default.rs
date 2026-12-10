//! `defaultTriggerHandler`: triggers based on how often another skill is used or hits.

use pob_core::{ModType, SkillType, Value};

use super::source::{SourceCond, get_source_data, is_hit_source, is_use_source};
use super::{add_trigger_skill_mods, assume_self_cast, same_src_instance, skill_cooldown};
use crate::breakdown::fmt;
use crate::calc_tools::mod_mult;
use crate::calcs::{CachedSkillData, cache_skill_uuid};
use crate::model::{ActorRef, Env, SkillRef, TableExt};
use crate::offence::push_line;

/// Picks the best source: whether `cached_data` beats the current best `source_data`.
pub(super) type Comparer = fn(&CachedSkillData, Option<&CachedSkillData>) -> bool;

/// Share of the triggers that use the selected effect, and its breakdown label.
pub(super) type RateMult = fn(&Env, &ActorRef) -> Option<(f64, String)>;

/// `TriggerConfig`.
#[derive(Default)]
pub(super) struct TriggerConfig {
    /// Defaults to the fastest source.
    pub comparer: Option<Comparer>,
    /// Which of the player's hits can trigger.
    pub source_cond: Option<SourceCond>,
    /// Triggers when the source is used, so its hit and Critical Hit chance don't matter.
    pub trigger_on_use: bool,
    /// On kill triggers, shown in the breakdown.
    pub assuming_every_hit_kills: bool,
    /// Triggered skill keeps hitting for its duration, overlapping with earlier triggers.
    pub trigger_overlaps_duration: bool,
    pub rate_mult: Option<RateMult>,
    /// Only skills supported by the gem that grants the triggered skill can trigger it.
    pub from_support: bool,
    /// Skills that are themselves triggered can trigger it.
    pub allow_triggered: bool,
    /// Chance to trigger comes from TriggerChance modifiers, such as ones that need an Ignited enemy.
    pub chance_from_mods: bool,
}

/// `defaultTriggerHandler(env, actor, config)`.
pub(super) fn default_trigger_handler(env: &Env, actor: &ActorRef, config: &TriggerConfig) {
    let Some(skill) = actor.main_skill() else { return };
    let output = actor.output();
    let breakdown = actor.breakdown();
    let skill_mod_list = skill.skill_mod_list();
    let skill_cfg = skill.skill_cfg().clone();
    let cfg = Some(&skill_cfg);
    let trigger_name = skill.granted_effect().name.as_str();

    let mut found: Option<(SkillRef, CachedSkillData)> = None;
    for candidate in env.player.active_skills() {
        // Skills that trigger on use don't need to Hit, such as Curses and Warcries
        let is_source = if config.trigger_on_use {
            is_use_source(env, &candidate, config.source_cond, config.allow_triggered)
        } else {
            is_hit_source(env, &candidate, config.source_cond, false, config.allow_triggered)
        };
        if std::rc::Rc::ptr_eq(&candidate, &skill)
            || !is_source
            || (config.from_support && !is_supported_by(&candidate, skill.active_effect.src_instance.as_ref()))
        {
            continue;
        }
        found = find_trigger_skill(env, &candidate, found, config.comparer.unwrap_or(default_comparer));
    }
    let Some((source, source_data)) = found else {
        assume_self_cast(&skill, format!("No {trigger_name} Triggering Skill Found"));
        return;
    };
    add_trigger_skill_mods(&skill, &source);
    skill.set_data("triggered", true);
    skill.set_data("triggerOverlapsDuration", if config.trigger_overlaps_duration { Value::Bool(true) } else { Value::Nil });
    let source_name = source.granted_effect().name.as_str();
    // Once per use, not on each of its hits. A source without a rate makes the Lua error on the
    // arithmetic below; it is treated as 0 here
    let trig_rate = if config.trigger_on_use { source_data.speed } else { source_data.hit_speed.or(source_data.speed) };
    let trig_rate = trig_rate.unwrap_or(0.0);

    let icdr = mod_mult(&skill_mod_list, cfg, &["CooldownRecovery"]);
    let added_cooldown = skill_mod_list.sum(ModType::Base, cfg, &["CooldownRecovery"]);
    let base_cooldown = skill.data_num("cooldown");
    let temporalis_cooldown =
        if base_cooldown.is_some() { skill_mod_list.sum(ModType::Base, cfg, &["CooldownRecoveryFromTemporalis"]) } else { 0.0 };
    let cooldown_override = skill_mod_list.override_num(cfg, &["CooldownRecovery"]);
    let skill_cooldown = skill_cooldown(&skill);
    let (rounded, no_cooldown_chance, cooldown_adjusted) =
        (skill_cooldown.rounded, skill_cooldown.no_cooldown_chance, skill_cooldown.unrounded_cooldown);
    let ignores_tick_rate = skill.data_flag("ignoresTickRate") || !rounded;
    if !skill.data_flag("ignoresTickRate") {
        skill.set_data("ignoresTickRate", !rounded);
    }
    let cooldown = if ignores_tick_rate { cooldown_adjusted } else { skill_cooldown.cooldown };
    // A chance to not consume the cooldown only matters when averaging cooldowns
    let no_consume_chance =
        if env.config_input().opt_str("cooldownMode") == Some("AVERAGE") { no_cooldown_chance } else { 0.0 };

    let trigger_rate_cap = if cooldown != 0.0 { 1.0 / (cooldown * (1.0 - no_consume_chance)) } else { f64::INFINITY };
    output.borrow_mut().set("TriggerRateCap", trigger_rate_cap);

    if let Some(b) = &breakdown {
        let mut lines = Vec::new();
        if let Some(cooldown_override) = cooldown_override {
            lines.push(fmt("%.2f ^8(hard override of cooldown of %s)", &[cooldown_override.into(), trigger_name.into()]));
        } else if cooldown_adjusted == 0.0 {
            lines.push(format!("{trigger_name} has no base cooldown or cooldown override"));
        } else {
            match base_cooldown {
                Some(base_cooldown) => lines.push(fmt("%.2f ^8(base cooldown of triggered skill)", &[base_cooldown.into()])),
                None => lines.push(format!("{trigger_name} has no base cooldown or cooldown override")),
            }
            if added_cooldown != 0.0 {
                lines.push(fmt("+ %.2f ^8(flat added cooldown)", &[added_cooldown.into()]));
            }
            if temporalis_cooldown != 0.0 {
                lines.push(fmt("+ %.2f ^8(seconds to cooldown, minimum 0.1s)", &[temporalis_cooldown.into()]));
            }
            lines.push(fmt("/ %.2f ^8(increased/reduced cooldown recovery)", &[icdr.into()]));
            lines.push(fmt("= %.4f ^8(final cooldown of triggered skill)", &[cooldown_adjusted.into()]));
        }
        lines.push(String::new());

        if !ignores_tick_rate && cooldown_adjusted != 0.0 {
            lines.push(fmt("%.3f ^8(adjusted for server tick rate)", &[cooldown.into()]));
            if cooldown_override.is_none() {
                let unmodified_cooldown = base_cooldown.unwrap_or(0.0) + added_cooldown + temporalis_cooldown;
                let server_tick_time = pob_data::global().misc_num("ServerTickTime");
                let time_over_breakpoint = cooldown_adjusted - (cooldown - server_tick_time);
                if time_over_breakpoint < unmodified_cooldown {
                    let div_needed =
                        unmodified_cooldown / (unmodified_cooldown - time_over_breakpoint - (unmodified_cooldown - cooldown_adjusted));
                    let extra_icdr_needed = ((div_needed - 1.0) * 100.0).ceil() - (icdr - 1.0) * 100.0;
                    lines.push(fmt("^8(extra ICDR of %d%% would reach next breakpoint)", &[extra_icdr_needed.into()]));
                }
            }
            lines.push(String::new());
        }

        if base_cooldown.is_none() && cooldown_override.is_none() {
            lines.push("Assuming cast on every kill/attack/hit".into());
        } else {
            lines.push("Trigger rate:".into());
            if no_consume_chance > 0.0 {
                lines.push(fmt(
                    "1 / (%.3f * %.2f) ^8(%d%% chance to not consume cooldown)",
                    &[cooldown.into(), (1.0 - no_consume_chance).into(), (no_consume_chance * 100.0).into()],
                ));
            } else {
                lines.push(fmt("1 / %.3f", &[cooldown.into()]));
            }
            lines.push(fmt("= %.2f ^8per second", &[trigger_rate_cap.into()]));
        }
        b.borrow_mut().set_lines("TriggerRateCap", lines);
    }

    output.borrow_mut().set("EffectiveSourceRate", trig_rate);
    if let Some(b) = &breakdown {
        let mut lines = Vec::new();
        if config.assuming_every_hit_kills {
            lines.push(if config.trigger_on_use { "Assuming every use kills" } else { "Assuming every attack kills" }.to_string());
        }
        let rate_kind = if source.has_type(SkillType::Spell) { "cast rate" } else { "attack rate" };
        lines.push(fmt("%.2f ^8(%s %s)", &[trig_rate.into(), source_name.into(), rate_kind.into()]));
        lines.push(fmt("= %.2f ^8(Effective source rate)", &[trig_rate.into()]));
        b.borrow_mut().set_lines("EffectiveSourceRate", lines);
    }

    let skill_trigger_rate = if trig_rate != 0.0 {
        let rate = source_trigger_rate(
            env,
            actor,
            &skill,
            (&source, &source_data),
            config,
            trig_rate,
            cooldown,
            trigger_rate_cap,
            no_consume_chance,
        );
        output.borrow_mut().set("SkillTriggerRate", rate);
        rate
    } else {
        if let Some(b) = &breakdown {
            b.borrow_mut()
                .set_lines("SkillTriggerRate", vec!["The trigger needs to be triggered for any skill to be triggered.".into()]);
        }
        output.borrow_mut().set("SkillTriggerRate", 0.0);
        0.0
    };
    skill.set_data("triggerRate", skill_trigger_rate);
    output.borrow_mut().set("Speed", skill_trigger_rate);
    skill.set_data("triggerSourceUUID", cache_skill_uuid(&source, env));
    *skill.info_message.borrow_mut() = Some(format!("{trigger_name}'s Trigger: {source_name}"));
    *skill.info_trigger.borrow_mut() = Some(trigger_name.to_string());
}

/// `defaultComparer(cachedData, sourceData)`: the fastest source.
pub(super) fn default_comparer(cached_data: &CachedSkillData, source_data: Option<&CachedSkillData>) -> bool {
    let cached_speed = cached_data.hit_speed.or(cached_data.speed);
    let Some(source_data) = source_data else { return cached_speed.is_some() };
    cached_speed.is_some_and(|speed| speed > source_data.hit_speed.or(source_data.speed).unwrap_or(0.0))
}

/// `critComparer`: a fast skill that rarely crits triggers less often than a slower one that crits more.
pub(super) fn crit_comparer(cached_data: &CachedSkillData, source_data: Option<&CachedSkillData>) -> bool {
    source_data.is_none_or(|source_data| crit_rate(cached_data) > crit_rate(source_data))
}

/// `elementalCritComparer`: only Critical Hits that deal Elemental Damage can trigger.
pub(super) fn elemental_crit_comparer(cached_data: &CachedSkillData, source_data: Option<&CachedSkillData>) -> bool {
    let elemental = {
        let output = cached_data.env.player.output();
        let output = output.borrow();
        output.num("FireHitAverage") + output.num("ColdHitAverage") + output.num("LightningHitAverage")
    };
    elemental > 0.0 && crit_comparer(cached_data, source_data)
}

/// `isSupportedBy(skill, srcInstance)`: whether a skill is supported by a gem instance, such as
/// the support gem that grants a triggered skill.
fn is_supported_by(skill: &SkillRef, src_instance: Option<&crate::model::GemRef>) -> bool {
    // Skills granted by the same gem, including the triggered skill itself
    if same_src_instance(skill.active_effect.src_instance.as_ref(), src_instance) {
        return false;
    }
    skill.effect_list.borrow().iter().any(|effect| same_src_instance(effect.src_instance.as_ref(), src_instance))
}

/// `findTriggerSkill(env, skill, source, sourceData, comparer)`: the better of `skill` and the
/// current source.
fn find_trigger_skill(
    env: &Env,
    skill: &SkillRef,
    current: Option<(SkillRef, CachedSkillData)>,
    comparer: Comparer,
) -> Option<(SkillRef, CachedSkillData)> {
    match get_source_data(env, skill) {
        Some(cached_data) if comparer(&cached_data, current.as_ref().map(|(_, data)| data)) => Some((skill.clone(), cached_data)),
        _ => current,
    }
}

/// The `trigRate ~= 0` branch of `defaultTriggerHandler`: the chance to trigger, the cooldown
/// alignment and `rateMult`, with their breakdown.
#[allow(clippy::too_many_arguments)]
fn source_trigger_rate(
    env: &Env,
    actor: &ActorRef,
    skill: &SkillRef,
    (source, source_data): (&SkillRef, &CachedSkillData),
    config: &TriggerConfig,
    trig_rate: f64,
    cooldown: f64,
    trigger_rate_cap: f64,
    no_consume_chance: f64,
) -> f64 {
    let breakdown = actor.breakdown();
    let source_name = source.granted_effect().name.as_str();
    let mut trigger_chance = 100.0;
    let mut trigger_chance_breakdown = Vec::new();
    let mut chance_to_trigger = skill.active_effect.src_instance.as_ref().and_then(|g| g.borrow().trigger_chance);
    if config.chance_from_mods {
        chance_to_trigger = Some(skill.skill_mod_list().sum(ModType::Base, Some(&*skill.skill_cfg()), &["TriggerChance"]));
    }

    // Accuracy or Critical Hit chance. Unlike PoB1, Critical Hit chance already includes the hit check,
    // so it replaces hit chance instead of stacking with it
    let on_crit = skill.data_flag("triggerOnCrit");
    if (source.has_type(SkillType::Melee) || source.has_type(SkillType::Attack) || on_crit) && !config.trigger_on_use {
        if on_crit {
            chance_to_trigger = chance_to_trigger.or_else(|| skill.data_num("chanceToTriggerOnCrit")).or_else(|| {
                source_data.env.player.main_skill().and_then(|s| s.data_num("chanceToTriggerOnCrit"))
            });
        }
        let (stat, mut label) = if on_crit { ("CritChance", "crit chance".to_string()) } else { ("HitChance", "hit chance".to_string()) };
        let mut chance = if on_crit { source_data.crit_chance } else { source_data.hit_chance }.unwrap_or(0.0);
        if chance != 100.0 {
            // Some skills hit with both weapons at the same time. Each weapon rolls accuracy and crit independently
            let dual_wielding = env.player.weapon_data1().borrow().has("type") && env.player.weapon_data2().borrow().has("type");
            if dual_wielding && source.data_flag("doubleHitsWhenDualWielding") {
                let source_output = source_data.env.player.output();
                let source_output = source_output.borrow();
                let hand = |key: &str| source_output.child(key).map_or(0.0, |o| o.borrow().num(stat));
                chance = 100.0 - (100.0 - hand("MainHand")) * (100.0 - hand("OffHand")) / 100.0;
                label = format!("effective {label} for skills that hit with both weapons");
            }
            trigger_chance = trigger_chance * chance / 100.0;
            if breakdown.is_some() {
                trigger_chance_breakdown.push(fmt("x %.2f%% ^8(%s %s)", &[chance.into(), source_name.into(), label.into()]));
            }
        }
    }

    if let Some(chance_to_trigger) = chance_to_trigger.filter(|c| *c != 100.0) {
        trigger_chance = trigger_chance * chance_to_trigger / 100.0;
        if breakdown.is_some() {
            trigger_chance_breakdown.push(fmt("x %.2f%% ^8(chance to trigger)", &[chance_to_trigger.into()]));
        }
    }

    let mut rate;
    let mut lines = Vec::new();
    if trigger_chance <= 0.0 {
        rate = 0.0;
        lines.push("100% ^8(Base chance)".to_string());
        lines.append(&mut trigger_chance_breakdown);
        lines.push("= 0% ^8(Effective chance to trigger)".into());
    } else if skill.data_flag("ignoresTickRate") {
        // If the current triggered skill ignores tick rate use charge based calcs. Unlike PoB1, the
        // chance to trigger applies here too
        rate = trigger_rate_cap.min(trig_rate * trigger_chance / 100.0);
        lines.push(fmt("min(%.2f, %.2f * %.2f%%)", &[trigger_rate_cap.into(), trig_rate.into(), trigger_chance.into()]));
    } else {
        rate = calc_cooldown_alignment_impact(trig_rate, cooldown, trigger_chance, no_consume_chance);
        if trigger_chance != 100.0 {
            lines.push("100% ^8(Base chance)".to_string());
            lines.append(&mut trigger_chance_breakdown);
            lines.push(fmt("= %.2f%% ^8(Effective chance to trigger)", &[trigger_chance.into()]));
            lines.push(String::new());
        }
        lines.push(fmt("%.2f ^8(Effective source rate)", &[trig_rate.into()]));
        lines.push(fmt(
            "/ %.2f ^8(Estimated impact of cooldown alignment and trigger chance)",
            &[(trig_rate / rate).max(1.0).into()],
        ));
        lines.push(fmt("= %.2f ^8per second", &[rate.into()]));
    }
    if let Some(b) = &breakdown {
        b.borrow_mut().set_lines("SkillTriggerRate", lines);
    }

    let rate_mult = config.rate_mult.and_then(|f| f(env, actor));
    if let Some((rate_mult, rate_mult_name)) = rate_mult.filter(|(m, _)| *m != 1.0) {
        rate *= rate_mult;
        if let Some(b) = &breakdown {
            push_line(b, "SkillTriggerRate", fmt("x %.2f%% ^8(%s)", &[(rate_mult * 100.0).into(), rate_mult_name.into()]));
            push_line(b, "SkillTriggerRate", fmt("= %.2f ^8per second", &[rate.into()]));
        }
    }
    rate
}

/// `calcCooldownAlignmentImpact(sourceRate, cooldown, chance, noConsumeChance)`: replaces PoB1's
/// calcMultiSpellRotationImpact for a single triggered skill. Source events during the cooldown
/// are wasted, so the cooldown rounds up to a whole number of events. The chance to trigger then
/// adds the expected wait of a geometric distribution, as in PoB1.
fn calc_cooldown_alignment_impact(source_rate: f64, cooldown: f64, chance: f64, no_consume_chance: f64) -> f64 {
    let interval = 1.0 / source_rate;
    let events_per_cooldown = (cooldown / interval - 1e-9).ceil().max(1.0);
    1.0 / ((events_per_cooldown - 1.0) * interval * (1.0 - no_consume_chance) + interval / chance * 100.0)
}

/// `critRate(data)`.
fn crit_rate(data: &CachedSkillData) -> f64 {
    data.hit_speed.or(data.speed).unwrap_or(0.0) * data.crit_chance.unwrap_or(0.0)
}
