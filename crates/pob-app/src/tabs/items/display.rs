//! The display item: the item being viewed or edited before it is added to the build
//! (`SetDisplayItem` and the `displayItem*` controls).

use std::collections::BTreeMap;

use eframe::egui::{self, RichText, Ui};
use pob_build::sections::ItemsSection;
use pob_items::{Item, ItemContext, Section};

use super::actions::Action;
use super::model::Model;
use super::display_craft::CraftSort;
use super::popups::{CraftChoice, Popup, anoint, corrupt, mod_compare_lines};
use super::runes::{RuneOption, rune_lines_supported, valid_runes_for_item};
use super::tooltip::{ItemOrigin, TipContext};
use super::tooltip_ui::{self, TooltipCache};
use super::display_variants::{select_variant, variant_selectors};
use super::{display_craft, migrate};
use crate::format::{colored_job, plain_text};
use crate::widgets::dropdown::Dropdown;

/// `maxDroppedWidth` of the version and variant dropdowns.
const VARIANT_LIST_MAX: f32 = 1000.0;

const CATALYSTS: [&str; 14] = [
    "Catalyst",
    "Flesh (Life)",
    "Neural (Mana)",
    "Carapace (Defense)",
    "Uul-Netol's (Physical)",
    "Xoph's (Fire)",
    "Tul's (Cold)",
    "Esh's (Lightning)",
    "Chayula's (Chaos)",
    "Reaver (Attack)",
    "Sibilant (Caster)",
    "Skittering (Speed)",
    "Adaptive (Attribute)",
    "Necrotic (Minion)",
];

const TIP: &str = "^7Double-click an item from one of the lists,
or copy and paste an item from in game
(hover over the item and Ctrl+C) to view or edit
the item and add it to your build. You can
also clone an item within Path of Building by
copying and pasting it with Ctrl+C and Ctrl+V.

You can Control + Click an item to equip it, or
drag it onto the slot.  This will also add it to
your build if it's from the unique/template list.
If there's 2 slots an item can go in,
holding Shift will put it in the second.";

pub struct DisplayState {
    pub item: Item,
    range_line: usize,
}

impl DisplayState {
    pub fn new(item: Item) -> Self {
        Self { item, range_line: 0 }
    }

    /// `AddDisplayItem`.
    pub fn add_action(&self) -> Option<Action> {
        self.item.base?;
        Some(Action::SaveDisplayItem(Box::new(self.item.clone())))
    }
}

/// `CreateDisplayItemFromRaw`: the item, with the anoint and augments of the item it would
/// replace when `migrate` is on, quality normalised when `normalise`.
pub fn from_raw(ctx: &ItemContext, raw: &str, normalise: bool, model: &Model, doc: &ItemsSection, migrate: bool) -> Option<Item> {
    let mut item = Item::new(ctx, raw, None, false);
    item.base?;
    if let Some(set) = doc.active_item_set() {
        migrate::copy_anoints_and_augments(ctx, &mut item, &model.items, set, migrate, false, None);
    }
    if normalise {
        item.normalise_quality(ctx);
        item.build_mod_list(ctx);
    }
    Some(item)
}

/// "Craft item..." and "Create custom..." with the tip below them, shown while there is
/// no display item; crafting starts from the last crafted choices.
pub fn show_start(ui: &mut Ui, cx: &TipContext, popup: &mut Option<Popup>, last_craft: Option<CraftChoice>) {
    ui.horizontal(|ui| {
        if ui.button("Craft item...").clicked() {
            *popup = Some(Popup::craft(last_craft));
        }
        if ui.button("Create custom...").clicked() {
            *popup = Some(Popup::edit_text(None, cx.item_ctx));
        }
    });
    ui.add_space(8.0);
    ui.label(colored_job(TIP, egui::FontId::proportional(14.0), egui::Color32::WHITE));
}

