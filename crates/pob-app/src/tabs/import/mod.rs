//! The Import/Export tab (`Classes/ImportTab.lua`): character import from the PoE API, build
//! sharing codes and links, and export to the in-game build planner.

mod api;
pub mod character;
pub(crate) mod character_ui;
pub mod code;
pub(crate) mod planner;
mod planner_ui;
pub mod sites;
pub mod task;
pub mod title;
#[cfg(test)]
mod tests;

use eframe::egui::{self, Color32, FontId, ScrollArea, Ui};
use pob_build::BuildDocument;

pub use self::character_ui::CharacterImport;
pub(crate) use self::api::{refresh as refresh_tokens, transport as api_transport};
pub(crate) use self::character_ui::start_login;
use self::code::{CodeInput, CodeState, classify, normalised_text};
use self::planner_ui::PlannerExport;
use self::sites::{SITES, connection, download_build, export_sites, upload_build};
use self::task::Task;
use super::{AppContext, Tab};
use crate::build::state::BuildState;
use crate::format::colored_job;
use crate::settings::{Settings, SettingsChange};
use crate::tabs::outside_undo::OutsideUndo;
use crate::widgets::dropdown::Dropdown;

const SECTION_WIDTH: f32 = 650.0;

/// Ctrl+I in a build: the import code box takes the keyboard (`SelectControl(importCodeIn)`).
pub fn focus_code_box(ctx: &egui::Context) {
    ctx.memory_mut(|m| m.request_focus(code_box_id()));
}

fn code_box_id() -> egui::Id {
    egui::Id::NULL.with("import_code_box")
}

/// Where "Import" puts a build code (`importCodeMode`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum ImportMode {
    ThisBuild,
    NewBuild,
    Comparison,
}

impl ImportMode {
    const ALL: [ImportMode; 3] = [ImportMode::ThisBuild, ImportMode::NewBuild, ImportMode::Comparison];

    fn label(self) -> &'static str {
        match self {
            ImportMode::ThisBuild => "Import to this build",
            ImportMode::NewBuild => "Import to a new build",
            ImportMode::Comparison => "Import as comparison",
        }
    }
}

pub struct ImportTab {
    character: Option<CharacterImport>,
    planner: Option<PlannerExport>,
    generated: String,
    /// Index into `SITES`; picked from `main.lastExportWebsite` on the first draw.
    export_site: Option<usize>,
    upload: Option<Task<String>>,
    code: String,
    code_state: CodeState,
    mode: ImportMode,
    download: Option<Task<String>>,
    confirm_replace: bool,
    message: Option<String>,
    new_build: Option<BuildState>,
    /// A build to add to the Compare tab.
    comparison: Option<String>,
    outside_undo: OutsideUndo,
}

impl ImportTab {
    pub fn new() -> Self {
        Self {
            character: None,
            planner: None,
            generated: String::new(),
            export_site: None,
            upload: None,
            code: String::new(),
            code_state: CodeState::default(),
            mode: ImportMode::ThisBuild,
            download: None,
            confirm_replace: false,
            message: None,
            new_build: None,
            comparison: None,
            outside_undo: OutsideUndo::default(),
        }
    }

    /// A build an import replaced the open one with; the build screen switches to it.
    pub fn take_new_build(&mut self) -> Option<BuildState> {
        self.new_build.take()
    }

    /// The character import, which the Compare tab's "Re-import Current" also drives.
    pub fn character(&mut self, settings: &Settings) -> &mut CharacterImport {
        self.character.get_or_insert_with(|| CharacterImport::new(settings))
    }

    /// The Items and Skills tab undo states of the character imports since the last call.
    pub fn take_outside_undo(&mut self) -> OutsideUndo {
        let mut undo = std::mem::take(&mut self.outside_undo);
        if let Some(character) = &mut self.character {
            undo.append(character.take_outside_undo());
        }
        undo
    }

    /// A build imported "as comparison", for the Compare tab.
    pub fn take_comparison(&mut self) -> Option<String> {
        self.comparison.take()
    }

    pub fn comparison_failed(&mut self) {
        self.message = Some("Failed to import build for comparison.".into());
    }

