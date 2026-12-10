//! The tab's dialogs: confirmations, crafting a new item and editing the item text; item
//! set management, adding a modifier, anointing and corrupting have their own modules.

pub mod anoint;
pub mod corrupt;
mod modifier;
mod modifier_sources;
mod sets_ui;
mod shared_sets;

use eframe::egui::{self, Ui};
use pob_items::{Item, ItemContext, ModLine};

use super::actions::Action;
use super::db::implicit_lines;
use super::display::{DisplayState, from_raw};
use super::stat_sort::{comparison_slot, output_with_item};
use super::tooltip::{ItemOrigin, TipContext, stat_compare_lines};
use super::tooltip_ui::{TooltipCache, framed};
use crate::build_list::modal;
use crate::widgets::dropdown::Dropdown;
use crate::widgets::note_edit::{NoteEditor, NoteOutcome};

const RARITIES: [(&str, &str); 5] = [("NORMAL", "Normal"), ("MAGIC", "Magic"), ("RARE", "Rare"), ("UNIQUE", "Unique"), ("RELIC", "Relic")];

pub enum Popup {
    Confirm { title: String, message: String, button: String, action: Box<Action> },
    ManageSets(sets_ui::ManageSets),
    Craft(Craft),
    EditText(EditText),
    AddModifier(modifier::AddModifier),
    Anoint(anoint::Anoint),
    Corrupt(corrupt::Corrupt),
    /// `main:OpenNoteEditPopup` for an item slot's build planner note.
    SlotNote { slot: String, editor: NoteEditor },
}

pub struct Craft {
    choice: CraftChoice,
    title: String,
    created: bool,
}

/// The rarity, type and base selections "Create" remembers for the next Craft Item
/// (`lastCraftRaritySel`, `lastCraftTypeSel`, `lastCraftBaseSel`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CraftChoice {
    rarity: usize,
    item_type: usize,
    base: usize,
}

impl Default for CraftChoice {
    fn default() -> Self {
        Self { rarity: 2, item_type: 0, base: 0 }
    }
}

pub struct EditText {
    rarity: usize,
    text: String,
    /// The id of the display item being edited; `None` creates a new item.
    id: Option<Option<i64>>,
}

impl Popup {
    pub fn confirm(title: &str, message: &str, button: &str, action: Action) -> Self {
        Popup::Confirm { title: title.into(), message: message.into(), button: button.into(), action: Box::new(action) }
    }

    pub fn craft(last: Option<CraftChoice>) -> Self {
        Popup::Craft(Craft { choice: last.unwrap_or_default(), title: String::new(), created: false })
    }

    /// `EditDisplayItemText`: the display item's text without its rarity line, or an empty
    /// editor for a new item.
    pub fn edit_text(item: Option<&Item>, ctx: &ItemContext) -> Self {
        let Some(item) = item else { return Popup::EditText(EditText { rarity: 2, text: String::new(), id: None }) };
        let mut copy = item.clone();
        let raw = copy.build_raw(ctx);
        let text = pob_lua_pattern::replace(&raw, "Rarity: %w+\n", "");
        let rarity = RARITIES.iter().position(|(r, _)| *r == item.rarity).unwrap_or(2);
        Popup::EditText(EditText { rarity, text, id: Some(item.id) })
    }

}

#[allow(clippy::too_many_arguments)]
pub fn show(ctx: &egui::Context, cx: &TipContext, popup: &mut Option<Popup>, display: &mut Option<DisplayState>, tips: &mut TooltipCache, last_craft: &mut Option<CraftChoice>, actions: &mut Vec<Action>) {
    let Some(current) = popup.as_mut() else { return };
    let close = match current {
        Popup::Confirm { title, message, button, action } => {
            let mut answer = None;
            modal(ctx, title, |ui| {
                ui.label(message.as_str());
                ui.horizontal(|ui| {
                    if ui.button(button.as_str()).clicked() || crate::widgets::popup::enter(ui) {
                        answer = Some(true);
                    }
                    if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                        answer = Some(false);
                    }
                });
            });
            if answer == Some(true) {
                actions.push(std::mem::replace(action.as_mut(), Action::SortItems));
            }
            answer.is_some()
        }
        Popup::ManageSets(state) => sets_ui::show(ctx, cx, state, actions),
        Popup::Craft(state) => craft(ctx, cx, state, display, tips),
        Popup::EditText(state) => edit_text(ctx, cx, state, display, tips),
        Popup::AddModifier(state) => modifier::show(ctx, cx, state, display, tips),
        Popup::Anoint(state) => anoint::show(ctx, cx, state, display),
        Popup::Corrupt(state) => corrupt::show(ctx, cx, state, display, tips),
        Popup::SlotNote { slot, editor } => match editor.show(ctx) {
            Some(NoteOutcome::Save(note)) => {
                actions.push(Action::SetSlotNote { slot: slot.clone(), note });
                true
            }
            Some(NoteOutcome::Cancel) => true,
            None => false,
        },
    };
    if !close {
        return;
    }
    let Some(Popup::Craft(craft)) = popup.take() else { return };
    if craft.created {
        *last_craft = Some(craft.choice);
        *popup = craft_follow_up(cx, display.as_ref());
    }
}

