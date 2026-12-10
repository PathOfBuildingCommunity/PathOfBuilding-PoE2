//! `TreeTab:BuildPowerReportList` and the filtering and sorting of `PowerReportListControl`.

use std::cmp::Ordering;

use pob_core::Value;
use pob_core::lua_format::lua_format;
use pob_tree::{NodeId, NodeType, PassiveSpec, SpecNode};

use super::builder::PowerResults;
use super::stats::PowerStat;
use crate::format::{ColorCode, NumberFormat, format_num_sep};
use crate::stats::DISPLAY_STATS;

/// `report.pathDist`: a point count, or one of the Lua's string markers.
#[derive(Clone, Debug, PartialEq)]
pub enum PathDist {
    Points(f64),
    Cluster,
}

impl PathDist {
    /// The "Points" column (`1000` is an anoint-only node).
    pub fn label(&self) -> String {
        match self {
            PathDist::Points(n) if *n == 1000.0 => "Anoint".into(),
            PathDist::Points(n) => lua_format("%d", &[Value::Num(*n)]).unwrap_or_default(),
            PathDist::Cluster => "Cluster".into(),
        }
    }

    fn points(&self) -> Option<f64> {
        match self {
            PathDist::Points(n) => Some(*n),
            PathDist::Cluster => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReportRow {
    pub name: String,
    pub power: f64,
    pub power_str: String,
    pub path_power: f64,
    pub path_power_str: String,
    pub allocated: bool,
    pub id: NodeId,
    pub node_type: NodeType,
    pub path_dist: PathDist,
}

/// The formatting entry of `build.displayStats` for a power stat.
pub struct StatFormat {
    pub fmt: &'static str,
    pub scale: f64,
    pub lower_is_better: bool,
}

impl StatFormat {
    /// The side bar stat of the same name, or `{ fmt = ".1f" }`.
    pub fn for_stat(stat: &str) -> Self {
        DISPLAY_STATS.iter().find(|ds| ds.stat == Some(stat)).map_or(Self { fmt: ".1f", scale: 1.0, lower_is_better: false }, |ds| Self {
            fmt: ds.fmt,
            scale: if ds.pc || ds.is_mod { 100.0 } else { 1.0 },
            lower_is_better: ds.lower_is_better,
        })
    }

    /// `s_format("%"..fmt, value)` through `formatNumSep`, coloured by whether it helps.
    pub fn colored(&self, value: f64, num: &NumberFormat) -> String {
        let text = format_num_sep(&lua_format(&format!("%{}", self.fmt), &[Value::Num(value)]).unwrap_or_default(), num);
        let good = (value > 0.0 && !self.lower_is_better) || (value < 0.0 && self.lower_is_better);
        let bad = (value < 0.0 && !self.lower_is_better) || (value > 0.0 && self.lower_is_better);
        match (good, bad) {
            (true, _) => format!("{}{text}", ColorCode::Positive.escape()),
            (_, true) => format!("{}{text}", ColorCode::Negative.escape()),
            _ => text,
        }
    }
}

/// `TreeTab:IsPowerReportNode(node)`: a non-ascendancy normal, notable or keystone node.
pub fn is_power_report_node(node: &SpecNode) -> bool {
    node.ascendancy_name().is_none() && matches!(node.node_type(), NodeType::Normal | NodeType::Keystone | NodeType::Notable)
}

/// `TreeTab:BuildPowerReportList(currentStat)`: one row per non-ascendancy normal, notable
/// and keystone node, then the unallocated cluster notables, sorted by power.
pub fn build_report(spec: &PassiveSpec, granted: &std::collections::BTreeSet<NodeId>, power: &PowerResults, stat: &PowerStat, num: &NumberFormat) -> Vec<ReportRow> {
    let Some(name) = stat.stat() else { return Vec::new() };
    let fmt = StatFormat::for_stat(name);
    let mut report = Vec::new();
    for node in spec.nodes.values() {
        if !is_power_report_node(node) {
            continue;
        }
        let allocated = node.alloc || granted.contains(&node.id());
        let np = power.nodes.get(&node.id());
        let path_dist = if allocated {
            node.depends.len().max(1) as f64
        } else {
            match np.and_then(|p| p.distance) {
                Some(d) => d as f64,
                None => node.path.as_ref().map_or(1, |p| p.len().max(1)) as f64,
            }
        };
        let node_power = np.and_then(|p| p.single_stat).unwrap_or(0.0) * fmt.scale;
        let pending = np.is_some_and(|p| p.path_power_pending);
        let path_power = if pending { 0.0 } else { np.and_then(|p| p.path_power).unwrap_or(0.0) / path_dist * fmt.scale };
        report.push(ReportRow {
            name: node.dn().to_string(),
            power: node_power,
            power_str: fmt.colored(node_power, num),
            path_power,
            path_power_str: if pending { "...".into() } else { fmt.colored(path_power, num) },
            allocated,
            id: node.id(),
            node_type: node.node_type(),
            path_dist: PathDist::Points(path_dist),
        });
    }
    for id in spec.tree.cluster_node_map.values() {
        let Some(node) = spec.tree.nodes.get(id) else { continue };
        let node_power = power.cluster.get(id).copied().unwrap_or(0.0) * fmt.scale;
        report.push(ReportRow {
            name: node.content.dn.clone(),
            power: node_power,
            power_str: fmt.colored(node_power, num),
            path_power: 0.0,
            path_power_str: "--".into(),
            allocated: false,
            id: *id,
            node_type: node.node_type,
            path_dist: PathDist::Cluster,
        });
    }
    if fmt.lower_is_better {
        report.sort_by(|a, b| a.power.partial_cmp(&b.power).unwrap_or(Ordering::Equal));
    } else {
        report.sort_by(|a, b| b.power.partial_cmp(&a.power).unwrap_or(Ordering::Equal));
    }
    report
}

/// `PowerReportListControl`'s filter dropdown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReportFilter {
    #[default]
    Unallocated,
    UnallocatedAndClusters,
    Allocated,
}

impl ReportFilter {
    pub const ALL: [ReportFilter; 3] = [ReportFilter::Unallocated, ReportFilter::UnallocatedAndClusters, ReportFilter::Allocated];

    pub fn label(self) -> &'static str {
        match self {
            ReportFilter::Unallocated => "Show Unallocated",
            ReportFilter::UnallocatedAndClusters => "Show Unallocated & Clusters",
            ReportFilter::Allocated => "Show Allocated",
        }
    }
}

/// `PowerReportListClass:ReList`.
pub fn filter_rows(rows: &[ReportRow], filter: ReportFilter) -> Vec<ReportRow> {
    rows.iter()
        .filter(|r| {
            if filter == ReportFilter::Allocated {
                return r.allocated;
            }
            if r.allocated {
                return false;
            }
            r.power > 0.0 && (filter == ReportFilter::UnallocatedAndClusters || r.path_dist != PathDist::Cluster)
        })
        .cloned()
        .collect()
}

/// Sortable columns of the report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReportColumn {
    Type,
    Power,
    Points,
    PerPoint,
}

