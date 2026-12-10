//! PoE2 meta gems. A meta gem accumulates Energy from its own condition and triggers every skill
//! socketed alongside it once Energy reaches maximum while discarding excess energy. Maximum
//! Energy is the sum of the Energy cost of each socketed skill, which is derived from that
//! skill's total cast time.

use pob_core::common::round;
use pob_core::{ModType, SkillType, Table, Value};

use super::energy::{
    EnergyFn, EventEnergy, SourceEnergyFn, block_energy, calc_ailment_energy, charm_energy, dodge_roll_energy, hit_energy,
    round_energy,
};
use super::source::SourceCond;
use super::{add_trigger_skill_mods, assume_self_cast, is_melee_attack, same_src_instance, skill_cooldown};
use crate::breakdown::fmt;
use crate::calc_tools::mod_mult;
use crate::calcs::cache_skill_uuid;
use crate::model::{ActorRef, Env, SkillRef};

/// `MetaGemConfig`.
#[derive(Default)]
pub(super) struct MetaGemConfig {
    /// What gains the Energy, used in breakdowns.
    pub event_name: &'static str,
    /// Energy per event, events per second, and the skill causing them if any. Defaults to
    /// Energy from the player's hits.
    pub energy: Option<EnergyFn>,
    /// `hitEnergy`: skillData key of the meta gem's Energy per Monster Power.
    pub energy_stat: Option<&'static str>,
    /// `hitEnergy`: only Critical Hits generate Energy.
    pub on_crit: bool,
    /// `hitEnergy`: which skills can generate Energy.
    pub source_cond: Option<SourceCond>,
    /// Energy beyond maximum counts towards the next trigger instead of being discarded.
    pub keep_excess_energy: bool,
    /// `hitEnergy`: skills that only inflict Ailments as though Hitting can generate Energy.
    pub allow_fake_hit: bool,
    /// `hitEnergy`: Energy per event and events per second for a source, defaults to Energy
    /// from hit damage.
    pub source_energy: Option<SourceEnergyFn>,
}

/// `metaGemConfigs[id]`, keyed by the hidden support each meta gem applies to its socketed skills.
pub(super) fn meta_gem_config(id: &str) -> Option<MetaGemConfig> {
    let config = match id {
        "SupportMetaCastOnCritPlayer" => MetaGemConfig {
            event_name: "Critical Hit",
            energy_stat: Some("energyPerPowerOnCrit"),
            on_crit: true,
            ..Default::default()
        },
        "SupportMetaCastFireSpellOnHitPlayer" | "SupportMetaCastLightningSpellOnHitPlayer" => MetaGemConfig {
            event_name: "melee Hit",
            energy_stat: Some("energyPerPowerOnMeleeHit"),
            source_cond: Some(is_melee_attack),
            ..Default::default()
        },
        "SupportMetaCastOnElementalAilmentPlayer" | "SupportElementalInvocationPlayer" => MetaGemConfig {
            event_name: "Elemental Ailment",
            source_energy: Some(calc_ailment_energy),
            allow_fake_hit: true,
            ..Default::default()
        },
        "SupportMetaCastOnBlockPlayer" | "SupportMetaCastCurseOnBlockPlayer" => {
            MetaGemConfig { event_name: "Block", energy: Some(block_energy), ..Default::default() }
        }
        "SupportMetaCastOnDodgePlayer" => {
            MetaGemConfig { event_name: "dodge roll metre", energy: Some(dodge_roll_energy), ..Default::default() }
        }
        "SupportMetaCastOnCharmUsePlayer" => {
            MetaGemConfig { event_name: "Charm Charge", energy: Some(charm_energy), ..Default::default() }
        }
        _ => return None,
    };
    Some(config)
}

/// `findMetaGemSkill(env, actor)`: the meta gem driving the skill currently being calculated.
pub(super) fn find_meta_gem_skill(env: &Env, actor: &ActorRef) -> Option<SkillRef> {
    let main_skill = actor.main_skill()?;
    let src_instance = main_skill.triggered_by.borrow().as_ref().and_then(|t| t.src_instance.clone());
    env.player.active_skills().into_iter().find(|skill| {
        skill.has_type(SkillType::Meta)
            && skill.same_group(&main_skill)
            && same_src_instance(skill.active_effect.src_instance.as_ref(), src_instance.as_ref())
    })
}

