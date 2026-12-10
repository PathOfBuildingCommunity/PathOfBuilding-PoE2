//! "Corrupted Item" (`CorruptDisplayItem`): corruption enchants from `data.itemMods.Corruption`
//! (Glimpse of Chaos enchants on helmets), sorted by name or by a stat, and for uniques the
//! corrupted roll range of each scalable explicit line.

use std::collections::HashMap;

use eframe::egui::{self, Color32, FontId, Ui};
use pob_core::Value;
use pob_items::tools::apply_range;
use pob_items::{Item, ItemContext, ModLine};

use super::mod_compare_lines;
use crate::build_list::modal;
use crate::format::colored_job;
use crate::tabs::items::display::DisplayState;
use crate::tabs::items::stat_sort::{comparison_slot, mod_sort_label, mod_sort_options, sort_order, sorted_mod_value};
use crate::tabs::items::tooltip::{ItemOrigin, TipContext};
use crate::tabs::items::tooltip_ui::{TooltipCache, framed};
use crate::widgets::dropdown::Dropdown;

const MAX_ENCHANTS: usize = 8;
const ROLL_MIN: f64 = 0.78;
const ROLL_SPAN: f64 = 0.44;

/// A corruption modifier of the enchant lists.
#[derive(Clone, Debug, PartialEq)]
pub struct CorruptMod {
    pub lines: Vec<String>,
    pub tags: Vec<String>,
    pub stat_order: Vec<f64>,
    pub group: String,
    pub level: f64,
}

impl CorruptMod {
    /// `table.concat(mod, "/")`.
    pub fn label(&self) -> String {
        self.lines.join("/")
    }
}

/// `CorruptMod`'s `currentModType` and its source label.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(in crate::tabs::items) enum Source {
    Corrupted,
    GlimpseOfChaos,
}

impl Source {
    fn mod_type(self) -> &'static str {
        match self {
            Source::Corrupted => "Corrupted",
            Source::GlimpseOfChaos => "SpecialCorrupted",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Source::Corrupted => "Corrupted",
            Source::GlimpseOfChaos => "Glimpse of Chaos",
        }
    }
}

pub struct Corrupt {
    pub(in crate::tabs::items) sources: Vec<Source>,
    pub(in crate::tabs::items) source: Source,
    lists: HashMap<Source, Vec<CorruptMod>>,
    pub(in crate::tabs::items) sort: usize,
    /// Sort values per source and sort option.
    values: HashMap<(Source, usize), Vec<f64>>,
    /// The chosen mod of each enchant dropdown, by index into the source's list.
    selections: [Option<usize>; MAX_ENCHANTS],
    rolls_mode: bool,
    /// The explicit lines a corruption can rescale, with the chosen multiplier.
    pub(in crate::tabs::items) rolls: Vec<(usize, f64)>,
}

impl Corrupt {
    pub fn new(item: &Item, ctx: &ItemContext, default_quality: f64) -> Self {
        let helmet = item.base.is_some_and(|b| b.item_type == "Helmet");
        let mut sources = vec![Source::Corrupted];
        if helmet {
            sources.push(Source::GlimpseOfChaos);
        }
        let source = if helmet && item.title.as_deref() == Some("Glimpse of Chaos") { Source::GlimpseOfChaos } else { Source::Corrupted };
        let lists = [Source::Corrupted, Source::GlimpseOfChaos].into_iter().map(|s| (s, corruption_mods(item, s.mod_type()))).collect();
        let rolls = if item.is_unique_or_relic() { scalable_lines(ctx, item, default_quality) } else { Vec::new() };
        Self { sources, source, lists, sort: 0, values: HashMap::new(), selections: [None; MAX_ENCHANTS], rolls_mode: false, rolls }
    }

    /// `enchantNum`.
    fn enchant_count(&self, item: &Item) -> usize {
        if self.source == Source::GlimpseOfChaos && item.title.as_deref() == Some("Glimpse of Chaos") { MAX_ENCHANTS } else { 2 }
    }

    pub(in crate::tabs::items) fn list(&self) -> &[CorruptMod] {
        &self.lists[&self.source]
    }

    fn chosen(&self, count: usize) -> Vec<&CorruptMod> {
        self.selections.iter().take(count).flatten().map(|i| &self.list()[*i]).collect()
    }
}

/// `buildEnchantList`: mods of the type the item can roll (every special one), by their
/// first line with numbers and ranges masked, then by level.
pub fn corruption_mods(item: &Item, mod_type: &str) -> Vec<CorruptMod> {
    let Some(mods) = pob_data::global().item_mods.get("Corruption").and_then(Value::as_table) else { return Vec::new() };
    let mut list: Vec<CorruptMod> = mods
        .map
        .values()
        .filter(|m| m.get("type").as_str() == Some(mod_type))
        .filter(|m| mod_type == "SpecialCorrupted" || item.get_mod_spawn_weight(m, None, None) > 0.0)
        .map(|m| CorruptMod {
            lines: strings(m),
            tags: strings(m.get("modTags")),
            stat_order: m.get("statOrder").as_table().map(|t| t.seq.iter().map(|v| v.num_or(0.0)).collect()).unwrap_or_default(),
            group: m.get("group").to_lua_string(),
            level: m.get("level").num_or(0.0),
        })
        .collect();
    list.sort_by(|a, b| sort_key(a).cmp(&sort_key(b)).then(a.level.total_cmp(&b.level)));
    list
}

