//! "Manage Config Sets" (`ConfigSetListControl`): the set list with New, Copy, Rename and
//! Delete, the name prompts and the delete confirmation. Double-click activates a set, F2
//! renames it, Delete asks to delete it and dragging a row reorders the list.

use eframe::egui::{self, Ui};

use super::edit::{self, ConfigUndo};
use crate::build::state::BuildState;
use crate::build_list::modal;
use crate::format::colored_job;
use crate::tabs::set_name::SetName;
use crate::widgets::list::{self, List};

#[derive(Default)]
pub struct ManagePopup {
    /// The selected row (0-based index into the display order).
    selected: Option<usize>,
    dialog: Option<Dialog>,
}

enum Dialog {
    Name { action: NameAction, name: SetName },
    ConfirmDelete { id: u32, index: usize, title: String },
}

#[derive(Clone, Copy)]
enum NameAction {
    New,
    Copy(u32),
    Rename(u32),
}

impl ManagePopup {
    /// Draws the popup; returns `false` once it is closed.
    pub fn show(&mut self, ctx: &egui::Context, build: &mut BuildState, undo: &mut ConfigUndo) -> bool {
        if let Some(dialog) = &mut self.dialog {
            if let Some(done) = dialog_ui(ctx, dialog, build, undo) {
                if done {
                    self.selected = None;
                }
                self.dialog = None;
            }
            return true;
        }
        let mut open = true;
        modal(ctx, "Manage Config Sets", |ui| {
            ui.set_width(350.0);
            self.buttons(ui, build);
            self.list(ui, build, undo);
            ui.vertical_centered(|ui| {
                if ui.button("Done").clicked() || crate::widgets::popup::escape(ui) {
                    open = false;
                }
            });
        });
        open
    }

    fn buttons(&mut self, ui: &mut Ui, build: &BuildState) {
        let config = &build.doc.config;
        let selected = self.selected.and_then(|i| config.config_set_order.get(i).copied());
        ui.horizontal(|ui| {
            if ui.add_enabled(selected.is_some(), egui::Button::new("Copy")).clicked()
                && let Some(id) = selected
            {
                self.dialog = Some(Dialog::Name { action: NameAction::Copy(id), name: SetName::new(set_title(build, id)) });
            }
            let deletable = selected.is_some() && config.config_set_order.len() > 1;
            if ui.add_enabled(deletable, egui::Button::new("Delete")).clicked()
                && let (Some(id), Some(index)) = (selected, self.selected)
            {
                self.dialog = Some(Dialog::ConfirmDelete { id, index, title: set_title(build, id) });
            }
            ui.add_space(ui.available_width() - 130.0);
            if ui.button("New").clicked() {
                self.dialog = Some(Dialog::Name { action: NameAction::New, name: SetName::new("New Config Set") });
            }
            if ui.add_enabled(selected.is_some(), egui::Button::new("Rename")).clicked()
                && let Some(id) = selected
            {
                self.dialog = Some(Dialog::Name { action: NameAction::Rename(id), name: SetName::new(set_title(build, id)) });
            }
        });
    }

    fn list(&mut self, ui: &mut Ui, build: &mut BuildState, undo: &mut ConfigUndo) {
        let order = build.doc.config.config_set_order.clone();
        let list = List::new(ui, "config_sets");
        let keys = list.keys(ui, self.selected, order.len());
        if let Some(index) = keys.select {
            self.selected = Some(index);
        }
        if let Some((index, &id)) = self.selected.and_then(|i| order.get(i).map(|id| (i, id))) {
            if keys.rename {
                self.dialog = Some(Dialog::Name { action: NameAction::Rename(id), name: SetName::new(set_title(build, id)) });
            }
            if keys.delete && order.len() > 1 {
                self.dialog = Some(Dialog::ConfirmDelete { id, index, title: set_title(build, id) });
            }
        }
        let mut moved = None;
        let area = list::frame(list.has_focus(ui.ctx()), false).show(ui, |ui| {
            ui.set_min_height(200.0);
            egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                for (index, id) in order.iter().enumerate() {
                    let mut text = set_title(build, *id);
                    if *id == build.doc.config.active_config_set_id {
                        text.push_str("  ^9(Current)");
                    }
                    let job = colored_job(&format!("^7{text}"), egui::FontId::proportional(14.0), egui::Color32::WHITE);
                    let row = ui.add(egui::Button::selectable(self.selected == Some(index), job).sense(egui::Sense::click_and_drag()));
                    list.row(&row, index);
                    moved = moved.or(list.reorder_row(ui, &row, index));
                    if row.clicked() || row.drag_started() {
                        self.selected = Some(index);
                    }
                    if row.double_clicked() && *id != build.doc.config.active_config_set_id {
                        edit::switch_set(build, undo, *id);
                    }
                }
            });
        });
        list.finish(ui, area.response.rect);
        if let Some((from, to)) = moved {
            edit::move_set(build, from, to);
            self.selected = Some(to);
        }
    }
}

/// Draws a name prompt or the delete confirmation; `Some(true)` when it acted, `Some(false)`
/// when it was cancelled.
fn dialog_ui(ctx: &egui::Context, dialog: &mut Dialog, build: &mut BuildState, undo: &mut ConfigUndo) -> Option<bool> {
    let mut result = None;
    match dialog {
        Dialog::Name { action, name } => {
            let (title, prompt) = match action {
                NameAction::New => ("Create Config Set", "Enter name for new config set:"),
                NameAction::Copy(_) => ("Copy Config Set", "Enter name for this config set:"),
                NameAction::Rename(_) => ("Rename Config Set", "Enter name for this config set:"),
            };
            modal(ctx, title, |ui| result = name.ui(ui, prompt));
            if result == Some(true) {
                apply_name(*action, &name.text, build, undo);
            }
        }
        Dialog::ConfirmDelete { id, index, title } => {
            modal(ctx, "Delete Config Set", |ui| {
                ui.label(format!("Are you sure you want to delete '{title}'?"));
                ui.horizontal(|ui| {
                    if ui.button("Delete").clicked() || crate::widgets::popup::enter(ui) {
                        edit::delete_set(build, undo, *id, *index);
                        result = Some(true);
                    }
                    if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                        result = Some(false);
                    }
                });
            });
        }
    }
    result
}

fn apply_name(action: NameAction, text: &str, build: &mut BuildState, undo: &mut ConfigUndo) {
    match action {
        NameAction::New => edit::new_set(build, undo, text),
        NameAction::Copy(id) => edit::copy_set(build, undo, id, text),
        NameAction::Rename(id) => edit::rename_set(build, undo, id, text),
    }
}

/// `configSet.title or "Default"`.
pub fn set_title(build: &BuildState, id: u32) -> String {
    build.doc.config.config_sets.get(&id).and_then(|s| s.title.clone()).unwrap_or_else(|| "Default".into())
}