    fn sharing_ui(&mut self, ui: &mut Ui, build: &mut BuildState) {
        ui.horizontal(|ui| {
            label(ui, "^7Generate a code to share this build with other Path of Building users:");
            if ui.button("Generate").clicked() {
                build.sync_spec_to_doc();
                match build.doc.to_code() {
                    Ok(code) => self.generated = code,
                    Err(e) => self.message = Some(format!("Error generating the code: {e:#}")),
                }
            }
            let mut export_party = build.doc.import.export_party;
            let checkbox = ui.checkbox(&mut export_party, "Export Support").on_hover_text(
                "This is for party play, to export support character, it enables the exporting of auras, curses and modifiers to the enemy",
            );
            if checkbox.changed() {
                build.doc.import.export_party = export_party;
                build.calc.party_export_buffs.set(export_party);
                build.modified();
            }
        });
        let shared = !self.generated.is_empty() && export_sites().any(|(_, s)| s.matches(&self.generated));
        let can_share = !self.generated.is_empty() && !shared && self.upload.is_none();
        ui.horizontal(|ui| {
            ui.add_enabled(!self.generated.is_empty(), crate::widgets::edit::Edit::singleline(&mut self.generated).hint("Code").width(250.0));
            if ui.add_enabled(!self.generated.is_empty(), egui::Button::new("Copy")).clicked() {
                ui.ctx().copy_text(std::mem::take(&mut self.generated));
            }
            ui.add_enabled_ui(can_share, |ui| {
                let (indices, labels): (Vec<usize>, Vec<&str>) = export_sites().map(|(i, site)| (i, site.label)).unzip();
                let selected = indices.iter().position(|i| *i == self.export_site());
                if let Some(chosen) = Dropdown::new("import_export_site").width(120.0).selected_text(SITES[self.export_site()].label).show(ui, selected, &labels).chosen {
                    self.export_site = Some(indices[chosen]);
                    crate::settings::request(ui.ctx(), SettingsChange::LastExportWebsite(SITES[indices[chosen]].id.to_string()));
                }
            });
            let share_label = if self.upload.is_some() { "Creating link..." } else { "Share" };
            if ui.add_enabled(can_share, egui::Button::new(share_label)).clicked() {
                let code = std::mem::take(&mut self.generated);
                let site = &SITES[self.export_site()];
                let connection = connection();
                self.upload = Some(Task::spawn(ui.ctx(), move || upload_build(&code, site, &connection)));
            }
        });
        label(ui, "^7Note: this code can be very long; you can use 'Share' to shrink it.");
        ui.add_space(16.0);
        label(ui, "^7To import a build, enter URL or code here:");
        ui.horizontal(|ui| {
            let response = ui.add(crate::widgets::edit::Edit::singleline(&mut self.code).id(code_box_id()).width(328.0).clearable());
            if response.changed() {
                self.code_state = classify(&self.code, cfg!(debug_assertions));
                if let Some(url) = normalised_text(&self.code_state) {
                    self.code = url.to_string();
                }
                if build.file_path.is_none() {
                    self.mode = ImportMode::NewBuild;
                }
            }
            label(ui, &self.code_state.detail);
            if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && self.can_import() {
                self.start_import(ui, build);
            }
        });
        ui.horizontal(|ui| {
            let mode_enabled = (build.file_path.is_some() || self.mode == ImportMode::Comparison) && self.code_state.input.is_valid();
            ui.add_enabled_ui(mode_enabled, |ui| {
                let labels = ImportMode::ALL.map(ImportMode::label);
                let selected = ImportMode::ALL.iter().position(|m| *m == self.mode);
                if let Some(chosen) = Dropdown::new("import_code_mode").width(200.0).show(ui, selected, &labels).chosen {
                    self.mode = ImportMode::ALL[chosen];
                }
            });
            let go_label = if self.download.is_some() { "Retrieving paste.." } else { "Import" };
            if ui.add_enabled(self.can_import(), egui::Button::new(go_label).min_size([160.0, 20.0].into())).clicked() {
                self.start_import(ui, build);
            }
        });
    }

    fn export_site(&self) -> usize {
        self.export_site.unwrap_or_default()
    }

    fn can_import(&self) -> bool {
        self.code_state.input.is_valid() && self.download.is_none()
    }

    fn start_import(&mut self, ui: &Ui, build: &mut BuildState) {
        match self.code_state.input.clone() {
            CodeInput::Site { site, url } => {
                let site = &SITES[site];
                let connection = connection();
                self.download = Some(Task::spawn(ui.ctx(), move || download_build(&url, Some(site), &connection)));
            }
            CodeInput::Character(character) => match character_ui::import_pasted_character(build, &character, &mut self.outside_undo) {
                Ok(()) => title::set(ui.ctx(), build, &character),
                Err(e) => self.code_state.detail = format!("^1{e:#}"),
            },
            CodeInput::Xml(_) => self.import_selected_build(build),
            CodeInput::Empty | CodeInput::Invalid => {}
        }
    }

