//! The build screen's tabs. Each tab owns its view state and draws into the central panel.

pub mod calcs;
pub mod compare;
pub mod config;
pub mod import;
pub mod item_tips;
pub mod items;
pub mod notes;
pub mod outside_undo;
pub mod party;
pub mod set_name;
pub mod skills;
pub mod trade;
pub mod tree;

use eframe::egui::Ui;

use crate::build::state::BuildState;
use crate::settings::Settings;

/// App-wide state a tab may read.
pub struct AppContext<'a> {
    pub settings: &'a Settings,
}

pub trait Tab {
    fn ui(&mut self, ui: &mut Ui, ctx: &AppContext, build: &mut BuildState);
}

/// `build.viewMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabId {
    Import,
    Notes,
    Config,
    Tree,
    Skills,
    Items,
    Calcs,
    Party,
    Compare,
}

impl TabId {
    /// Ctrl+1..7 order of `Build.lua`.
    pub const HOTKEY_ORDER: [TabId; 7] = [TabId::Tree, TabId::Skills, TabId::Items, TabId::Calcs, TabId::Config, TabId::Notes, TabId::Party];

    pub fn view_mode(self) -> &'static str {
        match self {
            TabId::Import => "IMPORT",
            TabId::Notes => "NOTES",
            TabId::Config => "CONFIG",
            TabId::Tree => "TREE",
            TabId::Skills => "SKILLS",
            TabId::Items => "ITEMS",
            TabId::Calcs => "CALCS",
            TabId::Party => "PARTY",
            TabId::Compare => "COMPARE",
        }
    }

    pub fn from_view_mode(mode: &str) -> Self {
        match mode {
            "IMPORT" => TabId::Import,
            "NOTES" => TabId::Notes,
            "CONFIG" => TabId::Config,
            "SKILLS" => TabId::Skills,
            "ITEMS" => TabId::Items,
            "CALCS" => TabId::Calcs,
            "PARTY" => TabId::Party,
            "COMPARE" => TabId::Compare,
            _ => TabId::Tree,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            TabId::Import => "Import/Export Build",
            TabId::Notes => "Notes",
            TabId::Config => "Configuration",
            TabId::Tree => "Tree",
            TabId::Skills => "Skills",
            TabId::Items => "Items",
            TabId::Calcs => "Calcs",
            TabId::Party => "Party",
            TabId::Compare => "Compare",
        }
    }
}
