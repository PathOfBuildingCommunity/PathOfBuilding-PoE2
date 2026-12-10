//! `main:OpenPathPopup`: "Change Settings Path", shown when there is no usable Documents
//! folder (e.g. one managed by OneDrive). It can't be cancelled: a location is required.

use std::path::PathBuf;

use eframe::egui::{self, Color32, FontId};

use crate::format::colored_job;
use crate::widgets::edit::Edit;

pub struct PathPopup {
    path: String,
    reason: String,
    /// A folder that couldn't be created.
    failure: Option<String>,
}

impl PathPopup {
    pub fn new(path: String, reason: impl Into<String>) -> Self {
        Self { path, reason: reason.into(), failure: None }
    }

    /// The created folder once Save succeeds.
    pub fn show(&mut self, ctx: &egui::Context) -> Option<PathBuf> {
        if self.failure.is_some() {
            self.failure_ui(ctx);
            return None;
        }
        let mut chosen = None;
        crate::widgets::popup::modal(ctx, "Change Settings Path", |ui| {
            ui.set_width(600.0);
            let text = format!(
                "^7User settings path cannot be loaded: {}\nCurrent Path: {}/Path of Building/\nIf this location is managed by OneDrive, navigate to that folder and manually try\nto open Settings.xml in a text editor before re-opening Path of Building\nOtherwise, specify a new location for your Settings.xml:",
                self.reason,
                self.path.replace('?', "^1?^7"),
            );
            ui.label(colored_job(&text, FontId::proportional(14.0), Color32::WHITE));
            ui.add(Edit::singleline(&mut self.path).width(206.0));
            let valid = is_valid_path(&self.path);
            let save = ui.add_enabled(valid, egui::Button::new("Save").min_size(egui::vec2(206.0, 20.0))).clicked() || (valid && crate::widgets::popup::enter(ui));
            if save {
                chosen = Some(PathBuf::from(&self.path));
            }
        });
        let path = chosen?;
        match std::fs::create_dir_all(&path) {
            Ok(()) => Some(path),
            Err(e) => {
                self.failure = Some(format!("Couldn't create '{}' : {e}", path.display()));
                None
            }
        }
    }

    fn failure_ui(&mut self, ctx: &egui::Context) {
        let Some(text) = &self.failure else { return };
        let mut close = false;
        crate::widgets::popup::modal(ctx, "Error", |ui| {
            ui.label(text.as_str());
            close = ui.button("Ok").clicked() || crate::widgets::popup::enter(ui) || crate::widgets::popup::escape(ui);
        });
        if close {
            self.failure = None;
        }
    }
}

/// Save stays disabled while the path holds a `?`, the mark of characters the system couldn't
/// represent.
fn is_valid_path(path: &str) -> bool {
    !path.trim().is_empty() && !path.contains('?')
}

#[cfg(test)]
mod tests {
    #[test]
    fn question_marks_block_saving() {
        assert!(super::is_valid_path("C:/Users/me/PoB"));
        assert!(!super::is_valid_path("C:/Users/?????/Documents"));
        assert!(!super::is_valid_path("  "));
    }
}
