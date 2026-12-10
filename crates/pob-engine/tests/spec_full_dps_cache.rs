//! `spec/System/TestFullDPSCache_spec.lua`. The end-to-end case runs against the Rust
//! calculations through `spec_harness`. The other cases check the Lua per-skill Full DPS
//! cache against a fresh calculation; Rust has no such cache, so each scenario is built on
//! the Rust model and its Rust Full DPS is checked against the fresh Lua calculation.

mod spec_harness;

use std::cell::RefCell;
use std::rc::Rc;

use pob_calc::calcs::{FullDps, build_output, calc_full_dps, wipe_global_cache};
use pob_calc::model::{CalcBuild, GemInstance, GroupRef, Mode, Override};
use serde_json::Value as Json;

spec_harness::spec_cases! { "TestFullDPSCache_spec.lua";
    end_to_end_the_misc_calculator_fast_path_matches_the_slow_path: "TestFullDPSCache end to end: the misc calculator fast path matches the slow path",
}

/// The spec's helpers. `fresh` is `evaluateGem`'s fresh result: the candidate gem
/// socketed into the group, `calcs.calcFullDPS` without a cache, then the gem removed.
const LUA_HELPERS: &str = r#"
local calcs = LoadModule("Modules/Calcs")
local F = { }
function F.twoGroups()
	newBuild()
	build.skillsTab:PasteSocketGroup("Spark 20/0  1")
	runCallback("OnFrame")
	build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
	runCallback("OnFrame")
	local sparkGroup = build.skillsTab.socketGroupList[1]
	local fireballGroup = build.skillsTab.socketGroupList[2]
	sparkGroup.mainActiveSkill = 1
	fireballGroup.mainActiveSkill = 1
	sparkGroup.includeInFullDPS = true
	fireballGroup.includeInFullDPS = true
	build.mainSocketGroup = 1
	build.buildFlag = true
	runCallback("OnFrame")
	return sparkGroup, fireballGroup
end
function F.findGem(name)
	for _, gemData in pairs(build.data.gems) do
		if gemData.name == name then
			return gemData
		end
	end
end
function F.instance(gemData, level)
	return {
		level = level or gemData.naturalMaxLevel, quality = 0,
		count = 1, enabled = true, enableGlobal1 = true, enableGlobal2 = true,
		gemId = gemData.id, nameSpec = gemData.name, skillId = gemData.grantedEffectId,
		gemData = gemData,
	}
end
function F.fresh(group, name, level)
	local slotIndex = #group.gemList + 1
	group.gemList[slotIndex] = F.instance(F.findGem(name), level)
	local result = calcs.calcFullDPS(build, "CALCULATOR", { }, { })
	group.gemList[slotIndex] = nil
	return { name = name, level = level or false, combinedDPS = result.combinedDPS, totalDotDPS = result.TotalDotDPS }
end
__fullDps = F
"#;

#[test]
fn returns_identical_results_from_the_cached_path_and_a_fresh_calculation() {
    let case = lua_case(
        r#"local F = __fullDps
        local sparkGroup = F.twoGroups()
        local xml = build:SaveDB("spec")
        local results = { }
        for _, gemName in ipairs({ "Controlled Destruction", "Fire Exposure", "Purity of Fire", "Bleed II" }) do
            table.insert(results, F.fresh(sparkGroup, gemName))
        end
        return { xml = xml, results = results }"#,
    );
    let build = load(&case);
    for want in results(&case) {
        assert_same_full_dps(&full_dps_with(&build, 1, &want), &want);
    }
}

/// The spec counts which skills the cache recalculates; the result is checked here.
#[test]
fn reuses_the_other_skill_s_result_for_a_local_support() {
    assert_spark_candidate_matches_lua("Controlled Destruction");
}

#[test]
fn recalculates_other_skills_when_the_support_can_inflict_exposure() {
    assert_spark_candidate_matches_lua("Fire Exposure");
}

#[test]
fn recalculates_other_skills_when_the_support_changes_the_buff_surface() {
    assert_spark_candidate_matches_lua("Purity of Fire");
}

