//! The hover tooltips of the Calcs view (`CompareCalcsHelpers.DrawCalcsTooltip` and
//! `DrawSkillBreakdownPanel`): both builds' breakdowns, and their modifiers split into
//! common, primary-only and compare-only.

use std::cmp::Ordering;
use std::collections::HashMap;

use eframe::egui::{self, Align2, Color32, Context, Id, Order, Rect, Ui, vec2};
use pob_calc::mod_store::Tabulated;
use pob_calc::model::Env;
use pob_core::lua_fmt::num_to_string;
use pob_core::{Mod, ModType, Value};

use super::diff::{breakdown_lines, mod_row_key, tabulate_mods};
use crate::format::{ColorCode, colored_job};
use crate::tabs::calcs::breakdown::lookup_breakdown;
use crate::tabs::calcs::breakdown::mods::{format_mod_name, format_mod_value, source_name, source_type};
use crate::tabs::calcs::breakdown::PopupSource;
use crate::tabs::calcs::sections::{Cell, Entry, ModName};
use crate::tabs::calcs::view::font;

#[derive(Clone, Debug, PartialEq)]
pub enum TipLine {
    /// Text size and the text with colour escapes.
    Text(f32, String),
    /// Spacing around a rule.
    Separator(f32),
}

/// A build as the tooltip names it.
pub struct TipBuild<'a> {
    pub env: &'a Env,
    pub label: &'a str,
}

/// `DrawCalcsTooltip`'s content for the row `label`, built from both builds' players.
pub fn tooltip_lines(cell: &Cell, label: &str, primary: &TipBuild, compare: &TipBuild) -> Vec<TipLine> {
    let mut lines = vec![TipLine::Text(16.0, format!("^7{label}")), TipLine::Separator(10.0)];
    for entry in cell.entries {
        if let Some(name) = entry.breakdown {
            breakdown_block(name, primary, compare, &mut lines);
        }
        if !entry.mod_name.names().is_empty() {
            mod_block(entry, primary, compare, &mut lines);
        }
    }
    lines
}

/// Draws `lines` in a tooltip frame beside `anchor`; returns the frame's rectangle. Only a
/// pinned tooltip takes the pointer, so it can be scrolled.
pub fn show_tip(ctx: &Context, id: Id, anchor: Rect, pinned: bool, lines: &[TipLine]) -> Rect {
    show_beside(ctx, id, anchor, pinned, |ui| {
        egui::ScrollArea::vertical().max_height(ctx.content_rect().height() - 40.0).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            for line in lines {
                match line {
                    TipLine::Text(size, text) => {
                        ui.label(colored_job(text, font(*size), Color32::WHITE));
                    }
                    TipLine::Separator(space) => {
                        ui.add_space(space / 2.0);
                        ui.separator();
                        ui.add_space(space / 2.0);
                    }
                }
            }
        });
    })
}

/// `DrawSkillBreakdownPanel`: the modifiers of one build's `SkillBuffs` or `SkillDebuffs`
/// breakdown, beside `anchor`. Nothing is shown when the breakdown lists no modifiers.
pub fn show_skill_breakdown(ctx: &Context, id: Id, anchor: Rect, env: &Env, key: &str) {
    let rows = skill_breakdown_rows(env, key);
    if rows.is_empty() {
        return;
    }
    show_beside(ctx, id, anchor, false, |ui| {
        egui::Grid::new(id.with("grid")).striped(true).spacing(vec2(8.0, 1.0)).show(ui, |ui| {
            for header in ["Value", "Stat", "Source", "Source Name"] {
                ui.label(egui::RichText::new(header).strong());
            }
            ui.end_row();
            for row in &rows {
                for text in row {
                    ui.label(colored_job(&format!("^7{text}"), font(12.0), Color32::WHITE));
                }
                ui.end_row();
            }
        });
    });
}

/// `FormatModRow`'s value: the modifier as text, or the rounded number when the entry
/// queries a single modifier type.
pub fn mod_row_value(value: &Value, mod_ty: ModType, entry_ty: Option<ModType>) -> String {
    match entry_ty {
        None => format_mod_value(value, mod_ty),
        Some(_) => num_to_string(pob_core::common::format_round(value.num_or(0.0), 2)),
    }
}

