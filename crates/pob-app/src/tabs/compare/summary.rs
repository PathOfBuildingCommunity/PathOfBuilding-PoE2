//! The Summary view (`DrawSummary`): the stat comparison, then the compare power report
//! with its metric and category controls (`ComparePowerReportListControl`).

use std::cmp::Ordering;

use eframe::egui::{self, Align2, Color32, FontId, Rect, Ui, pos2, vec2};

use super::entry::CompareEntry;
use super::power::{Categories, ComparePowerJob, CompareRow};
use super::power_tips::PowerTips;
use super::stat_list::{SummaryRow, stat_rows, summary_actors};
use crate::build::state::BuildState;
use crate::format::{ColorCode, colored_job};
use crate::settings::Settings;
use crate::tabs::tree::power::list_ui::{Column, table};
use crate::tabs::tree::power::{PowerStat, node_power_stats};

const LINE_HEIGHT: f32 = 16.0;
const COL1: f32 = 10.0;
const COL2_RIGHT: f32 = 400.0;
const COL3_RIGHT: f32 = 600.0;
const LIST_WIDTH: f32 = 740.0;
const LIST_HEIGHT: f32 = 250.0;

#[derive(Default)]
pub struct Summary {
    /// Index into the metric list; 0 is "-- Select Metric --".
    metric: usize,
    categories: Categories,
    job: Option<ComparePowerJob>,
    /// Identifies the compared build the job was started for.
    job_entry: usize,
    sort: Option<usize>,
    rows: Vec<CompareRow>,
    selected: Option<usize>,
    tips: PowerTips,
}

/// The metrics offered: node power stats with a stat.
fn metrics() -> Vec<&'static PowerStat> {
    node_power_stats().filter(|s| s.stat.is_some()).collect()
}

