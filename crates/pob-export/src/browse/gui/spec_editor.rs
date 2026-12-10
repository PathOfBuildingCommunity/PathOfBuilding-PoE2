//! The spec column editor ("Edit >>"): `SpecColListControl` (select, drag to reorder,
//! Delete to remove) and the fields `main:UpdateCol` fills (name, type, list, refTo,
//! width, enumBase, and the "x" delete button).

use eframe::egui::{self, Color32, Key, Sense, Stroke, Ui};

use super::wheel_notches;
use crate::browse::model::Browser;
use crate::dat::spec::DataType;
use crate::dat::spec_doc::SpecCol;

/// The edit boxes' text. Each box keeps what was typed (the model may clamp it, as the
/// width does); the boxes reload only when another column is selected or changed elsewhere.
#[derive(Default)]
pub struct ColEdit {
    synced: Option<(usize, usize, SpecCol)>,
    name: String,
    ref_to: String,
    width: String,
    enum_base: String,
    /// Index being dragged in the column list.
    drag_from: Option<usize>,
    /// The column list was clicked last, so Delete removes its selection.
    list_focus: bool,
}

impl ColEdit {
    fn sync(&mut self, browser: &Browser) {
        let current = current(browser);
        if current == self.synced {
            return;
        }
        if let Some((_, _, col)) = &current {
            self.name = col.name.clone();
            self.ref_to = col.ref_to().to_string();
            self.width = pob_core::lua_fmt::num_to_string(col.width);
            self.enum_base = pob_core::lua_fmt::num_to_string(col.enum_base.unwrap_or(0.0));
        }
        self.synced = current;
    }

    fn mark_synced(&mut self, browser: &Browser) {
        self.synced = current(browser);
    }
}

fn current(browser: &Browser) -> Option<(usize, usize, SpecCol)> {
    let view = browser.view.as_ref()?;
    Some((view.table, view.sel_col?, browser.selected_col()?.clone()))
}

pub fn show(ui: &mut Ui, browser: &mut Browser, edit: &mut ColEdit) {
    edit.sync(browser);
    ui.horizontal_top(|ui| {
        column_list(ui, browser, edit);
        ui.add_space(10.0);
        if browser.selected_col().is_some() {
            ui.vertical(|ui| fields(ui, browser, edit));
        }
    });
    edit.sync(browser);
}

/// `SpecColListControl`.
fn column_list(ui: &mut Ui, browser: &mut Browser, edit: &mut ColEdit) {
    let names: Vec<String> = browser.spec_cols().iter().map(|c| if c.name.is_empty() { "???".to_string() } else { c.name.clone() }).collect();
    let selected = browser.view.as_ref().and_then(|v| v.sel_col);
    let mut rects = Vec::with_capacity(names.len());
    let frame = egui::Frame::group(ui.style()).inner_margin(2.0);
    let list_rect = frame
        .show(ui, |ui| {
        ui.set_width(200.0);
        egui::ScrollArea::vertical().id_salt("spec_cols").max_height(200.0).min_scrolled_height(200.0).auto_shrink([false, false]).show(ui, |ui| {
            ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for (i, name) in names.iter().enumerate() {
                    let resp = ui.add(egui::Button::selectable(Some(i) == selected, name.as_str()).sense(Sense::click_and_drag()));
                    if resp.clicked() || resp.drag_started() {
                        browser.select_col(Some(i));
                        edit.list_focus = true;
                    }
                    if resp.drag_started() {
                        edit.drag_from = Some(i);
                    }
                    rects.push(resp.rect);
                }
            });
        });
        })
        .response
        .rect;
    drag_reorder(ui, browser, edit, &rects);
    let pressed_elsewhere = ui.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !list_rect.contains(p)));
    if pressed_elsewhere || ui.ctx().memory(|m| m.focused().is_some()) {
        edit.list_focus = false;
    }
    if edit.list_focus && ui.input(|i| i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace)) {
        browser.delete_col();
    }
}

