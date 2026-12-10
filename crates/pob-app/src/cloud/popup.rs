//! `main:OpenCloudErrorPopup(fileName)`: "Cannot read file", the provider to start, the file,
//! the provider status and the version, with a "Help (web)" link to the wiki page.

use std::path::Path;

use eframe::egui::{self, Color32, FontId};

use super::{CloudProvider, cloud_provider};
use crate::format::colored_job;

pub const HELP_URL: &str = "https://github.com/PathOfBuildingCommunity/PathOfBuilding/wiki/CloudError";
const TITLE: &str = " ^1Error ";
const LINE_HEIGHT: f32 = 16.0;

pub struct CloudErrorPopup {
    lines: Vec<String>,
}

impl CloudErrorPopup {
    /// The popup for `path`, with its provider looked up (`GetCloudProvider`).
    pub fn open(path: Option<&Path>) -> Self {
        let provider = path.and_then(cloud_provider);
        let file = path.map(|p| p.to_string_lossy().into_owned());
        let field = |value: Option<String>| value.unwrap_or_else(|| "nil".into());
        eprintln!(
            "Error: file offline \"{}\" provider: \"{}\" status: \"{}\"",
            file.as_deref().unwrap_or("?"),
            field(provider.as_ref().map(|p| p.name.clone())),
            field(provider.as_ref().map(|p| p.status.to_string()))
        );
        Self::new(file.as_deref(), provider.as_ref(), &version_text())
    }

    pub fn new(file: Option<&str>, provider: Option<&CloudProvider>, version: &str) -> Self {
        let file = file.map_or_else(String::new, |f| format!("\n\n^8'{f}'"));
        let name = provider.map_or("your cloud provider", |p| p.name.as_str());
        let status = provider.map_or_else(|| "nil".to_string(), |p| p.status.to_string());
        let message = format!(
            "\n^7Cannot read file.\n\nMake sure {name} is running then restart {} and try again.{file}\nstatus: {status}\n\n{version}",
            crate::app::APP_NAME
        );
        Self { lines: message.split('\n').map(str::to_string).collect() }
    }

    /// The message's label lines (`msg` split at newlines).
    #[cfg(test)]
    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    /// Draws the popup; false once "Ok" closes it.
    pub fn show(&self, ctx: &egui::Context) -> bool {
        let mut open = true;
        crate::widgets::popup::modal(ctx, TITLE, |ui| {
            let font = FontId::proportional(LINE_HEIGHT);
            let widest = self.lines.iter().map(|l| ui.painter().layout_job(colored_job(l, font.clone(), Color32::WHITE)).size().x).fold(0.0, f32::max);
            ui.set_width((widest + 30.0).max(190.0) - 20.0);
            ui.add_space(4.0);
            for line in &self.lines {
                ui.vertical_centered(|ui| {
                    ui.add_sized([ui.available_width(), LINE_HEIGHT], egui::Label::new(colored_job(line, font.clone(), Color32::WHITE)).selectable(false));
                });
            }
            ui.add_space(LINE_HEIGHT);
            ui.horizontal(|ui| {
                ui.add_space((ui.available_width() - 190.0) / 2.0);
                if ui.add_sized([80.0, 20.0], egui::Button::new("Help (web)")).on_hover_text(HELP_URL).clicked() {
                    crate::links::open_url(HELP_URL);
                }
                ui.add_space(30.0);
                if ui.add_sized([80.0, 20.0], egui::Button::new("Ok")).clicked() || crate::widgets::popup::enter(ui) {
                    open = false;
                }
            });
        });
        open
    }
}

/// `"^8v"..launch.versionNumber..(launch.devMode and " (dev)" or "")`.
fn version_text() -> String {
    let dev = if pob_data::paths::is_dev_checkout() { " (dev)" } else { "" };
    format!("^8v{}{dev}", crate::main_bar::APP_VERSION)
}
