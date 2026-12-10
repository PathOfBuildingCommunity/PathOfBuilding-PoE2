//! The right half of "Manage Item Sets" (`SharedItemSetListControl`): item sets shared
//! between every build, kept in the settings. Build sets are dragged in to share them,
//! shared sets dragged into the build's list to copy them.

use eframe::egui::{self, Color32, FontId, Response, Ui};

use crate::build_list::modal;
use crate::format::colored_job;
use crate::settings::{SettingsChange, SharedItemSet};
use crate::tabs::set_name::SetName;
use crate::tabs::items::actions::Action;
use crate::tabs::items::rarity_code;
use crate::tabs::items::slots::equipment_slots;
use crate::tabs::items::tooltip::TipContext;
use crate::widgets::list::{self, List, drag_text};

const EMPTY_TEXT: &str = "^x7F7F7FThis is a list of item sets that will be shared\nbetween all of your builds.\nYou can add sets to this list by dragging them\nfrom the build's set list.";

/// The two lists of "Manage Item Sets", each the other's drag target (`dragTargetList`).
pub struct SetLists {
    pub sets: List,
    pub shared: List,
}

#[derive(Default)]
pub struct SharedState {
    selected: Option<usize>,
    rename: Option<(usize, SetName)>,
    confirm_delete: Option<usize>,
}

impl SharedState {
    /// The rename prompt or delete confirmation, when one is open; returns whether it was.
    pub fn dialogs(&mut self, ctx: &egui::Context, cx: &TipContext) -> bool {
        let sets = &cx.settings.shared_items.sets;
        if let Some((index, name)) = self.rename.as_mut() {
            let mut done = None;
            modal(ctx, "Rename", |ui| done = name.ui(ui, "Enter name for this item set:"));
            if done == Some(true) {
                let mut new = sets.clone();
                if let Some(set) = new.get_mut(*index) {
                    set.title = Some(name.text.clone());
                }
                crate::settings::request(ctx, SettingsChange::SharedItemSets(new));
            }
            if done.is_some() {
                self.rename = None;
            }
            return true;
        }
        let Some(index) = self.confirm_delete else { return false };
        let title = sets.get(index).and_then(|s| s.title.clone()).unwrap_or_else(|| "Default".into());
        let mut answer = None;
        modal(ctx, "Delete Item Set", |ui| {
            ui.label(format!("Are you sure you want to delete '{title}' from the shared item set list?"));
            ui.horizontal(|ui| {
                if ui.button("Delete").clicked() || crate::widgets::popup::enter(ui) {
                    answer = Some(true);
                }
                if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                    answer = Some(false);
                }
            });
        });
        if answer == Some(true) {
            let mut new = sets.clone();
            if index < new.len() {
                new.remove(index);
            }
            crate::settings::request(ctx, SettingsChange::SharedItemSets(new));
            self.selected = None;
        }
        if answer.is_some() {
            self.confirm_delete = None;
        }
        true
    }

    /// The list with its Delete and Rename buttons.
    pub fn list(&mut self, ui: &mut Ui, cx: &TipContext, lists: &SetLists) {
        let sets = &cx.settings.shared_items.sets;
        let selected = self.selected.filter(|i| *i < sets.len());
        ui.horizontal(|ui| {
            if ui.add_enabled(selected.is_some(), egui::Button::new("Delete")).clicked() {
                self.confirm_delete = selected;
            }
            if ui.add_enabled(selected.is_some(), egui::Button::new("Rename")).clicked()
                && let Some(i) = selected
            {
                self.rename = Some((i, SetName::new(sets[i].title.clone().unwrap_or_default())));
            }
        });
        let keys = lists.shared.keys(ui, selected, sets.len());
        if let Some(index) = keys.select {
            self.selected = Some(index);
        }
        if let Some(i) = selected {
            if keys.rename {
                self.rename = Some((i, SetName::new(sets[i].title.clone().unwrap_or_default())));
            }
            if keys.delete {
                self.confirm_delete = Some(i);
            }
        }
        let receiving = lists.sets.dragged_row(ui.ctx()).is_some();
        let mut moved = None;
        let frame = list::frame(lists.shared.has_focus(ui.ctx()), receiving).show(ui, |ui| {
            ui.set_width(300.0);
            ui.set_min_height(200.0);
            let area = ui.max_rect();
            if sets.is_empty() {
                ui.label(colored_job(EMPTY_TEXT, FontId::proportional(14.0), Color32::WHITE));
            }
            for (index, set) in sets.iter().enumerate() {
                let title = set.title.as_deref().unwrap_or("Default");
                let response = ui.add(egui::Button::selectable(selected == Some(index), title).min_size(egui::vec2(296.0, 18.0))).interact(egui::Sense::click_and_drag());
                lists.shared.row(&response, index);
                moved = moved.or(lists.shared.reorder_row(ui, &response, index));
                drag_text(&response, format!("^7{title}"), Some(area));
                if let Some((from, before)) = lists.sets.dropped_on_row(ui, &response, index) {
                    share_set(ui.ctx(), cx, from, before);
                }
                if response.clicked() || response.drag_started() {
                    self.selected = Some(index);
                }
                set_tooltip(&response, cx, set);
            }
        });
        lists.shared.finish(ui, frame.response.rect);
        if let Some(from) = lists.sets.dropped_on(&frame.response) {
            share_set(ui.ctx(), cx, from, sets.len());
        }
        if let Some((from, to)) = moved {
            let mut new = sets.clone();
            list::apply_reorder(&mut new, from, to);
            crate::settings::request(ui.ctx(), SettingsChange::SharedItemSets(new));
            self.selected = Some(to);
        }
    }
}

