//! Affix selection for crafted items (`UpdateAffixControls` / `UpdateAffixControl`, the
//! "Modifier sorting" dropdown, and the affix dropdowns with their tooltips and roll
//! sliders).

use std::collections::{BTreeSet, HashMap};
use std::hash::{DefaultHasher, Hash, Hasher};

use eframe::egui::{self, Ui};
use pob_core::{Table, Value};
use pob_items::{Affix, Item, ItemContext, Range};

use super::popups::mod_compare_lines;
use super::stat_sort::{comparison_slot, measured_value, mod_sort_label, mod_sort_options, sort_order, sort_test_item};
use super::tooltip::TipContext;
use super::tooltip_ui::{TooltipCache, show_lines};
use crate::widgets::dropdown::Dropdown;

/// `controls.craftingSorting` and the stat values its sort measured, per affix dropdown
/// and item text, dropped when the build recalculates.
#[derive(Default)]
pub struct CraftSort {
    index: usize,
    revision: u64,
    values: HashMap<(u64, usize, usize), Vec<f64>>,
}

#[cfg(test)]
impl CraftSort {
    /// `craftingSorting:SelByValue(stat, "stat")`.
    pub fn select_stat(&mut self, stat: &str) {
        if let Some(index) = mod_sort_options().iter().position(|o| o.and_then(|s| s.stat()) == Some(stat)) {
            self.index = index;
        }
    }
}

/// An entry of an affix dropdown: one mod, or every tier of a stat series.
#[derive(Clone, Debug, PartialEq)]
pub struct AffixEntry {
    pub label: String,
    /// Mod ids, lowest tier first.
    pub mod_list: Vec<String>,
    /// Set when the entry is a single mod (jewels).
    pub mod_id: Option<String>,
    pub have_range: bool,
}

pub fn affix_controls(ui: &mut Ui, cx: &TipContext, item: &mut Item, sort: &mut CraftSort, tips: &mut TooltipCache) -> bool {
    let ctx = cx.item_ctx;
    let Some(affixes) = item.affixes else { return false };
    sort_control(ui, sort);
    let prefix_limit = item.prefixes.limit.unwrap_or(item.affix_limit / 2.0) as usize;
    let total = item.affix_limit as usize;
    let mut changed = false;
    for i in 0..total {
        let (is_prefix, index) = if i < prefix_limit { (true, i) } else { (false, i - prefix_limit) };
        let entries = affix_entries(item, affixes, is_prefix, index);
        let order = sorted_order(cx, item, &entries, sort, (is_prefix, index));
        let list = if is_prefix { &item.prefixes } else { &item.suffixes };
        let current = list.list.get(index).cloned().unwrap_or_else(Affix::none);
        let selected = entries.iter().position(|e| e.mod_list.contains(&current.mod_id));
        let mut new_affix: Option<Affix> = None;
        ui.horizontal(|ui| {
            ui.label(if is_prefix { "Prefix:" } else { "Suffix:" });
            let labels: Vec<&str> = std::iter::once("None").chain(order.iter().map(|e| entries[*e].label.as_str())).collect();
            let index = selected.and_then(|s| order.iter().position(|e| *e == s)).map_or(0, |n| n + 1);
            let chosen = Dropdown::new(("item_affix", i))
                .width(400.0)
                .show_with(ui, Some(index), &labels, |row, n| {
                    let Some(entry) = n.checked_sub(1).map(|n| &entries[order[n]]) else { return };
                    let lines = tips.lines(cx, ("affix", &item.raw, &entry.label, &entry.mod_list), || affix_entry_tooltip(cx, item, affixes, entry));
                    show_lines(row, &lines);
                })
                .chosen;
            new_affix = match chosen {
                Some(0) => Some(Affix { fractured: current.fractured, ..Affix::none() }),
                Some(n) => {
                    let entry = &entries[order[n - 1]];
                    let val = slider_value(entry, &current, ctx.settings.default_item_affix_quality);
                    Some(affix_for(entry, val, current.fractured, affixes))
                }
                None => None,
            };
        });
        if let Some(entry) = selected.map(|s| &entries[s]).filter(|e| e.have_range) {
            let mut val = slider_value(entry, &current, ctx.settings.default_item_affix_quality);
            ui.horizontal(|ui| {
                ui.label("Roll:");
                let tiers = entry.mod_list.len();
                let slider = crate::widgets::slider::Slider::new(&mut val).size(if tiers > 1 { 300.0 } else { 100.0 }, 16.0);
                let slider = if tiers > 1 && entry.mod_id.is_none() { slider.div_count(tiers) } else { slider };
                let tooltip = |ui: &mut Ui, val: f64| affix_tooltip(ui, ctx, entry, val, current.fractured, affixes);
                if slider.tooltip(tooltip).show(ui).changed() {
                    new_affix = Some(affix_for(entry, val, current.fractured, affixes));
                }
            });
        }
        let Some(affix) = new_affix else { continue };
        let list = if is_prefix { &mut item.prefixes.list } else { &mut item.suffixes.list };
        while list.len() <= index {
            list.push(Affix::none());
        }
        list[index] = affix;
        item.craft(ctx);
        changed = true;
    }
    changed
}