#[test]
fn caches_skills_whose_supports_rebuild_level_scaled_mods_each_pass_minion_mastery() {
    let case = lua_case(
        r#"local F = __fullDps
        local sparkGroup = F.twoGroups()
        build.skillsTab:PasteSocketGroup("Skeletal Sniper 20/0  1")
        runCallback("OnFrame")
        local sniperGroup = build.skillsTab.socketGroupList[3]
        sniperGroup.mainActiveSkill = 1
        sniperGroup.includeInFullDPS = true
        local xml = build:SaveDB("spec")
        table.insert(sniperGroup.gemList, F.instance(F.findGem("Minion Mastery")))
        build.buildFlag = true
        runCallback("OnFrame")
        return { xml = xml, results = { F.fresh(sparkGroup, "Controlled Destruction") } }"#,
    );
    let build = load(&case);
    let sniper = build.socket_group(3).expect("Skeletal Sniper group");
    sniper.borrow_mut().gem_list.push(gem_instance("Minion Mastery", None));
    recalculate(&build);
    let want = &results(&case)[0];
    let full = full_dps_with(&build, 1, want);
    assert!(full.skills.iter().any(|s| s.name.contains("Skeletal Sniper")), "{:?}", skill_names(&full));
    assert_same_full_dps(&full, want);
}

#[test]
fn candidate_gem_level_changes_the_cached_path_result_like_a_fresh_one() {
    let case = lua_case(
        r#"local F = __fullDps
        local sparkGroup = F.twoGroups()
        local xml = build:SaveDB("spec")
        return { xml = xml, results = { F.fresh(sparkGroup, "Controlled Destruction", 1), F.fresh(sparkGroup, "Controlled Destruction") } }"#,
    );
    let build = load(&case);
    let [low, high] = <[Expected; 2]>::try_from(results(&case)).expect("two results");
    let rust_low = full_dps_with(&build, 1, &low);
    let rust_high = full_dps_with(&build, 1, &high);
    assert_same_full_dps(&rust_low, &low);
    assert_same_full_dps(&rust_high, &high);
}

/// The spec allocates Martial Artist's Hollow Resonance node by setting `node.alloc`, then
/// includes the generated Hollow Resonance group in Full DPS.
#[test]
fn recalculates_skills_triggered_by_other_skills() {
    let case = lua_case(
        r#"local F = __fullDps
        local sparkGroup = F.twoGroups()
        build.spec:SelectClass(build.spec.tree.classNameMap["Monk"])
        for ascendClassId, ascendClass in pairs(build.spec.curClass.classes) do
            if ascendClass.name == "Martial Artist" then
                build.spec:SelectAscendClass(ascendClassId)
            end
        end
        local xml = build:SaveDB("spec")
        local node = build.spec.nodes[17356]
        node.alloc = true
        build.spec.allocNodes[node.id] = node
        build.buildFlag = true
        runCallback("OnFrame")
        for _, group in ipairs(build.skillsTab.socketGroupList) do
            if group.displayLabel == "Hollow Resonance" then
                group.includeInFullDPS = true
            end
        end
        build.buildFlag = true
        runCallback("OnFrame")
        return { xml = xml, results = { F.fresh(sparkGroup, "Controlled Destruction") } }"#,
    );
    let build = load(&case);
    spec_harness::force_alloc(&build, &[(17356, 0)]);
    recalculate(&build);
    let hollow = build
        .socket_groups()
        .into_iter()
        .find(|g| g.borrow().display_label.as_deref() == Some("Hollow Resonance"))
        .expect("the generated Hollow Resonance group");
    hollow.borrow_mut().include_in_full_dps = true;
    recalculate(&build);
    let want = &results(&case)[0];
    let full = full_dps_with(&build, 1, want);
    assert_same_full_dps(&full, want);
}

#[test]
fn a_stale_cache_is_not_reused_after_the_build_changes_when_recaptured() {
    let case = lua_case(
        r#"local F = __fullDps
        local sparkGroup, fireballGroup = F.twoGroups()
        local xml = build:SaveDB("spec")
        local before = F.fresh(sparkGroup, "Controlled Destruction")
        fireballGroup.gemList[1].level = 1
        build.buildFlag = true
        runCallback("OnFrame")
        return { xml = xml, results = { before, F.fresh(sparkGroup, "Controlled Destruction") } }"#,
    );
    let build = load(&case);
    let [before, after] = <[Expected; 2]>::try_from(results(&case)).expect("two results");
    let rust_before = full_dps_with(&build, 1, &before);
    let fireball = build.socket_group(2).expect("Fireball group");
    fireball.borrow().gem_list[0].borrow_mut().level = 1.0;
    recalculate(&build);
    let rust_after = full_dps_with(&build, 1, &after);
    assert_same_full_dps(&rust_before, &before);
    assert_same_full_dps(&rust_after, &after);
    assert!((rust_before.combined_dps - rust_after.combined_dps).abs() > 1e-6, "lowering Fireball's level changes combinedDPS");
}

