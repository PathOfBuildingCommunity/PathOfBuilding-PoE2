//! The tab's logic against the Lua `SkillsTab`, `GemSelectControl` and `GemTooltip` on
//! generated builds: gem tooltips, the gem search list and its DPS sort, the `<Skills>`
//! section saved after the same edits on both sides, and copy / paste of groups.

use std::path::PathBuf;
use std::time::Duration;

use pob_build::skills::gem_name;
use pob_build::xml::{self, XmlChild, XmlNode};
use pob_oracle::Oracle;
use serde_json::Value as Json;

use super::clipboard::{copy_text, parse_paste};
use super::context::{tooltip_context, tooltip_gem};
use super::edit::{self, GemEdit, GroupEdit, group_at};
use super::gem_search::{GemFilter, build_list, populate};
use super::gem_sort::{SortCache, SortSettings};
use super::gem_tooltip::{TipOptions, gem_tooltip};
use super::tooltip::TipLine;
use crate::build::state::BuildState;
use crate::settings::Settings;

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
build.buildFlag = true
runCallback("OnFrame")
"#;

const LUA_SAVE: &str = r#"return build:SaveDB("code")"#;

const LUA_TOOLTIPS: &str = r#"
local GemTooltip = LoadModule("Classes/GemTooltip")
main.showFlavourText = true
main.notSupportedModTooltips = true
local out = { }
for gi, group in ipairs(build.skillsTab.socketGroupList) do
    for i, gem in ipairs(group.gemList) do
        if gem.gemData then
            local lines = { }
            local tip = { AddBuildPlannerNote = new("Tooltip"):Tooltip().AddBuildPlannerNote }
            function tip:AddLine(size, text) lines[#lines + 1] = { size = size, text = text } end
            function tip:AddSeparator(size) lines[#lines + 1] = { sep = size } end
            GemTooltip.AddGemTooltip(tip, build, gem, { includeBuildPlannerNote = true })
            out[#out + 1] = { name = gem.nameSpec, lines = lines }
        end
    end
end
return out
"#;

struct Case {
    name: &'static str,
    class_id: u32,
    groups: &'static [&'static str],
}

const CASES: [Case; 3] = [
    Case {
        name: "spark",
        class_id: 7,
        groups: &["Label: Main\nSpark 20/0  1\nControlled Destruction 20/0  1\nPierce II 20/0  1", "Ice Nova 15/10  1", "Despair 18/0  1"],
    },
    Case { name: "shield charge", class_id: 6, groups: &["Label: Main\nShield Charge 15/0  1", "Raise Shield 15/0  1", "Boneshatter 12/5  1"] },
    Case { name: "spirit minions", class_id: 1, groups: &["Raging Spirits 20/0  1\nMinion Instability 20/0  1", "Skeletal Arsonist 18/0  1"] },
];

#[test]
fn gem_tooltips_match_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let settings = Settings::default();
    for case in &CASES {
        make_lua_build(&oracle, case);
        let lua = oracle.eval_json(LUA_TOOLTIPS).unwrap_or_else(|e| panic!("{}: {e}", case.name));
        let build = load_rust_build(&oracle, case.name);
        let ctx = tooltip_context(&build, &settings);
        let mut rust = Vec::new();
        for group in build.calc.socket_groups() {
            for gem in &group.borrow().gem_list {
                let Some(tg) = tooltip_gem(&gem.borrow(), None) else { continue };
                rust.push((gem.borrow().name_spec.clone(), gem_tooltip(&ctx, &tg, TipOptions { note: true, ..Default::default() }).lines));
            }
        }
        let want = lua.as_array().expect("tooltip list");
        assert_eq!(rust.len(), want.len(), "{}: gem count", case.name);
        for ((name, lines), want) in rust.iter().zip(want) {
            let label = format!("{} / {name}", case.name);
            assert_eq!(name, want["name"].as_str().unwrap_or_default(), "{label}: gem order");
            let got: Vec<String> = lines.iter().map(line_key).collect();
            let expected: Vec<String> = want["lines"].as_array().into_iter().flatten().map(lua_line_key).collect();
            assert!(got.len() > 4, "{label}: the tooltip is nearly empty");
            assert_eq!(got, expected, "{label}");
        }
    }
}

/// A spectre and a companion with their minions picked (as the Calcs tab's minion selector
/// names them), and gem notes using the build planner markup.
const LUA_MINIONS_AND_NOTES: &str = r#"
local function firstMinion(field)
    local ids = { }
    for id, minion in pairs(data.spectres) do
        if minion[field] then table.insert(ids, id) end
    end
    table.sort(ids)
    return ids[1], data.spectres[ids[1]].name
end
local groups = build.skillsTab.socketGroupList
local spectre, spectreName = firstMinion("spectreReservation")
local companion, companionName = firstMinion("companionReservation")
table.insert(build.spectreList, spectre)
table.insert(build.beastList, companion)
groups[1].gemList[1].skillMinion, groups[1].gemList[1].nameSpec = spectre, "Spectre: " .. spectreName
groups[2].gemList[1].skillMinion, groups[2].gemList[1].nameSpec = companion, "Companion: " .. companionName
for gi, note in ipairs(__notes) do groups[gi].gemList[1].note = note end
build.buildFlag = true
runCallback("OnFrame")
"#;

const NOTES: [&str; 2] = [
    "<red>{Swap} at level <rgb(40, 200, 40)>{12 <b>{now}}\n<l>{A large line}\n<s>{small <red>{nested} text}\nplain <rgb(300,1,1)>{bad} <u>{under} <x>{y}",
    "^xFFAA00Coloured ^7text\n<m>{<rgb(1,2,3)>{two\nlines}}\n<i>{italic} unclosed <red>{open",
];

#[test]
fn minion_reservation_and_gem_notes_match_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let settings = Settings::default();
    let case = Case { name: "minions", class_id: 1, groups: &["Summon Spectre 20/0  1", "Tamed Companion 20/0  1"] };
    make_lua_build(&oracle, &case);
    oracle.lua().globals().set("__notes", NOTES.to_vec()).unwrap();
    oracle.exec(LUA_MINIONS_AND_NOTES).expect("Lua minions");
    let lua = oracle.eval_json(LUA_TOOLTIPS).expect("Lua tooltips");
    let build = load_rust_build(&oracle, case.name);
    let ctx = tooltip_context(&build, &settings);
    let groups = build.calc.socket_groups();
    for (index, want) in lua.as_array().expect("tooltip list").iter().enumerate() {
        let gem = groups[index].borrow().gem_list[0].clone();
        let tg = tooltip_gem(&gem.borrow(), Some(NOTES[index].to_string())).expect("gem data");
        let got: Vec<String> = gem_tooltip(&ctx, &tg, TipOptions { note: true, ..Default::default() }).lines.iter().map(line_key).collect();
        let expected: Vec<String> = want["lines"].as_array().into_iter().flatten().map(lua_line_key).collect();
        assert!(expected.iter().any(|l| l.contains("Reservation: ^7")), "{expected:?}");
        assert_eq!(got, expected, "{}", gem.borrow().name_spec);
    }
}

