//! `CalcsTab:PowerBuilder`: the power of every node, worked through a few nodes per frame
//! (the Lua coroutine yields every 16 ms), nearest nodes first; then `PathPowerBuilder`, the
//! whole-path calculations the power report shows, deferred until the report is open.
//!
//! Large jobs run their calculations on worker threads ahead of the in-order pass, which then
//! takes each output from the workers instead of calculating it, so the results, maxima and
//! path queue come out as in the single-threaded Lua.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use pob_calc::calcs::MiscCalculator;
use pob_calc::model::Override;
use pob_core::Table;
use pob_tree::{NodeId, PassiveSpec, SpecNode, TreeNode};

use super::report::is_power_report_node;
use super::stats::{PowerStat, calculate_power_stat, combined_off_def, lua_max};
use super::workers::{Task, TaskOutput, Workers};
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
    path_queue: Vec<(NodeId, Task)>,
    path_cursor: usize,
    workers: Option<Workers>,
    /// The build the workers load, kept to start them again for the path pass.
    worker_xml: Option<String>,
    /// The cache key of each node pass task sent to the workers, by task index.
    worker_keys: Vec<String>,
    /// Worker outputs not yet taken by the in-order pass, by cache key.
    ready: HashMap<String, TaskOutput>,
    /// Worker outputs of the path pass, by path queue index, once its tasks are sent.
    path_ready: Option<Vec<Option<TaskOutput>>>,
    pub results: PowerResults,
    max: PowerMax,
    total: usize,
    pub done: bool,
}

impl PowerJob {
    /// The first pass of `PowerBuilder`: every node's distance, and the work list.
    pub fn new(build: &BuildState, request: PowerRequest) -> Self {
        let mut job = Self::single_threaded(build, request);
        job.start_workers(build);
        job
    }