/// `AddModComparisonTooltip`: what adding the mod's lines to the item as explicit lines
/// does to the build. `affix` is the mod type (`[mod.type or "Suffix"] = true`).
pub fn mod_compare_lines(cx: &TipContext, item: &Item, lines: &[String], tags: &[String], affix: Option<&str>) -> Vec<String> {
    let slot = comparison_slot(cx.build, cx.model, cx.views, &cx.flags, item);
    let mut source = item.clone();
    let mut new = Item::new(cx.item_ctx, &source.build_raw(cx.item_ctx), None, false);
    let tree = cx.build.spec().tree.clone();
    for line in lines {
        let affix = affix.unwrap_or("Suffix");
        new.explicit_mod_lines.push(ModLine {
            line: allocates_name(line, &tree),
            mod_tags: tags.to_vec(),
            prefix: affix == "Prefix",
            suffix: affix == "Suffix",
            ..Default::default()
        });
    }
    new.build_and_parse_raw(cx.item_ctx);
    let base = output_with_item(cx.build, cx.item_ctx, &slot, item, false);
    let output = output_with_item(cx.build, cx.item_ctx, &slot, &new, false);
    let (Some(base), Some(output)) = (base, output) else { return Vec::new() };
    stat_compare_lines(cx, &base, &output, "\nAdding this mod will give: ")
}

/// `checkLineForAllocates`: "Allocates <node id>" named after the node.
pub(super) fn allocates_name(line: &str, tree: &pob_tree::PassiveTree) -> String {
    if !line.contains("Allocates") {
        return line.to_string();
    }
    let id = pob_lua_pattern::matches(line, "%d+").and_then(|c| c.str(0).parse::<u32>().ok());
    match id.and_then(|id| tree.nodes.get(&id)) {
        Some(node) => format!("Allocates {}", node.name),
        None => line.to_string(),
    }
}

/// After crafting a base that isn't normal or crafted (unique, relic), the text editor
/// opens for its mods.
fn craft_follow_up(cx: &TipContext, display: Option<&DisplayState>) -> Option<Popup> {
    let item = &display?.item;
    (!item.crafted && item.rarity != "NORMAL").then(|| Popup::edit_text(Some(item), cx.item_ctx))
}

fn rarity_combo(ui: &mut Ui, id: &str, index: &mut usize) {
    let labels: Vec<String> = RARITIES.iter().map(|(rarity, name)| format!("{}{name}", super::rarity_code(rarity))).collect();
    Dropdown::new(id).width(100.0).show_index(ui, index, &labels);
}

fn craft(ctx: &egui::Context, cx: &TipContext, state: &mut Craft, display: &mut Option<DisplayState>, tips: &mut TooltipCache) -> bool {
    let data = pob_data::global();
    let mut done = None;
    modal(ctx, "Craft Item", |ui| {
        ui.horizontal(|ui| {
            ui.label("Rarity:");
            rarity_combo(ui, "craft_rarity", &mut state.choice.rarity);
            if state.choice.rarity >= 2 {
                ui.add(crate::widgets::edit::Edit::singleline(&mut state.title).hint("Name").width(320.0));
            }
        });
        state.choice.item_type = state.choice.item_type.min(data.item_base_type_list.len().saturating_sub(1));
        let type_name = data.item_base_type_list.get(state.choice.item_type).cloned().unwrap_or_default();
        ui.horizontal(|ui| {
            ui.label("Type:");
            if Dropdown::new("craft_type").width(425.0).show_index(ui, &mut state.choice.item_type, &data.item_base_type_list).changed() {
                state.choice.base = 0;
            }
        });
        let bases = data.item_base_lists.get(&type_name).map(Vec::as_slice).unwrap_or_default();
        state.choice.base = state.choice.base.min(bases.len().saturating_sub(1));
        ui.horizontal(|ui| {
            ui.label("Base:");
            let labels: Vec<&str> = bases.iter().map(|b| b.label.as_str()).collect();
            let output = Dropdown::new("craft_base").width(425.0).fit_entries_up_to(700.0).show_with(ui, Some(state.choice.base), &labels, |row, i| {
                let Some(item) = make_item(cx.item_ctx, state.choice.rarity, &state.title, &bases[i].id) else { return };
                let tt = tips.get(cx, &item, ItemOrigin::Other, None, true);
                row.show_tooltip_ui(|ui| {
                    framed(ui, &tt, 480.0, false);
                });
            });
            if let Some(i) = output.chosen {
                state.choice.base = i;
            }
        });
        ui.horizontal(|ui| {
            if ui.add_enabled(!bases.is_empty(), egui::Button::new("Create")).clicked() {
                done = Some(true);
            }
            if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                done = Some(false);
            }
        });
        if done == Some(true)
            && let Some(item) = bases.get(state.choice.base).and_then(|b| make_item(cx.item_ctx, state.choice.rarity, &state.title, &b.id))
        {
            *display = Some(DisplayState::new(item));
            state.created = true;
        }
    });
    done.is_some()
}