/// `PowerReportListClass:ReSort`: allocated rows hold negative powers, so they sort ascending.
pub fn sort_rows(rows: &mut [ReportRow], column: ReportColumn, allocated: bool) {
    let cmp = |a: f64, b: f64| {
        let ord = a.partial_cmp(&b).unwrap_or(Ordering::Equal);
        if allocated { ord } else { ord.reverse() }
    };
    match column {
        ReportColumn::Type => rows.sort_by(|a, b| a.node_type.as_str().cmp(b.node_type.as_str()).then_with(|| cmp(a.power, b.power))),
        ReportColumn::Power => rows.sort_by(|a, b| cmp(a.power, b.power)),
        ReportColumn::Points => rows.sort_by(|a, b| match (a.path_dist.points(), b.path_dist.points()) {
            (None, None) => Ordering::Equal,
            (None, Some(_)) => Ordering::Greater,
            (Some(_), None) => Ordering::Less,
            (Some(x), Some(y)) if x == y => cmp(a.power, b.power),
            (Some(x), Some(y)) => x.partial_cmp(&y).unwrap_or(Ordering::Equal),
        }),
        ReportColumn::PerPoint => rows.sort_by(|a, b| {
            if a.path_power == b.path_power
                && let (PathDist::Points(x), PathDist::Points(y)) = (&a.path_dist, &b.path_dist)
            {
                return x.partial_cmp(y).unwrap_or(Ordering::Equal);
            }
            cmp(a.path_power, b.path_power)
        }),
    }
}
