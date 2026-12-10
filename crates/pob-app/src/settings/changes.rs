//! Settings changes requested from inside a build screen.
//!
//! Tabs only read the settings (`AppContext::settings`), so a tab that edits a `main.*`
//! value Lua persists with `main:SaveSettings` queues the change on the egui context
//! instead. The app takes the queue after each frame, applies it and saves `Settings.xml`.

use eframe::egui;

use super::{ApiTokens, SharedItemSet, Settings};

const LAST_EXPORT_WEBSITE: &str = "lastExportWebsite";

#[derive(Clone, Debug, PartialEq)]
pub enum SettingsChange {
    /// New tokens after a login or a refresh; `None` logs out.
    ApiTokens(Option<ApiTokens>),
    /// The shared item set list after an edit in the Manage Item Sets popup.
    SharedItemSets(Vec<SharedItemSet>),
    /// The shared item list (raw item texts) after an edit in the Items tab.
    SharedItems(Vec<String>),
    /// `main.lastExportWebsite`: the build sharing site last picked for "Share".
    LastExportWebsite(String),
    /// `main.buildSortMode`: the Compare tab's "Import from Folder" sort.
    BuildSortMode(String),
}

impl Settings {
    pub fn apply(&mut self, change: SettingsChange) {
        match change {
            SettingsChange::ApiTokens(tokens) => self.set_api_tokens(tokens.as_ref()),
            SettingsChange::SharedItemSets(sets) => self.shared_items.sets = sets,
            SettingsChange::SharedItems(items) => self.shared_items.items = items,
            SettingsChange::LastExportWebsite(id) => {
                self.other_misc.insert(LAST_EXPORT_WEBSITE.into(), id);
            }
            SettingsChange::BuildSortMode(mode) => self.build_sort_mode = mode,
        }
    }

    pub fn last_export_website(&self) -> Option<&str> {
        self.other_misc.get(LAST_EXPORT_WEBSITE).map(String::as_str)
    }
}

fn queue_id() -> egui::Id {
    egui::Id::unique("pob_settings_changes")
}

pub fn request(ctx: &egui::Context, change: SettingsChange) {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Vec<SettingsChange>>(queue_id()).push(change));
}

/// The changes requested since the last call, oldest first.
pub fn take_requests(ctx: &egui::Context) -> Vec<SettingsChange> {
    ctx.data_mut(|d| d.remove_temp::<Vec<SettingsChange>>(queue_id())).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_are_queued_in_order() {
        let ctx = egui::Context::default();
        assert!(take_requests(&ctx).is_empty());
        request(&ctx, SettingsChange::ApiTokens(None));
        request(&ctx, SettingsChange::SharedItemSets(Vec::new()));
        assert_eq!(take_requests(&ctx), vec![SettingsChange::ApiTokens(None), SettingsChange::SharedItemSets(Vec::new())]);
        assert!(take_requests(&ctx).is_empty());
    }

    #[test]
    fn applies_shared_sets() {
        let mut settings = Settings::default();
        let set = SharedItemSet { title: Some("Boss".into()), slots: vec![("Helmet".into(), "Rarity: NORMAL\nIron Hat".into())] };
        settings.apply(SettingsChange::SharedItemSets(vec![set.clone()]));
        let reparsed = Settings::parse(&settings.compose()).unwrap();
        assert_eq!(reparsed.shared_items.sets, vec![set]);
    }

    #[test]
    fn saves_the_build_sort_mode() {
        let mut settings = Settings::default();
        settings.apply(SettingsChange::BuildSortMode("LEVEL".into()));
        assert_eq!(Settings::parse(&settings.compose()).unwrap().build_sort_mode, "LEVEL");
    }

    #[test]
    fn remembers_the_export_website() {
        let mut settings = Settings::default();
        assert_eq!(settings.last_export_website(), None);
        settings.apply(SettingsChange::LastExportWebsite("POBBin".into()));
        let reparsed = Settings::parse(&settings.compose()).unwrap();
        assert_eq!(reparsed.last_export_website(), Some("POBBin"));
    }
}