/// `CraftItem`'s `makeItem`: a fresh item of the base; `rarity` indexes [`RARITIES`].
pub(in crate::tabs::items) fn make_item(ctx: &ItemContext, rarity: usize, title: &str, base_id: &str) -> Option<Item> {
    let base = pob_data::global().item_bases.get(base_id)?;
    let mut item = Item::default();
    item.name = base.name.clone();
    item.base = Some(base);
    item.base_name = Some(base.name.clone());
    item.charm_limit = base.charm_limit;
    item.spirit_value = base.spirit;
    item.quality = base.quality.map(|_| 0.0);
    let martial = base.weapon.is_some() || base.armour.is_some() || ["wand", "staff", "sceptre"].iter().any(|t| base.tags.contains(*t));
    if let Some(limit) = base.socket_limit.filter(|_| martial) {
        item.sockets = vec![0; limit as usize];
        item.item_socket_count = item.sockets.len();
    }
    let mut rarity = rarity;
    let charm = base.flask.is_some() || (base.item_type == "Jewel" && base.sub_type.as_deref() == Some("Charm")) || base.item_type == "Charm";
    if charm && rarity == 2 {
        rarity = 1;
    }
    if base.item_type == "Transcendent Limb" {
        rarity = 0;
    }
    item.crafted = matches!(rarity, 1 | 2);
    item.rarity = RARITIES[rarity].0.into();
    if rarity >= 2 {
        item.title = Some(if title.trim().is_empty() { "New Item".into() } else { title.to_string() });
    }
    item.implicit_mod_lines = implicit_lines(base);
    if let Some(variants) = base.variant_list.as_table().filter(|t| !t.seq.is_empty()) {
        item.variant_list = Some(variants.seq.iter().map(pob_core::Value::to_lua_string).collect());
        item.variant = Some(1);
        item.base_lines.clear();
    }
    if base.item_type == "Jewel" && base.sub_type.as_deref() == Some("Radius") {
        item.jewel_radius_label = Some("Small".into());
    }
    item.normalise_quality(ctx);
    item.build_and_parse_raw(ctx);
    Some(item)
}

fn edit_text(ctx: &egui::Context, cx: &TipContext, state: &mut EditText, display: &mut Option<DisplayState>, tips: &mut TooltipCache) -> bool {
    let editing = state.id.is_some();
    let mut done = None;
    let raw = if state.text.starts_with("Rarity: ") || pob_lua_pattern::find(&state.text, "^Item Class: .*\nRarity: ", 1, false).is_some() {
        state.text.clone()
    } else {
        format!("Rarity: {}\n{}", RARITIES[state.rarity].0, state.text)
    };
    let preview = Item::new(cx.item_ctx, &raw, None, false);
    modal(ctx, if editing { "Edit Item Text" } else { "Create Custom Item from Text" }, |ui| {
        rarity_combo(ui, "edit_rarity", &mut state.rarity);
        egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
            let edit = ui.add(crate::widgets::edit::Edit::multiline(&mut state.text, 26).font(egui::TextStyle::Monospace.resolve(ui.style())).width(480.0));
            crate::widgets::popup::default_focus(&edit);
        });
        ui.horizontal(|ui| {
            let save = ui.add_enabled(preview.base.is_some(), egui::Button::new(if editing { "Save" } else { "Create" }));
            if preview.base.is_some() {
                let tt = tips.get(cx, &preview, ItemOrigin::Other, None, true);
                save.clone().on_hover_ui(|ui| {
                    framed(ui, &tt, 480.0, false);
                });
            } else {
                save.clone().on_disabled_hover_text(INVALID_HELP);
            }
            if save.clicked() {
                done = Some(true);
            }
            if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                done = Some(false);
            }
        });
    });
    if done == Some(true)
        && let Some(mut item) = from_raw(cx.item_ctx, &raw, !editing, cx.model, &cx.build.doc.items, cx.settings.migrate_augments)
    {
        item.id = state.id.flatten();
        *display = Some(DisplayState::new(item));
    }
    done.is_some()
}

const INVALID_HELP: &str = "The item is invalid.
Check that the item's title and base name are in the correct format.
For Rare and Unique items, the first 2 lines must be the title and base name. E.g.:
Abberath's Horn
Goat's Horn
For Normal and Magic items, the base name must be somewhere in the first line. E.g.:
Scholar's Platinum Kris of Joy";