#[allow(clippy::too_many_arguments)]
pub fn show(ui: &mut Ui, cx: &TipContext, display: &mut Option<DisplayState>, popup: &mut Option<Popup>, tips: &mut TooltipCache, craft_sort: &mut CraftSort, actions: &mut Vec<Action>) {
    let Some(state) = display.as_mut() else { return };
    let mut close = false;
    let mut changed = false;
    ui.horizontal(|ui| {
        let stored = state.item.id.is_some_and(|id| cx.model.items.contains_key(&id));
        if ui.button(if stored { "Save" } else { "Add to build" }).clicked()
            && let Some(action) = state.add_action()
        {
            actions.push(action);
            close = true;
        }
        if ui.button("Edit...").clicked() {
            *popup = Some(Popup::edit_text(Some(&state.item), cx.item_ctx));
        }
        if ui.button("Cancel").clicked() {
            close = true;
        }
        if ui.add_sized([100.0, 20.0], egui::Button::new("Buy similar")).clicked() {
            actions.push(Action::BuySimilar);
        }
    });
    if close {
        *display = None;
        return;
    }
    let ctx = cx.item_ctx;
    changed |= variant_controls(ui, &mut state.item);
    changed |= socket_controls(ui, ctx, &mut state.item);
    enchant_controls(ui, cx, &state.item, popup);
    changed |= quality_controls(ui, ctx, &mut state.item);
    changed |= rune_controls(ui, cx, &mut state.item, tips);
    if state.item.crafted {
        changed |= display_craft::affix_controls(ui, cx, &mut state.item, craft_sort, tips);
    }
    custom_controls(ui, cx, state, popup);
    changed |= range_controls(ui, cx, state);
    if changed {
        state.item.build_and_parse_raw(ctx);
        state.item.build_mod_list(ctx);
    }
    ui.add_space(6.0);
    let tt = tips.get(cx, &state.item, ItemOrigin::Other, None, false);
    if let Some(mod_line) = tooltip_ui::framed(ui, &tt, 458.0, true) {
        toggle_mod_line(ctx, &mut state.item, mod_line);
    }
}

/// `ToggleDisplayItemModLine`: a click on a tooltip mod line disables or re-enables it.
pub fn toggle_mod_line(ctx: &ItemContext, item: &mut Item, (section, index): (Section, usize)) {
    let Some(line) = item.section_mut(section).get_mut(index) else { return };
    line.disabled = !line.disabled;
    item.build_and_parse_raw(ctx);
    item.build_mod_list(ctx);
}

/// A dropdown of `options`.
fn combo<T: Clone + PartialEq>(ui: &mut Ui, id: impl egui::AsIdSalt, width: f32, selected: &str, options: &[(T, String)], current: &T) -> Option<T> {
    let labels: Vec<&str> = options.iter().map(|(_, l)| l.as_str()).collect();
    let index = options.iter().position(|(v, _)| v == current);
    Dropdown::new(id).width(width).selected_text(selected).show(ui, index, &labels).chosen.map(|i| options[i].0.clone())
}

/// The Anoint and Corrupt buttons (`displayItemSectionEnchant`).
fn enchant_controls(ui: &mut Ui, cx: &TipContext, item: &Item, popup: &mut Option<Popup>) {
    let anointable = migrate::is_anointable(item);
    let enchants = item.enchant_mod_lines.len();
    let anoint_buttons = [
        anointable,
        anointable && item.can_have_two_enchants && enchants > 0,
        anointable && item.can_have_three_enchants && enchants > 1,
        anointable && item.can_have_four_enchants && enchants > 2,
    ];
    if !anointable && !item.corruptible {
        return;
    }
    ui.horizontal(|ui| {
        for (i, shown) in anoint_buttons.into_iter().enumerate() {
            let label = if i == 0 { "Anoint...".to_string() } else { format!("Anoint {}...", i + 1) };
            if shown && ui.add_sized([100.0, 20.0], egui::Button::new(label)).clicked() {
                *popup = Some(Popup::Anoint(anoint::Anoint::new(i + 1)));
            }
        }
        if item.corruptible && ui.add_sized([100.0, 20.0], egui::Button::new("Corrupt...")).clicked() {
            *popup = Some(Popup::Corrupt(corrupt::Corrupt::new(item, cx.item_ctx, cx.settings.default_item_affix_quality)));
        }
    });
}

