//! The config options table and `BuildModList`, compared with the Lua ConfigTab.

mod common;

use std::panic::{AssertUnwindSafe, catch_unwind};

use common::{RustModParser, as_list, as_object, oracle, set_json};
use pob_build::config::{BuildEnv, ConfigTab, ConfigValue, CustomModBlock, Gate, OptionKind, config_options};
use pob_core::modifier::format_source_mod;
use serde_json::{Map, Value as Json, json};

const LUA_OPTION_ROWS: &str = r#"
local gateKeys = __gate_keys
local rows = {}
for i, r in ipairs(require("Modules.ConfigOptions")) do
    local o = {
        section = r.section, col = r.col, var = r.var, type = r.type, label = r.label,
        tooltip = type(r.tooltip) == "string" and r.tooltip or nil,
        defaultState = r.defaultState, defaultIndex = r.defaultIndex,
        defaultPlaceholderState = r.defaultPlaceholderState,
        implyCond = r.implyCond, implyCondList = r.implyCondList,
        hideIfInvalid = r.hideIfInvalid, legacy = r.legacy, includeTransfigured = r.includeTransfigured,
        ifSkillType = type(r.ifSkillType) == "number" and { r.ifSkillType } or r.ifSkillType,
        hasApply = r.apply ~= nil,
    }
    if r.list then
        o.list = { }
        for j, c in ipairs(r.list) do o.list[j] = { val = c.val, label = c.label } end
    end
    for _, key in ipairs(gateKeys) do
        if r[key] then o[key] = type(r[key]) == "table" and r[key] or { r[key] } end
    end
    rows[i] = o
end
return rows
"#;

