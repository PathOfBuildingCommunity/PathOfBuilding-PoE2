//! "Manage Loadouts" (`OpenBuildSetManagePopup`, `BuildSetListControl`) and the loadout
//! edits `BuildSetService` runs (`buildMode:NewLoadout`, `CopyLoadout`, `RenameLoadout`,
//! `DeleteLoadout`, `CustomLoadout`).

use eframe::egui::{self, Color32, FontId, Ui};
use pob_build::loadouts::Loadouts;
use pob_build::sections::TreeSpec;
use pob_engine::LATEST_TREE_VERSION;
use pob_tree::PassiveSpec;

use super::reorder::reorder_loadout;
use super::set_active_loadout;
use crate::build::state::BuildState;
use crate::build_list::modal;
use crate::format::colored_job;
use crate::widgets::dropdown::Dropdown;
use crate::widgets::list::{self, List};
use crate::tabs::items::sets as item_sets;
use crate::tabs::set_name::SetName;
use crate::tabs::tree::manage_specs::{copy_tree, row_label};
use crate::tabs::tree::popups::spec_title;

const NEW: &str = "^7New";
const NAME_PROMPT: &str = "Enter name for this loadout:";

#[derive(Default)]
pub struct ManagePopup {
    /// Index into `loadouts.specs`.
    selected: Option<usize>,
    prompt: Option<Prompt>,
    confirm_delete: Option<usize>,
    /// The row labels and the specs they were made from.
    rows: Option<(Vec<TreeSpec>, usize, Vec<String>)>,
    activate: Option<String>,
}

/// `BasicLoadoutPopup` and the custom loadout popup.
enum Prompt {
    New(SetName),
    Rename(String, SetName),
    Copy(String, SetName),
    Custom(Box<Custom>),
}

/// "Create Custom Loadout": the sets to copy, `None` for a new one.
struct Custom {
    name: SetName,
    spec: Option<usize>,
    skill_set: Option<u32>,
    item_set: Option<u32>,
    config_set: Option<u32>,
}

impl ManagePopup {
    /// The loadout a double-click asked for, to activate through the dropdown.
    pub fn take_activate(&mut self) -> Option<String> {
        self.activate.take()
    }

    /// Draws the popup; true once "Done" is pressed. `active` is `activeLoadout`.
    pub fn show(&mut self, ctx: &egui::Context, state: &mut BuildState, loadouts: &mut Loadouts, active: usize) -> bool {
        if self.prompt.is_some() || self.confirm_delete.is_some() {
            self.sub_popups(ctx, state, loadouts, active);
            return false;
        }
        let mut done = false;
        modal(ctx, "Manage Loadouts", |ui| {
            self.buttons(ui, state, loadouts);
            self.list(ui, state, loadouts, active);
            ui.vertical_centered(|ui| done = ui.add_sized([90.0, 20.0], egui::Button::new("Done")).clicked() || crate::widgets::popup::escape(ui));
        });
        done
    }

    fn buttons(&mut self, ui: &mut Ui, state: &BuildState, loadouts: &Loadouts) {
        let selected_title = self.selected.and_then(|i| loadouts.specs.get(i)).map(|spec| title(state, *spec));
        ui.horizontal(|ui| {
            if ui.add_sized([60.0, 18.0], egui::Button::new("New")).clicked() {
                self.prompt = Some(Prompt::New(SetName::new("New Loadout")));
            }
            if ui.add_enabled(selected_title.is_some(), egui::Button::new("Rename").min_size([60.0, 18.0].into())).clicked() {
                self.start_rename(selected_title.clone());
            }
            if ui.add_enabled(selected_title.is_some(), egui::Button::new("Copy").min_size([60.0, 18.0].into())).clicked() {
                let name = selected_title.clone().unwrap_or_default();
                self.prompt = Some(Prompt::Copy(name.clone(), SetName::new(name)));
            }
            let can_delete = self.selected.is_some() && loadouts.specs.len() > 1;
            if ui.add_enabled(can_delete, egui::Button::new("Delete").min_size([60.0, 18.0].into())).clicked() {
                self.confirm_delete = self.selected;
            }
            if ui.add_sized([120.0, 18.0], egui::Button::new("New/Copy Custom")).clicked() {
                self.prompt = Some(Prompt::Custom(Box::new(Custom::from_selection(state, loadouts, selected_title.as_deref()))));
            }
        });
    }

