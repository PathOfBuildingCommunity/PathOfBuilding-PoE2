//! `ListControl.lua`: what every list shares. A list takes keyboard focus when a row is
//! clicked; while focused, Up/Down (wrapping), Home and End move the selection and scroll it
//! into view, Delete/Backspace, Ctrl+C/X/V, F2 and Enter reach the list's handlers. Lists that
//! can receive the current drag are tinted green, and the dragged row's label follows the
//! pointer outside its list (`main.showDragText`).

use eframe::egui::{self, Color32, Context, EventFilter, Id, Key, Modifiers, Pos2, Rect, Response, Sense, Stroke, Ui};

use super::input::{command_key, typing};

/// The keys a focused list received this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListKeys {
    /// The row Up/Down/Home/End moved the selection to.
    pub select: Option<usize>,
    /// `OnSelDelete` (Delete or Backspace with a selection).
    pub delete: bool,
    /// `OnSelCopy` (Ctrl+C with a selection).
    pub copy: bool,
    /// `OnSelCut` (Ctrl+X with a selection).
    pub cut: bool,
    /// Ctrl+V.
    pub paste: bool,
    /// `OnSelKeyDown` F2 (rename).
    pub rename: bool,
    /// `OnSelKeyDown` Return.
    pub enter: bool,
}

/// A navigation key of `ListClass:OnKeyDown`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavKey {
    Up,
    Down,
    Home,
    End,
}

/// The row a navigation key selects: Up/Down wrap around, and start from the end (Up) or
/// the start (Down) without a selection.
pub fn nav_target(key: NavKey, selected: Option<usize>, len: usize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    Some(match key {
        NavKey::Up => (selected.unwrap_or(0) % len + len - 1) % len,
        NavKey::Down => selected.map_or(0, |s| (s + 1) % len),
        NavKey::Home => 0,
        NavKey::End => len - 1,
    })
}

/// A list's focus and keyboard state.
#[derive(Clone, Copy, Debug)]
pub struct List {
    id: Id,
}

impl List {
    pub fn new(ui: &Ui, id_salt: impl egui::AsIdSalt) -> Self {
        Self { id: ui.make_persistent_id(("list", id_salt)) }
    }

    pub fn has_focus(&self, ctx: &Context) -> bool {
        ctx.memory(|m| m.has_focus(self.id))
    }

    /// Reads this frame's keys when the list has focus and no text box is typing. Call it
    /// before drawing the rows so a new selection shows at once.
    pub fn keys(&self, ui: &Ui, selected: Option<usize>, len: usize) -> ListKeys {
        let mut keys = ListKeys::default();
        if !self.has_focus(ui.ctx()) || typing(ui.ctx()) || egui::DragAndDrop::has_any_payload(ui.ctx()) {
            return keys;
        }
        let take = |key: Key| ui.input_mut(|i| i.consume_key(Modifiers::NONE, key));
        let nav = [(Key::ArrowUp, NavKey::Up), (Key::ArrowDown, NavKey::Down), (Key::Home, NavKey::Home), (Key::End, NavKey::End)];
        for (key, nav_key) in nav {
            if take(key) {
                keys.select = nav_target(nav_key, keys.select.or(selected), len);
            }
        }
        if let Some(index) = keys.select {
            self.scroll_to(ui.ctx(), index);
        }
        keys.paste = command_key(ui, Key::V);
        if selected.is_none() || len == 0 {
            return keys;
        }
        keys.copy = command_key(ui, Key::C);
        keys.cut = command_key(ui, Key::X);
        keys.delete = take(Key::Delete) | take(Key::Backspace);
        keys.rename = take(Key::F2);
        // Left in the queue: a popup's Enter (its default button) still sees it.
        keys.enter = ui.input(|i| i.key_pressed(Key::Enter));
        keys
    }

    /// Per drawn row: a click focuses the list, and the row a key selected scrolls into view.
    pub fn row(&self, response: &Response, index: usize) {
        let ctx = &response.ctx;
        if response.clicked() || response.drag_started() {
            ctx.memory_mut(|m| m.request_focus(self.id));
        }
        let pending = ctx.data(|d| d.get_temp::<usize>(self.scroll_id()));
        if pending == Some(index) {
            response.scroll_to_me(None);
            ctx.data_mut(|d| d.remove::<usize>(self.scroll_id()));
        }
    }

    /// Scrolls row `index` into view when it is next drawn.
    pub fn scroll_to(&self, ctx: &Context, index: usize) {
        ctx.data_mut(|d| d.insert_temp(self.scroll_id(), index));
    }

