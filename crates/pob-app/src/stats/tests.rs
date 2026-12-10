//! Side bar rows against `build.controls.statBox.list` from the Lua UI. Both sides format the
//! same Lua calculation output, so this checks row selection and formatting only.

use pob_core::{Table, Value};
use pob_oracle::Oracle;
use serde_json::Value as Json;

use super::{ActorStats, SidebarStats, StatRow, stat_rows};
use crate::format::NumberFormat;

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

const LUA_DUMP: &str = r#"
local function dump(t, depth)
    local out = { }
    for k, v in pairs(t) do
        if type(k) == "string" then
            local tv = type(v)
            if tv == "number" then
                if v == math.huge then out[k] = { __inf = 1 }
                elseif v == -math.huge then out[k] = { __inf = -1 }
                elseif v == v then out[k] = v end
            elseif tv == "string" or tv == "boolean" then
                out[k] = v
            elseif tv == "table" and depth < 3 then
                out[k] = dump(v, depth + 1)
            end
        end
    end
    return out
end
local function hasContent(b)
    return #b > 0 or b.radius or (b.rowList and #b.rowList > 0) or (b.reservations and #b.reservations > 0)
        or (b.damageTypes and #b.damageTypes > 0) or (b.slots and #b.slots > 0) or (b.modList and #b.modList > 0)
end
local function breakdownKeys(breakdown)
    if not breakdown then return nil end
    local keys = { }
    for k, v in pairs(breakdown) do
        if type(k) == "string" and type(v) == "table" then
            keys[k] = hasContent(v) and true or false
            for k2, v2 in pairs(v) do
                if type(k2) == "string" and type(v2) == "table" then keys[k .. "." .. k2] = hasContent(v2) and true or false end
            end
        end
    end
    return keys
end
local function actor(a)
    if not a then return nil end
    local skill = a.mainSkill
    local flags = { }
    for k, v in pairs(skill.activeEffect.statSet.skillFlags) do if v then flags[#flags + 1] = k end end
    return { output = dump(a.output, 0), flags = flags, info = skill.infoMessage, info2 = skill.infoMessage2, disable = skill.disableReason, breakdowns = breakdownKeys(a.breakdown) }
end
build.EstimatePlayerProgress = function() end
build:RefreshStatList()
local rows = { }
for i, row in ipairs(build.controls.statBox.list) do
    rows[i] = { height = row.height, left = row[1], right = row[2], centered = row.align == "CENTER_X", breakdown = row.breakdown }
end
local env = build.calcsTab.mainEnv
return { player = actor(env.player), minion = actor(env.minion), rows = rows, warnings = build.controls.warnings.lines }
"#;

#[test]
fn stat_rows_match_lua_stat_box() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let cases: [(&str, u32, &[&str]); 3] = [
        ("spark", 7, &["Label: Main\nSpark 20/0  1"]),
        ("shield charge", 6, &["Label: Main\nShield Charge 15/0  1", "Raise Shield 15/0  1"]),
        ("spirit minions", 1, &["Raging Spirits 20/0  1", "Skeletal Arsonist 18/0  1"]),
    ];
    for (name, class_id, groups) in cases {
        let globals = oracle.lua().globals();
        globals.set("__classId", class_id).unwrap();
        globals.set("__groups", groups.to_vec()).unwrap();
        oracle.exec(LUA_MAKE_BUILD).unwrap_or_else(|e| panic!("{name}: {e}"));
        let lua = oracle.eval_json(LUA_DUMP).unwrap_or_else(|e| panic!("{name}: {e}"));
        let stats = SidebarStats { player: actor(&lua["player"]), minion: lua["minion"].is_object().then(|| actor(&lua["minion"])), ..Default::default() };
        let (rows, warnings) = stat_rows(&stats, &NumberFormat::default());
        let expected: Vec<(StatRow, Option<String>)> = lua["rows"].as_array().into_iter().flatten().map(row).collect();
        assert!(expected.len() > 5, "{name}: the Lua stat box is nearly empty");
        if name == "spirit minions" {
            assert!(stats.minion.is_some(), "{name}: the build has no minion");
        }
        for (i, (got, (want, key))) in rows.iter().zip(&expected).enumerate() {
            assert_eq!(&StatRow { breakdown: None, ..got.clone() }, want, "{name}: row {i}");
            assert_eq!(got.breakdown.as_ref().and_then(|b| b.key.as_ref()), key.as_ref(), "{name}: row {i} breakdown key");
        }
        assert!(expected.iter().any(|(_, key)| key.is_some()), "{name}: no stat line has a breakdown");
        assert_eq!(rows.len(), expected.len(), "{name}: row count");
        let lua_warnings: Vec<String> = lua["warnings"].as_array().into_iter().flatten().filter_map(|w| w.as_str().map(String::from)).collect();
        assert_eq!(warnings, lua_warnings, "{name}: warnings");
    }
}

fn actor(json: &Json) -> ActorStats {
    let text = |key: &str| json[key].as_str().map(String::from);
    ActorStats {
        output: table(&json["output"]),
        skill_flags: json["flags"].as_array().into_iter().flatten().filter_map(|f| f.as_str().map(String::from)).collect(),
        info_message: text("info"),
        info_message2: text("info2"),
        disable_reason: text("disable"),
        breakdowns: json["breakdowns"].as_object().map(|keys| keys.iter().map(|(k, v)| (k.clone(), v.as_bool().unwrap_or(false))).collect()),
    }
}

fn table(json: &Json) -> Table {
    let mut t = Table::new();
    for (key, value) in json.as_object().into_iter().flatten() {
        t.set(key.as_str(), value_of(value));
    }
    t
}

fn value_of(json: &Json) -> Value {
    match json {
        Json::Bool(b) => Value::Bool(*b),
        Json::Number(n) => Value::Num(n.as_f64().unwrap_or_default()),
        Json::String(s) => Value::Str(s.clone()),
        Json::Object(o) if o.contains_key("__inf") => Value::Num(f64::INFINITY * o["__inf"].as_f64().unwrap_or(1.0)),
        Json::Object(_) => Value::table(table(json)),
        _ => Value::Nil,
    }
}

/// A Lua row without its breakdown fields, and its breakdown key.
fn row(json: &Json) -> (StatRow, Option<String>) {
    let text = |key: &str| json[key].as_str().map(String::from);
    let row = StatRow { height: json["height"].as_f64().unwrap_or_default() as f32, left: text("left"), right: text("right"), centered: json["centered"].as_bool().unwrap_or(false), breakdown: None };
    (row, text("breakdown"))
}
