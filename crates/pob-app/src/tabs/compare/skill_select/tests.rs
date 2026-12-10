//! The compared build's skill selectors against the `cmp*` control callbacks of
//! `CompareTab:InitControls`, run in the Lua UI on the same generated builds: every numeric
//! output of the compared build (and its minion) after each change.

use std::collections::BTreeMap;

use pob_core::{Table, Value};
use pob_oracle::Oracle;

use super::{Change, apply, main_display_skill, main_skill_labels};
use crate::tabs::compare::entry::CompareEntry;
use crate::tabs::tree::power::test_build::{LUA_NUM, TestBuild, close, num};

const INCINERATE: TestBuild = TestBuild { class_id: 7, spread: 20, groups: &["Label: Main\nIncinerate 20/0  1"], near_keystone: false };
const FLAMEBLAST: TestBuild = TestBuild { class_id: 7, spread: 20, groups: &["Label: Main\nFlameblast 20/0  1"], near_keystone: false };
const ARSONIST: TestBuild = TestBuild { class_id: 1, spread: 15, groups: &["Skeletal Arsonist 18/0  1"], near_keystone: false };

const LUA_APPLY: &str = r#"
loadBuildFromXML(__primary)
runCallback("OnFrame")
local ct = build.compareTab
ct:ImportBuild(__compare, "Compared")
local entry = ct:GetActiveCompare()
local c = ct.controls
local group = entry.skillsTab.socketGroupList[entry.mainSocketGroup]
local effectId = group.displaySkillList[group.mainActiveSkill or 1].activeEffect.grantedEffect.id
if __step.kind == "statSet" then c.cmpStatSet.selFunc(__step.value, { grantedEffectId = effectId })
elseif __step.kind == "stages" then c.cmpStageCount.changeFunc(__step.text)
elseif __step.kind == "minionSkill" then c.cmpMinionSkill.selFunc(__step.value)
elseif __step.kind == "minionStatSet" then c.cmpMinionSkillStatSet.selFunc(__step.value, { grantedEffectId = effectId })
end
entry:Rebuild()
local out = entry:GetOutput()
local function numbers(t)
    local r = { }
    for k, v in pairs(t or { }) do
        if type(k) == "string" and type(v) == "number" then r[k] = __num(v) end
    end
    return r
end
local result = { player = numbers(out), minion = numbers(out.Minion) }
ct:RemoveBuild(1)
return result
"#;

/// Equips a body armour that makes enemies explode and makes the explosion group the main
/// one, then lists the compared build's `cmpMainSkill` entries.
const LUA_EXPLODE_LABELS: &str = r#"
local item = new("Item"):Item(__raw)
build.itemsTab:AddItem(item, true)
build.itemsTab.slots["Body Armour"]:SetSelItemId(item.id)
build.itemsTab:PopulateSlots()
build.buildFlag = true
runCallback("OnFrame")
for i, group in ipairs(build.skillsTab.socketGroupList) do
    if group.source == "Explode" then build.mainSocketGroup = i end
end
build.buildFlag = true
runCallback("OnFrame")
local xml = build:SaveDB("x")
local ct = build.compareTab
ct:ImportBuild(xml, "Compared")
local entry = ct:GetActiveCompare()
ct:UpdateSetSelectors(entry)
local labels = { }
for _, e in ipairs(ct.controls.cmpMainSkill.list) do table.insert(labels, e.label) end
ct:RemoveBuild(1)
return { xml = xml, labels = labels }
"#;

const EXPLODE_ARMOUR: &str = "Rarity: RARE\nDoom Shell\nLeather Vest\nEnemies you Kill have a 50% chance to Explode, dealing a quarter of their maximum Life as Fire Damage";

#[test]
fn explode_source_labels_match_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    INCINERATE.make(&oracle);
    oracle.lua().globals().set("__raw", EXPLODE_ARMOUR).unwrap();
    let lua = oracle.eval_json(LUA_EXPLODE_LABELS).expect("Lua explode build");
    let want: Vec<&str> = lua["labels"].as_array().expect("labels").iter().filter_map(|l| l.as_str()).collect();
    assert!(want.iter().any(|l| l.starts_with("From ")), "the Lua build has no explode source: {want:?}");
    let entry = CompareEntry::from_xml(lua["xml"].as_str().expect("xml"), "Compared").unwrap();
    assert_eq!(main_skill_labels(&entry.state), want);
}

struct Step {
    kind: &'static str,
    value: f64,
    text: &'static str,
}

#[test]
fn selector_changes_match_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    oracle.exec(LUA_NUM).unwrap();
    let primary = INCINERATE.make(&oracle);
    let cases = [
        ("stat set", INCINERATE, Step { kind: "statSet", value: 2.0, text: "" }),
        ("stages", FLAMEBLAST, Step { kind: "stages", value: 0.0, text: "7" }),
        ("minion skill", ARSONIST, Step { kind: "minionSkill", value: 2.0, text: "" }),
        ("minion stat set", ARSONIST, Step { kind: "minionStatSet", value: 2.0, text: "" }),
    ];
    for (name, build, step) in cases {
        let compare = build.make(&oracle);
        let lua = oracle.lua();
        let globals = lua.globals();
        globals.set("__primary", primary.as_str()).unwrap();
        globals.set("__compare", compare.as_str()).unwrap();
        let t = lua.create_table().unwrap();
        t.set("kind", step.kind).unwrap();
        t.set("value", step.value).unwrap();
        t.set("text", step.text).unwrap();
        globals.set("__step", t).unwrap();
        let want = oracle.eval_json(LUA_APPLY).unwrap_or_else(|e| panic!("{name}: {e}"));

        let mut entry = CompareEntry::from_xml(&compare, "Compared").unwrap();
        let before = numbers(&entry.state.stats.player.output);
        let skill = main_display_skill(&entry.state).expect("main skill");
        let src = skill.active_effect.src_instance.clone().expect("source gem");
        let effect = skill.active_effect.granted_effect.id.clone();
        drop(skill);
        let change = match step.kind {
            "statSet" => Change::StatSet(effect, step.value),
            "stages" => Change::StageCount(pob_build::lua::lua_tonumber(step.text)),
            "minionSkill" => Change::MinionSkill(step.value),
            _ => Change::MinionSkillStatSet(effect, step.value),
        };
        apply(&src, change);
        let state = &mut entry.state;
        state.skills_link.write_to_doc(&state.calc, &mut state.doc);
        state.modified();
        let after = numbers(&state.stats.player.output);
        let changed: Vec<_> = after.keys().filter(|k| before.get(*k) != after.get(*k)).collect();
        assert!(!changed.is_empty(), "{name}: the change had no effect");
        for key in &changed {
            let (side, stat) = key.split_once('.').unwrap();
            let lua_value = num(&want[side][stat]);
            let got = after[*key];
            assert!(lua_value.is_some_and(|w| close(got, w)), "{name}: {key}: {got} vs Lua {lua_value:?}");
        }
        eprintln!("{name}: {} changed outputs match Lua", changed.len());
    }
}

/// Numeric outputs as `player.<stat>` and `minion.<stat>`.
fn numbers(output: &Table) -> BTreeMap<String, f64> {
    let side = |prefix: &str, table: &Table| -> Vec<(String, f64)> {
        table.map.iter().filter_map(|(k, v)| Some((format!("{prefix}.{k}"), v.as_num()?))).collect()
    };
    let mut all: BTreeMap<String, f64> = side("player", output).into_iter().collect();
    if let Some(minion) = output.get("Minion").and_then(Value::as_table) {
        all.extend(side("minion", minion));
    }
    all
}
