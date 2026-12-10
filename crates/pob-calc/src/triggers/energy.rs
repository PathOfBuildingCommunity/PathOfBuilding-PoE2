//! Energy sources of meta gems: the player's hits and Ailments, Blocks, dodge rolls and Charm charges.

use std::collections::VecDeque;

use pob_core::{ModType, Table};

use super::meta_gems::MetaGemConfig;
use super::source::{get_source_data, is_hit_source};
use crate::breakdown::fmt;
use crate::calc_tools::{mod_mult, val};
use crate::calcs::CachedSkillData;
use crate::mod_store::{ModCfg, SkillCond};
use crate::model::{ActorRef, Env, Output, SkillRef, TableExt};
use crate::setup::mod_db::game_constant;

/// What a meta gem's `energy` function returns: Energy per event, events per second, the skill
/// causing them if any, extra breakdown lines and the source's Energy multiplier.
pub(super) struct EventEnergy {
    pub energy: f64,
    pub rate: f64,
    pub source: Option<SkillRef>,
    pub breakdown: Option<Vec<String>>,
    pub source_mult: Option<f64>,
}

/// What a `sourceEnergy` function returns for one source skill.
pub(super) struct SourceEnergy {
    pub energy: f64,
    pub rate: f64,
    pub breakdown: Option<Vec<String>>,
}

/// `MetaGemEnergyFunc(env, actor, metaData, energyMult, maxEnergy, config, capacity)`. `None` means
/// no source was found.
pub(super) type EnergyFn = fn(&Env, &ActorRef, &Table, f64, f64, &MetaGemConfig, Option<f64>) -> Option<EventEnergy>;

/// `config.sourceEnergy(env, cachedData, metaData, config, maxAward)`. `maxAward` caps the base
/// Energy of each event.
pub(super) type SourceEnergyFn = fn(&Env, &CachedSkillData, &Table, &MetaGemConfig, Option<f64>) -> Option<SourceEnergy>;

/// An enemy hit type with the outputs for avoiding it.
struct BlockHitType {
    name: &'static str,
    evade: Option<&'static str>,
    dodge: Option<&'static str>,
    block: &'static str,
}

/// `blockHitTypes`. "Average" uses an equal mix of the first four.
const BLOCK_HIT_TYPES: [BlockHitType; 5] = [
    BlockHitType {
        name: "Melee",
        evade: Some("MeleeEvadeChance"),
        dodge: Some("EffectiveAttackDodgeChance"),
        block: "EffectiveBlockChance",
    },
    BlockHitType {
        name: "Projectile",
        evade: Some("ProjectileEvadeChance"),
        dodge: Some("EffectiveAttackDodgeChance"),
        block: "EffectiveProjectileBlockChance",
    },
    BlockHitType {
        name: "Spell",
        evade: Some("SpellEvadeChance"),
        dodge: Some("EffectiveSpellDodgeChance"),
        block: "EffectiveSpellBlockChance",
    },
    BlockHitType {
        name: "SpellProjectile",
        evade: Some("SpellProjectileEvadeChance"),
        dodge: Some("EffectiveSpellDodgeChance"),
        block: "EffectiveSpellProjectileBlockChance",
    },
    BlockHitType { name: "Untyped", evade: None, dodge: None, block: "EffectiveBlockChance" },
];

/// `hitEnergy`: picks the skill whose hits trigger the meta gem most often. Energy beyond
/// maximum is discarded, so sources are compared by trigger rate.
pub(super) fn hit_energy(
    env: &Env,
    _actor: &ActorRef,
    meta_data: &Table,
    energy_mult: f64,
    max_energy: f64,
    config: &MetaGemConfig,
    capacity: Option<f64>,
) -> Option<EventEnergy> {
    let mut best: Option<(SkillRef, SourceEnergy, f64, f64)> = None;
    for skill in env.player.active_skills() {
        if !is_hit_source(env, &skill, config.source_cond, config.allow_fake_hit, false) {
            continue;
        }
        let Some(cached_data) = get_source_data(env, &skill) else { continue };
        let source_skill = &cached_data.active_skill;
        let source_mult = source_skill.skill_mod_list().more(Some(&*source_skill.skill_cfg()), &["EnergyGeneratedFromSkill"]);
        let scale = source_mult * energy_mult;
        let max_award = capacity.filter(|_| scale > 0.0).map(|c| c / scale);
        let source_energy = config.source_energy.unwrap_or(calc_hit_energy);
        let Some(found) = source_energy(env, &cached_data, meta_data, config, max_award) else { continue };
        let energy_per_hit = round_energy(found.energy, scale);
        let trigger_rate =
            if energy_per_hit > 0.0 { found.rate / (max_energy / energy_per_hit - 1e-9).ceil() } else { 0.0 };
        // A source that never triggers, such as one that can't Critically Hit, still beats having none
        if best.as_ref().is_none_or(|(_, _, best_rate, _)| trigger_rate > *best_rate) {
            best = Some((skill, found, trigger_rate, source_mult));
        }
    }
    let (source, found, _, source_mult) = best?;
    Some(EventEnergy {
        energy: found.energy,
        rate: found.rate,
        source: Some(source),
        breakdown: found.breakdown,
        source_mult: Some(source_mult),
    })
}

