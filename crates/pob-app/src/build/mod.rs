//! The build screen (`Modules/Build.lua`): top bar, side bar and the active tab.

mod exit;
mod loadouts;
mod progress;
pub mod save;
mod save_as;
mod sidebar;
pub mod spectre_library;
pub mod state;
mod top_bar;
#[cfg(test)]
mod level_tests;

use std::path::Path;

use eframe::egui::{self, Key, Modifiers, Ui};

use crate::about::text::SectionKey;
use crate::settings::Settings;
use crate::tabs::calcs::CalcsTab;
use crate::tabs::compare::CompareTab;
use crate::tabs::skills::SkillsTab;
use crate::tabs::config::ConfigTab;
use crate::tabs::import::ImportTab;
use crate::tabs::items::ItemsTab;
use crate::tabs::notes::NotesTab;
use crate::tabs::party::PartyTab;
use crate::tabs::tree::TreeTab;
use crate::tabs::{AppContext, Tab, TabId};
pub use progress::{Acts, Progress};
pub use exit::ExitMode;
use save_as::SaveAsPopup;
use state::BuildState;

/// What the build screen asks the app to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildAction {
    Back,
    /// Close the window: the build was saved or its changes discarded.
    Exit,
    /// Apply the downloaded update, which closes the window: the build was saved or its
    /// changes discarded.
    Update,
}

pub struct BuildScreen {
    pub state: BuildState,
    tab: TabId,
    tree_tab: TreeTab,
    compare_tab: CompareTab,
    config_tab: ConfigTab,
    calcs_tab: CalcsTab,
    skills_tab: SkillsTab,
    items_tab: ItemsTab,
    import_tab: ImportTab,
    notes_tab: NotesTab,
    party_tab: PartyTab,
    loadouts: loadouts::LoadoutsControl,
    acts: Acts,
    progress: Progress,
    warnings: Vec<String>,
    level_text: String,
    /// The build level `level_text` shows. The text is only rewritten when the level changes
    /// outside the box (import, undo, auto mode), so a half-typed value is never replaced.
    level_shown: f64,
    save_as: Option<SaveAsPopup>,
    pending_class: Option<u32>,
    message: Option<String>,
    spectre_library: Option<spectre_library::SpectreLibrary>,
    seen_revision: u64,
    /// The comparison calculator is built on the frame after the one showing a recalculation.
    compare_pending: bool,
    /// The open "Save Changes" prompt.
    exit_prompt: Option<ExitMode>,
    /// `actionOnSave`: where to go once the save (possibly through Save As) succeeds.
    action_on_save: Option<ExitMode>,
    finished: Option<BuildAction>,
    sidebar_breakdown: sidebar::SidebarBreakdown,
}

impl BuildScreen {
    pub fn new(state: BuildState) -> Self {
        let tab = TabId::from_view_mode(&state.doc.build.view_mode);
        let tree_tab = TreeTab::new(&state);
        let config_tab = ConfigTab::new(&state);
        let calcs_tab = CalcsTab::new(&state);
        let state_level = state.doc.build.character_level;
        let level_text = format!("{}", state_level as i64);
        let mut screen = Self {
            state,
            tab,
            tree_tab,
            compare_tab: CompareTab::default(),
            config_tab,
            calcs_tab,
            skills_tab: SkillsTab::default(),
            items_tab: ItemsTab::new(),
            import_tab: ImportTab::new(),
            notes_tab: NotesTab::new(),
            party_tab: PartyTab::new(),
            loadouts: Default::default(),
            acts: Acts::load(),
            progress: Progress { level: 1.0, point_display: String::new(), tooltip: String::new(), warnings: Vec::new() },
            warnings: Vec::new(),
            level_shown: state_level,
            level_text,
            save_as: None,
            pending_class: None,
            message: None,
            spectre_library: None,
            seen_revision: 0,
            compare_pending: false,
            exit_prompt: None,
            action_on_save: None,
            finished: None,
            sidebar_breakdown: Default::default(),
        };
        screen.refresh();
        screen.loadouts.sync(&screen.state.doc);
        screen
    }

    pub fn import_compare(&mut self, xml: &str, label: &str) -> anyhow::Result<()> {
        self.compare_tab.import(xml, label)
    }

    pub fn set_node_power(&mut self, on: bool) {
        self.tree_tab.set_node_power(on);
    }

    pub fn file_path(&self) -> Option<&Path> {
        self.state.file_path.as_deref()
    }

    /// `CanExit`: true when nothing is unsaved; otherwise opens "Save Changes", whose answer
    /// comes back as the mode's [`BuildAction`].
    pub fn can_exit(&mut self, mode: ExitMode) -> bool {
        if !self.state.unsaved {
            return true;
        }
        self.exit_prompt = Some(mode);
        false
    }

