//! `spec/System/TestSkills_spec.lua` cases on minion skills: the side bar's minion and
//! minion skill selectors, the socket group tooltip and a character import.

use pob_engine::import::{ImportOptions, import_items_and_skills, import_passive_tree_and_jewels};
use pob_oracle::Oracle;
use serde_json::json;

use super::SkillsTab;
use super::edit::group_at;
use super::group_tooltip::group_tooltip;
use super::main_skill::{main_display_skill, minion_choices, minion_skill_lists};
use crate::build::state::BuildState;

fn new_build() -> BuildState {
    BuildState::new_build(None, 0.0).expect("new build")
}

fn build_with(text: &str) -> BuildState {
    let mut build = new_build();
    SkillsTab::default().paste(&mut build, text);
    build
}

/// The side bar's minion selectors after a Skeletal Sniper group was pasted.
const LUA_SNIPER_CONTROLS: &str = r#"
newBuild()
build.skillsTab:PasteSocketGroup("Skeletal Sniper 20/0  1")
runCallback("OnFrame")
local controls = build.controls
return {
    minion = controls.mainSkillMinion.shown and true or false,
    minionSkill = controls.mainSkillMinionSkill.shown and true or false,
    skills = controls.mainSkillMinionSkill.list,
}
"#;

#[test]
fn uses_granted_effect_minion_list_when_active_skill_minion_list_is_missing() {
    let build = build_with("Skeletal Sniper 20/0  1");
    let skill = main_display_skill(&build).expect("main skill");
    assert!(skill.active_effect.granted_effect.minion_list.iter().any(|id| id == "RaisedSkeletonSniper"));
    skill.minion_list.borrow_mut().clear();
    let src = skill.active_effect.src_instance.clone().expect("source gem");
    let choices = minion_choices(&build, &skill, &src).expect("the minion selector is shown");
    assert_eq!(choices.labels[0], "Skeletal Sniper");
    assert_eq!(choices.minion_id(0), Some("RaisedSkeletonSniper"));
}

#[test]
fn populates_minion_skill_list_and_ui_controls_after_full_on_frame_cycle() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let lua = oracle.eval_json(LUA_SNIPER_CONTROLS).expect("Lua build");
    let build = build_with("Skeletal Sniper 20/0  1");
    let env = build.env.as_ref().expect("calculated");
    let minion = env.minion().expect("the calculation creates the minion");
    assert!(!minion.active_skills().is_empty(), "the minion has skills");
    assert!(minion.main_skill.borrow().is_some(), "the minion's main skill is selected");

    let skill = main_display_skill(&build).expect("main skill");
    let src = skill.active_effect.src_instance.clone().expect("source gem");
    assert!(minion_choices(&build, &skill, &src).is_some(), "the minion dropdown is shown");
    let lists = minion_skill_lists(&skill, &src).expect("the minion skill dropdown is shown");
    assert!(!lists.skills.is_empty());
    assert_eq!(lua["minion"], json!(true));
    assert_eq!(lua["minionSkill"], json!(true));
    assert_eq!(json!(lists.skills), lua["skills"]);
}

#[test]
fn does_not_crash_rendering_socket_tooltip_when_minion_skill_selection_is_missing() {
    let build = build_with("Skeletal Sniper 20/0  1");
    let group = group_at(&build, 0).expect("group");
    let skill = group.borrow().display_skill_list.as_ref().and_then(|l| l.first()).and_then(|w| w.upgrade()).expect("display skill");
    let minion = skill.minion.borrow().clone().expect("minion");
    *minion.main_skill.borrow_mut() = None;
    let tip = group_tooltip(&build, &group.borrow());
    assert!(!tip.lines.is_empty());
}

#[test]
fn does_not_crash_when_importing_a_character_with_a_minion_main_skill_and_passive_tree() {
    let mut build = new_build();
    let character = json!({
        "level": 50,
        "class": "Witch2",
        "league": "Test",
        "equipment": [],
        "skills": [{
            "support": false,
            "typeLine": "Skeletal Sniper",
            "properties": [
                { "name": "Level", "values": [["20", 0]] },
                { "name": "Quality", "values": [["+0%", 0]] },
            ],
        }],
    });
    let options = ImportOptions { clear_skills: true, clear_items: false, ..Default::default() };
    import_items_and_skills(&mut build, &character, &options);
    let tree = json!({
        "name": "TestMinionImport",
        "class": "Witch2",
        "league": "Test",
        "level": 50,
        "jewels": [],
        "passives": { "hashes": [], "specialisations": {}, "skill_overrides": {}, "jewel_data": {}, "quest_stats": {} },
    });
    import_passive_tree_and_jewels(&mut build, &tree, &options);
    build.recalc();

    let env = build.env.as_ref().unwrap_or_else(|| panic!("the calculation failed: {:?}", build.calc_error));
    let minion = env.minion().expect("minion should exist after import");
    assert!(!minion.active_skills().is_empty(), "activeSkillList should be populated");
    assert!(minion.main_skill.borrow().is_some(), "mainSkill should be set");
}
