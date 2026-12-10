//! "Update Available" (`main:OpenUpdatePopup`): the new release's notes, and "Update" for a
//! downloaded update or "Download" (the release page) for one that can't be applied in place.

use eframe::egui::{self, Color32, FontId};

use super::Update;
use crate::format::colored_job;

pub struct UpdatePopup {
    update: Update,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopupAction {
    Open,
    Closed,
    /// "Update": apply the staged update (`launch:ApplyUpdate` after `CanExit("UPDATE")`).
    Apply,
}

impl UpdatePopup {
    pub fn new(update: Update) -> Self {
        Self { update }
    }

    pub fn show(&mut self, ctx: &egui::Context) -> PopupAction {
        let mut action = PopupAction::Open;
        let release = &self.update.release;
        let staged = self.update.staged.is_some();
        crate::widgets::popup::modal(ctx, "Update Available", |ui| {
            ui.set_width(780.0);
            egui::Frame::new().fill(Color32::from_gray(13)).stroke(egui::Stroke::new(1.0, Color32::from_gray(168))).show(ui, |ui| {
                egui::ScrollArea::vertical().max_height(520.0).min_scrolled_height(520.0).auto_shrink([false, false]).show(ui, |ui| {
                    let date = if release.date.is_empty() { String::new() } else { format!(" ({})", release.date) };
                    ui.label(colored_job(&format!("^7Version {}{date}", release.version), FontId::proportional(20.0), Color32::WHITE));
                    if release.name != release.version {
                        ui.label(colored_job(&format!("^7{}", release.name), FontId::proportional(14.0), Color32::WHITE));
                    }
                    for line in release.notes.lines() {
                        ui.add(egui::Label::new(colored_job(&format!("^7{line}"), FontId::proportional(14.0), Color32::WHITE)).wrap());
                    }
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add_space((ui.available_width() - 170.0) / 2.0);
                if staged && ui.add_sized([80.0, 20.0], egui::Button::new("Update")).clicked() {
                    action = PopupAction::Apply;
                }
                if !staged && ui.add_sized([80.0, 20.0], egui::Button::new("Download")).on_hover_text(&release.url).clicked() {
                    crate::links::open_url(&release.url);
                    action = PopupAction::Closed;
                }
                if ui.add_sized([80.0, 20.0], egui::Button::new("Cancel")).clicked() || crate::widgets::popup::escape(ui) {
                    action = PopupAction::Closed;
                }
            });
        });
        action
    }
}
