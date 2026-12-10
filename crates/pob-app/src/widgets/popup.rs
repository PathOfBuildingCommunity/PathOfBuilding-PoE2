//! `PopupDialog.lua`: dialogs are modal (the screen behind takes no input), centred, with
//! the title in a box on the top edge. Enter clicks the dialog's default button and Escape
//! its cancel button (or closes it), unless an open dropdown or a multi-line text box takes
//! the key.

use eframe::egui::{self, Color32, Context, FontId, Id, Key, Response, Stroke, Ui, vec2};

/// Draws a modal dialog titled `title`; returns what `add` returns.
pub fn modal<R>(ctx: &Context, title: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    modal_with_id(ctx, Id::NULL.with(("popup", title)), title, add)
}

/// [`modal`] with an explicit id, for dialogs whose title changes while open.
pub fn modal_with_id<R>(ctx: &Context, id: Id, title: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    let frame = egui::Frame::window(&ctx.global_style()).inner_margin(egui::Margin { left: 10, right: 10, top: 16, bottom: 10 });
    note_shown(ctx, id);
    let outer = ctx.data_mut(|d| d.get_temp::<Option<Id>>(current_id()).flatten());
    ctx.data_mut(|d| d.insert_temp(current_id(), Some(id)));
    let inner = egui::Modal::new(id)
        .frame(frame)
        .show(ctx, |ui| {
            let inner = add(ui);
            title_box(ui, title);
            inner
        })
        .inner;
    ctx.data_mut(|d| d.insert_temp(current_id(), outer));
    inner
}

/// The dialogs drawn this frame in order, and the last one drawn the frame before: the one
/// on top, which alone takes Enter and Escape (a confirmation over a manager dialog).
#[derive(Clone, Default)]
struct Shown {
    frame: u64,
    ids: Vec<Id>,
    top: Option<Id>,
}

fn shown_id() -> Id {
    Id::NULL.with("popup_shown")
}

fn current_id() -> Id {
    Id::NULL.with("popup_current")
}

fn note_shown(ctx: &Context, id: Id) {
    let now = ctx.cumulative_frame_nr();
    ctx.data_mut(|d| {
        let shown = d.get_temp_mut_or_default::<Shown>(shown_id());
        if shown.frame != now {
            shown.top = shown.ids.last().copied();
            shown.ids.clear();
            shown.frame = now;
        }
        shown.ids.push(id);
    });
}

/// Whether the dialog being drawn (if any) was the top one last frame.
fn on_top(ctx: &Context) -> bool {
    let current = ctx.data(|d| d.get_temp::<Option<Id>>(current_id())).flatten();
    let top = ctx.data(|d| d.get_temp::<Shown>(shown_id())).and_then(|s| s.top);
    match (current, top) {
        (Some(current), Some(top)) => current == top,
        _ => true,
    }
}

/// The title in a white-bordered black box straddling the top edge.
fn title_box(ui: &Ui, title: &str) {
    if title.is_empty() {
        return;
    }
    let font = FontId::proportional(16.0);
    let galley = ui.painter().layout_job(crate::format::colored_job(title, font, Color32::WHITE));
    let content = ui.min_rect();
    let top = content.top() - 16.0;
    let center_x = content.center().x;
    let rect = egui::Rect::from_center_size(egui::pos2(center_x, top), vec2(galley.size().x + 8.0, 22.0));
    let painter = ui.ctx().layer_painter(ui.layer_id());
    painter.rect(rect, 0.0, Color32::BLACK, Stroke::new(2.0, Color32::WHITE), egui::StrokeKind::Inside);
    painter.galley(rect.center() - galley.size() / 2.0, galley, Color32::WHITE);
}

/// A key a dialog acts on (`PopupDialogClass:ProcessInput`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogKey {
    /// Click the `enterControl`.
    Enter,
    /// Click the `escapeControl`, or close the dialog.
    Escape,
}

/// The key a dialog acts on this frame. Escape wins over Enter, as Lua stops at the first
/// key event it handles; an open dropdown takes both keys and a focused multi-line box
/// takes Enter (it adds a line there).
pub fn dialog_key(enter_pressed: bool, escape_pressed: bool, dropdown_open: bool, multiline_focused: bool) -> Option<DialogKey> {
    if dropdown_open {
        return None;
    }
    if escape_pressed {
        return Some(DialogKey::Escape);
    }
    (enter_pressed && !multiline_focused).then_some(DialogKey::Enter)
}

fn key(ui: &Ui) -> Option<DialogKey> {
    let ctx = ui.ctx();
    if !on_top(ctx) {
        return None;
    }
    let (enter, escape) = ui.input(|i| (i.key_pressed(Key::Enter), i.key_pressed(Key::Escape)));
    dialog_key(enter, escape, dropdown_open(ctx), multiline_focused(ctx))
}

/// Enter: the dialog's `enterControl` should be clicked.
pub fn enter(ui: &Ui) -> bool {
    key(ui) == Some(DialogKey::Enter)
}

