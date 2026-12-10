//! "All items": the build's item list (`ItemListControl`).

use std::collections::BTreeSet;

use eframe::egui::{self, Color32, FontId, Sense, Ui};
use pob_build::loadouts::Loadouts;
use pob_build::sections::ItemSet;
use pob_engine::LATEST_TREE_VERSION;
use pob_items::Item;

use super::actions::Action;
use super::display::{DisplayState, show_stored};
use super::popups::Popup;
use super::rarity_code;
use super::slots_ui::DragItem;
use super::tooltip::{ItemOrigin, TipContext};
use super::tooltip_ui::{TooltipCache, on_hover};
use crate::links::{open_item_wiki, wiki_key_released};
use crate::format::colored_job;
use crate::widgets::list::{self, List, drag_text};

const EMPTY_TEXT: &str = "^x7F7F7FThis is the list of items that have been added to this build.\nYou can add items to this list by dragging them from\none of the other lists, or by clicking 'Add to build' when\nviewing an item.";
const ROW_HEIGHT: f32 = 18.0;

#[derive(Default)]
pub struct ListState {
    /// Index into the loadout filter list; 0 is "Any Loadout".
    filter: usize,
    /// The chosen filter's text, which stays chosen when the list changes around it.
    filter_name: String,
    pub selected: Option<i64>,
    /// The item under the pointer this frame, for Ctrl+C.
    pub hovered: Option<i64>,
}

impl ListState {
    /// `UpdateLoadoutList` and `UpdateList`: the filters, staying on the chosen one by name,
    /// and the item ids it lists; a selection the filter hides is dropped.
    pub(super) fn update(&mut self, cx: &TipContext, loadouts: &Loadouts) -> (Vec<String>, Vec<i64>) {
        let filters = loadout_filters(cx, loadouts);
        if filters.get(self.filter) != Some(&self.filter_name) {
            self.filter = filters.iter().position(|f| *f == self.filter_name).unwrap_or(0);
        }
        let order = cx.model.order(&cx.build.doc.items);
        let list: Vec<i64> = match self.filter {
            0 => order,
            _ => order.into_iter().filter(|id| filter_matches(cx, loadouts, &filters[self.filter], self.filter, *id)).collect(),
        };
        if self.selected.is_some_and(|s| !list.contains(&s)) {
            self.selected = None;
        }
        (filters, list)
    }

    pub(super) fn choose_filter(&mut self, filters: &[String], index: usize) {
        self.filter = index;
        self.filter_name = filters[index].clone();
    }

    /// `isMutable`: only the unfiltered list reorders by dragging.
    pub(super) fn is_mutable(&self) -> bool {
        self.filter == 0
    }
}

pub fn show(ui: &mut Ui, cx: &TipContext, state: &mut ListState, tips: &mut TooltipCache, display: &mut Option<DisplayState>, popup: &mut Option<Popup>, actions: &mut Vec<Action>) {
    let doc = &cx.build.doc.items;
    let loadouts = Loadouts::sync(&cx.build.doc, LATEST_TREE_VERSION);
    let (filters, list) = state.update(cx, &loadouts);
    let order = cx.model.order(doc);
    ui.label(egui::RichText::new("All items:").strong());
    ui.horizontal(|ui| {
        let mut filter = state.filter;
        crate::widgets::dropdown::Dropdown::new("item_list_filter").width(110.0).fit_entries().show_index(ui, &mut filter, &filters);
        state.choose_filter(&filters, filter);
        if ui.button("Sort").clicked() {
            actions.push(Action::SortItems);
        }
        let any = !order.is_empty();
        if ui.add_enabled(any, egui::Button::new("Del Unused")).clicked() {
            actions.push(Action::DeleteItems(unused_items(cx, &loadouts)));
        }
        if ui.add_enabled(any, egui::Button::new("Del All")).clicked() {
            *popup = Some(Popup::confirm("Delete All", "Are you sure you want to delete all items in this build?", "Delete", Action::DeleteItems(order.clone())));
        }
        if ui.add_enabled(state.selected.is_some(), egui::Button::new("Delete")).clicked()
            && let Some(id) = state.selected
        {
            request_delete(cx, id, popup, actions);
            state.selected = None;
        }
    });
    let item_list = List::new(ui, "item_list");
    let keys = item_list.keys(ui, state.selected.and_then(|s| list.iter().position(|id| *id == s)), list.len());
    if let Some(index) = keys.select {
        state.selected = Some(list[index]);
    }
    if keys.delete
        && let Some(id) = state.selected
    {
        request_delete(cx, id, popup, actions);
        state.selected = None;
    }
    let receiving = egui::DragAndDrop::payload::<DragItem>(ui.ctx()).is_some_and(|p| matches!(*p, DragItem::Raw(_)));
    let response = list::frame(item_list.has_focus(ui.ctx()), receiving)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::ScrollArea::vertical().id_salt("item_list_scroll").min_scrolled_height(260.0).max_height(260.0).auto_shrink([false, false]).show(ui, |ui| {
                if list.is_empty() {
                    ui.label(colored_job(EMPTY_TEXT, FontId::proportional(13.0), Color32::WHITE));
                }
                state.hovered = None;
                let area = ui.max_rect();
                for (index, id) in list.iter().enumerate() {
                    let Some(item) = cx.model.items.get(id) else { continue };
                    let mutable = state.is_mutable();
                    let response = row(ui, cx, state, tips, display, actions, item, *id, index, mutable);
                    item_list.row(&response, index);
                    drag_text(&response, format!("{}{}", rarity_code(&item.rarity), item.name), Some(area));
                }
            });
        })
        .response;
    item_list.finish(ui, response.rect);
    receive_drop(cx, &response, actions, list.len());
}