/// "Modifier sorting:" (`craftingSorting`): "Default" or a stat the affix lists are sorted by.
fn sort_control(ui: &mut Ui, sort: &mut CraftSort) {
    let options = mod_sort_options();
    let labels: Vec<String> = options.iter().map(|o| mod_sort_label(*o)).collect();
    ui.horizontal(|ui| {
        ui.label("Modifier sorting:");
        Dropdown::new("item_crafting_sort").width(200.0).show_index(ui, &mut sort.index, &labels);
    });
}

/// The display order of an affix dropdown's entries: the default order, or by what each
/// entry's mod at the default roll adds to the sorted stat (`sortModList` over
/// `getSortedModValue`), highest first.
pub(super) fn sorted_order(cx: &TipContext, item: &Item, entries: &[AffixEntry], sort: &mut CraftSort, position: (bool, usize)) -> Vec<usize> {
    let Some(stat) = mod_sort_options().get(sort.index).copied().flatten() else { return sort_order(None, entries.len()) };
    if sort.revision != cx.build.revision {
        sort.revision = cx.build.revision;
        sort.values.clear();
    }
    let mut hasher = DefaultHasher::new();
    item.raw.hash(&mut hasher);
    let (is_prefix, index) = position;
    let key = (hasher.finish(), sort.index, if is_prefix { index } else { 100 + index });
    if !sort.values.contains_key(&key) {
        let slot = comparison_slot(cx.build, cx.model, cx.views, &cx.flags, item);
        let values = affix_sort_items(cx.item_ctx, item, entries, position).iter().map(|test| measured_value(cx.build, cx.item_ctx, &slot, stat, test)).collect();
        sort.values.insert(key, values);
    }
    sort_order(sort.values.get(&key).map(Vec::as_slice), entries.len())
}

/// The copy of the item each entry is measured with: the affix at `position` replaced by
/// the entry's mod at the default roll.
pub(super) fn affix_sort_items(ctx: &ItemContext, item: &Item, entries: &[AffixEntry], (is_prefix, index): (bool, usize)) -> Vec<Item> {
    let quality = ctx.settings.default_item_affix_quality;
    entries
        .iter()
        .map(|entry| {
            let pick = ((entry.mod_list.len() - 1) as f64 * quality).round() as usize;
            let mod_id = entry.mod_list[pick.min(entry.mod_list.len() - 1)].clone();
            sort_test_item(ctx, item, |test| {
                let list = if is_prefix { &mut test.prefixes.list } else { &mut test.suffixes.list };
                while list.len() <= index {
                    list.push(Affix::none());
                }
                list[index] = Affix { mod_id, range: Some(Range::Single(quality)), fractured: false };
                test.craft(ctx);
            })
        })
        .collect()
}

