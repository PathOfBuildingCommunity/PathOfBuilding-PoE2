//! Skill sets: the "Skill set:" selector and the "Manage Skill Sets" popup
//! (`SkillSetListControl.lua`, `SkillsSetService.lua`).

use eframe::egui::{self, Ui};

use pob_engine::doc_sync::load_active_set;
use crate::build::state::BuildState;
use crate::format::colored_job;
use crate::tabs::set_name::SetName;
use crate::widgets::list::{self, List};

/// A skill set change; each ends with the set made active where the Lua does so.
pub enum SetAction {
    Activate(u32),
    New(String),
    Copy(u32, String),
    Rename(u32, String),
    Delete(u32),
    /// `OnOrderChange`: the row at `from` dropped so it ends at `to`.
    Move(usize, usize),
}

/// The name dialog of the manage popup.
struct NameDialog {
    title: &'static str,
    target: Option<u32>,
    name: SetName,
}

#[derive(Default)]
pub struct SetsState {
    manage_open: bool,
    selected: Option<u32>,
    dialog: Option<NameDialog>,
    confirm_delete: Option<u32>,
}

impl SetsState {
    /// The selector row. Returns a change to apply.
    pub fn selector(&mut self, ui: &mut Ui, build: &BuildState) -> Option<SetAction> {
        let skills = &build.doc.skills;
        let mut action = None;
        ui.horizontal(|ui| {
            ui.label("Skill set:");
            let title = |id: u32| skills.skill_sets.get(&id).and_then(|s| s.title.clone()).unwrap_or_else(|| "Default".into());
            let titles: Vec<String> = skills.skill_set_order.iter().map(|id| title(*id)).collect();
            let selected = skills.skill_set_order.iter().position(|id| *id == skills.active_skill_set_id);
            ui.add_enabled_ui(skills.skill_set_order.len() > 1, |ui| {
                let chosen = crate::widgets::dropdown::Dropdown::new("skill_set_select").width(210.0).fit_entries().show(ui, selected, &titles).chosen.map(|i| skills.skill_set_order[i]);
                if let Some(id) = chosen.filter(|id| *id != skills.active_skill_set_id) {
                    action = Some(SetAction::Activate(id));
                }
            });
            if ui.button("Manage...").clicked() {
                self.manage_open = true;
            }
        });
        action
    }

