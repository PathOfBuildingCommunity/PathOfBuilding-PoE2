//! The top bar's loadouts dropdown (`controls.buildLoadouts`, `buildMode:SyncLoadouts` and
//! `SetActiveLoadout`): a loadout switches the tree, item, skill and config sets linked by
//! name or `{link}` at once.

mod manage;
mod reorder;

#[cfg(test)]
mod spec_tests;
#[cfg(test)]
mod tests;

use std::hash::{DefaultHasher, Hash, Hasher};

use eframe::egui::{self, Ui};
use pob_build::BuildDocument;
use pob_build::loadouts::{HEADER, Loadout, Loadouts, MENU_ENTRIES};
use pob_engine::LATEST_TREE_VERSION;

use super::state::BuildState;
use crate::about::text::SectionKey;
use manage::ManagePopup;

/// `main:OpenAboutPopup(7)`: the help file's Loadouts section.
const HELP_SECTION: usize = 7;
const SEPARATOR: &str = MENU_ENTRIES[0];
const MANAGE: &str = MENU_ENTRIES[1];
const SYNC: &str = MENU_ENTRIES[2];
const HELP_ENTRY: &str = MENU_ENTRIES[3];

#[derive(Default)]
pub struct LoadoutsControl {
    loadouts: Loadouts,
    /// Index into the list of the entry shown.
    selected: usize,
    /// `activeLoadout`: the synced loadout's position among the loadouts (1-based).
    active: usize,
    /// The set titles and selections the list was synced from.
    synced: u64,
    manage: Option<ManagePopup>,
    help: bool,
}

impl LoadoutsControl {
    /// `SyncLoadouts`: rebuilds the list and selects the active tree's loadout.
    pub fn sync(&mut self, doc: &BuildDocument) {
        self.loadouts = Loadouts::sync(doc, LATEST_TREE_VERSION);
        self.selected = self.loadouts.active_index(doc);
        self.active = self.selected.max(1);
        self.synced = set_fingerprint(doc);
    }

    /// The dropdown. The Lua resyncs after every set change; this resyncs when the sets'
    /// titles or selection differ from the last sync.
    pub fn ui(&mut self, ui: &mut Ui, state: &mut BuildState) {
        if set_fingerprint(&state.doc) != self.synced {
            self.sync(&state.doc);
        }
        let output = crate::widgets::dropdown::Dropdown::new("build_loadouts").width(190.0).show(ui, Some(self.selected), &self.loadouts.list);
        if let Some(index) = output.chosen.filter(|i| *i != self.selected) {
            self.choose(index, state);
        }
    }

    /// The `buildLoadouts` selection callback.
    fn choose(&mut self, index: usize, state: &mut BuildState) {
        let Some(value) = self.loadouts.list.get(index).cloned() else { return };
        match value.as_str() {
            HEADER | SEPARATOR => self.selected = 0,
            SYNC => {
                self.sync(&state.doc);
                self.selected = 0;
            }
            HELP_ENTRY => {
                self.help = true;
                self.selected = 0;
            }
            _ => {
                if value == MANAGE {
                    self.manage = Some(ManagePopup::default());
                }
                if let Some(loadout) = self.loadouts.by_name(&state.doc, &value, LATEST_TREE_VERSION) {
                    self.set_active(state, loadout);
                }
                self.selected = self.loadouts.list.iter().position(|e| *e == value).unwrap_or(0);
            }
        }
    }

    /// `SetActiveLoadout`, then `SyncLoadouts`.
    fn set_active(&mut self, state: &mut BuildState, loadout: Loadout) {
        set_active_loadout(state, loadout);
        self.sync(&state.doc);
    }

    pub fn popups(&mut self, ctx: &egui::Context, state: &mut BuildState) {
        if let Some(popup) = &mut self.manage {
            let done = popup.show(ctx, state, &mut self.loadouts, self.active);
            if let Some(name) = popup.take_activate()
                && let Some(loadout) = self.loadouts.by_name(&state.doc, &name, LATEST_TREE_VERSION)
            {
                self.set_active(state, loadout);
            }
            if done {
                self.manage = None;
                self.selected = self.active.min(self.loadouts.list.len().saturating_sub(1));
            }
        }
        if std::mem::take(&mut self.help) {
            crate::about::request(ctx, SectionKey::Index(HELP_SECTION));
        }
    }
}

/// `SetActiveLoadout`: switches to the loadout's sets, then recalculates once when anything
/// changed. A loadout without a tree does nothing; a missing item set falls back to the
/// first one, as `SetActiveItemSet(nil)` does.
pub fn set_active_loadout(state: &mut BuildState, loadout: Loadout) {
    let Some(spec) = loadout.spec else { return };
    let selection = |doc: &BuildDocument| (doc.tree.active_spec, doc.items.active_item_set_id, doc.skills.active_skill_set_id, doc.config.active_config_set_id);
    let before = selection(&state.doc);
    state.sync_spec_to_doc();
    if spec as f64 != state.doc.tree.active_spec {
        state.select_spec(spec);
    }
    let doc = &mut state.doc;
    let first_item_set = doc.items.item_set_order.first().copied();
    if let Some(id) = loadout.item_set.filter(|id| doc.items.item_sets.contains_key(id)).or(first_item_set) {
        doc.items.active_item_set_id = id;
    }
    doc.skills.set_active_skill_set(loadout.skill_set);
    doc.config.set_active_config_set(loadout.config_set);
    if selection(doc) == before {
        return;
    }
    doc.build_config_mod_list(None);
    state.unsaved = true;
    state.reload();
}

/// What `SyncLoadouts` reads: the tree titles and versions, every set title and order, and
/// the active selections.
fn set_fingerprint(doc: &BuildDocument) -> u64 {
    let mut hasher = DefaultHasher::new();
    for spec in &doc.tree.specs {
        (&spec.title, &spec.tree_version).hash(&mut hasher);
    }
    doc.tree.active_spec.to_bits().hash(&mut hasher);
    let items = &doc.items;
    (&items.item_set_order, items.active_item_set_id).hash(&mut hasher);
    items.item_set_order.iter().filter_map(|id| items.item_sets.get(id)).for_each(|s| s.title.hash(&mut hasher));
    let skills = &doc.skills;
    (&skills.skill_set_order, skills.active_skill_set_id).hash(&mut hasher);
    skills.skill_set_order.iter().filter_map(|id| skills.skill_sets.get(id)).for_each(|s| s.title.hash(&mut hasher));
    let config = &doc.config;
    (&config.config_set_order, config.active_config_set_id).hash(&mut hasher);
    config.config_set_order.iter().filter_map(|id| config.config_sets.get(id)).for_each(|s| s.title.hash(&mut hasher));
    hasher.finish()
}
