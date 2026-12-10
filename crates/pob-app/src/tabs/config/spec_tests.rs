//! `spec/System/TestConfigTab_spec.lua` and `spec/System/TestCustomModControl_spec.lua`:
//! "Already active from" sources against the Lua tooltips, config set edits at the document,
//! tab and service level, and the custom modifier browser.

use eframe::egui::{Context, Event, Pos2, RawInput, Rect, vec2};
use pob_build::config::{ConfigTab as DocConfig, CustomModBlock, config_options};
use pob_oracle::Oracle;

use super::ConfigTab;
use super::compare::CompareCache;
use super::edit::{self, ConfigUndo};
use super::mod_browser::{BrowserOutcome, ModBrowser};
use super::sources::ConditionSources;
use crate::build::state::BuildState;
use crate::settings::Settings;

const LUA_PRELUDE: &str = r#"
newBuild()
runCallback("OnFrame")
local function recalc(customMods)
    build.configTab.input.customMods = customMods
    build.configTab:BuildModList()
    build.buildFlag = true
    runCallback("OnFrame")
end
"#;

/// The "Already active from" part of each option's Lua tooltip, and the build saved.
const LUA_EPILOGUE: &str = r#"
local tips = { }
for i, var in ipairs(__vars) do
    local text = build.configTab.varControls[var].tooltipText() or ""
    tips[i] = text:match("Already active from: ([^\n]*)") or false
end
return { xml = build:SaveDB("x"), tips = tips }
"#;

struct Scenario {
    name: &'static str,
    setup: &'static str,
    /// Each option and the sources the spec expects.
    vars: &'static [(&'static str, Option<&'static str>)],
}

