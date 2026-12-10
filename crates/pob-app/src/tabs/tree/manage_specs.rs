//! "Manage Passive Trees" (`PassiveSpecListControl`): the tree list with Copy, Delete, New
//! and Rename, the name prompt and the delete confirmation. Double-click activates a tree,
//! F2 renames it, Delete asks to delete it and dragging a row reorders the list.

use eframe::egui::{self, Color32, FontId, Ui};
use pob_engine::LATEST_TREE_VERSION;
use pob_tree::PassiveSpec;

use crate::build::state::BuildState;
use crate::build_list::modal;
use crate::format::colored_job;
use crate::tabs::set_name::SetName;
use crate::tabs::tree::popups::spec_title;
use crate::widgets::list::{self, List};

#[derive(Default)]
pub struct ManageSpecs {
    /// 0-based index into `doc.tree.specs`.
    selected: Option<usize>,
    dialog: Option<Dialog>,
}

enum Dialog {
    Name { action: NameAction, name: SetName },
    ConfirmDelete(usize),
}

#[derive(Clone, Copy)]
enum NameAction {
    New,
    Copy(usize),
    Rename(usize),
}

impl ManageSpecs {
    /// Draws the popup; false once "Done" closes it.
    pub fn show(&mut self, ctx: &egui::Context, build: &mut BuildState) -> bool {
        if self.dialog.is_some() {
            self.dialog_ui(ctx, build);
            return true;
        }
        let mut open = true;
        modal(ctx, "Manage Passive Trees", |ui| {
            ui.set_width(350.0);
            self.buttons(ui, build);
            self.list(ui, build);
            ui.vertical_centered(|ui| {
                if ui.button("Done").clicked() || crate::widgets::popup::escape(ui) {
                    open = false;
                }
            });
        });
        open
    }

    fn buttons(&mut self, ui: &mut Ui, build: &BuildState) {
        let count = build.doc.tree.specs.len();
        let selected = self.selected.filter(|i| *i < count);
        ui.horizontal(|ui| {
            if ui.add_enabled(selected.is_some(), egui::Button::new("Copy").min_size([60.0, 18.0].into())).clicked()
                && let Some(i) = selected
            {
                self.name_dialog(NameAction::Copy(i), title(build, i));
            }
            if ui.add_enabled(selected.is_some() && count > 1, egui::Button::new("Delete").min_size([60.0, 18.0].into())).clicked() {
                self.dialog = selected.map(Dialog::ConfirmDelete);
            }
            ui.add_space(ui.available_width() - 128.0);
            if ui.add_sized([60.0, 18.0], egui::Button::new("New")).clicked() {
                self.name_dialog(NameAction::New, "New Tree".into());
            }
            if ui.add_enabled(selected.is_some(), egui::Button::new("Rename").min_size([60.0, 18.0].into())).clicked()
                && let Some(i) = selected
            {
                self.name_dialog(NameAction::Rename(i), title(build, i));
            }
        });
    }

    fn list(&mut self, ui: &mut Ui, build: &mut BuildState) {
        let count = build.doc.tree.specs.len();
        let active = build.doc.tree.active_spec as usize;
        let list = List::new(ui, "manage_specs");
        let keys = list.keys(ui, self.selected, count);
        if let Some(index) = keys.select {
            self.selected = Some(index);
        }
        if let Some(i) = self.selected.filter(|i| *i < count) {
            if keys.rename {
                self.name_dialog(NameAction::Rename(i), title(build, i));
            }
            if keys.delete && count > 1 {
                self.dialog = Some(Dialog::ConfirmDelete(i));
            }
        }
        let mut moved = None;
        let mut activate = None;
        let area = list::frame(list.has_focus(ui.ctx()), false).show(ui, |ui| {
            egui::ScrollArea::vertical().min_scrolled_height(200.0).max_height(200.0).show(ui, |ui| {
                ui.set_min_width(340.0);
                for i in 0..count {
                    let job = colored_job(&row_label(build, i + 1, i + 1 == active), FontId::proportional(14.0), Color32::WHITE);
                    let response = ui.add(egui::Button::selectable(self.selected == Some(i), job).sense(egui::Sense::click_and_drag()));
                    list.row(&response, i);
                    moved = moved.or(list.reorder_row(ui, &response, i));
                    if response.clicked() || response.drag_started() {
                        self.selected = Some(i);
                    }
                    if response.double_clicked() && i + 1 != active {
                        activate = Some(i + 1);
                    }
                }
            });
        });
        list.finish(ui, area.response.rect);
        if let Some(index) = activate {
            build.switch_spec(index);
        }
        if let Some((from, to)) = moved {
            move_spec(build, from, to);
            self.selected = Some(to);
        }
    }

    fn name_dialog(&mut self, action: NameAction, name: String) {
        self.dialog = Some(Dialog::Name { action, name: SetName::new(name) });
    }

