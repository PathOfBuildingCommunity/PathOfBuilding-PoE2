//! `Modules/CalcTriggers.lua`: trigger rates of skills triggered by other skills and by
//! meta gems.

mod default;
mod energy;
mod meta_gems;
mod source;

use pob_core::{SkillType, Value};

use crate::model::{ActorRef, Env, GemRef, SkillRef};
use crate::offence::{SkillCooldown, calc_skill_cooldown};
use default::{TriggerConfig, crit_comparer, default_trigger_handler, elemental_crit_comparer};
use meta_gems::{find_meta_gem_skill, meta_gem_config, meta_gem_trigger_handler};

/// `calcs.triggers(env, actor)`: trigger rates for the actor's main skill.
pub fn triggers(env: &Env, actor: &ActorRef) {
    let Some(main_skill) = actor.main_skill() else { return };
    if main_skill.has_flag(env.is_calcs(), "disable") {
        return;
    }
    if let Some(config) = trigger_config(&main_skill.granted_effect().id) {
        default_trigger_handler(env, actor, &config);
        return;
    }
    // Only Energy based meta gems are handled here. Other triggers such as Blasphemy keep their own flags
    let Some(triggered_by) = main_skill.triggered_by.borrow().clone() else { return };
    if !main_skill.data_flag("energyPerCastTimeMs") {
        return;
    }
    let config = meta_gem_config(&triggered_by.granted_effect.id);
    let meta_skill = find_meta_gem_skill(env, actor);
    if let (Some(config), Some(meta_skill)) = (&config, &meta_skill) {
        meta_gem_trigger_handler(env, actor, meta_skill, config);
        return;
    }
    let trigger_name = meta_skill.as_ref().map_or(&triggered_by.granted_effect.name, |s| &s.granted_effect().name);
    assume_self_cast(&main_skill, format!("{trigger_name} is not supported yet"));
}

/// `calcs.hasTriggerConfig(skill)`: results of these skills depend on other skills, so they
/// can't be cached by their own mods.
pub fn has_trigger_config(skill: &SkillRef) -> bool {
    trigger_config(&skill.granted_effect().id).is_some()
}

/// `configTable[grantedEffect.id]`. Unless the wording excludes them, triggered skills can
/// trigger these. Energy can't be gained from triggered skills.
fn trigger_config(id: &str) -> Option<TriggerConfig> {
    let config = match id {
        // Invoker
        "ElementalExpressionTriggeredPlayer" => TriggerConfig {
            comparer: Some(crit_comparer),
            source_cond: Some(is_melee_attack),
            allow_triggered: true,
            rate_mult: Some(elemental_expression_rate),
            ..Default::default()
        },
        // Stormweaver. There is no storm limit, so storms keep hitting for their whole duration and overlap
        "ElementalStormPlayer" => TriggerConfig {
            comparer: Some(elemental_crit_comparer),
            source_cond: Some(is_spell),
            trigger_overlaps_duration: true,
            allow_triggered: true,
            ..Default::default()
        },
        // Martial Artist. Critical Hits with other Skills
        "HollowResonancePlayer" => TriggerConfig { comparer: Some(crit_comparer), allow_triggered: true, ..Default::default() },
        // Assumes the Buff is active
        "RainOfBladesTriggeredPlayer" => {
            TriggerConfig { source_cond: Some(is_projectile_attack), allow_triggered: true, ..Default::default() }
        }
        // Unique items
        "UniqueBreachLightningBoltPlayer" => {
            TriggerConfig { comparer: Some(crit_comparer), allow_triggered: true, ..Default::default() }
        }
        "UniqueDuskVigilTriggeredBlazingClusterPlayer" => {
            TriggerConfig { source_cond: Some(is_spell), trigger_on_use: true, allow_triggered: true, ..Default::default() }
        }
        "UniqueEarthboundTriggeredSparkPlayer" => TriggerConfig {
            assuming_every_hit_kills: true,
            chance_from_mods: true,
            allow_triggered: true,
            ..Default::default()
        },
        // Support gems
        "TriggeredManaFlarePlayer" => TriggerConfig { from_support: true, comparer: Some(crit_comparer), ..Default::default() },
        // Impending Doom. Curses you cast yourself trigger it when the Cursed enemy is killed
        "DoomBlastPlayer" => {
            TriggerConfig { from_support: true, trigger_on_use: true, assuming_every_hit_kills: true, ..Default::default() }
        }
        // On each enemy Cursed or in the Warcry's area, assuming a single enemy
        "TriggeredDecayingHexPlayer"
        | "TriggeredCorruptingCryPlayer"
        | "TriggeredCorruptingCryTwoPlayer"
        | "TriggeredCorruptingCryThreePlayer" => {
            TriggerConfig { from_support: true, trigger_on_use: true, allow_triggered: true, ..Default::default() }
        }
        // On killing an Ignited, Frozen, Pinned or Electrocuted enemy
        "TriggeredFieryDeathPlayer"
        | "TriggeredLightningDetonateDeadPlayer"
        | "TriggeredSupportFrozenSpiteIceFragmentPlayer"
        | "TriggeredBoneShrapnelPlayer" => TriggerConfig {
            from_support: true,
            assuming_every_hit_kills: true,
            chance_from_mods: true,
            allow_triggered: true,
            ..Default::default()
        },
        // Melee Strike Skills you use yourself
        "TriggeredVolcanicEruptionPlayer" => TriggerConfig { from_support: true, chance_from_mods: true, ..Default::default() },
        "TriggeredFanTheFlamesPlayer" | "TriggeredFanTheFlamesPlayerTwo" => {
            TriggerConfig { from_support: true, chance_from_mods: true, allow_triggered: true, ..Default::default() }
        }
        "TriggeredBrambleslamPlayer" | "TriggeredCraterPlayer" => {
            TriggerConfig { from_support: true, trigger_on_use: true, allow_triggered: true, ..Default::default() }
        }
        _ => return None,
    };
    Some(config)
}