fn strings(v: &Value) -> Vec<String> {
    v.as_table().map(|t| t.seq.iter().map(Value::to_lua_string).collect()).unwrap_or_default()
}

/// `mod[1]:lower():gsub("%(.-%)","$"):gsub("[%+%-%%]",""):gsub("%d+","$")`.
fn sort_key(m: &CorruptMod) -> Vec<u8> {
    let first = m.lines.first().map(|l| l.to_lowercase()).unwrap_or_default();
    let masked = pob_lua_pattern::replace(&first, "%(.-%)", "$");
    let stripped = pob_lua_pattern::replace(&masked, "[%+%-%%]", "");
    pob_lua_pattern::replace(&stripped, "%d+", "$").into_bytes()
}

/// The explicit lines whose values change inside the corruption range.
fn scalable_lines(ctx: &ItemContext, item: &Item, default_quality: f64) -> Vec<(usize, f64)> {
    item.explicit_mod_lines
        .iter()
        .enumerate()
        .filter(|(_, line)| scaled_line(ctx, line, default_quality, 2.0) != line.line && item.check_mod_line_variant(line))
        .map(|(i, line)| (i, line.corrupted_range.unwrap_or(1.0)))
        .collect()
}

fn scaled_line(ctx: &ItemContext, line: &ModLine, default_quality: f64, multiplier: f64) -> String {
    apply_range(ctx, &line.line, line.range.unwrap_or(default_quality), Some(line.value_scalar.unwrap_or(1.0)), Some(multiplier))
}

/// `applyCorruptionMods`: the mods' lines become the enchants, in stat order, ahead of the
/// anoints already there.
pub fn apply_corruption_mods(item: &mut Item, mods: &[&CorruptMod]) {
    let mut lines: Vec<(f64, ModLine)> = Vec::new();
    for m in mods {
        for (i, text) in m.lines.iter().enumerate() {
            let line = if m.tags.is_empty() { text.clone() } else { format!("{{tags:{}}}{text}", m.tags.join(",")) };
            lines.push((m.stat_order.get(i).copied().unwrap_or(0.0), ModLine { line, enchant: true, ..Default::default() }));
        }
    }
    lines.sort_by(|a, b| a.0.total_cmp(&b.0));
    let anoints: Vec<ModLine> = item.enchant_mod_lines.drain(..).filter(|l| pob_lua_pattern::find(&l.line, "Allocates .*", 1, false).is_some()).collect();
    item.enchant_mod_lines = lines.into_iter().map(|(_, l)| l).chain(anoints).collect();
}

/// `corruptItem`.
fn corrupt_item(ctx: &ItemContext, item: &Item, state: &Corrupt) -> Item {
    let mut source = item.clone();
    let mut new = Item::new(ctx, &source.build_raw(ctx), None, false);
    new.id = item.id;
    new.corrupted = true;
    if state.rolls_mode {
        for (index, range) in &state.rolls {
            if let Some(line) = new.explicit_mod_lines.get_mut(*index)
                && *range != 1.0
            {
                line.corrupted_range = Some(*range);
            }
        }
    } else {
        apply_corruption_mods(&mut new, &state.chosen(state.enchant_count(item)));
    }
    new.build_and_parse_raw(ctx);
    new
}

pub fn show(ctx: &egui::Context, cx: &TipContext, state: &mut Corrupt, display: &mut Option<DisplayState>, tips: &mut TooltipCache) -> bool {
    let Some(item) = display.as_ref().map(|d| d.item.clone()) else { return true };
    let mut done = None;
    modal(ctx, "Corrupted Item", |ui| {
        if item.is_unique_or_relic() {
            ui.horizontal(|ui| {
                if ui.selectable_label(!state.rolls_mode, "Enchants").clicked() {
                    state.rolls_mode = false;
                }
                if ui.selectable_label(state.rolls_mode, "Roll Ranges").clicked() {
                    state.rolls_mode = true;
                }
            });
        }
        if state.rolls_mode {
            roll_controls(ui, cx, &item, state);
        } else {
            enchant_controls(ui, cx, &item, state);
        }
        ui.horizontal(|ui| {
            let save = ui.button("Corrupted");
            let preview = corrupt_item(cx.item_ctx, &item, state);
            let tt = tips.get(cx, &preview, ItemOrigin::Other, None, false);
            save.clone().on_hover_ui(|ui| {
                framed(ui, &tt, 480.0, false);
            });
            if save.clicked() {
                done = Some(true);
            }
            if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                done = Some(false);
            }
        });
    });
    if done == Some(true)
        && let Some(d) = display.as_mut()
    {
        d.item = corrupt_item(cx.item_ctx, &d.item, state);
    }
    done.is_some()
}

