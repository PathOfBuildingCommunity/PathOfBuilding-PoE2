//! The side bar stat breakdowns against Build.lua: for generated builds, every stat line's
//! breakdown key and the popup `SetDisplayStat` shows when hovering it.

use pob_build::BuildDocument;
use pob_oracle::Oracle;
use serde_json::{Value as Json, json};

use super::sidebar_sections;
use crate::build::state::BuildState;
use crate::format::NumberFormat;
use crate::stats::{StatActor, stat_rows};
use crate::tabs::calcs::tests::{LUA_POPUP, compare_popup, popup_json};

#[path = "../../../../../../pob-engine/tests/common/mod.rs"]
#[allow(dead_code, unused_imports)]
mod common;

/// Each stat line with a breakdown or modifier names: its key, actor and hovered popup.
const LUA_SIDEBAR: &str = r#"
build.EstimatePlayerProgress = function() end
build:RefreshStatList()
local bd = build.controls.breakdown
local out = { }
for i, line in ipairs(build.controls.statBox.list) do
    if line[1] and (line.breakdown or line.modNames) then
        build:ClearDisplayStat()
        build:SetDisplayStat({ line = line, x = 0, y = 0, width = 300 }, false)
        local entry = { index = i, label = line[1], key = line.breakdown, actor = line.actorName }
        if bd.shown then entry.popup = popup(bd) end
        out[#out + 1] = entry
    end
end
build:ClearDisplayStat()
return out
"#;

#[test]
fn sidebar_breakdowns_match_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let mut diffs = Vec::new();
    let mut checked = (0, 0);
    let mut lines = 0;
    for case in common::cases(&oracle) {
        let xml = common::lua_build_xml(&oracle, &case);
        let lua = oracle.eval_json(&format!("{LUA_POPUP}\n{LUA_SIDEBAR}")).unwrap_or_else(|e| panic!("{}: {e}", case.name));
        let rust = rust_sidebar(&xml);
        let (lua, rust) = (lua.as_array().cloned().unwrap_or_default(), rust.as_array().cloned().unwrap_or_default());
        let heads = |list: &[Json]| list.iter().map(|l| format!("{} {} {} {}", l["index"], l["label"], l["key"], l["actor"])).collect::<Vec<_>>();
        if heads(&lua) != heads(&rust) {
            diffs.push(format!("{}: stat lines\n  lua  {:?}\n  rust {:?}", case.name, heads(&lua), heads(&rust)));
            continue;
        }
        for (l, r) in lua.iter().zip(&rust) {
            lines += 1;
            let at = format!("{}: {}", case.name, l["label"].as_str().unwrap_or(""));
            compare_popup(&at, &l["popup"], &r["popup"], &mut diffs, &mut checked);
        }
    }
    assert!(lines > 60 && checked.1 > 60, "too little compared: {lines} lines, {checked:?}");
    assert!(diffs.is_empty(), "{} differences:\n{}", diffs.len(), diffs.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}

/// The Rust counterpart of `LUA_SIDEBAR` for a build file.
fn rust_sidebar(xml: &str) -> Json {
    let doc = BuildDocument::load(xml).expect("load document");
    let state = BuildState::from_doc(doc, None, "test".into(), String::new()).expect("load build");
    let env = state.env.as_ref().expect("calculated");
    let (rows, _) = stat_rows(&state.stats, &NumberFormat::default());
    let mut out = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let Some(line) = row.breakdown.as_ref().filter(|b| b.key.is_some() || b.mod_names.is_some()) else { continue };
        let actor = match line.actor {
            StatActor::Player => "player",
            StatActor::Minion => "minion",
        };
        let mut entry = json!({ "index": i + 1, "label": row.left, "key": line.key, "actor": actor });
        let popup = sidebar_sections(line, env);
        if !popup.is_empty() {
            entry["popup"] = Json::Array(popup.iter().map(popup_json).collect());
        }
        out.push(entry);
    }
    Json::Array(out)
}
