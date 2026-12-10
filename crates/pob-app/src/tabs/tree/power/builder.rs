//! `CalcsTab:PowerBuilder`: the power of every node, worked through a few nodes per frame
//! (the Lua coroutine yields every 16 ms), nearest nodes first; then `PathPowerBuilder`, the
//! whole-path calculations the power report shows, deferred until the report is open.

use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use pob_calc::calcs::MiscCalculator;
use pob_calc::model::Override;
use pob_core::Table;
use pob_tree::{NodeId, PassiveSpec, SpecNode, TreeNode};

use super::report::is_power_report_node;
use super::stats::{PowerStat, calculate_power_stat, combined_off_def, lua_max};
use crate::build::state::{BuildState, guarded, snapshot};

/// `calcFunc` as `PowerBuilder` wraps it: an override's outputs.
pub(super) type CalcFn = Box<dyn Fn(&Override) -> Table>;

/// `node.power`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodePower {
    pub single_stat: Option<f64>,
    pub path_power: Option<f64>,
    pub offence: Option<f64>,
    pub defence: Option<f64>,
    pub distance: Option<u32>,
    /// `pathPowerPending`: queued for `PathPowerBuilder`.
    pub path_power_pending: bool,
}

/// `calcsTab.powerMax`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PowerMax {
    pub single_stat: f64,
    pub offence: f64,
    pub offence_per_point: f64,
    pub defence: f64,
    pub defence_per_point: f64,
}

#[derive(Clone, Debug, Default)]
pub struct PowerResults {
    pub nodes: HashMap<NodeId, NodePower>,
    /// `node.power.singleStat` of the cluster notables (`tree.clusterNodeMap`).
    pub cluster: HashMap<NodeId, f64>,
    pub max: PowerMax,
}

/// What the heat map is computed for (`calcsTab.powerStat`, `nodePowerMaxDepth`).
#[derive(Clone, Debug, PartialEq)]
pub struct PowerRequest {
    /// `None` and the "Offence/Defence" entry both give the combined estimate.
    pub stat: Option<PowerStat>,
    pub max_depth: Option<u32>,
}

impl PowerRequest {
    /// The single stat measured, when one is selected for nodes.
    fn single(&self) -> Option<&PowerStat> {
        self.stat.as_ref().filter(|s| s.stat.is_some() && !s.ignore_for_nodes)
    }

    fn combined(&self) -> bool {
        self.stat.as_ref().is_none_or(|s| !s.ignore_for_nodes)
    }
}

/// A node power calculation in progress.
pub struct PowerJob {
    pub request: PowerRequest,
    pub revision: u64,
    calc: Option<CalcFn>,
    base: Table,
    queue: Vec<(NodeId, u32)>,
    clusters: Vec<NodeId>,
    cursor: usize,
    cache: HashMap<String, Table>,
    granted: BTreeSet<NodeId>,
    /// The node sets of `mainEnv.radiusJewelList`, for the cache key.
    radius_nodes: Vec<BTreeSet<NodeId>>,
    /// `calcsTab.pathPowerQueue`.
    path_queue: Vec<(NodeId, Override)>,
    path_cursor: usize,
    pub results: PowerResults,
    max: PowerMax,
    total: usize,
    pub done: bool,
}

impl PowerJob {
    /// The first pass of `PowerBuilder`: every node's distance, and the work list.
    pub fn new(build: &BuildState, request: PowerRequest) -> Self {
        let calc = build.calc.clone();
        let misc = guarded(|| MiscCalculator::new(&calc)).ok();
        let base = misc.as_ref().map(|m| snapshot(&m.base_output.borrow())).unwrap_or_default();
        let calc = misc.map(|misc| calculator(misc, request.stat.as_ref(), &base));
        let granted = build.env.as_ref().map(|e| e.granted_passives.borrow().clone()).unwrap_or_default();
        let radius_nodes = build.env.as_ref().map(|e| e.radius_jewel_list.borrow().iter().map(|r| r.nodes.clone()).collect()).unwrap_or_default();
        Self::with_calculator(&build.spec(), build.revision, request, calc, base, granted, radius_nodes)
    }