    /// `importSelectedBuild`: replacing the open build asks first.
    fn import_selected_build(&mut self, build: &BuildState) {
        match self.mode {
            ImportMode::ThisBuild => self.confirm_replace = true,
            ImportMode::NewBuild => self.replace_build(build, true),
            ImportMode::Comparison => {
                let CodeInput::Xml(xml) = &self.code_state.input else { return };
                self.comparison = Some(xml.clone());
            }
        }
    }

    fn replace_build(&mut self, build: &BuildState, as_new: bool) {
        let CodeInput::Xml(xml) = &self.code_state.input else { return };
        let link = self.code.clone();
        let site_link = SITES.iter().any(|s| s.matches(&link)).then_some(link);
        let result = BuildDocument::load(xml).and_then(|mut doc| {
            doc.build.view_mode = "TREE".into();
            if site_link.is_some() {
                doc.import.import_link = site_link;
            }
            let (path, name, sub_path) = match as_new {
                true => (None, "Imported build".to_string(), String::new()),
                false => (build.file_path.clone(), build.name.clone(), build.sub_path.clone()),
            };
            BuildState::from_doc(doc, path, name, sub_path)
        });
        match result {
            Ok(mut state) => {
                state.unsaved = true;
                self.new_build = Some(state);
            }
            Err(e) => self.message = Some(format!("Error loading the imported build: {e:#}")),
        }
    }

    fn poll(&mut self, build: &BuildState) {
        if let Some(result) = self.upload.as_ref().and_then(Task::poll) {
            self.upload = None;
            match result {
                Ok(link) => self.generated = link,
                Err(e) => self.message = Some(format!("{}: Error creating link:\n{e:#}", SITES[self.export_site()].label)),
            }
        }
        if let Some(result) = self.download.as_ref().and_then(Task::poll) {
            self.download = None;
            match result {
                Ok(code) => {
                    let link = self.code.clone();
                    self.code_state = classify(&code, false);
                    self.code = link;
                    if matches!(self.code_state.input, CodeInput::Xml(_)) {
                        self.import_selected_build(build);
                    }
                }
                Err(e) => self.code_state = CodeState { input: CodeInput::Invalid, detail: format!("^1{e:#}") },
            }
        }
    }

    fn popups(&mut self, ui: &Ui, build: &BuildState) {
        if self.confirm_replace {
            crate::widgets::popup::modal(ui.ctx(), "Build Import", |ui| {
                label(ui, "^xFF9922Warning:^7 Importing to the current build will erase ALL existing data for this build.");
                ui.horizontal(|ui| {
                    if ui.button("Import").clicked() || crate::widgets::popup::enter(ui) {
                        self.confirm_replace = false;
                        self.replace_build(build, false);
                    }
                    if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                        self.confirm_replace = false;
                    }
                });
            });
        }
        let Some(text) = self.message.clone() else { return };
        crate::widgets::popup::modal(ui.ctx(), "Import/Export", |ui| {
            ui.label(text);
            if ui.button("Close").clicked() || crate::widgets::popup::enter(ui) || crate::widgets::popup::escape(ui) {
                self.message = None;
            }
        });
    }
}

impl Tab for ImportTab {
    fn ui(&mut self, ui: &mut Ui, ctx: &AppContext, build: &mut BuildState) {
        self.export_site.get_or_insert_with(|| initial_export_site(ctx.settings.last_export_website()));
        self.poll(build);
        let mut character = self.character.take().unwrap_or_else(|| CharacterImport::new(ctx.settings));
        let mut planner = self.planner.take().unwrap_or_else(|| PlannerExport::new(build));
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.add_space(8.0);
            section(ui, "Character Import", |ui| character.ui(ui, build));
            section(ui, "Build Sharing", |ui| self.sharing_ui(ui, build));
            section(ui, "Export to in-game build planner", |ui| planner.ui(ui, build));
        });
        self.character = Some(character);
        self.planner = Some(planner);
        self.popups(ui, build);
    }
}

/// `exportFrom:SelByValue(main.lastExportWebsite)`: the remembered site when it can still
/// export, else the first one that can.
fn initial_export_site(last: Option<&str>) -> usize {
    let remembered = last.and_then(|id| export_sites().find(|(_, site)| site.id == id));
    remembered.or_else(|| export_sites().next()).map_or(0, |(i, _)| i)
}

/// A titled frame like the Lua `SectionControl`.
fn section(ui: &mut Ui, title: &str, body: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.add_space(10.0);
        egui::Frame::group(ui.style()).inner_margin(8.0).show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(SECTION_WIDTH);
                ui.strong(title);
                ui.add_space(4.0);
                body(ui);
            });
        });
    });
    ui.add_space(18.0);
}

/// A label with `^` colour codes.
fn label(ui: &mut Ui, text: &str) {
    ui.label(colored_job(text, FontId::proportional(14.0), Color32::WHITE));
}
