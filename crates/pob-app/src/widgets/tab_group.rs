//! `ControlClass:AddToTabGroup` / `TabAdvance`: Tab and Shift+Tab move between the controls of
//! a group, wrapping at either end, instead of to the next control on the screen.

use eframe::egui::{EventFilter, Id, Key, Modifiers, Response, Ui};

#[derive(Default)]
pub struct TabGroup {
    ids: Vec<Id>,
}

impl TabGroup {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a control drawn this frame, in tab order; disabled controls are skipped.
    pub fn add(&mut self, response: &Response) {
        if response.enabled() {
            self.ids.push(response.id);
        }
    }

    /// Adds a control by id (one that draws a different widget while focused).
    pub fn add_id(&mut self, id: Id) {
        self.ids.push(id);
    }

    /// Moves the focus on Tab / Shift+Tab when a member has it. Call after drawing every
    /// member.
    pub fn finish(&self, ui: &Ui) {
        let Some(focused) = ui.memory(|m| m.focused()) else { return };
        let Some(pos) = self.ids.iter().position(|id| *id == focused) else { return };
        ui.memory_mut(|m| m.set_focus_lock_filter(focused, EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: false, escape: false }));
        let back = ui.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::Tab));
        let forward = !back && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Tab));
        let Some(next) = tab_advance(pos, self.ids.len(), if back { -1 } else if forward { 1 } else { 0 }) else { return };
        ui.memory_mut(|m| m.request_focus(self.ids[next]));
    }
}

/// The member after (or before) `pos`, wrapping; `None` for no step.
pub fn tab_advance(pos: usize, len: usize, step: i32) -> Option<usize> {
    if step == 0 || len == 0 {
        return None;
    }
    Some((pos as i64 + i64::from(step)).rem_euclid(len as i64) as usize)
}

#[cfg(test)]
mod tests {
    use super::tab_advance;

    #[test]
    fn tab_wraps_within_the_group() {
        assert_eq!(tab_advance(0, 3, 1), Some(1));
        assert_eq!(tab_advance(2, 3, 1), Some(0));
        assert_eq!(tab_advance(0, 3, -1), Some(2));
        assert_eq!(tab_advance(1, 3, 0), None);
    }
}