    /// `show_rows` draws only the visible rows, so a row a key selected off screen can't
    /// scroll itself into view; this aims the area at it instead. `row_height` includes the
    /// item spacing, `id_salt` is the area's.
    pub fn scroll_rows(&self, ui: &Ui, area: egui::ScrollArea, id_salt: impl egui::AsIdSalt, row_height: f32, view_height: f32) -> egui::ScrollArea {
        let Some(index) = ui.ctx().data(|d| d.get_temp::<usize>(self.scroll_id())) else { return area };
        let state = egui::scroll_area::State::load(ui.ctx(), ui.make_persistent_id(id_salt));
        let offset = state.map_or(0.0, |s| s.clamped_offset().y);
        let top = index as f32 * row_height;
        if top < offset {
            return area.vertical_scroll_offset(top);
        }
        if top + row_height > offset + view_height {
            return area.vertical_scroll_offset(top + row_height - view_height);
        }
        area
    }

    /// Gives the list keyboard focus, as a click on a row does.
    pub fn focus(&self, ctx: &Context) {
        ctx.memory_mut(|m| m.request_focus(self.id));
    }

    /// Keeps the focus alive over the list's area; call once per frame after drawing it.
    pub fn finish(&self, ui: &Ui, rect: Rect) {
        ui.interact(rect, self.id, Sense::focusable_noninteractive());
        if self.has_focus(ui.ctx()) {
            ui.memory_mut(|m| m.set_focus_lock_filter(self.id, EventFilter { vertical_arrows: true, horizontal_arrows: true, tab: false, escape: false }));
        }
    }

    /// Drag reorder (`OnOrderChange`): makes the row a drag source, draws the insertion
    /// marker while a row of this list hovers it, and on release returns `(from, to)`, `to`
    /// being the moved row's index after the move. Rows need a drag sense.
    pub fn reorder_row(&self, ui: &Ui, response: &Response, index: usize) -> Option<(usize, usize)> {
        self.drag_source(response, index);
        let drag = response.dnd_hover_payload::<RowDrag>().filter(|d| d.list == self.id)?;
        let before = insert_position(response.rect, ui.ctx().pointer_interact_pos()?, index);
        let to = reorder_target(drag.index, before)?;
        insert_marker(ui, response, index);
        response.dnd_release_payload::<RowDrag>().map(|_| (drag.index, to))
    }

    /// Makes the row a drag source for other lists only (`GetDragValue` on a list that
    /// doesn't reorder).
    pub fn drag_source(&self, response: &Response, index: usize) {
        response.dnd_set_drag_payload(RowDrag { list: self.id, index });
    }

    /// The row of this list being dragged, if any.
    pub fn dragged_row(&self, ctx: &Context) -> Option<usize> {
        egui::DragAndDrop::payload::<RowDrag>(ctx).filter(|d| d.list == self.id).map(|d| d.index)
    }

    /// A row of this list dropped on `target` (`ReceiveDrag` on another control). Leaves
    /// drags from other lists for their own receivers.
    pub fn dropped_on(&self, target: &Response) -> Option<usize> {
        let drag = target.dnd_hover_payload::<RowDrag>().filter(|d| d.list == self.id)?;
        target.dnd_release_payload::<RowDrag>().map(|_| drag.index)
    }

    /// A row of this list dropped on row `index` of another list: `(source row, insert
    /// position)`, with the insertion marker drawn while it hovers.
    pub fn dropped_on_row(&self, ui: &Ui, target: &Response, index: usize) -> Option<(usize, usize)> {
        target.dnd_hover_payload::<RowDrag>().filter(|d| d.list == self.id)?;
        let before = insert_marker(ui, target, index)?;
        self.dropped_on(target).map(|from| (from, before))
    }

    fn scroll_id(&self) -> Id {
        self.id.with("scroll_to")
    }
}

/// A dragged list row: its list and index. Reorders within the list and drops on other lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowDrag {
    pub list: Id,
    pub index: usize,
}

/// `dragIndex` over row `index`: where a drop would insert, with the marker line drawn there.
pub fn insert_marker(ui: &Ui, row: &Response, index: usize) -> Option<usize> {
    let pointer = ui.ctx().pointer_interact_pos().filter(|p| row.rect.contains(*p))?;
    let before = insert_position(row.rect, pointer, index);
    let y = if before == index { row.rect.top() } else { row.rect.bottom() };
    ui.painter().hline(row.rect.x_range(), y, Stroke::new(2.0, Color32::WHITE));
    Some(before)
}

/// `selDragIndex`: the row the pointer would insert before (the upper half of a row inserts
/// before it, the lower half after it).
fn insert_position(row: Rect, pointer: Pos2, index: usize) -> usize {
    if pointer.y < row.center().y { index } else { index + 1 }
}

/// The index a row dragged from `from` ends at when inserted before row `before` (Lua's
/// `t_remove` + `t_insert`); `None` when it would stay put.
pub fn reorder_target(from: usize, before: usize) -> Option<usize> {
    if before == from || before == from + 1 {
        return None;
    }
    Some(if before > from { before - 1 } else { before })
}