/// Pairs rows by key: each primary row with the last compare row of its key, then the rows
/// only one build has. Returns the pairs and the unmatched indices of each list.
pub fn classify(primary: &[String], compare: &[String]) -> (Vec<(usize, usize)>, Vec<usize>, Vec<usize>) {
    let by_key: HashMap<&str, usize> = compare.iter().enumerate().map(|(i, k)| (k.as_str(), i)).collect();
    let mut common = Vec::new();
    let mut primary_only = Vec::new();
    for (i, key) in primary.iter().enumerate() {
        match by_key.get(key.as_str()) {
            Some(&j) => common.push((i, j)),
            None => primary_only.push(i),
        }
    }
    let compare_only = (0..compare.len()).filter(|&j| !primary.contains(&compare[j])).collect();
    (common, primary_only, compare_only)
}

fn breakdown_block(name: &str, primary: &TipBuild, compare: &TipBuild, lines: &mut Vec<TipLine>) {
    let primary_lines = breakdown_lines(&primary.env.player, name);
    let compare_lines = breakdown_lines(&compare.env.player, name);
    for (build, colour, build_lines) in [(primary, ColorCode::Positive, &primary_lines), (compare, ColorCode::Warning, &compare_lines)] {
        if build_lines.is_empty() {
            continue;
        }
        lines.push(TipLine::Text(14.0, format!("{}{}:", colour.escape(), build.label)));
        lines.extend(build_lines.iter().map(|line| TipLine::Text(14.0, format!("^7  {line}"))));
    }
    if !primary_lines.is_empty() || !compare_lines.is_empty() {
        lines.push(TipLine::Separator(10.0));
    }
}

fn mod_block(entry: &Entry, primary: &TipBuild, compare: &TipBuild, lines: &mut Vec<TipLine>) {
    let primary_rows = tabulate_mods(entry, &primary.env.player);
    let compare_rows = tabulate_mods(entry, &compare.env.player);
    if primary_rows.is_empty() && compare_rows.is_empty() {
        return;
    }
    let keys = |rows: &[Tabulated]| rows.iter().map(|r| mod_row_key(&r.m)).collect::<Vec<_>>();
    let (mut common, mut primary_only, mut compare_only) = classify(&keys(&primary_rows), &keys(&compare_rows));
    common.sort_by(|a, b| value_desc(&primary_rows[a.0].value, &primary_rows[b.0].value));
    primary_only.sort_by(|a, b| value_desc(&primary_rows[*a].value, &primary_rows[*b].value));
    compare_only.sort_by(|a, b| value_desc(&compare_rows[*a].value, &compare_rows[*b].value));
    lines.push(TipLine::Text(14.0, format!("^7{}:", entry.label.unwrap_or("Player modifiers"))));
    if !common.is_empty() {
        lines.push(TipLine::Text(12.0, "^x808080  Common:".into()));
        for (p, c) in common {
            let row = ModRowText::new(&primary_rows[p], entry, primary.env);
            let compare_value = ModRowText::new(&compare_rows[c], entry, compare.env).value;
            let value = if row.value == compare_value {
                format!("^7{:<10}", row.value)
            } else {
                format!("{}{:<5}^7/{}{compare_value:<5}", ColorCode::Positive.escape(), row.value, ColorCode::Warning.escape())
            };
            lines.push(TipLine::Text(12.0, row.line(&value)));
        }
    }
    for (build, colour, rows, only) in [(primary, ColorCode::Positive, &primary_rows, primary_only), (compare, ColorCode::Warning, &compare_rows, compare_only)] {
        if only.is_empty() {
            continue;
        }
        lines.push(TipLine::Text(12.0, format!("{}  {} only:", colour.escape(), build.label)));
        for i in only {
            let row = ModRowText::new(&rows[i], entry, build.env);
            lines.push(TipLine::Text(12.0, row.line(&format!("^7{:<10}", row.value))));
        }
    }
    lines.push(TipLine::Separator(6.0));
}

/// `FormatModRow`.
struct ModRowText {
    value: String,
    source_type: String,
    source_name: String,
    mod_name: String,
}

impl ModRowText {
    fn new(row: &Tabulated, entry: &Entry, env: &Env) -> Self {
        let m: &Mod = &row.m;
        let source_type = if m.source.is_some() { source_type(m) } else { "?".to_string() };
        let src = PopupSource { env, actor: env.player.clone() };
        let source_name = source_name(m, &source_type, &src).unwrap_or_default();
        let mod_name = if matches!(entry.mod_name, ModName::List(_)) { format!("  {}", format_mod_name(&m.name)) } else { String::new() };
        Self { value: mod_row_value(&row.value, m.ty, entry.mod_type), source_type, source_name, mod_name }
    }