/// `roundEnergy(energy, mult)`: Energy gains round down to 0.01.
pub(super) fn round_energy(energy: f64, mult: f64) -> f64 {
    (energy * mult * 100.0 + 1e-9).floor() / 100.0
}

/// `calcHitEnergy`: Energy gained from our own hits scales with the share of the enemy's
/// Ailment Threshold the hit deals, so harder hits generate more.
fn calc_hit_energy(
    env: &Env,
    cached_data: &CachedSkillData,
    meta_data: &Table,
    config: &MetaGemConfig,
    max_award: Option<f64>,
) -> Option<SourceEnergy> {
    let power = get_monster_power(env);
    let output = cached_data.env.player.output();
    let output = output.borrow();
    let mut rate = cached_data.hit_speed.or(cached_data.speed).unwrap_or(0.0) * output.get("DpsMultiplier").unwrap_or(1.0);
    if config.on_crit {
        // Critical Hit chance already accounts for missing
        rate *= output.num("CritChance") / 100.0;
    } else {
        rate *= output.get("HitChance").unwrap_or(100.0) / 100.0;
    }
    let kind = if config.on_crit { "StoredCritAvg" } else { "StoredCombinedAvg" };
    let damage = unmitigated_damage(&output, kind, &cached_data.active_skill);
    let energy_per_power = config.energy_stat.map_or(0.0, |stat| meta_data.num(stat));
    // Base Energy per hit is capped at Monster Power
    let energy = (energy_per_power * power * damage / output.num("EnemyAilmentThreshold"))
        .min(power)
        .min(max_award.unwrap_or(f64::INFINITY));
    Some(SourceEnergy { energy, rate, breakdown: None })
}

/// `calcAilmentEnergy`: Energy per Elemental Ailment inflicted with hits, averaged over the
/// Ailments the skill inflicts. `max_award` is the base Energy that can be stored, as an
/// Invocation can't hold more than its maximum.
pub(super) fn calc_ailment_energy(
    env: &Env,
    cached_data: &CachedSkillData,
    meta_data: &Table,
    _config: &MetaGemConfig,
    max_award: Option<f64>,
) -> Option<SourceEnergy> {
    let output = cached_data.env.player.output();
    let output = output.borrow();
    let hit_rate = cached_data.hit_speed.or(cached_data.speed).unwrap_or(0.0)
        * output.get("DpsMultiplier").unwrap_or(1.0)
        * output.get("HitChance").unwrap_or(100.0)
        / 100.0;
    if hit_rate <= 0.0 {
        return None;
    }
    let power = get_monster_power(env);
    let shock_rate = hit_rate * output.num("ShockChance") / 100.0;
    let ignite_rate = hit_rate * output.num("IgniteChancePerHit") / 100.0;
    let (mut freeze_rate, mut frozen_time) = (0.0, 0.0);
    let freeze_buildup = output.num("FreezeBuildupAvg");
    if freeze_buildup > 0.0 {
        frozen_time = game_constant("FreezeDuration") * output.get("FreezeDurationMod").unwrap_or(1.0);
        freeze_rate = calc_freeze_rate(hit_rate, freeze_buildup, frozen_time);
    }
    let rate = shock_rate + ignite_rate + freeze_rate;
    if rate <= 0.0 {
        return None;
    }
    let shock_energy = meta_data.num("energyPerPowerOnShock") * power;
    let ignite_energy = (meta_data.num("energyPerPowerOnIgnite") * power * output.num("IgniteUnmitigatedDamage")
        / output.num("EnemyAilmentThreshold"))
    .min(power);
    let freeze_energy = meta_data.num("energyPerPowerOnFreeze") * power;
    let max_award = max_award.unwrap_or(f64::INFINITY);
    let capped = shock_energy > max_award || ignite_energy > max_award || freeze_energy > max_award;
    let (shock_energy, ignite_energy, freeze_energy) =
        (shock_energy.min(max_award), ignite_energy.min(max_award), freeze_energy.min(max_award));
    let breakdown = env.player.breakdown().map(|_| {
        let mut lines = Vec::new();
        if shock_rate > 0.0 {
            lines.push(fmt(
                "^8%.2f Shocks per second, %.2f base Energy each (Monster Power)",
                &[shock_rate.into(), shock_energy.into()],
            ));
        }
        if ignite_rate > 0.0 {
            lines.push(fmt(
                "^8%.2f Ignites per second, %.2f base Energy each (Monster Power x unmitigated Ignite damage / enemy Ailment Threshold, up to Monster Power)",
                &[ignite_rate.into(), ignite_energy.into()],
            ));
        }
        if freeze_rate > 0.0 {
            lines.push(fmt(
                "^8%.2f Freezes per second, %.2f base Energy each (Monster Power x %d)",
                &[freeze_rate.into(), freeze_energy.into(), meta_data.value("energyPerPowerOnFreeze").clone()],
            ));
            lines.push(fmt(
                "^8(frozen for %.2fs, each Freeze adds %d%% to the Freeze threshold for %ds, stacking)",
                &[
                    frozen_time.into(),
                    game_constant("FreezeThresholdModifier").into(),
                    game_constant("FreezeModifierDuration").into(),
                ],
            ));
        }
        if capped {
            lines.push(fmt("^8(each capped at %.2f base Energy, as no more can be stored)", &[max_award.into()]));
        }
        lines
    });
    let energy = (shock_rate * shock_energy + ignite_rate * ignite_energy + freeze_rate * freeze_energy) / rate;
    Some(SourceEnergy { energy, rate, breakdown })
}