    /// The loadout the open Rename prompt renames.
    #[cfg(test)]
    pub(super) fn renaming(&self) -> Option<&str> {
        match &self.prompt {
            Some(Prompt::Rename(old, _)) => Some(old),
            _ => None,
        }
    }

    #[cfg(test)]
    pub(super) fn select(&mut self, index: usize) {
        self.selected = Some(index);
    }

    /// `OnSelKeyDown` F2: renames the selected loadout.
    pub(super) fn rename_selected(&mut self, state: &BuildState, loadouts: &Loadouts) {
        self.start_rename(self.selected.and_then(|i| loadouts.specs.get(i)).map(|spec| title(state, *spec)));
    }

    fn start_rename(&mut self, title: Option<String>) {
        let Some(title) = title else { return };
        self.prompt = Some(Prompt::Rename(title.clone(), SetName::new(title)));
    }

    /// The loadouts matched by name: a row per tree with its class and points. Dragging a
    /// row moves it (`OnOrderChange`); F2 renames.
    fn list(&mut self, ui: &mut Ui, state: &mut BuildState, loadouts: &mut Loadouts, active: usize) {
        let rows = self.rows(state, loadouts, active);
        let list = List::new(ui, "manage_loadouts");
        let keys = list.keys(ui, self.selected, rows.len());
        if let Some(index) = keys.select {
            self.selected = Some(index);
        }
        if keys.rename {
            self.rename_selected(state, loadouts);
        }
        let mut moved = None;
        let area = list::frame(list.has_focus(ui.ctx()), false).show(ui, |ui| {
            egui::ScrollArea::vertical().min_scrolled_height(200.0).max_height(200.0).show(ui, |ui| {
                ui.set_min_width(380.0);
                for (i, row) in rows.iter().enumerate() {
                    let job = colored_job(row, FontId::proportional(14.0), Color32::WHITE);
                    let response = ui.add(egui::Button::selectable(self.selected == Some(i), job).sense(egui::Sense::click_and_drag()));
                    list.row(&response, i);
                    moved = moved.or(list.reorder_row(ui, &response, i));
                    if response.clicked() || response.drag_started() {
                        self.selected = Some(i);
                    }
                    if response.double_clicked() && i + 1 != active {
                        self.activate = loadouts.list.get(i + 1).cloned();
                    }
                }
            })
        });
        list.finish(ui, area.response.rect);
        if let Some((from, to)) = moved {
            reorder_loadout(state, loadouts, from + 1, to + 1);
            *loadouts = Loadouts::sync(&state.doc, LATEST_TREE_VERSION);
            self.selected = Some(to);
        }
    }

    /// `GetRowValue`, recomputed when the specs change.
    fn rows(&mut self, state: &BuildState, loadouts: &Loadouts, active: usize) -> Vec<String> {
        let current = (&state.doc.tree.specs, active);
        if let Some((specs, cached_active, rows)) = &self.rows
            && (specs, *cached_active) == current
            && rows.len() == loadouts.specs.len()
        {
            return rows.clone();
        }
        let rows: Vec<String> = loadouts.specs.iter().enumerate().map(|(i, spec)| row_label(state, *spec, i + 1 == active)).collect();
        self.rows = Some((state.doc.tree.specs.clone(), active, rows.clone()));
        rows
    }

