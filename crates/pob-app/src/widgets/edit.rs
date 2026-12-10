//! `EditControl.lua`: a text box with the Lua edit's behaviour. Single-line boxes select their
//! text when focused by keyboard and on double-click; right-click pastes; Ctrl+click opens a
//! URL; text is grey unless focused and `^` colour codes render as colours; character filters
//! apply as typed. Number boxes (`%D`, `^%-%d`, `^%d.` filters) get "+"/"-" buttons, and
//! Up/Down and the wheel step them (`numberInc`); clearable boxes get an "x" button.

use std::sync::Arc;

use eframe::egui::{
    self, Align2, FontId, Galley, Id, Key, Margin, Rect, Response, Sense, StrokeKind, TextBuffer, TextEdit, TextStyle, Ui, ViewportCommand, WidgetText, vec2,
};
use pob_build::lua::lua_tonumber;
use pob_core::lua_fmt::num_to_string;

use super::input::{Prefs, swallow_scroll, take_key, wheel_steps};
use crate::format::{ColorCode, append_keeping_escapes, escape_color};

/// The Lua edit filters: the characters a box accepts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Filter {
    /// `%c` (or the default): anything but control characters.
    #[default]
    Text,
    /// `%D`: digits.
    Digits,
    /// `^%-%d`: digits and `-`.
    SignedDigits,
    /// `^%d.`: digits and `.`.
    Decimal,
}

impl Filter {
    /// Boxes with these filters are number boxes (`isNumeric`).
    pub fn is_numeric(self) -> bool {
        self != Filter::Text
    }

    pub fn accepts(self, c: char) -> bool {
        match self {
            Filter::Text => !c.is_control(),
            Filter::Digits => c.is_ascii_digit(),
            Filter::SignedDigits => c.is_ascii_digit() || c == '-',
            Filter::Decimal => c.is_ascii_digit() || c == '.',
        }
    }

    /// `text:gsub(filterPattern, "")`.
    pub fn apply(self, text: &str) -> String {
        text.chars().filter(|c| self.accepts(*c)).collect()
    }
}

/// `EditClass:OnKeyUp` for a number box: Up adds `numberInc` (1) to the value, Down subtracts
/// it, never below 0 for `%D` and `^%d.`. An empty or non-numeric box steps from its
/// placeholder, or becomes 1 (Up) or 0 (Down).
pub fn number_inc(text: &str, placeholder: Option<&str>, filter: Filter, up: bool) -> String {
    const INC: f64 = 1.0;
    let delta = if up { INC } else { -INC };
    match lua_tonumber(text) {
        Some(current) => {
            let mut value = current + delta;
            if !up && matches!(filter, Filter::Digits | Filter::Decimal) {
                value = value.max(0.0);
            }
            num_to_string(value)
        }
        None => match placeholder {
            Some(placeholder) => num_to_string(lua_tonumber(placeholder).unwrap_or(0.0) + delta),
            None => if up { "1" } else { "0" }.to_string(),
        },
    }
}

/// Whether `text` holds a URL (`[a-z]*://[^ >,;]*`), which Ctrl+click opens.
pub fn holds_url(text: &str) -> bool {
    text.find("://").is_some_and(|at| at + 3 <= text.len())
}

/// A text box builder, used instead of `egui::TextEdit` for every edit with a Lua
/// counterpart.
pub struct Edit<'a> {
    text: &'a mut String,
    id: Option<Id>,
    rows: Option<usize>,
    width: Option<f32>,
    hint: Option<WidgetText>,
    prompt: Option<String>,
    placeholder: Option<String>,
    filter: Filter,
    limit: Option<usize>,
    clearable: bool,
    rich: bool,
    font: Option<FontId>,
    margin: Option<egui::Vec2>,
}

impl<'a> Edit<'a> {
    pub fn singleline(text: &'a mut String) -> Self {
        Self {
            text,
            id: None,
            rows: None,
            width: None,
            hint: None,
            prompt: None,
            placeholder: None,
            filter: Filter::Text,
            limit: None,
            clearable: false,
            rich: true,
            font: None,
            margin: None,
        }
    }

