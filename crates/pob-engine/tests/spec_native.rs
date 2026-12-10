//! Spec cases whose Lua body changes calculation objects in place (`modDB:NewMod` on a
//! finished environment, standalone mod lists), so they can't run through `spec_harness`;
//! they are ported here against the Rust objects directly.

use std::sync::{Mutex, MutexGuard, OnceLock};

use pob_calc::ModStore;
use pob_calc::model::Mode;
use pob_core::{Mod, ModType, Table, Value, tag};
use pob_oracle::Oracle;

static ORACLE: OnceLock<Mutex<Oracle>> = OnceLock::new();

/// `TestDefence_spec.lua` "converts total energy shield modifiers to mana".
#[test]
fn defence_converts_total_energy_shield_modifiers_to_mana() {
    let xml = saved_build(
        r#"build.configTab.input.customMods = "Convert 100% of maximum Energy Shield to maximum Mana\n100% increased maximum Mana"
        build.configTab:BuildModList()
        runCallback("OnFrame")"#,
    );
    let build = pob_engine::load_build(&xml).unwrap();
    let env = pob_calc::calcs::build_output(&build, Mode::Main);
    let player = env.player.clone();
    let mana_without_total_energy_shield = player.output().borrow().num("Mana");

    player.mod_db().add_mod(Mod::new("EnergyShieldTotal", ModType::Base, 100.0).with_source("Test"));
    *player.output.borrow_mut() = None;
    pob_calc::defence::defence(&env, &player);

    let output = player.output();
    let output = output.borrow();
    assert_eq!(output.num("EnergyShield"), 0.0);
    assert_eq!(player.mod_db().sum(ModType::Base, None, &["ExtraMana"]), 0.0);
    assert_eq!(player.mod_db().sum(ModType::Base, None, &["ManaTotal"]), 100.0);
    assert_eq!(output.num("Mana"), mana_without_total_energy_shield + 100.0);
}

/// `TestSkills_spec.lua` "evaluates GemTag mod tags against active skill gem tags". The
/// Lua cfg's `skillGem = { tags = { <tag> = true } }` is a gem with that one tag.
#[test]
fn skills_evaluates_gem_tag_mod_tags_against_active_skill_gem_tags() {
    let build = pob_engine::load_build(&saved_build("runCallback(\"OnFrame\")")).unwrap();
    let env = pob_calc::calcs::build_output(&build, Mode::Main);
    let mod_db = &env.mod_db;
    let mut elemental = Table::new();
    elemental.seq = vec![Value::from("Cold"), Value::from("Lightning")];
    mod_db.add_mod(Mod::new("Damage", ModType::Inc, 10.0).with_source("Test Fire GemTag").with_tag(tag!(GemTag, gemTag = "Fire")));
    mod_db.add_mod(Mod::new("Damage", ModType::Inc, 20.0).with_source("Test Elemental GemTagList").with_tag(tag!(GemTag, gemTagList = elemental)));
    mod_db.add_mod(Mod::new("Damage", ModType::Inc, 40.0).with_source("Test Not Minion GemTag").with_tag(tag!(GemTag, gemTag = "Minion", neg = true)));

    let template = pob_data::global().gems.values().next().unwrap();
    let with_gem_tag = |tag: &str| {
        let mut gem = template.clone();
        gem.tags = [tag.to_string()].into_iter().collect();
        let cfg = pob_calc::ModCfg { skill_gem: Some(Box::leak(Box::new(gem))), ..Default::default() };
        mod_db.sum(ModType::Inc, Some(&cfg), &["Damage"])
    };
    assert_eq!(with_gem_tag("fire"), 50.0);
    assert_eq!(with_gem_tag("cold"), 60.0);
    assert_eq!(with_gem_tag("minion"), 0.0);
}

/// `TestItemMods_spec.lua` "negative limit mods after scaling".
#[test]
fn item_mods_negative_limit_mods_after_scaling() {
    let base = ModStore::new_list(None);
    base.add_mod(
        Mod::new("EnemyAilmentThreshold", ModType::Inc, -35.0).with_source("Test").with_tag(tag!(Limit, limit = 90.0, neg = true)),
    );
    let scaled = ModStore::new_list(None);
    scaled.scale_add_list(&base.mods(), 4.0, false);
    assert_eq!(scaled.sum(ModType::Inc, None, &["EnemyAilmentThreshold"]), -90.0);
}