/// `blockEnergy`. Hits that are evaded or dodged can't be blocked.
pub(super) fn block_energy(
    env: &Env,
    actor: &ActorRef,
    meta_data: &Table,
    _energy_mult: f64,
    _max_energy: f64,
    _config: &MetaGemConfig,
    _capacity: Option<f64>,
) -> Option<EventEnergy> {
    let energy = meta_data.opt_num("energyOnBlock")?;
    let output = actor.output();
    let output = output.borrow();
    let enemy_skill_time = output.num("enemySkillTime");
    let damage_category = env.config_input().opt_str("enemyDamageType").unwrap_or("Average");
    if enemy_skill_time <= 0.0 {
        return Some(event_energy(energy, 0.0, None));
    }
    let (mut block_chance, mut hit_types) = (0.0, 0.0);
    for hit_type in &BLOCK_HIT_TYPES {
        if hit_type.name == damage_category || (damage_category == "Average" && hit_type.name != "Untyped") {
            let avoid = |stat: Option<&str>| stat.map_or(0.0, |s| output.num(s)) / 100.0;
            let hit_chance = (1.0 - avoid(hit_type.evade)) * (1.0 - avoid(hit_type.dodge));
            block_chance += hit_chance * output.num(hit_type.block) / 100.0;
            hit_types += 1.0;
        }
    }
    if hit_types == 0.0 {
        return Some(event_energy(energy, 0.0, None));
    }
    Some(event_energy(energy, block_chance / hit_types / enemy_skill_time, None))
}

/// The `energy` function of Cast on Dodge. Roll distance scales with the square root of movement
/// speed, and roll time with the inverse square root of movement and roll speed. Energy is gained
/// at each whole metre, and metres left in a roll after a trigger count towards the next one.
pub(super) fn dodge_roll_energy(
    env: &Env,
    actor: &ActorRef,
    meta_data: &Table,
    _energy_mult: f64,
    _max_energy: f64,
    _config: &MetaGemConfig,
    _capacity: Option<f64>,
) -> Option<EventEnergy> {
    let energy = meta_data.opt_num("energyPerMetreDodgeRolling")?;
    let skill_cond = SkillCond::new();
    skill_cond.set("DodgeRolledRecently", true);
    let cfg = ModCfg { skill_cond, ..Default::default() };
    let output = actor.output();
    let (movement_speed, action_speed) = {
        let output = output.borrow();
        (output.get("MovementSpeedMod").unwrap_or(1.0), output.get("ActionSpeedMod").unwrap_or(1.0))
    };
    let roll_speed = mod_mult(&env.mod_db, Some(&cfg), &["DodgeRollSpeed"]) * movement_speed;
    if env.mod_db.flag(None, &["Condition:CannotDodgeRoll"]) || roll_speed <= 0.0 {
        return Some(event_energy(energy, 0.0, None));
    }
    // Roll distance is truncated to 0.1 metres
    let distance = (val(&env.mod_db, "DodgeRollDistance", Some(&cfg)) * movement_speed.sqrt() * 10.0 + 1e-9).floor() / 10.0;
    let metres = (distance + 1e-9).floor();
    let roll_time = val(&env.mod_db, "DodgeRollTime", Some(&cfg)) / roll_speed.sqrt() / action_speed;
    // Assumes rolling continuously
    let rolls_per_second = 1.0 / roll_time;
    let breakdown = actor.breakdown().map(|_| {
        vec![
            fmt(
                "^8(%d whole metres of a %.2fm roll, %.2f rolls per second)",
                &[metres.into(), distance.into(), rolls_per_second.into()],
            ),
            fmt(
                "^8(%.3fs roll time, 1s / sqrt(%.2f roll speed x movement speed) / %.2f action speed)",
                &[roll_time.into(), roll_speed.into(), action_speed.into()],
            ),
        ]
    });
    Some(event_energy(energy, metres * rolls_per_second, breakdown))
}