#[test]
fn gem_search_lists_match_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let case = &CASES[0];
    make_lua_build(&oracle, case);
    let searches = ["", "spark", "nova", "cd", "fire", ":lightning:-support", "aoe", "active", ":dex", "zzz"];
    let globals = oracle.lua().globals();
    globals.set("__searches", searches.to_vec()).unwrap();
    let lua = oracle
        .eval_json(
            r#"
            local tab = build.skillsTab
            tab.sortGemsByDPS = false
            tab:SetDisplayGroup(tab.socketGroupList[1])
            local control = tab.gemSlots[4].nameSpec
            control:UpdateSortCache()
            local out = { }
            for i, search in ipairs(__searches) do
                control:BuildList(search)
                local names = { }
                if not control.noMatches then
                    for j, id in ipairs(control.list) do names[j] = control.gems[id].name end
                end
                out[i] = names
            end
            return out
            "#,
        )
        .expect("Lua gem lists");
    let mut build = load_rust_build(&oracle, case.name);
    build.doc.skills.sort_gems_by_dps = false;
    let group = group_at(&build, 0).expect("first group");
    let cache = sort_cache(&build, &group, 3);
    let filter = GemFilter::new(&build.doc.skills, build.doc.build.character_level, None);
    for (search, want) in searches.iter().zip(lua.as_array().expect("lists")) {
        let got = gem_names(&build_list(&cache.gems, &filter, search, &cache.keys));
        let want: Vec<String> = want.as_array().into_iter().flatten().filter_map(|n| n.as_str().map(String::from)).collect();
        if !search.is_empty() && *search != "zzz" {
            assert!(!got.is_empty(), "search {search:?} found nothing");
        }
        assert_same_list(&got, &want, &format!("search {search:?}"));
    }
}

