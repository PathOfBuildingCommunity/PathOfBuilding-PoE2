//! `calcs.calcFullDPS`: the combined DPS of every skill marked for Full DPS.

use std::collections::BTreeMap;
use std::rc::Rc;

use super::group_override;
use crate::active_skill::get_active_skill_display_name;
use crate::defence::get_active_skill_count;
use crate::model::{ActorRef, CalcBuild, Env, InitEnv, Mode, Override, SkillRef, SpecEnv};
use crate::perform::perform;
use crate::setup::{init_env, reinit_env};

/// A row of `fullDPS.skills`.
#[derive(Clone, Debug, Default)]
pub struct FullDpsSkill {
    pub name: String,
    pub dps: f64,
    pub count: f64,
    pub trigger: Option<String>,
    pub skill_part: Option<String>,
    pub source: Option<String>,
}

/// The `fullDPS` result table.
#[derive(Clone, Debug, Default)]
pub struct FullDps {
    pub combined_dps: f64,
    pub total_dot_dps: f64,
    pub skills: Vec<FullDpsSkill>,
    pub poison_dps: f64,
    pub caustic_ground_dps: f64,
    pub impale_dps: f64,
    pub ignite_dps: f64,
    pub burning_ground_dps: f64,
    pub bleed_dps: f64,
    pub corrupting_blood_dps: f64,
    pub decay_dps: f64,
    pub dot_dps: f64,
    pub culling_multi: f64,
    pub culling_dps: f64,
}

enum Merge {
    Max,
    Add { scaled: bool },
    Cull,
}

const MERGE_STATS: [(&str, &str, Merge); 9] = [
    ("BleedDPS", "bleedDPS", Merge::Max),
    ("CorruptingBloodDPS", "corruptingBloodDPS", Merge::Max),
    ("IgniteDPS", "igniteDPS", Merge::Max),
    ("BurningGroundDPS", "burningGroundDPS", Merge::Max),
    ("PoisonDPS", "poisonDPS", Merge::Max),
    ("CausticGroundDPS", "causticGroundDPS", Merge::Max),
    ("ImpaleDPS", "impaleDPS", Merge::Add { scaled: true }),
    ("DecayDPS", "decayDPS", Merge::Add { scaled: false }),
    ("CullMultiplier", "cullingMulti", Merge::Cull),
];

impl FullDps {
    fn stat_mut(&mut self, target: &str) -> &mut f64 {
        match target {
            "bleedDPS" => &mut self.bleed_dps,
            "corruptingBloodDPS" => &mut self.corrupting_blood_dps,
            "igniteDPS" => &mut self.ignite_dps,
            "burningGroundDPS" => &mut self.burning_ground_dps,
            "poisonDPS" => &mut self.poison_dps,
            "causticGroundDPS" => &mut self.caustic_ground_dps,
            "impaleDPS" => &mut self.impale_dps,
            "decayDPS" => &mut self.decay_dps,
            _ => &mut self.culling_multi,
        }
    }
}

/// One actor's harvested outputs in a Full DPS pass.
struct PassActor {
    actor: ActorRef,
    name: String,
    count: f64,
    trigger: Option<String>,
    skill_part: Option<String>,
    dot_scale: f64,
}

