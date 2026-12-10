//! Port of `Modules/Calcs.lua`: the entry points that build environments and run the
//! calculation passes.

mod cache;
mod full_dps;
mod used;

use std::collections::BTreeMap;
use std::rc::Rc;

use pob_core::{ModType, Table, Value};

pub use cache::{
    CachedSkillData, RadiusJewelCache, RadiusJewelData, cache_data, cache_skill_uuid, cached_data, radius_jewel_data,
    set_radius_jewel_data, wipe_global_cache,
};
pub use full_dps::{FullDps, FullDpsSkill, calc_full_dps};
pub use used::collect_used_tables;

use crate::model::{CalcBuild, Env, GroupRef, Mode, OutputRef, Override, SkillRef, SpecEnv, TriggerSourceCache};
use crate::mod_store::{ModCfg, StoreRef};
use crate::perform::perform;
use crate::setup::init_env;

/// `getSocketGroupOverride(build, override, socketGroup)`.
pub fn group_override(build: &CalcBuild, over: &Override, group: &GroupRef) -> Override {
    let mut out = over.clone();
    out.weapon_set = group.borrow().using_skill_set;
    out.main_socket_group = build.skills_tab.borrow().index_of(group);
    out
}

/// `calcs.buildOutput(build, mode)`: the main skill's environment with Full DPS and the
/// mode's extra outputs.
pub fn build_output(build: &Rc<CalcBuild>, mode: Mode) -> Rc<Env> {
    let init = init_env(build, mode, Override::default(), None);
    let env = Rc::new(init.env);
    perform(&env, false);
    let spec_env = SpecEnv {
        cached_player_db: init.cached_player_db,
        cached_enemy_db: init.cached_enemy_db,
        cached_minion_db: init.cached_minion_db,
        env: None,
        accelerate: Default::default(),
        trigger_source_cache: None,
    };
    let full = calc_full_dps(build, Mode::Calculator, &Override::default(), Some(&spec_env));
    set_full_dps_outputs(&env.player.output(), &full);
    match mode {
        Mode::Main => build_main_outputs(&env),
        Mode::Calcs => build_calcs_lists(&env),
        Mode::Calculator => {}
    }
    env
}

fn set_full_dps_outputs(output: &OutputRef, full: &FullDps) {
    let mut out = output.borrow_mut();
    out.set("SkillDPS", full_dps_skills_value(full));
    out.set("FullDPS", full.combined_dps);
    out.set("FullDotDPS", full.total_dot_dps);
}

fn full_dps_skills_value(full: &FullDps) -> Value {
    let rows = full.skills.iter().map(|s| {
        let mut row = Table::new();
        row.set("name", s.name.clone());
        row.set("dps", s.dps);
        row.set("count", s.count);
        row.set("trigger", s.trigger.clone());
        row.set("skillPart", s.skill_part.clone());
        row.set("source", s.source.clone());
        Value::Table(Box::new(row))
    });
    Value::list(rows)
}