#[test]
fn gem_dps_sort_matches_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let case = Case { name: "dps sort", class_id: 7, groups: &["Label: Main\nSpark 20/0  1"] };
    make_lua_build(&oracle, &case);
    let lua = oracle
        .eval_json(
            r#"
            local tab = build.skillsTab
            tab.sortGemsByDPS = true
            tab.sortGemsByDPSField = "CombinedDPS"
            tab:SetDisplayGroup(tab.socketGroupList[1])
            local control = tab.gemSlots[2].nameSpec
            control:UpdateSortCache()
            control:BuildList("")
            local co = coroutine.create(function() control:DPSBuilder() end)
            while coroutine.status(co) ~= "dead" do assert(coroutine.resume(co)) end
            control:BuildList("")
            local names, dps = { }, { }
            for j, id in ipairs(control.list) do
                names[j] = control.gems[id].name
                dps[j] = control.sortCache.dps[id]
            end
            return { names = names, dps = dps }
            "#,
        )
        .expect("Lua DPS sort");
    let mut build = load_rust_build(&oracle, case.name);
    build.doc.skills.sort_gems_by_dps = true;
    build.doc.skills.sort_gems_by_dps_field = "CombinedDPS".into();
    let group = group_at(&build, 0).expect("first group");
    let mut cache = sort_cache(&build, &group, 1);
    while !cache.is_done() {
        cache.step(&mut build, &group, Duration::from_secs(60));
    }
    let filter = GemFilter::new(&build.doc.skills, build.doc.build.character_level, None);
    let list = build_list(&cache.gems, &filter, "", &cache.keys);
    let want_names: Vec<String> = lua["names"].as_array().into_iter().flatten().filter_map(|n| n.as_str().map(String::from)).collect();
    let want_dps: Vec<f64> = lua["dps"].as_array().into_iter().flatten().map(|d| d.as_f64().unwrap_or_default()).collect();
    assert_same_list(&gem_names(&list), &want_names, "DPS sort");
    let got_dps: Vec<f64> = list.iter().map(|id| cache.keys.dps[id]).collect();
    for (i, (got, want)) in got_dps.iter().zip(&want_dps).enumerate() {
        assert!((got - want).abs() <= want.abs() * 1e-9, "{}: rust {got}, lua {want}", want_names[i]);
    }
    assert!(got_dps.iter().any(|d| *d != got_dps[0]), "the sort found no DPS differences");
}

