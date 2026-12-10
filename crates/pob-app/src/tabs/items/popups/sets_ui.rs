//! "Manage Item Sets" (`OpenItemSetManagePopup` and `ItemSetListControl`).

use eframe::egui::{self, Color32, FontId};

use super::shared_sets::{SetLists, SharedState, receive_shared};
use crate::tabs::items::actions::Action;
use crate::tabs::items::slots_ui::set_tooltip;
use crate::tabs::items::tooltip::TipContext;
use crate::build_list::modal;
use crate::format::colored_job;
use crate::tabs::set_name::SetName;
use crate::widgets::list::{self, List, drag_text};

#[derive(Default)]
pub struct ManageSets {
    selected: Option<u32>,
    /// A name prompt and its text.
    prompt: Option<(SetPrompt, SetName)>,
    confirm_delete: Option<u32>,
    shared: SharedState,
}

#[derive(Clone, Copy)]
enum SetPrompt {
    New,
    Copy(u32),
    Rename(u32),
}

pub fn show(ctx: &egui::Context, cx: &TipContext, state: &mut ManageSets, actions: &mut Vec<Action>) -> bool {
    let doc = &cx.build.doc.items;
    let mut close = false;
    if let Some((kind, name)) = state.prompt.as_mut() {
        let title = match kind {
            SetPrompt::New => "Create Item Set",
            SetPrompt::Copy(_) => "Copy Item Set",
            SetPrompt::Rename(_) => "Rename Item Set",
        };
        let mut done = None;
        let prompt = if matches!(kind, SetPrompt::New) { "Enter name for new item set:" } else { "Enter name for this item set:" };
        modal(ctx, title, |ui| done = name.ui(ui, prompt));
        if done == Some(true) {
            actions.push(match *kind {
                SetPrompt::New => Action::NewSet(name.text.clone()),
                SetPrompt::Copy(id) => Action::CopySet(id, name.text.clone()),
                SetPrompt::Rename(id) => Action::RenameSet(id, name.text.clone()),
            });
        }
        if done.is_some() {
            state.prompt = None;
        }
        return false;
    }
    if let Some(id) = state.confirm_delete {
        let title = doc.item_sets.get(&id).map_or("Default", |s| s.title.as_str());
        let mut answer = None;
        modal(ctx, "Delete Item Set", |ui| {
            ui.label(format!("Are you sure you want to delete '{title}'?\nThis will not delete any items used by the set."));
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
            actions.push(Action::DeleteSet(id));
            state.selected = None;
        }
        if answer.is_some() {
            state.confirm_delete = None;
        }
        return false;
    }
    if state.shared.dialogs(ctx, cx) {
        return false;
    }
    modal(ctx, "Manage Item Sets", |ui| {
        let lists = SetLists { sets: List::new(ui, "item_sets"), shared: List::new(ui, "shared_item_sets") };
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| set_list(ui, cx, state, &lists, actions));
            ui.add_space(10.0);
            ui.vertical(|ui| state.shared.list(ui, cx, &lists));
        });
        ui.vertical_centered(|ui| {
            if ui.button("Done").clicked() || crate::widgets::popup::escape(ui) {
                close = true;
            }
        });
    });
    close
}

/// `ItemSetListControl`.
fn set_list(ui: &mut egui::Ui, cx: &TipContext, state: &mut ManageSets, lists: &SetLists, actions: &mut Vec<Action>) {
    let doc = &cx.build.doc.items;
    let selected = state.selected.filter(|s| doc.item_sets.contains_key(s));
    ui.horizontal(|ui| {
        if ui.add_enabled(selected.is_some(), egui::Button::new("Copy")).clicked()
            && let Some(id) = selected
        {
            state.prompt = Some((SetPrompt::Copy(id), SetName::new(doc.item_sets[&id].title.clone())));
        }
        if ui.add_enabled(selected.is_some() && doc.item_set_order.len() > 1, egui::Button::new("Delete")).clicked() {
            state.confirm_delete = selected;
        }
        ui.add_space(60.0);
        if ui.button("New").clicked() {
            state.prompt = Some((SetPrompt::New, SetName::new("New Item Set")));
        }
        if ui.add_enabled(selected.is_some(), egui::Button::new("Rename")).clicked()
            && let Some(id) = selected
        {
            state.prompt = Some((SetPrompt::Rename(id), SetName::new(doc.item_sets[&id].title.clone())));
        }
    });
    let order = &doc.item_set_order;
    let keys = lists.sets.keys(ui, selected.and_then(|id| order.iter().position(|s| *s == id)), order.len());
    if let Some(index) = keys.select {
        state.selected = Some(order[index]);
    }
    if let Some(id) = selected {
        if keys.rename {
            state.prompt = Some((SetPrompt::Rename(id), SetName::new(doc.item_sets[&id].title.clone())));
        }
        if keys.delete && order.len() > 1 {
            state.confirm_delete = Some(id);
        }
    }
    let receiving = lists.shared.dragged_row(ui.ctx()).is_some();
    let frame = list::frame(lists.sets.has_focus(ui.ctx()), receiving).show(ui, |ui| {
        ui.set_width(300.0);
        ui.set_min_height(200.0);
        let area = ui.max_rect();
        for (index, id) in order.iter().enumerate() {
            let Some(set) = doc.item_sets.get(id) else { continue };
            let current = if *id == doc.active_item_set_id { "  ^9(Current)" } else { "" };
            let text = colored_job(&format!("^7{}{current}", set.title), FontId::proportional(14.0), Color32::WHITE);
            let response = ui.add(egui::Button::selectable(selected == Some(*id), text).min_size(egui::vec2(296.0, 18.0))).interact(egui::Sense::click_and_drag());
            lists.sets.row(&response, index);
            if let Some((from, to)) = lists.sets.reorder_row(ui, &response, index) {
                actions.push(Action::MoveSet(from, to));
            }
            drag_text(&response, format!("^7{}", set.title), Some(area));
            if let Some((from, before)) = lists.shared.dropped_on_row(ui, &response, index) {
                receive_shared(cx, from, before, actions);
            }
            if response.clicked() || response.drag_started() {
                state.selected = Some(*id);
            }
            if response.double_clicked() && *id != doc.active_item_set_id {
                actions.push(Action::SetActiveSet(*id));
            }
            let lines = set_tooltip(cx, *id);
            response.on_hover_ui(|ui| {
                for line in &lines {
                    ui.label(colored_job(line, FontId::proportional(14.0), Color32::WHITE));
                }
            });
        }
    });
    lists.sets.finish(ui, frame.response.rect);
    if let Some(from) = lists.shared.dropped_on(&frame.response) {
        receive_shared(cx, from, order.len(), actions);
    }
}
