//! The popups the main box opens: Options, About and Update Available.

use eframe::egui;

use super::PobApp;
use crate::about::AboutPopup;
use crate::about::text::SectionKey;
use crate::main_bar::MainRequest;
use crate::options::{OptionsPopup, Outcome};
use crate::update::{PopupAction, UpdatePopup};

pub enum Popup {
    Options(Box<OptionsPopup>),
    About(Box<AboutPopup>),
    Update(Box<UpdatePopup>),
}

impl Popup {
    pub fn about(section: Option<SectionKey>) -> Self {
        Popup::About(Box::new(AboutPopup::open(section)))
    }
}

impl PobApp {
    pub(super) fn main_request(&mut self, ctx: &egui::Context, request: MainRequest) {
        match request {
            MainRequest::Options => self.popup = Some(Popup::Options(Box::new(OptionsPopup::open(&self.settings)))),
            MainRequest::About => self.popup = Some(Popup::about(None)),
            MainRequest::Update => {
                if let Some(update) = self.updates.available.clone() {
                    self.popup = Some(Popup::Update(Box::new(UpdatePopup::new(update))));
                }
            }
            MainRequest::CheckForUpdate => self.check_for_update(ctx, false),
        }
    }

    pub(super) fn popups(&mut self, ctx: &egui::Context) {
        let default_build_path = self.paths.default_build_path().to_string_lossy().into_owned();
        let Some(popup) = &mut self.popup else { return };
        let mut apply_update = false;
        let open = match popup {
            Popup::Options(options) => match options.show(ctx, &mut self.settings, &default_build_path) {
                Outcome::Open => true,
                Outcome::Saved => {
                    if let Some(Popup::Options(options)) = self.popup.take() {
                        options.save(&mut self.settings);
                    }
                    self.save_settings();
                    false
                }
                Outcome::Cancelled => {
                    if let Some(Popup::Options(options)) = self.popup.take() {
                        options.cancel(&mut self.settings);
                    }
                    false
                }
            },
            Popup::About(about) => about.show(ctx),
            Popup::Update(update) => match update.show(ctx) {
                PopupAction::Open => true,
                PopupAction::Closed => false,
                PopupAction::Apply => {
                    apply_update = true;
                    false
                }
            },
        };
        if !open {
            self.popup = None;
        }
        if apply_update {
            self.apply_update(ctx);
        }
    }
}
