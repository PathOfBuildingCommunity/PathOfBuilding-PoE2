//! "Shared items" (`SharedItemListControl`): items shared between every build, kept in the
//! settings. Items are dragged in from the build's item list and the databases, and out
//! onto the slots, the item list and the side bar's minion item sets.

use eframe::egui::{self, Color32, FontId, Sense, Ui};
use pob_items::{Item, ItemContext};

use super::display::{DisplayState, from_raw};
use super::rarity_code;
use super::slots_ui::DragItem;
use super::tooltip::{ItemOrigin, TipContext};
use super::tooltip_ui::{TooltipCache, on_hover};
use crate::build_list::modal;
use crate::format::colored_job;
use crate::links::{open_item_wiki, wiki_key_released};
use crate::settings::SettingsChange;
use crate::widgets::list::{self, List, drag_text};

const EMPTY_TEXT: &str = "^x7F7F7FThis is a list of items that will be shared between all of\nyour builds.\nYou can add items to this list by dragging them from\none of the other lists.";
const ROW_HEIGHT: f32 = 18.0;
const LIST_SIZE: egui::Vec2 = egui::vec2(340.0, 308.0);

#[derive(Default)]
pub struct SharedListState {
    selected: Option<usize>,
    /// The raw text of the item under the pointer this frame, for Ctrl+C.
    pub hovered: Option<String>,
    /// The row being dragged, so a drop back on the list reorders it.
    dragging: Option<usize>,
    confirm_delete: Option<usize>,
    /// The settings' items parsed, and the texts they were parsed from.
    parsed: Vec<(String, Item)>,
}

impl SharedListState {
    pub fn selected_raw(&self, cx: &TipContext) -> Option<String> {
        cx.settings.shared_items.items.get(self.selected?).cloned()
    }

    fn sync(&mut self, cx: &TipContext) {
        let items = &cx.settings.shared_items.items;
        if self.parsed.len() == items.len() && self.parsed.iter().zip(items).all(|((raw, _), new)| raw == new) {
            return;
        }
        self.parsed = items.iter().map(|raw| (raw.clone(), Item::new(cx.item_ctx, raw, None, false))).collect();
        self.selected = self.selected.filter(|i| *i < items.len());
    }
}

pub fn show(ui: &mut Ui, cx: &TipContext, state: &mut SharedListState, tips: &mut TooltipCache, display: &mut Option<DisplayState>) {
    state.sync(cx);
    if !egui::DragAndDrop::has_any_payload(ui.ctx()) {
        state.dragging = None;
    }
    confirm_delete(ui.ctx(), cx, state);
    ui.horizontal(|ui| {
        ui.set_width(LIST_SIZE.x);
        ui.label(colored_job("^7Shared items:", FontId::proportional(14.0), Color32::WHITE));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add_enabled(state.selected.is_some(), egui::Button::new("Delete").min_size(egui::vec2(60.0, 18.0))).clicked() {
                state.confirm_delete = state.selected;
            }
        });
    });
    let shared = List::new(ui, "shared_item_list");
    let len = state.parsed.len();
    let keys = shared.keys(ui, state.selected, len);
    if let Some(index) = keys.select {
        state.selected = Some(index);
    }
    if keys.delete {
        state.confirm_delete = state.selected;
    }
    if keys.copy
        && let Some(raw) = state.selected_raw(cx)
    {
        ui.ctx().copy_text(raw.replace('\n', "\r\n"));
    }
    let receiving = egui::DragAndDrop::has_payload_of_type::<DragItem>(ui.ctx()) && state.dragging.is_none();
    state.hovered = None;
    let mut dropped: Option<(DragItem, usize)> = None;
    let frame = list::frame(shared.has_focus(ui.ctx()), receiving).show(ui, |ui| {
        ui.set_width(LIST_SIZE.x);
        egui::ScrollArea::vertical().id_salt("shared_item_list_scroll").min_scrolled_height(LIST_SIZE.y).max_height(LIST_SIZE.y).auto_shrink([false, false]).show(ui, |ui| {
            if len == 0 {
                ui.label(colored_job(EMPTY_TEXT, FontId::proportional(13.0), Color32::WHITE));
            }
            let area = ui.max_rect();
            for index in 0..len {
                let (raw, item) = &state.parsed[index];
                let text = format!("{}{}", rarity_code(&item.rarity), item.name);
                let button = egui::Button::selectable(state.selected == Some(index), colored_job(&text, FontId::proportional(14.0), Color32::WHITE)).min_size(egui::vec2(ui.available_width(), ROW_HEIGHT));
                let response = ui.add(button).interact(Sense::click_and_drag());
                shared.row(&response, index);
                response.dnd_set_drag_payload(DragItem::Raw(raw.clone()));
                drag_text(&response, text, Some(area));
                if response.drag_started() {
                    state.dragging = Some(index);
                    state.selected = Some(index);
                }
                if let Some(payload) = response.dnd_hover_payload::<DragItem>()
                    && let Some(before) = drop_marker(ui, &response, index, state.dragging)
                    && response.dnd_release_payload::<DragItem>().is_some()
                {
                    dropped = Some(((*payload).clone(), before));
                }
                if response.hovered() {
                    state.hovered = Some(raw.clone());
                    let tt = tips.get(cx, item, ItemOrigin::Other, None, false);
                    on_hover(&response, &tt);
                    if wiki_key_released(ui.ctx()) {
                        open_item_wiki(item);
                    }
                }
                if response.clicked() {
                    state.selected = Some(index);
                }
                if response.double_clicked() {
                    *display = from_raw(cx.item_ctx, raw, true, cx.model, &cx.build.doc.items, cx.settings.migrate_augments).map(DisplayState::new).or(display.take());
                }
            }
        });
    });
    shared.finish(ui, frame.response.rect);
    if dropped.is_none()
        && let Some(payload) = frame.response.dnd_release_payload::<DragItem>()
    {
        dropped = Some(((*payload).clone(), len));
    }
    let Some((payload, before)) = dropped else { return };
    let mut items = cx.settings.shared_items.items.clone();
    match state.dragging.take() {
        Some(from) => {
            let Some(to) = list::reorder_target(from, before) else { return };
            list::apply_reorder(&mut items, from, to);
            state.selected = Some(to);
        }
        None => {
            let Some(raw) = received_raw(cx, &payload) else { return };
            items.insert(before.min(items.len()), raw);
        }
    }
    crate::settings::request(ui.ctx(), SettingsChange::SharedItems(items));
}

