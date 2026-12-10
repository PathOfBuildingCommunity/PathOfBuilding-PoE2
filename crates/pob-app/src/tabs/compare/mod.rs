//! The Compare tab (`Classes/CompareTab.lua`): other builds loaded next to the open one,
//! compared stat by stat, tree by tree, item by item, skill by skill and config by config,
//! with a power report of what the compared build's differences would do.

pub(crate) mod buy_similar;
mod calcs;
mod config;
mod config_values;
pub(crate) mod entry;
mod import;
mod import_folder;
mod items;
mod power;
mod power_tips;
mod skill_select;
mod skills;
mod stat_list;
mod summary;
mod tree_view;

#[cfg(test)]
mod tests;

use std::path::Path;

use eframe::egui::{self, Rect, Ui, pos2, vec2};

use crate::build::state::BuildState;
use crate::format::{ColorCode, colored_job};
use crate::tabs::AppContext;
use crate::tabs::import::CharacterImport;
use crate::tabs::outside_undo::OutsideUndo;
use crate::tabs::tree::TreeTab;
use crate::widgets::dropdown::Dropdown;
pub use entry::CompareEntry;
use entry::short_build_name;
use import::{ImportPopup, Outcome};

const SUB_TABS: [(View, &str); 6] =
    [(View::Summary, "Summary"), (View::Tree, "Tree"), (View::Skills, "Skills"), (View::Items, "Items"), (View::Calcs, "Calcs"), (View::Config, "Config")];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View {
    #[default]
    Summary,
    Tree,
    Skills,
    Items,
    Calcs,
    Config,
}

/// What a sub-view draws with.
pub struct ViewContext<'a> {
    pub ctx: &'a AppContext<'a>,
    pub primary: &'a mut BuildState,
    pub primary_name: &'a str,
    pub entry: &'a mut CompareEntry,
}

#[derive(Default)]
pub struct CompareTab {
    entries: Vec<CompareEntry>,
    /// Index into `entries` (`activeCompareIndex` - 1).
    active: usize,
    view: View,
    popup: Option<ImportPopup>,
    message: Option<String>,
    summary: summary::Summary,
    tree: tree_view::TreeCompare,
    items: items::ItemsView,
    skills: skills::SkillsView,
    calcs: calcs::CalcsView,
    config: config::ConfigView,
    skill_select: skill_select::SkillSelect,
    /// Gives each imported entry an identity for the power report.
    next_id: usize,
    ids: Vec<usize>,
}

impl CompareTab {
    /// `character` is the Import tab's character import, which "Re-import Current" runs.
    pub fn ui(&mut self, ui: &mut Ui, ctx: &AppContext, primary: &mut BuildState, tree_tab: &mut TreeTab, character: &mut CharacterImport, build_path: &Path) {
        let full = ui.available_rect_before_wrap();
        ui.painter().rect_filled(full, 0.0, egui::Color32::from_gray(10));
        let bar_height = if self.entries.is_empty() { 34.0 } else { 124.0 };
        let bar = Rect::from_min_size(full.min, vec2(full.width(), bar_height));
        let mut top = ui.new_child(egui::UiBuilder::new().max_rect(bar.shrink2(vec2(4.0, 4.0))).layout(egui::Layout::top_down(egui::Align::Min)));
        self.top_bar(&mut top, character);
        let content = Rect::from_min_max(pos2(full.min.x, bar.max.y), full.max);
        let primary_name = short_build_name(&primary.name).to_string();
        match self.entries.get_mut(self.active) {
            None => empty_state(ui, content),
            Some(entry) => {
                let id = self.ids[self.active];
                match self.view {
                    View::Summary => self.summary.ui(ui, content, ctx.settings, primary, &primary_name, entry, id),
                    View::Tree => self.tree.ui(ui, content, ctx.settings, primary, &primary_name, entry, tree_tab),
                    view => {
                        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(content));
                        let mut cx = ViewContext { ctx, primary, primary_name: &primary_name, entry };
                        match view {
                            View::Items => self.items.ui(&mut child, &mut cx),
                            View::Skills => self.skills.ui(&mut child, &mut cx),
                            View::Calcs => self.calcs.ui(&mut child, &mut cx),
                            _ => self.config.ui(&mut child, &mut cx),
                        }
                    }
                }
            }
        }
        self.popups(ui.ctx(), build_path, &ctx.settings.build_sort_mode);
        ui.allocate_rect(full, egui::Sense::hover());
    }

    /// See [`calcs::CalcsView::take_primary_undo`].
    pub fn take_calcs_undo(&mut self) -> Vec<pob_core::Table> {
        self.calcs.take_primary_undo()
    }

    /// The Items tab undo states of the Items view's edits to the open build.
    pub fn take_outside_undo(&mut self) -> OutsideUndo {
        self.items.take_outside_undo()
    }

    /// `ImportBuild`.
    pub fn import(&mut self, xml: &str, label: &str) -> anyhow::Result<()> {
        let entry = CompareEntry::from_xml(xml, label)?;
        self.entries.push(entry);
        self.ids.push(self.next_id);
        self.next_id += 1;
        self.active = self.entries.len() - 1;
        Ok(())
    }

    /// `RemoveBuild`.
    fn remove(&mut self, index: usize) {
        if index >= self.entries.len() {
            return;
        }
        self.entries.remove(index);
        self.ids.remove(index);
        self.active = self.active.min(self.entries.len().saturating_sub(1));
    }

    fn top_bar(&mut self, ui: &mut Ui, character: &mut CharacterImport) {
        ui.horizontal(|ui| {
            ui.label("Compare with:");
            let has = !self.entries.is_empty();
            let labels: Vec<&str> = self.entries.iter().map(|e| e.label.as_str()).collect();
            ui.add_enabled_ui(has, |ui| {
                crate::widgets::dropdown::Dropdown::new("compare_build_select").width(250.0).show_index(ui, &mut self.active, &labels);
            });
            if ui.add_sized([100.0, 20.0], egui::Button::new("Import...")).clicked() {
                self.popup = Some(ImportPopup::code());
            }
            reimport_button(ui, character);
            if ui.add_enabled(has, egui::Button::new("Remove")).clicked() {
                self.remove(self.active);
            }
        });
        let Some(entry) = self.entries.get_mut(self.active) else { return };
        ui.separator();
        set_selectors(ui, entry);
        self.skill_select.ui(ui, &mut entry.state);
        ui.separator();
        ui.horizontal(|ui| {
            for (view, label) in SUB_TABS {
                if ui.add_enabled(self.view != view, egui::Button::new(label).min_size(vec2(72.0, 20.0))).clicked() {
                    self.view = view;
                }
            }
        });
    }

    fn popups(&mut self, ctx: &egui::Context, build_path: &Path, sort_mode: &str) {
        if let Some(popup) = self.popup.as_mut() {
            match popup.ui(ctx, build_path, sort_mode) {
                Outcome::Open => {}
                Outcome::Close => self.popup = None,
                Outcome::Import(imported) => {
                    self.popup = None;
                    if let Err(e) = self.import(&imported.xml, &imported.label) {
                        self.message = Some(format!("Failed to import build for comparison.\n{e:#}"));
                    }
                }
            }
        }
        if let Some(message) = &self.message {
            let mut close = false;
            crate::build_list::modal(ctx, "Import Error", |ui| {
                ui.label(message);
                close = ui.button("Ok").clicked() || crate::widgets::popup::enter(ui) || crate::widgets::popup::escape(ui);
            });
            if close {
                self.message = None;
            }
        }
    }
}