/// MAIN mode: cost warnings from cached skill passes, passive tree summaries and the
/// `*Used` tables.
fn build_main_outputs(env: &Rc<Env>) {
    for skill in env.player.active_skills() {
        let uuid = cache_skill_uuid(&skill, env);
        let deferred = skill.socket_group.as_ref().is_some_and(|g| {
            let g = g.borrow();
            g.source.as_deref() == Some("Default Attack") && g.gem_list.len() == 1 && !g.include_in_full_dps && g.using_skill_set != Some(env.weapon_set.get())
        });
        if !deferred && cached_data(env.mode, &uuid).is_none() {
            build_active_skill(env, env.mode, &skill, Some(uuid.clone()), &[]);
        }
        let blasphemy = skill.triggered_by.borrow().as_ref().is_some_and(|t| t.granted_effect.id == "SupportBlasphemyPlayer");
        if let (Some(cached), false) = (cached_data(env.mode, &uuid), blasphemy) {
            add_cost_warnings(env, &skill, &cached);
        }
    }
    // Mods with stat tags read the output while they are summed, so each value is summed
    // before the output is borrowed to store it.
    let output = env.player.output();
    let set = |key: &str, value: f64| output.borrow_mut().set(key, value);
    let db = &env.mod_db;
    set("ExtraPoints", db.sum(ModType::Base, None, &["ExtraPoints"]));
    set("WeaponSetPassivePoints", db.sum(ModType::Base, None, &["WeaponSetPassivePoints"]));
    set("PassivePointsToWeaponSetPoints", db.sum(ModType::Base, None, &["PassivePointsToWeaponSetPoints"]));
    let spec_cfg = ModCfg::source("Tree");
    set("Spec:LifeInc", db.sum(ModType::Inc, None, &["Life"]));
    set("Spec:ManaInc", db.sum(ModType::Inc, Some(&spec_cfg), &["Mana"]));
    set("Spec:ArmourInc", db.sum(ModType::Inc, Some(&spec_cfg), &["Armour", "ArmourAndEvasion"]));
    set("Spec:EvasionInc", db.sum(ModType::Inc, Some(&spec_cfg), &["Evasion", "ArmourAndEvasion"]));
    set("Spec:EnergyShieldInc", db.sum(ModType::Inc, Some(&spec_cfg), &["EnergyShield"]));
    *env.used.borrow_mut() = Some(collect_used_tables(env));
}

/// The `<Cost>Warning` outputs when a skill's cost exceeds the available pool.
fn add_cost_warnings(env: &Env, skill: &SkillRef, cached: &CachedSkillData) {
    // The main skill's cached environment is `env` itself, so the cached costs are read
    // before the output is borrowed mutably.
    let cached_costs: BTreeMap<&str, f64> = {
        let cached_output = cached.env.player.output();
        let cached_out = cached_output.borrow();
        ["LifeCost", "ManaCost", "RageCost", "WardCost", "ESCost", "LifePercentCost", "ManaPercentCost"]
            .into_iter()
            .filter_map(|cost| cached_out.get(cost).map(|v| (cost, v)))
            .collect()
    };
    let es_protects_mana = env.mod_db.flag(None, &["EnergyShieldProtectsMana"]);
    let eternal_life = env.mod_db.flag(None, &["EternalLife"]);
    let output = env.player.output();
    let mut out = output.borrow_mut();
    out.set_flag("EnergyShieldProtectsMana", es_protects_mana);
    let skill_name = skill.active_effect.granted_effect.name.clone();
    let is_main = env.player.main_skill().is_some_and(|m| m.active_effect.granted_effect.name == skill_name);
    for (pool, cost) in [("LifeUnreserved", "LifeCost"), ("ManaUnreserved", "ManaCost"), ("Rage", "RageCost"), ("Ward", "WardCost"), ("EnergyShield", "ESCost")] {
        let Some(&cached_cost) = cached_costs.get(cost) else { continue };
        let protect = if es_protects_mana && cost == "ManaCost" { out.num("EnergyShield") } else { 0.0 };
        let total_pool = protect + out.num(pool);
        if total_pool < cached_cost {
            let raw_pool = pool.trim_end_matches("Unreserved");
            let reservation = cached.env.player.main_skill().and_then(|m| m.data_num(&format!("{raw_pool}ReservedPercent")));
            let short = reservation.is_none_or(|r| total_pool + (out.num(raw_pool) * r / 100.0).ceil() < cached_cost);
            if short {
                if is_main {
                    out.set(format!("{cost}Warning"), true);
                }
                push_list(&mut out, &format!("{cost}WarningList"), &skill_name);
            }
        }
        if out.flag("EternalLifeWarning") {
            continue;
        }
        // `Flag(...) and ...` is nil without the flag and false when a later test fails.
        let eternal = eternal_life
            .then(|| Value::Bool(cost == "LifeCost" && cached_cost > 0.0 && out.num("EnergyShieldRecoveryCap") > 0.0));
        out.set("EternalLifeWarning", eternal.unwrap_or(Value::Nil));
    }
    for (pool, cost) in [("LifeUnreservedPercent", "LifePercentCost"), ("ManaUnreservedPercent", "ManaPercentCost")] {
        let Some(&cached_cost) = cached_costs.get(cost) else { continue };
        if out.num(pool) < cached_cost {
            push_list(&mut out, &format!("{cost}PercentCostWarningList"), &skill_name);
        }
    }
}

