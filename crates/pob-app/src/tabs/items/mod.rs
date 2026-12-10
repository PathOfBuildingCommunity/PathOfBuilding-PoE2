//! The Items tab (`Classes/ItemsTab.lua` and its controls): equipped slots and item sets,
//! the build's item list, the unique and rare databases, and the display item editor.

mod actions;
mod build_tooltips;
pub(crate) mod db;
mod db_sort;
mod db_ui;
mod display;
mod display_craft;
mod display_variants;
mod list_ui;
mod migrate;
pub(crate) mod model;
mod popups;
mod runes;
pub(crate) mod sets;
mod shared_list;
mod slots;
mod slots_ui;
mod stat_sort;
pub(crate) mod tooltip;
pub(crate) mod tooltip_ui;
mod trader;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod socket_tests;
#[cfg(test)]
mod sort_tests;
#[cfg(test)]
mod spec_items_tab;
#[cfg(test)]
mod spec_crafted_affix_limits;
#[cfg(test)]
mod spec_augments;
#[cfg(test)]
mod spec_character_runes;
#[cfg(test)]
mod spec_item_lists;
#[cfg(test)]
mod spec_item_mods;
#[cfg(test)]
mod spec_item_variants;
#[cfg(test)]
mod port_tests;

use std::hash::{DefaultHasher, Hash, Hasher};

use eframe::egui::{self, Key, Modifiers, Ui};
use pob_build::sections::ItemsSection;
use pob_items::{Item, ItemContext};
use pob_tree::NodeId;

pub use self::build_tooltips::BuildTooltips;
pub(crate) use self::slots::validate_weapon_slots;
pub(crate) use self::slots_ui::DragItem;
use self::actions::{Action, Edit};
use self::model::{EnvFlags, Model, SlotView};
use self::slots::WeaponFlags;
use self::tooltip::TipContext;
use self::tooltip_ui::TooltipCache;
use super::compare::buy_similar::{BuySimilarPopup, SiteStats, TradePrefs};
use super::trade::TraderWindow;
use super::tree::manage_specs::ManageSpecs;
use super::{AppContext, Tab};
use crate::build::state::BuildState;
use crate::settings::Settings;

const MAX_UNDO: usize = 100;
/// `height < 980`: below this the tab shows one item database at a time.
const STACKED_DB_HEIGHT: f32 = 980.0;
const SLOTS_WIDTH: f32 = 430.0;
const LIST_WIDTH: f32 = 370.0;

/// A copy of everything an item edit can change, for Ctrl+Z.
#[derive(Clone)]
pub struct ItemsUndo {
    items: ItemsSection,
    jewels: std::collections::BTreeMap<u32, u32>,
}

impl ItemsUndo {
    /// The build's items as they are, before an edit.
    pub fn capture(build: &BuildState) -> Self {
        Self { items: build.doc.items.clone(), jewels: build.spec().jewels.clone() }
    }
}

pub struct ItemsTab {
    model: Option<Model>,
    fingerprint: u64,
    db_loaded: bool,
    list: list_ui::ListState,
    db: db_ui::DbState,
    shared: shared_list::SharedListState,
    display: Option<display::DisplayState>,
    /// Whether a display item was shown last frame, to snap the view when that changes.
    had_display: bool,
    popup: Option<popups::Popup>,
    last_craft: Option<popups::CraftChoice>,
    craft_sort: display_craft::CraftSort,
    buy_similar: Option<BuySimilarPopup>,
    trade_prefs: TradePrefs,
    manage_specs: Option<ManageSpecs>,
    tips: TooltipCache,
    undo: Vec<ItemsUndo>,
    redo: Vec<ItemsUndo>,
    trader: TraderWindow,
    trader_login: trader::TraderLogin,
    /// The slot to show with its dropdown open on the next draw.
    focus_slot: Option<String>,
    /// Edits requested from outside the tab, applied on its next draw.
    pending: Vec<Action>,
}

impl Default for ItemsTab {
    fn default() -> Self {
        Self::new()
    }
}

impl ItemsTab {
    pub fn new() -> Self {
        Self {
            model: None,
            fingerprint: 0,
            db_loaded: false,
            list: Default::default(),
            db: Default::default(),
            shared: Default::default(),
            display: None,
            had_display: false,
            popup: None,
            last_craft: None,
            craft_sort: Default::default(),
            buy_similar: None,
            trade_prefs: TradePrefs::default(),
            manage_specs: None,
            tips: TooltipCache::default(),
            undo: Vec::new(),
            redo: Vec::new(),
            trader: TraderWindow::new(),
            trader_login: Default::default(),
            focus_slot: None,
            pending: Vec::new(),
        }
    }