    /// The first pass with a given calculator and base output.
    pub(super) fn with_calculator(
        spec: &PassiveSpec,
        revision: u64,
        request: PowerRequest,
        calc: Option<CalcFn>,
        base: Table,
        granted: BTreeSet<NodeId>,
        radius_nodes: Vec<BTreeSet<NodeId>>,
    ) -> Self {
        let mut results = PowerResults::default();
        let mut queue = Vec::new();
        let mut total = 0;
        for node in spec.nodes.values() {
            if node.content.mod_key.is_empty() || granted.contains(&node.id()) || hidden_by_locked_ascendancy(spec, node) {
                continue;
            }
            let dist = distance(spec, node);
            results.nodes.entry(node.id()).or_default().distance = Some(dist);
            if request.max_depth.is_none_or(|d| dist <= d) {
                total += 1;
                queue.push((node.id(), dist));
            }
        }
        queue.sort_by_key(|(id, dist)| (*dist, *id));
        let clusters: Vec<NodeId> = spec.tree.cluster_node_map.values().copied().filter(|id| spec.tree.nodes.get(id).is_some_and(|n| !n.content.mod_key.is_empty())).collect();
        total += clusters.len();
        let done = calc.is_none();
        Self {
            request,
            revision,
            calc,
            base,
            queue,
            clusters,
            cursor: 0,
            cache: HashMap::new(),
            granted,
            radius_nodes,
            path_queue: Vec::new(),
            path_cursor: 0,
            results,
            max: PowerMax::default(),
            total,
            done,
        }
    }

    /// Share of the work done, 0 to 100.
    pub fn percent(&self) -> u32 {
        if self.total == 0 { 100 } else { (self.cursor * 100 / self.total) as u32 }
    }

    /// Whether whole-path calculations are still queued after the first pass.
    pub fn paths_pending(&self) -> bool {
        self.done && self.path_cursor < self.path_queue.len()
    }

    /// Share of the queued path calculations done, 0 to 100.
    pub fn path_percent(&self) -> u32 {
        if self.path_queue.is_empty() { 100 } else { (self.path_cursor * 100 / self.path_queue.len()) as u32 }
    }

    /// The maxima the heat map scales by: live while computing, as in Lua.
    pub fn max(&self) -> &PowerMax {
        if self.done { &self.results.max } else { &self.max }
    }

    /// Works through nodes until `budget` runs out; returns whether the job finished.
    pub fn step(&mut self, spec: &PassiveSpec, budget: Duration) -> bool {
        if self.done {
            return true;
        }
        let start = Instant::now();
        while self.cursor < self.queue.len() + self.clusters.len() {
            if self.cursor < self.queue.len() {
                let (id, dist) = self.queue[self.cursor];
                if let Some(node) = spec.node(id) {
                    self.node(spec, node, dist);
                }
            } else if let Some(node) = spec.tree.nodes.get(&self.clusters[self.cursor - self.queue.len()]) {
                self.cluster(node);
            }
            self.cursor += 1;
            if start.elapsed() > budget {
                return false;
            }
        }
        self.results.max = self.max.clone();
        self.done = true;
        true
    }

    /// `CalcsTab:PathPowerBuilder`: the power of allocating (or removing) the whole path to
    /// each queued node, until `budget` runs out; returns whether the queue is done.
    pub fn step_paths(&mut self, budget: Duration) -> bool {
        let start = Instant::now();
        let stat = self.request.stat.clone();
        while self.path_cursor < self.path_queue.len() {
            let (id, over) = &self.path_queue[self.path_cursor];
            let output = self.calc(over);
            let path_power = stat.as_ref().map_or(0.0, |stat| calculate_power_stat(stat, &output, &self.base));
            if let Some(power) = self.results.nodes.get_mut(id) {
                power.path_power = Some(path_power);
                power.path_power_pending = false;
            }
            self.path_cursor += 1;
            if start.elapsed() > budget {
                return false;
            }
        }
        true
    }

    fn calc(&self, over: &Override) -> Table {
        let Some(calc) = &self.calc else { return Table::new() };
        calc(over)
    }

    fn cached(&mut self, key: String, over: impl FnOnce() -> Override) -> Table {
        if let Some(output) = self.cache.get(&key) {
            return output.clone();
        }
        let output = self.calc(&over());
        self.cache.insert(key, output.clone());
        output
    }

