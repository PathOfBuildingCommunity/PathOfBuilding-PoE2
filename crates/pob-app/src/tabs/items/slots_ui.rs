//! The left column: item set selector, weapon set buttons, the equipment slot dropdowns
//! (`ItemSlotControl`), character rune slots and tree jewel sockets.

use eframe::egui::{self, Color32, FontId, Key, Response, RichText, Ui};
use pob_items::Item;

use super::actions::Action;
use super::display::{DisplayState, show_stored};
use super::model::SlotView;
use super::popups::Popup;
use super::runes::character_slot_runes;
use super::sets::selected_rune;
use super::slots::{RUNE_SLOTS, is_item_valid_for_slot};
use super::tooltip::{ItemOrigin, TipContext};
use super::tooltip_ui::{TooltipCache, on_hover};
use crate::links::{open_item_wiki, wiki_key_released};
use super::{rarity_code, tooltip_ui};
use crate::format::{colored_job, planner_note_lines};
use crate::tabs::import::planner::{has_inventory_slot, item_text as planner_item_text};
use crate::tabs::tree::preview::socket_viewer;
use crate::widgets::dropdown::{Dropdown, DropdownOutput};
use crate::widgets::note_edit::NoteEditor;
use crate::widgets::tooltip::{Doc, Entry};

/// What a list drags onto a slot or another list.
#[derive(Clone, Debug)]
pub enum DragItem {
    Stored(i64),
    /// A database item; dropping it adds a copy.
    Raw(String),
}

const LABEL_WIDTH: f32 = 100.0;
/// The column left of the labels holding the flask and charm checkboxes.
const CHECK_WIDTH: f32 = 22.0;
const COMBO_WIDTH: f32 = 290.0;
/// `DrawViewer`'s box is 308x280; the preview is square.
const TREE_PREVIEW_SIZE: f32 = 280.0;

/// `focus` names a slot to scroll to with its dropdown open, as `SelectControl` with
/// `dropped` does.
pub fn show(ui: &mut Ui, cx: &TipContext, tips: &mut TooltipCache, display: &mut Option<DisplayState>, popup: &mut Option<Popup>, focus: &mut Option<String>, actions: &mut Vec<Action>) {
    let doc = &cx.build.doc.items;
    set_selector(ui, cx, popup, actions);
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        skip_check_column(ui);
        let trade = ui.add_sized([310.0, 20.0], egui::Button::new("Trade for these items"));
        let trade = trade.on_hover_text("Contains searches from the official trading site to help find\nsimilar or better items for this build");
        if trade.clicked() {
            actions.push(Action::OpenTrader);
        }
    });
    ui.add_space(8.0);
    let second = doc.active_item_set().is_some_and(|s| s.use_second_weapon_set);
    ui.horizontal(|ui| {
        ui.label("Equipped items:");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_space(20.0);
            if ui.selectable_label(second, "II").clicked() && !second {
                actions.push(Action::UseSecondWeaponSet(true));
            }
            if ui.selectable_label(!second, "I").clicked() && second {
                actions.push(Action::UseSecondWeaponSet(false));
            }
            ui.label(RichText::new("Weapon Set:").small());
        });
    });
    for view in cx.views.iter().filter(|v| v.shown && v.def.node_id.is_none()) {
        slot_row(ui, cx, tips, display, popup, view, focus, actions);
    }
    if cx.flags.socket_runes_on_character {
        rune_slots(ui, cx, tips, actions);
    }
    spec_selector(ui, cx, actions);
    for view in cx.views.iter().filter(|v| v.shown && v.def.node_id.is_some()) {
        slot_row(ui, cx, tips, display, popup, view, focus, actions);
    }
}

fn set_selector(ui: &mut Ui, cx: &TipContext, popup: &mut Option<Popup>, actions: &mut Vec<Action>) {
    let doc = &cx.build.doc.items;
    ui.horizontal(|ui| {
        skip_check_column(ui);
        right_label(ui, "Item set:");
        let ids: Vec<u32> = doc.item_set_order.iter().copied().filter(|id| doc.item_sets.contains_key(id)).collect();
        let titles: Vec<&str> = ids.iter().map(|id| doc.item_sets[id].title.as_str()).collect();
        let selected = ids.iter().position(|id| *id == doc.active_item_set_id);
        ui.add_enabled_ui(doc.item_set_order.len() > 1, |ui| {
            let output = Dropdown::new("item_set_select").width(216.0).fit_entries().show_with(ui, selected, &titles, |row, i| {
                let lines = set_tooltip(cx, ids[i]);
                row.show_tooltip_ui(|ui| {
                    for line in &lines {
                        ui.label(colored_job(line, FontId::proportional(14.0), Color32::WHITE));
                    }
                });
            });
            if let Some(id) = output.chosen.map(|i| ids[i]).filter(|id| *id != doc.active_item_set_id) {
                actions.push(Action::SetActiveSet(id));
            }
        });
        if ui.button("Manage...").clicked() {
            *popup = Some(Popup::ManageSets(Default::default()));
        }
    });
}

