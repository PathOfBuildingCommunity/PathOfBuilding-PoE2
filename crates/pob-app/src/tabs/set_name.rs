//! The name prompt of the set list controls (item, skill, config and shared item sets).

use eframe::egui::{self, Ui};

/// The edit box of a set name prompt. Save stays disabled until the text is edited, then
/// needs a non-blank name (`controls.save.enabled = false`, then `buf:match("%S")` on change).
pub struct SetName {
    pub text: String,
    edited: bool,
}

impl SetName {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), edited: false }
    }

    /// Draws the prompt, edit box and Save/Cancel; `Some(true)` on Save or Enter, `Some(false)`
    /// on Cancel or Escape.
    pub fn ui(&mut self, ui: &mut Ui, prompt: &str) -> Option<bool> {
        self.ui_where(ui, prompt, |_| true)
    }

    /// [`Self::ui`] that also needs `accept` to take the name.
    pub fn ui_where(&mut self, ui: &mut Ui, prompt: &str, accept: impl Fn(&str) -> bool) -> Option<bool> {
        self.edit(ui, prompt);
        self.buttons(ui, accept)
    }

    pub fn edit(&mut self, ui: &mut Ui, prompt: &str) {
        ui.label(prompt);
        let edit = ui.add(crate::widgets::edit::Edit::singleline(&mut self.text).limit(100).width(350.0));
        crate::widgets::popup::default_focus(&edit);
        self.edited |= edit.changed();
    }

    /// Save and Cancel, below [`Self::edit`] and whatever the caller adds in between.
    pub fn buttons(&self, ui: &mut Ui, accept: impl Fn(&str) -> bool) -> Option<bool> {
        let valid = self.edited && self.text.chars().any(|c| !c.is_whitespace()) && accept(&self.text);
        let enter = crate::widgets::popup::enter(ui);
        let mut result = None;
        ui.horizontal(|ui| {
            if ui.add_enabled(valid, egui::Button::new("Save")).clicked() || (enter && valid) {
                result = Some(true);
            }
            if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                result = Some(false);
            }
        });
        result
    }
}
