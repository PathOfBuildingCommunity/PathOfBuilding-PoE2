//! What a side bar stat line opens on hover and click: `buildMode:GetStatBreakdownKey` and the
//! `breakdown` / `modNames` / `ignoredSections` / `actorName` fields of a `statBox.list` line.

use std::collections::BTreeMap;

use pob_calc::breakdown::Breakdown;
use pob_core::{Table, Value};

use super::table::DisplayStat;

/// Which actor of the MAIN calculation a line describes (`actorName`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatActor {
    Player,
    Minion,
}

/// The breakdown fields of a stat line.
#[derive(Clone, Debug, PartialEq)]
pub struct LineBreakdown {
    /// The breakdown key; without one, hovering shows only the modifier names and clicking
    /// pins nothing.
    pub key: Option<String>,
    pub mod_names: Option<&'static [&'static str]>,
    pub ignored_sections: &'static [&'static str],
    pub actor: StatActor,
    /// The label's colour escape, which the popup border takes (`breakdownColour`).
    pub colour: &'static str,
}

/// Every key of `actor.breakdown`, with `ns.key` for the tables one level down, mapped to
/// whether the entry has anything to show.
pub type BreakdownKeys = BTreeMap<String, bool>;

/// `GetStatBreakdownKey`; `None` when the actor has no breakdown.
pub fn stat_breakdown_key(stat: &DisplayStat, name: &str, keys: Option<&BreakdownKeys>) -> Option<String> {
    let keys = keys?;
    let key = match (stat.breakdown, stat.child_stat) {
        (Some(key), _) => key.to_string(),
        (None, Some(child)) => Some(format!("{name}.{child}")).filter(|k| keys.contains_key(k))?,
        (None, None) => Some(name.to_string()).filter(|k| keys.contains_key(k))?,
    };
    if stat.mod_names.is_some() {
        return Some(key);
    }
    keys.get(&key).copied().unwrap_or(false).then_some(key)
}

/// [`BreakdownKeys`] of a calculated breakdown; nested breakdowns (`MainHand`) have nothing to
/// show themselves.
pub fn breakdown_keys(breakdown: &Breakdown) -> BreakdownKeys {
    let mut keys = BreakdownKeys::new();
    for (key, value) in breakdown.entries() {
        let Some(table) = value.as_table() else { continue };
        keys.insert(key.clone(), has_content(table));
        insert_nested(&mut keys, key, table.map.iter());
    }
    for (key, child) in breakdown.children() {
        keys.insert(key.clone(), false);
        insert_nested(&mut keys, key, child.borrow().entries());
    }
    keys
}

fn insert_nested<'a>(keys: &mut BreakdownKeys, key: &str, entries: impl Iterator<Item = (&'a String, &'a Value)>) {
    for (inner, value) in entries {
        if let Some(table) = value.as_table() {
            keys.insert(format!("{key}.{inner}"), has_content(table));
        }
    }
}

/// The non-empty test of `GetStatBreakdownKey`: lines, a radius, or rows in one of the tables.
pub fn has_content(table: &Table) -> bool {
    let non_empty = |key: &str| table.get(key).and_then(Value::as_table).is_some_and(|t| !t.seq.is_empty());
    !table.seq.is_empty()
        || table.get("radius").is_some_and(Value::truthy)
        || ["rowList", "reservations", "damageTypes", "slots", "modList"].into_iter().any(non_empty)
}
