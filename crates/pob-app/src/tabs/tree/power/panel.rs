//! The Tree tab's node power controls (`TreeTab` "Show Node Power:", depth and stat
//! selection, the power report button) and `PowerReportListControl`.

use std::time::Duration;

use eframe::egui::{self, Rect, Ui};
use pob_tree::NodeId;

use super::builder::{PowerJob, PowerRequest};
use super::list_ui::{Column, table};
use super::report::{ReportColumn, ReportFilter, ReportRow, build_report, filter_rows, sort_rows};
use super::stats::{PowerStat, node_power_stats};
use crate::build::state::BuildState;
use crate::format::NumberFormat;
use crate::tabs::tree::overlay::HeatMap;
use crate::tabs::tree::view::TreeView;
use crate::widgets::dropdown::Dropdown;

/// Time given to the power calculation each frame (`powerBuilderFrameBudget`).
const FRAME_BUDGET: Duration = Duration::from_millis(16);
const DEPTHS: [&str; 5] = ["All", "5", "10", "15", "Custom"];
/// `nodePowerMaxDepthSelect:SelByValue(5)`.
const DEFAULT_DEPTH: usize = 1;
pub const REPORT_HEIGHT: f32 = 194.0;
const REPORT_WIDTH: f32 = 700.0;

pub struct PowerPanel {
    /// Index into `node_power_stats()`; the first entry is "Offence/Defence".
    stat: usize,
    depth: usize,
    custom_depth: String,
    pub job: Option<PowerJob>,
    pub show_report: bool,
    filter: ReportFilter,
    report: Option<Vec<ReportRow>>,
    rows: Vec<ReportRow>,
    selected: Option<usize>,
}

impl Default for PowerPanel {
    fn default() -> Self {
        Self {
            stat: 0,
            depth: DEFAULT_DEPTH,
            custom_depth: String::new(),
            job: None,
            show_report: false,
            filter: ReportFilter::default(),
            report: None,
            rows: Vec::new(),
            selected: None,
        }
    }
}