/// The version, base and variant selectors.
fn variant_controls(ui: &mut Ui, item: &mut Item) -> bool {
    let mut chosen = None;
    for selector in variant_selectors(item) {
        let labels = selector.labels();
        ui.add_enabled_ui(selector.enabled, |ui| {
            let picked = Dropdown::new(("item_variant", selector.kind))
                .width(300.0)
                .selected_text(selector.selected_label())
                .fit_entries_up_to(VARIANT_LIST_MAX)
                .show(ui, Some(selector.sel_index), &labels)
                .chosen;
            if let Some(value) = picked.and_then(|n| selector.entries[n].0) {
                chosen = Some((selector.kind, value));
            }
        });
    }
    let Some((kind, value)) = chosen else { return false };
    select_variant(item, kind, value);
    true
}

/// `canHaveAugmentSockets`.
pub(super) fn can_have_sockets(item: &Item) -> bool {
    item.base.and_then(|b| b.socket_limit).is_some_and(|l| l > 0.0) || item.socketed_augment_type_override.is_some() || item.item_socket_count > 0
}

fn count_edit(ui: &mut Ui, label: &str, value: usize) -> Option<usize> {
    let mut text = value.to_string();
    ui.label(RichText::new(label).color(egui::Color32::GRAY));
    let response = ui.add(crate::widgets::edit::Edit::number(&mut text, crate::widgets::edit::Filter::Digits).width(50.0).limit(1));
    if !response.changed() {
        return None;
    }
    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
    Some(digits.parse::<usize>().unwrap_or(0).min(6))
}

fn socket_controls(ui: &mut Ui, ctx: &ItemContext, item: &mut Item) -> bool {
    if !can_have_sockets(item) {
        return false;
    }
    let mut changed = false;
    ui.horizontal(|ui| {
        if let Some(count) = count_edit(ui, "S", item.item_socket_count) {
            item.item_socket_count = count;
            item.update_runes(ctx);
            changed = true;
        }
        ui.add_space(12.0);
        if let Some(count) = count_edit(ui, "J", item.jewel_socket_count) {
            item.jewel_socket_count = count;
            changed = true;
        }
    });
    changed
}

fn quality_controls(ui: &mut Ui, ctx: &ItemContext, item: &mut Item) -> bool {
    let mut changed = false;
    let base = item.base;
    if let (Some(quality), true) = (item.quality, base.and_then(|b| b.quality).is_some()) {
        ui.horizontal(|ui| {
            ui.label("Quality:");
            let mut text = pob_core::Value::Num(quality).to_lua_string();
            if ui.add(crate::widgets::edit::Edit::number(&mut text, crate::widgets::edit::Filter::Digits).width(60.0).limit(2)).changed() {
                let digits: String = text.chars().filter(char::is_ascii_digit).collect();
                item.quality = digits.parse().ok();
                changed = true;
            }
        });
    }
    let catalyst_base =
        item.can_have_catalyst || base.is_some_and(|b| matches!(b.item_type.as_str(), "Amulet" | "Ring" | "Jewel"));
    if !((item.crafted || item.has_mod_tags) && catalyst_base) {
        return changed;
    }
    ui.horizontal(|ui| {
        let current = item.catalyst.unwrap_or(0);
        let options: Vec<(usize, String)> = CATALYSTS.iter().enumerate().map(|(i, l)| (i, l.to_string())).collect();
        if let Some(index) = combo(ui, "item_catalyst", 250.0, CATALYSTS[current.min(CATALYSTS.len() - 1)], &options, &current) {
            item.catalyst = Some(index);
            if item.catalyst_quality.is_none() {
                item.catalyst_quality = Some(if item.name.contains("Breach Ring") { 50.0 } else { 20.0 });
            }
            if item.crafted {
                item.craft(ctx);
            }
            changed = true;
        }
        if item.catalyst.is_some_and(|c| c > 0) {
            let mut text = pob_core::Value::Num(item.catalyst_quality.unwrap_or(0.0).max(0.0)).to_lua_string();
            if ui.add(crate::widgets::edit::Edit::number(&mut text, crate::widgets::edit::Filter::Digits).width(60.0).limit(2)).changed() {
                let digits: String = text.chars().filter(char::is_ascii_digit).collect();
                item.catalyst_quality = digits.parse().ok();
                if item.crafted {
                    item.craft(ctx);
                }
                changed = true;
            }
        }
    });
    changed
}

