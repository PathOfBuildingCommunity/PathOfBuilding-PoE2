//! The Summary view's stat rows against `CompareTab:DrawStatList` run in the Lua UI on the
//! same two generated builds, its `DrawString` calls captured.

use std::collections::BTreeMap;

use pob_oracle::Oracle;
use serde_json::Value as Json;

use super::entry::CompareEntry;
use super::stat_list::{SummaryRow, stat_rows, summary_actors};
use crate::format::NumberFormat;
use crate::tabs::tree::power::test_build::{TestBuild, load_state};

const SPARK: TestBuild = TestBuild { class_id: 7, spread: 20, groups: &["Label: Main\nSpark 20/0  1"], near_keystone: false };
const SHIELD_CHARGE: TestBuild = TestBuild { class_id: 6, spread: 25, groups: &["Label: Main\nShield Charge 15/0  1", "Raise Shield 15/0  1"], near_keystone: false };
const MINIONS: TestBuild = TestBuild { class_id: 1, spread: 15, groups: &["Raging Spirits 20/0  1", "Skeletal Arsonist 18/0  1"], near_keystone: false };

const LUA_STAT_LIST: &str = r#"
loadBuildFromXML(__primary)
runCallback("OnFrame")
local ct = build.compareTab
ct:ImportBuild(__compare, "Compared")
local entry = ct:GetActiveCompare()
local pEnv, cEnv = build.calcsTab.mainEnv, entry.calcsTab.mainEnv
local pMinion = pEnv.player.mainSkill and pEnv.player.mainSkill.minion and pEnv.minion
local cMinion = cEnv.player.mainSkill and cEnv.player.mainSkill.minion and cEnv.minion
local pOut = pMinion and pEnv.minion.output or build.calcsTab.mainOutput
local cOut = cMinion and cEnv.minion.output or entry:GetOutput()
local stats = (pMinion or cMinion) and build.minionDisplayStats or build.displayStats
local rows = { }
local draw = DrawString
DrawString = function(x, y, align, height, font, text) rows[#rows + 1] = { x = x, y = y, text = text } end
local ok, err = pcall(ct.DrawStatList, ct, 0, stats, pOut, cOut, pMinion or pEnv.player, cMinion or cEnv.player, 1, 4, 2, 3)
DrawString = draw
ct:RemoveBuild(1)
if not ok then error(err) end
return rows
"#;

#[test]
fn summary_rows_match_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let builds: Vec<(&str, String)> = [("spark", SPARK), ("shield charge", SHIELD_CHARGE), ("minions", MINIONS)].into_iter().map(|(n, b)| (n, b.make(&oracle))).collect();
    for (a, b) in [(0, 1), (1, 0), (0, 2), (2, 1)] {
        let (pname, pxml) = &builds[a];
        let (cname, cxml) = &builds[b];
        let name = format!("{pname} vs {cname}");
        let globals = oracle.lua().globals();
        globals.set("__primary", pxml.as_str()).unwrap();
        globals.set("__compare", cxml.as_str()).unwrap();
        let lua = oracle.eval_json(LUA_STAT_LIST).unwrap_or_else(|e| panic!("{name}: {e}"));
        let want = lua_rows(&lua);
        let primary = load_state(pxml);
        let entry = CompareEntry::from_xml(cxml, "Compared").unwrap();
        let (stats, p, c) = summary_actors(&primary.stats, &entry.state.stats);
        let got: Vec<[String; 4]> = stat_rows(stats, p, c, &NumberFormat::default())
            .into_iter()
            .filter_map(|r| match r {
                SummaryRow::Spacer => None,
                SummaryRow::Stat { label, primary, compare, diff } => Some([label, primary, compare, diff]),
            })
            .collect();
        assert!(!want.is_empty(), "{name}: the Lua list is empty");
        for (i, (g, w)) in got.iter().zip(&want).enumerate() {
            assert_eq!(g, w, "{name}: row {i}");
        }
        assert_eq!(got.len(), want.len(), "{name}: row count");
        eprintln!("{name}: {} rows match", got.len());
    }
}