    fn line(&self, value: &str) -> String {
        format!("    {value} ^7{:<6} ^7{}{}", self.source_type, self.source_name, self.mod_name)
    }
}

/// The value, stat, source and source name of each modifier in the breakdown's `modList`.
fn skill_breakdown_rows(env: &Env, key: &str) -> Vec<[String; 4]> {
    let Some(breakdown) = lookup_breakdown(&env.player, key) else { return Vec::new() };
    let Some(list) = breakdown.as_table().and_then(|t| t.get("modList")).and_then(Value::as_table) else { return Vec::new() };
    let mut rows: Vec<(Mod, Value)> = list
        .seq
        .iter()
        .filter_map(|v| {
            let t = v.as_table()?;
            Some((t.get("mod")?.as_mod()?.clone(), t.get("value").cloned().unwrap_or_default()))
        })
        .collect();
    rows.sort_by(|a, b| b.0.name.cmp(&a.0.name).then_with(|| value_desc(&a.1, &b.1)));
    let src = PopupSource { env, actor: env.player.clone() };
    rows.iter()
        .map(|(m, value)| {
            let source = if m.source.is_some() { source_type(m) } else { "?".to_string() };
            let name = source_name(m, &source, &src).unwrap_or_default();
            [format_mod_value(value, m.ty), format_mod_name(&m.name), source, name]
        })
        .collect()
}

/// A tooltip frame to the right of `anchor`, or to its left when the anchor is in the
/// right half of the screen.
fn show_beside(ctx: &Context, id: Id, anchor: Rect, interactable: bool, content: impl FnOnce(&mut Ui)) -> Rect {
    let right_half = anchor.center().x > ctx.content_rect().center().x;
    let (pivot, pos) = if right_half { (Align2::RIGHT_TOP, anchor.left_top() - vec2(5.0, 0.0)) } else { (Align2::LEFT_TOP, anchor.right_top() + vec2(5.0, 0.0)) };
    egui::Area::new(id)
        .order(Order::Tooltip)
        .pivot(pivot)
        .fixed_pos(pos)
        .constrain(true)
        .interactable(interactable)
        .show(ctx, |ui| egui::Frame::popup(ui.style()).show(ui, content).response.rect)
        .inner
}

/// Numbers in descending order; anything else keeps its place.
fn value_desc(a: &Value, b: &Value) -> Ordering {
    match (a, b) {
        (Value::Num(x), Value::Num(y)) => y.partial_cmp(x).unwrap_or(Ordering::Equal),
        _ => Ordering::Equal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn rows_split_into_common_and_unique() {
        let (common, primary_only, compare_only) = classify(&keys(&["a", "b", "c"]), &keys(&["c", "d", "a"]));
        assert_eq!(common, vec![(0, 2), (2, 0)]);
        assert_eq!(primary_only, vec![1]);
        assert_eq!(compare_only, vec![1]);
    }

    #[test]
    fn duplicate_keys_pair_with_the_last_compare_row() {
        let (common, primary_only, compare_only) = classify(&keys(&["a", "a"]), &keys(&["a", "a"]));
        assert_eq!(common, vec![(0, 1), (1, 1)]);
        assert!(primary_only.is_empty() && compare_only.is_empty());
    }

    #[test]
    fn mod_values_follow_the_entry_type() {
        assert_eq!(mod_row_value(&Value::Num(12.0), ModType::Base, None), "+12 base");
        assert_eq!(mod_row_value(&Value::Num(-15.0), ModType::Inc, None), "15% reduced");
        assert_eq!(mod_row_value(&Value::Num(20.0), ModType::More, None), "20% more");
        assert_eq!(mod_row_value(&Value::Bool(true), ModType::Flag, None), "True");
        assert_eq!(mod_row_value(&Value::Num(12.3456), ModType::Inc, Some(ModType::Inc)), "12.35");
    }

    #[test]
    fn numbers_sort_descending() {
        let mut values = vec![Value::Num(1.0), Value::Num(3.0), Value::Num(2.0)];
        values.sort_by(value_desc);
        assert_eq!(values, vec![Value::Num(3.0), Value::Num(2.0), Value::Num(1.0)]);
    }
}