impl PowerPanel {
    fn stat(&self) -> &'static PowerStat {
        node_power_stats().nth(self.stat).unwrap_or_else(|| node_power_stats().next().expect("power stats"))
    }

    fn max_depth(&self) -> Option<u32> {
        match DEPTHS[self.depth] {
            "All" => None,
            "Custom" => self.custom_depth.parse().ok(),
            n => n.parse().ok(),
        }
    }

    fn request(&self) -> PowerRequest {
        PowerRequest { stat: Some(self.stat().clone()), max_depth: self.max_depth() }
    }

    /// Advances the calculation while the heat map shows; restarts it when the build or the
    /// stat changed, or when the depth grew (`CalcsTab:BuildPower`). The whole-path pass only
    /// runs while the report is open (`pathPowerWanted`), from the frame after the first pass.
    pub fn update(&mut self, build: &BuildState, heat_map: bool, num: &NumberFormat) {
        if !heat_map {
            return;
        }
        let request = self.request();
        let stale = self.job.as_ref().is_none_or(|job| job.revision != build.revision || job.request.stat != request.stat || deeper(request.max_depth, job.request.max_depth));
        if stale {
            self.job = Some(PowerJob::new(build, request));
            self.report = None;
            self.relist();
        }
        let stat = self.stat();
        let Some(job) = self.job.as_mut() else { return };
        let finished = if job.done {
            self.show_report && job.paths_pending() && job.step_paths(&build.spec(), FRAME_BUDGET)
        } else {
            job.step(&build.spec(), FRAME_BUDGET)
        };
        if !finished {
            return;
        }
        let granted = build.env.as_ref().map(|e| e.granted_passives.borrow().clone()).unwrap_or_default();
        self.report = Some(build_report(&build.spec(), &granted, &job.results, stat, num));
        self.relist();
    }

    pub fn heat_map<'a>(&'a self, theme: &'a str) -> Option<HeatMap<'a>> {
        let job = self.job.as_ref()?;
        Some(HeatMap { results: &job.results, max: job.max(), single: job.request.stat.as_ref().is_some_and(|s| s.stat.is_some()), theme })
    }

    /// Whether the calculation is still running, for repaint requests.
    pub fn busy(&self) -> bool {
        self.job.as_ref().is_some_and(|j| !j.done || (self.show_report && j.paths_pending()))
    }

    fn relist(&mut self) {
        self.rows = self.report.as_deref().map(|r| filter_rows(r, self.filter)).unwrap_or_default();
        sort_rows(&mut self.rows, ReportColumn::Power, self.filter == ReportFilter::Allocated);
        self.selected = None;
    }

    /// The bottom bar controls.
    pub fn controls(&mut self, ui: &mut Ui, view: &mut TreeView, theme: &str) {
        let tip = {
            let (off, def) = theme.split_once('/').unwrap_or(("RED", "BLUE"));
            format!(
                "When enabled, an estimate of the offensive and defensive strength of\neach unallocated passive is calculated and displayed visually.\nOffensive power shows as {}, defensive power as {}.",
                off.to_lowercase(),
                def.to_lowercase()
            )
        };
        if crate::widgets::check::labeled(ui, "Show Node Power:", &mut view.show_heat_map, true).on_hover_text(tip).changed() && !view.show_heat_map {
            self.show_report = false;
        }
        let width = if DEPTHS[self.depth] == "Custom" { 62.0 } else { 47.0 };
        Dropdown::new("node_power_depth").width(width).show_index(ui, &mut self.depth, &DEPTHS).on_hover_text("Limit of Node distance to search (lower = faster)");
        if DEPTHS[self.depth] == "Custom" {
            ui.add(crate::widgets::edit::Edit::number(&mut self.custom_depth, crate::widgets::edit::Filter::Digits).width(70.0));
        }
        if !view.show_heat_map {
            return;
        }
        let labels: Vec<&str> = node_power_stats().map(|stat| stat.label.as_str()).collect();
        Dropdown::new("node_power_stat").width(150.0).fit_entries().show_index(ui, &mut self.stat, &labels);
        let label = if self.show_report { "Hide Power Report" } else { "Show Power Report" };
        if ui.add_sized([150.0, 20.0], egui::Button::new(label)).clicked() {
            self.show_report = !self.show_report;
        }
        if let Some(job) = self.job.as_ref() {
            if !job.done {
                ui.label(format!("Building Power Report... ({}%)", job.percent()));
            } else if self.show_report && job.paths_pending() {
                ui.label(format!("Building Report Paths... ({}%)", job.path_percent()));
            }
        }
    }

    /// The power report list; returns the node to focus when a row was clicked.
    pub fn report_ui(&mut self, ui: &mut Ui, rect: Rect, build: &BuildState) -> Option<NodeId> {
        let width = REPORT_WIDTH.min(rect.width() - 8.0);
        let header = Rect::from_min_size(rect.min + egui::vec2(4.0, 2.0), egui::vec2(width, 22.0));
        let list = Rect::from_min_max(egui::pos2(header.min.x, header.max.y + 2.0), egui::pos2(header.min.x + width, rect.max.y - 2.0));
        ui.painter().rect_filled(rect, 0.0, egui::Color32::from_gray(13));
        let mut head = ui.new_child(egui::UiBuilder::new().max_rect(header).layout(egui::Layout::left_to_right(egui::Align::Center)));
        head.label(crate::format::colored_job(&self.label(), egui::FontId::proportional(14.0), egui::Color32::WHITE));
        head.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let labels = ReportFilter::ALL.map(ReportFilter::label);
            let selected = ReportFilter::ALL.iter().position(|f| *f == self.filter);
            let chosen = Dropdown::new("power_report_filter").width(200.0).show(ui, selected, &labels).chosen.map(|i| ReportFilter::ALL[i]);
            if let Some(filter) = chosen.filter(|f| *f != self.filter) {
                self.filter = filter;
                self.relist();
            }
        });
        let stat_label = self.stat().label.clone();
        let columns = [
            Column { label: "Type", width: width * 0.15, sortable: true },
            Column { label: "Node Name", width: width * 0.45, sortable: false },
            Column { label: &stat_label, width: width * 0.16, sortable: true },
            Column { label: "Points", width: width * 0.05, sortable: true },
            Column { label: "Per Point", width: width * 0.16, sortable: true },
        ];
        let rows = &self.rows;
        let response = table(ui, "power_report", list, &columns, rows.len(), self.selected, |r, c| {
            let row = &rows[r];
            match c {
                0 => row.node_type.as_str().to_string(),
                1 => row.name.clone(),
                2 => row.power_str.clone(),
                3 => row.path_dist.label(),
                _ => row.path_power_str.clone(),
            }
        });
        if let Some(column) = response.header_clicked.and_then(sort_column) {
            sort_rows(&mut self.rows, column, self.filter == ReportFilter::Allocated);
        }
        if let Some((r, row)) = response.row_hovered {
            node_tooltip(row, build, self.rows[r].id);
        }
        if let Some(index) = response.row_selected {
            self.selected = Some(index);
        }
        let clicked = response.row_clicked?;
        self.selected = Some(clicked);
        Some(self.rows[clicked].id)
    }

    fn label(&self) -> String {
        let stat = self.stat();
        if stat.stat.is_none() {
            return format!("^7\"{}\" not supported.  Select a specific stat from the dropdown.", stat.label);
        }
        if self.report.is_some() { "Click to focus node on tree".into() } else { "Building Tree...".into() }
    }
}

/// Whether `new` searches further than `old` (`None` is unlimited).
fn deeper(new: Option<u32>, old: Option<u32>) -> bool {
    match (new, old) {
        (_, None) => false,
        (None, Some(_)) => true,
        (Some(n), Some(o)) => n > o,
    }
}

fn sort_column(index: usize) -> Option<ReportColumn> {
    Some(match index {
        0 => ReportColumn::Type,
        2 => ReportColumn::Power,
        3 => ReportColumn::Points,
        4 => ReportColumn::PerPoint,
        _ => return None,
    })
}

/// `AddValueTooltip`: the node's stat lines.
fn node_tooltip(row: egui::Response, build: &BuildState, id: NodeId) {
    let spec = build.spec();
    let sd: Vec<String> = spec.node(id).map(|n| n.sd().to_vec()).or_else(|| spec.tree.nodes.get(&id).map(|n| n.content.sd.to_vec())).unwrap_or_default();
    if sd.is_empty() {
        return;
    }
    row.on_hover_ui(|ui| {
        for line in sd {
            ui.label(line);
        }
    });
}
