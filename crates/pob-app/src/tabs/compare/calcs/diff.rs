//! Whether a calcs row reads the same for both builds (`calcRowMatchesBetweenBuilds`), and
//! the modifier rows and breakdown lines behind a cell (`CompareCalcsHelpers`).

use std::collections::HashMap;

use pob_calc::mod_store::Tabulated;
use pob_calc::model::{ActorRef, Env};
use pob_core::{Mod, ModType, Value};
use pob_lua_pattern::replace;

use crate::format::NumberFormat;
use crate::tabs::calcs::breakdown::{lookup_breakdown, lua_tostring};
use crate::tabs::calcs::format::format_calc_str;
use crate::tabs::calcs::query::{entry_cfg, entry_store};
use crate::tabs::calcs::sections::{Cell, Entry, SubSection};

/// One build's side of the comparison: its CALCS environment and the actor shown.
pub struct Side<'a> {
    pub env: &'a Env,
    pub actor: ActorRef,
}

/// `calcRowMatchesBetweenBuilds`: the same text, the same modifiers (in any order) and the
/// same breakdown lines.
pub fn row_matches(cell: &Cell, primary: &Side, compare: &Side, num: &NumberFormat) -> bool {
    let Some(format) = cell.format else { return false };
    if format_calc_str(format, &primary.actor, Some(cell), num) != format_calc_str(format, &compare.actor, Some(cell), num) {
        return false;
    }
    cell.entries.iter().all(|entry| entry_matches(entry, primary, compare))
}

/// `subSectionExtraMatches`.
pub fn extra_matches(sub: &SubSection, primary: &Side, compare: &Side, num: &NumberFormat) -> bool {
    let Some(extra) = sub.extra else { return true };
    format_calc_str(extra, &primary.actor, None, num) == format_calc_str(extra, &compare.actor, None, num)
}

/// `TabulateMods`: the modifiers an entry queries, in batches of eight stat names.
pub fn tabulate_mods(entry: &Entry, actor: &ActorRef) -> Vec<Tabulated> {
    let Some(store) = entry_store(entry, actor) else { return Vec::new() };
    let cfg = entry_cfg(entry, actor);
    entry.mod_name.names().chunks(8).flat_map(|names| store.tabulate(entry.mod_type, Some(&cfg), names)).collect()
}

/// `GetBreakdownLines`: the text lines of the player's breakdown; empty when there are none.
pub fn breakdown_lines(player: &ActorRef, name: &str) -> Vec<String> {
    let Some(value) = lookup_breakdown(player, name) else { return Vec::new() };
    let Some(table) = value.as_table() else { return Vec::new() };
    table
        .seq
        .iter()
        .filter_map(|line| match line {
            Value::Str(s) => Some(s.clone()),
            _ => None,
        })
        .collect()
}

/// `ModRowKey`: item sources lose their build-specific id so the same item matches.
pub fn mod_row_key(m: &Mod) -> String {
    let source = replace(m.source.as_deref().unwrap_or(""), "^(Item):%d+:", "%1:");
    let ty = if m.ty == ModType::Untyped { "" } else { m.ty.as_str() };
    format!("{source}|{}|{ty}", m.name)
}

/// The keys of both lists occur equally often.
pub fn same_multiset(a: &[String], b: &[String]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut counts: HashMap<&str, i32> = HashMap::new();
    for key in a {
        *counts.entry(key).or_default() += 1;
    }
    for key in b {
        let Some(count) = counts.get_mut(key.as_str()).filter(|c| **c > 0) else { return false };
        *count -= 1;
    }
    true
}

fn entry_matches(entry: &Entry, primary: &Side, compare: &Side) -> bool {
    if !entry.mod_name.names().is_empty() && !same_multiset(&valued_keys(entry, &primary.actor), &valued_keys(entry, &compare.actor)) {
        return false;
    }
    let Some(name) = entry.breakdown else { return true };
    breakdown_lines(&primary.env.player, name) == breakdown_lines(&compare.env.player, name)
}

fn valued_keys(entry: &Entry, actor: &ActorRef) -> Vec<String> {
    tabulate_mods(entry, actor).iter().map(|row| format!("{}|{}", mod_row_key(&row.m), lua_tostring(&row.value))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn multisets_ignore_order_but_count_duplicates() {
        assert!(same_multiset(&keys(&["a", "b", "a"]), &keys(&["b", "a", "a"])));
        assert!(!same_multiset(&keys(&["a", "a", "b"]), &keys(&["a", "b", "b"])));
        assert!(!same_multiset(&keys(&["a"]), &keys(&["a", "a"])));
        assert!(same_multiset(&[], &[]));
    }

    #[test]
    fn item_sources_drop_their_id() {
        let mut m = Mod::new("Life", ModType::Base, 40.0);
        m.source = Some("Item:5:Body Armour".into());
        assert_eq!(mod_row_key(&m), "Item:Body Armour|Life|BASE");
        m.source = Some("Tree:123".into());
        assert_eq!(mod_row_key(&m), "Tree:123|Life|BASE");
        m.source = None;
        m.ty = ModType::Inc;
        assert_eq!(mod_row_key(&m), "|Life|INC");
    }
}