/// `calcs.calcFullDPS(build, mode, override, specEnv)`. The Lua per-skill result cache only
/// avoids work and does not change the result, so it is not ported.
pub fn calc_full_dps(build: &Rc<CalcBuild>, mode: Mode, over: &Override, spec_env: Option<&SpecEnv>) -> FullDps {
    let init = init_env(build, mode, over.clone(), spec_env);
    let mut cached = cached_dbs(&init);
    let mut full_env = Rc::new(init.env);
    // The Lua initEnv stores the tabulated extra jewel functions on the caller's override.
    let over = &Override { extra_jewel_funcs: full_env.over.borrow().extra_jewel_funcs.clone(), ..over.clone() };
    if mode == Mode::Calculator {
        let cache = spec_env.and_then(|s| s.trigger_source_cache.clone()).unwrap_or_default();
        *full_env.trigger_source_cache.borrow_mut() = Some(cache);
    }
    let mut full = FullDps::default();
    let mut sources: BTreeMap<&'static str, String> = BTreeMap::new();
    let initial_skills = full_env.player.active_skills();
    for (index, source_skill) in initial_skills.iter().enumerate() {
        let Some(group) = source_skill.socket_group.clone() else { continue };
        if !group.borrow().include_in_full_dps {
            continue;
        }
        let group_set = group.borrow().using_skill_set.unwrap_or(1);
        let mut skill_env = full_env.clone();
        if group_set != full_env.weapon_set.get() {
            let paired = full_env.weapon_set_envs.borrow().as_ref().and_then(|e| e.get(&group_set).cloned());
            skill_env = paired.unwrap_or_else(|| Rc::new(init_env(build, mode, group_override(build, over, &group), None).env));
            *skill_env.trigger_source_cache.borrow_mut() = full_env.trigger_source_cache.borrow().clone();
        }
        let skill = find_active_skill_in_env(&skill_env, source_skill).unwrap_or_else(|| source_skill.clone());
        let (mut count, enabled) = get_active_skill_count(&skill);
        if !enabled {
            continue;
        }
        *skill_env.player.main_skill.borrow_mut() = Some(skill.clone());
        perform(&skill_env, true);
        let name = get_active_skill_display_name(&skill);
        let dot_can_stack = skill.active_effect.stat_set.borrow().as_ref().is_some_and(|s| s.skill_flags.borrow().has("DotCanStack"));
        let mut actors = Vec::new();
        let minion = skill.minion().or_else(|| skill_env.minion());
        if let Some(minion) = &minion {
            let prefix = minion.minion_data().map(|m| format!("{}: ", m.name)).unwrap_or_default();
            actors.push(PassActor {
                actor: minion.clone(),
                name: name.clone(),
                count,
                trigger: skill.info_trigger.borrow().clone(),
                skill_part: Some(prefix + skill.skill_part_name.borrow().as_deref().unwrap_or("")),
                dot_scale: 1.0,
            });
            if skill.active_effect.granted_effect.name == "Absolution" && skill_env.mod_db.flag(None, &["Condition:AbsolutionSkillDamageCountedOnce"]) {
                count = 1.0;
                *skill.info_message2.borrow_mut() = Some("Skill Damage".into());
            }
        }
        let minion_contributed = minion.as_ref().is_some_and(|m| m.output().borrow().get("TotalDPS").is_some_and(|v| v > 0.0));
        let skill_part = if minion_contributed { skill.info_message2.borrow().clone() } else { skill.skill_part_name.borrow().clone() };
        actors.push(PassActor {
            actor: skill_env.player.clone(),
            name: name.clone(),
            count,
            trigger: skill.info_trigger.borrow().clone(),
            skill_part,
            dot_scale: if dot_can_stack { count } else { 1.0 },
        });
        merge_pass(&mut full, &mut sources, &actors);

        let next = initial_skills[index + 1..].iter().find(|s| s.socket_group.as_ref().is_some_and(|g| g.borrow().include_in_full_dps));
        if let Some(next) = next {
            let next_group = next.socket_group.clone().expect("filtered on socket group");
            let paired_pass = !Rc::ptr_eq(&skill_env, &full_env) && full_env.weapon_set_envs.borrow().is_some();
            let fresh = paired_pass || next_group.borrow().using_skill_set != Some(full_env.weapon_set.get());
            if fresh {
                let init = init_env(build, mode, group_override(build, over, &next_group), None);
                cached = cached_dbs(&init);
                full_env = Rc::new(init.env);
            } else {
                reinit_env(&full_env, over, &cached);
            }
        }
    }
    add_ailment_rows(&mut full, &sources);
    full
}

/// The base databases an `initEnv` returned, for reinitialising its environment.
fn cached_dbs(init: &InitEnv) -> SpecEnv {
    SpecEnv {
        cached_player_db: init.cached_player_db.clone(),
        cached_enemy_db: init.cached_enemy_db.clone(),
        cached_minion_db: init.cached_minion_db.clone(),
        ..Default::default()
    }
}