    /// `EquipItemInSet`: an item dropped on the sidebar's minion item-set dropdown goes into
    /// its primary slot of that set (the second slot with Shift).
    pub fn equip_in_set(&mut self, item: DragItem, set_id: u32, second: bool) {
        self.pending.push(Action::EquipInSet { item, set_id, second });
    }

    /// The tree's right-click on an allocated jewel socket: focuses the socket's slot with
    /// its dropdown open. Returns false, leaving the view as it is, when the slot is disabled
    /// (no item fits it).
    pub fn focus_socket(&mut self, settings: &Settings, build: &BuildState, node: NodeId) -> bool {
        self.sync(build, &db::item_context(settings));
        let Some(model) = &self.model else { return false };
        let flags = env_flags(build);
        let spec = build.spec();
        let views = model.slot_views(&build.doc.items, &flags, Some(&spec));
        let Some(view) = views.iter().find(|v| v.def.node_id == Some(node)) else { return false };
        if model.slot_options(&build.doc.items, &flags, Some(&spec), &view.def.name).is_empty() {
            return false;
        }
        self.focus_slot = Some(view.def.name.clone());
        true
    }

    /// Reparses the items when the document's items changed (an edit, an import, an undo)
    /// or the unique database finished loading.
    fn sync(&mut self, build: &BuildState, ctx: &ItemContext) {
        let loaded = db::item_dbs().is_some();
        let fingerprint = fingerprint(&build.doc.items);
        if self.model.is_some() && fingerprint == self.fingerprint && loaded == self.db_loaded {
            return;
        }
        self.model = Some(Model::load(ctx, &build.doc.items));
        self.fingerprint = fingerprint;
        self.db_loaded = loaded;
        self.tips.clear();
    }

    /// `AddUndoState` for item edits made outside the tab (character import, the Compare
    /// tab's item set switch and Copy/Equip): each state is the items before one edit.
    pub fn record_outside_undo(&mut self, states: Vec<ItemsUndo>) {
        if states.is_empty() {
            return;
        }
        for state in states {
            self.push_undo(state);
        }
        self.redo.clear();
    }

    fn push_undo(&mut self, state: ItemsUndo) {
        self.undo.push(state);
        if self.undo.len() > MAX_UNDO {
            self.undo.remove(0);
        }
    }

    fn restore(build: &mut BuildState, snapshot: ItemsUndo) {
        build.doc.items = snapshot.items;
        build.spec_mut().jewels = snapshot.jewels;
        build.spec_mut().build_cluster_jewel_graphs();
        build.unsaved = true;
        build.rebuild();
    }

    fn apply_actions(&mut self, build: &mut BuildState, settings: &Settings, ctx: &ItemContext, flags: EnvFlags, views: &[SlotView], actions: Vec<Action>) {
        if actions.is_empty() {
            return;
        }
        let before = ItemsUndo::capture(build);
        let mut changed = false;
        for action in actions {
            match action {
                Action::Undo => self.step_history(build, true),
                Action::Redo => self.step_history(build, false),
                Action::OpenTrader => self.trader.open(build, settings),
                Action::ManageSpecs => self.manage_specs = Some(ManageSpecs::default()),
                Action::BuySimilar => self.open_buy_similar(build, ctx, flags, views),
                action => {
                    let Some(model) = self.model.as_mut() else { return };
                    let mut edit = Edit { build: &mut *build, model, ctx, flags, views };
                    changed |= actions::apply(&mut edit, action);
                }
            }
        }
        self.tips.clear();
        if !changed {
            return;
        }
        self.push_undo(before);
        self.redo.clear();
        let spec = build.calc.spec.clone();
        sets::normalize_sets(&mut build.doc.items, Some(&spec.borrow()));
        build.unsaved = true;
        build.rebuild();
    }

    /// Undo (`undo`) or redo the last item edit.
    pub(crate) fn step_history(&mut self, build: &mut BuildState, undo: bool) {
        let (from, to) = if undo { (&mut self.undo, &mut self.redo) } else { (&mut self.redo, &mut self.undo) };
        let Some(state) = from.pop() else { return };
        to.push(ItemsUndo::capture(build));
        Self::restore(build, state);
    }

    /// `buySimilar.openPopup` for the display item, searched for in its comparison slot.
    fn open_buy_similar(&mut self, build: &BuildState, ctx: &ItemContext, flags: EnvFlags, views: &[SlotView]) {
        let (Some(display), Some(model)) = (&self.display, &self.model) else { return };
        let slot = stat_sort::comparison_slot(build, model, views, &flags, &display.item);
        self.buy_similar = Some(BuySimilarPopup::new(ctx, &display.item, &slot, &SiteStats));
    }