#[test]
fn edits_save_the_same_skills_as_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let case = &CASES[0];
    make_lua_build(&oracle, case);
    settle_lua_build(&oracle);
    let mut build = load_rust_build(&oracle, case.name);
    let fireball = gem_id("Fireball");
    let destruction = gem_id("Controlled Destruction");

    let index = edit::new_group(&mut build);
    let group = group_at(&build, index).expect("new group");
    edit::edit_group(&mut build, &group, GroupEdit::Label("Fire".into()));
    edit::change_gem(&mut build, &group, 0, picked(&fireball));
    edit::edit_gem(&mut build, &group, 0, GemEdit::Level(Some(15.0)));
    edit::edit_gem(&mut build, &group, 0, GemEdit::Quality(Some(10.0)));
    edit::change_gem(&mut build, &group, 1, picked(&destruction));
    edit::edit_gem(&mut build, &group, 1, GemEdit::Enabled(false));
    edit::edit_group(&mut build, &group, GroupEdit::IncludeInFullDps(true));
    let first = group_at(&build, 0).expect("first group");
    edit::edit_gem(&mut build, &first, 2, GemEdit::Delete);
    edit::edit_gem(&mut build, &first, 0, GemEdit::Count(Some(3.0)));
    edit::toggle_group_enabled(&mut build, 2);
    edit::set_main_group(&mut build, index);
    edit::new_group(&mut build);

    let globals = oracle.lua().globals();
    globals.set("__fireball", fireball.as_str()).unwrap();
    globals.set("__destruction", destruction.as_str()).unwrap();
    oracle
        .exec(
            r#"
            local tab = build.skillsTab
            local function check(control, state) control.state = state control.changeFunc(state) end
            tab.controls.groupList.controls.new.onClick()
            tab.controls.groupLabel:SetText("Fire", true)
            tab.gemSlots[1].nameSpec.gemChangeFunc(__fireball, true, false, true)
            tab.gemSlots[1].level:SetText("15", true)
            tab.gemSlots[1].quality:SetText("10", true)
            tab.gemSlots[2].nameSpec.gemChangeFunc(__destruction, true, false, true)
            check(tab.gemSlots[2].enabled, false)
            check(tab.controls.includeInFullDPS, true)
            local fire = tab.displayGroup
            tab:SetDisplayGroup(tab.socketGroupList[1])
            tab.controls.gemSlot3Delete.onClick()
            tab.gemSlots[1].count:SetText("3", true)
            local third = tab.socketGroupList[3]
            third.enabled = not third.enabled
            build.mainSocketGroup = #tab.socketGroupList
            tab.controls.groupList.controls.new.onClick()
            tab:SetDisplayGroup(fire)
            build.buildFlag = true
            runCallback("OnFrame")
            "#,
        )
        .expect("Lua edits");
    let lua_xml = oracle.eval_json(LUA_SAVE).expect("Lua save");
    let lua_xml = lua_xml.as_str().expect("xml text");
    assert!(lua_xml.contains(r#"mainActiveSkillCalcs="nil""#), "new Lua groups leave the calcs skill unset");
    build.sync_spec_to_doc();
    let rust_xml = build.doc.save();
    let lines = |text: &str| xml::compose(&section(text, "Skills")).lines().map(String::from).collect::<Vec<_>>();
    assert_same_list(&lines(&rust_xml), &lines(lua_xml), "<Skills>");
    assert_eq!(section(&rust_xml, "Build").attr("mainSocketGroup"), section(lua_xml, "Build").attr("mainSocketGroup"));

    let reloaded = load_xml(&rust_xml, "skills-reload");
    let groups = reloaded.calc.socket_groups();
    let fire = groups[groups.len() - 2].borrow().clone();
    assert_eq!(fire.label.as_deref(), Some("Fire"));
    assert!(fire.include_in_full_dps);
    assert_eq!(fire.gem_list.len(), 2);
    assert!(!fire.gem_list[1].borrow().enabled);
    assert_eq!(reloaded.main_socket_group(), groups.len() - 1);
}

#[test]
fn skill_sets_and_undo_round_trip() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    make_lua_build(&oracle, &CASES[0]);
    let mut build = load_rust_build(&oracle, "skill sets");
    let groups_before = build.calc.socket_groups().len();
    let mut undo = super::undo::Undo::default();
    undo.reset(&build);

    assert_eq!(super::sets::apply(&mut build, super::sets::SetAction::New("Bossing".into())), Some(true));
    undo.add(&build);
    assert_eq!(build.doc.skills.skill_set_order.len(), 2);
    assert!(build.calc.socket_groups().iter().all(|g| g.borrow().source.is_some()), "a new set has only generated groups");
    edit::new_group(&mut build);
    undo.add(&build);

    assert_eq!(super::sets::apply(&mut build, super::sets::SetAction::Activate(1)), Some(true));
    undo.add(&build);
    assert_eq!(build.calc.socket_groups().len(), groups_before, "the first set keeps its groups");
    build.sync_spec_to_doc();
    let reloaded = pob_build::BuildDocument::load(&build.doc.save()).expect("reload");
    assert_eq!(reloaded.skills.skill_set_order, vec![1, 2]);

    assert!(undo.undo(&mut build), "the set switch can be undone");
    assert_eq!(build.doc.skills.active_skill_set_id, 2);
    assert!(undo.undo(&mut build));
    assert!(undo.undo(&mut build));
    assert_eq!(build.doc.skills.skill_set_order.len(), 1);
    assert_eq!(build.calc.socket_groups().len(), groups_before);
    assert!(undo.redo(&mut build));
    assert_eq!(build.doc.skills.skill_set_order.len(), 2);
}