    fn dialog_ui(&mut self, ctx: &egui::Context, build: &mut BuildState) {
        let Some(dialog) = &mut self.dialog else { return };
        match dialog {
            Dialog::Name { action, name } => {
                let action = *action;
                let popup_title = match action {
                    NameAction::New => "New Tree",
                    NameAction::Copy(_) => "Copy Tree",
                    NameAction::Rename(_) => "Rename Tree",
                };
                let mut result = None;
                modal(ctx, popup_title, |ui| result = name.ui(ui, "Enter name for this passive tree:"));
                let text = name.text.clone();
                if result.is_some() {
                    self.dialog = None;
                }
                if result == Some(true) {
                    self.apply_name(build, action, &text);
                }
            }
            Dialog::ConfirmDelete(index) => {
                let index = *index;
                let mut result = None;
                modal(ctx, "Delete Tree", |ui| {
                    ui.label(format!("Are you sure you want to delete '{}'?", title(build, index)));
                    ui.horizontal(|ui| {
                        if ui.button("Delete").clicked() || crate::widgets::popup::enter(ui) {
                            result = Some(true);
                        }
                        if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                            result = Some(false);
                        }
                    });
                });
                if result.is_some() {
                    self.dialog = None;
                }
                if result == Some(true) {
                    delete_spec(build, index);
                    self.selected = None;
                }
            }
        }
    }

    /// New and Copy add the tree at the end and select it; Rename retitles it.
    fn apply_name(&mut self, build: &mut BuildState, action: NameAction, name: &str) {
        match action {
            NameAction::New => {
                new_tree(build, name);
                self.selected = Some(build.doc.tree.specs.len() - 1);
            }
            NameAction::Copy(i) => {
                build.sync_spec_to_doc();
                copy_tree(build, i + 1, Some(name));
                self.selected = Some(build.doc.tree.specs.len() - 1);
            }
            NameAction::Rename(i) => {
                if i + 1 == build.doc.tree.active_spec as usize {
                    build.spec_mut().title = Some(name.to_string());
                }
                build.doc.tree.specs[i].title = Some(name.to_string());
                build.unsaved = true;
            }
        }
    }
}

/// `GetRowValue`: the tree's name, class and used points, and whether it is the active one
/// (`spec` is 1-based).
pub fn row_label(state: &BuildState, spec: usize, current: bool) -> String {
    let name = spec_title(state, spec - 1);
    let loaded = state.doc.tree.specs.get(spec - 1).and_then(|s| pob_engine::load_saved_spec(s).ok());
    let details = loaded.map_or_else(String::new, |s| {
        let class = if s.cur_ascend_class_name != "None" { &s.cur_ascend_class_name } else { &s.cur_class_name };
        format!(" ({class}, {} points)", s.count_alloc_nodes().used)
    });
    format!("{name}{details}{}", if current { "  ^9(Current)" } else { "" })
}

/// `TreeTab:CopyTree`: the spec (1-based) with its allocations and jewels under a new name
/// (by default its own title with " (Copy)"), added at the end.
pub fn copy_tree(state: &mut BuildState, spec: usize, name: Option<&str>) {
    let Some(mut copy) = state.doc.tree.specs.get(spec - 1).cloned() else { return };
    let default_title = format!("{} (Copy)", copy.title.as_deref().unwrap_or("Default"));
    copy.title = Some(name.map_or(default_title, str::to_string));
    state.doc.tree.specs.push(copy);
    state.unsaved = true;
}

fn title(build: &BuildState, index: usize) -> String {
    build.doc.tree.specs.get(index).and_then(|s| s.title.clone()).unwrap_or_else(|| "Default".into())
}

/// The New button: a latest-version tree with the current class and ascendancies.
fn new_tree(build: &mut BuildState, name: &str) {
    let Ok(tree) = pob_engine::passive_tree(LATEST_TREE_VERSION) else { return };
    let mut spec = PassiveSpec::new(tree, build.spec().ctx.clone());
    let (class, ascend, secondary) = {
        let current = build.spec();
        (current.cur_class_id, current.cur_ascend_class_id, current.cur_secondary_ascend_class_id)
    };
    if let Some(class) = class {
        spec.select_class(class);
    }
    if let Some(ascend) = ascend {
        spec.select_ascend_class(ascend);
    }
    spec.select_secondary_ascend_class(secondary);
    spec.title = Some(name.to_string());
    build.append_spec(&spec);
}

/// `OnSelDelete`: deleting the active tree activates the one before it.
fn delete_spec(build: &mut BuildState, index: usize) {
    let active = build.doc.tree.active_spec as usize;
    build.sync_spec_to_doc();
    build.remove_saved_spec(index + 1);
    if index + 1 == active {
        build.select_spec((index).max(1));
    }
    build.reload();
}

/// `OnOrderChange`: the active tree stays active wherever it moved.
fn move_spec(build: &mut BuildState, from: usize, to: usize) {
    build.sync_spec_to_doc();
    let active = build.doc.tree.active_spec as usize;
    let mut order: Vec<usize> = (1..=build.doc.tree.specs.len()).collect();
    list::apply_reorder(&mut order, from, to);
    list::apply_reorder(&mut build.doc.tree.specs, from, to);
    build.doc.tree.active_spec = order.iter().position(|i| *i == active).map_or(1, |p| p + 1) as f64;
    build.unsaved = true;
    build.reload();
}