impl Summary {
    pub fn ui(&mut self, ui: &mut Ui, rect: Rect, settings: &Settings, primary: &mut BuildState, primary_name: &str, entry: &mut CompareEntry, entry_id: usize) {
        self.run(primary, entry, entry_id, settings);
        let num = &settings.number_format;
        let (stats, p_actor, c_actor) = summary_actors(&primary.stats, &entry.state.stats);
        let rows = stat_rows(stats, p_actor, c_actor, num);
        let header_font = FontId::proportional(20.0);
        let compare_w = ui.fonts_mut(|f| f.layout_no_wrap(entry.label.clone(), header_font.clone(), Color32::WHITE).size().x);
        let col3_right = COL3_RIGHT.max(COL2_RIGHT + compare_w + 16.0).min(rect.width() - 200.0);
        let col4 = col3_right + 20.0;
        let painter = ui.painter_at(rect);
        let header_y = rect.min.y + 4.0;
        let text = |pos: egui::Pos2, align: Align2, s: &str, size: f32| {
            let galley = painter.layout_job(colored_job(s, FontId::proportional(size), Color32::WHITE));
            painter.galley(align.anchor_size(pos, galley.size()).min, galley, Color32::WHITE);
        };
        text(pos2(rect.min.x + COL1, header_y), Align2::LEFT_TOP, "^7Stat", 20.0);
        text(pos2(rect.min.x + COL2_RIGHT, header_y), Align2::RIGHT_TOP, &format!("{}{primary_name}", ColorCode::Positive.escape()), 20.0);
        text(pos2(rect.min.x + col3_right, header_y), Align2::RIGHT_TOP, &format!("{}{}", ColorCode::Warning.escape(), entry.label), 20.0);
        text(pos2(rect.min.x + col4, header_y), Align2::LEFT_TOP, "^7Difference", 20.0);
        painter.rect_filled(Rect::from_min_size(pos2(rect.min.x + 4.0, rect.min.y + 30.0), vec2(rect.width() - 8.0, 2.0)), 0.0, Color32::from_gray(128));
        let body = Rect::from_min_max(pos2(rect.min.x, rect.min.y + 36.0), rect.max);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body));
        egui::ScrollArea::vertical().id_salt("compare_summary").auto_shrink([false, false]).show(&mut child, |ui| {
            let height = rows.iter().map(|r| if *r == SummaryRow::Spacer { 6.0 } else { LINE_HEIGHT + 1.0 }).sum::<f32>();
            let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), egui::Sense::hover());
            let painter = ui.painter_at(area);
            let mut y = area.min.y;
            let text = |pos: egui::Pos2, align: Align2, s: &str| {
                let galley = painter.layout_job(colored_job(s, FontId::proportional(14.0), Color32::WHITE));
                painter.galley(align.anchor_size(pos, galley.size()).min, galley, Color32::WHITE);
            };
            for row in &rows {
                let SummaryRow::Stat { label, primary, compare, diff } = row else {
                    y += 6.0;
                    continue;
                };
                text(pos2(area.min.x + COL1, y), Align2::LEFT_TOP, label);
                text(pos2(area.min.x + COL2_RIGHT, y), Align2::RIGHT_TOP, primary);
                text(pos2(area.min.x + col3_right, y), Align2::RIGHT_TOP, compare);
                text(pos2(area.min.x + col4, y), Align2::LEFT_TOP, diff);
                y += LINE_HEIGHT + 1.0;
            }
            ui.add_space(16.0);
            ui.separator();
            self.power_report(ui, primary, settings);
        });
    }

    /// Starts the report when the metric, categories or either build changed, then advances it.
    fn run(&mut self, primary: &mut BuildState, entry: &mut CompareEntry, entry_id: usize, settings: &Settings) {
        let Some(stat) = self.metric.checked_sub(1).and_then(|i| metrics().get(i).copied()) else {
            self.job = None;
            return;
        };
        let stale = self.job.as_ref().is_none_or(|j| {
            j.stat != *stat || j.categories != self.categories || j.revisions != (primary.revision, entry.state.revision) || self.job_entry != entry_id
        });
        if stale {
            self.job = Some(ComparePowerJob::new(primary, &mut entry.state, stat, self.categories));
            self.job_entry = entry_id;
            self.rows.clear();
            self.selected = None;
        }
        let Some(job) = self.job.as_mut() else { return };
        if job.done {
            return;
        }
        if job.step_frame(primary, &settings.number_format) {
            self.rows = job.results.clone();
            self.selected = None;
            sort_rows(&mut self.rows, 2);
            self.sort = Some(2);
        }
    }

    fn power_report(&mut self, ui: &mut Ui, primary: &BuildState, settings: &Settings) {
        ui.label(egui::RichText::new("Compare Power Report").size(20.0).color(Color32::WHITE));
        let metrics = metrics();
        ui.horizontal(|ui| {
            ui.label("Metric:");
            let label = |i: usize| if i == 0 { "-- Select Metric --".to_string() } else { metrics[i - 1].label.clone() };
            let labels: Vec<String> = (0..=metrics.len()).map(label).collect();
            let metric = crate::widgets::dropdown::Dropdown::new("compare_power_metric").width(200.0).show_index(ui, &mut self.metric, &labels);
            if !metric.has_focus() {
                metric.on_hover_text("Select a metric to calculate power report");
            }
            let c = &mut self.categories;
            ui.checkbox(&mut c.tree, "Tree:").on_hover_text("Include passive tree nodes from compared build");
            ui.checkbox(&mut c.items, "Items:").on_hover_text("Include items from compared build");
            ui.checkbox(&mut c.skill_gems, "Skill gems:").on_hover_text("Include skill gem groups unique to compared build");
            ui.checkbox(&mut c.support_gems, "Support gems:").on_hover_text("Include support gems from compared build's active skill");
            ui.checkbox(&mut c.config, "Config:").on_hover_text("Include config option differences from compared build");
        });
        if self.job.as_ref().is_some_and(|j| !j.done) {
            ui.ctx().request_repaint();
        }
        let (rect, _) = ui.allocate_exact_size(vec2(LIST_WIDTH.min(ui.available_width()), LIST_HEIGHT), egui::Sense::hover());
        let width = rect.width();
        let impact_label = self.metric.checked_sub(1).and_then(|i| metrics.get(i)).map(|s| s.label.clone()).unwrap_or_default();
        let columns = [
            Column { label: "Category", width: width * 0.10, sortable: true },
            Column { label: "Name", width: width * 0.44, sortable: false },
            Column { label: &impact_label, width: width * 0.22, sortable: true },
            Column { label: "Points", width: width * 0.06, sortable: true },
            Column { label: "Per Point", width: width * 0.14, sortable: true },
        ];
        let rows = &self.rows;
        let response = table(ui, "compare_power", rect, &columns, rows.len(), self.selected, |r, c| {
            let row = &rows[r];
            match c {
                0 => format!("{}{}", row.category_color, row.category),
                1 => format!("{}{}", row.name_color, row.name),
                2 => row.combined_impact_str.clone(),
                3 => row.path_dist.map(|d| d.to_string()).unwrap_or_default(),
                _ => row.per_point_str.clone().unwrap_or_default(),
            }
        });
        if let Some(status) = self.status() {
            ui.painter().text(rect.min + vec2(6.0, 24.0), Align2::LEFT_TOP, status, FontId::proportional(14.0), Color32::WHITE);
        }
        if let Some(col) = response.header_clicked {
            sort_rows(&mut self.rows, col);
            self.sort = Some(col);
        }
        if let Some((r, row)) = response.row_hovered {
            self.tips.show(&row, primary, settings, &self.rows[r]);
        }
        self.selected = response.row_clicked.or(response.row_selected).or(self.selected);
    }

    /// `statusText`, shown while the list is empty.
    fn status(&self) -> Option<String> {
        if self.metric == 0 {
            return Some("Select a metric above to generate the power report.".into());
        }
        let job = self.job.as_ref()?;
        if !job.done {
            return (job.percent() < 100).then(|| format!("Calculating... {}%", job.percent()));
        }
        self.rows.is_empty().then(|| "No differences found.".into())
    }
}

/// `ComparePowerReportListClass:ReSort` (column index 0-based).
fn sort_rows(rows: &mut [CompareRow], column: usize) {
    let desc = |a: f64, b: f64| b.partial_cmp(&a).unwrap_or(Ordering::Equal);
    match column {
        0 => rows.sort_by(|a, b| a.category.cmp(b.category).then_with(|| desc(a.impact.abs(), b.impact.abs()))),
        2 => rows.sort_by(|a, b| desc(a.impact, b.impact)),
        3 => rows.sort_by(|a, b| {
            let (x, y) = (a.path_dist.unwrap_or(99999), b.path_dist.unwrap_or(99999));
            x.cmp(&y).then_with(|| desc(a.impact.abs(), b.impact.abs()))
        }),
        4 => rows.sort_by(|a, b| desc(a.per_point.unwrap_or(-99999.0), b.per_point.unwrap_or(-99999.0))),
        _ => {}
    }
}
