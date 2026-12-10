//! The side bar stat breakdowns (`buildMode:BuildBreakdownIndex` and
//! `buildMode:GetSidebarBreakdown`): a stat line shows the Calcs cell that first lists its
//! breakdown, plus the modifier rows of that cell's subsection for the line's modifier names.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use pob_calc::model::Env;
use pob_core::Value;

use super::{PopupSection, PopupSource, entry_sections};
use crate::stats::{LineBreakdown, StatActor};
use crate::tabs::calcs::sections::{Cell, Cond, Entry, ModName, Row, SECTIONS};

/// One popup entry and the breakdown key it shows.
#[derive(Clone, Debug)]
pub struct DisplayEntry {
    pub entry: Entry,
    pub breakdown: Option<String>,
}

impl DisplayEntry {
    fn new(entry: Entry, breakdown: Option<&str>) -> Self {
        Self { entry, breakdown: breakdown.map(String::from) }
    }
}

struct Index {
    /// Breakdown key -> the first cell listing it and the index of its subsection.
    cells: HashMap<&'static str, (&'static Cell, usize)>,
    /// Per subsection: modifier name -> the entries querying it, with their row's conditions
    /// and label.
    mod_entries: Vec<HashMap<&'static str, Vec<Entry>>>,
}

/// The popup sections of a stat line over the MAIN calculation; empty when nothing applies.
pub fn sidebar_sections(line: &LineBreakdown, env: &Env) -> Vec<PopupSection> {
    let actor = match line.actor {
        StatActor::Player => env.player.clone(),
        StatActor::Minion => match env.minion() {
            Some(minion) => minion,
            None => return Vec::new(),
        },
    };
    let src = PopupSource { env, actor };
    let entries = sidebar_entries(line, &src);
    entry_sections(entries.iter().map(|d| (&d.entry, d.breakdown.as_deref())), &src)
}

/// `GetSidebarBreakdown`.
pub fn sidebar_entries(line: &LineBreakdown, src: &PopupSource) -> Vec<DisplayEntry> {
    let key = line.key.as_deref();
    let source = key.map(|k| breakdown_source(src, k).unwrap_or_else(|| k.to_string()));
    let index = index();
    let Some((cell, sub)) = source.as_deref().and_then(|s| index.cells.get(s)) else {
        let mut out = vec![DisplayEntry::new(Entry::NONE, key)];
        if let Some(names) = line.mod_names {
            out.push(DisplayEntry::new(Entry { mod_name: ModName::List(names), ..Entry::NONE }, None));
        }
        return out;
    };
    let mut out: Vec<DisplayEntry> =
        cell.entries.iter().map(|e| DisplayEntry::new(*e, if e.breakdown == source.as_deref() { key } else { e.breakdown })).collect();
    for name in line.mod_names.unwrap_or_default() {
        let Some(entries) = index.mod_entries[*sub].get(name) else { continue };
        out.extend(entries.iter().map(|e| DisplayEntry::new(*e, e.breakdown)));
    }
    drop_repeated_sections(&mut out, line.ignored_sections);
    if out.is_empty() {
        return vec![DisplayEntry::new(Entry::NONE, key)];
    }
    out
}

/// `breakdown[key].breakdownSource`: the hand breakdown a combined stat shows.
fn breakdown_source(src: &PopupSource, key: &str) -> Option<String> {
    let breakdown = src.actor.breakdown()?;
    let breakdown = breakdown.borrow();
    breakdown.get(key)?.as_table()?.get("breakdownSource").and_then(Value::as_str).map(String::from)
}

/// Drops sections the line ignores and earlier sections with a label seen later.
fn drop_repeated_sections(entries: &mut Vec<DisplayEntry>, ignored: &[&str]) {
    let mut visited = HashSet::new();
    for i in (0..entries.len()).rev() {
        let Some(label) = entries[i].entry.label else { continue };
        let repeated = !visited.insert(label);
        if repeated || ignored.contains(&label) {
            entries.remove(i);
        }
    }
}

/// `BuildBreakdownIndex`, built once from the static section data.
fn index() -> &'static Index {
    static INDEX: OnceLock<Index> = OnceLock::new();
    INDEX.get_or_init(build_index)
}

fn build_index() -> Index {
    let mut index = Index { cells: HashMap::new(), mod_entries: Vec::new() };
    for sub in SECTIONS.iter().flat_map(|s| s.subs) {
        let sub_index = index.mod_entries.len();
        let mut by_name: HashMap<&'static str, Vec<Entry>> = HashMap::new();
        for row in sub.rows {
            for cell in row.cells {
                for entry in cell.entries {
                    if let Some(key) = entry.breakdown.filter(|_| !entry.skip_sidebar_index) {
                        index.cells.entry(key).or_insert((cell, sub_index));
                    }
                    for name in entry.mod_name.names() {
                        by_name.entry(name).or_default().push(inherit_row(entry, row));
                    }
                }
            }
        }
        index.mod_entries.push(by_name);
    }
    index
}

/// The entry over a copy of its row: the row's conditions and label where the entry has none.
fn inherit_row(entry: &Entry, row: &Row) -> Entry {
    let (e, r) = (&entry.cond, &row.cond);
    let list = |own: &'static [&'static str], inherited: &'static [&'static str]| if own.is_empty() { inherited } else { own };
    let cond = Cond {
        flag: e.flag.or(r.flag),
        not_flag: e.not_flag.or(r.not_flag),
        player_flag: e.player_flag.or(r.player_flag),
        skill_data: e.skill_data.or(r.skill_data),
        not_skill_data: e.not_skill_data.or(r.not_skill_data),
        flag_list: list(e.flag_list, r.flag_list),
        not_flag_list: list(e.not_flag_list, r.not_flag_list),
        have_output: e.have_output.or(r.have_output),
    };
    Entry { cond, label: entry.label.or(row.label), ..*entry }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod spec_tests;