#[allow(clippy::too_many_arguments)]
fn row(ui: &mut Ui, cx: &TipContext, state: &mut ListState, tips: &mut TooltipCache, display: &mut Option<DisplayState>, actions: &mut Vec<Action>, item: &Item, id: i64, index: usize, mutable: bool) -> egui::Response {
    let text = format!("{}{}{}", rarity_code(&item.rarity), item.name, used_suffix(cx, id));
    let label = egui::Button::selectable(state.selected == Some(id), colored_job(&text, FontId::proportional(14.0), Color32::WHITE)).min_size(egui::vec2(ui.available_width(), ROW_HEIGHT));
    let response = ui.add(label).interact(Sense::click_and_drag());
    response.dnd_set_drag_payload(DragItem::Stored(id));
    if response.hovered() {
        state.hovered = Some(id);
        let tt = tips.get(cx, item, ItemOrigin::Stored(id), None, false);
        on_hover(&response, &tt);
        if wiki_key_released(ui.ctx()) {
            open_item_wiki(item);
        }
    }
    if mutable
        && let Some(payload) = response.dnd_hover_payload::<DragItem>()
        && let Some(before) = before_marker(ui, &response, index, &payload, cx)
        && response.dnd_release_payload::<DragItem>().is_some()
    {
        actions.push(dropped_on_row(cx, &payload, before));
    }
    if response.drag_started() {
        state.selected = Some(id);
    }
    if response.double_clicked() {
        *display = show_stored(cx.item_ctx, &cx.model.items, id);
        return response;
    }
    if !response.clicked() {
        return response;
    }
    state.selected = Some(id);
    let mods = ui.input(|i| i.modifiers);
    if mods.command {
        actions.push(Action::QuickEquip { id, second: mods.shift });
    }
    response
}

/// The insert position under the pointer, with its marker drawn; a stored item's own
/// position (where the drop changes nothing) has none.
fn before_marker(ui: &Ui, response: &egui::Response, index: usize, payload: &DragItem, cx: &TipContext) -> Option<usize> {
    let pointer = ui.ctx().pointer_interact_pos().filter(|p| response.rect.contains(*p))?;
    let before = if pointer.y < response.rect.center().y { index } else { index + 1 };
    if let DragItem::Stored(id) = payload
        && list::reorder_target(stored_position(cx, *id)?, before).is_none()
    {
        return None;
    }
    list::insert_marker(ui, response, index)
}

/// A drop on a row inserts there (`selDragIndex`): stored items move (`OnOrderChange`),
/// database items are added (`ReceiveDrag`).
fn dropped_on_row(cx: &TipContext, payload: &DragItem, before: usize) -> Action {
    match payload {
        DragItem::Stored(id) => {
            let from = stored_position(cx, *id).unwrap_or(0);
            Action::MoveItem { from, to: list::reorder_target(from, before).unwrap_or(from) }
        }
        DragItem::Raw(raw) => add_raw(cx, raw, Some(before)),
    }
}

