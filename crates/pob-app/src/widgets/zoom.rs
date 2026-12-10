//! `EditControl:ZoomText`: the text size of an edit made with `allowZoom` (the Notes and
//! Party tabs' boxes). Ctrl +/- step the line height by one and Ctrl+0 restores it while the
//! box has focus; Ctrl+wheel steps it too.

use eframe::egui::{Key, Modifiers, Ui};

const MIN_LINE_HEIGHT: f32 = 10.0;
const MAX_LINE_HEIGHT: f32 = 100.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zoom {
    line_height: f32,
    default: f32,
}

impl Zoom {
    pub const fn new(line_height: f32) -> Self {
        Self { line_height, default: line_height }
    }

    pub fn line_height(self) -> f32 {
        self.line_height
    }

    /// Takes the zoom keys when `focused`, and Ctrl+wheel when `wheel` (the box the Lua
    /// routes wheel events to: the focused one, else the hovered one).
    pub fn update(&mut self, ui: &Ui, focused: bool, wheel: bool) {
        let mut step = 0.0;
        ui.input_mut(|i| {
            if focused {
                if i.consume_key(Modifiers::COMMAND, Key::Plus) || i.consume_key(Modifiers::COMMAND, Key::Equals) {
                    step += 1.0;
                }
                if i.consume_key(Modifiers::COMMAND, Key::Minus) {
                    step -= 1.0;
                }
                if i.consume_key(Modifiers::COMMAND, Key::Num0) {
                    self.line_height = self.default;
                }
            }
            let zoom = i.zoom_delta();
            if wheel && zoom != 1.0 {
                step += (zoom - 1.0).signum();
            }
        });
        self.line_height = (self.line_height + step).clamp(MIN_LINE_HEIGHT, MAX_LINE_HEIGHT);
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Context, Event, RawInput};

    use super::*;

    fn frame(ctx: &Context, zoom: &mut Zoom, focused: bool, key: Key) {
        let press = Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::COMMAND };
        let input = RawInput { events: vec![press], ..Default::default() };
        ctx.run_ui(input, |ui| zoom.update(ui, focused, false)).drop_without_applying_deltas();
    }

    #[test]
    fn keys_step_and_reset_only_with_focus() {
        let ctx = Context::default();
        let mut zoom = Zoom::new(14.0);
        frame(&ctx, &mut zoom, true, Key::Plus);
        frame(&ctx, &mut zoom, true, Key::Plus);
        assert_eq!(zoom.line_height(), 16.0);
        frame(&ctx, &mut zoom, false, Key::Minus);
        assert_eq!(zoom.line_height(), 16.0);
        frame(&ctx, &mut zoom, true, Key::Num0);
        assert_eq!(zoom.line_height(), 14.0);
        for _ in 0..10 {
            frame(&ctx, &mut zoom, true, Key::Minus);
        }
        assert_eq!(zoom.line_height(), MIN_LINE_HEIGHT);
    }
}