    pub fn multiline(text: &'a mut String, rows: usize) -> Self {
        Self { rows: Some(rows), ..Self::singleline(text) }
    }

    /// A number box (`%D`, `^%-%d` or `^%d.`).
    pub fn number(text: &'a mut String, filter: Filter) -> Self {
        Self { filter, rich: false, ..Self::singleline(text) }
    }

    /// The box's exact id (for boxes whose state other code reads).
    pub fn id(mut self, id: Id) -> Self {
        self.id = Some(id);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn hint(mut self, hint: impl Into<WidgetText>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// `prompt`: a label drawn inside the box before the text ("Level:").
    pub fn prompt(mut self, prompt: impl Into<String>) -> Self {
        self.prompt = Some(prompt.into());
        self
    }

    /// `placeholder`: grey text while empty, and the base a number box steps from.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        let placeholder = placeholder.into();
        self.hint = Some(placeholder.clone().into());
        self.placeholder = Some(placeholder);
        self
    }

    /// `limit`: the maximum number of characters.
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// `clearable`: an "x" button while hovered with text.
    pub fn clearable(mut self) -> Self {
        self.clearable = true;
        self
    }

    pub fn font(mut self, font: FontId) -> Self {
        self.font = Some(font);
        self
    }

    /// The space around the text (egui's default is 4 by 2).
    pub fn margin(mut self, margin: egui::Vec2) -> Self {
        self.margin = Some(margin);
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let id = self.id.unwrap_or_else(|| ui.next_auto_id());
        let singleline = self.rows.is_none();
        let focused = ui.memory(|m| m.has_focus(id));
        if focused && !singleline {
            super::popup::note_multiline_focus(ui.ctx());
        }
        let numeric = self.filter.is_numeric() && singleline;
        let button = (ui.spacing().interact_size.y - 4.0).max(12.0);
        let reserved = if numeric {
            2.0 * button + 3.0
        } else if self.clearable {
            button + 2.0
        } else {
            0.0
        };
        let mut steps = 0;
        if self.filter.is_numeric() && focused {
            steps += take_key(ui, Key::ArrowUp) as i32;
            steps -= take_key(ui, Key::ArrowDown) as i32;
        }
        let text_color = if !ui.is_enabled() {
            escape_color(9)
        } else if focused {
            ColorCode::Normal.color()
        } else {
            escape_color(8)
        };
        let font = self.font.clone().unwrap_or_else(|| TextStyle::Body.resolve(ui.style()));
        let mut layouter = |ui: &Ui, buf: &dyn TextBuffer, wrap_width: f32| -> Arc<Galley> {
            let mut job = egui::text::LayoutJob::default();
            append_keeping_escapes(&mut job, buf.as_str(), &font, text_color, false);
            job.wrap.max_width = if singleline { f32::INFINITY } else { wrap_width };
            ui.fonts_mut(|f| f.layout_job(job))
        };
        let mut edit = match self.rows {
            Some(rows) => TextEdit::multiline(self.text).desired_rows(rows),
            None => TextEdit::singleline(self.text),
        };
        edit = edit.id(id).text_color(text_color).font(font.clone());
        let margin = self.margin.unwrap_or(vec2(4.0, 2.0));
        edit = edit.margin(Margin { left: margin.x as i8, right: (margin.x + reserved) as i8, top: margin.y as i8, bottom: margin.y as i8 });
        if let Some(width) = self.width {
            edit = edit.desired_width(width);
            // Grid cells offer last frame's column width, which would otherwise pin the box at its first, narrow size.
            if width.is_finite() {
                edit = edit.min_size(vec2(width, 0.0));
            }
        }
        if let Some(hint) = self.hint {
            edit = edit.hint_text(hint.text().to_string());
        }
        if let Some(prompt) = &self.prompt {
            edit = edit.prefix(format!("{prompt}:"));
        }
        if let Some(limit) = self.limit {
            edit = edit.char_limit(limit);
        }
        if self.rich {
            edit = edit.layouter(&mut layouter);
        }
        let page = if focused && !singleline { page_key(ui) } else { None };
        let output = edit.show(ui);
        if let Some((direction, extend)) = page {
            move_caret_by_page(ui.ctx(), id, &output, direction, extend);
        }
        let mut response = output.response.response;
        let text = self.text;

        if response.changed() && self.filter != Filter::Text {
            let filtered = self.filter.apply(text);
            if filtered != *text {
                *text = filtered;
            }
        }
        if singleline && (response.double_clicked() || (response.gained_focus() && !ui.input(|i| i.pointer.any_down() || i.pointer.any_released()))) {
            select_all(ui, id, text);
        }
        if response.secondary_clicked() && ui.is_enabled() {
            response.request_focus();
            ui.ctx().send_viewport_cmd(ViewportCommand::RequestPaste);
        }
        if response.clicked() && ui.input(|i| i.modifiers.command) && holds_url(text) {
            crate::links::open_url(text);
        }
        if self.filter.is_numeric() && singleline && response.hovered() && !Prefs::get(ui.ctx()).disable_scroll_control {
            let wheel = wheel_steps(ui);
            if wheel != 0 {
                swallow_scroll(ui);
                steps += wheel;
            }
        }
        let rect = response.rect;
        if numeric && ui.is_enabled() {
            let minus = Rect::from_center_size(egui::pos2(rect.right() - 2.0 - button / 2.0, rect.center().y), vec2(button, button));
            let plus = minus.translate(vec2(-button - 1.0, 0.0));
            if small_button(ui, id.with("inc"), plus, "+") {
                steps += 1;
            }
            if small_button(ui, id.with("dec"), minus, "-") {
                steps -= 1;
            }
        }
        if self.clearable && !text.is_empty() && ui.rect_contains_pointer(rect) {
            let clear = Rect::from_center_size(egui::pos2(rect.right() - 2.0 - button / 2.0, rect.center().y), vec2(button, button));
            if small_button(ui, id.with("clear"), clear, "x") {
                text.clear();
                response.mark_changed();
            }
        }
        for _ in 0..steps.unsigned_abs() {
            *text = number_inc(text, self.placeholder.as_deref(), self.filter, steps > 0);
        }
        if steps != 0 {
            if let Some(limit) = self.limit {
                *text = text.chars().take(limit).collect();
            }
            response.mark_changed();
        }
        response
    }
}

impl egui::Widget for Edit<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.show(ui)
    }
}