/// `ItemSetListControl:ReceiveDrag`: copies a shared set into the build at `index`.
pub fn receive_shared(cx: &TipContext, shared_index: usize, index: usize, actions: &mut Vec<Action>) {
    let Some(set) = cx.settings.shared_items.sets.get(shared_index) else { return };
    actions.push(Action::AddSharedSet { title: set.title.clone().unwrap_or_default(), slots: set.slots.clone(), index });
}

/// `SharedItemSetListControl:ReceiveDrag`: the build set's equipment as a new shared set.
fn share_set(ctx: &egui::Context, cx: &TipContext, order_index: usize, index: usize) {
    let doc = &cx.build.doc.items;
    let Some(set) = doc.item_set_order.get(order_index).and_then(|id| doc.item_sets.get(id)) else { return };
    let slots = equipment_slots()
        .into_iter()
        .filter_map(|slot| {
            let id = set.slot(&slot.name).and_then(|s| s.item_id).filter(|id| *id != 0.0)? as i64;
            let mut item = cx.model.items.get(&id)?.clone();
            Some((slot.name, item.build_raw(cx.item_ctx)))
        })
        .collect();
    let mut sets = cx.settings.shared_items.sets.clone();
    sets.insert(index.min(sets.len()), SharedItemSet { title: Some(set.title.clone()), slots });
    crate::settings::request(ctx, SettingsChange::SharedItemSets(sets));
}

/// `AddValueTooltip`: each slot's item in its rarity colour.
fn set_tooltip(response: &Response, cx: &TipContext, set: &SharedItemSet) {
    if set.slots.is_empty() {
        return;
    }
    response.clone().on_hover_ui(|ui| {
        for slot in equipment_slots() {
            let Some((_, raw)) = set.slots.iter().find(|(name, _)| *name == slot.name) else { continue };
            let item = pob_items::Item::new(cx.item_ctx, raw, None, false);
            let line = format!("^7{}: {}{}", slot.label, rarity_code(&item.rarity), item.name);
            ui.label(colored_job(&line, FontId::proportional(14.0), Color32::WHITE));
        }
    });
}
