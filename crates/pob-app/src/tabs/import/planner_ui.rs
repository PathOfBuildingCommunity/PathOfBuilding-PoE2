//! The "Export to in-game build planner" section.

use eframe::egui::{self, Ui};

use super::label;
use super::planner::loadouts::{self, LoadoutExport};
use super::planner::{self, Metadata, Selection, paths};
use crate::build::state::BuildState;
use crate::widgets::dropdown::Dropdown;

const NAME_PLACEHOLDER: &str = "Unnamed Build";
const AUTHOR_PLACEHOLDER: &str = "Author";

pub struct PlannerExport {
    name: String,
    author: String,
    description: String,
    spec_index: usize,
    skill_set_id: Option<u32>,
    item_set_id: Option<u32>,
    path: String,
    show_path: bool,
    message: Option<(String, String)>,
    confirm_overwrite: bool,
    /// "Export All Loadouts" waiting on the overwrite prompt: the loadouts and the files
    /// that already exist.
    confirm_all: Option<(Vec<LoadoutExport>, Vec<String>)>,
    /// The tree, skill and item sets the pickers were last reset for.
    sets: Vec<String>,
}

impl PlannerExport {
    pub fn new(build: &BuildState) -> Self {
        let mut export = Self {
            name: String::new(),
            author: String::new(),
            description: String::new(),
            spec_index: 1,
            skill_set_id: None,
            item_set_id: None,
            path: String::new(),
            show_path: false,
            message: None,
            confirm_overwrite: false,
            confirm_all: None,
            sets: Vec::new(),
        };
        export.update_path(build, None);
        export.refresh_sets(build);
        export
    }

    /// `RefreshBuildPlannerSets`: when the build's sets change (`SyncLoadouts`), each picker
    /// goes back to the first set.
    pub(super) fn refresh_sets(&mut self, build: &BuildState) {
        let sets = set_titles(build);
        if sets == self.sets {
            return;
        }
        self.sets = sets;
        let doc = &build.doc;
        self.spec_index = 1;
        self.skill_set_id = doc.skills.skill_set_order.first().copied();
        self.item_set_id = doc.items.item_set_order.first().copied();
        let folder = self.path.clone();
        self.update_path(build, Some(&folder));
    }

    /// `GetBuildPlannerMetadata`: the fields, or their placeholders when empty.
    fn metadata(&self, build: &BuildState) -> Metadata {
        let or = |text: &str, placeholder: &str| if text.is_empty() { placeholder.to_string() } else { text.to_string() };
        Metadata {
            name: or(&self.name, NAME_PLACEHOLDER),
            author: or(&self.author, AUTHOR_PLACEHOLDER),
            description: self.description.clone(),
            use_generated_item_text: build.doc.import.use_generated_item_text,
        }
    }

    fn selection(&self, build: &BuildState) -> Selection {
        Selection {
            spec_index: self.spec_index,
            skill_set_id: self.skill_set_id.unwrap_or(build.doc.skills.active_skill_set_id),
            item_set_id: self.item_set_id.unwrap_or(build.doc.items.active_item_set_id),
        }
    }

    /// `updateBuildPlannerPath`: the file name follows the build name and tree version.
    fn update_path(&mut self, build: &BuildState, folder_of: Option<&str>) {
        let name = if self.name.is_empty() { NAME_PLACEHOLDER } else { &self.name };
        self.path = paths::build_path(name, planner::spec_tree_version(&build.doc, self.spec_index), folder_of);
    }