/// Escape: the dialog's `escapeControl` should be clicked, or the dialog closed.
pub fn escape(ui: &Ui) -> bool {
    key(ui) == Some(DialogKey::Escape)
}

/// `defaultControl`: gives `response` focus on the first frame its dialog shows, so typing
/// goes to it without stealing the focus back afterwards.
pub fn default_focus(response: &Response) {
    let ctx = &response.ctx;
    let seen = response.id.with("default_focus_seen");
    let now = ctx.cumulative_frame_nr();
    let last = ctx.data(|d| d.get_temp::<u64>(seen));
    ctx.data_mut(|d| d.insert_temp(seen, now));
    if !last.is_some_and(|frame| frame + 1 >= now) {
        response.request_focus();
    }
}

/// Records that a dropdown is open this frame, so its keys don't reach the dialog.
pub(super) fn note_dropdown_open(ctx: &Context) {
    let frame = ctx.cumulative_frame_nr();
    ctx.data_mut(|d| d.insert_temp(Id::NULL.with("dropdown_open"), frame));
}

/// Records that a multi-line text box has focus this frame (Enter adds a line there).
pub(super) fn note_multiline_focus(ctx: &Context) {
    let frame = ctx.cumulative_frame_nr();
    ctx.data_mut(|d| d.insert_temp(Id::NULL.with("multiline_focus"), frame));
}

/// Whether a dropdown list was open this frame or the previous one.
pub fn dropdown_open(ctx: &Context) -> bool {
    recent(ctx, "dropdown_open")
}

fn multiline_focused(ctx: &Context) -> bool {
    recent(ctx, "multiline_focus")
}

/// Whether the flag was set this frame or the previous one: a dialog may check its keys
/// before the control that sets it is drawn.
fn recent(ctx: &Context, flag: &str) -> bool {
    let now = ctx.cumulative_frame_nr();
    ctx.data(|d| d.get_temp::<u64>(Id::NULL.with(flag))).is_some_and(|frame| frame + 1 >= now)
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Event, Modifiers, Pos2, RawInput, Rect};

    use super::*;
    use crate::tabs::set_name::SetName;

    #[test]
    fn enter_clicks_the_default_button() {
        assert_eq!(dialog_key(true, false, false, false), Some(DialogKey::Enter));
        assert_eq!(dialog_key(false, false, false, false), None);
    }

    #[test]
    fn escape_closes_and_wins_over_enter() {
        assert_eq!(dialog_key(false, true, false, false), Some(DialogKey::Escape));
        assert_eq!(dialog_key(true, true, false, false), Some(DialogKey::Escape));
    }

    #[test]
    fn an_open_dropdown_takes_both_keys() {
        assert_eq!(dialog_key(true, false, true, false), None);
        assert_eq!(dialog_key(false, true, true, false), None);
    }

    #[test]
    fn a_multiline_box_takes_enter_but_not_escape() {
        assert_eq!(dialog_key(true, false, false, true), None);
        assert_eq!(dialog_key(false, true, false, true), Some(DialogKey::Escape));
    }

    /// A set name prompt drawn the way the set managers draw it, over another dialog.
    struct Harness {
        ctx: Context,
        name: SetName,
        result: Option<bool>,
        manager_escaped: bool,
    }

    impl Harness {
        fn new() -> Self {
            Self { ctx: Context::default(), name: SetName::new("Default"), result: None, manager_escaped: false }
        }

        fn frame(&mut self, events: Vec<Event>) {
            let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0))), events, ..Default::default() };
            let Self { ctx, name, result, manager_escaped } = self;
            ctx.run_ui(input, |ui| {
                modal(ui.ctx(), "Manage Item Sets", |ui| *manager_escaped |= escape(ui));
                if let Some(answer) = modal(ui.ctx(), "Rename Item Set", |ui| name.ui(ui, "Enter name:")) {
                    *result = Some(answer);
                }
            })
            .drop_without_applying_deltas();
        }

        fn press(&mut self, key: Key) {
            self.frame(vec![Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }]);
        }
    }

    #[test]
    fn enter_saves_a_set_name_prompt_once_edited() {
        let mut h = Harness::new();
        h.frame(Vec::new());
        h.frame(Vec::new());
        h.frame(vec![Event::Text("Boss".into())]);
        assert_eq!(h.name.text, "DefaultBoss", "the name box has focus on open");
        h.press(Key::Enter);
        assert_eq!(h.result, Some(true));
        assert!(!h.manager_escaped);
    }

    #[test]
    fn enter_does_nothing_while_save_is_disabled() {
        let mut h = Harness::new();
        h.frame(Vec::new());
        h.frame(Vec::new());
        h.press(Key::Enter);
        assert_eq!(h.result, None, "Save stays disabled until the name is edited");
    }

    #[test]
    fn escape_cancels_only_the_top_dialog() {
        let mut h = Harness::new();
        h.frame(Vec::new());
        h.frame(Vec::new());
        h.press(Key::Escape);
        assert_eq!(h.result, Some(false));
        assert!(!h.manager_escaped, "the dialog underneath keeps its Escape");
    }
}