/// Selects the whole text of the box `id`.
/// PageUp (-1) or PageDown (1), and whether Shift extends the selection.
fn page_key(ui: &Ui) -> Option<(f32, bool)> {
    let shift = ui.input(|i| i.modifiers.shift);
    if take_key(ui, Key::PageUp) {
        return Some((-1.0, shift));
    }
    take_key(ui, Key::PageDown).then_some((1.0, shift))
}

/// `EditControl` PAGEUP / PAGEDOWN (`MoveCaretVertically`): the caret moves by the box's
/// height less one line's worth, keeping its column.
fn move_caret_by_page(ctx: &egui::Context, id: Id, output: &egui::text_edit::TextEditOutput, direction: f32, extend: bool) {
    let Some(range) = output.cursor_range else { return };
    let caret = output.galley.pos_from_cursor(range.primary);
    let distance = output.response.response.rect.height() - 18.0;
    let target = output.galley.cursor_from_pos(vec2(caret.min.x + 1.0, caret.center().y + direction * distance));
    let secondary = if extend { range.secondary } else { target };
    let mut state = output.state.clone();
    state.cursor.set_char_range(Some(egui::text::CCursorRange { primary: target, secondary, h_pos: None }));
    state.store(ctx, id);
    ctx.request_repaint();
}

pub fn select_all(ui: &Ui, id: Id, text: &str) {
    let Some(mut state) = TextEdit::load_state(ui.ctx(), id) else { return };
    let range = egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(text.chars().count()));
    state.cursor.set_char_range(Some(range));
    TextEdit::store_state(ui.ctx(), id, state);
}

