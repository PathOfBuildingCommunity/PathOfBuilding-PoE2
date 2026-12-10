//! Input shared by the controls: the options that change how they react (Lua's `main.*`
//! flags), mouse wheel notches, and keys that only apply while no text box is typing.

use eframe::egui::{self, Context, Event, Id, Key, Modifiers, MouseWheelUnit, Ui};

/// The Options popup settings the controls read, published once per frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Prefs {
    /// `main.disableScrollControlInteraction`: the wheel doesn't change dropdowns or number
    /// boxes.
    pub disable_scroll_control: bool,
    /// `main.invertSliderScrollDirection`.
    pub invert_slider_scroll: bool,
    /// `main.showFlavourText`: tooltip header art, separators and fonts.
    pub show_flavour_text: bool,
    /// `main.showAnimations`.
    pub show_animations: bool,
}

impl Prefs {
    pub fn publish(self, ctx: &Context) {
        ctx.data_mut(|d| d.insert_temp(Id::NULL.with("widget_prefs"), self));
    }

    pub fn get(ctx: &Context) -> Self {
        ctx.data(|d| d.get_temp(Id::NULL.with("widget_prefs"))).unwrap_or_default()
    }
}

/// Wheel notches this frame, positive away from the user (Lua's `WHEELUP`).
pub fn wheel_steps(ui: &Ui) -> i32 {
    ui.input(|i| {
        i.events
            .iter()
            .map(|e| match e {
                Event::MouseWheel { unit: MouseWheelUnit::Line, delta, .. } if delta.y != 0.0 => (delta.y.abs().round().max(1.0) as i32) * delta.y.signum() as i32,
                Event::MouseWheel { delta, .. } if delta.y != 0.0 => delta.y.signum() as i32,
                _ => 0,
            })
            .sum()
    })
}

/// Keeps the wheel from also scrolling the scroll area around a control that used it.
pub fn swallow_scroll(ui: &Ui) {
    ui.input_mut(|i| i.smooth_scroll_delta = egui::Vec2::ZERO);
}

/// Whether a text box has keyboard focus, so plain keys belong to it.
pub fn typing(ctx: &Context) -> bool {
    ctx.text_edit_focused()
}

/// Consumes `key` pressed without Ctrl/Alt (Shift is allowed, as `consume_key` matches).
pub fn take_key(ui: &Ui, key: Key) -> bool {
    ui.input_mut(|i| i.consume_key(Modifiers::NONE, key))
}

/// Ctrl+`key` this frame. The platform layer turns Ctrl+C/X/V presses into clipboard events
/// (and drops Ctrl+V on an empty clipboard), but their releases still arrive as key events,
/// so those count once per press; a key press (as tests send) counts too.
pub fn command_key(ui: &Ui, key: Key) -> bool {
    let released = ui.input(|i| i.events.iter().any(|e| matches!(e, Event::Key { key: k, pressed: false, modifiers, .. } if *k == key && modifiers.command)));
    released || ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, key))
}