    /// The item Ctrl+C copies: the hovered list entry, else the selected one.
    fn copy_text(&self, cx: &TipContext) -> Option<String> {
        let stored = |id: Option<i64>| id.and_then(|id| cx.model.items.get(&id)).map(|item| item.clone().build_raw(cx.item_ctx));
        stored(self.list.hovered)
            .or_else(|| self.db.hovered.clone())
            .or_else(|| self.shared.hovered.clone())
            .or_else(|| stored(self.list.selected))
            .or_else(|| self.db.selected_raw())
            .or_else(|| self.shared.selected_raw(cx))
    }

    fn shortcuts(&mut self, ui: &Ui, build: &BuildState, ctx: &ItemContext, migrate: bool, actions: &mut Vec<Action>) {
        if self.popup.is_some() {
            return;
        }
        let paste = ui.input(|i| {
            i.events.iter().find_map(|e| match e {
                egui::Event::Paste(text) => Some(text.clone()),
                _ => None,
            })
        });
        let text_focused = ui.ctx().text_edit_focused();
        if let Some(text) = paste.filter(|_| !text_focused) {
            let shift = ui.input(|i| i.modifiers.shift);
            if let Some(model) = &self.model {
                self.display = display::from_raw(ctx, &text, true, model, &build.doc.items, migrate).map(display::DisplayState::new).or(self.display.take());
            }
            if shift && let Some(item) = self.display.as_ref().and_then(|d| d.add_action()) {
                actions.push(item);
                self.display = None;
            }
        }
        if text_focused {
            return;
        }
        let pressed = |key: Key| ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, key));
        if pressed(Key::Z) {
            actions.push(Action::Undo);
        }
        if pressed(Key::Y) {
            actions.push(Action::Redo);
        }
        if pressed(Key::D) {
            actions.push(Action::ToggleStatDifferences);
        }
        if pressed(Key::F) {
            self.db.focus_search = true;
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter))
            && let Some(action) = self.display.as_ref().and_then(|d| d.add_action())
        {
            actions.push(action);
            self.display = None;
        }
    }
}

impl Tab for ItemsTab {
    fn ui(&mut self, ui: &mut Ui, app: &AppContext, build: &mut BuildState) {
        let ctx = db::item_context(app.settings);
        self.sync(build, &ctx);
        let flags = env_flags(build);
        let views = {
            let spec = build.spec();
            self.model.as_ref().map(|m| m.slot_views(&build.doc.items, &flags, Some(&spec))).unwrap_or_default()
        };
        let mut actions = std::mem::take(&mut self.pending);
        self.shortcuts(ui, build, &ctx, app.settings.migrate_augments, &mut actions);
        let shift = ui.input(|i| i.modifiers.shift);
        let Some(model) = self.model.as_ref() else { return };
        let cx = TipContext {
            build,
            settings: app.settings,
            item_ctx: &ctx,
            model,
            views: &views,
            flags,
            show_stat_differences: build.doc.items.show_stat_differences,
            in_items_tab: true,
            shift,
        };
        let view = ui.max_rect();
        let portrait = ui.ctx().content_rect().height() > ui.ctx().content_rect().width();
        let stacked = view.height() >= STACKED_DB_HEIGHT;
        let mut area = egui::ScrollArea::both().id_salt("items_tab_scroll").auto_shrink([false, false]);
        let has_display = self.display.is_some();
        if has_display != self.had_display {
            area = area.horizontal_scroll_offset(if has_display { 100_000.0 } else { 0.0 });
            self.had_display = has_display;
        }
        area.show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.set_width(SLOTS_WIDTH);
                    slots_ui::show(ui, &cx, &mut self.tips, &mut self.display, &mut self.popup, &mut self.focus_slot, &mut actions);
                    if portrait {
                        ui.add_space(40.0);
                        lists(ui, &cx, &mut self.list, &mut self.db, &mut self.tips, &mut self.display, &mut self.popup, &mut actions, (stacked, view.bottom()));
                    }
                });
                if !portrait {
                    ui.add_space(16.0);
                    ui.vertical(|ui| {
                        ui.set_width(LIST_WIDTH);
                        lists(ui, &cx, &mut self.list, &mut self.db, &mut self.tips, &mut self.display, &mut self.popup, &mut actions, (stacked, view.bottom()));
                    });
                }
                ui.add_space(16.0);
                ui.vertical(|ui| {
                    ui.set_min_width(470.0);
                    if self.display.is_none() {
                        display::show_start(ui, &cx, &mut self.popup, self.last_craft);
                        ui.add_space(8.0);
                        shared_list::show(ui, &cx, &mut self.shared, &mut self.tips, &mut self.display);
                    } else {
                        display::show(ui, &cx, &mut self.display, &mut self.popup, &mut self.tips, &mut self.craft_sort, &mut actions);
                    }
                });
            });
        });
        popups::show(ui.ctx(), &cx, &mut self.popup, &mut self.display, &mut self.tips, &mut self.last_craft, &mut actions);
        if self.popup.is_none()
            && copy_requested(ui)
            && let Some(text) = self.copy_text(&cx)
        {
            ui.ctx().copy_text(text.replace('\n', "\r\n"));
        }
        if let Some(popup) = &mut self.buy_similar
            && !popup.show(ui.ctx(), &mut self.trade_prefs)
        {
            self.buy_similar = None;
        }
        self.trader_ui(ui.ctx(), app, build, &ctx, flags, &views, &mut actions);
        self.apply_actions(build, app.settings, &ctx, flags, &views, actions);
        if let Some(manage) = &mut self.manage_specs
            && !manage.show(ui.ctx(), build)
        {
            self.manage_specs = None;
        }
    }
}