fn push_list(out: &mut crate::model::Output, key: &str, item: &str) {
    let mut list = out.value(key).as_table().cloned().unwrap_or_default();
    list.seq.push(Value::Str(item.to_string()));
    out.set(key, Value::Table(Box::new(list)));
}

/// CALCS mode: the buff, combat and curse summaries and the skill buff/debuff breakdowns.
fn build_calcs_lists(env: &Env) {
    let output = env.player.output();
    let used_multipliers = collect_used_tables(env).multipliers_used;
    let mut combat: Vec<String> = Vec::new();
    {
        let out = output.borrow();
        let mut charges = |key: &str, label: &str, shown: bool| {
            if shown {
                combat.push(format!("{} {label}", out.num(key) as i64));
            }
        };
        for (key, label) in [
            ("PowerCharges", "Power Charges"),
            ("AbsorptionCharges", "Absorption Charges"),
            ("FrenzyCharges", "Frenzy Charges"),
            ("AfflictionCharges", "Affliction Charges"),
            ("EnduranceCharges", "Endurance Charges"),
            ("BrutalCharges", "Brutal Charges"),
            ("SiphoningCharges", "Siphoning Charges"),
            ("ChallengerCharges", "Challenger Charges"),
            ("BlitzCharges", "Blitz Charges"),
        ] {
            charges(key, label, out.num(key) > 0.0);
        }
        charges("InspirationCharges", "Inspiration Charges", used_multipliers.contains_key("InspirationCharge"));
        charges("GhostShrouds", "Ghost Shrouds", out.num("GhostShrouds") > 0.0);
        charges("CrabBarriers", "Crab Barriers", out.num("CrabBarriers") > 0.0);
        charges("BloodCharges", "Blood Charges", used_multipliers.contains_key("BloodCharge"));
        charges("SpiritCharges", "Spirit Charges", used_multipliers.contains_key("SpiritCharge"));
    }
    let main_cruelty = env.player.main_skill().and_then(|s| s.base_skill_mod_list()).is_some_and(|l| l.flag(None, &["Cruelty"]));
    if main_cruelty {
        combat.push("Cruelty".into());
    }
    add_flag_names(&env.mod_db, &mut combat, &[
        ("Fortify", "Fortify"),
        ("Onslaught", "Onslaught"),
        ("UnholyMight", "Unholy Might"),
        ("ChaoticMight", "Chaotic Might"),
        ("Tailwind", "Tailwind"),
        ("Adrenaline", "Adrenaline"),
        ("AlchemistsGenius", "Alchemist's Genius"),
        ("HerEmbrace", "Her Embrace"),
        ("LesserMassiveShrine", "Lesser Massive Shrine"),
        ("LesserBrutalShrine", "Lesser Brutal Shrine"),
        ("DiamondShrine", "Diamond Shrine"),
        ("MassiveShrine", "Massive Shrine"),
        ("Elusive", "Elusive"),
    ]);
    let perform = env.perform.borrow();
    let buffs: Vec<String> = perform.buffs.keys().cloned().collect();
    let skill_buffs = evaluated_mods(&env.mod_db, perform.buffs.values().flatten());
    let mut curses: Vec<String> = perform.debuffs.keys().cloned().collect();
    let debuff_mods = perform.debuffs.values().flat_map(|list| list.mods());
    let slot_mods = perform.curse_slots.iter().flat_map(|slot| slot.mod_list.iter().flatten().cloned());
    let skill_debuffs = evaluated_mods(&env.enemy_db, debuff_mods.chain(slot_mods).collect::<Vec<_>>().iter());
    for (i, name) in curses.clone().iter().enumerate() {
        let stacks = perform.debuffs[name].sum(ModType::Base, None, &[&format!("Multiplier:{name}Stack")]);
        if stacks > 0.0 {
            curses[i] = format!("{name} ({} stack{})", pob_core::lua_fmt::num_to_string(stacks), if stacks > 1.0 { "s" } else { "" });
        }
    }
    curses.extend(perform.curse_slots.iter().map(|s| s.name.clone()));
    if let Some(breakdown) = env.player.breakdown() {
        let mut breakdown = breakdown.borrow_mut();
        breakdown.set("SkillBuffs", Table::new().with("modList", skill_buffs));
        breakdown.set("SkillDebuffs", Table::new().with("modList", skill_debuffs.clone()));
    }
    {
        let mut out = output.borrow_mut();
        out.set("BuffList", buffs.join(", "));
        out.set("CombatList", combat.join(", "));
        out.set("CurseList", curses.join(", "));
    }
    let Some(minion) = env.minion() else { return };
    let minion_output = minion.output();
    let mut combat: Vec<String> = Vec::new();
    {
        let out = minion_output.borrow();
        for (key, label) in [("PowerCharges", "Power Charges"), ("FrenzyCharges", "Frenzy Charges"), ("EnduranceCharges", "Endurance Charges")] {
            if out.num(key) > 0.0 {
                combat.push(format!("{} {label}", out.num(key) as i64));
            }
        }
    }
    add_flag_names(&minion.mod_db(), &mut combat, &[
        ("Fortify", "Fortify"),
        ("Onslaught", "Onslaught"),
        ("UnholyMight", "Unholy Might"),
        ("ChaoticMight", "Chaotic Might"),
        ("Tailwind", "Tailwind"),
        ("DiamondShrine", "Diamond Shrine"),
        ("MassiveShrine", "Massive Shrine"),
    ]);
    let minion_buffs: Vec<String> = perform.minion_buffs.keys().cloned().collect();
    if let Some(breakdown) = minion.breakdown() {
        let mut breakdown = breakdown.borrow_mut();
        breakdown.set("SkillBuffs", Table::new().with("modList", evaluated_mods(&minion.mod_db(), perform.minion_buffs.values().flatten())));
        breakdown.set("SkillDebuffs", Table::new().with("modList", skill_debuffs));
    }
    let mut out = minion_output.borrow_mut();
    out.set("BuffList", minion_buffs.join(", "));
    out.set("CombatList", combat.join(", "));
    out.set("CurseList", curses.join(", "));
}