fn rune_controls(ui: &mut Ui, cx: &TipContext, item: &mut Item, tips: &mut TooltipCache) -> bool {
    if item.item_socket_count == 0 || item.base.is_none() {
        return false;
    }
    let ctx = cx.item_ctx;
    let runes = valid_runes_for_item(item);
    let labels: Vec<String> = runes.iter().map(|r| if r.is_none() { "None".into() } else { format!("{}: {}", r.name, r.label) }).collect();
    let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
    let mut changed = false;
    for i in 0..item.item_socket_count {
        let current = item.runes.get(i).map_or("None", String::as_str);
        let selected = runes.iter().position(|r| r.name == current).or(Some(0));
        let mut chosen = None;
        ui.horizontal(|ui| {
            ui.label(format!("Rune #{}", i + 1));
            chosen = Dropdown::new(("item_rune", i))
                .width(380.0)
                .show_with(ui, selected, &labels, |row, n| {
                    let rune = &runes[n];
                    if rune.lines.first().is_none_or(|l| l == "None") {
                        return;
                    }
                    let lines = tips.lines(cx, ("rune", &item.raw, &rune.name), || rune_tooltip_lines(cx, item, rune));
                    tooltip_ui::show_lines(row, &lines);
                })
                .chosen;
        });
        let Some(n) = chosen else { continue };
        while item.runes.len() <= i {
            item.runes.push("None".into());
        }
        item.runes[i] = runes[n].name.clone();
        item.update_runes(ctx);
        if item.crafted {
            item.craft(ctx);
        }
        changed = true;
    }
    changed
}

/// `displayItemRune<n>.tooltipFunc`: the rune, its lines coloured by whether they parse, and
/// what adding them does to the build.
fn rune_tooltip_lines(cx: &TipContext, item: &Item, rune: &RuneOption) -> Vec<(f32, String)> {
    let mut out = vec![(16.0, format!("^7{}", rune.name))];
    if let Some(limit) = rune.limit {
        out.push((14.0, format!("^7Limited to: {limit}")));
    }
    if rune.req > 1.0 {
        out.push((14.0, format!("^7Requires: Level {}", rune.req)));
    }
    for (line, supported) in rune.lines.iter().zip(rune_lines_supported(&rune.mod_lines)) {
        let colour = if supported { pob_items::color::MAGIC } else { pob_items::color::UNSUPPORTED };
        out.push((14.0, format!("{colour}{line}")));
    }
    for line in mod_compare_lines(cx, item, &rune.lines, &[], Some("Rune")) {
        out.extend(line.split('\n').map(|part| (14.0, part.to_string())));
    }
    out
}