fn stored_position(cx: &TipContext, id: i64) -> Option<usize> {
    cx.build.doc.items.items.iter().position(|e| e.id == Some(id as f64))
}

/// `ItemListControl:ReceiveDrag` past the last row.
fn receive_drop(cx: &TipContext, response: &egui::Response, actions: &mut Vec<Action>, len: usize) {
    let Some(payload) = response.dnd_release_payload::<DragItem>() else { return };
    if let DragItem::Raw(raw) = &*payload {
        actions.push(add_raw(cx, raw, Some(len)));
    }
}

fn add_raw(cx: &TipContext, raw: &str, index: Option<usize>) -> Action {
    let mut item = Item::new(cx.item_ctx, raw, None, false);
    item.normalise_quality(cx.item_ctx);
    Action::AddItem { item: Box::new(item), index, equip: None, auto_equip: false }
}

/// `OnSelDelete`: confirms first when the item is in use.
fn request_delete(cx: &TipContext, id: i64, popup: &mut Option<Popup>, actions: &mut Vec<Action>) {
    let Some(item) = cx.model.items.get(&id) else { return };
    let doc = &cx.build.doc.items;
    let set_title = |set: u32| doc.item_sets.get(&set).map_or("Default".to_string(), |s| s.title.clone());
    let message = if let Some((view, set)) = cx.model.equipped_slot(doc, cx.views, id) {
        let in_set = set.map(|s| format!(" in set '{}'", set_title(s))).unwrap_or_default();
        Some(format!("{} is currently equipped in {}{in_set}.\nAre you sure you want to delete it?", item.name, view.def.label))
    } else if let Some(set) = equipped_set(cx, id, true) {
        Some(format!("{} is currently equipped in a Socket in set '{set}'.\nAre you sure you want to delete it?", item.name))
    } else {
        socketed_tree(cx, id, true).map(|tree| format!("{} is currently equipped in passive tree '{tree}'.\nAre you sure you want to delete it?", item.name))
    };
    match message {
        Some(message) => *popup = Some(Popup::confirm("Delete Item", &message, "Delete", Action::DeleteItems(vec![id]))),
        None => actions.push(Action::DeleteItems(vec![id])),
    }
}

/// "Del Unused": the items used by no set, slot or tree of the whole build, whatever the
/// filter shows.
pub(super) fn unused_items(cx: &TipContext, loadouts: &Loadouts) -> Vec<i64> {
    cx.model.order(&cx.build.doc.items).into_iter().filter(|id| filter_matches(cx, loadouts, "", 2, *id)).collect()
}

/// `UpdateLoadoutList`: the fixed entries, the top bar's loadouts, then the item set
/// titles, each once.
fn loadout_filters(cx: &TipContext, loadouts: &Loadouts) -> Vec<String> {
    let mut list: Vec<String> = ["Any Loadout", "Current Loadout", "Unused Items"].map(String::from).to_vec();
    let doc = &cx.build.doc.items;
    let titles = doc.item_set_order.iter().filter_map(|id| doc.item_sets.get(id)).map(|set| set.title.as_str());
    for name in loadouts.names().chain(titles) {
        if !list.iter().any(|entry| entry == name) {
            list.push(name.to_string());
        }
    }
    list
}

pub(super) fn filter_matches(cx: &TipContext, loadouts: &Loadouts, filter: &str, index: usize, id: i64) -> bool {
    if index == 2 {
        return cx.model.equipped_slot(&cx.build.doc.items, cx.views, id).is_none() && equipped_set(cx, id, false).is_none() && socketed_tree(cx, id, false).is_none();
    }
    let (set, spec_index) = match index {
        1 => (cx.build.doc.items.active_item_set(), Some((cx.build.doc.tree.active_spec.max(1.0) as usize) - 1)),
        _ => filter_sets(cx, loadouts, filter),
    };
    if set.is_some_and(|s| s.slots().any(|slot| slot.item_id == Some(id as f64))) {
        return true;
    }
    spec_index.is_some_and(|i| tree_jewels(cx, i).contains(&id))
}