/// The `energy` function of Cast on Charm Use.
pub(super) fn charm_energy(
    env: &Env,
    _actor: &ActorRef,
    meta_data: &Table,
    _energy_mult: f64,
    _max_energy: f64,
    _config: &MetaGemConfig,
    _capacity: Option<f64>,
) -> Option<EventEnergy> {
    let energy = meta_data.opt_num("energyPerCharmCharge")?;
    let rate = env.mod_db.sum(ModType::Base, None, &["Multiplier:CharmChargesUsedPerSecond"]);
    Some(event_energy(energy, rate, None))
}

/// `getMonsterPower(env)`.
fn get_monster_power(env: &Env) -> f64 {
    env.mod_db
        .override_num(None, &["MonsterPower"])
        .unwrap_or_else(|| env.mod_db.sum(ModType::Base, None, &["MonsterPower"]))
}

/// `unmitigatedDamage(output, kind, skillData)`: hit damage before mitigation, as used for ailments.
fn unmitigated_damage(output: &Output, kind: &str, skill: &SkillRef) -> f64 {
    let main_hand = output.child("MainHand");
    let off_hand = output.child("OffHand");
    if main_hand.is_none() && off_hand.is_none() {
        return sum_damage_types(output, kind);
    }
    let main_hand = main_hand.map_or(0.0, |o| sum_damage_types(&o.borrow(), kind));
    let off_hand = off_hand.map_or(0.0, |o| sum_damage_types(&o.borrow(), kind));
    if main_hand > 0.0 && off_hand > 0.0 && !skill.data_flag("combinesHitsWhenDualWielding") {
        return (main_hand + off_hand) / 2.0;
    }
    main_hand + off_hand
}

/// `calcFreezeRate(hitRate, buildup, frozenTime)`: sustained Freezes per second from evenly spaced
/// hits, with `buildup` the Freeze buildup per hit against the unmodified threshold, in percent. A
/// Frozen target gains no buildup. Each Freeze resets buildup and adds a penalty that lasts its full
/// duration, dividing buildup by 1 + the sum of active penalties.
fn calc_freeze_rate(hit_rate: f64, buildup: f64, frozen_time: f64) -> f64 {
    // The first Freezes, where fewer penalties stack, are skipped to measure the sustained rate
    const SKIPPED_FREEZES: usize = 32;
    const MEASURED_FREEZES: usize = 32;
    let penalty = game_constant("FreezeThresholdModifier") / 100.0;
    let penalty_duration = game_constant("FreezeModifierDuration");
    let mut expiries: VecDeque<f64> = VecDeque::new();
    let (mut hit, mut measure_start) = (0.0, 0.0);
    for freeze in 1..=SKIPPED_FREEZES + MEASURED_FREEZES {
        if freeze == SKIPPED_FREEZES + 1 {
            measure_start = hit;
        }
        expiries.push_back(hit / hit_rate + penalty_duration);
        hit += (frozen_time * hit_rate - 1e-9).ceil().max(1.0);
        let mut total = 0.0;
        loop {
            while expiries.front().is_some_and(|e| e * hit_rate <= hit + 1e-9) {
                expiries.pop_front();
            }
            let per_hit = buildup / (1.0 + penalty * expiries.len() as f64);
            let needed = ((100.0 - total) / per_hit - 1e-9).ceil();
            // Hits before the next penalty expires all use the same threshold
            let available = expiries.front().map_or(f64::INFINITY, |e| (e * hit_rate - hit - 1e-9).ceil());
            if needed <= available {
                hit += needed - 1.0;
                break;
            }
            total += available * per_hit;
            hit += available;
        }
    }
    MEASURED_FREEZES as f64 * hit_rate / (hit - measure_start)
}

fn event_energy(energy: f64, rate: f64, breakdown: Option<Vec<String>>) -> EventEnergy {
    EventEnergy { energy, rate, source: None, breakdown, source_mult: None }
}

/// `sumDamageTypes(output, kind)`.
fn sum_damage_types(output: &Output, kind: &str) -> f64 {
    crate::offence::DMG_TYPES.iter().fold(0.0, |total, t| total + output.num(&format!("{t}{kind}")))
}