/// `TestSkills_spec.lua` "Keeps Virtuous armour scaling during Full DPS loop": a CALCULATOR
/// environment with spec-added Armour and Damage per Armour mods, then one built from the
/// cached databases with every acceleration flag, give the same Armour and DPS.
#[test]
fn skills_keeps_virtuous_armour_scaling_during_full_dps_loop() {
    let lua = lua_case(
        r#"newBuild()
        build.itemsTab:CreateDisplayItemFromRaw("New Item\nRazor Quarterstaff\nQuality: 0")
        build.itemsTab:AddDisplayItem()
        build.skillsTab:PasteSocketGroup("Virtuous Barrier 20/0  1")
        build.skillsTab:PasteSocketGroup("Falling Thunder 20/0  1")
        build.skillsTab:PasteSocketGroup("Quarterstaff Strike 20/0  1")
        build.mainSocketGroup = 3
        runCallback("OnFrame")
        local calcs = LoadModule("Modules/Calcs")
        local function addMods(env)
            env.modDB:NewMod("Armour", "BASE", 1000, "Test Armour")
            env.modDB:NewMod("Damage", "INC", 10, "Test Armour Damage", ModFlag.Attack, 0, { type = "PerStat", stat = "Armour", div = 1 })
        end
        local env, cachedPlayerDB, cachedEnemyDB, cachedMinionDB = calcs.initEnv(build, "CALCULATOR")
        addMods(env)
        calcs.perform(env)
        local normal = { armour = env.player.output.Armour, dps = env.player.output.TotalDPS }
        env = calcs.initEnv(build, "CALCULATOR", {}, {
            cachedPlayerDB = cachedPlayerDB, cachedEnemyDB = cachedEnemyDB, cachedMinionDB = cachedMinionDB, env = env,
            accelerate = { nodeAlloc = true, requirementsItems = true, requirementsGems = true, skills = true, everything = true },
        })
        addMods(env)
        calcs.perform(env)
        return { xml = build:SaveDB("spec"), normal = normal, accelerated = { armour = env.player.output.Armour, dps = env.player.output.TotalDPS } }"#,
    );
    let build = pob_engine::load_build(lua["xml"].as_str().unwrap()).unwrap();
    pob_calc::calcs::build_output(&build, Mode::Main);
    let add_mods = |env: &pob_calc::model::Env| {
        env.mod_db.add_mod(Mod::new("Armour", ModType::Base, 1000.0).with_source("Test Armour"));
        env.mod_db.add_mod(
            Mod::new("Damage", ModType::Inc, 10.0)
                .with_source("Test Armour Damage")
                .with_flags(pob_core::ModFlag::Attack)
                .with_tag(tag!(PerStat, stat = "Armour", div = 1.0)),
        );
    };
    let init = pob_calc::setup::init_env(&build, Mode::Calculator, Default::default(), None);
    let env = std::rc::Rc::new(init.env);
    add_mods(&env);
    pob_calc::perform::perform(&env, false);
    let (normal_armour, normal_dps) = armour_and_dps(&env);
    assert_eq!(normal_armour, 1200.0);
    assert!(normal_dps > 0.0);
    assert_eq!(normal_armour, lua["normal"]["armour"].as_f64().unwrap());
    assert_near(normal_dps, lua["normal"]["dps"].as_f64().unwrap(), "normal TotalDPS");

    let spec_env = pob_calc::model::SpecEnv {
        cached_player_db: init.cached_player_db,
        cached_enemy_db: init.cached_enemy_db,
        cached_minion_db: init.cached_minion_db,
        accelerate: pob_calc::model::Accelerate { node_alloc: true, requirements_items: true, requirements_gems: true, skills: true, everything: true },
        ..Default::default()
    };
    let env = std::rc::Rc::new(pob_calc::setup::init_env(&build, Mode::Calculator, Default::default(), Some(&spec_env)).env);
    add_mods(&env);
    pob_calc::perform::perform(&env, false);
    let (armour, dps) = armour_and_dps(&env);
    assert_eq!(armour, normal_armour);
    assert!((dps - normal_dps).abs() <= 0.001, "accelerated TotalDPS {dps}, normal {normal_dps}");
    assert_eq!(armour, lua["accelerated"]["armour"].as_f64().unwrap());
    assert_near(dps, lua["accelerated"]["dps"].as_f64().unwrap(), "accelerated TotalDPS");
}