    fn sub_popups(&mut self, ctx: &egui::Context, state: &mut BuildState, loadouts: &mut Loadouts, active: usize) {
        if let Some(index) = self.confirm_delete {
            let name = loadouts.specs.get(index).map(|spec| title(state, *spec)).unwrap_or_default();
            let mut answer = None;
            modal(ctx, "Delete Loadout", |ui| {
                ui.label(format!("Are you sure you want to delete '{name}'?"));
                ui.horizontal(|ui| {
                    if ui.button("Delete").clicked() || crate::widgets::popup::enter(ui) {
                        answer = Some(true);
                    }
                    if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                        answer = Some(false);
                    }
                });
            });
            let Some(delete) = answer else { return };
            self.confirm_delete = None;
            if delete {
                delete_loadout(state, loadouts, index + 1, active);
                self.selected = None;
            }
            return;
        }
        let Some(prompt) = &mut self.prompt else { return };
        let taken = spec_names(state);
        let accept = |name: &str| !taken.iter().any(|t| t == name);
        let result = match prompt {
            Prompt::New(name) => show_prompt(ctx, "New Loadout", |ui| name.ui_where(ui, NAME_PROMPT, accept)),
            Prompt::Rename(_, name) => show_prompt(ctx, "Rename Loadout", |ui| name.ui_where(ui, NAME_PROMPT, accept)),
            Prompt::Copy(_, name) => show_prompt(ctx, "Copy Loadout", |ui| name.ui_where(ui, NAME_PROMPT, accept)),
            Prompt::Custom(custom) => show_prompt(ctx, "Create Custom Loadout", |ui| custom.ui(ui, state, accept)),
        };
        let Some(save) = result else { return };
        let Some(prompt) = self.prompt.take() else { return };
        if !save {
            return;
        }
        match prompt {
            Prompt::New(name) => new_loadout(state, &name.text),
            Prompt::Rename(old, name) => rename_loadout(state, &old, &name.text),
            Prompt::Copy(from, name) => copy_loadout(state, &from, &name.text),
            Prompt::Custom(custom) => custom.save(state),
        }
        *loadouts = Loadouts::sync(&state.doc, LATEST_TREE_VERSION);
    }
}

impl Custom {
    /// The selected loadout's sets, or new ones without a selection.
    fn from_selection(state: &BuildState, loadouts: &Loadouts, selected: Option<&str>) -> Self {
        let loadout = selected.and_then(|name| loadouts.by_name(&state.doc, name, LATEST_TREE_VERSION));
        let spec = loadout.and_then(|l| l.spec);
        let name = spec.map_or_else(|| "New Loadout".to_string(), |s| title(state, s));
        Custom {
            name: SetName::new(name),
            spec,
            skill_set: loadout.and_then(|l| l.skill_set),
            item_set: loadout.and_then(|l| l.item_set),
            config_set: loadout.and_then(|l| l.config_set),
        }
    }

    fn ui(&mut self, ui: &mut Ui, state: &BuildState, accept: impl Fn(&str) -> bool) -> Option<bool> {
        self.name.edit(ui, NAME_PROMPT);
        let doc = &state.doc;
        let trees: Vec<(usize, String)> = (0..doc.tree.specs.len()).map(|i| (i + 1, spec_title(state, i))).collect();
        set_dropdown(ui, "custom_loadout_tree", "^7Copy from Tree:", &trees, &mut self.spec);
        let skills: Vec<(u32, String)> =
            doc.skills.skill_set_order.iter().filter_map(|id| Some((*id, doc.skills.skill_sets.get(id)?.title.clone().unwrap_or_else(|| "Default".into())))).collect();
        set_dropdown(ui, "custom_loadout_skills", "^7Copy from Skill Set:", &skills, &mut self.skill_set);
        let items: Vec<(u32, String)> = doc.items.item_set_order.iter().filter_map(|id| Some((*id, doc.items.item_sets.get(id)?.title.clone()))).collect();
        set_dropdown(ui, "custom_loadout_items", "^7Copy from Item Set:", &items, &mut self.item_set);
        let configs: Vec<(u32, String)> =
            doc.config.config_set_order.iter().filter_map(|id| Some((*id, doc.config.config_sets.get(id)?.title.clone().unwrap_or_else(|| "Default".into())))).collect();
        set_dropdown(ui, "custom_loadout_config", "^7Copy from Config Set:", &configs, &mut self.config_set);
        self.name.buttons(ui, accept)
    }

    fn save(self, state: &mut BuildState) {
        custom_loadout(state, &self.name.text, self.spec, self.item_set, self.skill_set, self.config_set);
    }
}

