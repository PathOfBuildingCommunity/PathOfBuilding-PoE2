//! The box in the bottom left corner of every screen (`main:Init`'s `anchorMain` controls and
//! `main:OnFrame`'s toasts): Options, About, the update button and the version.

use std::collections::VecDeque;

use eframe::egui::{self, Color32, FontId, Ui};

use crate::format::colored_job;
use crate::update::UpdateButton;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const PROJECT_URL: &str = "https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2";
pub const WIDTH: f32 = 312.0;

/// What a click in the box asks the app to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MainRequest {
    Options,
    About,
    /// "Update Ready": the update popup.
    Update,
    CheckForUpdate,
}

#[derive(Default)]
pub struct MainBar {
    toasts: VecDeque<String>,
}

impl MainBar {
    pub fn push_toast(&mut self, text: String) {
        self.toasts.push_back(text);
    }

    pub fn ui(&mut self, ui: &mut Ui, update_button: &UpdateButton) -> Option<MainRequest> {
        let mut request = None;
        ui.set_max_width(WIDTH);
        self.toast(ui);
        ui.horizontal(|ui| {
            let size = egui::vec2(140.0, 20.0);
            match update_button {
                UpdateButton::Ready => {
                    let label = colored_job("^x50E050Update Ready", FontId::proportional(14.0), Color32::WHITE);
                    if ui.add(egui::Button::new(label).min_size(size)).clicked() {
                        request = Some(MainRequest::Update);
                    }
                }
                UpdateButton::Check { label, enabled } => {
                    if ui.add_enabled(*enabled, egui::Button::new(label.as_str()).min_size(size)).clicked() {
                        request = Some(MainRequest::CheckForUpdate);
                    }
                }
                UpdateButton::Hidden => ui.add_space(size.x),
            }
            ui.add_space(4.0);
            ui.label(colored_job("^8PoB Community Fork", FontId::proportional(14.0), Color32::WHITE));
        });
        ui.horizontal(|ui| {
            if ui.add_sized([68.0, 20.0], egui::Button::new("Options")).clicked() {
                request = Some(MainRequest::Options);
            }
            if ui.add_sized([68.0, 20.0], egui::Button::new("About")).clicked() {
                request = Some(MainRequest::About);
            }
            ui.add_space(4.0);
            ui.label(colored_job(&format!("^8Version: {APP_VERSION}"), FontId::proportional(14.0), Color32::WHITE));
        });
        request
    }

    /// The oldest toast: its first line as the heading, the rest below, and "Dismiss".
    fn toast(&mut self, ui: &mut Ui) {
        let Some(toast) = self.toasts.front() else { return };
        let (head, body) = toast.split_once('\n').unwrap_or((toast, ""));
        let mut dismiss = false;
        egui::Frame::new().fill(Color32::from_gray(26)).stroke(egui::Stroke::new(2.0, Color32::from_gray(217))).inner_margin(4.0).show(ui, |ui| {
            ui.set_width(WIDTH - 12.0);
            ui.label(colored_job(&format!("^7{head}"), FontId::proportional(18.0), Color32::WHITE));
            if !body.is_empty() {
                ui.label(colored_job(&format!("^7{body}"), FontId::proportional(14.0), Color32::WHITE));
            }
            dismiss = ui.add_sized([80.0, 20.0], egui::Button::new("Dismiss")).clicked();
        });
        if dismiss {
            self.toasts.pop_front();
        }
    }
}
