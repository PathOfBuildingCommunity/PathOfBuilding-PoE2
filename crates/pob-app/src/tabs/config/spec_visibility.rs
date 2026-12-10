//! Config options shown from the Rust calculation, against the same scenario in Lua:
//! `spec/System/TestMinionRage_spec.lua` (the Rage options) and the config part of
//! `spec/System/TestSkills_spec.lua` "Test granted skills with exposure stats make exposure
//! configurable".

use pob_build::BuildDocument;
use pob_build::config::config_options;
use pob_build::sections::{ItemEntry, ItemSetEntry, ItemSlot};
use pob_build::skills::{GemInstance as DocGem, SkillsTab as DocSkills, SocketGroup as DocGroup};
use pob_oracle::Oracle;

use super::visibility::{Filter, GateContext, row_state};
use crate::build::state::BuildState;

/// The spec's `setupMinionSkill`: a group of gems by id, made the main skill.
const LUA_MINION_SKILL: &str = r#"
newBuild()
local gemList = { }
for _, gem in ipairs(__gems) do
    table.insert(gemList, { gemId = gem[1], level = gem[2], quality = 0, enabled = true, count = 1, enableGlobal1 = true, enableGlobal2 = true })
end
local socketGroup = { enabled = true, gemList = gemList }
table.insert(build.skillsTab.socketGroupList, socketGroup)
build.skillsTab:ProcessSocketGroup(socketGroup)
local groupIndex = #build.skillsTab.socketGroupList
build.mainSocketGroup = groupIndex
build.calcsTab.input.skill_number = groupIndex
socketGroup.mainActiveSkill = 1
socketGroup.mainActiveSkillCalcs = 1
build.buildFlag = true
build.modFlag = true
runCallback("OnFrame")
build.calcsTab:BuildOutput()
runCallback("OnFrame")
"#;

const LUA_PLAYER_RAGE: &str = r#"
newBuild()
build.itemsTab:CreateDisplayItemFromRaw("New Item\nMarauding Mace\nQuality: 0")
build.itemsTab:AddDisplayItem()
build.skillsTab:PasteSocketGroup("Earthquake 20/0  1\nRage III 1/0  1")
runCallback("OnFrame")
"#;

const LUA_EXPOSURE_NODES: &str = r#"
newBuild()
build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
local spec = build.spec
for _, id in ipairs({ 57141, 18940 }) do
    local node = spec.nodes[id]
    node.alloc = true
    spec.allocNodes[id] = node
end
build.buildFlag = true
runCallback("OnFrame")
build.calcsTab.input.skill_number = 1
build.buildFlag = true
runCallback("OnFrame")
"#;

const LUA_SHOWN: &str = r#"
local shown = { }
for i, var in ipairs(__vars) do shown[i] = build.configTab.varControls[var]:GetProperty("shown") and true or false end
return shown
"#;

const BRUTE: &str = "Metadata/Items/Gems/SkillGemSkeletalBrute";
const REAVER: &str = "Metadata/Items/Gems/SkillGemSkeletalReaver";
const RAGE_III: &str = "Metadata/Items/Gems/SkillGemRageSupportThree";

#[test]
fn shows_minion_rage_for_a_minion_supported_by_rage_iii() {
    let gems = [(BRUTE, 20.0), (RAGE_III, 1.0)];
    let build = minion_skill(&gems);
    assert_eq!(shown(&build, &["multiplierMinionRage", "multiplierRage"], &lua_minion_skill(&gems)), [true, false]);
}

#[test]
fn shows_player_rage_for_a_player_skill_supported_by_rage_iii() {
    let mut doc = BuildDocument::new();
    doc.items.items.push(ItemEntry { id: Some(1.0), raw: "New Item\nMarauding Mace\nQuality: 0".into(), ..Default::default() });
    let set = doc.items.item_sets.get_mut(&1).expect("item set");
    set.entries.push(ItemSetEntry::Slot(ItemSlot { name: "Weapon 1".into(), item_id: Some(1.0), ..Default::default() }));
    let gems = vec![DocGem::new("Earthquake", 20.0, 0.0), DocGem::new("Rage III", 1.0, 0.0)];
    let build = with_group(doc, gems);
    assert_eq!(shown(&build, &["multiplierRage", "multiplierMinionRage"], LUA_PLAYER_RAGE), [true, false]);
}

#[test]
fn shows_minion_rage_for_skeletal_reavers_without_rage_support() {
    let gems = [(REAVER, 20.0)];
    let build = minion_skill(&gems);
    assert_eq!(shown(&build, &["multiplierMinionRage"], &lua_minion_skill(&gems)), [true]);
}

/// The nodes are marked allocated without a path, as the spec does.
#[test]
fn granted_skills_with_exposure_stats_make_exposure_configurable() {
    let mut build = with_group(BuildDocument::new(), vec![DocGem::new("Fireball", 20.0, 0.0)]);
    {
        let mut spec = build.spec_mut();
        for id in [57141, 18940] {
            spec.nodes.get_mut(&id).expect("node").alloc = true;
            spec.alloc_nodes.insert(id);
        }
    }
    build.recalc();
    assert_eq!(shown(&build, &["conditionEnemyFireExposure"], LUA_EXPOSURE_NODES), [true]);
}

fn minion_skill(gems: &[(&str, f64)]) -> BuildState {
    let gem_list = gems
        .iter()
        .map(|(id, level)| DocGem { gem_id: Some(id.to_string()), enable_global2: true, ..DocGem::new("", *level, 0.0) })
        .collect();
    with_group(BuildDocument::new(), gem_list)
}

fn lua_minion_skill(gems: &[(&str, f64)]) -> String {
    let list: Vec<String> = gems.iter().map(|(id, level)| format!("{{ {id:?}, {level} }}")).collect();
    format!("__gems = {{ {} }}\n{LUA_MINION_SKILL}", list.join(", "))
}

/// The document with one socket group, processed (`ProcessSocketGroup`), as the main skill.
fn with_group(mut doc: BuildDocument, gem_list: Vec<DocGem>) -> BuildState {
    let mut group = DocGroup { enabled: true, set1: true, set2: true, main_active_skill: Some(1.0), main_active_skill_calcs: Some(1.0), gem_list, ..Default::default() };
    DocSkills::process_socket_group(&mut group);
    doc.skills.active_mut().socket_groups.push(group);
    doc.build.main_socket_group = 1.0;
    let build = BuildState::from_doc(doc, None, "spec".into(), String::new()).expect("build");
    assert!(build.env.is_some(), "the Rust calculation failed: {:?}", build.calc_error);
    build
}

/// Whether the Rust tab shows each option, checked against the Lua tab after `lua_setup`.
fn shown(build: &BuildState, vars: &[&str], lua_setup: &str) -> Vec<bool> {
    let spec = build.spec();
    let ctx = GateContext { config: &build.doc.config, env: build.env.as_deref(), spec: &spec };
    let got: Vec<bool> = vars
        .iter()
        .map(|var| {
            let row = config_options().iter().find(|r| r.var.as_deref() == Some(var)).unwrap_or_else(|| panic!("no option {var}"));
            row_state(row, &ctx, &Filter::default()).shown
        })
        .collect();
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    oracle.lua().globals().set("__vars", vars.to_vec()).unwrap();
    let lua = oracle.eval_json(&format!("{lua_setup}\n{LUA_SHOWN}")).expect("Lua scenario");
    let want: Vec<bool> = lua.as_array().expect("shown list").iter().map(|v| v.as_bool().unwrap_or(false)).collect();
    assert_eq!(got, want, "{vars:?}: Rust against Lua");
    got
}