#[test]
fn copied_groups_paste_back() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    make_lua_build(&oracle, &CASES[0]);
    let lua = oracle
        .eval_json(
            r#"
            local copied
            local orig = Copy
            Copy = function(text) copied = text end
            build.skillsTab.controls.groupList:OnSelCopy(1, build.skillsTab.socketGroupList[1])
            Copy = orig
            return copied
            "#,
        )
        .expect("Lua copy");
    let build = load_rust_build(&oracle, "copy");
    let group = group_at(&build, 0).expect("first group");
    let text = copy_text(&group.borrow());
    assert_eq!(text, lua.as_str().expect("copied text"));

    let pasted = parse_paste(&text).expect("the copied text pastes");
    let original = group.borrow();
    assert_eq!(pasted.group.label, original.label);
    assert_eq!(pasted.group.gem_list.len(), original.gem_list.len());
    for (got, want) in pasted.group.gem_list.iter().zip(&original.gem_list) {
        let (got, want) = (got.borrow(), want.borrow());
        assert_eq!((got.gem_id.as_deref(), got.level, got.quality), (want.gem_id.as_deref(), want.level, want.quality));
    }
    assert!(parse_paste("not a gem group").is_none());
}

fn sort_cache(build: &BuildState, group: &pob_calc::model::GroupRef, slot: usize) -> SortCache {
    let skills = &build.doc.skills;
    let settings = SortSettings {
        revision: build.revision,
        group: std::rc::Rc::as_ptr(group),
        slot,
        gem: None,
        default_level: skills.default_gem_level.clone(),
        character_level: build.doc.build.character_level,
        default_quality: skills.default_gem_quality,
        field: skills.sort_gems_by_dps_field.clone(),
        support_types: skills.show_support_gem_types.clone(),
        legacy: skills.show_legacy_gems,
        only_tag: None,
    };
    let filter = GemFilter::new(skills, build.doc.build.character_level, None);
    SortCache::new(build, settings, populate(&filter), group)
}

/// Equal lists, or a failure showing where they part.
fn assert_same_list(got: &[String], want: &[String], label: &str) {
    let Some(at) = got.iter().zip(want).position(|(g, w)| g != w).or_else(|| (got.len() != want.len()).then(|| got.len().min(want.len()))) else {
        return;
    };
    let window = |list: &[String]| list[at.saturating_sub(2)..(at + 5).min(list.len())].to_vec();
    panic!("{label}: lists differ at {at} (rust {} entries, lua {})\nrust: {:?}\nlua:  {:?}", got.len(), want.len(), window(got), window(want));
}

fn gem_names(ids: &[String]) -> Vec<String> {
    let data = pob_data::global();
    ids.iter().map(|id| data.gem(id).map(|g| gem_name(g).into_owned()).unwrap_or_default()).collect()
}

fn gem_id(name: &str) -> String {
    pob_data::global().gems.values().find(|g| g.name == name).map(|g| g.id.clone()).unwrap_or_else(|| panic!("no gem named {name}"))
}

/// A gem picked from the list with Enter.
fn picked(gem_id: &str) -> edit::GemChange {
    edit::GemChange { gem_id: Some(gem_id.to_string()), add_undo: true, focus_lost: false, buf_matches: true }
}