/// `metaGemTriggerHandler(env, actor, metaSkill, config)`.
pub(super) fn meta_gem_trigger_handler(env: &Env, actor: &ActorRef, meta_skill: &SkillRef, config: &MetaGemConfig) {
    let Some(skill) = actor.main_skill() else { return };
    let output = actor.output();
    let breakdown = actor.breakdown();
    let trigger_name = meta_skill.granted_effect().name.as_str();

    let mut max_energy_breakdown = breakdown.as_ref().map(|_| Vec::new());
    let (max_energy, triggered_skills) = calc_max_energy(env, meta_skill, max_energy_breakdown.as_mut());
    if max_energy <= 0.0 {
        assume_self_cast(&skill, format!("{trigger_name} has no socketed skills that use Energy"));
        return;
    }
    // Invocations keep unspent Energy and are assumed to be used as soon as they can trigger everything once
    let is_invocation = meta_skill.has_type(SkillType::Invocation);
    let keep_excess_energy = config.keep_excess_energy || is_invocation;
    let energy_label = if is_invocation { "Energy per trigger" } else { "maximum Energy" };
    let meta_mod_list = meta_skill.skill_mod_list();
    let meta_cfg = meta_skill.skill_cfg().clone();
    let capacity = is_invocation.then(|| {
        round(meta_skill.data_num("maxEnergy").unwrap_or(0.0) * mod_mult(&meta_mod_list, Some(&meta_cfg), &["MaximumEnergy"]))
    });
    if capacity.is_some_and(|capacity| max_energy > capacity) {
        assume_self_cast(&skill, format!("{trigger_name} cannot store enough Energy to trigger its socketed skills"));
        return;
    }
    let energy_mult = mod_mult(&meta_mod_list, Some(&meta_cfg), &["EnergyGenerated"]);
    let meta_data = meta_skill.skill_data.borrow().clone();
    let energy_fn = config.energy.unwrap_or(hit_energy);
    let Some(event) = energy_fn(env, actor, &meta_data, energy_mult, max_energy, config, capacity) else {
        assume_self_cast(&skill, format!("No {trigger_name} Triggering Skill Found"));
        return;
    };
    let EventEnergy { energy: base_energy_per_event, rate: event_rate, source, breakdown: energy_breakdown, source_mult } = event;
    let source_mult = source_mult.unwrap_or(1.0);

    let energy_per_event = round_energy(base_energy_per_event, source_mult * energy_mult);
    if energy_per_event * event_rate <= 0.0 {
        let Some(source) = source else {
            assume_self_cast(&skill, format!("{trigger_name} gains no Energy from {}s", config.event_name));
            return;
        };
        output.borrow_mut().set("SkillTriggerRate", 0.0);
        skill.set_data("triggered", true);
        skill.set_data("triggerRate", 0.0);
        skill.set_data("triggerSourceUUID", cache_skill_uuid(&source, env));
        let source_name = &source.granted_effect().name;
        *skill.info_message.borrow_mut() = Some(format!("{trigger_name}'s Trigger: {source_name}"));
        *skill.info_trigger.borrow_mut() = Some(trigger_name.to_string());
        add_trigger_skill_mods(&skill, meta_skill);
        if let Some(b) = &breakdown {
            let line = format!("{trigger_name} gains no Energy from {}s with {source_name}", config.event_name);
            b.borrow_mut().set_lines("SkillTriggerRate", vec![line]);
        }
        return;
    }
    // Each triggered skill separately rolls to refund half of the Energy it spent, and for Invocations
    // to only consume half of its Energy cost
    let refund_chance = meta_mod_list.sum(ModType::Base, Some(&meta_cfg), &["EnergyRefundChance"]).min(100.0) / 100.0;
    let consume_half_chance = meta_mod_list.sum(ModType::Base, Some(&meta_cfg), &["EnergyConsumeHalfChance"]).min(100.0) / 100.0;
    let refunds = refund_outcomes(&triggered_skills, refund_chance, consume_half_chance);
    // Excess Energy is usually discarded when the meta gem triggers, so each trigger takes a whole
    // number of events. This is correct for meta gems that don't have large variations in energy
    // event size, but it is disabled for e.g. Cast on Elemental Ailment
    let (mut events, mut average_cost) = (0.0, 0.0);
    for &(refund, chance) in &refunds {
        let events_to_max = (max_energy - refund) / energy_per_event;
        events += chance * if keep_excess_energy { events_to_max } else { (events_to_max - 1e-9).ceil() };
        average_cost += chance * (max_energy - refund);
    }
    let energy_per_second = energy_per_event * event_rate;
    output.borrow_mut().set("EnergyPerSecond", energy_per_second);
    output.borrow_mut().set("MaxEnergy", max_energy);

    // A triggered skill's own cooldown still caps how often it can go off
    let mut trigger_rate_cap = f64::INFINITY;
    let cooldown = skill_cooldown(&skill);
    if cooldown.cooldown > 0.0 {
        trigger_rate_cap = 1.0 / cooldown.cooldown;
        output.borrow_mut().set("TriggerRateCap", trigger_rate_cap);
        if let Some(b) = &breakdown {
            let rounded = if cooldown.rounded { ", rounded up to nearest server tick" } else { "" };
            b.borrow_mut().set_lines(
                "TriggerRateCap",
                vec![
                    fmt("1 / %.3fs ^8(cooldown%s)", &[cooldown.cooldown.into(), rounded.into()]),
                    fmt("= %.2f ^8per second", &[trigger_rate_cap.into()]),
                ],
            );
        }
    }
    // Each use of an Invocation can only trigger as many times as the Energy it can store pays for
    if let Some(capacity) = capacity {
        let invocation_cooldown = skill_cooldown(meta_skill);
        let triggers_per_use = (capacity / average_cost + 1e-9).floor();
        if invocation_cooldown.cooldown > 0.0 && triggers_per_use / invocation_cooldown.cooldown < trigger_rate_cap {
            trigger_rate_cap = triggers_per_use / invocation_cooldown.cooldown;
            output.borrow_mut().set("TriggerRateCap", trigger_rate_cap);
            if let Some(b) = &breakdown {
                let rounded = if invocation_cooldown.rounded { ", rounded up to nearest server tick" } else { "" };
                b.borrow_mut().set_lines(
                    "TriggerRateCap",
                    vec![
                        fmt(
                            "%d ^8(triggers per use, %.0f stored Energy / %.2f average Energy per trigger)",
                            &[triggers_per_use.into(), capacity.into(), average_cost.into()],
                        ),
                        fmt(
                            "/ %.3fs ^8(%s cooldown%s)",
                            &[invocation_cooldown.cooldown.into(), trigger_name.into(), rounded.into()],
                        ),
                        fmt("= %.2f ^8per second", &[trigger_rate_cap.into()]),
                    ],
                );
            }
        }
    }

    let skill_trigger_rate = (event_rate / events).min(trigger_rate_cap);
    output.borrow_mut().set("SkillTriggerRate", skill_trigger_rate);
    skill.set_data("triggered", true);
    skill.set_data("triggerRate", skill_trigger_rate);
    match &source {
        Some(source) => {
            skill.set_data("triggerSourceUUID", cache_skill_uuid(source, env));
            *skill.info_message.borrow_mut() = Some(format!("{trigger_name}'s Trigger: {}", source.granted_effect().name));
        }
        None => *skill.info_message.borrow_mut() = Some(format!("{trigger_name} Trigger")),
    }
    *skill.info_trigger.borrow_mut() = Some(trigger_name.to_string());
    add_trigger_skill_mods(&skill, meta_skill);

    let Some(b) = &breakdown else { return };
    let mut max_energy_lines = max_energy_breakdown.unwrap_or_default();
    if meta_skill.data_flag("maxEnergyFromSocketedSkills") || is_invocation {
        max_energy_lines.insert(
            0,
            "Energy cost of each socketed skill (100 per second of base cast time, 200 per second of added total cast time):".into(),
        );
    }
    max_energy_lines.push(fmt("= %.0f ^8(%s)", &[max_energy.into(), energy_label.into()]));
    if let Some(capacity) = capacity {
        max_energy_lines.push(fmt("^8(%s can store up to %.0f Energy)", &[trigger_name.into(), capacity.into()]));
    }
    b.borrow_mut().set_lines("MaxEnergy", max_energy_lines);

    let event_name = config.event_name;
    let mut energy_lines = Vec::new();
    match &source {
        Some(source) => {
            let source_name = source.granted_effect().name.as_str();
            energy_lines.push(fmt(
                "%.2f ^8(base Energy per %s from %s)",
                &[base_energy_per_event.into(), event_name.into(), source_name.into()],
            ));
            match &energy_breakdown {
                Some(lines) => {
                    energy_lines.push(fmt("^8(average over %ss inflicted)", &[event_name.into()]));
                    energy_lines.extend(lines.iter().cloned());
                }
                None => energy_lines.push(fmt(
                    "^8(Monster Power x unmitigated %s damage / enemy Ailment Threshold, up to Monster Power)",
                    &[event_name.into()],
                )),
            }
            if source_mult != 1.0 {
                energy_lines.push(fmt("x %.2f ^8(Energy generated by %s)", &[source_mult.into(), source_name.into()]));
            }
        }
        None => {
            energy_lines.push(fmt("%.2f ^8(base Energy per %s)", &[base_energy_per_event.into(), event_name.into()]));
            energy_lines.extend(energy_breakdown.iter().flatten().cloned());
        }
    }
    if energy_mult != 1.0 {
        energy_lines.push(fmt("x %.2f ^8(increased Energy gained)", &[energy_mult.into()]));
    }
    if source_mult != 1.0 || energy_mult != 1.0 {
        energy_lines.push(fmt(
            "= %.2f ^8(Energy per %s, rounded down to 0.01)",
            &[energy_per_event.into(), event_name.into()],
        ));
    }
    energy_lines.push(fmt("x %.2f ^8(%ss per second)", &[event_rate.into(), event_name.into()]));
    energy_lines.push(fmt("= %.2f ^8(Energy per second)", &[energy_per_second.into()]));
    // Energy modifiers are on the meta gem, not the triggered skill the calcs show
    let mod_list = meta_mod_list.tabulate(None, Some(&meta_cfg), &["EnergyGenerated"]);
    let mut energy_entry = Table::new();
    energy_entry.seq = energy_lines.into_iter().map(Value::Str).collect();
    let mut rows = Table::new();
    for row in mod_list {
        rows.push(Table::new().with("value", row.value).with("mod", Value::Mod(Box::new((*row.m).clone()))));
    }
    energy_entry.set("modList", rows);
    b.borrow_mut().set("EnergyPerSecond", energy_entry);

    let mut rate_lines = vec![fmt("%.2f ^8(%ss per second)", &[event_rate.into(), event_name.into()])];
    if refund_chance > 0.0 || consume_half_chance > 0.0 {
        let mut chances = Vec::new();
        if consume_half_chance > 0.0 {
            chances.push(fmt("%d%% chance per skill to consume half its cost", &[(consume_half_chance * 100.0).into()]));
        }
        if refund_chance > 0.0 {
            chances.push(fmt("%d%% chance per skill to refund half of the Energy spent", &[(refund_chance * 100.0).into()]));
        }
        rate_lines.push(fmt(
            "/ %.2f ^8(average %ss to reach %.0f %s, %s)",
            &[events.into(), event_name.into(), max_energy.into(), energy_label.into(), chances.join(", ").into()],
        ));
    } else if keep_excess_energy {
        rate_lines.push(fmt(
            "/ %.2f ^8(%ss to reach %.0f %s, keeping unspent Energy)",
            &[events.into(), event_name.into(), max_energy.into(), energy_label.into()],
        ));
    } else {
        rate_lines.push(fmt(
            "/ %d ^8(%ss to reach %.0f %s)",
            &[events.into(), event_name.into(), max_energy.into(), energy_label.into()],
        ));
    }
    rate_lines.push(fmt("= %.2f ^8per second", &[(event_rate / events).into()]));
    if skill_trigger_rate < event_rate / events {
        rate_lines.push(fmt("capped at %.2f ^8(trigger rate cap)", &[trigger_rate_cap.into()]));
    }
    b.borrow_mut().set_lines("SkillTriggerRate", rate_lines);
}

