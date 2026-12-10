//! `DropDownControl.lua`: a dropdown with type-to-search while open (`SearchHost`), match
//! highlights and "<No matches>", the selection scrolled into view on open, and the wheel or
//! Up/Down stepping the selection of a hovered closed dropdown.

use eframe::egui::{
    self, AsIdSalt, Color32, IdSalt, Event, FontId, Id, Key, Order, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, TextStyle, Ui, UiKind, pos2, vec2,
};

use super::input::{Prefs, swallow_scroll, typing, wheel_steps};
use super::search::SearchState;
use crate::format::{colored_job, plain_text};

/// `m_min(#self.list, 20)`: rows shown before the list scrolls.
const MAX_ROWS: usize = 20;
const HIGHLIGHT: Color32 = Color32::from_rgba_premultiplied(51, 51, 0, 51);
const NO_MATCHES: &str = "<No matches>";
const FRAME_MARGIN: f32 = 2.0;
const DEFAULT_MAX_DROPPED_WIDTH: f32 = 300.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum DroppedWidth {
    /// `maxDroppedWidth = m_max(width, 300)`.
    Default,
    Max(f32),
}

/// A dropdown entry: a label with `^` colour codes, as a Lua list value (a string or a
/// `{ label, detail, strikethrough, searchFilter }` table).
pub trait DropEntry {
    fn label(&self) -> &str;
    /// Text drawn right-aligned in the row.
    fn detail(&self) -> Option<&str> {
        None
    }
    fn strikethrough(&self) -> bool {
        false
    }
    /// `searchFilter`: the text searched instead of the label.
    fn search_text(&self) -> &str {
        self.label()
    }
}

impl DropEntry for String {
    fn label(&self) -> &str {
        self
    }
}

impl DropEntry for &str {
    fn label(&self) -> &str {
        self
    }
}

impl DropEntry for &String {
    fn label(&self) -> &str {
        self
    }
}

/// A table entry with a detail, strikethrough or a separate search text.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub label: String,
    pub detail: Option<String>,
    pub strikethrough: bool,
    pub search: Option<String>,
}

impl Entry {
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), ..Self::default() }
    }
}

impl DropEntry for Entry {
    fn label(&self) -> &str {
        &self.label
    }
    fn detail(&self) -> Option<&str> {
        self.detail.as_deref()
    }
    fn strikethrough(&self) -> bool {
        self.strikethrough
    }
    fn search_text(&self) -> &str {
        self.search.as_deref().unwrap_or(&self.label)
    }
}

/// What a dropdown did this frame.
pub struct DropdownOutput {
    /// The closed box.
    pub response: Response,
    /// The entry picked by a click, Up/Down or the wheel.
    pub chosen: Option<usize>,
    /// Where the open list is drawn (`dropped`, and `dropUp` when above the box); `None`
    /// while closed.
    pub list_rect: Option<Rect>,
}

#[derive(Clone, Default)]
struct DropState {
    open: bool,
    search: SearchState,
    /// The row to scroll into view on the next frame the list is drawn.
    scroll_to: Option<usize>,
    /// The search changed, so the list starts again from the top.
    scroll_reset: bool,
    scroll_offset: f32,
    list_rect: Option<Rect>,
}

pub struct Dropdown {
    id: IdSalt,
    width: Option<f32>,
    /// `enableDroppedWidth` with its `maxDroppedWidth`; unset, the list is as wide as the box.
    dropped: Option<DroppedWidth>,
    selected_text: Option<String>,
    ignore_order: bool,
    drop_target: bool,
    open_now: bool,
}

impl Dropdown {
    pub fn new(id_salt: impl AsIdSalt) -> Self {
        Self { id: IdSalt::new(id_salt), width: None, dropped: None, selected_text: None, ignore_order: false, drop_target: false, open_now: false }
    }

    /// `enableDroppedWidth`: the dropped list widens to its widest entry, up to the default
    /// `maxDroppedWidth` (300, or the box width when wider).
    pub fn fit_entries(mut self) -> Self {
        self.dropped = Some(DroppedWidth::Default);
        self
    }

    /// `enableDroppedWidth` with `maxDroppedWidth = max`.
    pub fn fit_entries_up_to(mut self, max: f32) -> Self {
        self.dropped = Some(DroppedWidth::Max(max));
        self
    }


    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Text shown in the box instead of the selected entry's label.
    pub fn selected_text(mut self, text: impl Into<String>) -> Self {
        self.selected_text = Some(text.into());
        self
    }

