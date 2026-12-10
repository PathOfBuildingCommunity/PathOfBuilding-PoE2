//! One option row: the label left of the control, and the control for its type (check box,
//! number edit, list, text), with the change it makes and its tooltip.

use std::collections::HashMap;

use eframe::egui::{self, Color32, FontId, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, pos2, vec2};
use pob_build::config::{ConfigOption, ConfigValue, OptionKind};
use pob_build::lua::lua_tonumber;

use super::compare::CompareCache;
use super::layout::{CONTROL_X, row_height};
use super::tooltip::{self, Line};
use super::visibility::RowState;
use crate::build::state::BuildState;
use crate::format::{ColorCode, colored_job, plain_text};
use crate::settings::Settings;

/// What a row draw needs besides the row: the build, and state kept across frames.
pub struct RowCtx<'a> {
    pub build: &'a mut BuildState,
    pub settings: &'a Settings,
    pub compare: &'a mut CompareCache,
    /// Text of the edit boxes, kept while they are focused so partial numbers survive.
    pub buffers: &'a mut HashMap<String, String>,
}

/// A row as drawn this frame.
pub struct RowView<'a> {
    pub row: &'static ConfigOption,
    pub state: RowState,
    /// "Already active from" sources of a check option.
    pub sources: Option<&'a str>,
}

/// Draws the row with its top left at `origin`; returns the new input when the user
/// changed it (`Some(None)` clears it).
pub fn option_row(ui: &mut Ui, origin: egui::Pos2, view: &RowView, cx: &mut RowCtx) -> Option<Option<ConfigValue>> {
    let row = view.row;
    let height = row_height(row);
    let control = match row.kind {
        Some(OptionKind::Text) => Rect::from_min_size(origin + vec2(8.0, 0.0), vec2(344.0, height)),
        Some(OptionKind::List) => Rect::from_min_size(origin + vec2(CONTROL_X, 0.0), vec2(118.0, height)),
        Some(OptionKind::Check) => Rect::from_min_size(origin + vec2(CONTROL_X, 0.0), vec2(18.0, height)),
        Some(_) => Rect::from_min_size(origin + vec2(CONTROL_X, 0.0), vec2(90.0, height)),
        None => Rect::from_min_size(origin + vec2(CONTROL_X, 0.0), vec2(16.0, height)),
    };
    let label_hover = row.label.as_deref().map(|text| draw_label(ui, control, &label_text(text, view)));
    let (response, change) = match (row.kind, row.var.as_deref()) {
        (Some(OptionKind::Check), Some(var)) => check(ui, control, var, label_hover.as_ref(), cx),
        (Some(OptionKind::List), Some(var)) => list(ui, control, row, var, view, cx),
        (Some(OptionKind::Text), Some(var)) => text(ui, control, var, cx),
        (Some(kind), Some(var)) => number(ui, control, var, kind, cx),
        _ => (ui.interact(control, egui::Id::unique(("config_row", control.min.x.to_bits(), control.min.y.to_bits())), Sense::hover()), None),
    };
    if view.state.changed {
        let color = if view.state.invalid { Color32::from_rgb(192, 128, 128) } else { Color32::from_rgb(115, 147, 179) };
        ui.painter().rect_stroke(control.expand(1.0), 2.0, Stroke::new(1.0, color), StrokeKind::Outside);
    }
    let hovered = response.hovered() || label_hover.is_some_and(|r| r.hovered());
    if hovered && row.kind != Some(OptionKind::List) {
        let lines = row_tooltip(row, view, None, cx);
        if !lines.is_empty() {
            response.show_tooltip_ui(|ui| tooltip::show(ui, &lines));
        }
    }
    change
}

/// The label text: red and uncoloured for an invalid option, in the tip colour when
/// another source already grants it.
fn label_text(label: &str, view: &RowView) -> String {
    if view.state.invalid {
        return format!("{}{}", ColorCode::Negative.escape(), plain_text(label));
    }
    if view.sources.is_some() && view.row.kind == Some(OptionKind::Check) {
        let tip = ColorCode::Tip.escape();
        return format!("{tip}{}", label.replace("^7", tip));
    }
    format!("^7{label}")
}

/// Right-aligns the label 4 pixels left of the control, shrinking long labels.
fn draw_label(ui: &mut Ui, control: Rect, text: &str) -> egui::Response {
    let wide = ui.fonts_mut(|f| f.layout_job(colored_job(text, FontId::proportional(14.0), Color32::WHITE))).size().x > 228.0;
    let size = if wide { 12.0 } else { 14.0 };
    let galley = ui.fonts_mut(|f| f.layout_job(colored_job(text, FontId::proportional(size), Color32::WHITE)));
    let right = control.min.x - 4.0;
    let pos = pos2(right - galley.size().x, control.center().y - galley.size().y / 2.0);
    let rect = Rect::from_min_size(pos, galley.size());
    ui.painter().galley(pos, galley, Color32::WHITE);
    ui.interact(rect, egui::Id::unique(("config_label", rect.min.x.to_bits(), rect.min.y.to_bits())), Sense::click())
}

fn check(ui: &mut Ui, rect: Rect, var: &str, label: Option<&egui::Response>, cx: &mut RowCtx) -> (egui::Response, Option<Option<ConfigValue>>) {
    let mut state = cx.build.doc.config.input(var).is_some_and(|v| v.as_bool() != Some(false));
    let mut response = ui.put(rect, egui::Checkbox::without_text(&mut state));
    if let Some(label) = label {
        response = crate::widgets::check::label_toggles(label, response, &mut state);
    }
    let change = response.changed().then_some(Some(ConfigValue::Bool(state)));
    (response, change)
}