/// The item set and tree (0-based) a loadout filter names: by title without its
/// "[version] " prefix, else the only one, else through the name's `{link}`.
fn filter_sets<'c>(cx: &'c TipContext, loadouts: &Loadouts, filter: &str) -> (Option<&'c ItemSet>, Option<usize>) {
    let doc = &cx.build.doc.items;
    let title = pob_lua_pattern::replace(filter, "^%[[^%]]+%]%s*", "");
    let link = pob_lua_pattern::matches(filter, "{(%w+)}").map(|c| c.str(0).into_owned());
    let sets: Vec<&ItemSet> = doc.item_set_order.iter().filter_map(|id| doc.item_sets.get(id)).collect();
    let set = sets
        .iter()
        .copied()
        .find(|s| s.title == title)
        .or_else(|| (sets.len() == 1).then(|| sets[0]))
        .or_else(|| link.as_deref().and_then(|l| loadouts.item_link(l)).and_then(|id| doc.item_sets.get(&id)));
    let specs = &cx.build.doc.tree.specs;
    let spec = specs
        .iter()
        .position(|s| s.title.as_deref().unwrap_or("Default") == title)
        .or((specs.len() == 1).then_some(0))
        .or_else(|| link.as_deref().and_then(|l| loadouts.tree_link(l)).map(|i| i - 1));
    (set, spec)
}

/// `FindEquippedItemSocket`: the title of a set holding the item, other than the active
/// set when `exclude_active`.
fn equipped_set(cx: &TipContext, id: i64, exclude_active: bool) -> Option<String> {
    let doc = &cx.build.doc.items;
    let mut found = None;
    let mut match_active = false;
    for (set_id, set) in &doc.item_sets {
        if !set.slots().any(|s| s.item_id == Some(id as f64)) {
            continue;
        }
        if exclude_active && (*set_id == doc.active_item_set_id || match_active) {
            found = None;
            match_active = true;
        } else {
            found = Some(set.title.clone());
        }
    }
    found
}

/// `FindSocketedJewel`: the title of a tree socketing the item in an allocated socket.
fn socketed_tree(cx: &TipContext, id: i64, exclude_active: bool) -> Option<String> {
    if cx.model.items.get(&id).and_then(|i| i.item_type.as_deref()) != Some("Jewel") {
        return None;
    }
    let specs = &cx.build.doc.tree.specs;
    let active = (cx.build.doc.tree.active_spec.max(1.0) as usize) - 1;
    let mut found = None;
    let mut match_active = false;
    for index in (0..specs.len()).rev() {
        if !tree_jewels(cx, index).contains(&id) {
            continue;
        }
        if exclude_active && (index == active || match_active) {
            found = None;
            match_active = true;
        } else {
            found = Some(specs[index].title.clone().unwrap_or_else(|| "Default".into()));
        }
    }
    found
}

/// The items socketed in allocated sockets of a tree spec (0-based); the active spec is
/// read from the live spec.
fn tree_jewels(cx: &TipContext, index: usize) -> BTreeSet<i64> {
    let active = (cx.build.doc.tree.active_spec.max(1.0) as usize) - 1;
    if index == active {
        let spec = cx.build.spec();
        return spec.jewels.iter().filter(|(node, _)| spec.alloc_nodes.contains(node)).map(|(_, id)| i64::from(*id)).collect();
    }
    let Some(spec) = cx.build.doc.tree.specs.get(index) else { return BTreeSet::new() };
    let alloc: BTreeSet<&str> = spec.nodes.as_deref().unwrap_or("").split(',').collect();
    spec.sockets.iter().filter(|(node, _)| alloc.contains(node.as_str())).filter_map(|(_, id)| id.parse().ok()).collect()
}

/// `GetRowValue`: where the item is used, when not in the active set and tree.
fn used_suffix(cx: &TipContext, id: i64) -> String {
    if let Some(used) = equipped_set(cx, id, true).or_else(|| socketed_tree(cx, id, true)) {
        return format!("  ^9(Used in '{used}')");
    }
    match cx.model.equipped_slot(&cx.build.doc.items, cx.views, id) {
        None => "  ^9(Unused)".into(),
        Some((_, Some(set))) => format!("  ^9(Used in '{}')", cx.build.doc.items.item_sets.get(&set).map_or("Default", |s| s.title.as_str())),
        Some((_, None)) => String::new(),
    }
}