    pub fn ui(&mut self, ui: &mut Ui, build: &mut BuildState) {
        label(ui, "^7Save this build as a .build file the in-game build planner can load.");
        label(ui, "^8Each file holds one passive tree, one skill set and one item set.");
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let name = ui.add(crate::widgets::edit::Edit::singleline(&mut self.name).prompt("Build name").placeholder(NAME_PLACEHOLDER).width(200.0));
            if name.changed() {
                let folder = self.path.clone();
                self.update_path(build, Some(&folder));
            }
            ui.add(crate::widgets::edit::Edit::singleline(&mut self.author).prompt("Author name").placeholder(AUTHOR_PLACEHOLDER).width(200.0));
        });
        self.refresh_sets(build);
        self.set_pickers(ui, build);
        let mut generated = build.doc.import.use_generated_item_text;
        let checkbox = ui
            .checkbox(&mut generated, "Generated text for empty item notes")
            .on_hover_text("For items without a note, generate a note that contains the current mods, item name and item base");
        if checkbox.changed() {
            set_generated_item_text(build, generated);
        }
        label(ui, "^7Description:");
        ui.add(crate::widgets::edit::Edit::multiline(&mut self.description, 4).width(560.0));
        if self.show_path {
            ui.add(crate::widgets::edit::Edit::singleline(&mut self.path).prompt("Path").limit(260).width(560.0));
        } else {
            label(ui, &format!("^8Save location: {}", paths::display_path(&self.path)));
        }
        ui.horizontal(|ui| {
            if ui.button("Open Folder").on_hover_text("Open the BuildPlanner export folder.").clicked() {
                let folder = paths::directory(&self.path).unwrap_or_else(|| ".".into());
                if let Err(e) = open_folder(&folder) {
                    self.message = Some(("Error".into(), format!("Couldn't open the folder:\n{}\n\n{e}", self.shown_path(&folder))));
                }
            }
            ui.checkbox(&mut self.show_path, "Show full path").on_hover_text("Reveal the editable absolute save path.");
        });
        let export = ui
            .add_enabled(!self.path.is_empty(), egui::Button::new("Export Selected Sets"))
            .on_hover_text("Writes a single file containing the three sets picked above.");
        if export.clicked() {
            if std::path::Path::new(&self.path).exists() {
                self.confirm_overwrite = true;
            } else {
                self.export(build);
            }
        }
        let export_all = ui
            .add_enabled(!self.path.is_empty(), egui::Button::new("Export All Loadouts"))
            .on_hover_text("Exports one file per loadout. The loadout name is appended to each filename.");
        if export_all.clicked() {
            self.start_export_all(build);
        }
        self.popups(ui, build);
    }

    fn set_pickers(&mut self, ui: &mut Ui, build: &BuildState) {
        let doc = &build.doc;
        ui.horizontal(|ui| {
            for title in ["Tree", "Skill", "Item"] {
                ui.add_sized([180.0, 16.0], egui::Label::new(title));
            }
        });
        ui.horizontal(|ui| {
            let spec_title = |i: usize| doc.tree.specs.get(i).and_then(|s| s.title.clone()).unwrap_or_else(|| "Default".into());
            let spec_titles: Vec<String> = (0..doc.tree.specs.len()).map(spec_title).collect();
            let spec = Dropdown::new("planner_spec").width(180.0).selected_text(spec_title(self.spec_index - 1)).show(ui, Some(self.spec_index - 1), &spec_titles);
            spec.response.on_hover_text("Which passive tree to export");
            if let Some(spec_index) = spec.chosen.map(|i| i + 1).filter(|i| *i != self.spec_index) {
                self.spec_index = spec_index;
                let folder = self.path.clone();
                self.update_path(build, Some(&folder));
            }
            let skill_set = self.skill_set_id.unwrap_or(doc.skills.active_skill_set_id);
            let skill_title = |id: u32| doc.skills.skill_sets.get(&id).and_then(|s| s.title.clone()).unwrap_or_else(|| "Default".into());
            let skill_titles: Vec<String> = doc.skills.skill_set_order.iter().map(|id| skill_title(*id)).collect();
            let selected = doc.skills.skill_set_order.iter().position(|id| *id == skill_set);
            let skills = Dropdown::new("planner_skill_set").width(180.0).selected_text(skill_title(skill_set)).show(ui, selected, &skill_titles);
            skills.response.on_hover_text("Which skill set to export");
            if let Some(i) = skills.chosen {
                self.skill_set_id = Some(doc.skills.skill_set_order[i]);
            }
            let item_set = self.item_set_id.unwrap_or(doc.items.active_item_set_id);
            let item_title = |id: u32| doc.items.item_sets.get(&id).map(|s| s.title.clone()).filter(|t| !t.is_empty()).unwrap_or_else(|| "Default".into());
            let item_titles: Vec<String> = doc.items.item_set_order.iter().map(|id| item_title(*id)).collect();
            let selected = doc.items.item_set_order.iter().position(|id| *id == item_set);
            let items = Dropdown::new("planner_item_set").width(180.0).selected_text(item_title(item_set)).show(ui, selected, &item_titles);
            items.response.on_hover_text("Which item set to export");
            if let Some(i) = items.chosen {
                self.item_set_id = Some(doc.items.item_set_order[i]);
            }
        });
    }

    fn export(&mut self, build: &mut BuildState) {
        build.sync_spec_to_doc();
        let tree = build.spec().tree.clone();
        let shown = self.shown_path(&self.path);
        self.message = Some(match planner::write_file(&build.doc, &tree, &self.path, &self.metadata(build), self.selection(build)) {
            Ok(()) => ("Success".into(), format!("Build file exported successfully to:\n{shown}")),
            Err(e) => ("Error".into(), format!("Couldn't save the build file to:\n{shown}\n\n{e:#}\nMake sure the save folder exists and is writable.")),
        });
    }

    fn shown_path(&self, path: &str) -> String {
        if self.show_path { path.to_string() } else { paths::display_path(path) }
    }

    /// Asks before overwriting any of the loadout files.
    fn start_export_all(&mut self, build: &mut BuildState) {
        build.sync_spec_to_doc();
        let list = loadouts::loadouts(&build.doc, pob_engine::LATEST_TREE_VERSION);
        let existing: Vec<String> = list
            .iter()
            .map(|l| loadouts::export_path(&build.doc, &self.path, l))
            .filter(|p| std::path::Path::new(p).exists())
            .map(|p| paths::file_name(&p).to_string())
            .collect();
        if existing.is_empty() {
            self.export_all(build, &list);
        } else {
            self.confirm_all = Some((list, existing));
        }
    }

    fn export_all(&mut self, build: &mut BuildState, list: &[LoadoutExport]) {
        let tree = build.spec().tree.clone();
        let (written, errors) = loadouts::write_all(&build.doc, &tree, &self.path, &self.metadata(build), list);
        let shown: Vec<String> = written.iter().map(|p| self.shown_path(p)).collect();
        let mut text = format!("Wrote {} file(s):\n{}", written.len(), shown.join("\n"));
        if !errors.is_empty() {
            text.push_str(&format!("\n\n{} failed:\n{}", errors.len(), errors.join("\n")));
        }
        self.message = Some(("Loadout export".into(), text));
    }

    fn popups(&mut self, ui: &mut Ui, build: &mut BuildState) {
        if let Some((list, existing)) = self.confirm_all.clone() {
            crate::widgets::popup::modal(ui.ctx(), "Overwrite?", |ui| {
                ui.label(format!("{} file(s) already exist:\n{}\n\nOverwrite them?", existing.len(), existing.join("\n")));
                ui.horizontal(|ui| {
                    if ui.button("Overwrite").clicked() || crate::widgets::popup::enter(ui) {
                        self.confirm_all = None;
                        self.export_all(build, &list);
                    }
                    if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                        self.confirm_all = None;
                    }
                });
            });
        }
        if self.confirm_overwrite {
            let shown = self.shown_path(&self.path);
            crate::widgets::popup::modal(ui.ctx(), "Overwrite?", |ui| {
                ui.label(format!("A file already exists at:\n{shown}\n\nOverwrite it?"));
                ui.horizontal(|ui| {
                    if ui.button("Overwrite").clicked() || crate::widgets::popup::enter(ui) {
                        self.confirm_overwrite = false;
                        self.export(build);
                    }
                    if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                        self.confirm_overwrite = false;
                    }
                });
            });
        }
        let Some((title, text)) = &self.message else { return };
        let mut close = false;
        crate::widgets::popup::modal(ui.ctx(), title, |ui| {
            ui.label(text.as_str());
            close = ui.button("Close").clicked() || crate::widgets::popup::enter(ui) || crate::widgets::popup::escape(ui);
        });
        if close {
            self.message = None;
        }
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
impl PlannerExport {
    /// The spec index and the skill and item set ids the pickers show.
    pub(super) fn picked_sets(&self) -> (usize, Option<u32>, Option<u32>) {
        (self.spec_index, self.skill_set_id, self.item_set_id)
    }