/// `calcMaxEnergy(env, metaSkill, breakdown)`: total Energy needed for one trigger, and the skills
/// that will be triggered. Invocations store up to their own maximum Energy and spend the socketed
/// skills' total on each trigger.
fn calc_max_energy(env: &Env, meta_skill: &SkillRef, mut breakdown: Option<&mut Vec<String>>) -> (f64, Vec<SkillRef>) {
    let is_invocation = meta_skill.has_type(SkillType::Invocation);
    let mut max_energy = if is_invocation { 0.0 } else { meta_skill.data_num("maxEnergy").unwrap_or(0.0) };
    let mut triggered_skills = Vec::new();
    for skill in env.player.active_skills() {
        if !skill.same_group(meta_skill) || !skill.data_flag("energyPerCastTimeMs") || skill.has_flag(env.is_calcs(), "disable") {
            continue;
        }
        triggered_skills.push(skill.clone());
        if meta_skill.data_flag("maxEnergyFromSocketedSkills") || is_invocation {
            let energy = calc_socketed_skill_energy(&skill);
            max_energy += energy;
            if let Some(lines) = breakdown.as_mut() {
                lines.push(fmt("+ %.0f ^8(%s)", &[energy.into(), skill.granted_effect().name.as_str().into()]));
            }
        }
    }
    (max_energy, triggered_skills)
}

