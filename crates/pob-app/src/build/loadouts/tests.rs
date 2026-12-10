//! The loadouts dropdown against `buildMode:SyncLoadouts` and `SetActiveLoadout` for a build
//! with sets linked by name, by `{link}`, and sets that link to nothing.

use pob_engine::LATEST_TREE_VERSION;
use pob_oracle::Oracle;
use serde_json::Value as Json;

use super::LoadoutsControl;
use crate::tabs::tree::power::test_build::load_state;

const TREES: [&str; 5] = ["Leveling", "Endgame", "Boss {1}", "Mapping {2,3}", "Orphan"];
const ITEMS: [&str; 4] = ["Leveling", "Endgame", "Boss gear {1}", "Map gear {2}"];
const SKILLS: [&str; 4] = ["Leveling", "Endgame", "Boss skills {1}", "Map skills {2}"];
const CONFIGS: [&str; 4] = ["Leveling", "Endgame", "Boss {1}", "Maps {2,3}"];

const LUA_SYNC: &str = r#"
newBuild()
local tt, it, st, ct = build.treeTab, build.itemsTab, build.skillsTab, build.configTab
tt.specList[1].title = __trees[1]
for i = 2, #__trees do
    local spec = new("PassiveSpec"):PassiveSpec(build, latestTreeVersion)
    spec.title = __trees[i]
    table.insert(tt.specList, spec)
end
it.itemSets[it.itemSetOrderList[1]].title = __items[1]
for i = 2, #__items do it:NewItemSet(i, __items[i]) end
st.skillSets[st.skillSetOrderList[1]].title = __skills[1]
for i = 2, #__skills do st:NewSkillSet(i, __skills[i]) end
ct.configSets[ct.configSetOrderList[1]].title = __configs[1]
for i = 2, #__configs do ct:NewConfigSet(i, __configs[i]) end
build:SyncLoadouts()
local function selection(name)
    return { name = name, sel = build.controls.buildLoadouts.selIndex, spec = tt.activeSpec,
        item = it.activeItemSetId, skill = st.activeSkillSetId, config = ct.activeConfigSetId }
end
local list = { }
for i, entry in ipairs(build.controls.buildLoadouts.list) do list[i] = entry end
local out = { xml = build:SaveDB("x"), list = list, initial = selection(""), picks = { } }
for _, name in ipairs(list) do
    if not name:match("^%^7%^7") then
        build:SetActiveLoadout(build:GetLoadoutByName(name))
        table.insert(out.picks, selection(name))
    end
end
-- A tree whose sets aren't all active selects no loadout.
it:SetActiveItemSet(1)
build:SyncLoadouts()
table.insert(out.picks, selection("(item set 1 only)"))
return out
"#;

#[test]
fn sync_and_selection_match_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let globals = oracle.lua().globals();
    globals.set("__trees", TREES.to_vec()).unwrap();
    globals.set("__items", ITEMS.to_vec()).unwrap();
    globals.set("__skills", SKILLS.to_vec()).unwrap();
    globals.set("__configs", CONFIGS.to_vec()).unwrap();
    let lua = oracle.eval_json(LUA_SYNC).expect("Lua loadouts");
    let want_list: Vec<&str> = lua["list"].as_array().expect("list").iter().filter_map(Json::as_str).collect();
    assert!(want_list.contains(&"Boss {1}") && want_list.contains(&"Mapping {2}"), "linked loadouts: {want_list:?}");

    let mut state = load_state(lua["xml"].as_str().expect("xml"));
    let mut control = LoadoutsControl::default();
    control.sync(&state.doc);
    assert_eq!(control.loadouts.list, want_list);
    assert_selection(&control, &state, &lua["initial"]);

    let picks = lua["picks"].as_array().expect("picks");
    let (last, loadouts) = picks.split_last().expect("picks");
    for pick in loadouts {
        let name = pick["name"].as_str().unwrap();
        let loadout = control.loadouts.by_name(&state.doc, name, LATEST_TREE_VERSION).unwrap_or_else(|| panic!("{name}: no loadout"));
        control.set_active(&mut state, loadout);
        assert_selection(&control, &state, pick);
    }
    state.doc.items.active_item_set_id = 1;
    control.sync(&state.doc);
    assert_selection(&control, &state, last);
}

fn assert_selection(control: &LoadoutsControl, state: &crate::build::state::BuildState, want: &Json) {
    let name = want["name"].as_str().unwrap_or_default();
    let doc = &state.doc;
    let got = (control.selected + 1, doc.tree.active_spec, doc.items.active_item_set_id, doc.skills.active_skill_set_id, doc.config.active_config_set_id);
    let num = |key: &str| want[key].as_f64().unwrap_or_else(|| panic!("{name}: Lua has no {key}"));
    let expected = (num("sel") as usize, num("spec"), num("item") as u32, num("skill") as u32, num("config") as u32);
    assert_eq!(got, expected, "{name}: (dropdown entry, spec, item set, skill set, config set)");
}