/// Moves `list[from]` to `to` (a [`List::reorder_row`] result).
pub fn apply_reorder<T>(list: &mut Vec<T>, from: usize, to: usize) {
    if from >= list.len() || to >= list.len() {
        return;
    }
    let value = list.remove(from);
    list.insert(to, value);
}

/// The list box frame: white border when focused, grey otherwise, green over a dark green
/// background while it can receive the current drag.
pub fn frame(focused: bool, drop_target: bool) -> egui::Frame {
    let (stroke, fill) = if drop_target {
        (Color32::from_rgb(51, 153, 51), Color32::from_rgb(0, 13, 0))
    } else if focused {
        (Color32::WHITE, Color32::BLACK)
    } else {
        (Color32::from_gray(128), Color32::BLACK)
    };
    egui::Frame::new().stroke(Stroke::new(1.0, stroke)).fill(fill).inner_margin(2.0)
}

#[derive(Clone, Default)]
struct DragText {
    text: String,
    /// The source list's area, where no label is drawn (a mutable list shows its insert
    /// marker instead).
    hide_over: Option<Rect>,
}

/// Registers the dragged row's label; call each frame the row's response is dragged.
/// `hide_over` is the source list's area for lists that can reorder.
pub fn drag_text(response: &Response, text: impl Into<String>, hide_over: Option<Rect>) {
    if !response.dragged() {
        return;
    }
    response.ctx.data_mut(|d| d.insert_temp(Id::NULL.with("drag_text"), DragText { text: text.into(), hide_over }));
}

/// Draws the registered drag label beside the pointer (`main:OnFrame` `showDragText`); call
/// once per frame after every screen has drawn.
pub fn paint_drag_text(ctx: &Context) {
    let Some(drag) = ctx.data_mut(|d| d.remove_temp::<DragText>(Id::NULL.with("drag_text"))) else { return };
    let Some(pointer) = ctx.pointer_latest_pos() else { return };
    if !egui::DragAndDrop::has_any_payload(ctx) || drag.hide_over.is_some_and(|r| r.contains(pointer)) {
        return;
    }
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::NULL.with("drag_text_layer")));
    let font = egui::FontId::proportional(14.0);
    let galley = painter.layout_job(crate::format::colored_job(&drag.text, font, Color32::WHITE));
    let rect = Rect::from_min_size(pointer + egui::vec2(0.0, -9.0), galley.size() + egui::vec2(4.0, 2.0));
    painter.rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(38, 38, 38, 191));
    painter.galley(rect.min + egui::vec2(2.0, 1.0), galley, Color32::WHITE);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn up_and_down_wrap() {
        assert_eq!(nav_target(NavKey::Up, Some(0), 3), Some(2));
        assert_eq!(nav_target(NavKey::Up, Some(2), 3), Some(1));
        assert_eq!(nav_target(NavKey::Up, None, 3), Some(2));
        assert_eq!(nav_target(NavKey::Down, Some(2), 3), Some(0));
        assert_eq!(nav_target(NavKey::Down, Some(0), 3), Some(1));
        assert_eq!(nav_target(NavKey::Down, None, 3), Some(0));
    }

    #[test]
    fn drops_insert_like_lua() {
        assert_eq!(reorder_target(2, 2), None);
        assert_eq!(reorder_target(2, 3), None);
        assert_eq!(reorder_target(2, 0), Some(0));
        assert_eq!(reorder_target(0, 3), Some(2));
        assert_eq!(reorder_target(0, 5), Some(4));
        let mut list = vec!['a', 'b', 'c', 'd'];
        apply_reorder(&mut list, 0, 2);
        assert_eq!(list, ['b', 'c', 'a', 'd']);
        apply_reorder(&mut list, 3, 0);
        assert_eq!(list, ['d', 'b', 'c', 'a']);
    }

    #[test]
    fn insert_position_splits_rows() {
        let row = Rect::from_min_size(egui::pos2(0.0, 20.0), egui::vec2(100.0, 20.0));
        assert_eq!(insert_position(row, egui::pos2(5.0, 25.0), 1), 1);
        assert_eq!(insert_position(row, egui::pos2(5.0, 35.0), 1), 2);
    }

    #[test]
    fn home_and_end_jump() {
        assert_eq!(nav_target(NavKey::Home, Some(2), 4), Some(0));
        assert_eq!(nav_target(NavKey::End, None, 4), Some(3));
    }

    #[test]
    fn empty_lists_select_nothing() {
        for key in [NavKey::Up, NavKey::Down, NavKey::Home, NavKey::End] {
            assert_eq!(nav_target(key, None, 0), None);
        }
    }

    #[test]
    fn a_stale_selection_wraps_from_the_end() {
        assert_eq!(nav_target(NavKey::Up, Some(7), 3), Some(0));
        assert_eq!(nav_target(NavKey::Down, Some(7), 3), Some(2));
    }
}