    /// `ignoreSearchOrder`: search words may match in any order.
    pub fn ignore_search_order(mut self) -> Self {
        self.ignore_order = true;
        self
    }

    /// `otherDragSource`: tints the box green while a dragged value can be dropped on it.
    pub fn drop_target(mut self, highlight: bool) -> Self {
        self.drop_target = highlight;
        self
    }

    /// Drops the list open this frame, as `SelectControl(control, dropped)` does.
    pub fn open_now(mut self, open: bool) -> Self {
        self.open_now = open;
        self
    }

    pub fn show<E: DropEntry>(self, ui: &mut Ui, selected: Option<usize>, entries: &[E]) -> DropdownOutput {
        self.show_with(ui, selected, entries, |_, _| {})
    }

    /// Shows the dropdown over `index` and writes the chosen entry back; the box response
    /// is marked changed when it changed.
    pub fn show_index<E: DropEntry>(self, ui: &mut Ui, index: &mut usize, entries: &[E]) -> Response {
        let output = self.show(ui, Some(*index), entries);
        if let Some(chosen) = output.chosen {
            *index = chosen;
        }
        output.response
    }

    /// Like [`Self::show`]; `row_hover` is called with the hovered row of the open list
    /// (`DrawTooltip(..., "HOVER", index)`).
    pub fn show_with<E: DropEntry>(self, ui: &mut Ui, selected: Option<usize>, entries: &[E], mut row_hover: impl FnMut(&Response, usize)) -> DropdownOutput {
        let id = ui.make_persistent_id(self.id);
        let mut state: DropState = ui.data(|d| d.get_temp(id)).unwrap_or_default();
        let height = ui.spacing().interact_size.y;
        let width = self.width.unwrap_or(ui.spacing().combo_width);
        let (rect, mut response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
        let response_id = response.id;
        let mut chosen = None;

        let was_open = state.open;
        let toggle = response.clicked() || (self.open_now && !state.open);
        if toggle {
            state.open = !state.open;
            state.search.reset();
            if state.open {
                response.request_focus();
                state.scroll_to = selected;
            }
        }
        let searchable: Vec<String> = if state.open { entries.iter().map(|e| plain_text(e.search_text())).collect() } else { Vec::new() };
        if state.open {
            super::popup::note_dropdown_open(ui.ctx());
            if !toggle && clicked_outside(ui, rect, state.list_rect) {
                state.open = false;
            } else {
                ui.memory_mut(|m| m.set_focus_lock_filter(response_id, egui::EventFilter { vertical_arrows: true, horizontal_arrows: true, escape: true, tab: false }));
                chosen = open_keys(ui, &mut state, &searchable, selected, entries.len(), self.ignore_order);
            }
        } else if response.hovered() && ui.is_enabled() {
            chosen = closed_keys(ui, response_id, &state.search, selected, entries.len());
        }
        if !state.open {
            state.search.reset();
            state.list_rect = None;
        }

        paint_box(ui, rect, &response, &state, self.selected_text.as_deref(), chosen.or(selected).and_then(|i| entries.get(i)), self.drop_target);

        if state.open {
            if let Some(index) = draw_list(ui, id, rect, self.dropped, &mut state, chosen.or(selected), entries, &mut row_hover) {
                chosen = Some(index);
                state.open = false;
                state.search.reset();
            }
        }
        if chosen.is_some_and(|c| Some(c) != selected) {
            response.mark_changed();
        }
        // A closed dropdown gives up the keyboard, as Lua's releases `selControl`.
        if was_open && !state.open && response.has_focus() {
            response.surrender_focus();
        }
        let list_rect = state.list_rect.filter(|_| state.open);
        ui.data_mut(|d| d.insert_temp(id, state));
        DropdownOutput { response, chosen, list_rect }
    }
}

/// `SetSel(ListIndexToDropIndex(selIndex, 0) + delta)`: steps through the shown rows,
/// clamped to the first and last; `None` when nothing changes.
pub fn step_selection(search: &SearchState, len: usize, selected: Option<usize>, delta: i32) -> Option<usize> {
    let count = search.row_count(len) as i64;
    if count == 0 {
        return None;
    }
    let current = selected.and_then(|s| search.index_to_row(s, len)).map_or(0, |row| row as i64 + 1);
    let row = (current + i64::from(delta)).clamp(1, count);
    let index = search.row_to_index((row - 1) as usize, len)?;
    (Some(index) != selected).then_some(index)
}

fn clicked_outside(ui: &Ui, rect: Rect, list: Option<Rect>) -> bool {
    ui.input(|i| {
        i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !rect.contains(p) && !list.is_some_and(|l| l.contains(p)))
    })
}