fn enchant_controls(ui: &mut Ui, cx: &TipContext, item: &Item, state: &mut Corrupt) {
    let options = mod_sort_options();
    ui.horizontal(|ui| {
        ui.label("Source:");
        let labels: Vec<&str> = state.sources.iter().map(|s| s.label()).collect();
        let index = state.sources.iter().position(|s| *s == state.source);
        let chosen = Dropdown::new("corrupt_source").width(150.0).selected_text(state.source.label()).show(ui, index, &labels).chosen;
        if let Some(source) = chosen.map(|i| state.sources[i]).filter(|s| *s != state.source) {
            state.source = source;
            state.selections = [None; MAX_ENCHANTS];
        }
        ui.add_space(20.0);
        ui.label("Sort by:");
        let labels: Vec<String> = options.iter().map(|o| mod_sort_label(*o)).collect();
        Dropdown::new("corrupt_sort").width(240.0).show_index(ui, &mut state.sort, &labels);
    });
    let order = enchant_order(cx, item, state);
    let count = state.enchant_count(item);
    for slot in 0..count {
        let taken: Vec<&str> = (0..count).filter(|o| *o != slot).filter_map(|o| state.selections[o]).map(|i| state.list()[i].group.as_str()).collect();
        let choices: Vec<usize> = order.iter().copied().filter(|i| !taken.contains(&state.list()[*i].group.as_str())).collect();
        if state.selections[slot].is_some_and(|s| !choices.contains(&s)) {
            state.selections[slot] = None;
        }
        let label = if count == 1 { "Enchant:".to_string() } else { format!("Enchant #{}:", slot + 1) };
        let labels: Vec<String> = std::iter::once("None".to_string()).chain(choices.iter().map(|i| state.list()[*i].label())).collect();
        let index = state.selections[slot].map_or(Some(0), |s| choices.iter().position(|c| *c == s).map(|p| p + 1));
        let mut picked = None;
        ui.horizontal(|ui| {
            ui.add_sized([90.0, 18.0], egui::Label::new(label));
            let output = Dropdown::new(("corrupt_enchant", slot)).width(440.0).show_with(ui, index, &labels, |row, n| {
                let Some(m) = n.checked_sub(1).map(|n| &state.list()[choices[n]]) else { return };
                let mut lines: Vec<String> = m.lines.iter().map(|l| format!("^7{l}")).collect();
                lines.extend(mod_compare_lines(cx, item, &m.lines, &m.tags, Some("Corrupted")));
                row.show_tooltip_ui(|ui| {
                    for line in &lines {
                        ui.label(colored_job(line, FontId::proportional(14.0), Color32::WHITE));
                    }
                });
            });
            picked = output.chosen.map(|n| n.checked_sub(1).map(|n| choices[n]));
        });
        if let Some(choice) = picked {
            state.selections[slot] = choice;
        }
    }
}

/// `sortEnchantList`: the display order of the current source's mods.
pub(in crate::tabs::items) fn enchant_order(cx: &TipContext, item: &Item, state: &mut Corrupt) -> Vec<usize> {
    let Some(stat) = mod_sort_options()[state.sort] else { return sort_order(None, state.list().len()) };
    let key = (state.source, state.sort);
    if !state.values.contains_key(&key) {
        let slot = comparison_slot(cx.build, cx.model, cx.views, &cx.flags, item);
        let values = state.list().iter().map(|m| sorted_mod_value(cx.build, cx.item_ctx, item, &slot, stat, |test| apply_corruption_mods(test, &[m]))).collect();
        state.values.insert(key, values);
    }
    sort_order(state.values.get(&key).map(Vec::as_slice), state.list().len())
}

fn roll_controls(ui: &mut Ui, cx: &TipContext, item: &Item, state: &mut Corrupt) {
    let quality = cx.settings.default_item_affix_quality;
    for (index, range) in state.rolls.iter_mut() {
        let Some(line) = item.explicit_mod_lines.get(*index) else { continue };
        ui.horizontal(|ui| {
            ui.label(format!("{range:.2}"));
            let mut position = (*range - ROLL_MIN) / ROLL_SPAN;
            if crate::widgets::slider::Slider::new(&mut position).size(80.0, 18.0).show(ui).changed() {
                *range = ROLL_MIN + (ROLL_SPAN * position * 100.0).round() / 100.0;
            }
            let text = scaled_line(cx.item_ctx, line, quality, *range);
            ui.add(egui::Label::new(colored_job(&format!("^7{text}"), FontId::proportional(14.0), Color32::WHITE)).wrap());
        });
    }
}
