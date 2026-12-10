//! `calcs.offence` and `calcs.triggers` parity: for every active skill of every socket
//! group of every case, that skill is made the main skill and `calcs.buildOutput(build, "MAIN")` runs in both
//! implementations. The compared keys are the outputs `calcs.offence`/`calcs.triggers`
//! wrote in the Lua (recorded by wrapping them), including the `MainHand`/`OffHand`
//! tables, the minion's outputs, and the combined `TotalDPS`/`CombinedDPS`/`FullDPS`.

mod common;

use std::collections::BTreeSet;

use common::{Case, cases, item_bases, lua_build_xml, rare_item};
use pob_calc::model::{Mode, Output, OutputRef};
use pob_core::lua_fmt::num_to_string;
use pob_core::{Table, Value};
use pob_oracle::Oracle;
use serde_json::{Map, Value as Json, json};

/// Outputs set outside `calcs.offence` that the comparison always includes.
const EXTRA_KEYS: [&str; 4] = ["TotalDPS", "CombinedDPS", "FullDPS", "FullDotDPS"];

const LUA_RECORDER: &str = r#"
local calcs = require("Modules.CalcBase")
__offenceWritten = setmetatable({ }, { __mode = "k" })
if not __offenceRecorderInstalled then
    __offenceRecorderInstalled = true
    for _, name in ipairs({ "offence", "triggers" }) do
        local orig = calcs[name]
        calcs[name] = function(env, actor, ...)
            local out = actor.output
            local before = { }
            for k, v in pairs(out) do before[k] = v end
            local results = { orig(env, actor, ...) }
            local rec = __offenceWritten[actor.output] or { }
            __offenceWritten[actor.output] = rec
            for k, v in pairs(actor.output) do
                if before[k] ~= v then rec[k] = true end
            end
            return unpack(results)
        end
    end
end

function __serialiseValue(v, depth)
    local t = type(v)
    if t == "number" then
        if v ~= v then return "nan" elseif v == math.huge then return "inf" elseif v == -math.huge then return "-inf" end
        return v
    elseif t == "string" or t == "boolean" then
        return v
    elseif t == "table" then
        if depth > 6 then return "<table>" end
        local o = { }
        for k, x in pairs(v) do
            if type(k) == "string" or type(k) == "number" then o[tostring(k)] = __serialiseValue(x, depth + 1) end
        end
        return o
    end
    return "<" .. t .. ">"
end

function __activeSkillCount(groupIndex)
    local group = build.skillsTab.socketGroupList[groupIndex]
    return group.displaySkillList and #group.displaySkillList or 1
end

function __offenceDump(groupIndex, activeIndex)
    __offenceWritten = setmetatable({ }, { __mode = "k" })
    build.mainSocketGroup = groupIndex
    build.skillsTab.socketGroupList[groupIndex].mainActiveSkill = activeIndex
    local env = build.calcsTab.calcs.buildOutput(build, "MAIN")
    local function pick(output, extra)
        local rec = __offenceWritten[output] or { }
        local o = { }
        for k in pairs(rec) do o[k] = __serialiseValue(output[k], 0) end
        for _, k in ipairs(extra) do
            if output[k] ~= nil then o[k] = __serialiseValue(output[k], 0) end
        end
        return o
    end
    local mainSkill = env.player.mainSkill
    return {
        skill = mainSkill and mainSkill.activeEffect.grantedEffect.name or "",
        player = pick(env.player.output, { "TotalDPS", "CombinedDPS", "FullDPS", "FullDotDPS" }),
        minion = env.minion and pick(env.minion.output, { "TotalDPS", "CombinedDPS" }) or { },
    }
end
"#;

