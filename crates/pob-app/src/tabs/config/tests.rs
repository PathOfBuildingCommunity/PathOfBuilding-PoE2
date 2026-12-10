//! The tab's logic against the Lua `ConfigTab`: which options are shown and enabled for
//! generated builds, and the `<Config>` section saved after the same edits on both sides.

use std::collections::BTreeMap;
use std::path::PathBuf;

use pob_build::config::{ConfigValue, config_options};
use pob_build::xml::{self, XmlChild, XmlNode};
use pob_oracle::Oracle;

use super::edit::{self, ConfigUndo};
use super::mod_browser::ModBrowser;
use super::page::visible_sections;
use super::visibility::{Filter, GateContext, row_state};
use crate::build::state::BuildState;

const LUA_MAKE_BUILD: &str = r#"
newBuild()
build.characterLevel = 90
build.characterLevelAutoMode = false
local spec = build.spec
spec:SelectClass(__classId)
local ids = { }
for id, node in pairs(spec.nodes) do
    if node.path and #node.path <= 6 and (node.type == "Normal" or node.type == "Notable") then table.insert(ids, id) end
end
table.sort(ids)
for i = 1, #ids, math.max(1, math.floor(#ids / 20)) do
    spec:AllocNode(spec.nodes[ids[i]])
end
build.treeTab:SetActiveSpec(1)
for _, text in ipairs(__groups) do build.skillsTab:PasteSocketGroup(text) end
local input = build.configTab.configSets[build.configTab.activeConfigSetId].input
for var, value in pairs(__inputs) do input[var] = value end
build.configTab:BuildModList()
build.buildFlag = true
runCallback("OnFrame")
"#;

const LUA_DUMP_CONTROLS: &str = r#"
local ct = build.configTab
ct.toggleConfigs = __showAll
ct.controls.search:SetText(__search)
local shown, enabled = { }, { }
for var, control in pairs(ct.varControls) do
    shown[var] = control:GetProperty("shown") and true or false
    enabled[var] = control:IsEnabled() and true or false
end
ct.toggleConfigs = false
ct.controls.search:SetText("")
return { shown = shown, enabled = enabled }
"#;

const LUA_SAVE: &str = r#"return build:SaveDB("code")"#;

struct Case {
    name: &'static str,
    class_id: u32,
    groups: &'static [&'static str],
    inputs: &'static [(&'static str, Input)],
}

#[derive(Clone, Copy)]
enum Input {
    Bool(bool),
    Num(f64),
    Str(&'static str),
}

const CASES: [Case; 3] = [
    Case {
        name: "spark",
        class_id: 7,
        groups: &["Label: Main\nSpark 20/0  1"],
        // A condition the build may not use (kept as invalid), and a boss preset that locks
        // the enemy damage type.
        inputs: &[("conditionLowLife", Input::Bool(true)), ("presetBossSkills", Input::Str("Shaper Ball"))],
    },
    Case {
        name: "shield charge",
        class_id: 6,
        groups: &["Label: Main\nShield Charge 15/0  1", "Raise Shield 15/0  1"],
        inputs: &[("conditionStationary", Input::Num(4.0)), ("enemyIsBoss", Input::Str("Pinnacle"))],
    },
    Case { name: "spirit minions", class_id: 1, groups: &["Raging Spirits 20/0  1", "Skeletal Arsonist 18/0  1"], inputs: &[] },
];

const FILTERS: [(&str, bool); 3] = [("", false), ("", true), ("life", false)];

#[test]
fn shown_and_enabled_options_match_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    for case in &CASES {
        make_lua_build(&oracle, case);
        let build = load_rust_build(&oracle, case.name);
        assert!(build.env.is_some(), "{}: the Rust calculation failed: {:?}", case.name, build.calc_error);
        for (search, show_all) in FILTERS {
            let globals = oracle.lua().globals();
            globals.set("__showAll", show_all).unwrap();
            globals.set("__search", search).unwrap();
            let lua = oracle.eval_json(LUA_DUMP_CONTROLS).unwrap_or_else(|e| panic!("{}: {e}", case.name));
            let spec = build.spec();
            let ctx = GateContext { config: &build.doc.config, env: build.env.as_deref(), spec: &spec };
            let filter = Filter::new(search, show_all);
            let mut mismatches = Vec::new();
            let mut shown_count = 0;
            for row in config_options() {
                let Some(var) = row.var.as_deref() else { continue };
                let want = lua["shown"][var].as_bool().unwrap_or_else(|| panic!("{}: Lua has no control for {var}", case.name));
                let got = row_state(row, &ctx, &filter).shown;
                shown_count += usize::from(got);
                if got != want {
                    mismatches.push(format!("{var}: rust {got}, lua {want}"));
                }
                let want_enabled = lua["enabled"][var].as_bool().unwrap_or(true);
                let got_enabled = var != "enemyDamageType" || !build.doc.config.enemy_damage_type_locked;
                if got_enabled != want_enabled {
                    mismatches.push(format!("{var}: enabled rust {got_enabled}, lua {want_enabled}"));
                }
            }
            let label = format!("{} (search {search:?}, show all {show_all})", case.name);
            assert!(mismatches.is_empty(), "{label}:\n{}", mismatches.join("\n"));
            assert!(!search.is_empty() || shown_count > 20, "{label}: almost nothing is shown");
        }
    }
}