const LUA_SYNC_CALCS: &str = r#"
local ct = build.compareTab
ct:ImportBuild(__compare, "Compared")
local entry = ct:GetActiveCompare()
local group = entry.skillsTab.socketGroupList[entry.mainSocketGroup]
local skill = group.displaySkillList[group.mainActiveSkill or 1]
local src = skill.activeEffect.srcInstance
local out = {
    skill_number = entry.calcsTab.input.skill_number,
    mainActiveSkillCalcs = group.mainActiveSkillCalcs,
    skillPartCalcs = src.skillPartCalcs,
    skillStageCountCalcs = src.skillStageCountCalcs,
    skillMineCountCalcs = src.skillMineCountCalcs,
    skillMinionCalcs = src.skillMinionCalcs,
    skillMinionItemSetCalcs = src.skillMinionItemSetCalcs,
    skillMinionSkillCalcs = src.skillMinionSkillCalcs,
}
ct:RemoveBuild(1)
return out
"#;

/// `CompareEntry:SyncCalcsSkillSelection` on load: a build saved with its Calcs selection on
/// another group starts on its main skill, with that skill's part, stage and minion choices.
#[test]
fn compared_build_calcs_selection_follows_its_main_skill() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let xml = MINIONS.make(&oracle);
    let xml = pob_lua_pattern::replace(&xml, r#"mainSocketGroup="%d+""#, r#"mainSocketGroup="2""#);
    let last_gem = xml.rfind("<Gem ").expect("a gem");
    let xml = format!("{}{}", &xml[..last_gem], xml[last_gem..].replacen("<Gem ", r#"<Gem skillPart="2" skillStageCount="3" "#, 1));
    oracle.lua().globals().set("__compare", xml.as_str()).unwrap();
    let lua = oracle.eval_json(LUA_SYNC_CALCS).expect("lua sync");
    let entry = CompareEntry::from_xml(&xml, "Compared").unwrap();
    let calc = &entry.state.calc;
    let group = calc.socket_group(calc.main_socket_group.get()).expect("main group");
    let group = group.borrow();
    let index = group.main_active_skill.map_or(0, |i| i as usize - 1);
    let skill = group.display_skill_list.as_ref().and_then(|l| l.get(index)).and_then(std::rc::Weak::upgrade).expect("main skill");
    let src = skill.active_effect.src_instance.clone().expect("source gem");
    let src = src.borrow();
    let num = |v: Option<f64>| v.map_or(Json::Null, |n| serde_json::json!(n));
    let got = serde_json::json!({
        "skill_number": calc.calcs_input.borrow().get("skill_number").and_then(pob_core::Value::as_num),
        "mainActiveSkillCalcs": num(group.main_active_skill_calcs),
        "skillPartCalcs": num(src.skill_part_calcs),
        "skillStageCountCalcs": num(src.skill_stage_count_calcs),
        "skillMineCountCalcs": num(src.skill_mine_count_calcs),
        "skillMinionCalcs": src.skill_minion_calcs.clone(),
        "skillMinionItemSetCalcs": num(src.skill_minion_item_set_calcs),
        "skillMinionSkillCalcs": num(src.skill_minion_skill_calcs),
    });
    let value = |v: &Json| v.as_f64().map_or_else(|| v.clone(), |n| serde_json::json!(n));
    for (key, have) in got.as_object().expect("rust table") {
        assert_eq!(value(have), value(&lua[key.as_str()]), "{key}");
    }
    assert_eq!(lua["skill_number"].as_f64(), Some(2.0));
    eprintln!("sync: {lua}");
}

/// Captured strings grouped into rows by height, columns by the x passed in (1 label,
/// 2 primary, 3 compared, 4 difference).
fn lua_rows(json: &Json) -> Vec<[String; 4]> {
    let mut rows: BTreeMap<i64, [String; 4]> = BTreeMap::new();
    for call in json.as_array().into_iter().flatten() {
        let y = call["y"].as_f64().unwrap() as i64;
        let column = call["x"].as_f64().unwrap() as usize;
        rows.entry(y).or_default()[column - 1] = call["text"].as_str().unwrap_or_default().to_string();
    }
    rows.into_values().collect()
}

/// Writes generated builds for smoke screenshots: `POB_SMOKE_DIR=<dir> cargo test -p pob-app
/// --bin pob write_smoke_builds -- --ignored`.
#[test]
#[ignore]
fn write_smoke_builds() {
    let dir = std::path::PathBuf::from(std::env::var("POB_SMOKE_DIR").expect("POB_SMOKE_DIR"));
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    for (name, build) in [("Spark", SPARK), ("Minions", MINIONS)] {
        std::fs::write(dir.join(format!("{name}.xml")), build.make(&oracle)).unwrap();
    }
}