/// `reimportBtn`: re-imports the open build's character, with Lua's tooltip either way.
fn reimport_button(ui: &mut Ui, character: &mut CharacterImport) {
    let tooltip = |ui: &mut Ui| {
        for (size, line) in character.reimport_tooltip() {
            ui.label(colored_job(&line, egui::FontId::proportional(size), egui::Color32::WHITE));
        }
    };
    let response = ui.add_enabled(character.can_reimport(), egui::Button::new("Re-import Current").min_size(vec2(140.0, 20.0)));
    let clicked = response.clicked();
    response.on_hover_ui(tooltip).on_disabled_hover_ui(tooltip);
    if clicked {
        character.reimport(ui);
    }
}

fn empty_state(ui: &mut Ui, rect: Rect) {
    let painter = ui.painter_at(rect);
    let center = |y: f32, text: &str, size: f32| {
        let galley = painter.layout_job(colored_job(text, egui::FontId::proportional(size), egui::Color32::WHITE));
        painter.galley(pos2(rect.center().x - galley.size().x / 2.0, rect.min.y + y), galley, egui::Color32::WHITE);
    };
    center(40.0, "^7No comparison build loaded.", 20.0);
    center(70.0, &format!("^7Click {}Import...^7 above to import a build to compare against.", ColorCode::Positive.escape()), 16.0);
}

/// The compared build's tree, skill, item and config set dropdowns.
fn set_selectors(ui: &mut Ui, entry: &mut CompareEntry) {
    ui.horizontal(|ui| {
        ui.label("Tree set:");
        if let Some(i) = tree_view::spec_select(ui, "compare_spec_select", &entry.state) {
            entry.set_active_spec(i);
        }
        let doc = &entry.state.doc;
        let skill_sets: Vec<(u32, String)> = doc.skills.skill_set_order.iter().map(|id| (*id, set_title(doc.skills.skill_sets.get(id).and_then(|s| s.title.clone())))).collect();
        let item_sets: Vec<(u32, String)> = doc.items.item_set_order.iter().map(|id| (*id, set_title(doc.items.item_sets.get(id).map(|s| s.title.clone())))).collect();
        let config_sets: Vec<(u32, String)> =
            doc.config.config_set_order.iter().map(|id| (*id, set_title(doc.config.config_sets.get(id).and_then(|s| s.title.clone())))).collect();
        let (skill_id, item_id, config_id) = (doc.skills.active_skill_set_id, doc.items.active_item_set_id, doc.config.active_config_set_id);
        ui.label("Skill set:");
        if let Some(id) = set_combo(ui, Dropdown::new("compare_skill_set"), &skill_sets, skill_id) {
            entry.set_active_skill_set(id);
        }
        ui.label("Item set:");
        if let Some(id) = set_combo(ui, Dropdown::new("compare_item_set"), &item_sets, item_id) {
            entry.set_active_item_set(id);
        }
        ui.label("Config set:");
        if let Some(id) = set_combo(ui, Dropdown::new("compare_config_set").fit_entries(), &config_sets, config_id) {
            entry.set_active_config_set(id);
        }
    });
}

fn set_title(title: Option<String>) -> String {
    title.filter(|t| !t.is_empty()).unwrap_or_else(|| "Default".into())
}

/// A set dropdown; returns the chosen set id when it changed.
fn set_combo(ui: &mut Ui, dropdown: Dropdown, sets: &[(u32, String)], active: u32) -> Option<u32> {
    let titles: Vec<&str> = sets.iter().map(|(_, t)| t.as_str()).collect();
    let selected = sets.iter().position(|(i, _)| *i == active);
    dropdown.width(150.0).show(ui, selected, &titles).chosen.map(|i| sets[i].0).filter(|set| *set != active)
}
