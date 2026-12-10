//! The scrolled section area: which rows each section shows, the column layout, and the
//! section frames with their collapse buttons.

use eframe::egui::{self, Pos2, Rect, Sense, Ui, pos2, vec2};
use pob_build::config::{ConfigOption, config_options};

use super::custom_mods::{self, BlocksCtx};
use super::layout::{COLLAPSED_HEIGHT, SECTION_WIDTH, SectionSize, place_sections, row_height, stack_rows};
use super::visibility::{Filter, GateContext, RowState, row_state};
use super::widgets::{RowCtx, RowView, option_row, section_frame};
use super::{Action, ConfigTab};
use crate::build::state::BuildState;
use crate::tabs::AppContext;

const CUSTOM_SECTION: &str = "Custom Modifiers";

/// A section and the rows it shows this frame.
pub struct SectionRows {
    pub name: &'static str,
    pub col: Option<u8>,
    pub rows: Vec<(&'static ConfigOption, RowState)>,
}

/// Groups the option rows into sections, keeping the shown rows.
pub fn visible_sections(build: &BuildState, filter: &Filter) -> Vec<SectionRows> {
    let spec = build.spec();
    let ctx = GateContext { config: &build.doc.config, env: build.env.as_deref(), spec: &spec };
    let mut sections: Vec<SectionRows> = Vec::new();
    for row in config_options() {
        if let Some((name, col)) = &row.section {
            sections.push(SectionRows { name: name.as_str(), col: Some(*col), rows: Vec::new() });
            continue;
        }
        let Some(section) = sections.last_mut() else { continue };
        let state = row_state(row, &ctx, filter);
        if state.shown {
            section.rows.push((row, state));
        }
    }
    sections
}

/// The toolbar and the sections, scrolled together.
pub fn show(ui: &mut Ui, tab: &mut ConfigTab, app: &AppContext, build: &mut BuildState) -> Vec<Action> {
    let viewport = ui.available_size();
    let mut actions = Vec::new();
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        actions.extend(tab.toolbar(ui, build));
        ui.add_space(4.0);
        let filter = Filter::new(&tab.search, tab.show_all);
        actions.extend(sections_ui(ui, tab, app, build, &filter, viewport));
    });
    actions
}

fn sections_ui(ui: &mut Ui, tab: &mut ConfigTab, app: &AppContext, build: &mut BuildState, filter: &Filter, viewport: egui::Vec2) -> Vec<Action> {
    let sections = visible_sections(build, filter);
    let mut placed: Vec<(&SectionRows, Vec<f32>, f32, bool)> = Vec::new();
    for section in &sections {
        let heights: Vec<f32> = if section.name == CUSTOM_SECTION {
            custom_mods::control_heights(&build.doc.config.active().custom_mods, &tab.block_heights)
        } else {
            section.rows.iter().map(|(row, _)| row_height(row)).collect()
        };
        if heights.is_empty() {
            continue;
        }
        let (offsets, height) = stack_rows(&heights);
        let collapsed = tab.collapsed.contains(section.name) && !filter.is_searching();
        placed.push((section, offsets, if collapsed { COLLAPSED_HEIGHT } else { height }, collapsed));
    }
    let sizes: Vec<SectionSize> = placed.iter().map(|(s, _, h, _)| SectionSize { col: s.col, height: *h }).collect();
    let (positions, content_height) = place_sections(&sizes, viewport.x, viewport.y);
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), content_height + 40.0), Sense::hover());
    let mut actions = Vec::new();
    for ((section, offsets, height, collapsed), (x, y)) in placed.iter().zip(positions) {
        let rect = Rect::from_min_size(area.min + vec2(x, y), vec2(SECTION_WIDTH, *height));
        section_frame(ui, rect, section.name);
        collapse_button(ui, rect, section.name, tab);
        if *collapsed {
            continue;
        }
        let origins: Vec<Pos2> = offsets.iter().map(|dy| pos2(rect.min.x, rect.min.y + dy)).collect();
        if section.name == CUSTOM_SECTION {
            let mut cx = BlocksCtx {
                build,
                settings: app.settings,
                compare: &mut tab.compare,
                support: &mut tab.support,
                buffers: &mut tab.block_buffers,
                text_heights: &mut tab.block_heights,
            };
            actions.extend(custom_mods::draw(ui, &origins, &mut cx).map(Action::Block));
            continue;
        }
        for ((row, state), origin) in section.rows.iter().zip(origins) {
            let sources = tab.sources.get(row, build);
            let view = RowView { row, state: *state, sources: sources.as_deref() };
            let mut cx = RowCtx { build, settings: app.settings, compare: &mut tab.compare, buffers: &mut tab.buffers };
            if let (Some(change), Some(var)) = (option_row(ui, origin, &view, &mut cx), row.var.as_deref()) {
                actions.push(Action::Input(var, change));
            }
        }
    }
    actions
}

/// The "-"/"+" toggle on the right of the section's top border.
fn collapse_button(ui: &mut Ui, rect: Rect, name: &'static str, tab: &mut ConfigTab) {
    let is_collapsed = tab.collapsed.contains(name);
    let button = Rect::from_min_size(pos2(rect.max.x - 22.0, rect.min.y - 7.0), vec2(16.0, 16.0));
    if ui.put(button, egui::Button::new(if is_collapsed { "+" } else { "-" }).small()).clicked() {
        if is_collapsed {
            tab.collapsed.remove(name);
        } else {
            tab.collapsed.insert(name);
        }
    }
}