/// `AddItemSetTooltip`: the items of a set, slot by slot.
pub fn set_tooltip(cx: &TipContext, set_id: u32) -> Vec<String> {
    let Some(set) = cx.build.doc.items.item_sets.get(&set_id) else { return Vec::new() };
    cx.views
        .iter()
        .filter(|v| v.def.node_id.is_none())
        .filter_map(|v| {
            let id = super::slots::set_slot_item(set, &v.def.name);
            let item = cx.model.items.get(&id)?;
            Some(format!("^7{}: {}{}", v.def.name, rarity_code(&item.rarity), item.name))
        })
        .collect()
}

fn skip_check_column(ui: &mut Ui) {
    ui.add_space(CHECK_WIDTH + ui.spacing().item_spacing.x);
}

fn right_label(ui: &mut Ui, text: &str) {
    ui.allocate_ui_with_layout(egui::vec2(LABEL_WIDTH, 20.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.label(text);
    });
}

fn item_label(item: &Item) -> String {
    format!("{}{}", rarity_code(&item.rarity), item.name)
}

#[allow(clippy::too_many_arguments)]
fn slot_row(ui: &mut Ui, cx: &TipContext, tips: &mut TooltipCache, display: &mut Option<DisplayState>, popup: &mut Option<Popup>, view: &SlotView, focus: &mut Option<String>, actions: &mut Vec<Action>) {
    if cx.build.doc.items.active_item_set().is_none() {
        return;
    }
    let options = cx.model.slot_options(&cx.build.doc.items, &cx.flags, Some(&cx.build.spec()), &view.def.name);
    let selected = cx.model.items.get(&view.sel_item_id);
    let inner = ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(egui::vec2(CHECK_WIDTH, 20.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.set_min_width(CHECK_WIDTH);
            if !view.def.is_flask_or_charm() {
                return;
            }
            let mut active = view.active;
            let enabled = view.sel_item_id != 0;
            if ui.add_enabled(enabled, egui::Checkbox::without_text(&mut active)).on_hover_text(if view.def.name.contains("Flask") { "Activate this flask." } else { "Activate this charm." }).changed() {
                actions.push(Action::SetSlotActive { slot: view.def.name.clone(), active });
            }
        });
        right_label(ui, &format!("{}:", view.def.label));
        let labels: Vec<String> = std::iter::once("None".to_string()).chain(options.iter().map(|(_, item)| item_label(item))).collect();
        let index = if view.sel_item_id == 0 { Some(0) } else { options.iter().position(|(id, _)| *id == view.sel_item_id).map(|i| i + 1) };
        let can_receive = egui::DragAndDrop::payload::<DragItem>(ui.ctx()).is_some_and(|p| drop_action(cx, view, &p).is_some());
        let open = focus.as_ref() == Some(&view.def.name);
        let response = ui.add_enabled_ui(!options.is_empty(), |ui| {
            let mut dropdown = Dropdown::new(("item_slot", &view.def.name)).width(COMBO_WIDTH).drop_target(can_receive).open_now(open);
            if index.is_none() {
                dropdown = dropdown.selected_text(selected.map_or_else(|| "None".to_string(), item_label));
            }
            let output = dropdown.show_with(ui, index, &labels, |row, n| {
                let Some((id, item)) = n.checked_sub(1).map(|n| &options[n]) else { return };
                let tt = tips.get(cx, item, ItemOrigin::Stored(*id), Some(view), false);
                on_hover(row, &tt);
                if wiki_key_released(&row.ctx) {
                    open_item_wiki(item);
                }
            });
            let id = output.chosen.map(|n| n.checked_sub(1).map_or(0, |n| options[n].0));
            if let Some(id) = id.filter(|id| *id != view.sel_item_id) {
                actions.push(Action::SelectSlot { slot: view.def.name.clone(), id });
            }
            if let Some(node) = view.def.node_id {
                tree_preview(ui, cx, node, &output);
            }
            output.response
        })
        .inner;
        let note_hovered = view.def.node_id.is_none() && has_inventory_slot(&view.def.name) && note_button(ui, cx, view, selected, popup);
        (response, note_hovered)
    });
    let (dropdown, note_hovered) = inner.inner;
    if focus.as_ref() == Some(&view.def.name) {
        *focus = None;
        dropdown.scroll_to_me(Some(egui::Align::Center));
    }
    let response = dropdown.union(inner.response);
    if !note_hovered {
        slot_hover(ui, cx, tips, display, view, selected, &response);
    }
    slot_drop(cx, view, &response, actions);
}