/// `displayItemAffix<n>.tooltipFunc`: the affix (or the range over its tiers), its level and
/// tags, then what adding it does to the build.
fn affix_entry_tooltip(cx: &TipContext, item: &Item, affixes: &Table, entry: &AffixEntry) -> Vec<(f32, String)> {
    let lines_of = |m: &Value| -> Vec<String> { m.as_table().map(|t| t.seq.iter().map(Value::to_lua_string).collect()).unwrap_or_default() };
    let tags_of = |m: &Value| -> Vec<String> { m.get("modTags").as_table().map(|t| t.seq.iter().map(Value::to_lua_string).collect()).unwrap_or_default() };
    let level = |m: &Value| pob_core::lua_fmt::num_to_string(m.get("level").num_or(0.0));
    let mut out = Vec::new();
    let single = entry.mod_id.as_ref().or((entry.mod_list.len() == 1).then(|| &entry.mod_list[0]));
    if let Some(m) = single.and_then(|id| affixes.get(id)) {
        out.push((16.0, format!("^7Affix: {}", m.get("affix").as_str().unwrap_or_default())));
        out.extend(lines_of(m).into_iter().map(|l| (14.0, format!("^7{l}"))));
        if m.get("level").num_or(0.0) > 1.0 {
            out.push((16.0, format!("Level: {}", level(m))));
        }
        let tags = tags_of(m);
        if !tags.is_empty() {
            out.push((16.0, format!("Tags: {}", tags.join(", "))));
        }
    } else if let (Some(min), Some(max)) = (entry.mod_list.first().and_then(|id| affixes.get(id)), entry.mod_list.last().and_then(|id| affixes.get(id))) {
        out.push((16.0, format!("^7{} Tiers", entry.mod_list.len())));
        let max_lines = lines_of(max);
        for (l, line) in lines_of(min).iter().enumerate() {
            let max_line = max_lines.get(l).cloned().unwrap_or_default();
            out.push((14.0, tier_range_line(line, &max_line)));
        }
        out.push((16.0, format!("Level: {} to {}", level(min), level(max))));
        let tags = tags_of(max);
        if !tags.is_empty() {
            out.push((16.0, format!("Tags: {}", tags.join(", "))));
        }
    }
    let quality = cx.item_ctx.settings.default_item_affix_quality;
    let compared = match single {
        Some(id) => Some(id),
        None => entry.mod_list.get(((entry.mod_list.len().max(1) - 1) as f64 * quality).round() as usize),
    };
    if let Some(m) = compared.and_then(|id| affixes.get(id)) {
        let kind = m.get("type").as_str().map(str::to_string);
        for line in mod_compare_lines(cx, item, &lines_of(m), &tags_of(m), kind.as_deref()) {
            out.extend(line.split('\n').map(|part| (14.0, part.to_string())));
        }
    }
    out
}

/// A line over every tier: each number of the lowest tier's line (with its range taken at
/// the minimum) becomes "(min-max)" against the highest tier's line (taken at the maximum);
/// a highest tier line without a range is shown as it is.
pub(super) fn tier_range_line(min_line: &str, max_line: &str) -> String {
    let range = "%((%d[%d%.]*)%-(%d[%d%.]*)%)";
    let max_text = pob_lua_pattern::replace(max_line, range, "%2");
    if max_text == max_line {
        return max_text;
    }
    let min_text = pob_lua_pattern::replace(min_line, range, "%1");
    let mut start = 1;
    pob_lua_pattern::replace_with(&min_text, "%d[%d%.]*", |caps| {
        let min = caps.str(0).into_owned();
        let found = pob_lua_pattern::find(&max_text, "(%d[%d%.]*)", start, false)?;
        start = found.end as i64 + 1;
        let max = match found.captures.first() {
            Some(pob_lua_pattern::Capture::Str(bytes)) => String::from_utf8_lossy(bytes).into_owned(),
            _ => String::new(),
        };
        Some(if min == max { min } else { format!("({min}-{max})") })
    })
}