/// Keys of an open dropdown: typing searches, Backspace shortens the term, Escape clears it
/// or closes, Up/Down change the selection. They are consumed so the controls behind (a
/// focused text box, the popup's Enter/Escape) don't also see them.
fn open_keys(ui: &mut Ui, state: &mut DropState, searchable: &[String], selected: Option<usize>, len: usize, ignore_order: bool) -> Option<usize> {
    let mut chosen = None;
    let mut search_changed = false;
    let mut close = false;
    let mut delta = 0;
    ui.input_mut(|i| {
        i.events.retain(|event| match event {
            Event::Text(text) => {
                for c in text.chars() {
                    search_changed |= state.search.on_char(c);
                }
                false
            }
            Event::Key { key, pressed: true, modifiers, .. } if !modifiers.command && !modifiers.alt => match key {
                Key::Backspace => {
                    search_changed |= state.search.backspace();
                    false
                }
                Key::Escape => {
                    if state.search.is_active() {
                        state.search.reset();
                    } else {
                        close = true;
                    }
                    false
                }
                Key::ArrowDown => {
                    delta += 1;
                    false
                }
                Key::ArrowUp => {
                    delta -= 1;
                    false
                }
                Key::Enter => false,
                _ => true,
            },
            _ => true,
        });
    });
    if search_changed {
        state.search.update(searchable, ignore_order);
        state.scroll_reset = true;
    }
    if delta != 0
        && let Some(index) = step_selection(&state.search, len, selected, delta)
    {
        chosen = Some(index);
        state.scroll_to = Some(index);
    }
    if close {
        state.open = false;
    }
    chosen
}

/// A hovered closed dropdown takes wheel notches (unless the option disables it) and
/// Up/Down when no other control has focus.
fn closed_keys(ui: &mut Ui, id: Id, search: &SearchState, selected: Option<usize>, len: usize) -> Option<usize> {
    let mut delta = 0;
    if !Prefs::get(ui.ctx()).disable_scroll_control {
        delta -= wheel_steps(ui);
        swallow_scroll(ui);
    }
    if !typing(ui.ctx()) && ui.memory(|m| m.focused().is_none_or(|f| f == id)) {
        delta += ui.input_mut(|i| i.count_and_consume_key(egui::Modifiers::NONE, Key::ArrowDown)) as i32;
        delta -= ui.input_mut(|i| i.count_and_consume_key(egui::Modifiers::NONE, Key::ArrowUp)) as i32;
    }
    if delta == 0 {
        return None;
    }
    step_selection(search, len, selected, delta)
}