/// `buildMode:CustomLoadout`: copies of the given tree and sets, new ones for `None`.
pub(super) fn custom_loadout(state: &mut BuildState, name: &str, spec: Option<usize>, item_set: Option<u32>, skill_set: Option<u32>, config_set: Option<u32>) {
    state.sync_spec_to_doc();
    match spec {
        Some(spec) => copy_tree(state, spec, Some(name)),
        None => new_tree(state, name),
    }
    let doc = &mut state.doc;
    match item_set {
        Some(id) => {
            item_sets::copy_set(&mut doc.items, id, name);
        }
        None => {
            item_sets::new_set(&mut doc.items, name);
        }
    }
    match skill_set {
        Some(id) => doc.skills.copy_skill_set(id, Some(name)),
        None => Some(doc.skills.new_skill_set(None, Some(name))),
    };
    match config_set {
        Some(id) => doc.config.copy_config_set(id, Some(name)),
        None => Some(doc.config.new_config_set(None, Some(name))),
    };
    activate(state, name);
}

fn show_prompt(ctx: &egui::Context, title: &str, add: impl FnOnce(&mut Ui) -> Option<bool>) -> Option<bool> {
    let mut result = None;
    modal(ctx, title, |ui| result = add(ui));
    result
}

/// A "Copy from" dropdown whose first entry is "New".
fn set_dropdown<T: Copy + PartialEq>(ui: &mut Ui, id: &str, label: &str, sets: &[(T, String)], chosen: &mut Option<T>) {
    ui.label(colored_job(label, FontId::proportional(14.0), ui.visuals().text_color()));
    let entries: Vec<&str> = std::iter::once(NEW).chain(sets.iter().map(|(_, t)| t.as_str())).collect();
    let selected = chosen.and_then(|c| sets.iter().position(|(id, _)| *id == c)).map_or(0, |i| i + 1);
    if let Some(index) = Dropdown::new(id).width(350.0).show(ui, Some(selected), &entries).chosen {
        *chosen = index.checked_sub(1).map(|i| sets[i].0);
    }
}

/// `spec.title or "Default"`.
fn title(state: &BuildState, spec: usize) -> String {
    state.doc.tree.specs.get(spec - 1).and_then(|s| s.title.clone()).unwrap_or_else(|| "Default".into())
}

/// `SpecNameLookup`: the tree list's names, which a new loadout name may not repeat.
pub(super) fn spec_names(state: &BuildState) -> Vec<String> {
    (0..state.doc.tree.specs.len()).map(|i| spec_title(state, i)).collect()
}

/// `SetActiveLoadout(GetLoadoutByName(name))` over freshly synced loadouts.
fn activate(state: &mut BuildState, name: &str) {
    let loadouts = Loadouts::sync(&state.doc, LATEST_TREE_VERSION);
    if let Some(loadout) = loadouts.by_name(&state.doc, name, LATEST_TREE_VERSION) {
        set_active_loadout(state, loadout);
    }
}

/// A tree of the latest version named `name`, appended to the list.
fn new_tree(state: &mut BuildState, name: &str) {
    let Ok(tree) = pob_engine::passive_tree(LATEST_TREE_VERSION) else { return };
    let mut spec = PassiveSpec::new(tree, state.spec().ctx.clone());
    spec.title = Some(name.to_string());
    state.append_spec(&spec);
}

/// `buildMode:NewLoadout`: an empty tree and new item, skill and config sets.
pub(super) fn new_loadout(state: &mut BuildState, name: &str) {
    state.sync_spec_to_doc();
    new_tree(state, name);
    let doc = &mut state.doc;
    item_sets::new_set(&mut doc.items, name);
    doc.skills.new_skill_set(None, Some(name));
    doc.config.new_config_set(None, Some(name));
    activate(state, name);
}

