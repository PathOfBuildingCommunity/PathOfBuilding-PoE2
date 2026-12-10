//! The trader window hooked into the tab (`self.tradeQuery`): the items tab helpers
//! fetched items go through, and the window's events turned into item edits.

use std::cell::RefCell;
use std::rc::Rc;

use eframe::egui;
use pob_items::{Item, ItemContext};

use super::actions::Action;
use super::display;
use super::migrate::copy_anoints_and_augments;
use super::model::{EnvFlags, Model, SlotView};
use super::runes::{is_socket_bound_rune, valid_runes_for_item};
use super::slots::is_item_valid_for_slot;
use super::tooltip::{ItemOrigin, TipContext, Tooltip};
use super::tooltip_ui::TooltipCache;
use crate::build::state::BuildState;
use crate::settings::{ApiTokens, Settings, SettingsChange};
use crate::tabs::import::{api_transport, refresh_tokens, start_login};
use crate::tabs::import::task::Task;
use crate::tabs::trade::{TraderEvent, TraderHost};

/// `ItemsTab:IsItemValidForSlot`, `CopyAnointsAndAugments`, `AddItemTooltip` and the
/// augment removal of `TradeQuery`, over the tab's parsed items.
pub struct ItemsHost<'a> {
    pub model: &'a Model,
    pub ctx: &'a ItemContext<'a>,
    pub flags: EnvFlags,
    pub settings: &'a Settings,
    pub views: &'a [SlotView],
    pub tips: RefCell<&'a mut TooltipCache>,
}

impl TraderHost for ItemsHost<'_> {
    fn is_item_valid_for_slot(&self, build: &BuildState, item: &Item, slot_name: &str) -> bool {
        let Some(set) = build.doc.items.active_item_set() else { return false };
        let spec = build.spec();
        is_item_valid_for_slot(item, slot_name, &self.model.check(set, &self.flags, Some(&spec)))
    }

    fn copy_anoints_and_augments(&self, build: &BuildState, item: &mut Item, slot_name: &str) {
        let Some(set) = build.doc.items.active_item_set() else { return };
        let slot = Some(slot_name).filter(|s| !s.is_empty());
        copy_anoints_and_augments(self.ctx, item, &self.model.items, set, true, true, slot);
    }

    /// Sockets are kept as they are, so exceptional or corrupted sockets still show.
    fn remove_augments(&self, _build: &BuildState, item: &mut Item) {
        let valid = valid_runes_for_item(item);
        for rune in item.runes.iter_mut() {
            if !is_socket_bound_rune(rune, &valid) {
                *rune = "None".into();
            }
        }
        item.update_runes(self.ctx);
    }

    fn item_tooltip(&self, build: &BuildState, raw: &str, slot_name: Option<&str>, db_mode: bool) -> Option<Rc<Tooltip>> {
        let item = Item::new(self.ctx, raw, None, false);
        item.base?;
        let cx = TipContext {
            build,
            settings: self.settings,
            item_ctx: self.ctx,
            model: self.model,
            views: self.views,
            flags: self.flags,
            show_stat_differences: build.doc.items.show_stat_differences,
            in_items_tab: true,
            shift: false,
        };
        let slot = slot_name.and_then(|name| self.views.iter().find(|v| v.def.name == name));
        Some(self.tips.borrow_mut().get(&cx, &item, ItemOrigin::Other, slot, db_mode))
    }
}

/// The OAuth login the trader's button starts, or the refresh of an expired token when
/// the window opens; the new tokens are saved in the settings.
#[derive(Default)]
pub struct TraderLogin {
    task: Option<Task<ApiTokens>>,
    refreshing: bool,
}

impl TraderLogin {
    pub fn poll(&mut self, ctx: &egui::Context) {
        let Some(result) = self.task.as_ref().and_then(Task::poll) else { return };
        self.task = None;
        match result {
            Ok(tokens) => crate::settings::request(ctx, SettingsChange::ApiTokens(Some(tokens))),
            // `ValidateAuth`'s failed refresh: `ResetDetails`.
            Err(_) if self.refreshing => crate::settings::request(ctx, SettingsChange::ApiTokens(None)),
            Err(e) => eprintln!("trader login: {e:#}"),
        }
    }
}

/// Turns the window's events into the tab's actions.
pub fn handle_events(events: Vec<TraderEvent>, ctx: &egui::Context, cx: &EventContext, login: &mut TraderLogin, actions: &mut Vec<Action>) {
    for event in events {
        match event {
            TraderEvent::SetActiveItemSet(id) => actions.push(Action::SetActiveSet(id)),
            TraderEvent::Import { raw, slot_name } => actions.extend(import_action(cx, &raw, slot_name.as_deref())),
            TraderEvent::Login | TraderEvent::RefreshLogin(_) if login.task.is_some() => {}
            TraderEvent::Login => {
                login.task = Some(start_login(ctx));
                login.refreshing = false;
            }
            TraderEvent::RefreshLogin(tokens) => {
                login.task = Some(Task::spawn(ctx, move || refresh_tokens(&mut api_transport()?, &tokens)));
                login.refreshing = true;
            }
            TraderEvent::Logout => crate::settings::request(ctx, SettingsChange::ApiTokens(None)),
        }
    }
}

/// What "Import Item" reads from the tab.
pub struct EventContext<'a> {
    pub build: &'a BuildState,
    pub settings: &'a Settings,
    pub host: &'a ItemsHost<'a>,
    pub views: &'a [SlotView],
}

/// `CreateDisplayItemFromRaw`, `AddDisplayItem(true)`, then equip it in the searched slot
/// when that slot is shown and takes it.
fn import_action(cx: &EventContext, raw: &str, slot_name: Option<&str>) -> Option<Action> {
    let host = cx.host;
    let item = display::from_raw(host.ctx, raw, false, host.model, &cx.build.doc.items, cx.settings.migrate_augments)?;
    let equip = slot_name.filter(|name| {
        let Some(view) = cx.views.iter().find(|v| v.def.name == *name) else { return false };
        let label_matches = view.def.node_id.is_some() || view.def.label == *name;
        label_matches && view.shown && host.is_item_valid_for_slot(cx.build, &item, name)
    });
    Some(Action::AddItem { item: Box::new(item), index: None, equip: equip.map(str::to_string), auto_equip: false })
}