fn line_key(line: &TipLine) -> String {
    match line {
        TipLine::Text { size, text, .. } => format!("{size}|{text}"),
        TipLine::Separator(size) => format!("sep {size}"),
    }
}

fn lua_line_key(line: &Json) -> String {
    match line["sep"].as_f64() {
        Some(size) => format!("sep {size}"),
        None => format!("{}|{}", line["size"].as_f64().unwrap_or_default(), line["text"].as_str().unwrap_or_default()),
    }
}

fn make_lua_build(oracle: &Oracle, case: &Case) {
    let globals = oracle.lua().globals();
    globals.set("__classId", case.class_id).unwrap();
    globals.set("__groups", case.groups.to_vec()).unwrap();
    oracle.exec(LUA_MAKE_BUILD).unwrap_or_else(|e| panic!("{}: {e}", case.name));
}

/// Reloads the Lua build from its own save, so both sides start from loaded values (a
/// build made in the UI holds unset defaults and "nil" strings no loader produces).
fn settle_lua_build(oracle: &Oracle) {
    let xml = oracle.eval_json(LUA_SAVE).expect("Lua save");
    oracle.load_build_xml(xml.as_str().expect("xml text")).expect("Lua reload");
    oracle.exec(r#"build.buildFlag = true runCallback("OnFrame")"#).expect("Lua frame");
}

/// The Lua build, saved and loaded as a Rust build.
fn load_rust_build(oracle: &Oracle, name: &str) -> BuildState {
    let xml = oracle.eval_json(LUA_SAVE).unwrap_or_else(|e| panic!("{name}: {e}"));
    let build = load_xml(xml.as_str().expect("xml text"), name);
    assert!(build.env.is_some(), "{name}: the Rust calculation failed: {:?}", build.calc_error);
    build
}

fn load_xml(text: &str, name: &str) -> BuildState {
    let path = temp_path(name);
    std::fs::write(&path, text).expect("write build");
    let build = BuildState::load(&path, name.into(), String::new()).unwrap_or_else(|e| panic!("{name}: {e:#}"));
    let _ = std::fs::remove_file(&path);
    build
}

fn temp_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("pob-skills-tab-{}-{}.xml", std::process::id(), name.replace(' ', "-")))
}

fn section(text: &str, name: &str) -> XmlNode {
    let root = match xml::parse(text).expect("parse").into_iter().next() {
        Some(XmlChild::Node(root)) => root,
        _ => panic!("no root"),
    };
    root.nodes().find(|n| n.elem == name).cloned().unwrap_or_else(|| panic!("no {name} section"))
}

/// A bow only in the second weapon set: bow skills work in set 2 alone, spells in both,
/// and mace skills in neither.
const LUA_WEAPON_SETS: &str = r#"
newBuild()
build.characterLevel = 90
build.characterLevelAutoMode = false
build.spec:SelectClass(2)
build.treeTab:SetActiveSpec(1)
local items = build.itemsTab
items:CreateDisplayItemFromRaw("Rarity: NORMAL\nCrude Bow", true)
items:AddDisplayItem()
items.slots["Weapon 1 Swap"]:SetSelItemId(items.itemOrderList[1])
items:PopulateSlots()
for _, text in ipairs(__groups) do build.skillsTab:PasteSocketGroup(text) end
build.buildFlag = true
runCallback("OnFrame")
loadBuildFromXML(build:SaveDB("x"))
runCallback("OnFrame")
local sets = { }
for i, group in ipairs(build.skillsTab.socketGroupList) do
    sets[i] = { label = group.displayLabel or "", set1 = group.set1 ~= false, set2 = group.set2 ~= false }
end
return { xml = build:SaveDB("x"), sets = sets }
"#;

