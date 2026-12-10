//! The "Save As" dialog (`buildMode:OpenSaveAsPopup`).

use std::path::{Path, PathBuf};

use eframe::egui;
use pob_lua_pattern::replace;

use super::state::BuildState;
use crate::build_list::folders::scan_folders;
use crate::build_list::transfer::folder_is_empty;
use crate::paths::join_sub_path;
use crate::widgets::list::{self, List};

pub enum Outcome {
    Open,
    Cancel,
    Save { path: PathBuf, name: String, sub_path: String },
}

pub struct SaveAsPopup {
    name: String,
    /// "Save As" for a build with a file, "Save" for a new one.
    title: &'static str,
    sub_path: String,
    /// The folders in `sub_path` (`FolderListControl:BuildList`), listed on first draw.
    folders: Option<Vec<String>>,
    selected: Option<usize>,
    dialog: Option<Dialog>,
}

enum Dialog {
    /// `main:OpenNewFolderPopup`.
    NewFolder(String),
    Message { title: &'static str, text: String },
}

impl SaveAsPopup {
    /// The name box starts with the build's name (a new build's "Unnamed build"), made a
    /// valid file name.
    pub fn new(state: &BuildState) -> Self {
        let title = if state.file_path.is_some() { "Save As" } else { "Save" };
        Self { name: sanitize(&state.name), title, sub_path: state.sub_path.clone(), folders: None, selected: None, dialog: None }
    }

    pub fn ui(&mut self, ctx: &egui::Context, build_path: &Path) -> Outcome {
        if self.folders.is_none() {
            self.list_folders(ctx, build_path);
        }
        if self.dialog.is_some() {
            self.dialog_ui(ctx, build_path);
            return Outcome::Open;
        }
        let file_name = sanitize(&self.name);
        let target = join_sub_path(build_path, &self.sub_path).join(format!("{file_name}.xml"));
        let valid = !file_name.trim().is_empty() && !target.exists();
        let mut outcome = Outcome::Open;
        crate::build_list::modal(ctx, self.title, |ui| {
            ui.set_width(450.0);
            ui.label("Enter new build name:");
            let edit = ui.add(crate::widgets::edit::Edit::singleline(&mut self.name).width(450.0));
            crate::widgets::popup::default_focus(&edit);
            ui.horizontal(|ui| {
                ui.label("Folder:");
                if ui.button("New Folder...").clicked() {
                    self.dialog = Some(Dialog::NewFolder(String::new()));
                }
            });
            self.path_bar(ui, build_path);
            self.folder_list(ui, build_path);
            ui.horizontal(|ui| {
                if ui.add_enabled(valid, egui::Button::new("Save")).clicked() || (valid && crate::widgets::popup::enter(ui)) {
                    outcome = Outcome::Save { path: target.clone(), name: file_name.clone(), sub_path: self.sub_path.clone() };
                }
                if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                    outcome = Outcome::Cancel;
                }
            });
        });
        outcome
    }

    /// `PathControl`: the builds folder and each folder down to the current one.
    fn path_bar(&mut self, ui: &mut egui::Ui, build_path: &Path) {
        let mut open = None;
        ui.horizontal(|ui| {
            if ui.selectable_label(self.sub_path.is_empty(), "Builds").clicked() {
                open = Some(String::new());
            }
            let mut acc = String::new();
            for part in self.sub_path.split('/').filter(|s| !s.is_empty()) {
                acc.push_str(part);
                acc.push('/');
                ui.label("/");
                if ui.selectable_label(acc == self.sub_path, part).clicked() {
                    open = Some(acc.clone());
                }
            }
        });
        if let Some(sub_path) = open {
            self.open(ui.ctx(), sub_path, build_path);
        }
    }