/// `TestSkills_spec.lua` "bounds environment setup work for cross-set Full DPS": Full DPS
/// of a set 1 and a set 2 group. The spec also bounds the Lua `initEnv` calls (at most 4);
/// the Rust Full DPS builds one environment per weapon set it evaluates.
#[test]
fn skills_bounds_environment_setup_work_for_cross_set_full_dps() {
    let lua = lua_case(
        r#"newBuild()
        build.skillsTab:PasteSocketGroup("Spark 20/0  1")
        build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
        local sparkGroup = build.skillsTab.socketGroupList[1]
        local fireballGroup = build.skillsTab.socketGroupList[2]
        sparkGroup.set1, sparkGroup.set2 = true, false
        fireballGroup.set1, fireballGroup.set2 = false, true
        sparkGroup.includeInFullDPS = true
        fireballGroup.includeInFullDPS = true
        build.mainSocketGroup = 1
        build.buildFlag = true
        runCallback("OnFrame")
        local calcs = build.calcsTab.calcs
        local initEnv = calcs.initEnv
        local contexts = 0
        calcs.initEnv = function(...)
            contexts = contexts + 1
            return initEnv(...)
        end
        local result = calcs.calcFullDPS(build, "CALCULATOR", { }, { })
        calcs.initEnv = initEnv
        return { xml = build:SaveDB("spec"), combinedDPS = result.combinedDPS, contexts = contexts }"#,
    );
    assert!(lua["contexts"].as_f64().unwrap() <= 4.0);
    let build = pob_engine::load_build(lua["xml"].as_str().unwrap()).unwrap();
    pob_calc::calcs::build_output(&build, Mode::Main);
    pob_calc::calcs::wipe_global_cache();
    let full = pob_calc::calcs::calc_full_dps(&build, Mode::Calculator, &Default::default(), None);
    assert!(full.combined_dps > 0.0);
    assert_near(full.combined_dps, lua["combinedDPS"].as_f64().unwrap(), "combinedDPS");
}

/// `TestSkills_spec.lua` "evaluates Both Full DPS groups in the Items-tab weapon set": with
/// the main skill in set 2 and the Items tab on set 1, the Both group's Full DPS pass runs
/// in set 1. Rust Full DPS evaluates each group in its `usingSkillSet` environment.
#[test]
fn skills_evaluates_both_full_dps_groups_in_the_items_tab_weapon_set() {
    let lua = lua_case(
        r#"newBuild()
        build.skillsTab:PasteSocketGroup("Spark 20/0  1")
        build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
        local sparkGroup = build.skillsTab.socketGroupList[1]
        local fireballGroup = build.skillsTab.socketGroupList[2]
        sparkGroup.set1, sparkGroup.set2 = false, true
        fireballGroup.set1, fireballGroup.set2 = true, true
        fireballGroup.includeInFullDPS = true
        build.itemsTab.activeItemSet.useSecondWeaponSet = false
        build.mainSocketGroup = 1
        build.buildFlag = true
        runCallback("OnFrame")
        local calcs = build.calcsTab.calcs
        local perform = calcs.perform
        local evaluatedSet
        calcs.perform = function(env, ...)
            if env.player.mainSkill and env.player.mainSkill.socketGroup == fireballGroup then
                evaluatedSet = env.weaponSet
            end
            return perform(env, ...)
        end
        local result = calcs.calcFullDPS(build, "CALCULATOR", { }, { })
        calcs.perform = perform
        return { xml = build:SaveDB("spec"), evaluatedSet = evaluatedSet, combinedDPS = result.combinedDPS }"#,
    );
    assert_eq!(lua["evaluatedSet"].as_f64(), Some(1.0));
    let build = pob_engine::load_build(lua["xml"].as_str().unwrap()).unwrap();
    let env = pob_calc::calcs::build_output(&build, Mode::Main);
    assert_eq!(env.weapon_set.get(), 2);
    let fireball = build.socket_group(2).unwrap();
    assert_eq!(fireball.borrow().using_skill_set, Some(1));
    pob_calc::calcs::wipe_global_cache();
    let full = pob_calc::calcs::calc_full_dps(&build, Mode::Calculator, &Default::default(), None);
    assert!(full.skills.iter().any(|s| s.name == "Fireball"));
    assert_near(full.combined_dps, lua["combinedDPS"].as_f64().unwrap(), "combinedDPS");
}

fn armour_and_dps(env: &pob_calc::model::Env) -> (f64, f64) {
    let output = env.player.output();
    let output = output.borrow();
    (output.num("Armour"), output.num("TotalDPS"))
}

fn assert_near(rust: f64, lua: f64, label: &str) {
    assert!((rust - lua).abs() <= 1e-6 * lua.abs().max(1.0), "{label}: rust {rust}, lua {lua}");
}

/// Runs a Lua scenario on a new build and returns its result table.
fn lua_case(script: &str) -> serde_json::Value {
    oracle().eval_json(script).unwrap()
}

/// The XML of a new build after running `setup` (Lua) on it.
fn saved_build(setup: &str) -> String {
    let oracle = oracle();
    oracle.new_build().unwrap();
    oracle.exec(setup).unwrap();
    oracle.eval_json("return build:SaveDB('spec')").unwrap().as_str().unwrap().to_string()
}

fn oracle() -> MutexGuard<'static, Oracle> {
    let lock = ORACLE.get_or_init(|| Mutex::new(Oracle::boot(&Oracle::repo_root()).expect("booting the Lua oracle")));
    lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}