const LUA_RUN_CASES: &str = r#"
local ct = build.configTab
local function dump(list)
    local out = { }
    for _, m in ipairs(list) do out[#out + 1] = modLib.formatSourceMod(m) end
    return out
end
local function copy(t)
    local out = { }
    for k, v in pairs(t) do out[k] = v end
    return out
end
local results = { }
for i, case in ipairs(__cases) do
    ct.configSets = { }
    ct.configSetOrderList = { 1 }
    ct:CreateConfigSet(1)
    ct:SetActiveConfigSet(1, true)
    ct.varControls.enemyDamageType.enabled = true
    if case.block then ct.configSets[1].customModsList = { case.block } end
    local ok, err = true, nil
    for _, step in ipairs(case.steps) do
        for _, input in ipairs(step) do ct.configSets[1].input[input[1]] = input[2] end
        ct:UpdateControls()
        ok, err = pcall(ct.BuildModList, ct)
        if not ok then break end
    end
    results[i] = {
        ok = ok, err = (not ok) and tostring(err) or nil,
        player = dump(ct.modList), enemy = dump(ct.enemyModList),
        placeholder = copy(ct.configSets[1].placeholder), input = copy(ct.configSets[1].input),
        enemyLevel = ct.enemyLevel, locked = ct.varControls.enemyDamageType.enabled == false,
    }
end
return results
"#;

#[test]
fn option_table_matches_lua() {
    let oracle = oracle();
    let gate_keys: Vec<&str> = Gate::ALL.iter().map(|g| g.lua_key()).collect();
    set_json(&oracle, "__gate_keys", &json!(gate_keys));
    let lua_rows = as_list(&oracle.eval_json(LUA_OPTION_ROWS).expect("dump option rows"));
    let rust_rows: Vec<Json> = config_options().iter().map(row_json).collect();

    let mut mismatches = Vec::new();
    for (i, (lua, rust)) in lua_rows.iter().zip(&rust_rows).enumerate() {
        if norm(lua) != norm(rust) {
            mismatches.push(format!("row {i}:\n  lua:  {lua}\n  rust: {rust}"));
        }
    }
    assert_eq!(lua_rows.len(), rust_rows.len(), "row count");
    assert!(
        mismatches.is_empty(),
        "{} rows differ:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(20)].join("\n")
    );
}

#[test]
fn build_mod_list_matches_lua() {
    let oracle = oracle();
    oracle.new_build().expect("new build");
    let character_level = oracle.eval_json("return build.characterLevel").unwrap().as_f64().unwrap();
    let cases = cases();
    set_json(&oracle, "__cases", &Json::Array(cases.iter().map(Case::to_json).collect()));
    let lua_results = as_list(&oracle.eval_json(LUA_RUN_CASES).expect("run cases"));
    assert_eq!(lua_results.len(), cases.len());

    let parser = RustModParser;
    let env = BuildEnv { character_level, mod_parser: Some(&parser) };
    let mut mismatches = Vec::new();
    let mut lua_errors = 0;
    for (case, lua) in cases.iter().zip(&lua_results) {
        if lua["ok"] != json!(true) {
            // An option value the Lua cannot apply either; nothing to compare.
            lua_errors += 1;
            continue;
        }
        let rust = match catch_unwind(AssertUnwindSafe(|| run_case(case, &env))) {
            Ok(r) => r,
            Err(_) => {
                mismatches.push(format!("{}: Rust panicked", case.name()));
                continue;
            }
        };
        let lua = json!({
            "player": lua["player"].clone(), "enemy": lua["enemy"].clone(),
            "placeholder": Json::Object(as_object(&lua["placeholder"])), "input": Json::Object(as_object(&lua["input"])),
            "enemyLevel": lua["enemyLevel"].clone(), "locked": lua["locked"].clone(),
        });
        let (lua, rust) = (sort_unordered(norm(&lua)), sort_unordered(norm(&rust)));
        if lua != rust {
            mismatches.push(format!("{}:\n{}", case.name(), diff(&lua, &rust)));
        }
    }
    eprintln!("{} cases, {} skipped because Lua raised", cases.len(), lua_errors);
    assert!(
        mismatches.is_empty(),
        "{} of {} cases differ:\n{}",
        mismatches.len(),
        cases.len(),
        mismatches[..mismatches.len().min(15)].join("\n")
    );
}

/// Inputs set before each `BuildModList` run; state carries over between steps.
struct Case {
    steps: Vec<Vec<(String, ConfigValue)>>,
    block: Option<CustomModBlock>,
}

impl Case {
    fn single(var: &str, value: impl Into<ConfigValue>) -> Self {
        Self { steps: vec![vec![(var.to_string(), value.into())]], block: None }
    }

    fn name(&self) -> String {
        let steps: Vec<String> = self
            .steps
            .iter()
            .map(|step| step.iter().map(|(var, value)| format!("{var} = {value}")).collect::<Vec<_>>().join(", "))
            .collect();
        match &self.block {
            Some(block) => format!("custom block {:?}", block.text),
            None => steps.join(" then "),
        }
    }

    fn to_json(&self) -> Json {
        let steps: Vec<Json> = self
            .steps
            .iter()
            .map(|step| Json::Array(step.iter().map(|(var, value)| json!([var, value.to_json()])).collect()))
            .collect();
        let mut o = Map::new();
        o.insert("steps".into(), Json::Array(steps));
        if let Some(b) = &self.block {
            o.insert("block".into(), json!({ "title": b.title, "enabled": b.enabled, "text": b.text }));
        }
        Json::Object(o)
    }
}

/// Every option with an `apply`, with values covering each branch it has; the
/// defaults; custom modifiers; and the enemy options that feed each other.
fn cases() -> Vec<Case> {
    let mut cases = vec![Case { steps: vec![vec![]], block: None }];
    for row in config_options() {
        let (Some(var), Some(kind), Some(_)) = (&row.var, row.kind, &row.apply) else { continue };
        let values: Vec<ConfigValue> = match kind {
            OptionKind::Check => vec![true.into()],
            OptionKind::Count => vec![1.0.into(), 3.0.into()],
            OptionKind::Integer => vec![1.0.into(), 3.0.into(), 0.0.into(), (-2.0).into()],
            OptionKind::CountAllowZero => vec![0.0.into(), 2.0.into()],
            OptionKind::Float => vec![1.5.into(), 0.0.into(), 4.0.into()],
            OptionKind::List => row.list.iter().map(|c| c.val.clone()).collect(),
            OptionKind::Text => vec!["test".into()],
        };
        cases.extend(values.into_iter().map(|v| Case::single(var, v)));
    }

    let custom = "10% increased Damage\n^7+5 to ^xE05030Strength\n  not a real mod  \n";
    cases.push(Case::single("customMods", custom));
    let block = CustomModBlock { title: "Mine".into(), enabled: true, text: custom.into() };
    cases.push(Case { steps: vec![vec![]], block: Some(block) });

    let bosses = ["None", "Boss", "Pinnacle", "Uber"];
    let presets: Vec<ConfigValue> = option_list("presetBossSkills");
    for boss in bosses {
        for level in [None, Some(40.0), Some(90.0)] {
            let mut step = vec![("enemyIsBoss".to_string(), boss.into())];
            step.extend(level.map(|l| ("enemyLevel".to_string(), l.into())));
            cases.push(Case { steps: vec![step], block: None });
        }
        for preset in &presets {
            for roll in [None, Some(0.0), Some(100.0)] {
                let mut step =
                    vec![("enemyIsBoss".to_string(), boss.into()), ("presetBossSkills".to_string(), preset.clone())];
                step.extend(roll.map(|r| ("enemyDamageRollRange".to_string(), r.into())));
                cases.push(Case { steps: vec![step], block: None });
            }
        }
    }
    // Clearing a preset unlocks the damage type and resets it.
    cases.push(Case {
        steps: vec![
            vec![("presetBossSkills".into(), "Atziri Flameblast".into())],
            vec![("presetBossSkills".into(), "None".into())],
        ],
        block: None,
    });
    cases
}

fn option_list(var: &str) -> Vec<ConfigValue> {
    pob_build::config::option_for(var).map(|o| o.list.iter().map(|c| c.val.clone()).collect()).unwrap_or_default()
}

fn run_case(case: &Case, env: &BuildEnv<'_>) -> Json {
    let mut tab = ConfigTab::new();
    if let Some(block) = &case.block {
        tab.active_mut().custom_mods = vec![block.clone()];
    }
    for step in &case.steps {
        for (var, value) in step {
            tab.set_input(var, Some(value.clone()));
        }
        tab.build_mod_list(env);
    }
    let dump = |store: &pob_calc::ModStore| -> Vec<Json> {
        store.mods().iter().map(|m| json!(format_source_mod(m))).collect()
    };
    let to_map = |m: &std::collections::BTreeMap<String, ConfigValue>| -> Json {
        Json::Object(m.iter().map(|(k, v)| (k.clone(), v.to_json())).collect())
    };
    json!({
        "player": dump(&tab.mod_list), "enemy": dump(&tab.enemy_mod_list),
        "placeholder": to_map(&tab.active().placeholder), "input": to_map(&tab.active().input),
        "enemyLevel": tab.enemy_level, "locked": tab.enemy_damage_type_locked,
    })
}

fn row_json(row: &pob_build::config::ConfigOption) -> Json {
    let mut o = Map::new();
    let mut put = |k: &str, v: Json| {
        o.insert(k.into(), v);
    };
    if let Some((name, col)) = &row.section {
        put("section", json!(name));
        put("col", json!(col));
    }
    if let Some(v) = &row.var {
        put("var", json!(v));
    }
    if let Some(k) = row.kind {
        put("type", json!(k.as_str()));
    }
    if let Some(v) = &row.label {
        put("label", json!(v));
    }
    if let Some(v) = &row.tooltip {
        put("tooltip", json!(v));
    }
    if let Some(v) = &row.default_state {
        put("defaultState", v.to_json());
    }
    if let Some(v) = row.default_index {
        put("defaultIndex", json!(v));
    }
    if let Some(v) = &row.default_placeholder_state {
        put("defaultPlaceholderState", v.to_json());
    }
    if let Some(v) = &row.imply_cond {
        put("implyCond", json!(v));
    }
    if !row.imply_cond_list.is_empty() {
        put("implyCondList", json!(row.imply_cond_list));
    }
    if row.hide_if_invalid {
        put("hideIfInvalid", json!(true));
    }
    if row.legacy {
        put("legacy", json!(true));
    }
    if row.include_transfigured {
        put("includeTransfigured", json!(true));
    }
    if !row.if_skill_type.is_empty() {
        put("ifSkillType", json!(row.if_skill_type.iter().map(|t| t.0).collect::<Vec<_>>()));
    }
    put("hasApply", json!(row.apply.is_some()));
    if !row.list.is_empty() {
        put(
            "list",
            Json::Array(row.list.iter().map(|c| json!({ "val": c.val.to_json(), "label": c.label })).collect()),
        );
    }
    for (gate, names) in &row.gates {
        put(gate.lua_key(), json!(names));
    }
    Json::Object(o)
}

/// Boss skill stats are added in Lua `pairs` order, which follows the hash layout;
/// compare them as a set.
fn sort_unordered(mut v: Json) -> Json {
    if let Some(Json::Array(enemy)) = v.get_mut("enemy") {
        let is_boss_stat = |m: &Json| m.as_str().is_some_and(|s| s.contains("|BossSkillAdditionalData|"));
        if let Some(start) = enemy.iter().position(is_boss_stat) {
            let len = enemy[start..].iter().take_while(|m| is_boss_stat(m)).count();
            enemy[start..start + len].sort_by(|a, b| a.as_str().cmp(&b.as_str()));
        }
    }
    v
}

/// Numbers as floats, and empty tables as empty arrays, so both sides compare alike.
fn norm(v: &Json) -> Json {
    match v {
        Json::Number(n) => json!(n.as_f64().unwrap()),
        Json::Array(a) => Json::Array(a.iter().map(norm).collect()),
        Json::Object(o) if o.is_empty() => json!([]),
        Json::Object(o) => Json::Object(o.iter().map(|(k, v)| (k.clone(), norm(v))).collect()),
        other => other.clone(),
    }
}

fn diff(lua: &Json, rust: &Json) -> String {
    let mut out = Vec::new();
    for key in ["player", "enemy", "placeholder", "input", "enemyLevel", "locked"] {
        let (l, r) = (&lua[key], &rust[key]);
        if l == r {
            continue;
        }
        if let (Json::Object(lo), Json::Object(ro)) = (l, r) {
            for k in lo.keys().chain(ro.keys().filter(|k| !lo.contains_key(*k))) {
                if lo.get(k) != ro.get(k) {
                    out.push(format!("  {key}.{k}: lua {:?} rust {:?}", lo.get(k), ro.get(k)));
                }
            }
        } else {
            out.push(format!("  {key}:\n    lua  {l}\n    rust {r}"));
        }
    }
    out.join("\n")
}

/// A build saved before the Config tab existed: its conditions and enemy settings are in
/// the Calcs section. Loaded, then saved again. The config set's defaults fill its input
/// before the load checks it is empty, so neither side moves the settings.
const OLD_CALCS_BUILD: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<PathOfBuilding2>
	<Build level="70" className="Witch" ascendClassName="None" mainSocketGroup="1" viewMode="CONFIG" targetVersion="0_1"/>
	<Calcs>
		<Input name="skill_number" number="1"/>
		<Input name="Cond_LowLife" boolean="true"/>
		<Input name="buff_power" boolean="true"/>
		<Input name="CondEff_EnemyShocked" boolean="true"/>
		<Input name="effective_fireResist" number="40"/>
		<Input name="effective_enemyIsBoss" string="Pinnacle"/>
		<Input name="misc_buffMode" string="EFFECTIVE"/>
	</Calcs>
	<Tree activeSpec="1">
		<Spec treeVersion="0_5" classId="3" ascendClassId="0" nodes=""/>
	</Tree>
</PathOfBuilding2>
"#;

#[test]
fn old_calcs_settings_move_into_the_config_like_lua() {
    let oracle = oracle();
    oracle.load_build_xml(OLD_CALCS_BUILD).expect("Lua loads the build");
    let lua = oracle.eval_json(r#"build.buildFlag = true runCallback("OnFrame") return build:SaveDB("x")"#).expect("Lua save");
    let lua = pob_build::BuildDocument::load(lua.as_str().unwrap()).expect("reload the Lua save");
    let rust = pob_build::BuildDocument::load(OLD_CALCS_BUILD).expect("Rust loads the build");
    assert_eq!(rust.config.active().input, lua.config.active().input);
    assert_eq!(rust.calcs.input, lua.calcs.input);
}