#[test]
fn offence_matches_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("booting the Lua oracle");
    common::prepare(&oracle);
    oracle.exec(LUA_RECORDER).expect("install offence recorder");
    let mut failures = Vec::new();
    let mut compared = 0;
    let mut all_cases = cases(&oracle);
    all_cases.extend(offence_cases(&oracle));
    for case in &all_cases {
        let xml = lua_build_xml(&oracle, case);
        let build = pob_engine::load_build(&xml).expect("Rust loads the build");
        let group_count = oracle.eval_json("return #build.skillsTab.socketGroupList").expect("group count").as_u64().unwrap_or(0);
        for (group, active) in skill_choices(&oracle, group_count as usize) {
            let lua = oracle.eval_json(&format!("return __offenceDump({group}, {active})")).expect("Lua offence dump");
            build.main_socket_group.set(group);
            build.skills_tab.borrow().socket_group_list[group - 1].borrow_mut().main_active_skill = Some(active as f64);
            let env = pob_calc::calcs::build_output(&build, Mode::Main);
            let rust = json!({
                "skill": lua["skill"],
                "player": pick(&env.player.output(), &lua["player"]),
                "minion": env.minion().map_or_else(|| json!({}), |m| pick(&m.output(), &lua["minion"])),
            });
            compared += count_leaves(&lua);
            let mut diffs = Vec::new();
            common::diff("", &lua, &rust, &mut diffs);
            if !diffs.is_empty() {
                failures.push(report(case, group, active, lua["skill"].as_str().unwrap_or(""), &diffs));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
    // Guards against the recorder silently capturing nothing.
    assert!(compared > 10_000, "only {compared} offence values compared");
    eprintln!("compared {compared} offence values");
}

fn count_leaves(v: &Json) -> usize {
    match v {
        Json::Object(map) => map.values().map(count_leaves).sum(),
        Json::Array(list) => list.iter().map(count_leaves).sum(),
        _ => 1,
    }
}

/// The Rust values of the keys the Lua dump has, plus [`EXTRA_KEYS`] present in Rust.
fn pick(output: &OutputRef, lua: &Json) -> Json {
    let output = output.borrow();
    let mut keys: BTreeSet<String> = lua.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
    keys.extend(EXTRA_KEYS.iter().filter(|k| output.has(k)).map(|k| k.to_string()));
    let mut out = Map::new();
    for key in keys {
        let value = match output.child(&key) {
            Some(child) => output_json(&child.borrow(), 0),
            None => value_json(output.value(&key), 0),
        };
        if !value.is_null() {
            out.insert(key, value);
        }
    }
    Json::Object(out)
}

fn output_json(output: &Output, depth: usize) -> Json {
    let mut out = Map::new();
    for (k, v) in output.values() {
        out.insert(k.clone(), value_json(v, depth + 1));
    }
    for (k, child) in output.children() {
        out.insert(k.clone(), output_json(&child.borrow(), depth + 1));
    }
    Json::Object(out)
}

fn value_json(value: &Value, depth: usize) -> Json {
    match value {
        Value::Nil => Json::Null,
        Value::Bool(b) => json!(b),
        Value::Num(n) if n.is_nan() => json!("nan"),
        Value::Num(n) if n.is_infinite() => json!(if *n > 0.0 { "inf" } else { "-inf" }),
        Value::Num(n) => json!(n),
        Value::Str(s) => json!(s),
        Value::Table(t) if depth > 6 => {
            let _ = t;
            json!("<table>")
        }
        Value::Table(t) => table_json(t, depth),
        Value::Mod(_) => json!("<table>"),
    }
}

fn table_json(t: &Table, depth: usize) -> Json {
    let mut out = Map::new();
    for (i, v) in t.seq.iter().enumerate() {
        out.insert(num_to_string((i + 1) as f64), value_json(v, depth + 1));
    }
    for (k, v) in &t.map {
        out.insert(k.clone(), value_json(v, depth + 1));
    }
    Json::Object(out)
}

/// Every (socket group, active skill) pair, after a pass that fills the display lists.
fn skill_choices(oracle: &Oracle, group_count: usize) -> Vec<(usize, usize)> {
    let mut choices = Vec::new();
    for group in 1..=group_count {
        oracle.eval_json(&format!("return __offenceDump({group}, 1).skill")).expect("Lua offence dump");
        let count = oracle.eval_json(&format!("return __activeSkillCount({group})")).expect("active skills").as_u64().unwrap_or(1);
        choices.extend((1..=count.max(1) as usize).map(|active| (group, active)));
    }
    choices
}

fn report(case: &Case, group: usize, active: usize, skill: &str, diffs: &[String]) -> String {
    let shown = diffs.iter().take(40).map(String::as_str).collect::<Vec<_>>().join("\n  ");
    format!("{} / group {group}.{active} ({skill}): {} differences (lua vs rust)\n  {shown}", case.name, diffs.len())
}

/// Cases aimed at the offence paths the shared cases miss: damage over time, ailments,
/// stage-based skills with `preDamageFunc` hooks, warcries and meta gem triggers.
fn offence_cases(oracle: &Oracle) -> Vec<Case> {
    let bases = item_bases(oracle);
    let rare = |ty: &str, mods: &str| rare_item(&bases, ty, mods);
    let armour = |extra: &str| -> Vec<String> {
        ["Body Armour", "Helmet", "Gloves", "Boots", "Belt", "Amulet", "Ring"]
            .iter()
            .map(|ty| rare(ty, &format!("+30 to maximum Life\n+20% to Fire Resistance\n{extra}")))
            .collect()
    };
    let with = |mut list: Vec<String>, extra: &[String]| {
        list.extend_from_slice(extra);
        list
    };
    vec![
        Case {
            name: "chaos dot".into(),
            class_id: 7,
            nodes: 12,
            groups: vec!["Essence Drain 20/0  1".into(), "Contagion 20/0  1".into(), "Despair 15/0  1".into()],
            items: with(armour("+20 to Intelligence"), &[rare("Wand", "Adds 2 to 6 Chaos Damage to Spells"), rare("Focus", "+15 to maximum Energy Shield")]),
            config: json!({ "enemyIsBoss": "Pinnacle", "enemyLevel": 82 }),
            ..Default::default()
        },
        Case {
            name: "fire ailments".into(),
            class_id: 7,
            nodes: 10,
            groups: vec!["Flameblast 20/0  1".into(), "Incinerate 18/0  1".into(), "Firestorm 16/0  1".into()],
            items: with(armour("+20 to maximum Mana"), &[rare("Staff", "Gain 20% of Damage as Extra Fire Damage")]),
            config: json!({ "multiplierFlameblastStage": 5, "multiplierIncinerateStage": 4, "conditionEnemyIgnited": true }),
            ..Default::default()
        },
        Case {
            name: "spell triggers".into(),
            class_id: 7,
            nodes: 8,
            groups: vec!["Cast on Critical 20/0  1\nArc 20/0  1".into(), "Cast on Dodge 20/0  1\nFrost Bomb 18/0  1".into(), "Ice Nova 16/0  1".into()],
            items: with(armour("+25% to Lightning Resistance"), &[rare("Wand", "Adds 1 to 30 Lightning Damage to Spells")]),
            config: json!({ "enemyLevel": 75 }),
            ..Default::default()
        },
        Case {
            name: "bow poison and stages".into(),
            class_id: 2,
            nodes: 14,
            groups: vec![
                "Poisonburst Arrow 20/0  1".into(),
                "Gas Arrow 18/0  1".into(),
                "Snipe 15/0  1".into(),
                "Detonating Arrow 15/0  1".into(),
            ],
            items: with(armour("+20 to Dexterity"), &[rare("Bow", "Adds 8 to 16 Physical Damage\n20% chance to Poison on Hit"), rare("Quiver", "+40 to Accuracy Rating")]),
            config: json!({ "multiplierDetonatingArrowStage": 3, "conditionEnemyPoisoned": true }),
            ..Default::default()
        },
        Case {
            name: "warcries and slams".into(),
            class_id: 6,
            nodes: 16,
            groups: vec![
                "Earthquake 20/0  1".into(),
                "Infernal Cry 18/0  1".into(),
                "Seismic Cry 18/0  1".into(),
                "Supercharged Slam 15/0  1".into(),
                "Armour Breaker 15/0  1".into(),
            ],
            items: with(armour("+25 to Strength"), &[rare("Two Hand Mace", "Adds 15 to 30 Physical Damage\n30% increased Critical Hit Chance")]),
            config: json!({ "multiplierSuperchargedSlamStage": 2, "conditionEnemyBleeding": true }),
            ..Default::default()
        },
        Case {
            name: "spirit minions".into(),
            class_id: 1,
            nodes: 10,
            groups: vec!["Raging Spirits 20/0  1".into(), "Skeletal Arsonist 18/0  1".into()],
            items: with(armour("+15% to Cold Resistance"), &[rare("Sceptre", "+15 to Intelligence")]),
            ..Default::default()
        },
        Case {
            name: "dual wield leech".into(),
            class_id: 9,
            nodes: 12,
            groups: vec!["Rolling Slam 15/0  1".into(), "Boneshatter 12/0  1".into()],
            items: with(armour("Leech 1% of Physical Damage as Life\nLeech Life 20% faster"), &[
                rare("One Hand Mace", "Adds 4 to 8 Physical Damage\nLeeches 8% of Physical Damage as Mana\n40% increased Critical Hit Chance"),
                rare("One Hand Mace", "Adds 10 to 20 Physical Damage\n10% increased Attack Speed"),
            ]),
            config: json!({ "enemyLevel": 80, "conditionEnemyChilled": true }),
            ..Default::default()
        },
    ]
}
