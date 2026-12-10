//! `spec/System/TestPowerReport_spec.lua`: `PowerReportListControl:ReList` with and without
//! "Show Allocated", and `PowerBuilder` / `PathPowerBuilder` with a stub calculator.

use std::cell::Cell;
use std::collections::BTreeSet;
use std::rc::Rc;
use std::time::Duration;

use pob_calc::model::Override;
use pob_core::Table;
use pob_tree::{NodeId, NodeType, PassiveSpec};

use super::builder::{PowerJob, PowerRequest};
use super::report::{PathDist, ReportFilter, ReportRow, filter_rows};
use super::stats::power_stats;
use crate::build::state::BuildState;

fn row(name: &str, power: f64, allocated: bool) -> ReportRow {
    ReportRow {
        name: name.into(),
        power,
        power_str: String::new(),
        path_power: 0.0,
        path_power_str: String::new(),
        allocated,
        id: 0,
        node_type: NodeType::Normal,
        path_dist: PathDist::Points(1.0),
    }
}

fn names(rows: &[ReportRow]) -> Vec<&str> {
    rows.iter().map(|r| r.name.as_str()).collect()
}

#[test]
fn show_unallocated_excludes_allocated_nodes() {
    let rows = [row("allocated", 10.0, true), row("unallocated", 5.0, false)];
    assert_eq!(names(&filter_rows(&rows, ReportFilter::Unallocated)), ["unallocated"]);
}

#[test]
fn show_allocated_includes_allocated_nodes() {
    let rows = [row("allocated", -10.0, true), row("unallocated", 5.0, false)];
    assert_eq!(names(&filter_rows(&rows, ReportFilter::Allocated)), ["allocated"]);
}

/// A non-ascendancy node of `kind` not already taken.
fn pick(spec: &PassiveSpec, kind: impl Fn(NodeType) -> bool, taken: &[NodeId]) -> NodeId {
    spec.nodes.values().find(|n| kind(n.node_type()) && n.ascendancy_name().is_none() && n.base.unlock_constraint.is_none() && !taken.contains(&n.id())).map(|n| n.id()).expect("a matching node")
}

fn dps(value: f64) -> Table {
    let mut out = Table::new();
    out.set("TotalDPS", value);
    out
}

#[test]
fn calculates_multi_node_paths_for_report_rows_and_keeps_standalone_heat_map_scores() {
    let build = BuildState::new_build(None, 0.0).expect("new build");
    let mut spec = PassiveSpec::new(build.spec().tree.clone(), build.spec().ctx.clone());
    let mut ids = Vec::new();
    for kind in [
        &(|t| t == NodeType::Normal) as &dyn Fn(NodeType) -> bool,
        &|t| t == NodeType::Notable,
        &|t| !matches!(t, NodeType::Normal | NodeType::Notable | NodeType::Keystone),
        &|t| t == NodeType::Normal,
        &|t| t == NodeType::Normal,
        &|_| true,
    ] {
        ids.push(pick(&spec, kind, &ids));
    }
    let [hidden, visible, mastery, allocated, adjacent, connector] = ids[..] else { unreachable!() };
    spec.nodes.retain(|id, _| ids.contains(id));
    for (id, node) in spec.nodes.iter_mut() {
        node.alloc = false;
        node.path = None;
        node.depends.clear();
        node.intuitive_leap_likes_affecting.clear();
        node.content.mod_key = String::new();
        let name = [(hidden, "hidden"), (visible, "visible"), (mastery, "mastery"), (allocated, "allocated"), (adjacent, "adjacent")].iter().find(|(n, _)| n == id).map(|(_, name)| *name);
        let Some(name) = name else { continue };
        node.content.mod_key = name.into();
        node.path_dist = 2;
        node.path = Some(vec![*id, connector]);
    }
    let node = spec.nodes.get_mut(&allocated).unwrap();
    node.alloc = true;
    node.path_dist = 0;
    node.path = None;
    node.depends = vec![allocated, connector];
    let node = spec.nodes.get_mut(&adjacent).unwrap();
    node.path_dist = 1;
    node.path = Some(vec![adjacent]);

    let path_calls = Rc::new(Cell::new(0));
    let calls = path_calls.clone();
    let calc = Box::new(move |over: &Override| {
        let removing = !over.remove_nodes.is_empty();
        let nodes: BTreeSet<NodeId> = if removing { over.remove_nodes.clone() } else { over.add_nodes.iter().map(|n| n.id()).collect() };
        if nodes.contains(&connector) {
            calls.set(calls.get() + 1);
            return dps(if removing { 90.0 } else { 130.0 });
        }
        dps(if !nodes.contains(&hidden) && !nodes.contains(&allocated) { 110.0 } else { 100.0 })
    });
    let stat = power_stats().iter().find(|s| s.stat() == Some("TotalDPS")).unwrap().clone();
    let request = PowerRequest { stat: Some(stat), max_depth: None };
    let mut job = PowerJob::with_calculator(&spec, 0, request, Some(calc), dps(100.0), BTreeSet::new(), Vec::new());
    while !job.step(&spec, Duration::from_secs(3600)) {}
    assert_eq!(path_calls.get(), 0);
    assert!(job.results.nodes[&visible].path_power_pending);
    while !job.step_paths(&spec, Duration::from_secs(3600)) {}

    let power = |id: NodeId| job.results.nodes[&id].clone();
    assert_eq!(path_calls.get(), 2);
    assert!(!power(visible).path_power_pending);
    assert_eq!(power(hidden).single_stat, Some(0.0));
    assert_eq!(power(mastery).single_stat, Some(10.0));
    assert_eq!(power(adjacent).path_power, Some(10.0));
    assert_eq!(power(visible).path_power, Some(30.0));
    assert_eq!(power(allocated).single_stat, Some(0.0));
    assert_eq!(power(allocated).path_power, Some(-10.0));
}