/// `findActiveSkillInEnv(env, sourceSkill)`.
fn find_active_skill_in_env(env: &Env, source: &SkillRef) -> Option<SkillRef> {
    env.player.active_skills().into_iter().find(|candidate| {
        let same_group = match (&candidate.socket_group, &source.socket_group) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        let same_src = match (&candidate.active_effect.src_instance, &source.active_effect.src_instance) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        same_group && same_src && candidate.active_effect.granted_effect.id == source.active_effect.granted_effect.id
    })
}

/// `mergeFullDPSPass(fullDPS, sources, pass)`.
fn merge_pass(full: &mut FullDps, sources: &mut BTreeMap<&'static str, String>, actors: &[PassActor]) {
    for pass in actors {
        let output = pass.actor.output();
        let out = output.borrow();
        if let Some(total) = out.get("TotalDPS").filter(|v| *v > 0.0) {
            full.skills.push(FullDpsSkill {
                name: pass.name.clone(),
                dps: total,
                count: pass.count,
                trigger: pass.trigger.clone(),
                skill_part: pass.skill_part.clone(),
                source: None,
            });
            full.combined_dps += total * pass.count;
        }
        for (key, target, merge) in &MERGE_STATS {
            let Some(value) = out.get(key) else { continue };
            let current = full.stat_mut(target);
            match merge {
                Merge::Max if value > *current => {
                    *current = value;
                    sources.insert(target, pass.name.clone());
                }
                Merge::Add { scaled } if value > 0.0 => *current += value * if *scaled { pass.count } else { 1.0 },
                Merge::Cull if value > 1.0 && value > *current => *current = value,
                _ => {}
            }
        }
        if let Some(dot) = out.get("TotalDot").filter(|v| *v > 0.0) {
            full.dot_dps += dot * pass.dot_scale;
        }
    }
}

/// The "Best <ailment> DPS" and "Full ... DPS" rows and the combined totals.
fn add_ailment_rows(full: &mut FullDps, sources: &BTreeMap<&'static str, String>) {
    full.total_dot_dps = 0.0;
    let best = [
        ("Best Bleed DPS", "bleedDPS", full.bleed_dps),
        ("Best Corr. Blood DPS", "corruptingBloodDPS", full.corrupting_blood_dps),
        ("Best Ignite DPS", "igniteDPS", full.ignite_dps),
        ("Best Burning Ground DPS", "burningGroundDPS", full.burning_ground_dps),
        ("Best Poison DPS", "poisonDPS", full.poison_dps),
        ("Best Caustic Ground DPS", "causticGroundDPS", full.caustic_ground_dps),
    ];
    for (name, key, dps) in best {
        if dps > 0.0 {
            full.skills.push(row(name, dps, Some(sources.get(key).cloned().unwrap_or_default())));
            full.total_dot_dps += dps;
        }
    }
    if full.impale_dps > 0.0 {
        full.skills.push(row("Full Impale DPS", full.impale_dps, None));
        full.combined_dps += full.impale_dps;
    }
    for (name, dps) in [("Full Decay DPS", full.decay_dps), ("Full DoT DPS", full.dot_dps)] {
        if dps > 0.0 {
            full.skills.push(row(name, dps, None));
            full.total_dot_dps += dps;
        }
    }
    full.total_dot_dps = full.total_dot_dps.min(pob_data::global().misc_num("DotDpsCap"));
    full.combined_dps += full.total_dot_dps;
    if full.culling_multi > 0.0 {
        full.culling_dps = full.combined_dps * (full.culling_multi - 1.0);
        full.skills.push(row("Full Culling DPS", full.culling_dps, None));
        full.combined_dps += full.culling_dps;
    }
}

fn row(name: &str, dps: f64, source: Option<String>) -> FullDpsSkill {
    FullDpsSkill { name: name.into(), dps, count: 1.0, source, ..Default::default() }
}