/// A Lua `ButtonControl` drawn over the box's right end.
fn small_button(ui: &mut Ui, id: Id, rect: Rect, label: &str) -> bool {
    let response = ui.interact(rect, id, Sense::click());
    let visuals = ui.style().interact(&response);
    let painter = ui.painter();
    painter.rect(rect, 2.0, visuals.weak_bg_fill, visuals.bg_stroke, StrokeKind::Inside);
    painter.text(rect.center(), Align2::CENTER_CENTER, label, FontId::proportional(rect.height() - 2.0), visuals.text_color());
    response.clicked()
}

/// Ctrl+Z / Ctrl+Y for a text box from anywhere in its tab (`UndoHandler` routed by the
/// tab): steps the box's own undo history while no other text box is focused. Returns
/// whether the text changed.
pub fn undo_redo_unfocused(ui: &Ui, id: Id, text: &mut String) -> bool {
    if ui.ctx().text_edit_focused() {
        return false;
    }
    let (undo, redo) = ui.input_mut(|i| (i.consume_key(egui::Modifiers::COMMAND, Key::Z), i.consume_key(egui::Modifiers::COMMAND, Key::Y)));
    if !undo && !redo {
        return false;
    }
    let Some(mut state) = TextEdit::load_state(ui.ctx(), id) else { return false };
    let mut undoer = state.undoer();
    let len = text.chars().count();
    let cursor = state.cursor.char_range().unwrap_or(egui::text::CCursorRange::one(egui::text::CCursor::new(len)));
    let current = (cursor, text.clone());
    let restored = if undo { undoer.undo(&current).cloned() } else { undoer.redo(&current).cloned() };
    let Some((cursor, restored)) = restored else { return false };
    *text = restored;
    state.cursor.set_char_range(Some(cursor));
    state.set_undoer(undoer);
    TextEdit::store_state(ui.ctx(), id, state);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_by_one() {
        assert_eq!(number_inc("5", None, Filter::Digits, true), "6");
        assert_eq!(number_inc("5", None, Filter::Digits, false), "4");
        assert_eq!(number_inc("-3", None, Filter::SignedDigits, true), "-2");
        assert_eq!(number_inc("2.5", None, Filter::Decimal, true), "3.5");
    }

    #[test]
    fn unsigned_filters_stop_at_zero() {
        assert_eq!(number_inc("0", None, Filter::Digits, false), "0");
        assert_eq!(number_inc("0.5", None, Filter::Decimal, false), "0");
        assert_eq!(number_inc("0", None, Filter::SignedDigits, false), "-1");
    }

    #[test]
    fn empty_boxes_step_from_the_placeholder() {
        assert_eq!(number_inc("", Some("20"), Filter::Digits, true), "21");
        assert_eq!(number_inc("", Some("20"), Filter::Digits, false), "19");
        // The placeholder base isn't clamped.
        assert_eq!(number_inc("", Some("0"), Filter::Digits, false), "-1");
        assert_eq!(number_inc("", Some("abc"), Filter::Digits, true), "1");
        assert_eq!(number_inc("", None, Filter::Digits, true), "1");
        assert_eq!(number_inc("", None, Filter::Digits, false), "0");
        assert_eq!(number_inc("-", None, Filter::SignedDigits, false), "0");
    }

    #[test]
    fn filters_keep_their_characters() {
        assert_eq!(Filter::Digits.apply("a1-2.3"), "123");
        assert_eq!(Filter::SignedDigits.apply("a1-2.3"), "1-23");
        assert_eq!(Filter::Decimal.apply("a1-2.3"), "12.3");
        assert_eq!(Filter::Text.apply("a\tb\nc"), "abc");
    }

    #[test]
    fn urls_are_recognised() {
        assert!(holds_url("https://pobb.in/abc"));
        assert!(holds_url("see http://x"));
        assert!(!holds_url("pobb.in/abc"));
    }
}