/// `{ mod = mod, value = db:EvalMod(mod) }` rows for the mods that apply with a non-zero value.
fn evaluated_mods<'a>(db: &StoreRef, mods: impl Iterator<Item = &'a crate::mod_store::ModRef>) -> Table {
    let mut rows = Table::new();
    for m in mods {
        let value = db.eval_mod(m, None, None);
        if value.is_nil() || value.as_num() == Some(0.0) || value == Value::Bool(false) {
            continue;
        }
        rows.push(Table::new().with("mod", Value::Mod(Box::new((**m).clone()))).with("value", value));
    }
    rows
}

fn add_flag_names(db: &StoreRef, out: &mut Vec<String>, flags: &[(&str, &str)]) {
    for (flag, label) in flags {
        if db.flag(None, &[flag]) {
            out.push((*label).to_string());
        }
    }
}

/// `calcs.buildActiveSkill(env, mode, skill, targetUUID, limitedProcessingFlags)`: runs
/// `perform` for one skill in its own environment.
pub fn build_active_skill(env: &Env, mode: Mode, skill: &SkillRef, target_uuid: Option<String>, limited: &[String]) {
    let over = env.over.borrow().clone();
    let skill_over = skill.socket_group.as_ref().map_or_else(|| over.clone(), |g| group_override(&env.build, &over, g));
    let full_env = Rc::new(init_env(&env.build, mode, skill_over, None).env);
    full_env.build_breakdown.set(false);
    {
        let mut limited_skills = full_env.limited_skills.borrow_mut();
        limited_skills.extend(env.limited_skills.borrow().iter().cloned());
        limited_skills.extend(limited.iter().cloned());
    }
    let target = target_uuid.unwrap_or_else(|| cache_skill_uuid(skill, env));
    let found = full_env.player.active_skills().into_iter().find(|s| cache_skill_uuid(s, &full_env) == target);
    if let Some(found) = found {
        *full_env.player.main_skill.borrow_mut() = Some(found);
        perform(&full_env, true);
    }
}