/// The insert marker under the pointer; a row's own position, where a reorder changes
/// nothing, has none.
fn drop_marker(ui: &Ui, response: &egui::Response, index: usize, dragging: Option<usize>) -> Option<usize> {
    let pointer = ui.ctx().pointer_interact_pos().filter(|p| response.rect.contains(*p))?;
    let before = if pointer.y < response.rect.center().y { index } else { index + 1 };
    if dragging.is_some_and(|from| list::reorder_target(from, before).is_none()) {
        return None;
    }
    list::insert_marker(ui, response, index)
}

/// `ReceiveDrag`: the dropped item's text (`BuildRaw`); a build item keeps its quality, a
/// database item is normalised first.
fn received_raw(cx: &TipContext, payload: &DragItem) -> Option<String> {
    match payload {
        DragItem::Stored(id) => Some(cx.model.items.get(id)?.clone().build_raw(cx.item_ctx)),
        DragItem::Raw(raw) => Some(normalised_raw(cx.item_ctx, raw)),
    }
}

/// An item without an id rebuilt from its text with `NormaliseQuality`.
pub(super) fn normalised_raw(ctx: &ItemContext, raw: &str) -> String {
    let mut item = Item::new(ctx, raw, None, false);
    item.normalise_quality(ctx);
    item.build_raw(ctx)
}

/// `OnSelDelete`: removes the item after a confirmation.
fn confirm_delete(ctx: &egui::Context, cx: &TipContext, state: &mut SharedListState) {
    let Some(index) = state.confirm_delete else { return };
    let Some((_, item)) = state.parsed.get(index) else {
        state.confirm_delete = None;
        return;
    };
    let mut answer = None;
    modal(ctx, "Delete Item", |ui| {
        ui.label(format!("Are you sure you want to remove '{}' from the shared item list?", item.name));
        ui.horizontal(|ui| {
            if ui.button("Delete").clicked() || crate::widgets::popup::enter(ui) {
                answer = Some(true);
            }
            if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                answer = Some(false);
            }
        });
    });
    let Some(delete) = answer else { return };
    state.confirm_delete = None;
    if !delete {
        return;
    }
    let mut items = cx.settings.shared_items.items.clone();
    if index < items.len() {
        items.remove(index);
    }
    crate::settings::request(ctx, SettingsChange::SharedItems(items));
    state.selected = None;
}