/// `ItemSlotControl:Draw`: a tree socket slot shows the socket on the passive tree above
/// it while hovered or open, below it when the list opens upwards.
fn tree_preview(ui: &Ui, cx: &TipContext, node: u32, output: &DropdownOutput) {
    let open = output.list_rect;
    if !output.response.hovered() && open.is_none() {
        return;
    }
    let rect = output.response.rect;
    let bottom = ui.ctx().content_rect().bottom();
    let y = match open {
        Some(list) if list.bottom() <= rect.top() => rect.bottom(),
        _ => (rect.top() - TREE_PREVIEW_SIZE - 4.0).min(bottom - TREE_PREVIEW_SIZE),
    };
    socket_viewer(ui.ctx(), egui::pos2(rect.left(), y), TREE_PREVIEW_SIZE, cx.build, cx.settings, node);
}

/// `controls.noteButton`: "~" opens the slot's build planner note, "Add Item Text" offering
/// the equipped item's planner text. Returns whether it is hovered, as its tooltip replaces
/// the slot's.
fn note_button(ui: &mut Ui, cx: &TipContext, view: &SlotView, selected: Option<&Item>, popup: &mut Option<Popup>) -> bool {
    let note = cx.build.doc.items.active_item_set().and_then(|set| set.slot(&view.def.name)).and_then(|slot| slot.note.clone()).filter(|n| !n.is_empty());
    let button = ui.add_sized([20.0, 20.0], egui::Button::new("~"));
    let tip = note.clone().unwrap_or_else(|| "Add a note for this item slot".into());
    let entries = planner_note_lines(14.0, &tip, "").into_iter().map(Entry::Text).collect();
    crate::widgets::tooltip::hover(&button, &Doc { entries, ..Doc::default() });
    if button.clicked() {
        let editor = slot_note_editor(&view.def.name, note.as_deref(), selected, cx.item_ctx);
        *popup = Some(Popup::SlotNote { slot: view.def.name.clone(), editor });
    }
    button.hovered()
}

/// `main:OpenNoteEditPopup` for a slot: "Add Item Text" offers the selected item's text.
pub(super) fn slot_note_editor(slot: &str, note: Option<&str>, selected: Option<&Item>, item_ctx: &pob_items::ItemContext) -> NoteEditor {
    let generated = selected.map(|item| planner_item_text(item, item_ctx));
    NoteEditor::new(slot, note.unwrap_or_default(), generated)
}

fn slot_hover(ui: &Ui, cx: &TipContext, tips: &mut TooltipCache, display: &mut Option<DisplayState>, view: &SlotView, selected: Option<&Item>, response: &Response) {
    if !response.hovered() {
        return;
    }
    let Some(item) = selected else { return };
    if ui.input(|i| i.key_pressed(Key::E)) && !ui.ctx().text_edit_focused() {
        *display = show_stored(cx.item_ctx, &cx.model.items, view.sel_item_id);
    }
    if wiki_key_released(ui.ctx()) {
        open_item_wiki(item);
    }
    let tt = tips.get(cx, item, ItemOrigin::Stored(view.sel_item_id), Some(view), false);
    tooltip_ui::on_hover(response, &tt);
}

/// `ItemSlotControl:ReceiveDrag`: a stored item is selected, a database item is added first.
fn slot_drop(cx: &TipContext, view: &SlotView, response: &Response, actions: &mut Vec<Action>) {
    let Some(payload) = response.dnd_release_payload::<DragItem>() else { return };
    actions.extend(drop_action(cx, view, &payload));
}