fn paint_box<E: DropEntry>(ui: &Ui, rect: Rect, response: &Response, state: &DropState, selected_text: Option<&str>, entry: Option<&E>, drop_target: bool) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    let visuals = if state.open { ui.visuals().widgets.open } else { *ui.style().interact(response) };
    let painter = ui.painter();
    painter.rect(rect.expand(visuals.expansion), visuals.corner_radius, visuals.weak_bg_fill, visuals.bg_stroke, StrokeKind::Inside);
    if drop_target {
        painter.rect_filled(rect, visuals.corner_radius, Color32::from_rgba_unmultiplied(0, 255, 0, 64));
    }
    let font = TextStyle::Button.resolve(ui.style());
    let text_color = if ui.is_enabled() { visuals.text_color() } else { ui.visuals().weak_text_color() };
    let arrow_size = rect.height() * 0.5;
    let text_rect = Rect::from_min_max(rect.min + vec2(ui.spacing().button_padding.x, 0.0), pos2(rect.right() - arrow_size - 6.0, rect.bottom()));
    let job = if state.search.is_active() {
        let term_color = if state.search.match_count > 0 { "^xFFFFFF" } else { "^xFF0000" };
        colored_job(&format!("^7Search: {term_color}{}", state.search.term), font.clone(), text_color)
    } else {
        colored_job(selected_text.or(entry.map(DropEntry::label)).unwrap_or(""), font.clone(), text_color)
    };
    let clipped = painter.with_clip_rect(text_rect.intersect(painter.clip_rect()));
    let galley = clipped.layout_job(job);
    let text_pos = pos2(text_rect.left(), rect.center().y - galley.size().y / 2.0);
    let text_width = galley.size().x;
    clipped.galley(text_pos, galley, text_color);
    if !state.search.is_active()
        && let Some(entry) = entry.filter(|_| selected_text.is_none())
    {
        if entry.strikethrough() {
            clipped.hline(text_rect.left()..=text_rect.left() + text_width, rect.center().y, Stroke::new(1.0, Color32::from_gray(153)));
        }
        if let Some(detail) = entry.detail() {
            paint_detail(&clipped, pos2(text_rect.right(), rect.center().y), detail, font, text_color);
        }
    }
    let center = pos2(rect.right() - arrow_size / 2.0 - 4.0, rect.center().y);
    let half = arrow_size / 2.0;
    painter.add(Shape::convex_polygon(vec![center + vec2(-half, -half / 2.0), center + vec2(half, -half / 2.0), center + vec2(0.0, half / 2.0)], text_color, Stroke::NONE));
}

/// The dropped list below (or above, when there is more room there) the box. Returns the
/// clicked entry.
#[allow(clippy::too_many_arguments)]
fn draw_list<E: DropEntry>(
    ui: &Ui,
    id: Id,
    rect: Rect,
    dropped: Option<DroppedWidth>,
    state: &mut DropState,
    selected: Option<usize>,
    entries: &[E],
    row_hover: &mut impl FnMut(&Response, usize),
) -> Option<usize> {
    let font = TextStyle::Button.resolve(ui.style());
    let row_height = (rect.height() - 2.0).max(font.size + 4.0);
    let rows = state.search.row_count(entries.len());
    let screen = ui.ctx().content_rect();
    let frame_margin = 8.0;
    let wanted = row_height * rows.clamp(1, MAX_ROWS) as f32;
    let below = screen.bottom() - rect.bottom() - frame_margin;
    let above = rect.top() - screen.top() - frame_margin;
    let drop_up = wanted > below && above > below;
    let list_height = wanted.min(if drop_up { above } else { below }).max(row_height);
    let scroll_width = if rows > MAX_ROWS { ui.spacing().scroll.allocated_width() } else { 0.0 };
    let width = list_width(ui, rect.width(), dropped, entries, &font, scroll_width) - FRAME_MARGIN * 2.0;
    let pos = if drop_up { Pos2::new(rect.left(), rect.top() - list_height - frame_margin) } else { rect.left_bottom() };

    let mut scroll = egui::ScrollArea::vertical().id_salt(id.with("rows")).max_height(list_height).auto_shrink([false, true]);
    if let Some(row) = state.scroll_to.take().and_then(|index| state.search.index_to_row(index, entries.len())) {
        scroll = scroll.vertical_scroll_offset(scroll_into_view(state.scroll_offset, row, row_height, list_height, rows));
    } else if std::mem::take(&mut state.scroll_reset) {
        scroll = scroll.vertical_scroll_offset(0.0);
    }
    let mut clicked = None;
    let area = egui::Area::new(id.with("drop")).kind(UiKind::Popup).order(Order::Foreground).fixed_pos(pos).show(ui.ctx(), |ui| {
        egui::Frame::popup(ui.style()).inner_margin(FRAME_MARGIN).show(ui, |ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing.y = 0.0;
            let output = scroll.show_rows(ui, row_height, rows.max(1), |ui, range| {
                if state.search.is_active() && state.search.match_count == 0 {
                    ui.label(colored_job(NO_MATCHES, font.clone(), Color32::WHITE));
                    return;
                }
                for row in range {
                    let Some(index) = state.search.row_to_index(row, entries.len()) else { continue };
                    let response = draw_row(ui, &entries[index], state.search.infos.get(index).filter(|_| state.search.is_active()), Some(index) == selected, row_height, &font);
                    if response.hovered() {
                        row_hover(&response, index);
                    }
                    if response.clicked() {
                        clicked = Some(index);
                    }
                }
            });
            state.scroll_offset = output.state.clamped_offset().y;
        });
    });
    state.list_rect = Some(area.response.rect);
    clicked
}