/// The drop position under the pointer while dragging; the move happens on release.
fn drag_reorder(ui: &Ui, browser: &mut Browser, edit: &mut ColEdit, rects: &[egui::Rect]) {
    let Some(from) = edit.drag_from else { return };
    let Some(pointer) = ui.input(|i| i.pointer.interact_pos()) else { return };
    let to = rects.iter().position(|r| pointer.y < r.center().y).unwrap_or(rects.len());
    if let Some(line_y) = rects.get(to).map(|r| r.top()).or(rects.last().map(|r| r.bottom())) {
        let x = rects.first().map_or(0.0..=0.0, |r| r.left()..=r.right());
        ui.painter().hline(x, line_y, Stroke::new(2.0, Color32::LIGHT_BLUE));
    }
    if ui.input(|i| i.pointer.any_released()) {
        edit.drag_from = None;
        let to = if to > from { to - 1 } else { to };
        if to != from {
            browser.move_col(from, to);
        }
    }
}

/// `colName`, `colType`, `colIsList`, `colRefTo`, `colWidth`, `enumBase` and `colDelete`.
fn fields(ui: &mut Ui, browser: &mut Browser, edit: &mut ColEdit) {
    let Some(col) = browser.selected_col().cloned() else { return };
    egui::Grid::new("spec_col_fields").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
        ui.label("Name");
        ui.horizontal(|ui| {
            let resp = ui.add(egui::TextEdit::singleline(&mut edit.name).desired_width(150.0)).on_hover_text("Field name in the dat file");
            if resp.changed() {
                browser.set_col_name(&edit.name);
                edit.mark_synced(browser);
            }
            if ui.button("x").on_hover_text("Delete this column").clicked() {
                browser.delete_col();
            }
        });
        ui.end_row();
        ui.label("Type");
        let mut ty = col.ty;
        egui::ComboBox::from_id_salt("spec_col_type").width(90.0).selected_text(ty.name()).show_ui(ui, |ui| {
            for t in DataType::ALL {
                ui.selectable_value(&mut ty, t, t.name());
            }
        });
        if ty != col.ty {
            browser.set_col_type(ty);
            edit.mark_synced(browser);
        }
        ui.end_row();
        ui.label("List");
        let mut list = col.list;
        if ui.checkbox(&mut list, "").changed() {
            browser.set_col_list(list);
            edit.mark_synced(browser);
        }
        ui.end_row();
        ui.label("refTo");
        let is_ref = browser.selected_col().is_some_and(|c| c.ty.is_ref());
        let resp = ui.add_enabled(is_ref, egui::TextEdit::singleline(&mut edit.ref_to).desired_width(150.0)).on_hover_text("Reference to another dat file");
        if resp.changed() {
            browser.set_col_ref_to(&edit.ref_to);
            edit.mark_synced(browser);
        }
        ui.end_row();
        ui.label("Width");
        if numeric_field(ui, &mut edit.width, 10, "Column width in the grid") {
            browser.set_col_width(&edit.width);
            edit.mark_synced(browser);
        }
        ui.end_row();
        ui.label("enumBase");
        if numeric_field(ui, &mut edit.enum_base, 1, "Base value for enum types") {
            browser.set_col_enum_base(&edit.enum_base);
            edit.mark_synced(browser);
        }
        ui.end_row();
    });
}

/// An `EditControl` with the `%D` filter: digits only, with "+" / "-" buttons, Up / Down
/// while focused and the wheel while hovered stepping by `step` (never below 0). True when
/// the text changed.
fn numeric_field(ui: &mut Ui, text: &mut String, step: u64, tooltip: &str) -> bool {
    let mut delta = 0i64;
    let changed = ui
        .horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let resp = ui.add(egui::TextEdit::singleline(text).desired_width(100.0)).on_hover_text(tooltip);
            if ui.small_button("+").clicked() {
                delta += 1;
            }
            if ui.small_button("-").clicked() {
                delta -= 1;
            }
            if resp.has_focus() {
                delta += ui.input(|i| i.key_pressed(Key::ArrowUp) as i64 - i.key_pressed(Key::ArrowDown) as i64);
            }
            if resp.hovered() {
                delta += wheel_notches(ui);
            }
            resp.changed()
        })
        .inner;
    if delta != 0 {
        let next = match text.parse::<u64>() {
            Ok(cur) => cur.saturating_add_signed(delta * step as i64),
            Err(_) if delta > 0 => 1,
            Err(_) => 0,
        };
        *text = next.to_string();
        return true;
    }
    if !changed {
        return false;
    }
    text.retain(|c| c.is_ascii_digit());
    true
}