    fn node(&mut self, spec: &PassiveSpec, node: &SpecNode, dist: u32) {
        let id = node.id();
        let key = power_cache_key(node, &self.radius_nodes);
        let mut power = NodePower { distance: Some(dist), ..Default::default() };
        if !node.alloc && !self.granted.contains(&id) {
            let output = self.cached(key, || add_nodes(spec, &[id]));
            if let Some(stat) = self.request.single().cloned() {
                let single = calculate_power_stat(&stat, &output, &self.base);
                power.single_stat = Some(single);
                if let Some(path) = node.path.as_ref().filter(|_| node.ascendancy_name().is_none()) {
                    self.max.single_stat = lua_max(self.max.single_stat, single);
                    if dist <= 1 {
                        power.path_power = Some(single);
                    } else if single > 0.0 && is_power_report_node(node) {
                        power.path_power_pending = true;
                        self.path_queue.push((id, add_nodes(spec, path)));
                    }
                }
            } else if self.request.combined() {
                let (offence, defence) = combined_off_def(&output, &self.base);
                power.offence = Some(offence);
                power.defence = Some(defence);
                power.single_stat = Some(offence);
                if node.path.is_some() && node.ascendancy_name().is_none() {
                    let m = &mut self.max;
                    m.offence = lua_max(m.offence, offence);
                    m.defence = lua_max(m.defence, defence);
                    m.offence_per_point = lua_max(m.offence_per_point, offence / dist as f64);
                    m.defence_per_point = lua_max(m.defence_per_point, defence / dist as f64);
                }
            }
        } else if node.alloc && !self.granted.contains(&id) {
            let output = self.cached(format!("{key}_remove"), || remove_nodes(&[id]));
            if let Some(stat) = self.request.single() {
                let single = calculate_power_stat(stat, &output, &self.base);
                power.single_stat = Some(single);
                if is_power_report_node(node) {
                    power.path_power = Some(single);
                    if node.depends.len() > 1 {
                        power.path_power_pending = true;
                        self.path_queue.push((id, remove_nodes(&node.depends)));
                    }
                }
            }
        }
        self.results.nodes.insert(id, power);
    }

    /// The cluster notables are tree nodes outside the spec, never allocated themselves.
    fn cluster(&mut self, node: &Arc<TreeNode>) {
        let id = node.id;
        let output = self.cached(node.content.mod_key.clone(), || Override { add_nodes: vec![Rc::new(SpecNode::new(node.clone()))], ..Default::default() });
        if let Some(stat) = self.request.single().cloned() {
            self.results.cluster.insert(id, calculate_power_stat(&stat, &output, &self.base));
        }
    }
}

/// `calcFunc` as `PowerBuilder` wraps the misc calculator: only the Full DPS roll-up for Full
/// DPS, and without the EHP estimations for the stats that don't set `requiresEHP`.
fn calculator(misc: MiscCalculator, stat: Option<&PowerStat>, base: &Table) -> CalcFn {
    let use_full_dps = stat.map(|s| s.stat() == Some("FullDPS"));
    if use_full_dps == Some(true) && base.get("FullDPS").is_some() {
        return Box::new(move |over| guarded(|| misc.full_dps_only(over)).unwrap_or_default());
    }
    let skip_ehp = !stat.is_some_and(|s| s.requires_ehp);
    Box::new(move |over| guarded(|| snapshot(&misc.calc_skip_ehp(over, use_full_dps, skip_ehp).borrow())).unwrap_or_default())
}

/// `powerCacheKey(env, node)`: nodes sharing a `modKey` can still calculate differently (radius
/// jewels apply only within their radius, node kinds scale separately, weapon set nodes add a
/// condition), so the key carries those too. Radius indices are 1-based as in Lua.
fn power_cache_key(node: &SpecNode, radius_nodes: &[BTreeSet<NodeId>]) -> String {
    let mut key = format!("{}|{}", node.content.mod_key, node.node_type().as_str());
    if node.base.is_attribute {
        key.push_str("|attribute");
    }
    if let Some(ascendancy) = node.ascendancy_name() {
        key.push('|');
        key.push_str(ascendancy);
    }
    key.push_str(&format!("|{}", node.alloc_mode));
    for (index, nodes) in radius_nodes.iter().enumerate() {
        if nodes.contains(&node.id()) {
            key.push_str(&format!("|{}", index + 1));
        }
    }
    key
}

/// `node.pathDist`, shortened by an allocated Intuitive Leap-like jewel affecting the node.
fn distance(spec: &PassiveSpec, node: &SpecNode) -> u32 {
    let mut dist = node.path_dist;
    for leap in node.intuitive_leap_likes_affecting.iter().filter_map(|id| spec.node(*id)) {
        if leap.alloc {
            dist = leap.path_dist.min(dist).max(1);
        }
    }
    dist
}

fn hidden_by_locked_ascendancy(spec: &PassiveSpec, node: &SpecNode) -> bool {
    let Some(constraint) = &node.base.unlock_constraint else { return false };
    constraint.nodes.iter().filter_map(|id| spec.node(*id)).any(|n| n.ascendancy_name().is_some() && !n.alloc)
}

/// `{ addNodes = { [node] = true, ... } }`.
pub fn add_nodes(spec: &PassiveSpec, ids: &[NodeId]) -> Override {
    Override { add_nodes: ids.iter().filter_map(|id| spec.node(*id)).map(|n| Rc::new(n.clone())).collect(), ..Default::default() }
}

/// `{ removeNodes = { [node] = true, ... } }`.
pub fn remove_nodes(ids: &[NodeId]) -> Override {
    Override { remove_nodes: ids.iter().copied().collect(), ..Default::default() }
}