#[test]
fn weapon_set_reconciliation_matches_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let groups = ["Lightning Arrow 20/0  1", "Spark 20/0  1", "Boneshatter 12/0  1", "Label: Both\nIce Nova 15/0  1"];
    oracle.lua().globals().set("__groups", groups.to_vec()).unwrap();
    let lua = oracle.eval_json(LUA_WEAPON_SETS).expect("Lua weapon sets");
    let want: Vec<(String, bool, bool)> = lua["sets"]
        .as_array()
        .expect("sets")
        .iter()
        .map(|g| (g["label"].as_str().unwrap_or_default().to_string(), g["set1"].as_bool().unwrap(), g["set2"].as_bool().unwrap()))
        .collect();
    assert!(want.iter().any(|(_, a, b)| a != b), "the Lua build moved no group to one set: {want:?}");
    let reset = lua["xml"].as_str().expect("xml").replace("set1=\"false\"", "set1=\"true\"").replace("set2=\"false\"", "set2=\"true\"");
    let build = load_xml(&reset, "weapon sets");
    let got: Vec<(String, bool, bool)> = build
        .calc
        .socket_groups()
        .iter()
        .map(|g| {
            let g = g.borrow();
            (g.display_label.clone().unwrap_or_default(), g.set1, g.set2)
        })
        .collect();
    assert_eq!(got, want);
}

const LUA_MINION_SELECTOR: &str = r#"
local control = build.controls.mainSkillMinion
if not control.shown then return false end
local labels = { }
for i, entry in ipairs(control.list) do labels[i] = type(entry) == "table" and entry.label or entry end
return labels
"#;

#[test]
fn minion_selector_lists_match_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let cases = [
        Case { name: "no spectres", class_id: 1, groups: &["Summon Spectre 20/0  1"] },
        Case { name: "no companions", class_id: 2, groups: &["Tamed Companion 20/0  1"] },
        Case { name: "skeletons", class_id: 1, groups: &["Skeletal Arsonist 18/0  1"] },
        Case { name: "no minions", class_id: 1, groups: &["Fireball 20/0  1"] },
    ];
    for case in &cases {
        make_lua_build(&oracle, case);
        let lua = oracle.eval_json(LUA_MINION_SELECTOR).unwrap_or_else(|e| panic!("{}: {e}", case.name));
        let want: Option<Vec<String>> = lua.as_array().map(|list| list.iter().map(|l| l.as_str().unwrap_or_default().to_string()).collect());
        let build = load_rust_build(&oracle, case.name);
        let skill = super::main_skill::main_display_skill(&build).expect("a main skill");
        let src = skill.active_effect.src_instance.clone().expect("a source gem");
        let got = super::main_skill::minion_choices(&build, &skill, &src).map(|c| c.labels);
        assert_eq!(got, want, "{}", case.name);
    }
}

/// Typing into a new group's first gem field, then its full name, then cancelling, with the
/// arguments of each `gemChangeFunc` call and the gem and `buildFlag` after it.
const LUA_GEM_PREVIEW: &str = r#"
local tab = build.skillsTab
tab.controls.groupList.controls.new.onClick()
local control = tab.gemSlots[1].nameSpec
local steps = { }
local inner = control.gemChangeFunc
control.gemChangeFunc = function(gemId, addUndo, focusLost, bufMatchesGem)
    build.buildFlag = false
    inner(gemId, addUndo, focusLost, bufMatchesGem)
    local gem = tab.displayGroup.gemList[1]
    steps[#steps + 1] = {
        gemId = gemId or false, addUndo = addUndo and true or false, focusLost = focusLost and true or false,
        bufMatches = bufMatchesGem and true or false, list = copyTable(control.list), sel = control.selIndex, text = control.buf,
        after = gem and gem.gemId or false, recalc = build.buildFlag and true or false,
    }
end
control:OnFocusGained()
control:SetText(__typed, true)
control:SetText(__full, true)
control:CancelSelection()
return steps
"#;