/// `calcs.getMiscCalculator(build)`: a calculator for comparing overrides against the
/// base build.
pub struct MiscCalculator {
    build: Rc<CalcBuild>,
    spec_env: SpecEnv,
    used_full_dps: bool,
    pub base_output: OutputRef,
}

impl MiscCalculator {
    pub fn new(build: &Rc<CalcBuild>) -> Self {
        let init = init_env(build, Mode::Calculator, Override::default(), None);
        let env = Rc::new(init.env);
        perform(&env, false);
        let spec_env = SpecEnv {
            cached_player_db: init.cached_player_db,
            cached_enemy_db: init.cached_enemy_db,
            cached_minion_db: init.cached_minion_db,
            env: None,
            accelerate: Default::default(),
            trigger_source_cache: None,
        };
        let full = calc_full_dps(build, Mode::Calculator, &Override::default(), Some(&spec_env));
        let used_full_dps = !full.skills.is_empty();
        if used_full_dps {
            set_full_dps_outputs(&env.player.output(), &full);
        }
        Self { build: build.clone(), spec_env, used_full_dps, base_output: env.player.output() }
    }

    /// The calculator function: the outputs of the build with `over` applied.
    pub fn calc(&self, over: &Override, use_full_dps: Option<bool>) -> OutputRef {
        self.calc_skip_ehp(over, use_full_dps, false)
    }

    /// The calculator function with its `skipEHP` argument: without the EHP and maximum hit
    /// estimations, so their outputs are absent.
    pub fn calc_skip_ehp(&self, over: &Override, use_full_dps: Option<bool>, skip_ehp: bool) -> OutputRef {
        let env = Rc::new(init_env(&self.build, Mode::Calculator, over.clone(), None).env);
        let trigger_source_cache = TriggerSourceCache::default();
        *env.trigger_source_cache.borrow_mut() = Some(trigger_source_cache.clone());
        perform(&env, skip_ehp);
        if use_full_dps != Some(false) && self.used_full_dps {
            let spec_env = SpecEnv {
                cached_player_db: self.spec_env.cached_player_db.clone(),
                cached_enemy_db: self.spec_env.cached_enemy_db.clone(),
                cached_minion_db: self.spec_env.cached_minion_db.clone(),
                env: None,
                accelerate: self.spec_env.accelerate,
                trigger_source_cache: Some(trigger_source_cache),
            };
            let full = calc_full_dps(&self.build, Mode::Calculator, over, Some(&spec_env));
            set_full_dps_outputs(&env.player.output(), &full);
        }
        env.player.output()
    }

    /// The `fastCalcOptions.fullDPSOnly` path: only the Full DPS roll-up, as
    /// `{ SkillDPS, FullDPS, FullDotDPS }`. Lua takes it only when the base pass used Full DPS.
    pub fn full_dps_only(&self, over: &Override) -> Table {
        let full = calc_full_dps(&self.build, Mode::Calculator, over, Some(&self.spec_env));
        let mut out = Table::new();
        out.set("SkillDPS", full_dps_skills_value(&full));
        out.set("FullDPS", full.combined_dps);
        out.set("FullDotDPS", full.total_dot_dps);
        out
    }
}
