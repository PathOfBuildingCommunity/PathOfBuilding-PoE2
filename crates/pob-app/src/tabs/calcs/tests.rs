//! The Calcs tab against the Lua UI: the section data against `Modules/CalcSections.lua`, and
//! for generated builds the shown rows, their formatted values and every popup.

use pob_calc::calcs::build_output;
use pob_calc::model::{Mode, TableExt};
use pob_core::Value;
use pob_oracle::Oracle;
use serde_json::{Map, Value as Json, json};

use super::breakdown::{PopupSection, PopupSource, popup_sections};
use super::format::format_calc_str;
use super::query::{check_flag, shown_actor};
use super::sections::{Cond, Entry, ModName, SECTIONS};
use crate::format::NumberFormat;

#[path = "../../../../pob-engine/tests/common/mod.rs"]
#[allow(dead_code, unused_imports)]
mod common;

const LUA_SECTIONS: &str = r#"
local sections = LoadModule("Modules/CalcSections")
local condKeys = { "flag", "notFlag", "playerFlag", "skillData", "notSkillData", "haveOutput", "flagList", "notFlagList" }
local function cond(t, out)
    for _, k in ipairs(condKeys) do if t[k] ~= nil then out[k] = t[k] end end
    return out
end
local function entry(e)
    local o = cond(e, { })
    for _, k in ipairs({ "breakdown", "modType", "cfg", "actor", "modSource", "label", "enemy", "gearOnly", "skipSideBarIndex" }) do
        if e[k] ~= nil then o[k] = e[k] end
    end
    if type(e.modName) == "table" then o.modNameList = e.modName elseif e.modName then o.modName = e.modName end
    return o
end
local out = { }
for si, s in ipairs(sections) do
    local subs = { }
    for i, sub in ipairs(s[5]) do
        local d = sub.data
        local sd = cond(d, { rows = { } })
        sd.extra = d.extra
        sd.colWidth = d.colWidth
        for ri, r in ipairs(d) do
            local row = cond(r, { label = r.label, color = r.color, bgCol = r.bgCol, textSize = r.textSize, cells = { } })
            for ci, c in ipairs(r) do
                local cell = { format = c.format, entries = { } }
                for ei, e in ipairs(c) do cell.entries[ei] = entry(e) end
                row.cells[ci] = cell
            end
            sd.rows[ri] = row
        end
        subs[i] = { label = sub.label, defaultCollapsed = sub.defaultCollapsed or false, data = sd }
    end
    out[si] = { width = s[1], id = s[2], group = s[3], colour = s[4], subs = subs }
end
return out
"#;