    /// The job without worker threads: every calculation runs in `step`.
    pub(super) fn single_threaded(build: &BuildState, request: PowerRequest) -> Self {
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
            workers: None,
            worker_xml: None,
            worker_keys: Vec::new(),
            ready: HashMap::new(),
            path_ready: None,
            results,
            max: PowerMax::default(),
            total,
            done,
        }
    }

    /// Sends every distinct calculation of the node pass to the workers, in queue order, so
    /// each cache key is calculated for the node the in-order pass reaches first.
    fn start_workers(&mut self, build: &BuildState) {
        if self.done {
            return;
        }
        let mut seen = HashSet::new();
        let mut tasks = Vec::new();
        {
            let spec = build.spec();
            let nodes = self.queue.iter().filter_map(|(id, _)| spec.node(*id)).filter_map(|node| self.node_task(node));
            let clusters = self.clusters.iter().filter(|id| spec.tree.nodes.contains_key(id)).map(|id| cluster_task(&spec, *id));
            for (key, task) in nodes.chain(clusters) {
                if seen.insert(key.clone()) {
                    tasks.push((key, task));
                }
            }
        }
        let Ok(xml) = build.current_xml() else { return };
        let Some(workers) = Workers::start(&xml, self.request.stat.as_ref(), tasks.len()) else { return };
        for (index, (key, task)) in tasks.into_iter().enumerate() {
            workers.submit(index, task);
            self.worker_keys.push(key);
        }
        self.workers = Some(workers);
        self.worker_xml = Some(xml);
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
            if !self.wait_for_key(spec, budget.saturating_sub(start.elapsed())) {
                return false;
            }
            if self.cursor < self.queue.len() {
                let (id, dist) = self.queue[self.cursor];
                if let Some(node) = spec.node(id) {
                    self.node(spec, node, dist);
                }
            } else if let Some(node) = spec.tree.nodes.get(&self.clusters[self.cursor - self.queue.len()]) {
                self.cluster(spec, node);
            }
            self.cursor += 1;
            if start.elapsed() > budget {
                return false;
            }
        }
        self.results.max = self.max.clone();
        self.done = true;
        self.workers = None;
        true
    }

    /// Whether the worker output the next node pass item needs has arrived, waiting up to
    /// `wait` for it; always true without workers or once the output is cached.
    fn wait_for_key(&mut self, spec: &PassiveSpec, wait: Duration) -> bool {
        if self.workers.is_none() {
            return true;
        }
        let key = if self.cursor < self.queue.len() {
            spec.node(self.queue[self.cursor].0).and_then(|node| self.node_task(node)).map(|(key, _)| key)
        } else {
            let id = self.clusters[self.cursor - self.queue.len()];
            spec.tree.nodes.contains_key(&id).then(|| cluster_task(spec, id).0)
        };
        let Some(key) = key else { return true };
        let available = |job: &Self| job.cache.contains_key(&key) || job.ready.contains_key(&key);
        if !available(self) {
            self.receive(wait);
        }
        available(self)
    }

    /// Files the outputs the workers finished; once they all stopped, the remaining work runs
    /// on this thread.
    fn receive(&mut self, wait: Duration) {
        let Some(workers) = &self.workers else { return };
        let Some(outputs) = workers.receive(wait) else {
            self.workers = None;
            if let Some(ready) = &mut self.path_ready {
                ready.iter_mut().filter(|slot| slot.is_none()).for_each(|slot| *slot = Some(None));
            }
            return;
        };
        for (index, output) in outputs {
            match index.checked_sub(self.worker_keys.len()) {
                None => {
                    self.ready.insert(self.worker_keys[index].clone(), output);
                }
                Some(path) => {
                    if let Some(slot) = self.path_ready.as_mut().and_then(|ready| ready.get_mut(path)) {
                        *slot = Some(output);
                    }
                }
            }
        }
    }

    /// `CalcsTab:PathPowerBuilder`: the power of allocating (or removing) the whole path to
    /// each queued node, until `budget` runs out; returns whether the queue is done.
    pub fn step_paths(&mut self, spec: &PassiveSpec, budget: Duration) -> bool {
        let start = Instant::now();
        let stat = self.request.stat.clone();
        self.submit_paths();
        while self.path_cursor < self.path_queue.len() {
            let Some(output) = self.path_output(spec, budget.saturating_sub(start.elapsed())) else { return false };
            let id = self.path_queue[self.path_cursor].0;
            let path_power = stat.as_ref().map_or(0.0, |stat| calculate_power_stat(stat, &output, &self.base));
            if let Some(power) = self.results.nodes.get_mut(&id) {
                power.path_power = Some(path_power);
                power.path_power_pending = false;
            }
            self.path_cursor += 1;
            if start.elapsed() > budget {
                return false;
            }
        }
        self.workers = None;
        true
    }

    /// Starts workers for the whole queue the first time the path pass runs.
    fn submit_paths(&mut self) {
        if self.path_ready.is_some() {
            return;
        }
        let Some(xml) = &self.worker_xml else { return };
        let Some(workers) = Workers::start(xml, self.request.stat.as_ref(), self.path_queue.len()) else { return };
        for (index, (_, task)) in self.path_queue.iter().enumerate() {
            workers.submit(self.worker_keys.len() + index, task.clone());
        }
        self.workers = Some(workers);
        self.path_ready = Some(vec![None; self.path_queue.len()]);
    }

    /// The output of the path at the cursor: from the workers when they calculated it,
    /// `None` while it is still running after `wait`.
    fn path_output(&mut self, spec: &PassiveSpec, wait: Duration) -> Option<Table> {
        let pending = |job: &Self| job.path_ready.as_ref().is_some_and(|ready| ready[job.path_cursor].is_none());
        if pending(self) {
            self.receive(wait);
            if pending(self) {
                return None;
            }
        }
        let from_worker = self.path_ready.as_mut().and_then(|ready| ready[self.path_cursor].take()).flatten();
        Some(from_worker.unwrap_or_else(|| self.calc(&self.path_queue[self.path_cursor].1.to_override(spec))))
    }

    fn calc(&self, over: &Override) -> Table {
        let Some(calc) = &self.calc else { return Table::new() };
        calc(over)
    }

    /// The output for `key`: cached, else from the workers, else calculated here.
    fn cached(&mut self, key: String, task: &Task, spec: &PassiveSpec) -> Table {
        if let Some(output) = self.cache.get(&key) {
            return output.clone();
        }
        let output = match self.ready.remove(&key) {
            Some(Some(output)) => output,
            _ => self.calc(&task.to_override(spec)),
        };
        self.cache.insert(key, output.clone());
        output
    }

    /// The cached calculation the node pass runs for `node`, with its cache key.
    fn node_task(&self, node: &SpecNode) -> Option<(String, Task)> {
        let id = node.id();
        if self.granted.contains(&id) {
            return None;
        }
        let key = power_cache_key(node, &self.radius_nodes);
        Some(if node.alloc { (format!("{key}_remove"), Task::Remove(vec![id])) } else { (key, Task::Add(vec![id])) })
    }

    fn node(&mut self, spec: &PassiveSpec, node: &SpecNode, dist: u32) {
        let id = node.id();
        let mut power = NodePower { distance: Some(dist), ..Default::default() };
        let Some((key, task)) = self.node_task(node) else {
            self.results.nodes.insert(id, power);
            return;
        };
        let output = self.cached(key, &task, spec);
        if !node.alloc {
            if let Some(stat) = self.request.single().cloned() {
                let single = calculate_power_stat(&stat, &output, &self.base);
                power.single_stat = Some(single);
                if let Some(path) = node.path.as_ref().filter(|_| node.ascendancy_name().is_none()) {
                    self.max.single_stat = lua_max(self.max.single_stat, single);
                    if dist <= 1 {
                        power.path_power = Some(single);
                    } else if single > 0.0 && is_power_report_node(node) {
                        power.path_power_pending = true;
                        self.path_queue.push((id, Task::Add(path.clone())));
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
        } else {
            if let Some(stat) = self.request.single() {
                let single = calculate_power_stat(stat, &output, &self.base);
                power.single_stat = Some(single);
                if is_power_report_node(node) {
                    power.path_power = Some(single);
                    if node.depends.len() > 1 {
                        power.path_power_pending = true;
                        self.path_queue.push((id, Task::Remove(node.depends.clone())));
                    }
                }
            }
        }
        self.results.nodes.insert(id, power);
    }

    /// The cluster notables are tree nodes outside the spec, never allocated themselves.
    fn cluster(&mut self, spec: &PassiveSpec, node: &Arc<TreeNode>) {
        let id = node.id;
        let (key, task) = cluster_task(spec, id);
        let output = self.cached(key, &task, spec);
        if let Some(stat) = self.request.single().cloned() {
            self.results.cluster.insert(id, calculate_power_stat(&stat, &output, &self.base));
        }
    }
}

/// A cluster notable's cached calculation, keyed by its mod key alone as in Lua.
fn cluster_task(spec: &PassiveSpec, id: NodeId) -> (String, Task) {
    let key = spec.tree.nodes.get(&id).map(|n| n.content.mod_key.clone()).unwrap_or_default();
    (key, Task::Cluster(id))
}

/// `calcFunc` as `PowerBuilder` wraps the misc calculator: only the Full DPS roll-up for Full
/// DPS, and without the EHP estimations for the stats that don't set `requiresEHP`.
pub(super) fn calculator(misc: MiscCalculator, stat: Option<&PowerStat>, base: &Table) -> CalcFn {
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