/// Manage Loadouts' drag: `ListControl` moves the row in `loadoutsList`, then
/// `OnOrderChange` runs `buildMode:ReorderLoadout`.
const LUA_REORDER: &str = r#"
newBuild()
local tt, it, st, ct = build.treeTab, build.itemsTab, build.skillsTab, build.configTab
tt.specList[1].title = __trees[1]
for i = 2, #__trees do
    local spec = new("PassiveSpec"):PassiveSpec(build, latestTreeVersion)
    spec.title = __trees[i]
    table.insert(tt.specList, spec)
end
it.itemSets[it.itemSetOrderList[1]].title = __sets[1]
st.skillSets[st.skillSetOrderList[1]].title = __sets[1]
ct.configSets[ct.configSetOrderList[1]].title = __sets[1]
for i = 2, #__sets do
    it:NewItemSet(i, __sets[i])
    st:NewSkillSet(i, __sets[i])
    ct:NewConfigSet(i, __sets[i])
end
build:SyncLoadouts()
build:SetActiveLoadout(build:GetLoadoutByName(__active))
local function state()
    local order = { }
    for i, spec in ipairs(tt.specList) do order[i] = spec.title or "Default" end
    return { order = order, spec = tt.activeSpec, item = it.activeItemSetId, skill = st.activeSkillSetId, config = ct.activeConfigSetId }
end
local out = { xml = build:SaveDB("x"), steps = { } }
for _, move in ipairs(__moves) do
    local old, new = move[1], move[2]
    local list = build.loadoutsList
    table.insert(list, new, table.remove(list, old))
    build:ReorderLoadout(old, new)
    table.insert(out.steps, state())
end
return out
"#;

#[test]
fn reorder_matches_lua() {
    use pob_build::loadouts::Loadouts;

    use super::reorder::reorder_loadout;

    // Every tree a loadout (the tree moves directly), and trees mixed with linked and
    // unmatched ones (the loadout trees swap places around them).
    let cases: [(&[&str], &[&str], &str, &[(usize, usize)]); 2] = [
        (&["Alpha", "Beta", "Gamma"], &["Alpha", "Beta", "Gamma"], "Beta", &[(1, 3), (3, 2), (2, 1), (1, 1)]),
        (
            &["Leveling", "Boss {1}", "Endgame", "Orphan", "Mapping", "Boss gear {1}"],
            &["Leveling", "Endgame", "Mapping", "Boss gear {1}"],
            "Endgame",
            &[(1, 3), (3, 1), (2, 3), (1, 2)],
        ),
    ];
    for (trees, sets, active, moves) in cases {
        let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
        let globals = oracle.lua().globals();
        globals.set("__trees", trees.to_vec()).unwrap();
        globals.set("__sets", sets.to_vec()).unwrap();
        globals.set("__active", active).unwrap();
        globals.set("__moves", moves.iter().map(|(a, b)| vec![*a, *b]).collect::<Vec<_>>()).unwrap();
        let lua = oracle.eval_json(LUA_REORDER).expect("Lua reorder");
        let mut state = load_state(lua["xml"].as_str().expect("xml"));
        let steps = lua["steps"].as_array().expect("steps");
        for ((old, new), want) in moves.iter().zip(steps) {
            let loadouts = Loadouts::sync(&state.doc, LATEST_TREE_VERSION);
            reorder_loadout(&mut state, &loadouts, *old, *new);
            let doc = &state.doc;
            let order: Vec<String> = doc.tree.specs.iter().map(|s| s.title.clone().unwrap_or_else(|| "Default".into())).collect();
            let want_order: Vec<String> = want["order"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
            assert_eq!(order, want_order, "{trees:?}: tree order after moving {old} to {new}");
            let got = (doc.tree.active_spec, doc.items.active_item_set_id, doc.skills.active_skill_set_id, doc.config.active_config_set_id);
            let num = |key: &str| want[key].as_f64().unwrap();
            let expected = (num("spec"), num("item") as u32, num("skill") as u32, num("config") as u32);
            assert_eq!(got, expected, "{trees:?}: (tree, item, skill, config set) after moving {old} to {new}");
            assert_eq!(state.spec().title.clone().unwrap_or_default(), order[doc.tree.active_spec as usize - 1], "the live tree is the active one");
        }
    }
}