    /// The help section F1 opens: `<view mode> tab`, lower case.
    pub fn help_section(&self) -> SectionKey {
        SectionKey::Title(format!("{} tab", self.tab.view_mode().to_lowercase()))
    }

    /// `SetWindowTitleWithBuildClass`: the build name and its ascendancy, or class.
    pub fn title_subtext(&self) -> String {
        let spec = self.state.spec();
        let class = if matches!(spec.cur_ascend_class_id, None | Some(0)) { &spec.cur_class_name } else { &spec.cur_ascend_class_name };
        format!("{} ({class})", self.state.name)
    }

    /// Draws the screen; `footer` fills the bottom of the side bar (the app's main box).
    pub fn ui(&mut self, ui: &mut Ui, settings: &Settings, build_path: &Path, footer: &mut dyn FnMut(&mut Ui)) -> Option<BuildAction> {
        let prepare_compare = std::mem::take(&mut self.compare_pending);
        if self.seen_revision != self.state.revision {
            self.refresh();
            self.compare_pending = true;
            ui.ctx().request_repaint();
        }
        let mut action = self.shortcuts(ui);
        egui::Panel::top("build_top_bar").exact_size(32.0).show(ui, |ui| {
            if let Some(a) = top_bar::show(ui, self) {
                action = Some(a);
            }
        });
        egui::Panel::left("build_side_bar").exact_size(312.0).resizable(false).show(ui, |ui| {
            egui::Panel::bottom("build_main_bar").resizable(false).show(ui, |ui| footer(ui));
            sidebar::show(ui, self, settings);
        });
        self.import_tab.character(settings).update(ui.ctx(), &mut self.state, settings);
        let ctx = AppContext { settings };
        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| match self.tab {
            TabId::Tree => self.tree_tab.ui(ui, &ctx, &mut self.state),
            TabId::Config => self.config_tab.ui(ui, &ctx, &mut self.state),
            TabId::Calcs => self.calcs_tab.ui(ui, &ctx, &mut self.state),
            TabId::Skills => self.skills_tab.ui(ui, &ctx, &mut self.state),
            TabId::Items => self.items_tab.ui(ui, &ctx, &mut self.state),
            TabId::Import => self.import_tab.ui(ui, &ctx, &mut self.state),
            TabId::Notes => self.notes_tab.ui(ui, &ctx, &mut self.state),
            TabId::Party => self.party_tab.ui(ui, &ctx, &mut self.state),
            TabId::Compare => {
                let character = self.import_tab.character(settings);
                self.compare_tab.ui(ui, &ctx, &mut self.state, &mut self.tree_tab, character, build_path)
            }
        });
        self.calcs_tab.record_undo(self.compare_tab.take_calcs_undo());
        let mut outside_undo = self.import_tab.take_outside_undo();
        outside_undo.append(self.compare_tab.take_outside_undo());
        self.items_tab.record_outside_undo(outside_undo.items);
        self.skills_tab.record_outside_undo(outside_undo.skills, &self.state);
        if outside_undo.skills_replaced {
            self.skills_tab.clear_display(&self.state);
        }
        if let Some(node) = self.tree_tab.take_open_items()
            && self.items_tab.focus_socket(settings, &self.state, node)
        {
            self.set_tab(TabId::Items);
        }
        if let Some(state) = self.import_tab.take_new_build() {
            *self = Self::new(state);
            return action;
        }
        if let Some(xml) = self.import_tab.take_comparison() {
            match self.import_compare(&xml, "Imported comparison") {
                Ok(()) => self.set_tab(TabId::Compare),
                Err(_) => self.import_tab.comparison_failed(),
            }
        }
        self.calcs_tab.overlays_ui(ui.ctx(), settings, &mut self.state);
        self.sidebar_breakdown.show(ui.ctx(), settings, &self.state);
        self.popups(ui.ctx(), build_path);
        if prepare_compare {
            self.state.prepare_compare();
        }
        action.or(self.finished.take())
    }

    /// `controls.characterLevel:SetText(build.characterLevel)` whenever the level changed
    /// outside the level box.
    fn sync_level_text(&mut self) {
        let level = self.state.doc.build.character_level;
        if level == self.level_shown {
            return;
        }
        self.level_shown = level;
        self.level_text = format!("{}", level as i64);
    }

    /// Re-derives the point counter, auto level and warnings after a calculation.
    fn refresh(&mut self) {
        self.seen_revision = self.state.revision;
        let output = &self.state.stats.player.output;
        let num = |k: &str| output.get(k).and_then(pob_core::Value::as_num).unwrap_or(0.0);
        let counts = self.state.spec().count_alloc_nodes();
        self.progress = self.acts.estimate(&counts, num("ExtraPoints"), num("PassivePointsToWeaponSetPoints"));
        if self.state.doc.build.character_level_auto_mode && self.state.doc.build.character_level != self.progress.level {
            self.state.doc.build.character_level = self.progress.level;
            self.state.rebuild();
            self.seen_revision = self.state.revision;
        }
        self.sync_level_text();
        let (_, mut warnings) = crate::stats::stat_rows(&self.state.stats, &crate::format::NumberFormat::default());
        for w in &self.progress.warnings {
            if !warnings.contains(w) {
                warnings.push(w.clone());
            }
        }
        if let Some(e) = &self.state.calc_error {
            warnings.insert(0, e.clone());
        }
        self.warnings = warnings;
    }

    /// `buildMode:OnFrame` key handling, which runs before the controls, so the shortcuts work
    /// while a text box has focus; an open dialog takes the keys instead.
    fn shortcuts(&mut self, ui: &mut Ui) -> Option<BuildAction> {
        if ui.ctx().memory(|m| m.top_modal_layer().is_some()) {
            return None;
        }
        if ui.input(|i| i.pointer.button_pressed(egui::PointerButton::Extra1)) && self.can_exit(ExitMode::List) {
            return Some(BuildAction::Back);
        }
        let pressed = |key: Key| ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, key));
        if pressed(Key::S) {
            self.save();
        }
        if pressed(Key::W) && self.can_exit(ExitMode::List) {
            return Some(BuildAction::Back);
        }
        if pressed(Key::I) {
            self.set_tab(TabId::Import);
            crate::tabs::import::focus_code_box(ui.ctx());
        }
        let digits = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7];
        for (key, tab) in digits.into_iter().zip(TabId::HOTKEY_ORDER) {
            if pressed(key) {
                self.set_tab(tab);
            }
        }
        None
    }

    pub fn set_tab(&mut self, tab: TabId) {
        self.tab = tab;
        self.state.doc.build.view_mode = tab.view_mode().to_string();
    }

    /// Saves to the current file, or opens "Save As" for a new build.
    pub fn save(&mut self) {
        let Some(path) = self.state.file_path.clone() else {
            self.save_as = Some(SaveAsPopup::new(&self.state));
            return;
        };
        self.save_to(&path);
    }

    fn save_to(&mut self, path: &Path) {
        self.tree_tab.store_view(&mut self.state);
        match self.state.save_to(path) {
            Ok(()) => self.finished = self.action_on_save.take().map(ExitMode::action),
            Err(e) => self.message = Some(format!("Error saving build:\n{e:#}")),
        }
    }

    fn exit_prompt(&mut self, ctx: &egui::Context) {
        let Some(mode) = self.exit_prompt else { return };
        let Some(answer) = exit::save_prompt(ctx, mode) else { return };
        self.exit_prompt = None;
        match answer {
            exit::Answer::Save => {
                self.action_on_save = Some(mode);
                self.save();
            }
            exit::Answer::DontSave => self.finished = Some(mode.action()),
            exit::Answer::Cancel => {}
        }
    }

    fn spectre_library_popup(&mut self, ctx: &egui::Context) {
        if let Some(library) = spectre_library::take_request(ctx) {
            self.spectre_library = Some(spectre_library::SpectreLibrary::new(&self.state, library));
        }
        let Some(popup) = &mut self.spectre_library else { return };
        match popup.show(ctx) {
            spectre_library::Outcome::Open => {}
            spectre_library::Outcome::Cancel => self.spectre_library = None,
            spectre_library::Outcome::Save => {
                if let Some(popup) = self.spectre_library.take() {
                    popup.apply(&mut self.state);
                }
            }
        }
    }

    fn popups(&mut self, ctx: &egui::Context, build_path: &Path) {
        top_bar::class_change_popup(ctx, self);
        self.loadouts.popups(ctx, &mut self.state);
        self.spectre_library_popup(ctx);
        self.exit_prompt(ctx);
        if let Some(popup) = &mut self.save_as {
            match popup.ui(ctx, build_path) {
                save_as::Outcome::Open => {}
                save_as::Outcome::Cancel => {
                    self.save_as = None;
                    self.action_on_save = None;
                }
                save_as::Outcome::Save { path, name, sub_path } => {
                    self.save_as = None;
                    self.state.name = name;
                    self.state.sub_path = sub_path;
                    self.save_to(&path);
                }
            }
        }
        if let Some(message) = &self.message {
            let mut close = false;
            crate::build_list::modal(ctx, "Message", |ui| {
                ui.label(message);
                close = ui.button("Ok").clicked() || crate::widgets::popup::enter(ui) || crate::widgets::popup::escape(ui);
            });
            if close {
                self.message = None;
            }
        }
    }
}