/// The build's item list, then the databases below it; `(stacked, bottom)` as `db_ui::show`
/// takes them.
#[allow(clippy::too_many_arguments)]
fn lists(
    ui: &mut Ui,
    cx: &TipContext,
    list: &mut list_ui::ListState,
    db: &mut db_ui::DbState,
    tips: &mut TooltipCache,
    display: &mut Option<display::DisplayState>,
    popup: &mut Option<popups::Popup>,
    actions: &mut Vec<Action>,
    (stacked, bottom): (bool, f32),
) {
    list_ui::show(ui, cx, list, tips, display, popup, actions);
    ui.add_space(12.0);
    db_ui::show(ui, cx, db, tips, display, actions, stacked, bottom);
}

impl ItemsTab {
    /// Draws the trader window when it is open and queues what its events ask for.
    #[allow(clippy::too_many_arguments)]
    fn trader_ui(&mut self, ctx: &egui::Context, app: &AppContext, build: &mut BuildState, item_ctx: &ItemContext, flags: EnvFlags, views: &[SlotView], actions: &mut Vec<Action>) {
        self.trader_login.poll(ctx);
        let Some(model) = self.model.as_ref() else { return };
        let tips = std::cell::RefCell::new(&mut self.tips);
        let host = trader::ItemsHost { model, ctx: item_ctx, flags, settings: app.settings, views, tips };
        let events = self.trader.show(ctx, app, build, &host);
        let cx = trader::EventContext { build, settings: app.settings, host: &host, views };
        trader::handle_events(events, ctx, &cx, &mut self.trader_login, actions);
    }
}

fn copy_requested(ui: &Ui) -> bool {
    ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy))) && !ui.ctx().text_edit_focused()
}

/// `colorCodes[rarity]`.
pub fn rarity_code(rarity: &str) -> &'static str {
    pob_items::color::color_code(rarity).unwrap_or("^7")
}

/// The keystone and slot flags of the last calculation.
pub(crate) fn env_flags(build: &BuildState) -> EnvFlags {
    let Some(env) = &build.env else { return EnvFlags::default() };
    let flag = |name: &str| env.mod_db.flag(None, &[name]);
    EnvFlags {
        weapon: WeaponFlags {
            giants_blood: flag("GiantsBlood"),
            instruments_of_power: flag("InstrumentsOfPower"),
            lord_of_the_wilds: flag("LordOfTheWilds"),
            arcane_archery: flag("ArcaneArchery"),
        },
        additional_ring_slot: flag("AdditionalRingSlot"),
        socket_runes_on_character: flag("SocketRunesOnCharacter"),
    }
}

pub(crate) fn fingerprint(items: &ItemsSection) -> u64 {
    let mut hasher = DefaultHasher::new();
    for entry in &items.items {
        (entry.id.map(f64::to_bits), entry.variant.map(f64::to_bits), &entry.raw).hash(&mut hasher);
        entry.variant_alt.iter().for_each(|v| v.map(f64::to_bits).hash(&mut hasher));
    }
    hasher.finish()
}

/// A stored item copied for editing as the display item, keeping its id.
fn display_copy(ctx: &ItemContext, item: &Item) -> Item {
    let mut stored = item.clone();
    let raw = stored.build_raw(ctx);
    let mut copy = Item::new(ctx, &raw, None, false);
    copy.id = item.id;
    copy
}
