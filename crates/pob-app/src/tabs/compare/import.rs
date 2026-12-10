//! "Import Comparison Build" (`OpenImportPopup`): a build code or a build site link, or
//! "Import from Folder" (`import_folder.rs`).

use std::path::Path;

use eframe::egui::{self, Context};
use pob_build::share::decode_build_code;

use super::import_folder::FolderPopup;
use crate::build_list::modal;
use crate::format::{ColorCode, colored_job};
use crate::tabs::import::sites::{SITES, connection, download_build, site_for_url};
use crate::tabs::import::task::Task;

/// What an import popup produced: a build's XML and its label.
pub struct Imported {
    pub xml: String,
    pub label: String,
}

pub enum ImportPopup {
    Code { input: String, name: String, state: String, download: Option<(Task<String>, String)> },
    Folder(Box<FolderPopup>),
}

pub enum Outcome {
    Open,
    Close,
    Import(Imported),
}

impl ImportPopup {
    pub fn code() -> Self {
        ImportPopup::Code { input: String::new(), name: String::new(), state: String::new(), download: None }
    }

    pub fn ui(&mut self, ctx: &Context, build_path: &Path, sort_mode: &str) -> Outcome {
        match self {
            ImportPopup::Code { .. } => self.code_ui(ctx, build_path, sort_mode),
            ImportPopup::Folder(folder) => folder.ui(ctx, build_path),
        }
    }

    fn code_ui(&mut self, ctx: &Context, build_path: &Path, sort_mode: &str) -> Outcome {
        let ImportPopup::Code { input, name, state, download } = self else { return Outcome::Close };
        if let Some((task, label)) = download.as_ref()
            && let Some(result) = task.poll()
        {
            let label = label.clone();
            *download = None;
            match result.and_then(|code| decode_build_code(&code)) {
                Ok(xml) => return Outcome::Import(Imported { xml, label }),
                Err(e) => *state = format!("{}{e}", ColorCode::Negative.escape()),
            }
        }
        let mut outcome = Outcome::Open;
        let mut to_folder = false;
        modal(ctx, "Import Comparison Build", |ui| {
            ui.set_width(450.0);
            ui.label("Paste a build code or URL to import as comparison:");
            let edit = ui.add(crate::widgets::edit::Edit::singleline(input).width(450.0).clearable());
            crate::widgets::popup::default_focus(&edit);
            let enter = crate::widgets::popup::enter(ui);
            ui.add(crate::widgets::edit::Edit::singleline(name).hint("Name (optional)").width(450.0).limit(100));
            ui.label(colored_job(state, egui::FontId::proportional(14.0), egui::Color32::WHITE));
            ui.horizontal(|ui| {
                if (ui.button("Import").clicked() || enter) && !input.is_empty() {
                    outcome = start_import(ctx, input, name, state, download);
                }
                if ui.button("Import from Folder").clicked() {
                    to_folder = true;
                }
                if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                    outcome = Outcome::Close;
                }
            });
        });
        if to_folder {
            *self = ImportPopup::Folder(Box::new(FolderPopup::new(build_path, sort_mode)));
        }
        outcome
    }
}

/// The Import button: a site link starts a download, anything else is decoded as a code.
fn start_import(ctx: &Context, input: &str, name: &str, state: &mut String, download: &mut Option<(Task<String>, String)>) -> Outcome {
    let custom = (!name.is_empty()).then(|| name.to_string());
    if let Some(site) = site_for_url(input) {
        let site_ref = &SITES[site];
        *state = format!("{}Downloading...", ColorCode::Warning.escape());
        let link = input.to_string();
        let connection = connection();
        let task = Task::spawn(ctx, move || download_build(&link, Some(&SITES[site]), &connection));
        *download = Some((task, custom.unwrap_or_else(|| format!("Imported from {}", site_ref.label))));
        return Outcome::Open;
    }
    match decode_build_code(input.trim()) {
        Ok(xml) => Outcome::Import(Imported { xml, label: custom.unwrap_or_else(|| "Imported build".into()) }),
        Err(_) => {
            *state = format!("{}Invalid build code", ColorCode::Negative.escape());
            Outcome::Open
        }
    }
}