    /// The manage popup and its dialogs.
    pub fn popups(&mut self, ctx: &egui::Context, build: &BuildState) -> Option<SetAction> {
        let mut action = None;
        if self.manage_open {
            let mut open = true;
            crate::build_list::modal(ctx, "Manage Skill Sets", |ui| {
                action = self.manage_list(ui, build);
                ui.vertical_centered(|ui| {
                    if ui.button("Done").clicked() || crate::widgets::popup::escape(ui) {
                        open = false;
                    }
                });
            });
            self.manage_open = open;
        }
        if let Some(a) = self.name_dialog(ctx) {
            action = Some(a);
        }
        if let Some(id) = self.confirm_delete {
            let title = build.doc.skills.skill_sets.get(&id).and_then(|s| s.title.clone()).unwrap_or_else(|| "Default".into());
            crate::build_list::modal(ctx, "Delete Skill Set", |ui| {
                ui.label(format!("Are you sure you want to delete '{title}'?"));
                ui.horizontal(|ui| {
                    if ui.button("Delete").clicked() || crate::widgets::popup::enter(ui) {
                        action = Some(SetAction::Delete(id));
                        self.confirm_delete = None;
                        self.selected = None;
                    }
                    if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                        self.confirm_delete = None;
                    }
                });
            });
        }
        action
    }

    fn manage_list(&mut self, ui: &mut Ui, build: &BuildState) -> Option<SetAction> {
        let skills = &build.doc.skills;
        let mut action = None;
        ui.set_width(350.0);
        ui.horizontal(|ui| {
            let selected = self.selected.filter(|id| skills.skill_sets.contains_key(id));
            if ui.add_enabled(selected.is_some(), egui::Button::new("Copy")).clicked() {
                self.open_dialog("Copy Skill Set", selected, build);
            }
            if ui.add_enabled(selected.is_some() && skills.skill_set_order.len() > 1, egui::Button::new("Delete")).clicked() {
                self.confirm_delete = selected;
            }
            if ui.button("New").clicked() {
                self.dialog = Some(NameDialog { title: "Create Skill Set", target: None, name: SetName::new("New Skill Set") });
            }
            if ui.add_enabled(selected.is_some(), egui::Button::new("Rename")).clicked() {
                self.open_dialog("Rename Skill Set", selected, build);
            }
        });
        let order = &skills.skill_set_order;
        let list = List::new(ui, "skill_sets");
        let selected_index = self.selected.and_then(|id| order.iter().position(|s| *s == id));
        let keys = list.keys(ui, selected_index, order.len());
        if let Some(index) = keys.select {
            self.selected = Some(order[index]);
        }
        if let Some(id) = self.selected {
            if keys.rename {
                self.open_dialog("Rename Skill Set", Some(id), build);
            }
            if keys.delete && order.len() > 1 {
                self.confirm_delete = Some(id);
            }
        }
        let area = list::frame(list.has_focus(ui.ctx()), false).show(ui, |ui| {
            egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                for (index, id) in order.iter().enumerate() {
                    let Some(set) = skills.skill_sets.get(id) else { continue };
                    let current = if *id == skills.active_skill_set_id { "  ^9(Current)" } else { "" };
                    let text = format!("{}{current}", set.title.as_deref().unwrap_or("Default"));
                    let job = colored_job(&text, egui::TextStyle::Body.resolve(ui.style()), ui.visuals().text_color());
                    let response = ui.add(egui::Button::selectable(self.selected == Some(*id), job).sense(egui::Sense::click_and_drag()));
                    list.row(&response, index);
                    if let Some((from, to)) = list.reorder_row(ui, &response, index) {
                        action = Some(SetAction::Move(from, to));
                    }
                    if response.clicked() || response.drag_started() {
                        self.selected = Some(*id);
                    }
                    if response.double_clicked() && *id != skills.active_skill_set_id {
                        action = Some(SetAction::Activate(*id));
                    }
                }
            });
        });
        list.finish(ui, area.response.rect);
        action
    }

    fn open_dialog(&mut self, title: &'static str, target: Option<u32>, build: &BuildState) {
        let name = target.and_then(|id| build.doc.skills.skill_sets.get(&id)).and_then(|s| s.title.clone()).unwrap_or_else(|| "Default".into());
        self.dialog = Some(NameDialog { title, target, name: SetName::new(name) });
    }

    fn name_dialog(&mut self, ctx: &egui::Context) -> Option<SetAction> {
        let dialog = self.dialog.as_mut()?;
        let mut result = None;
        let prompt = if dialog.target.is_none() { "Enter name for new skill set:" } else { "Enter name for this skill set:" };
        crate::build_list::modal(ctx, dialog.title, |ui| result = dialog.name.ui(ui, prompt));
        let name = dialog.name.text.clone();
        let action = (result == Some(true)).then(|| match (dialog.title, dialog.target) {
            ("Copy Skill Set", Some(id)) => SetAction::Copy(id, name),
            (_, Some(id)) => SetAction::Rename(id, name),
            (_, None) => SetAction::New(name),
        });
        if result.is_some() {
            self.dialog = None;
        }
        action
    }
}

/// Applies a skill set change to the document and the live groups (`SkillsSetService`).
/// Returns whether the active set changed, or `None` when nothing changed (deleting the
/// last set).
pub fn apply(build: &mut BuildState, action: SetAction) -> Option<bool> {
    build.skills_link.write_to_doc(&build.calc, &mut build.doc);
    let skills = &mut build.doc.skills;
    let active = match action {
        SetAction::Activate(id) => Some(id),
        SetAction::New(name) => Some(skills.new_skill_set(None, Some(&name))),
        SetAction::Copy(id, name) => skills.copy_skill_set(id, Some(&name)),
        SetAction::Rename(id, name) => {
            skills.rename_skill_set(id, &name);
            None
        }
        SetAction::Move(from, to) => {
            list::apply_reorder(&mut skills.skill_set_order, from, to);
            None
        }
        SetAction::Delete(id) => {
            let index = skills.skill_set_order.iter().position(|s| *s == id)?;
            if skills.skill_set_order.len() < 2 {
                return None;
            }
            skills.delete_skill_set(id, index);
            (id == skills.active_skill_set_id).then(|| skills.skill_set_order[index.saturating_sub(1).min(skills.skill_set_order.len() - 1)])
        }
    };
    let Some(id) = active else {
        build.unsaved = true;
        return Some(false);
    };
    build.doc.skills.set_active_skill_set(Some(id));
    load_active_set(&mut build.skills_link, &build.calc, &build.doc);
    build.modified();
    Some(true)
}