const SCENARIOS: [Scenario; 9] = [
    Scenario { name: "custom onslaught", setup: r#"recalc("You have Onslaught")"#, vars: &[("buffOnslaught", Some("Custom modifiers"))] },
    Scenario { name: "no sources", setup: r#"recalc("")"#, vars: &[("buffOnslaught", None)] },
    Scenario {
        name: "constant gale",
        setup: r#"
            build.spec:SelectClass(build.spec.tree.classNameMap.Sorceress)
            for ascendClassId, ascendClass in pairs(build.spec.curClass.classes) do
                if ascendClass.name == "Stormweaver" then build.spec:SelectAscendClass(ascendClassId) end
            end
            -- The spec marks the node allocated without a path, which loading drops as disconnected.
            build.spec:AllocNode(build.spec.nodes[8867])
            recalc("")
        "#,
        vars: &[("buffArcaneSurge", Some("Constant Gale"))],
    },
    Scenario {
        name: "onslaught ring",
        setup: r#"
            local ring = new("Item"):Item("Rarity: Rare\nOnslaught Loop\nGold Ring\nYou have Onslaught")
            build.itemsTab:AddItem(ring, true)
            build.itemsTab.slots["Ring 1"]:SetSelItemId(ring.id)
            build.itemsTab:PopulateSlots()
            recalc("")
        "#,
        vars: &[("buffOnslaught", Some("Onslaught Loop, Gold Ring"))],
    },
    Scenario { name: "chilled enemies", setup: r#"recalc("Nearby Enemies are Chilled")"#, vars: &[("conditionEnemyOnChilledGround", None)] },
    Scenario {
        name: "ignited",
        setup: r#"build.configTab.input.conditionIgnited = true recalc("")"#,
        vars: &[("conditionOnBurningGround", None), ("conditionBurning", None)],
    },
    Scenario {
        name: "armour broken",
        setup: r#"build.configTab.input.conditionEnemyArmourBroken = true recalc("")"#,
        vars: &[("conditionEnemyArmourBroken", None)],
    },
    Scenario {
        name: "low life source",
        setup: r#"recalc("You have Onslaught while on Low Life")"#,
        vars: &[("buffOnslaught", None)],
    },
    Scenario {
        name: "low life met, option itself",
        setup: r#"
            build.configTab.input.conditionLowLife = true
            build.configTab.input.buffArcaneSurge = true
            recalc("You have Onslaught while on Low Life")
        "#,
        vars: &[("buffOnslaught", Some("Custom modifiers")), ("buffArcaneSurge", None)],
    },
];

#[test]
fn condition_sources_match_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    for scenario in &SCENARIOS {
        let vars: Vec<&str> = scenario.vars.iter().map(|(v, _)| *v).collect();
        oracle.lua().globals().set("__vars", vars.clone()).unwrap();
        let lua = oracle.eval_json(&format!("{LUA_PRELUDE}\n{}\n{LUA_EPILOGUE}", scenario.setup)).unwrap_or_else(|e| panic!("{}: {e}", scenario.name));
        let build = load_xml(lua["xml"].as_str().expect("xml"), scenario.name);
        assert!(build.env.is_some(), "{}: the Rust calculation failed: {:?}", scenario.name, build.calc_error);
        let mut sources = ConditionSources::default();
        for (i, (var, expected)) in scenario.vars.iter().enumerate() {
            let label = format!("{} / {var}", scenario.name);
            let want = lua["tips"][i].as_str();
            assert_eq!(want, *expected, "{label}: the Lua scenario");
            assert_eq!(sources.get(option(var), &build).as_deref(), want, "{label}");
        }
    }
}

/// Sources are looked up once per calculation (`GetConditionSources`' cache).
#[test]
fn condition_sources_are_looked_up_once_per_calculation() {
    let mut build = BuildState::new_build(Some(90.0), 0.0).expect("new build");
    let mut undo = ConfigUndo::new(&build.doc.config);
    edit::edit_custom_mods(&mut build, &mut undo, |blocks| blocks[0].text = "You have Onslaught".into());
    let mut sources = ConditionSources::default();
    let row = option("buffOnslaught");
    assert!(!sources.is_cached("buffOnslaught", build.revision));
    assert_eq!(sources.get(row, &build).as_deref(), Some("Custom modifiers"));
    assert!(sources.is_cached("buffOnslaught", build.revision));
    edit::edit_custom_mods(&mut build, &mut undo, |blocks| blocks[0].text.clear());
    assert!(!sources.is_cached("buffOnslaught", build.revision), "a new calculation looks them up again");
    assert_eq!(sources.get(row, &build), None);
}

#[test]
fn new_config_set_creates_a_set_with_the_given_id() {
    let mut config = DocConfig::new();
    assert_eq!(config.new_config_set(Some(2), Some("New Config Set")), 2);
    assert_eq!(config.config_sets[&2].title.as_deref(), Some("New Config Set"));
    assert_eq!(config.config_sets[&2].id, 2);
}

/// `NewConfigSet`, `CopyConfigSet` and `RenameConfigSet` each set the build's modified flag.
#[test]
fn config_set_edits_update_the_mod_flag() {
    let mut build = BuildState::new_build(Some(90.0), 0.0).expect("new build");
    let mut undo = ConfigUndo::new(&build.doc.config);
    build.unsaved = false;
    edit::new_set(&mut build, &mut undo, "New Config");
    assert!(build.unsaved);
    build.unsaved = false;
    edit::copy_set(&mut build, &mut undo, 1, "Copied Config");
    assert!(build.unsaved);
    build.unsaved = false;
    edit::rename_set(&mut build, &mut undo, 1, "Renamed Config");
    assert!(build.unsaved);
}

#[test]
fn rename_config_set_renames_only_existing_sets() {
    let mut config = DocConfig::new();
    config.rename_config_set(999, "Non-existent");
    assert!(!config.config_sets.contains_key(&999));
}

#[test]
fn the_tab_level_delete_can_remove_the_last_config_set() {
    let mut config = DocConfig::new();
    assert_eq!(config.config_set_order.len(), 1);
    config.delete_config_set(1, 0);
    assert!(config.config_set_order.is_empty());
    assert!(!config.config_sets.contains_key(&1));
}

#[test]
fn set_active_config_set_falls_back_to_the_first_set() {
    let mut config = DocConfig::new();
    config.set_active_config_set(Some(999));
    assert_eq!(config.active_config_set_id, 1);
}

/// `SetActiveConfigSet(id, true)`, the activation loading and loadouts use: the set is
/// switched without rebuilding the mod list or marking the build modified.
#[test]
fn set_active_config_set_does_not_trigger_rebuild_when_init_is_true() {
    let mut build = BuildState::new_build(Some(90.0), 0.0).expect("new build");
    build.doc.config.new_config_set(Some(2), Some("New Config"));
    build.unsaved = false;
    let revision = build.revision;
    build.doc.config.set_active_config_set(Some(2));
    assert_eq!(build.doc.config.active_config_set_id, 2);
    assert!(!build.unsaved);
    assert_eq!(build.revision, revision, "no recalculation");
}

/// `ConfigSetService`: each change is one undo state, and the last set cannot be deleted.
#[test]
fn the_config_set_service_adds_undo_states() {
    let mut build = BuildState::new_build(Some(90.0), 0.0).expect("new build");
    let mut undo = ConfigUndo::new(&build.doc.config);
    let start = undo.depth();
    edit::new_set(&mut build, &mut undo, "Undo Delete Test");
    assert_eq!(undo.depth(), start + 1);
    edit::copy_set(&mut build, &mut undo, 1, "Copied Config");
    assert_eq!(undo.depth(), start + 2);
    edit::rename_set(&mut build, &mut undo, 2, "Renamed Config");
    assert_eq!(undo.depth(), start + 3);
    edit::rename_set(&mut build, &mut undo, 10, "Non-existent");
    assert!(!build.doc.config.config_sets.contains_key(&10));
    let depth = undo.depth();
    edit::delete_set(&mut build, &mut undo, 3, 2);
    assert_eq!(undo.depth(), depth + 1);
    edit::delete_set(&mut build, &mut undo, 1, 0);
    assert_eq!(build.doc.config.config_set_order, vec![2]);
    let depth = undo.depth();
    edit::delete_set(&mut build, &mut undo, 2, 0);
    assert_eq!(build.doc.config.config_set_order, vec![2], "the last set cannot be deleted");
    assert_eq!(undo.depth(), depth, "a refused delete adds no undo state");
}

fn browser() -> (BuildState, ModBrowser) {
    let build = BuildState::new_build(None, 0.0).expect("new build");
    let tree = build.spec().tree.clone();
    let browser = ModBrowser::new(0, &tree);
    (build, browser)
}

#[test]
fn adding_a_mod_writes_it_to_the_group_and_closes_the_browser() {
    let (mut build, mut browser) = browser();
    let line = browser.search("").expect("a first modifier");
    let mut tab = ConfigTab::new(&build);
    tab.browser = Some(browser);
    tab.finish_browser(&mut build, BrowserOutcome::Add(line.clone()));
    assert!(tab.browser.is_none());
    assert_eq!(build.doc.config.active().custom_mods[0].text, line);
}

#[test]
fn numeric_tiers_collapse_into_one_entry_that_imports() {
    let (mut build, mut browser) = browser();
    let minion_damage: Vec<&str> = browser
        .shown_texts()
        .into_iter()
        .filter(|t| t.starts_with("Minions deal ") && t.ends_with("% increased Damage"))
        .collect();
    assert_eq!(minion_damage, vec!["Minions deal 10% increased Damage"]);
    let line = browser.search("Minions deal 10% increased Damage").expect("the entry");
    assert_eq!(line, "Minions deal 10% increased Damage");
    let mut tab = ConfigTab::new(&build);
    tab.browser = Some(browser);
    tab.finish_browser(&mut build, BrowserOutcome::Add(line));
    assert_eq!(build.doc.config.active().custom_mods[0].text, "Minions deal 10% increased Damage");
}

#[test]
fn modifiers_are_ordered_alphabetically_ignoring_values() {
    let (_, browser) = browser();
    let key = |text: &str| {
        let template = pob_lua_pattern::replace(text, "([%+-]?)%((%-?%d+%.?%d*)%-(%-?%d+%.?%d*)%)", "%1#");
        let template = pob_lua_pattern::replace(&template, "%d+%.?%d*", "#").to_lowercase();
        let words = pob_lua_pattern::replace(&pob_lua_pattern::replace(&template, "#", " "), "[^%a]+", " ");
        words.trim().to_string()
    };
    let keys: Vec<String> = browser.shown_texts().into_iter().map(key).collect();
    for pair in keys.windows(2) {
        assert!(pair[0] <= pair[1], "{} should be ordered before {}", pair[0], pair[1]);
    }
}

#[test]
fn clearing_the_search_restores_the_full_list() {
    let (_, mut browser) = browser();
    let all = browser.shown_texts().len();
    browser.search("minion damage");
    assert!(browser.shown_texts().len() < all);
    browser.search("");
    assert_eq!(browser.shown_texts().len(), all);
}

#[test]
fn the_browser_lists_only_lines_the_parser_accepts() {
    let (_, browser) = browser();
    for text in browser.shown_texts() {
        let (list, extra) = pob_modparser::parse_mod(text, false);
        assert!(list.is_some(), "unsupported browser modifier: {text}");
        assert!(extra.is_none(), "partially supported browser modifier: {text}");
    }
}

#[test]
fn the_browser_opens_with_the_search_ready_for_typing() {
    let (_, mut browser) = browser();
    let ctx = Context::default();
    for events in [Vec::new(), Vec::new(), vec![Event::Text("m".into())]] {
        let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0))), events, ..Default::default() };
        ctx.run_ui(input, |ui| {
            browser.show(ui.ctx());
        })
        .drop_without_applying_deltas();
    }
    assert_eq!(browser.search_text(), "m");
}