/// `popup(bd)`: the sections of a `CalcBreakdownControl` as the tests compare them.
pub(super) const LUA_POPUP: &str = r#"
local function popup(bd)
    local list = { }
    for _, s in ipairs(bd.sectionList) do
        if s.type == "TEXT" then
            local lines = { }
            for i, line in ipairs(s.lines) do lines[i] = tostring(line) end
            list[#list + 1] = { text = lines }
        elseif s.type == "RADIUS" then
            list[#list + 1] = { radius = s.radius }
        else
            local cols, rows = { }, { }
            for _, c in ipairs(s.colList) do cols[#cols + 1] = c.key end
            for _, r in ipairs(s.rowList) do
                local row = { }
                for _, c in ipairs(s.colList) do
                    if r[c.key] then row[c.key] = tostring(r[c.key]) end
                end
                rows[#rows + 1] = row
            end
            list[#list + 1] = { label = s.label, footer = s.footer, cols = cols, rows = rows }
        end
    end
    return list
end
"#;

/// Every shown row of every section with its formatted cells, and for cells in enabled
/// sections the popup sections `SetBreakdownData` builds.
const LUA_CALCS: &str = r#"
local tab = build.calcsTab
tab.input.showMinion = __showMinion
local env = tab.calcsEnv
local actor = tab.input.showMinion and env.minion or env.player
local bd = tab.controls.breakdown
local out = { }
for _, section in ipairs(tab.sectionList) do
    local enabled = tab:CheckFlag(section) and true or false
    local cells = { }
    for ui, sub in ipairs(section.subSection) do
        for ri, row in ipairs(sub.data) do
            if tab:CheckFlag(row) then
                for ci, col in ipairs(row) do
                    if col.format then
                        local cell = { id = ui .. "/" .. ri .. "/" .. ci, label = row.label, value = section:FormatStr(col.format, actor, col) }
                        if enabled and #col > 0 then
                            tab:ClearDisplayStat()
                            bd:SetBreakdownData(col, true)
                            if bd.shown then cell.popup = popup(bd) end
                        end
                        cells[#cells + 1] = cell
                    end
                end
            end
        end
    end
    out[#out + 1] = { enabled = enabled, cells = cells }
end
tab:ClearDisplayStat()
return out
"#;

#[test]
fn sections_match_calc_sections_module() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let lua = normalise(oracle.eval_json(LUA_SECTIONS).expect("dump CalcSections"));
    let rust = normalise(Json::Array(SECTIONS[1..].iter().map(section_json).collect()));
    let (lua, rust) = (lua.as_array().unwrap(), rust.as_array().unwrap());
    assert_eq!(lua.len(), rust.len(), "section count");
    for (i, (l, r)) in lua.iter().zip(rust).enumerate() {
        assert_eq!(l, r, "section {}", i + 1);
    }
}

#[test]
fn calcs_tab_matches_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let mut diffs = Vec::new();
    let mut checked = (0, 0);
    for case in common::cases(&oracle) {
        let xml = common::lua_build_xml(&oracle, &case);
        let passes: &[bool] = if case.name == "minions" { &[false, true] } else { &[false] };
        for &show_minion in passes {
            let name = format!("{}{}", case.name, if show_minion { " (minion)" } else { "" });
            oracle.lua().globals().set("__showMinion", show_minion).unwrap();
            let lua = oracle.eval_json(&format!("{LUA_POPUP}\n{LUA_CALCS}")).unwrap_or_else(|e| panic!("{name}: {e}"));
            let rust = rust_calcs(&xml, show_minion);
            compare(&name, &lua, &rust, &mut diffs, &mut checked);
        }
    }
    assert!(checked.0 > 1000 && checked.1 > 200, "too little compared: {checked:?}");
    assert!(diffs.is_empty(), "{} differences:\n{}", diffs.len(), diffs.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}

/// The Rust counterpart of `LUA_CALCS` for a build file.
fn rust_calcs(xml: &str, show_minion: bool) -> Json {
    let calc = pob_engine::load_build(xml).expect("load build");
    calc.calcs_input.borrow_mut().set("showMinion", Value::Bool(show_minion));
    build_output(&calc, Mode::Main);
    let env = build_output(&calc, Mode::Calcs);
    let actor = shown_actor(&env, calc.calcs_input.borrow().flag("showMinion"));
    let src = PopupSource { env: &env, actor: actor.clone() };
    let num = NumberFormat::default();
    let sections = SECTIONS.iter().map(|section| {
        let enabled = check_flag(section.cond(), &actor, &env.player);
        let mut cells = Vec::new();
        for (sub_index, sub) in section.subs.iter().enumerate() {
            for (row_index, row) in sub.rows.iter().enumerate() {
                if !check_flag(&row.cond, &actor, &env.player) {
                    continue;
                }
                for (col, cell) in row.cells.iter().enumerate() {
                    let Some(format) = cell.format else { continue };
                    let mut out = json!({
                        "id": format!("{}/{}/{}", sub_index + 1, row_index + 1, col + 1),
                        "label": row.label,
                        "value": format_calc_str(format, &actor, Some(cell), &num),
                    });
                    let popup = if enabled && !cell.entries.is_empty() { popup_sections(cell, &src) } else { Vec::new() };
                    if !popup.is_empty() {
                        out["popup"] = Json::Array(popup.iter().map(popup_json).collect());
                    }
                    cells.push(out);
                }
            }
        }
        json!({ "enabled": enabled, "cells": cells })
    });
    Json::Array(sections.collect())
}

pub(super) fn popup_json(section: &PopupSection) -> Json {
    match section {
        PopupSection::Text(lines) => json!({ "text": lines }),
        PopupSection::Radius(radius) => json!({ "radius": radius }),
        PopupSection::Table(table) => {
            let shown = |r: &super::breakdown::PopupRow| table.columns.iter().filter_map(|c| Some((c.key.clone(), json!(r.get(&c.key)?)))).collect();
            let rows: Vec<Json> = table.rows.iter().map(|r| Json::Object(shown(r))).collect();
            json!({ "label": table.label, "footer": table.footer, "cols": table.columns.iter().map(|c| c.key.clone()).collect::<Vec<_>>(), "rows": rows })
        }
    }
}

fn compare(name: &str, lua: &Json, rust: &Json, diffs: &mut Vec<String>, checked: &mut (usize, usize)) {
    let (lua, rust) = (lua.as_array().expect("lua sections"), rust.as_array().expect("rust sections"));
    assert_eq!(lua.len(), rust.len(), "{name}: section count");
    for (i, (l, r)) in lua.iter().zip(rust).enumerate() {
        let at = format!("{name}: {}", SECTIONS[i].id);
        if l["enabled"] != r["enabled"] {
            diffs.push(format!("{at}: enabled {} vs {}", l["enabled"], r["enabled"]));
        }
        let (lc, rc) = (list(&l["cells"]), list(&r["cells"]));
        let ids = |c: &[Json]| c.iter().map(|c| c["id"].as_str().unwrap_or("").to_string()).collect::<Vec<_>>();
        if ids(lc) != ids(rc) {
            diffs.push(format!("{at}: shown cells\n  lua  {:?}\n  rust {:?}", ids(lc), ids(rc)));
            continue;
        }
        for (lcell, rcell) in lc.iter().zip(rc) {
            checked.0 += 1;
            let at = format!("{at} {} ({})", lcell["id"].as_str().unwrap_or(""), lcell["label"].as_str().unwrap_or(""));
            if lcell["value"] != rcell["value"] {
                diffs.push(format!("{at}: value {} vs {}", lcell["value"], rcell["value"]));
            }
            compare_popup(&at, &lcell["popup"], &rcell["popup"], diffs, checked);
        }
    }
}

pub(super) fn compare_popup(at: &str, lua: &Json, rust: &Json, diffs: &mut Vec<String>, checked: &mut (usize, usize)) {
    let (lua, rust) = (list(lua), list(rust));
    if lua.len() != rust.len() {
        diffs.push(format!("{at}: popup sections\n  lua  {}\n  rust {}", Json::Array(lua.to_vec()), Json::Array(rust.to_vec())));
        return;
    }
    for (i, (l, r)) in lua.iter().zip(rust).enumerate() {
        checked.1 += 1;
        let at = format!("{at} popup {i}");
        if l.get("text").is_some() || l.get("radius").is_some() {
            if normalise(l.clone()) != normalise(r.clone()) {
                diffs.push(format!("{at}\n  lua  {l}\n  rust {r}"));
            }
            continue;
        }
        for key in ["label", "footer", "cols"] {
            if l.get(key).unwrap_or(&Json::Null) != r.get(key).unwrap_or(&Json::Null) {
                diffs.push(format!("{at} {key}: {} vs {}", l.get(key).unwrap_or(&Json::Null), r.get(key).unwrap_or(&Json::Null)));
            }
        }
        let rows = |t: &Json| {
            let mut rows: Vec<String> = list(&t["rows"]).iter().map(Json::to_string).collect();
            rows.sort();
            rows
        };
        let (lr, rr) = (rows(l), rows(r));
        if lr != rr {
            let only = |a: &[String], b: &[String]| a.iter().filter(|x| !b.contains(x)).take(6).cloned().collect::<Vec<_>>().join("\n    ");
            diffs.push(format!("{at} rows ({} vs {})\n  lua only\n    {}\n  rust only\n    {}", lr.len(), rr.len(), only(&lr, &rr), only(&rr, &lr)));
        }
    }
}

/// A JSON list; Lua encodes empty tables as objects.
fn list(json: &Json) -> &[Json] {
    json.as_array().map_or(&[], Vec::as_slice)
}

fn section_json(section: &super::sections::Section) -> Json {
    let subs: Vec<Json> = section
        .subs
        .iter()
        .map(|sub| {
            let mut data = cond_json(&sub.cond);
            data.insert("extra".into(), json!(sub.extra));
            data.insert("colWidth".into(), json!(sub.col_width));
            let rows: Vec<Json> = sub
                .rows
                .iter()
                .map(|row| {
                    let mut out = cond_json(&row.cond);
                    out.insert("label".into(), json!(row.label));
                    out.insert("color".into(), json!(row.color));
                    out.insert("bgCol".into(), json!(row.bg_col));
                    out.insert("textSize".into(), json!(row.text_size));
                    let cells: Vec<Json> = row.cells.iter().map(|c| json!({ "format": c.format, "entries": c.entries.iter().map(entry_json).collect::<Vec<_>>() })).collect();
                    out.insert("cells".into(), Json::Array(cells));
                    Json::Object(out)
                })
                .collect();
            data.insert("rows".into(), Json::Array(rows));
            json!({ "label": sub.label, "defaultCollapsed": sub.default_collapsed, "data": data })
        })
        .collect();
    json!({ "width": section.width, "id": section.id, "group": section.group, "colour": section.colour, "subs": subs })
}

fn entry_json(entry: &Entry) -> Json {
    let mut out = cond_json(&entry.cond);
    out.insert("breakdown".into(), json!(entry.breakdown));
    out.insert("modType".into(), json!(entry.mod_type.map(|t| t.as_str())));
    out.insert("cfg".into(), json!(entry.cfg));
    out.insert("actor".into(), json!(entry.actor));
    out.insert("modSource".into(), json!(entry.mod_source));
    out.insert("label".into(), json!(entry.label));
    out.insert("enemy".into(), json!(entry.enemy.then_some(true)));
    out.insert("gearOnly".into(), json!(entry.gear_only.then_some(true)));
    out.insert("skipSideBarIndex".into(), json!(entry.skip_sidebar_index.then_some(true)));
    match entry.mod_name {
        ModName::None => {}
        ModName::One(name) => {
            out.insert("modName".into(), json!(name));
        }
        ModName::List(names) => {
            out.insert("modNameList".into(), json!(names));
        }
    }
    Json::Object(out)
}

fn cond_json(cond: &Cond) -> Map<String, Json> {
    let mut out = Map::new();
    let pairs = [
        ("flag", cond.flag),
        ("notFlag", cond.not_flag),
        ("playerFlag", cond.player_flag),
        ("skillData", cond.skill_data),
        ("notSkillData", cond.not_skill_data),
        ("haveOutput", cond.have_output),
    ];
    for (key, value) in pairs {
        out.insert(key.into(), json!(value));
    }
    if !cond.flag_list.is_empty() {
        out.insert("flagList".into(), json!(cond.flag_list));
    }
    if !cond.not_flag_list.is_empty() {
        out.insert("notFlagList".into(), json!(cond.not_flag_list));
    }
    out
}

/// Drops nulls and `false` flags, makes empty objects empty lists and numbers floats, so both
/// encodings compare equal.
fn normalise(json: Json) -> Json {
    match json {
        Json::Object(map) if map.is_empty() => Json::Array(Vec::new()),
        Json::Object(map) => Json::Object(map.into_iter().filter(|(_, v)| !v.is_null() && *v != Json::Bool(false)).map(|(k, v)| (k, normalise(v))).collect()),
        Json::Array(list) => Json::Array(list.into_iter().map(normalise).collect()),
        Json::Number(n) => json!(n.as_f64().unwrap_or_default()),
        other => other,
    }
}