    /// `FolderListControl`: double-click opens a folder, Delete removes an empty one.
    fn folder_list(&mut self, ui: &mut egui::Ui, build_path: &Path) {
        let list = List::new(ui, "save_as_folders");
        let folders = self.folders.clone().unwrap_or_default();
        let keys = list.keys(ui, self.selected, folders.len());
        if let Some(index) = keys.select {
            self.selected = Some(index);
        }
        if keys.delete
            && let Some(index) = self.selected
        {
            self.delete(ui.ctx(), index, build_path);
        }
        let mut opened = None;
        let frame = list::frame(list.has_focus(ui.ctx()), false).show(ui, |ui| {
            ui.set_width(446.0);
            egui::ScrollArea::vertical().min_scrolled_height(100.0).max_height(100.0).auto_shrink([false, false]).show(ui, |ui| {
                for (index, folder) in folders.iter().enumerate() {
                    let response = ui.add(egui::Button::selectable(self.selected == Some(index), folder).min_size(egui::vec2(ui.available_width(), 16.0)));
                    list.row(&response, index);
                    if response.clicked() {
                        self.selected = Some(index);
                    }
                    if response.double_clicked() {
                        opened = Some(format!("{}{folder}/", self.sub_path));
                    }
                }
            });
        });
        list.finish(ui, frame.response.rect);
        if let Some(sub_path) = opened {
            self.open(ui.ctx(), sub_path, build_path);
        }
    }

    fn open(&mut self, ctx: &egui::Context, sub_path: String, build_path: &Path) {
        self.sub_path = sub_path;
        self.list_folders(ctx, build_path);
    }

    /// The folders of `sub_path`, sorted as the build list is.
    fn list_folders(&mut self, ctx: &egui::Context, build_path: &Path) {
        let sort_mode = crate::build_list::sort_mode(ctx);
        self.folders = Some(scan_folders(build_path, &self.sub_path, &sort_mode).into_iter().map(|f| f.name).collect());
        self.selected = None;
    }

    /// `FolderListClass:OnSelDelete`.
    fn delete(&mut self, ctx: &egui::Context, index: usize, build_path: &Path) {
        let Some(folder) = self.folders.as_ref().and_then(|f| f.get(index)) else { return };
        let path = join_sub_path(build_path, &self.sub_path).join(folder);
        if !folder_is_empty(&path) {
            self.dialog = Some(Dialog::Message { title: "Delete Folder", text: "The folder is not empty.".into() });
            return;
        }
        if let Err(e) = std::fs::remove_dir(&path) {
            self.dialog = Some(Dialog::Message { title: "Error", text: format!("Couldn't delete '{}': {e}", path.display()) });
            return;
        }
        self.list_folders(ctx, build_path);
    }

    fn dialog_ui(&mut self, ctx: &egui::Context, build_path: &Path) {
        let Some(dialog) = &mut self.dialog else { return };
        match dialog {
            Dialog::NewFolder(name) => {
                let valid = name.chars().any(|c| !c.is_whitespace());
                let mut result = None;
                crate::build_list::modal(ctx, "New Folder", |ui| {
                    ui.label("Enter folder name:");
                    let edit = ui.add(crate::widgets::edit::Edit::singleline(name).width(350.0).limit(100));
                    crate::widgets::popup::default_focus(&edit);
                    ui.horizontal(|ui| {
                        if ui.add_enabled(valid, egui::Button::new("Create")).clicked() || (valid && crate::widgets::popup::enter(ui)) {
                            result = Some(Some(sanitize(name)));
                        }
                        if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                            result = Some(None);
                        }
                    });
                });
                let Some(created) = result else { return };
                self.dialog = None;
                let Some(name) = created else { return };
                let path = join_sub_path(build_path, &self.sub_path).join(&name);
                match std::fs::create_dir(&path) {
                    Ok(()) => self.open(ctx, format!("{}{name}/", self.sub_path), build_path),
                    Err(e) => self.dialog = Some(Dialog::Message { title: "Error", text: format!("Couldn't create '{name}': {e}") }),
                }
            }
            Dialog::Message { title, text } => {
                let mut close = false;
                crate::build_list::modal(ctx, title, |ui| {
                    ui.label(text.as_str());
                    close = ui.button("Ok").clicked() || crate::widgets::popup::enter(ui) || crate::widgets::popup::escape(ui);
                });
                if close {
                    self.dialog = None;
                }
            }
        }
    }
}

/// Characters a file name cannot hold become `-`.
fn sanitize(name: &str) -> String {
    replace(name, "[\\/:%*%?\"<>|%c]", "-")
}