/// The enable box tooltip compares the build with the group flipped on a copy.
#[test]
fn previewing_a_group_toggle_leaves_the_build_alone() {
    let mut build = BuildState::new_build(Some(90.0), 0.0).expect("new build");
    let mut undo = ConfigUndo::new(&build.doc.config);
    edit::edit_custom_mods(&mut build, &mut undo, |blocks| blocks[0] = CustomModBlock { title: "Default".into(), enabled: true, text: "+100 to maximum Life".into() });
    build.unsaved = false;
    let revision = build.revision;
    let lines = CompareCache::default().lines(&mut build, &Settings::default(), "customModBlock:0:false", "^7Disabling this group will give you:", |config| {
        config.active_mut().custom_mods[0].enabled = false;
    });
    assert!(lines.iter().any(|l| l.contains("Life")), "{lines:?}");
    assert_eq!(build.revision, revision);
    assert!(build.doc.config.active().custom_mods[0].enabled);
    assert!(!build.unsaved);
}

fn option(var: &str) -> &'static pob_build::config::ConfigOption {
    config_options().iter().find(|r| r.var.as_deref() == Some(var)).unwrap_or_else(|| panic!("no option {var}"))
}

fn load_xml(text: &str, name: &str) -> BuildState {
    let path = std::env::temp_dir().join(format!("pob-config-spec-{}-{}.xml", std::process::id(), name.replace(' ', "-")));
    std::fs::write(&path, text).expect("write build");
    let build = BuildState::load(&path, name.into(), String::new()).unwrap_or_else(|e| panic!("{name}: {e:#}"));
    let _ = std::fs::remove_file(&path);
    build
}
