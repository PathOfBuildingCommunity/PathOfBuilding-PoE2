//! "Add Modifier to Item" (`AddCustomModifierToDisplayItem`): the crafting sources, the
//! stat sort of their lists and the custom line.

use std::collections::HashMap;

use eframe::egui::{self, Color32, FontId};
use pob_items::{Item, ItemContext, ModLine};

use super::modifier_sources::{ModChoice, affix_choices, desecrated_choices, emotion_choices, essence_choices, rune_influenced_choices};
use super::{Popup, mod_compare_lines};
use crate::build_list::modal;
use crate::format::colored_job;
use crate::tabs::items::display::DisplayState;
use crate::tabs::items::stat_sort::{comparison_slot, mod_sort_label, mod_sort_options, sort_order, sorted_mod_value};
use crate::tabs::items::tooltip::{ItemOrigin, TipContext};
use crate::tabs::items::tooltip_ui::{TooltipCache, framed};
use crate::widgets::dropdown::Dropdown;

const CUSTOM: &str = "Custom";

pub struct AddModifier {
    sources: Vec<(&'static str, Vec<ModChoice>)>,
    source: usize,
    /// Index into the source's list, in default order.
    choice: usize,
    custom: String,
    sort: usize,
    /// Sort values per source and sort option.
    values: HashMap<(usize, usize), Vec<f64>>,
}

impl Popup {
    /// `AddCustomModifierToDisplayItem`.
    pub fn add_modifier(item: &Item) -> Self {
        let mut sources: Vec<(&'static str, Vec<ModChoice>)> = Vec::new();
        if !item.crafted {
            sources.push(("Prefix", affix_choices(item, "Prefix")));
            sources.push(("Suffix", affix_choices(item, "Suffix")));
        }
        let optional = [("Essence", essence_choices(item)), ("Desecrated", desecrated_choices(item)), ("Rune-Influenced", rune_influenced_choices(item))];
        sources.extend(optional.into_iter().filter(|(_, list)| !list.is_empty()));
        if item.base.is_some_and(|b| b.item_type == "Jewel") {
            let emotions = emotion_choices(item);
            if !emotions.is_empty() {
                sources.push(("Emotion", emotions));
            }
        }
        sources.push((CUSTOM, Vec::new()));
        Popup::AddModifier(AddModifier { sources, source: 0, choice: 0, custom: String::new(), sort: 0, values: HashMap::new() })
    }
}

pub fn show(ctx: &egui::Context, cx: &TipContext, state: &mut AddModifier, display: &mut Option<DisplayState>, tips: &mut TooltipCache) -> bool {
    let Some(current) = display.as_ref().map(|d| d.item.clone()) else { return true };
    let mut done = None;
    modal(ctx, "Add Modifier to Item", |ui| {
        let custom = state.sources[state.source].0 == CUSTOM;
        ui.horizontal(|ui| source_and_sort(ui, state, custom));
        ui.horizontal(|ui| {
            ui.label("Modifier:");
            if custom {
                crate::widgets::popup::default_focus(&ui.add(crate::widgets::edit::Edit::singleline(&mut state.custom).width(440.0)));
                return;
            }
            modifier_select(ui, cx, &current, state);
        });
        ui.horizontal(|ui| {
            let add = ui.button("Add");
            let preview = with_modifier(cx.item_ctx, &current, state);
            let tt = tips.get(cx, &preview, ItemOrigin::Other, None, false);
            if add.clicked() || crate::widgets::popup::enter(ui) {
                done = Some(true);
            }
            add.on_hover_ui(|ui| {
                framed(ui, &tt, 480.0, false);
            });
            if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                done = Some(false);
            }
        });
    });
    if done == Some(true)
        && let Some(state_item) = display.as_mut()
    {
        state_item.item = with_modifier(cx.item_ctx, &state_item.item, state);
    }
    done.is_some()
}

fn source_and_sort(ui: &mut egui::Ui, state: &mut AddModifier, custom: bool) {
    ui.label("Source:");
    let labels: Vec<&str> = state.sources.iter().map(|(name, _)| *name).collect();
    ui.add_enabled_ui(state.sources.len() > 1, |ui| {
        if Dropdown::new("modifier_source").width(150.0).show_index(ui, &mut state.source, &labels).changed() {
            state.choice = 0;
        }
    });
    if custom {
        return;
    }
    ui.add_space(20.0);
    ui.label("Sort by:");
    let options = mod_sort_options();
    let labels: Vec<String> = options.iter().map(|o| mod_sort_label(*o)).collect();
    if Dropdown::new("modifier_sort").width(240.0).show_index(ui, &mut state.sort, &labels).changed() {
        state.choice = usize::MAX;
    }
}

fn modifier_select(ui: &mut egui::Ui, cx: &TipContext, item: &Item, state: &mut AddModifier) {
    let order = display_order(cx, item, state);
    let choices = &state.sources[state.source].1;
    if state.choice >= choices.len() {
        state.choice = order.first().copied().unwrap_or(0);
    }
    let labels: Vec<&str> = order.iter().map(|i| choices[*i].label.as_str()).collect();
    let selected = order.iter().position(|i| *i == state.choice);
    let output = Dropdown::new("modifier_select").width(600.0).show_with(ui, selected, &labels, |row, n| {
        let choice = &choices[order[n]];
        let mut lines: Vec<String> = choice.lines.iter().map(|l| format!("^7{l}")).collect();
        lines.extend(mod_compare_lines(cx, item, &choice.lines, &choice.tags, choice.affix.as_deref()));
        row.show_tooltip_ui(|ui| {
            for line in &lines {
                ui.label(colored_job(line, FontId::proportional(15.0), Color32::WHITE));
            }
        });
    });
    if let Some(n) = output.chosen {
        state.choice = order[n];
    }
}

/// `applySort`: the source's list by the chosen stat, measured once per source and stat.
fn display_order(cx: &TipContext, item: &Item, state: &mut AddModifier) -> Vec<usize> {
    let len = state.sources[state.source].1.len();
    let Some(stat) = mod_sort_options()[state.sort] else { return sort_order(None, len) };
    let key = (state.source, state.sort);
    if !state.values.contains_key(&key) {
        let slot = comparison_slot(cx.build, cx.model, cx.views, &cx.flags, item);
        let tree = cx.build.spec().tree.clone();
        let values = state.sources[state.source]
            .1
            .iter()
            .map(|choice| sorted_mod_value(cx.build, cx.item_ctx, item, &slot, stat, |test| add_lines(test, choice, &tree)))
            .collect();
        state.values.insert(key, values);
    }
    sort_order(state.values.get(&key).map(Vec::as_slice), len)
}

/// The sort's `addModToItem`: the lines as custom explicit lines.
fn add_lines(item: &mut Item, choice: &ModChoice, tree: &pob_tree::PassiveTree) {
    for line in &choice.lines {
        let line = super::allocates_name(line, tree);
        item.explicit_mod_lines.push(ModLine { line, mod_tags: choice.tags.clone(), custom: true, ..Default::default() });
    }
}

/// `addModifier`: the display item rebuilt with the chosen lines.
fn with_modifier(ctx: &ItemContext, item: &Item, state: &AddModifier) -> Item {
    let mut source = item.clone();
    let mut new = Item::new(ctx, &source.build_raw(ctx), None, false);
    new.id = item.id;
    let (name, choices) = &state.sources[state.source];
    if *name == CUSTOM {
        if !state.custom.trim().is_empty() {
            new.explicit_mod_lines.push(ModLine { line: state.custom.clone(), custom: true, ..Default::default() });
        }
    } else if let Some(choice) = choices.get(state.choice) {
        for line in &choice.lines {
            new.explicit_mod_lines.push(ModLine { line: line.clone(), mod_tags: choice.tags.clone(), custom: true, desecrated: choice.desecrated, ..Default::default() });
        }
    }
    new.build_and_parse_raw(ctx);
    new
}
