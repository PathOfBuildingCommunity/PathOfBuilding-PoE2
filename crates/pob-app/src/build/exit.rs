//! `buildMode:CanExit` and `OpenSavePopup`: leaving a build that has unsaved changes asks to
//! save them first.

use eframe::egui::{self, Color32, FontId};

use super::BuildAction;
use crate::format::colored_job;

/// Why the build is being left (`CanExit`'s mode).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExitMode {
    /// Back to the build list.
    List,
    /// Closing the window.
    Exit,
    /// Closing to apply the downloaded update.
    Update,
}

impl ExitMode {
    fn question(self) -> &'static str {
        match self {
            ExitMode::List => "now?",
            ExitMode::Exit => "before exiting?",
            ExitMode::Update => "before updating?",
        }
    }

    pub fn action(self) -> BuildAction {
        match self {
            ExitMode::List => BuildAction::Back,
            ExitMode::Exit => BuildAction::Exit,
            ExitMode::Update => BuildAction::Update,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Save,
    DontSave,
    Cancel,
}

/// "Save Changes": Save, Don't Save or Cancel.
pub fn save_prompt(ctx: &egui::Context, mode: ExitMode) -> Option<Answer> {
    let mut answer = None;
    crate::widgets::popup::modal(ctx, "Save Changes", |ui| {
        ui.vertical_centered(|ui| {
            let text = format!("^7This build has unsaved changes.\nDo you want to save them {}", mode.question());
            ui.label(colored_job(&text, FontId::proportional(16.0), Color32::WHITE));
            ui.add_space(6.0);
        });
        ui.horizontal(|ui| {
            for (label, choice) in [("Save", Answer::Save), ("Don't Save", Answer::DontSave), ("Cancel", Answer::Cancel)] {
                if ui.add_sized([80.0, 20.0], egui::Button::new(label)).clicked() {
                    answer = Some(choice);
                }
            }
        });
        if crate::widgets::popup::escape(ui) {
            answer = Some(Answer::Cancel);
        }
    });
    answer
}