#[test]
fn invalid_options_stay_visible_and_preset_locks_damage_type() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let case = &CASES[0];
    make_lua_build(&oracle, case);
    let build = load_rust_build(&oracle, "spark-invalid");
    assert!(build.doc.config.enemy_damage_type_locked, "the boss preset locks the damage type");
    let sections = visible_sections(&build, &Filter::default());
    let rows: BTreeMap<&str, _> = sections.iter().flat_map(|s| &s.rows).filter_map(|(row, state)| Some((row.var.as_deref()?, *state))).collect();
    let low_life = rows.get("conditionLowLife").expect("a set option stays shown");
    assert!(low_life.changed);
    assert!(sections.iter().any(|s| s.name == "Custom Modifiers"));
}

#[test]
fn edits_save_the_same_config_as_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let case = Case { name: "config edits", class_id: 7, groups: &["Spark 20/0  1"], inputs: &[] };
    make_lua_build(&oracle, &case);
    let mut build = load_rust_build(&oracle, case.name);
    // Both sides start from the loaded file, which titles the first set.
    oracle.load_build_xml(&build.doc.save()).expect("Lua load");
    let mut undo = ConfigUndo::new(&build.doc.config);

    edit::set_input(&mut build, &mut undo, "enemyIsBoss", Some("Uber".into()));
    edit::set_input(&mut build, &mut undo, "presetBossSkills", Some("Atziri Flameblast".into()));
    edit::set_input(&mut build, &mut undo, "conditionStationary", Some(3.0.into()));
    edit::set_input(&mut build, &mut undo, "enemyLevel", Some(84.0.into()));
    edit::new_set(&mut build, &mut undo, "Bossing");
    edit::set_input(&mut build, &mut undo, "conditionFullLife", Some(true.into()));
    edit::edit_custom_mods(&mut build, &mut undo, |blocks| {
        blocks[0].text = "10% increased Damage\nnot a mod".into();
        blocks.push(pob_build::config::CustomModBlock { title: "Group 2".into(), enabled: false, text: "+50 to maximum Life".into() });
    });
    edit::copy_set(&mut build, &mut undo, 1, "Copied");
    edit::rename_set(&mut build, &mut undo, 3, "Renamed");
    edit::delete_set(&mut build, &mut undo, 3, 2);
    edit::switch_set(&mut build, &mut undo, 1);

    oracle
        .exec(
            r#"
            local ct = build.configTab
            local function set(var, val) ct.configSets[ct.activeConfigSetId].input[var] = val ct:BuildModList() end
            set("enemyIsBoss", "Uber")
            set("presetBossSkills", "Atziri Flameblast")
            set("conditionStationary", 3)
            set("enemyLevel", 84)
            local service = new("ConfigSetService"):ConfigSetService(ct)
            service:NewConfigSet("Bossing")
            set("conditionFullLife", true)
            local blocks = ct.configSets[ct.activeConfigSetId].customModsList
            blocks[1].text = "10% increased Damage\nnot a mod"
            table.insert(blocks, { title = "Group 2", enabled = false, text = "+50 to maximum Life" })
            ct:BuildModList()
            service:CopyConfigSet(1, "Copied")
            service:RenameConfigSet(3, "Renamed")
            service:DeleteConfigSet(3, 3)
            ct:SetActiveConfigSet(1)
            "#,
        )
        .expect("Lua edits");
    let lua_xml = oracle.eval_json(LUA_SAVE).expect("Lua save");
    let lua_config = config_node(lua_xml.as_str().expect("xml text"));
    let rust_config = config_node(&build.doc.save());
    assert_eq!(xml::compose(&rust_config), xml::compose(&lua_config));

    let reloaded = pob_build::BuildDocument::load(&build.doc.save()).expect("reload");
    assert_eq!(reloaded.config.config_set_order, vec![1, 2]);
    assert_eq!(reloaded.config.active().input.get("conditionStationary"), Some(&ConfigValue::Num(3.0)));
    assert_eq!(reloaded.config.config_sets[&2].custom_mods.len(), 2);
    assert!(build.unsaved);

    assert!(undo.undo(&mut build), "the set switch can be undone");
    assert!(undo.redo(&mut build));
}