#[derive(Debug)]
struct Expected {
    gem: String,
    level: Option<f64>,
    combined_dps: f64,
    total_dot_dps: f64,
}

fn assert_spark_candidate_matches_lua(gem: &str) {
    let script = format!(
        r#"local F = __fullDps
        local sparkGroup = F.twoGroups()
        local xml = build:SaveDB("spec")
        return {{ xml = xml, results = {{ F.fresh(sparkGroup, {gem:?}) }} }}"#
    );
    let case = lua_case(&script);
    let build = load(&case);
    let want = &results(&case)[0];
    assert_same_full_dps(&full_dps_with(&build, 1, want), want);
}

fn lua_case(script: &str) -> Json {
    let oracle = spec_harness::oracle();
    oracle.exec(LUA_HELPERS).expect("loading the spec helpers");
    oracle.eval_json(script).expect("running the Lua scenario")
}

/// The saved base build, loaded and calculated as `runCallback("OnFrame")` leaves it.
fn load(case: &Json) -> Rc<CalcBuild> {
    let build = pob_engine::load_build(case["xml"].as_str().expect("saved build")).expect("Rust load_build");
    recalculate(&build);
    build
}

fn recalculate(build: &Rc<CalcBuild>) {
    wipe_global_cache();
    build_output(build, Mode::Main);
}

fn results(case: &Json) -> Vec<Expected> {
    let rows = case["results"].as_array().expect("results");
    rows.iter()
        .map(|r| Expected {
            gem: r["name"].as_str().expect("gem name").to_string(),
            level: r["level"].as_f64(),
            combined_dps: r["combinedDPS"].as_f64().unwrap_or(0.0),
            total_dot_dps: r["totalDotDPS"].as_f64().unwrap_or(0.0),
        })
        .collect()
}

/// `evaluateGem`'s fresh result on the Rust build: the candidate gem socketed into the
/// group (without `ProcessSocketGroup`, as the spec does), Full DPS, then the gem removed.
fn full_dps_with(build: &Rc<CalcBuild>, group_index: usize, candidate: &Expected) -> FullDps {
    let group: GroupRef = build.socket_group(group_index).expect("socket group");
    group.borrow_mut().gem_list.push(gem_instance(&candidate.gem, candidate.level));
    wipe_global_cache();
    let full = calc_full_dps(build, Mode::Calculator, &Override::default(), None);
    group.borrow_mut().gem_list.pop();
    full
}

/// The spec's `makeGemInstance`.
fn gem_instance(name: &str, level: Option<f64>) -> Rc<RefCell<GemInstance>> {
    let data = pob_data::global().gems.values().find(|g| g.name == name).unwrap_or_else(|| panic!("gem not found: {name}"));
    Rc::new(RefCell::new(GemInstance {
        name_spec: data.name.clone(),
        gem_id: Some(data.id.clone()),
        skill_id: Some(data.granted_effect_id.clone()),
        gem_data: Some(data),
        level: level.unwrap_or(data.natural_max_level),
        quality: 0.0,
        count: 1.0,
        enabled: true,
        enable_global1: true,
        enable_global2: true,
        ..Default::default()
    }))
}

fn assert_same_full_dps(rust: &FullDps, lua: &Expected) {
    assert_close(lua.combined_dps, rust.combined_dps, &format!("{} combinedDPS", lua.gem));
    assert_close(lua.total_dot_dps, rust.total_dot_dps, &format!("{} TotalDotDPS", lua.gem));
}

fn assert_close(expected: f64, actual: f64, label: &str) {
    let scale = expected.abs().max(actual.abs()).max(1.0);
    assert!((expected - actual).abs() <= scale * 1e-9, "{label}: expected {expected}, got {actual}");
}

fn skill_names(full: &FullDps) -> Vec<&str> {
    full.skills.iter().map(|s| s.name.as_str()).collect()
}