/// `calcSocketedSkillEnergy(skill)`: Energy cost of a single skill socketed in a meta gem.
/// Modifiers to Total cast time count double towards the cost.
fn calc_socketed_skill_energy(skill: &SkillRef) -> f64 {
    let energy_per_second = 1000.0 / skill.data_num("energyPerCastTimeMs").unwrap_or(0.0);
    let base_cast_time = skill.granted_effect().cast_time.unwrap_or(0.0);
    let added_cast_time = skill.skill_mod_list().sum(ModType::Base, Some(&*skill.skill_cfg()), &["TotalCastTime"]);
    base_cast_time * energy_per_second + added_cast_time * energy_per_second * 2.0
}

/// The `refunds` table: every combination of Energy saved across the triggered skills, with its
/// odds. The Lua keys it by the amount saved and walks it with `pairs`; entries here keep their
/// first-insertion order, which only affects the floating point summation order.
fn refund_outcomes(triggered_skills: &[SkillRef], refund_chance: f64, consume_half_chance: f64) -> Vec<(f64, f64)> {
    let mut refunds = vec![(0.0, 1.0)];
    if refund_chance <= 0.0 && consume_half_chance <= 0.0 {
        return refunds;
    }
    for triggered_skill in triggered_skills {
        let cost = calc_socketed_skill_energy(triggered_skill);
        let outcomes = [
            (0.0, (1.0 - consume_half_chance) * (1.0 - refund_chance)),
            (cost / 2.0, consume_half_chance * (1.0 - refund_chance) + (1.0 - consume_half_chance) * refund_chance),
            (cost * 3.0 / 4.0, consume_half_chance * refund_chance),
        ];
        let mut next_refunds: Vec<(f64, f64)> = Vec::new();
        for &(amount, chance) in &refunds {
            for &(saved, odds) in &outcomes {
                if odds <= 0.0 {
                    continue;
                }
                let key = amount + saved;
                match next_refunds.iter_mut().find(|(k, _)| *k == key) {
                    Some((_, total)) => *total += chance * odds,
                    None => next_refunds.push((key, chance * odds)),
                }
            }
        }
        refunds = next_refunds;
    }
    refunds
}