#[test]
fn gem_field_previews_and_cancels_like_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let case = &CASES[0];
    make_lua_build(&oracle, case);
    settle_lua_build(&oracle);
    let globals = oracle.lua().globals();
    globals.set("__typed", "fireba").unwrap();
    globals.set("__full", "Fireball").unwrap();
    let steps = oracle.eval_json(LUA_GEM_PREVIEW).expect("Lua gem field");
    let steps = steps.as_array().expect("steps");
    assert_eq!(steps.len(), 3, "{steps:?}");

    let mut build = load_rust_build(&oracle, case.name);
    let index = edit::new_group(&mut build);
    let group = group_at(&build, index).expect("new group");
    for (i, step) in steps.iter().enumerate() {
        // The Lua list keys gems with a sort prefix that `UpdateGem` strips.
        let list: Vec<String> = step["list"].as_array().unwrap().iter().filter_map(|v| v.as_str().map(|id| pob_lua_pattern::replace(id, "%w+:", ""))).collect();
        let sel = step["sel"].as_u64().unwrap() as usize;
        let add_undo = i == 2;
        let (change, _) = super::gem_select::gem_update(&list, sel, step["text"].as_str().unwrap(), "", add_undo, i == 2);
        let lua_change = edit::GemChange {
            gem_id: step["gemId"].as_str().map(String::from),
            add_undo: step["addUndo"].as_bool().unwrap(),
            focus_lost: step["focusLost"].as_bool().unwrap(),
            buf_matches: step["bufMatches"].as_bool().unwrap(),
        };
        assert_eq!(change, lua_change, "step {i}");
        let revision = build.revision;
        edit::change_gem(&mut build, &group, 0, change);
        let after = group.borrow().gem_list.first().and_then(|g| g.borrow().gem_id.clone());
        assert_eq!(after.as_deref(), step["after"].as_str(), "step {i}: the slot's gem");
        assert_eq!(build.revision != revision, step["recalc"].as_bool().unwrap(), "step {i}: recalculated");
    }
}

/// `PassiveTreeView`'s skill tooltip for every skill the tree's nodes grant (`ExtraSkill`):
/// level 1-20 value ranges and the quality range.
const LUA_TREE_SKILL_TOOLTIPS: &str = r#"
local GemTooltip = LoadModule("Classes/GemTooltip")
main.showFlavourText = true
local ids, seen = { }, { }
for _, node in pairs(build.spec.tree.nodes) do
    for _, mod in ipairs(node.modList or { }) do
        if mod.name == "ExtraSkill" and not seen[mod.value.skillId] then
            seen[mod.value.skillId] = true
            table.insert(ids, mod.value.skillId)
        end
    end
end
table.sort(ids)
local out = { }
for _, skillId in ipairs(ids) do
    for grantedEffect, gemId in pairs(data.gemForSkill) do
        if grantedEffect.id == skillId then
            local lines = { }
            local tip = { }
            function tip:AddLine(size, text) lines[#lines + 1] = { size = size, text = text } end
            function tip:AddSeparator(size) lines[#lines + 1] = { sep = size } end
            GemTooltip.AddGemTooltip(tip, build, { gemData = data.gems[gemId], level = 1, quality = 0, grantedEffect = grantedEffect }, { levelRange = true, includeQualityRange = true })
            out[#out + 1] = { id = skillId, lines = lines }
            break
        end
    end
end
return out
"#;

#[test]
fn tree_granted_skill_tooltips_match_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let case = Case { name: "tree skills", class_id: 1, groups: &["Spark 20/0  1"] };
    make_lua_build(&oracle, &case);
    let lua = oracle.eval_json(LUA_TREE_SKILL_TOOLTIPS).expect("Lua tree skill tooltips");
    let build = load_rust_build(&oracle, case.name);
    let settings = Settings::default();
    let want = lua.as_array().expect("tooltip list");
    assert!(!want.is_empty(), "the tree grants no skills");
    for entry in want {
        let id = entry["id"].as_str().expect("skill id");
        let tip = super::node_skill_tooltip(&build, &settings, id).unwrap_or_else(|| panic!("{id}: no tooltip"));
        let got: Vec<String> = tip.lines.iter().map(line_key).collect();
        let expected: Vec<String> = entry["lines"].as_array().into_iter().flatten().map(lua_line_key).collect();
        assert_eq!(got, expected, "{id}");
    }
}