/// `ScrollBarControl:ScrollIntoView((row - 1) * h, 3 * h)`: the rows around `row` shown
/// with as little scrolling as possible.
fn scroll_into_view(offset: f32, row: usize, row_height: f32, view: f32, rows: usize) -> f32 {
    let min = (row as f32 - 1.0) * row_height;
    let size = 3.0 * row_height;
    let max_offset = (rows as f32 * row_height - view).max(0.0);
    let offset = if offset > min {
        min
    } else if offset + view < min + size {
        min + size - view
    } else {
        offset
    };
    offset.clamp(0.0, max_offset)
}

/// `CheckDroppedWidth`: the list's outer width.
fn list_width<E: DropEntry>(ui: &Ui, box_width: f32, dropped: Option<DroppedWidth>, entries: &[E], font: &FontId, scroll_width: f32) -> f32 {
    let Some(dropped) = dropped else { return box_width };
    let painter = ui.painter();
    let width_of = |text: &str| painter.layout_no_wrap(plain_text(text), font.clone(), Color32::WHITE).size().x;
    let entry_widths = entries.iter().map(|e| (width_of(e.label()), e.detail().map(width_of)));
    fitted_width(box_width, dropped, entry_widths, scroll_width)
}

/// `dWidth`, the box width or the widest label (with its detail and 26 between them) plus
/// 10, then the scroll bar, capped at `maxDroppedWidth`.
fn fitted_width(box_width: f32, dropped: DroppedWidth, entry_widths: impl Iterator<Item = (f32, Option<f32>)>, scroll_width: f32) -> f32 {
    let max = match dropped {
        DroppedWidth::Default => box_width.max(DEFAULT_MAX_DROPPED_WIDTH),
        DroppedWidth::Max(max) => max,
    };
    let widest = entry_widths.map(|(label, detail)| label + detail.map_or(0.0, |d| d + 26.0) + 10.0).fold(box_width, f32::max);
    (widest + scroll_width).min(max)
}

fn draw_row<E: DropEntry>(ui: &mut Ui, entry: &E, info: Option<&super::search::MatchInfo>, selected: bool, height: f32, font: &FontId) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let painter = ui.painter();
    if response.hovered() {
        painter.rect_filled(rect, 0.0, Color32::from_gray(84));
    }
    let color = if response.hovered() || selected { Color32::WHITE } else { Color32::from_gray(168) };
    let text_pos = pos2(rect.left() + 2.0, rect.center().y);
    let galley = painter.layout_job(colored_job(entry.label(), font.clone(), color));
    let text_width = galley.size().x;
    painter.galley(text_pos - vec2(0.0, galley.size().y / 2.0), galley, color);
    if entry.strikethrough() {
        painter.hline(text_pos.x..=text_pos.x + text_width, rect.center().y, Stroke::new(1.0, Color32::from_gray(153)));
    }
    if let Some(detail) = entry.detail() {
        paint_detail(painter, pos2(rect.right() - 4.0, rect.center().y), detail, font.clone(), color);
    }
    if let Some(info) = info.filter(|i| i.matches) {
        let plain = plain_text(entry.label());
        let width_of = |s: &str| painter.layout_no_wrap(s.to_string(), font.clone(), color).size().x;
        for range in &info.ranges {
            let (Some(before), Some(matched)) = (plain.get(..range.start), plain.get(range.clone())) else { continue };
            let x = text_pos.x + width_of(before);
            let highlight = Rect::from_min_size(pos2(x, rect.top()), vec2(width_of(matched), rect.height()));
            painter.rect_filled(highlight, 0.0, HIGHLIGHT);
        }
    }
    response
}

