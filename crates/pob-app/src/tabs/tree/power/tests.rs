//! Node power and the power report against `CalcsTab:PowerBuilder` and
//! `TreeTab:BuildPowerReportList` run in the Lua UI on the same generated build.

use std::collections::BTreeMap;
use std::time::Duration;

use pob_oracle::Oracle;
use serde_json::Value as Json;

use super::builder::{PowerJob, PowerRequest, PowerResults};
use super::report::{PathDist, build_report};
use super::stats::power_stats;
use super::test_build::{LUA_NUM, TestBuild, close, load_state, num};
use crate::build::state::BuildState;
use crate::format::NumberFormat;

const SPARK: TestBuild = TestBuild { class_id: 7, spread: 20, groups: &["Label: Main\nSpark 20/0  1"], near_keystone: true };
const DEPTH: u32 = 2;

const LUA_POWER: &str = r#"
local calcsTab = build.calcsTab
for _, stat in ipairs(data.powerStatList) do
    if stat.label == __label then calcsTab.powerStat = stat end
end
calcsTab.nodePowerMaxDepth = __depth
local function run(func)
    local co = coroutine.create(function() func(calcsTab) end)
    repeat
        local ok, err = coroutine.resume(co)
        if not ok then error(err) end
    until coroutine.status(co) == "dead"
end
local function dumpReport()
    local report = { }
    for i, r in ipairs(build.treeTab:BuildPowerReportList(calcsTab.powerStat)) do
        report[i] = { id = r.id, name = r.name, power = __num(r.power), powerStr = r.powerStr, pathPowerStr = r.pathPowerStr,
            allocated = r.allocated and true or false, pathDist = r.pathDist, type = r.type }
    end
    return report
end
run(calcsTab.PowerBuilder)
local pending = { }
for id, node in pairs(build.spec.nodes) do
    if node.power.pathPowerPending then table.insert(pending, id) end
end
table.sort(pending)
local pendingReport = dumpReport()
if calcsTab.pathPowerQueue then run(calcsTab.PathPowerBuilder) end
local nodes = { }
for id, node in pairs(build.spec.nodes) do
    if next(node.power) then
        local p = { }
        for k, v in pairs(node.power) do p[k] = __num(v) end
        nodes[tostring(id)] = p
    end
end
local clusters = { }
for _, node in pairs(build.spec.tree.clusterNodeMap) do
    if node.power and node.power.singleStat then clusters[tostring(node.id)] = __num(node.power.singleStat) end
end
local max = { }
for k, v in pairs(calcsTab.powerMax) do max[k] = __num(v) end
return { nodes = nodes, clusters = clusters, max = max, pending = pending, pendingReport = pendingReport, report = dumpReport() }
"#;

#[test]
fn node_power_matches_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    oracle.exec(LUA_NUM).unwrap();
    let xml = SPARK.make(&oracle);
    let build = load_state(&xml);
    for label in ["Offence/Defence", "Life", "Combined DPS", "Full DPS", "Effective Hit Pool", "Physical Max Hit"] {
        let globals = oracle.lua().globals();
        globals.set("__label", label).unwrap();
        globals.set("__depth", DEPTH).unwrap();
        let lua = oracle.eval_json(LUA_POWER).unwrap_or_else(|e| panic!("{label}: {e}"));
        let stat = power_stats().iter().find(|s| s.label == label).unwrap();
        let mut job = PowerJob::new(&build, PowerRequest { stat: Some(stat.clone()), max_depth: Some(DEPTH) });
        while !job.step(&build.spec(), Duration::from_secs(3600)) {}
        let mut pending: Vec<u32> = job.results.nodes.iter().filter(|(_, p)| p.path_power_pending).map(|(id, _)| *id).collect();
        pending.sort_unstable();
        let lua_pending: Vec<u32> = lua["pending"].as_array().into_iter().flatten().map(|id| id.as_u64().unwrap() as u32).collect();
        assert_eq!(pending, lua_pending, "{label}: nodes queued for the path pass");
        let granted = build.env.as_ref().unwrap().granted_passives.borrow().clone();
        if stat.stat.is_some() {
            let report = build_report(&build.spec(), &granted, &job.results, stat, &NumberFormat::default());
            compare_report(label, &report, &lua["pendingReport"]);
        }
        while !job.step_paths(&build.spec(), Duration::from_secs(3600)) {}
        compare_nodes(label, &build, &job.results, &lua["nodes"]);
        compare_max(label, &job.results, &lua["max"]);
        for (id, want) in lua["clusters"].as_object().into_iter().flatten() {
            let got = job.results.cluster.get(&id.parse().unwrap()).copied().unwrap_or(f64::NAN);
            assert!(close(got, num(want).unwrap()), "{label}: cluster node {id}: {got} vs {want}");
        }
        if stat.stat.is_none() {
            assert!(lua["report"].as_array().is_none_or(|r| r.is_empty()), "{label}: Lua has no report for the combined estimate");
            continue;
        }
        let report = build_report(&build.spec(), &granted, &job.results, stat, &NumberFormat::default());
        compare_report(label, &report, &lua["report"]);
    }
}