#[test]
fn undo_restores_inputs_and_recalculates() {
    let mut build = BuildState::new_build(Some(90.0), 0.0).expect("new build");
    let mut undo = ConfigUndo::new(&build.doc.config);
    let before = build.revision;
    edit::set_input(&mut build, &mut undo, "conditionStationary", Some(2.0.into()));
    assert!(build.revision > before, "a config edit recalculates");
    assert_eq!(build.doc.config.input("conditionStationary"), Some(&ConfigValue::Num(2.0)));
    assert!(undo.undo(&mut build));
    assert_eq!(build.doc.config.input("conditionStationary"), None);
    assert!(!undo.undo(&mut build), "nothing older to undo");
    assert!(undo.redo(&mut build));
    assert_eq!(build.doc.config.input("conditionStationary"), Some(&ConfigValue::Num(2.0)));
}

/// Item mods are deduplicated by group in `pairs` order, which Lua leaves unspecified, so
/// only the tree lines are compared exactly.
#[test]
fn mod_browser_lists_the_lua_modifiers() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    oracle.new_build().expect("new build");
    let lua = oracle
        .eval_json(
            r#"
            local ct = build.configTab
            require("Modules.ConfigModBrowser").OpenAddModPopup(ct, ct.configSets[ct.activeConfigSetId].customModsList[1])
            local tree, all = { }, 0
            for _, mod in ipairs(main.popups[1].controls.listControl.list) do
                all = all + 1
                for source in pairs(mod.sources) do
                    if source:match("Node$") then tree[#tree + 1] = mod.template break end
                end
            end
            main:ClosePopup()
            return { tree = tree, all = all }
            "#,
        )
        .expect("open the Lua mod browser");
    let mut want: Vec<String> = lua["tree"].as_array().expect("template list").iter().filter_map(|t| t.as_str().map(String::from)).collect();
    let build = BuildState::new_build(None, 0.0).expect("new build");
    let tree = build.spec().tree.clone();
    let mut browser = ModBrowser::new(0, &tree);
    let mut got: Vec<String> = browser.tree_templates().into_iter().map(String::from).collect();
    want.sort();
    got.sort();
    assert!(got.len() > 100, "the browser lists {} tree modifiers", got.len());
    assert_eq!(got, want, "supported tree modifier lines");
    let all = browser.shown_templates().len() as f64;
    let lua_all = lua["all"].as_f64().unwrap_or_default();
    assert!((all - lua_all).abs() / lua_all < 0.05, "{all} entries against {lua_all} in Lua");

    let chosen = browser.search("minion damage").expect("a match for minion damage");
    assert!(browser.shown_templates().len() < all as usize);
    assert!(chosen.to_lowercase().contains("minion"), "{chosen}");
    assert_eq!(browser.search("this modifier cannot possibly exist"), None);
}

fn make_lua_build(oracle: &Oracle, case: &Case) {
    let lua = oracle.lua();
    let globals = lua.globals();
    globals.set("__classId", case.class_id).unwrap();
    globals.set("__groups", case.groups.to_vec()).unwrap();
    let inputs = lua.create_table().unwrap();
    for (var, input) in case.inputs {
        match input {
            Input::Bool(b) => inputs.set(*var, *b).unwrap(),
            Input::Num(n) => inputs.set(*var, *n).unwrap(),
            Input::Str(s) => inputs.set(*var, *s).unwrap(),
        }
    }
    globals.set("__inputs", inputs).unwrap();
    oracle.exec(LUA_MAKE_BUILD).unwrap_or_else(|e| panic!("{}: {e}", case.name));
}

/// The Lua build, saved and loaded as a Rust build.
fn load_rust_build(oracle: &Oracle, name: &str) -> BuildState {
    let xml = oracle.eval_json(LUA_SAVE).unwrap_or_else(|e| panic!("{name}: {e}"));
    let path = temp_path(name);
    std::fs::write(&path, xml.as_str().expect("xml text")).expect("write build");
    let build = BuildState::load(&path, name.into(), String::new()).unwrap_or_else(|e| panic!("{name}: {e:#}"));
    let _ = std::fs::remove_file(&path);
    build
}

fn temp_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("pob-config-tab-{}-{}.xml", std::process::id(), name.replace(' ', "-")))
}

fn config_node(text: &str) -> XmlNode {
    let root = match xml::parse(text).expect("parse").into_iter().next() {
        Some(XmlChild::Node(root)) => root,
        _ => panic!("no root"),
    };
    root.nodes().find(|n| n.elem == "Config").cloned().expect("Config section")
}