/// The `^`-coded detail right-aligned at `right_center`.
fn paint_detail(painter: &egui::Painter, right_center: Pos2, detail: &str, font: FontId, color: Color32) {
    let galley = painter.layout_job(colored_job(detail, font, color));
    let pos = right_center - vec2(galley.size().x, galley.size().y / 2.0);
    painter.galley(pos, galley, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn searched(term: &str, entries: &[&str]) -> SearchState {
        let mut search = SearchState { term: term.into(), ..SearchState::default() };
        search.update(entries, false);
        search
    }

    #[test]
    fn steps_clamp_to_the_ends() {
        let search = SearchState::default();
        assert_eq!(step_selection(&search, 3, Some(0), 1), Some(1));
        assert_eq!(step_selection(&search, 3, Some(2), 1), None);
        assert_eq!(step_selection(&search, 3, Some(0), -1), None);
        assert_eq!(step_selection(&search, 3, None, 1), Some(0));
        assert_eq!(step_selection(&search, 3, None, -1), Some(0));
        assert_eq!(step_selection(&search, 0, None, 1), None);
    }

    #[test]
    fn steps_walk_only_matching_entries() {
        let entries = ["Fireball", "Ice Nova", "Fire Wall", "Frost Bomb", "Firestorm"];
        let search = searched("fire", &entries);
        assert_eq!(step_selection(&search, 5, Some(0), 1), Some(2));
        assert_eq!(step_selection(&search, 5, Some(2), 1), Some(4));
        // A filtered-out selection starts from before the first shown row.
        assert_eq!(step_selection(&search, 5, Some(1), 1), Some(0));
        assert_eq!(step_selection(&search, 5, Some(1), -1), Some(0));
        let none = searched("zzz", &entries);
        assert_eq!(step_selection(&none, 5, Some(0), 1), None);
    }

    #[test]
    fn scrolling_keeps_the_neighbours_in_view() {
        // 30 rows of 10, 100 tall.
        assert_eq!(scroll_into_view(0.0, 0, 10.0, 100.0, 30), 0.0);
        assert_eq!(scroll_into_view(0.0, 15, 10.0, 100.0, 30), 70.0);
        assert_eq!(scroll_into_view(200.0, 5, 10.0, 100.0, 30), 40.0);
        assert_eq!(scroll_into_view(0.0, 29, 10.0, 100.0, 30), 200.0);
    }

    /// `spec/System/TestTradeQuery_spec.lua` "result dropdown sizing > reserves space between
    /// labels and score details".
    #[test]
    fn reserves_space_between_labels_and_score_details() {
        let entry = Entry { detail: Some("+123.4%".into()), ..Entry::new("A result item label") };
        let font = FontId::proportional(16.0);
        let ctx = egui::Context::default();
        let mut widths = (0.0, 0.0);
        ctx.run_ui(egui::RawInput::default(), |ui| {
            let text = |t: &str| ui.painter().layout_no_wrap(t.to_string(), font.clone(), Color32::WHITE).size().x;
            let dropped = list_width(ui, 100.0, Some(DroppedWidth::Max(1000.0)), std::slice::from_ref(&entry), &font, 0.0);
            widths = (dropped, text(&entry.label) + text("+123.4%"));
        })
        .drop_without_applying_deltas();
        let (dropped, text_width) = widths;
        assert!(dropped >= text_width + 36.0, "{dropped} < {text_width} + 36");
    }

    /// `CheckDroppedWidth`: as wide as the widest entry plus 10, never narrower than the
    /// box, a detail adding 26, the scroll bar on top, capped at `maxDroppedWidth`.
    #[test]
    fn dropped_width_fits_the_widest_entry_up_to_the_maximum() {
        fn widths(list: &[(f32, Option<f32>)]) -> impl Iterator<Item = (f32, Option<f32>)> + '_ {
            list.iter().copied()
        }
        assert_eq!(fitted_width(150.0, DroppedWidth::Default, widths(&[(50.0, None)]), 0.0), 150.0);
        assert_eq!(fitted_width(150.0, DroppedWidth::Default, widths(&[(50.0, None), (200.0, None)]), 0.0), 210.0);
        assert_eq!(fitted_width(150.0, DroppedWidth::Default, widths(&[(200.0, Some(30.0))]), 12.0), 278.0);
        assert_eq!(fitted_width(150.0, DroppedWidth::Default, widths(&[(400.0, None)]), 0.0), 300.0);
        assert_eq!(fitted_width(350.0, DroppedWidth::Default, widths(&[(400.0, None)]), 0.0), 350.0, "the default maximum is at least the box");
        assert_eq!(fitted_width(200.0, DroppedWidth::Max(500.0), widths(&[(450.0, None)]), 0.0), 460.0);
        assert_eq!(fitted_width(200.0, DroppedWidth::Max(500.0), widths(&[(900.0, None)]), 0.0), 500.0);
    }
}