/// `slider.tooltipFunc`: the mod at the previewed position, its tier and level.
fn affix_tooltip(ui: &mut Ui, ctx: &ItemContext, entry: &AffixEntry, val: f64, fractured: bool, affixes: &Table) {
    let affix = affix_for(entry, val, fractured, affixes);
    let Some(m) = affixes.get(&affix.mod_id) else { return };
    let lines: Vec<&str> = m.as_table().map(|t| t.seq.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    let range = roll_of(&affix).unwrap_or(0.5);
    let mut tip: Vec<(f32, String)> = lines.iter().map(|line| (16.0, pob_items::tools::apply_range(ctx, line, range, None, None))).collect();
    tip.push((0.0, String::new()));
    let name = m.get("affix").as_str().unwrap_or_default();
    let tiers = entry.mod_list.len();
    let header = match entry.mod_list.iter().position(|id| *id == affix.mod_id) {
        Some(pos) if tiers > 1 => format!("^7Affix: Tier {} ({name})", tiers - pos),
        _ => format!("^7Affix: {name}"),
    };
    tip.push((16.0, header));
    tip.extend(lines.iter().map(|line| (14.0, line.to_string())));
    let level = m.get("level").num_or(1.0);
    if level > 1.0 {
        tip.push((16.0, format!("Level: {}", pob_core::lua_fmt::num_to_string(level))));
    }
    for (size, line) in tip {
        if size == 0.0 {
            ui.separator();
            continue;
        }
        ui.label(crate::format::colored_job(&line, egui::FontId::proportional(size), egui::Color32::WHITE));
    }
}

/// The slider position of the selected affix: its tier plus its roll within the tier.
fn slider_value(entry: &AffixEntry, current: &Affix, default: f64) -> f64 {
    if entry.mod_id.is_some() || entry.mod_list.len() <= 1 {
        return roll_of(current).unwrap_or(default);
    }
    let Some(index) = entry.mod_list.iter().position(|m| *m == current.mod_id) else { return default };
    let mut range = roll_of(current).unwrap_or(0.5).clamp(0.0, 1.0);
    if range == 0.0 && index > 0 {
        range = 1e-4;
    }
    (index as f64 + range) / entry.mod_list.len() as f64
}

fn roll_of(affix: &Affix) -> Option<f64> {
    match &affix.range {
        Some(Range::Single(r)) => Some(*r),
        Some(Range::Multi(list)) => list.first().copied(),
        None => None,
    }
}

/// The affix for a slider position (`slider:GetDivVal` and `verifyRange`).
fn affix_for(entry: &AffixEntry, val: f64, fractured: bool, affixes: &Table) -> Affix {
    if let Some(id) = &entry.mod_id {
        return Affix { mod_id: id.clone(), range: Some(Range::Single(val)), fractured };
    }
    let count = entry.mod_list.len();
    let (index, range) = crate::widgets::slider::div_val(val, Some(count));
    let index = index.min(count).max(1);
    let range = verify_range(range, index, &entry.mod_list, affixes);
    Affix { mod_id: entry.mod_list[index - 1].clone(), range: Some(Range::Single(range)), fractured }
}

/// Flips the roll when neighbouring tiers run in opposite directions, so the slider moves
/// through the values continuously.
fn verify_range(range: f64, index: usize, mod_list: &[String], affixes: &Table) -> f64 {
    let get = |i: usize| mod_list.get(i.wrapping_sub(1)).and_then(|id| affixes.get(id));
    let prior = (index > 1).then(|| get(index - 1)).flatten();
    let next = (index + 1 < mod_list.len()).then(|| get(index + 1)).flatten();
    let current = get(index);
    let flips = match (prior, next, current) {
        (Some(p), _, Some(c)) => flip_range(p, c),
        (None, Some(n), Some(c)) => flip_range(c, n),
        _ => false,
    };
    if flips { 1.0 - range } else { range }
}

fn flip_range(a: &Value, b: &Value) -> bool {
    let (Some((min_a, max_a)), Some((_, max_b))) = (first_range(a), first_range(b)) else { return false };
    let Some((min_b, _)) = first_range(b) else { return false };
    let ints = [min_a, max_a, min_b, max_b].iter().all(|v| v.fract() == 0.0);
    if !ints {
        return false;
    }
    if min_a < min_b { min_a + 1.0 == max_b } else { min_a - 1.0 == max_b }
}

fn first_range(m: &Value) -> Option<(f64, f64)> {
    let table = m.as_table()?;
    table.seq.iter().filter_map(Value::as_str).find_map(|line| {
        let caps = pob_lua_pattern::matches(line, "%((%d[%d%.]*)%-(%d[%d%.]*)%)")?;
        Some((caps.str(0).parse().ok()?, caps.str(1).parse().ok()?))
    })
}

/// The entries of one affix dropdown (`UpdateAffixControl`).
pub fn affix_entries(item: &Item, affixes: &Table, is_prefix: bool, index: usize) -> Vec<AffixEntry> {
    let mut extra_tags: BTreeSet<String> = BTreeSet::new();
    let mut exclude_groups: BTreeSet<String> = BTreeSet::new();
    for (prefixes, list) in [(true, &item.prefixes), (false, &item.suffixes)] {
        let limit = list.limit.unwrap_or(item.affix_limit / 2.0) as usize;
        for (i, affix) in list.list.iter().enumerate().take(limit) {
            if i == index && prefixes == is_prefix {
                continue;
            }
            let Some(m) = affixes.get(&affix.mod_id) else { continue };
            if let Some(group) = m.get("group").as_str() {
                exclude_groups.insert(group.to_string());
            }
            for tag in m.get("tags").as_table().map(|t| t.seq.as_slice()).unwrap_or_default() {
                extra_tags.insert(tag.to_lua_string());
            }
        }
    }
    let kind = if is_prefix { "Prefix" } else { "Suffix" };
    let include = |tag: &str| extra_tags.contains(tag);
    let mut ids: Vec<&String> = affixes
        .map
        .iter()
        .filter(|(_, m)| m.get("type").as_str() == Some(kind))
        .filter(|(_, m)| !m.get("group").as_str().is_some_and(|g| exclude_groups.contains(g)))
        .filter(|(_, m)| item.get_mod_spawn_weight(m, Some(&include), None) > 0.0)
        .map(|(id, _)| id)
        .collect();
    let order = |m: &Value| -> Vec<f64> { m.get("statOrder").as_table().map(|t| t.seq.iter().map(|v| v.num_or(0.0)).collect()).unwrap_or_default() };
    let line_count = |m: &Value| m.as_table().map_or(0, |t| t.seq.len());
    ids.sort_by(|a, b| {
        let (ma, mb) = (&affixes.map[*a], &affixes.map[*b]);
        let (oa, ob) = (order(ma), order(mb));
        for i in 0..line_count(ma).max(line_count(mb)) {
            match (i < line_count(ma), i < line_count(mb)) {
                (false, _) => return std::cmp::Ordering::Less,
                (_, false) => return std::cmp::Ordering::Greater,
                _ => {}
            }
            let (x, y) = (oa.get(i).copied().unwrap_or(0.0), ob.get(i).copied().unwrap_or(0.0));
            if x != y {
                return x.total_cmp(&y);
            }
        }
        mb.get("level").num_or(0.0).total_cmp(&ma.get("level").num_or(0.0))
    });
    let lines = |m: &Value| m.as_table().map(|t| t.seq.iter().map(Value::to_lua_string).collect::<Vec<_>>().join("/")).unwrap_or_default();
    let has_range = |s: &str| pob_lua_pattern::find(s, "%(%-?[%d%.]+%-%-?[%d%.]+%)", 1, false).is_some();
    let jewel = item.item_type.as_deref() == Some("Jewel") && item.base.and_then(|b| b.sub_type.as_deref()) != Some("Abyss");
    if jewel {
        let time_lost = item.base_name.as_deref().is_some_and(|n| n.contains("Time-Lost"));
        return ids
            .into_iter()
            .map(|id| {
                let text = lines(&affixes.map[id]);
                let label = if time_lost { text.replace(" Passive Skills in Radius also grant", ":") } else { text.clone() };
                AffixEntry { label, mod_list: vec![id.clone()], mod_id: Some(id.clone()), have_range: has_range(&text) }
            })
            .collect();
    }
    let mut entries: Vec<(AffixEntry, Vec<f64>)> = Vec::new();
    for id in ids {
        let m = &affixes.map[id];
        let series = order(m);
        let new_series = entries.last().is_none_or(|(_, o)| *o != series);
        if new_series {
            let text = lines(m);
            entries.push((AffixEntry { have_range: has_range(&text), label: text, mod_list: Vec::new(), mod_id: None }, series));
        }
        let (entry, _) = entries.last_mut().expect("pushed above");
        entry.mod_list.insert(0, id.clone());
        if entry.mod_list.len() == 2 {
            let hashed = pob_lua_pattern::replace(&entry.label, "%(%-?[%d%.]+%-%-?[%d%.]+%)", "#");
            entry.label = pob_lua_pattern::replace(&hashed, "%-?%d+%.?%d*", "#");
            entry.have_range = true;
        }
    }
    entries.into_iter().map(|(e, _)| e).collect()
}