/// The custom modifier list of magic and rare items, and "Add modifier...".
fn custom_controls(ui: &mut Ui, cx: &TipContext, state: &mut DisplayState, popup: &mut Option<Popup>) {
    let ctx = cx.item_ctx;
    let item = &mut state.item;
    if item.rarity != "MAGIC" && item.rarity != "RARE" {
        return;
    }
    if ui.button("Add modifier...").clicked() {
        *popup = Some(Popup::add_modifier(item));
    }
    let mut remove = None;
    for (index, line) in item.explicit_mod_lines.iter().enumerate().filter(|(_, l)| l.custom) {
        let Some(text) = pob_items::tools::format_mod_line(ctx, line, false, false) else { continue };
        ui.horizontal(|ui| {
            if ui.button("Remove").clicked() {
                remove = Some(index);
            }
            ui.label(colored_job(&format!("^7Custom: {text}"), egui::FontId::proportional(14.0), egui::Color32::WHITE));
        });
    }
    let Some(index) = remove else { return };
    *item = remove_custom_mod(ctx, item, index, cx.model, &cx.build.doc.items, cx.settings.migrate_augments);
}

/// A custom modifier's Remove: the item without the line, made again from its text
/// (`CreateDisplayItemFromRaw`, which copies the anoint and augments of the item it would
/// replace), keeping its id.
pub fn remove_custom_mod(ctx: &ItemContext, item: &Item, index: usize, model: &Model, doc: &ItemsSection, migrate: bool) -> Item {
    let mut item = item.clone();
    if index < item.explicit_mod_lines.len() {
        item.explicit_mod_lines.remove(index);
    }
    item.build_and_parse_raw(ctx);
    let raw = item.build_raw(ctx);
    let id = item.id;
    let mut created = from_raw(ctx, &raw, false, model, doc, migrate).unwrap_or(item);
    created.id = id;
    created
}

/// The roll of the selected mod line, or every line's roll for uniques.
fn range_controls(ui: &mut Ui, cx: &TipContext, state: &mut DisplayState) -> bool {
    let item = &mut state.item;
    if item.range_line_list.is_empty() {
        return false;
    }
    let lines: Vec<(Section, usize)> = item.range_line_list.clone();
    let text = |item: &Item, (section, index): (Section, usize)| item.section(section).get(index).map(|l| l.line.replace(" Passive Skills in Radius also grant", ":")).unwrap_or_default();
    let mut changed = false;
    if cx.settings.show_all_item_affixes && item.is_unique_or_relic() {
        for (i, line) in lines.iter().enumerate() {
            let label = text(item, *line);
            ui.horizontal(|ui| {
                if let Some(mod_line) = item.section_mut(line.0).get_mut(line.1) {
                    let mut range = mod_line.range.unwrap_or(cx.settings.default_item_affix_quality);
                    if crate::widgets::slider::Slider::new(&mut range).size(100.0, 18.0).show(ui).changed() {
                        mod_line.range = Some(range);
                        changed = true;
                    }
                }
                ui.label(plain_text(&label)).on_hover_text(format!("Line {}", i + 1));
            });
        }
        return changed;
    }
    state.range_line = state.range_line.min(lines.len() - 1);
    ui.horizontal(|ui| {
        let options: Vec<(usize, String)> = lines.iter().enumerate().map(|(i, l)| (i, text(item, *l))).collect();
        if let Some(i) = combo(ui, "item_range_line", 350.0, &options[state.range_line].1, &options, &state.range_line) {
            state.range_line = i;
        }
        let (section, index) = lines[state.range_line];
        if let Some(mod_line) = item.section_mut(section).get_mut(index) {
            let mut range = mod_line.range.unwrap_or(cx.settings.default_item_affix_quality);
            if crate::widgets::slider::Slider::new(&mut range).size(100.0, 18.0).show(ui).changed() {
                mod_line.range = Some(range);
                changed = true;
            }
        }
    });
    changed
}

/// A stored item copied into the display item, keeping its id.
pub fn show_stored(ctx: &ItemContext, items: &BTreeMap<i64, Item>, id: i64) -> Option<DisplayState> {
    items.get(&id).map(|item| DisplayState::new(super::display_copy(ctx, item)))
}