fn compare_nodes(label: &str, build: &BuildState, got: &PowerResults, want: &Json) {
    let want = want.as_object().expect("node powers");
    let spec = build.spec();
    let mut kinds = BTreeMap::new();
    let mut checked = 0;
    for (id, power) in want {
        let id: u32 = id.parse().unwrap();
        let rust = got.nodes.get(&id).unwrap_or_else(|| panic!("{label}: node {id} has no Rust power"));
        for (field, value) in [("singleStat", rust.single_stat), ("pathPower", rust.path_power), ("offence", rust.offence), ("defence", rust.defence)] {
            let lua = num(&power[field]);
            match (value, lua) {
                (Some(a), Some(b)) => assert!(close(a, b), "{label}: node {id} {field}: Rust {a} vs Lua {b}"),
                (None, None) => {}
                _ => panic!("{label}: node {id} {field}: Rust {value:?} vs Lua {lua:?}"),
            }
        }
        assert_eq!(rust.distance.map(f64::from), num(&power["distance"]), "{label}: node {id} distance");
        if rust.single_stat.is_some() {
            checked += 1;
            let node = spec.node(id).unwrap();
            *kinds.entry(format!("{}{}", if node.alloc { "allocated " } else { "" }, node.node_type().as_str())).or_insert(0) += 1;
        }
    }
    assert!(checked > 20, "{label}: only {checked} nodes have a power");
    eprintln!("{label}: {checked} node powers match ({kinds:?})");
}

fn compare_max(label: &str, got: &PowerResults, want: &Json) {
    let m = &got.max;
    for (field, value) in [("singleStat", m.single_stat), ("offence", m.offence), ("defence", m.defence), ("offencePerPoint", m.offence_per_point), ("defencePerPoint", m.defence_per_point)] {
        let lua = num(&want[field]).unwrap_or(0.0);
        assert!(close(value, lua), "{label}: powerMax.{field}: Rust {value} vs Lua {lua}");
    }
}

/// Rows with equal power have no defined order in the Lua sort, so rows are matched by node.
fn compare_report(label: &str, got: &[super::report::ReportRow], want: &Json) {
    let want = want.as_array().expect("report rows");
    assert_eq!(got.len(), want.len(), "{label}: report row count");
    let powers: Vec<f64> = got.iter().map(|r| r.power).collect();
    let lua_powers: Vec<f64> = want.iter().map(|r| num(&r["power"]).unwrap()).collect();
    for (i, (a, b)) in powers.iter().zip(&lua_powers).enumerate() {
        assert!(close(*a, *b), "{label}: report order differs at row {i}: {a} vs {b}");
    }
    let by_id: BTreeMap<u32, &super::report::ReportRow> = got.iter().map(|r| (r.id, r)).collect();
    for w in want {
        let id = w["id"].as_u64().unwrap() as u32;
        let row = by_id.get(&id).unwrap_or_else(|| panic!("{label}: node {id} missing from the report"));
        assert_eq!(row.name, w["name"].as_str().unwrap(), "{label}: node {id} name");
        assert_eq!(row.power_str, w["powerStr"].as_str().unwrap(), "{label}: node {id} power");
        assert_eq!(row.path_power_str, w["pathPowerStr"].as_str().unwrap(), "{label}: node {id} per point");
        assert_eq!(row.allocated, w["allocated"].as_bool().unwrap(), "{label}: node {id} allocated");
        assert_eq!(row.node_type.as_str(), w["type"].as_str().unwrap(), "{label}: node {id} type");
        let dist = match &w["pathDist"] {
            Json::String(s) if s == "Cluster" => PathDist::Cluster,
            other => PathDist::Points(other.as_f64().unwrap()),
        };
        assert_eq!(row.path_dist, dist, "{label}: node {id} points");
    }
    eprintln!("{label}: {} report rows match", got.len());
}

#[test]
fn power_stat_list_matches_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let lua = oracle
        .eval_json(
            r#"
local out = { }
for i, s in ipairs(data.powerStatList) do
    out[i] = { stat = s.stat or false, label = s.label, requiresEHP = s.requiresEHP or false, ignoreForNodes = s.ignoreForNodes or false,
        ignoreForItems = s.ignoreForItems or false, negate = (s.stat ~= nil and s.transform ~= nil) }
end
return out
"#,
        )
        .unwrap();
    let lua = lua.as_array().expect("power stat list");
    let rust = power_stats();
    assert_eq!(rust.len(), lua.len(), "power stat count");
    for (r, l) in rust.iter().zip(lua) {
        assert_eq!(r.stat(), l["stat"].as_str(), "stat of {}", r.label);
        assert_eq!(r.label, l["label"].as_str().unwrap());
        assert_eq!(r.requires_ehp, l["requiresEHP"].as_bool().unwrap(), "{} requiresEHP", r.label);
        assert_eq!(r.ignore_for_nodes, l["ignoreForNodes"].as_bool().unwrap(), "{} ignoreForNodes", r.label);
        assert_eq!(r.ignore_for_items, l["ignoreForItems"].as_bool().unwrap(), "{} ignoreForItems", r.label);
        assert_eq!(r.negate, l["negate"].as_bool().unwrap(), "{} transform", r.label);
    }
}