/// `ItemSlotControl:CanReceiveDrag`: what dropping `payload` on the slot does, when the
/// item fits it.
fn drop_action(cx: &TipContext, view: &SlotView, payload: &DragItem) -> Option<Action> {
    let set = cx.build.doc.items.active_item_set()?;
    let spec = cx.build.spec();
    let fits = |item: &Item| is_item_valid_for_slot(item, &view.def.name, &cx.model.check(set, &cx.flags, Some(&spec)));
    match payload {
        DragItem::Stored(id) => cx.model.items.get(id).filter(|item| fits(item)).map(|_| Action::SelectSlot { slot: view.def.name.clone(), id: *id }),
        DragItem::Raw(raw) => {
            let mut item = Item::new(cx.item_ctx, raw, None, false);
            item.normalise_quality(cx.item_ctx);
            (item.base.is_some() && fits(&item)).then(|| Action::AddItem { item: Box::new(item), index: None, equip: Some(view.def.name.clone()), auto_equip: false })
        }
    }
}

fn rune_slots(ui: &mut Ui, cx: &TipContext, tips: &mut TooltipCache, actions: &mut Vec<Action>) {
    let Some(set) = cx.build.doc.items.active_item_set() else { return };
    for (slot, slot_type, label) in RUNE_SLOTS {
        let current = selected_rune(set, slot);
        ui.horizontal(|ui| {
            skip_check_column(ui);
            right_label(ui, &format!("{label}:"));
            let runes = character_slot_runes(slot_type);
            let labels: Vec<String> = runes.iter().map(|rune| if rune.is_none() { "None".to_string() } else { format!("{}: {}", rune.name, rune.label) }).collect();
            let index = runes.iter().position(|rune| rune.name == current);
            let output = Dropdown::new(("rune_slot", slot)).width(COMBO_WIDTH).selected_text(current).show_with(ui, index, &labels, |row, i| {
                let rune = &runes[i];
                if rune.is_none() {
                    return;
                }
                let compare = rune.name != current;
                let lines = tips.lines(cx, ("character_rune", slot, &rune.name, compare), || rune_tooltip_lines(cx, slot, rune, compare));
                tooltip_ui::show_lines(row, &lines);
            });
            if let Some(rune) = output.chosen.map(|i| &runes[i]).filter(|rune| rune.name != current) {
                actions.push(Action::SetRune { slot: slot.to_string(), rune: rune.name.clone() });
            }
        });
    }
}

/// A character rune's tooltip: its lines, and what selecting it in the slot does to the
/// build when `compare`.
pub(super) fn rune_tooltip_lines(cx: &TipContext, slot: &str, rune: &super::runes::RuneOption, compare: bool) -> Vec<(f32, String)> {
    let mut out = vec![(15.0, format!("^7{}", rune.name))];
    if let Some(limit) = rune.limit {
        out.push((14.0, format!("^7Limited to: {limit}")));
    }
    if rune.req > 1.0 {
        out.push((14.0, format!("^7Requires: Level {}", rune.req)));
    }
    out.extend(rune.lines.iter().filter(|l| !l.starts_with("Bonded:")).map(|line| (13.0, format!("^x8888FF{line}"))));
    if !compare {
        return out;
    }
    let over = pob_calc::model::Override { rep_slot_name: Some(slot.to_string()), rep_rune: Some(rune.choice()), ..Default::default() };
    let (Some(base), Some(output)) = (cx.build.compare_base(), cx.build.compare(&over)) else { return out };
    let ctx = crate::stats::CompareContext {
        player_flags: &cx.build.stats.player.skill_flags,
        minion_flags: cx.build.stats.minion.as_ref().map(|m| &m.skill_flags),
        fmt: &cx.settings.number_format,
    };
    for line in crate::stats::compare_lines(&ctx, &base, &output, "\n^7Adding this mod will give: ", None) {
        out.extend(line.split('\n').map(|part| (13.0, part.to_string())));
    }
    out
}

/// The passive tree selector below the slots, and "Manage..." (`specButton`).
fn spec_selector(ui: &mut Ui, cx: &TipContext, actions: &mut Vec<Action>) {
    let specs = &cx.build.doc.tree.specs;
    let active = cx.build.doc.tree.active_spec.max(1.0) as usize;
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        skip_check_column(ui);
        right_label(ui, "Passive tree:");
        let titles: Vec<String> = specs.iter().map(|s| s.title.clone().unwrap_or_else(|| "Default".into())).collect();
        ui.add_enabled_ui(specs.len() > 1, |ui| {
            let chosen = Dropdown::new("item_spec_select").width(216.0).show(ui, active.checked_sub(1), &titles).chosen;
            if let Some(i) = chosen.map(|i| i + 1).filter(|i| *i != active) {
                actions.push(Action::SwitchSpec(i));
            }
        });
        if ui.add_sized([90.0, 20.0], egui::Button::new("Manage...")).clicked() {
            actions.push(Action::ManageSpecs);
        }
    });
}