/// `buildMode:CopyLoadout`: copies of the loadout's tree and sets.
pub(super) fn copy_loadout(state: &mut BuildState, from: &str, name: &str) {
    let loadouts = Loadouts::sync(&state.doc, LATEST_TREE_VERSION);
    let Some(loadout) = loadouts.by_name(&state.doc, from, LATEST_TREE_VERSION) else { return };
    let Some(spec) = loadout.spec else { return };
    state.sync_spec_to_doc();
    copy_tree(state, spec, Some(name));
    let doc = &mut state.doc;
    item_sets::copy_set(&mut doc.items, loadout.item_set.unwrap_or(1), name);
    doc.skills.copy_skill_set(loadout.skill_set.unwrap_or(1), Some(name));
    doc.config.copy_config_set(loadout.config_set.unwrap_or(1), Some(name));
    activate(state, name);
}

/// `buildMode:RenameLoadout`: renames the tree and every set of the loadout.
pub(super) fn rename_loadout(state: &mut BuildState, old: &str, new: &str) {
    let loadouts = Loadouts::sync(&state.doc, LATEST_TREE_VERSION);
    let Some(loadout) = loadouts.by_name(&state.doc, old, LATEST_TREE_VERSION) else { return };
    if let Some(spec) = loadout.spec {
        if spec as f64 == state.doc.tree.active_spec {
            state.spec_mut().title = Some(new.to_string());
        }
        if let Some(saved) = state.doc.tree.specs.get_mut(spec - 1) {
            saved.title = Some(new.to_string());
        }
    }
    let doc = &mut state.doc;
    if let Some(id) = loadout.item_set {
        item_sets::rename_set(&mut doc.items, id, new);
    }
    if let Some(id) = loadout.skill_set {
        doc.skills.rename_skill_set(id, new);
    }
    if let Some(id) = loadout.config_set {
        doc.config.rename_config_set(id, new);
    }
    state.unsaved = true;
}

/// `BuildSetService:DeleteLoadout`: deletes the loadout at `index`, then activates the
/// loadout before it (or after it, for the first) when it was the active one, else the
/// active one. `index` and `active` are 1-based in `loadouts.specs`.
pub(super) fn delete_loadout(state: &mut BuildState, loadouts: &mut Loadouts, index: usize, active: usize) {
    let next_index = match index == active {
        true if index > 1 => index - 1,
        true => index + 1,
        false => active.max(1),
    };
    let name_of = |i: usize| loadouts.specs.get(i.wrapping_sub(1)).map(|spec| title(state, *spec));
    let (Some(name), next) = (name_of(index), name_of(next_index).unwrap_or_else(|| "Default".into())) else { return };
    delete_named_loadout(state, &name, &next);
    *loadouts = Loadouts::sync(&state.doc, LATEST_TREE_VERSION);
}

/// `buildMode:DeleteLoadout`: removes the loadout's tree, and its sets where more than one is
/// left, then activates `next`.
pub(super) fn delete_named_loadout(state: &mut BuildState, name: &str, next: &str) {
    let Some(loadout) = Loadouts::sync(&state.doc, LATEST_TREE_VERSION).by_name(&state.doc, name, LATEST_TREE_VERSION) else { return };
    state.sync_spec_to_doc();
    let doc = &mut state.doc;
    if let Some(id) = loadout.item_set {
        item_sets::delete_set(&mut doc.items, id);
    }
    if let Some(id) = loadout.skill_set.filter(|_| doc.skills.skill_set_order.len() > 1)
        && let Some(order) = doc.skills.skill_set_order.iter().position(|s| *s == id)
    {
        doc.skills.delete_skill_set(id, order);
        doc.skills.set_active_skill_set(None);
    }
    if let Some(id) = loadout.config_set.filter(|_| doc.config.config_set_order.len() > 1)
        && let Some(order) = doc.config.config_set_order.iter().position(|s| *s == id)
    {
        doc.config.delete_config_set(id, order);
        doc.config.set_active_config_set(None);
    }
    if let Some(spec) = loadout.spec {
        state.remove_saved_spec(spec);
    }
    state.unsaved = true;
    state.doc.build_config_mod_list(None);
    // The live tree and skills may belong to what was removed, so they are reloaded before
    // the next loadout's switch writes them back.
    state.reload();
    activate(state, next);
}
