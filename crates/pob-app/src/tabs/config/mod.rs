//! The Configuration tab (`Classes/ConfigTab.lua`): config set selection and management, the
//! search and "Show All Configurations" toggle, and the option sections laid out in columns.
//! The option table, defaults and `BuildModList` live in `pob_build::config`.

mod compare;
mod custom_mods;
mod edit;
mod layout;
mod mod_browser;
mod option_tips;
mod page;
mod sets;
mod sources;
mod tooltip;
mod visibility;
mod widgets;

#[cfg(test)]
mod spec_tests;
#[cfg(test)]
mod spec_visibility;
#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};

use eframe::egui::{self, Key, Modifiers, Ui};
use pob_build::config::{ConfigValue, CustomModBlock};

use super::{AppContext, Tab};
use crate::build::state::BuildState;
use compare::CompareCache;
use custom_mods::{BlockAction, LineSupport};
use edit::ConfigUndo;
use mod_browser::{BrowserOutcome, ModBrowser};
use sets::ManagePopup;
use sources::ConditionSources;

pub use option_tips::OptionTips;

pub struct ConfigTab {
    search: String,
    show_all: bool,
    /// Names of the collapsed sections.
    collapsed: HashSet<&'static str>,
    undo: ConfigUndo,
    buffers: HashMap<String, String>,
    block_buffers: HashMap<(usize, bool), String>,
    /// Custom modifier text box heights; the Lua makes new boxes when a group is added or
    /// deleted.
    block_heights: HashMap<usize, f32>,
    sources: ConditionSources,
    compare: CompareCache,
    support: LineSupport,
    manage: Option<ManagePopup>,
    browser: Option<ModBrowser>,
}

/// A change requested while drawing, applied once the frame's widgets are done.
enum Action {
    Input(&'static str, Option<ConfigValue>),
    Block(BlockAction),
    SwitchSet(u32),
}

impl ConfigTab {
    pub fn new(build: &BuildState) -> Self {
        Self {
            search: String::new(),
            show_all: false,
            collapsed: HashSet::new(),
            undo: ConfigUndo::new(&build.doc.config),
            buffers: HashMap::new(),
            block_buffers: HashMap::new(),
            block_heights: HashMap::new(),
            sources: ConditionSources::default(),
            compare: CompareCache::default(),
            support: LineSupport::default(),
            manage: None,
            browser: None,
        }
    }

    fn shortcuts(&mut self, ui: &Ui, build: &mut BuildState) {
        if ui.ctx().text_edit_focused() {
            return;
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Z)) {
            self.undo.undo(build);
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Y)) {
            self.undo.redo(build);
        }
    }

    fn toolbar(&mut self, ui: &mut Ui, build: &BuildState) -> Option<Action> {
        let mut action = None;
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            ui.label("Config set:");
            let config = &build.doc.config;
            let active = config.active_config_set_id;
            ui.add_enabled_ui(config.config_set_order.len() > 1, |ui| {
                let titles: Vec<String> = config.config_set_order.iter().map(|id| sets::set_title(build, *id)).collect();
                let selected = config.config_set_order.iter().position(|id| *id == active);
                if let Some(id) = crate::widgets::dropdown::Dropdown::new("config_set_select").width(210.0).fit_entries().show(ui, selected, &titles).chosen.map(|i| config.config_set_order[i]).filter(|id| *id != active) {
                    action = Some(Action::SwitchSet(id));
                }
            });
            if ui.button("Manage...").clicked() {
                self.manage = Some(ManagePopup::default());
            }
        });
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            let search = ui.add(crate::widgets::edit::Edit::singleline(&mut self.search).hint("Search").limit(100).width(360.0).clearable());
            if ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::F)) {
                search.request_focus();
            }
            if search.has_focus() && ui.input(|i| i.key_pressed(Key::Escape)) {
                self.search.clear();
            }
            let toggle = if self.show_all { "Hide Ineligible Configurations" } else { "Show All Configurations" };
            if ui.add_sized([200.0, 20.0], egui::Button::new(toggle)).clicked() {
                self.show_all = !self.show_all;
            }
        });
        action
    }

    fn apply(&mut self, action: Action, build: &mut BuildState) {
        match action {
            Action::Input(var, value) => edit::set_input(build, &mut self.undo, var, value),
            Action::SwitchSet(id) => edit::switch_set(build, &mut self.undo, id),
            Action::Block(BlockAction::OpenBrowser(index)) => {
                let tree = build.spec().tree.clone();
                self.browser = Some(ModBrowser::new(index, &tree));
            }
            Action::Block(block) => {
                if matches!(block, BlockAction::AddGroup | BlockAction::Delete(_)) {
                    self.block_heights.clear();
                }
                edit::edit_custom_mods(build, &mut self.undo, |blocks| apply_block(blocks, block));
            }
        }
    }

    fn popups(&mut self, ctx: &egui::Context, build: &mut BuildState) {
        if let Some(manage) = &mut self.manage
            && !manage.show(ctx, build, &mut self.undo)
        {
            self.manage = None;
        }
        let Some(browser) = &mut self.browser else { return };
        let outcome = browser.show(ctx);
        self.finish_browser(build, outcome);
    }

    /// Cancel closes the mod browser; Add also appends the chosen line to its group.
    fn finish_browser(&mut self, build: &mut BuildState, outcome: BrowserOutcome) {
        let Some(block) = self.browser.as_ref().map(|b| b.block) else { return };
        match outcome {
            BrowserOutcome::Open => {}
            BrowserOutcome::Cancel => self.browser = None,
            BrowserOutcome::Add(line) => {
                self.browser = None;
                edit::edit_custom_mods(build, &mut self.undo, |blocks| {
                    if let Some(b) = blocks.get_mut(block) {
                        edit::append_line(&mut b.text, &line);
                    }
                });
            }
        }
    }
}

impl Tab for ConfigTab {
    fn ui(&mut self, ui: &mut Ui, ctx: &AppContext, build: &mut BuildState) {
        self.shortcuts(ui, build);
        ui.add_space(6.0);
        let actions = page::show(ui, self, ctx, build);
        for action in actions {
            self.apply(action, build);
        }
        self.popups(ui.ctx(), build);
    }
}

fn apply_block(blocks: &mut Vec<CustomModBlock>, action: BlockAction) {
    match action {
        BlockAction::AddGroup => {
            let title = format!("Group {}", blocks.len() + 1);
            blocks.push(CustomModBlock { title, enabled: true, text: String::new() });
        }
        BlockAction::Delete(i) if i < blocks.len() => {
            blocks.remove(i);
        }
        BlockAction::Title(i, title) if i < blocks.len() => blocks[i].title = title,
        BlockAction::Enabled(i, enabled) if i < blocks.len() => blocks[i].enabled = enabled,
        BlockAction::Text(i, text) if i < blocks.len() => blocks[i].text = text,
        _ => {}
    }
}