/// Number edits accept the characters of their Lua filter, at most 7 of them.
fn number(ui: &mut Ui, rect: Rect, var: &str, kind: OptionKind, cx: &mut RowCtx) -> (egui::Response, Option<Option<ConfigValue>>) {
    let filter = number_filter(kind);
    let config = &cx.build.doc.config;
    let id = egui::Id::unique(("config_edit", var));
    let buf = cx.buffers.entry(var.to_string()).or_default();
    if !ui.memory(|m| m.has_focus(id)) {
        *buf = config.input(var).map(ConfigValue::to_lua_string).unwrap_or_default();
    }
    let placeholder = config.placeholder(var).map(ConfigValue::to_lua_string).unwrap_or_default();
    let response = ui.put(rect, crate::widgets::edit::Edit::number(buf, filter).id(id).placeholder(placeholder).limit(7).margin(vec2(3.0, 1.0)));
    if !response.changed() {
        return (response, None);
    }
    let value = lua_tonumber(buf).map(ConfigValue::Num);
    (response, Some(value))
}

fn text(ui: &mut Ui, rect: Rect, var: &str, cx: &mut RowCtx) -> (egui::Response, Option<Option<ConfigValue>>) {
    let id = egui::Id::unique(("config_text", var));
    let buf = cx.buffers.entry(var.to_string()).or_default();
    if !ui.memory(|m| m.has_focus(id)) {
        *buf = cx.build.doc.config.input(var).map(ConfigValue::to_lua_string).unwrap_or_default();
    }
    let response = ui.put(rect, crate::widgets::edit::Edit::multiline(buf, 4).id(id));
    let change = response.changed().then(|| Some(ConfigValue::Str(buf.replace('\t', ""))));
    (response, change)
}

fn list(ui: &mut Ui, rect: Rect, row: &'static ConfigOption, var: &str, view: &RowView, cx: &mut RowCtx) -> (egui::Response, Option<Option<ConfigValue>>) {
    let config = &cx.build.doc.config;
    let selected = config.input(var).cloned().or_else(|| config.default_state(var, None));
    let index = row.list.iter().position(|c| Some(&c.val) == selected.as_ref());
    let locked = var == "enemyDamageType" && config.enemy_damage_type_locked;
    let labels: Vec<&str> = row.list.iter().map(|c| c.label.as_str()).collect();
    let mut change = None;
    let inner = ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
        ui.add_enabled_ui(!locked, |ui| {
            let output = crate::widgets::dropdown::Dropdown::new(("config_list", var)).width(rect.width()).show_with(ui, index, &labels, |item, i| {
                let lines = row_tooltip(row, view, Some(&row.list[i].val), cx);
                if !lines.is_empty() {
                    item.show_tooltip_ui(|ui| tooltip::show(ui, &lines));
                }
            });
            if let Some(i) = output.chosen.filter(|i| Some(*i) != index) {
                change = Some(Some(row.list[i].val.clone()));
            }
            output.response
        })
        .inner
    });
    let response = inner.inner;
    if response.hovered() {
        let lines = row_tooltip(row, view, selected.as_ref(), cx);
        if !lines.is_empty() {
            response.show_tooltip_ui(|ui| tooltip::show(ui, &lines));
        }
    }
    (response, change)
}

/// The tooltip of a row; for lists, `value` is the entry it is about.
pub(super) fn row_tooltip(row: &ConfigOption, view: &RowView, value: Option<&ConfigValue>, cx: &mut RowCtx) -> Vec<Line> {
    let mut lines = tooltip::option_lines(row, cx.build, view.sources, value);
    if let Some(line) = tooltip::invalid_line(view.state) {
        lines.push(line);
        return lines;
    }
    let Some(var) = row.var.as_deref() else { return lines };
    if !tooltip::compares(row, view.state) {
        return lines;
    }
    let cur = cx.build.doc.config.input(var).cloned();
    let (new, header) = match row.kind {
        Some(OptionKind::Check) => {
            (ConfigValue::Bool(!cur.as_ref().is_some_and(|v| v.as_bool() != Some(false))), "^7Toggling this option will give you:")
        }
        _ => match value {
            Some(v) => (v.clone(), "^7Selecting this option will give you:"),
            None => return lines,
        },
    };
    if Some(&new) == cur.as_ref() {
        return lines;
    }
    let key = format!("{var}:{new}");
    let compare = cx.compare.lines(cx.build, cx.settings, &key, header, |config| config.set_input(var, Some(new.clone())));
    tooltip::push_compare(&mut lines, compare);
    lines
}

/// The frame of a section with its title on the top border.
pub fn section_frame(ui: &mut Ui, rect: Rect, title: &str) {
    let painter = ui.painter();
    painter.rect_stroke(rect, 0.0, Stroke::new(1.0, Color32::from_gray(128)), StrokeKind::Inside);
    let galley = ui.fonts_mut(|f| f.layout_job(colored_job(&format!("^7{title}"), FontId::proportional(14.0), Color32::WHITE)));
    let pos = pos2(rect.min.x + 6.0, rect.min.y - galley.size().y / 2.0);
    let back = Rect::from_min_size(pos - vec2(3.0, 0.0), galley.size() + vec2(6.0, 0.0));
    painter.rect_filled(back, 0.0, ui.visuals().panel_fill);
    painter.galley(pos, galley, Color32::WHITE);
}

/// The Lua edit filter of a number option: `^%-%d` for integers and counts allowing zero,
/// `^%d.` for floats, `%D` otherwise.
pub fn number_filter(kind: OptionKind) -> crate::widgets::edit::Filter {
    use crate::widgets::edit::Filter;
    match kind {
        OptionKind::Integer | OptionKind::CountAllowZero => Filter::SignedDigits,
        OptionKind::Float => Filter::Decimal,
        _ => Filter::Digits,
    }
}