    pub(super) fn pick_skill_set(&mut self, id: u32) {
        self.skill_set_id = Some(id);
    }
}

/// The "Generated text for empty item notes" option, saved with the build.
pub(super) fn set_generated_item_text(build: &mut BuildState, on: bool) {
    build.doc.import.use_generated_item_text = on;
    build.unsaved = true;
}

/// Every tree, skill set and item set, in order, as the pickers list them.
fn set_titles(build: &BuildState) -> Vec<String> {
    let doc = &build.doc;
    let specs = doc.tree.specs.iter().map(|s| format!("tree {}", s.title.as_deref().unwrap_or("Default")));
    let skills = doc.skills.skill_set_order.iter().map(|id| format!("skills {id} {:?}", doc.skills.skill_sets.get(id).and_then(|s| s.title.as_deref())));
    let items = doc.items.item_set_order.iter().map(|id| format!("items {id} {:?}", doc.items.item_sets.get(id).map(|s| s.title.as_str())));
    specs.chain(skills).chain(items).collect()
}

/// `OpenURL` on a folder; the system handler reports nothing back for a missing one.
fn open_folder(folder: &str) -> std::io::Result<()> {
    if !std::path::Path::new(folder).is_dir() {
        return Err(std::io::Error::new(std::io::ErrorKind::NotFound, "The folder does not exist."));
    }
    crate::links::try_open_url(folder)
}