/// `assumeSelfCast(skill, message)`.
fn assume_self_cast(skill: &SkillRef, message: String) {
    skill.set_data("triggered", Value::Nil);
    *skill.info_message.borrow_mut() = Some(message);
    *skill.info_message2.borrow_mut() = Some("DPS reported assuming Self-Cast".into());
    *skill.info_trigger.borrow_mut() = Some(String::new());
}

/// `addTriggerSkillMods(skill, triggerSkill)`: mods a skill that triggers others grants to the
/// skills it triggers, such as from its quality or supports.
fn add_trigger_skill_mods(skill: &SkillRef, trigger_skill: &SkillRef) {
    let source = format!("Skill:{}", trigger_skill.granted_effect().id);
    let values = trigger_skill.skill_mod_list().list(Some(&*trigger_skill.skill_cfg()), &["TriggeredSkillMod"]);
    let mod_list = skill.skill_mod_list();
    for value in values {
        let Some(m) = value.get("mod").as_mod() else { continue };
        let mut m = m.clone();
        m.source.get_or_insert_with(|| source.clone());
        mod_list.add_mod(m);
    }
}

/// `calcSkillCooldown(skill.skillModList, skill.skillCfg, skill.skillData)`.
fn skill_cooldown(skill: &SkillRef) -> SkillCooldown {
    let skill_data = skill.skill_data.borrow().clone();
    calc_skill_cooldown(&skill.skill_mod_list(), &skill.skill_cfg(), &skill_data)
}

/// Lua `==` on two `srcInstance` fields, where both being `nil` compares equal.
fn same_src_instance(a: Option<&GemRef>, b: Option<&GemRef>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => std::rc::Rc::ptr_eq(a, b),
        (None, None) => true,
        _ => false,
    }
}

/// `rateMult` of Elemental Expression: each effect has a chance proportional to its attribute.
fn elemental_expression_rate(env: &Env, actor: &ActorRef) -> Option<(f64, String)> {
    let skill = actor.main_skill()?;
    let effect = &skill.active_effect;
    // `env.mode == "CALCS" and statSetCalcs.statSet or statSet.statSet` falls back to the main
    // stat set when the calcs one has none
    let calcs_stat_set = if env.is_calcs() { effect.stat_set_calcs.borrow().as_ref().and_then(|s| s.stat_set) } else { None };
    let stat_set = calcs_stat_set.or_else(|| effect.stat_set.borrow().as_ref().and_then(|s| s.stat_set))?;
    let label = stat_set.label.as_deref()?;
    let attribute = elemental_expression_attribute(label)?;
    let output = actor.output();
    let output = output.borrow();
    let total = output.num("Str") + output.num("Dex") + output.num("Int");
    let share = if total > 0.0 { output.num(attribute) / total } else { 1.0 / 3.0 };
    Some((share, format!("{label} chance, {attribute} / total attributes")))
}

fn is_melee_attack(skill: &SkillRef) -> bool {
    skill.has_type(SkillType::Melee) && skill.has_type(SkillType::Attack)
}

fn is_spell(skill: &SkillRef) -> bool {
    skill.has_type(SkillType::Spell)
}

fn is_projectile_attack(skill: &SkillRef) -> bool {
    skill.has_type(SkillType::Projectile) && skill.has_type(SkillType::Attack)
}

/// `elementalExpressionAttributes[label]`.
fn elemental_expression_attribute(label: &str) -> Option<&'static str> {
    match label {
        "Fiery Explosion" => Some("Str"),
        "Icy Wave" => Some("Int"),
        "Arcing Bolt" => Some("Dex"),
        _ => None,
    }
}
