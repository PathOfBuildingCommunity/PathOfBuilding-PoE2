//! `describeStats` / `describeMod` / `describeScalability` from `Export/statdesc.lua`.

use std::collections::HashMap;

use pob_core::Value as LV;
use pob_lua_pattern as pat;

use super::parse::{Bound, Desc, SpecialValue};
use super::{StatDescriber, StatFile};
use crate::dat::{DatStore, Row, Value};
use crate::lua_util::{fmt, round, sanitise_text};

/// `{ min = .., max = .. }` for one stat, plus the format chosen while describing.
#[derive(Clone, Debug, PartialEq)]
pub struct StatRange {
    pub min: f64,
    pub max: f64,
    pub fmt: String,
}

impl StatRange {
    pub fn new(min: f64, max: f64) -> Self {
        Self { min, max, fmt: "d".into() }
    }
}

/// A stats table keyed by stat id. Entries are updated in place by
/// `describe_stats`, as the Lua version mutates the caller's table.
pub type StatSet = HashMap<String, StatRange>;

pub struct Described {
    pub lines: Vec<String>,
    pub orders: Vec<f64>,
    /// Stat ids with no description (the `missing` table, minus its flag).
    pub missing: Vec<String>,
    /// `out.modTags` from `describeMod`.
    pub mod_tags: String,
}

impl StatDescriber {
    /// `describeStats(stats)` against the current file.
    pub fn describe_stats(&self, stats: &mut StatSet) -> Described {
        describe_with(self.current(), stats)
    }

    /// `describeMod(mod)`.
    pub fn describe_mod(&self, store: &DatStore, m: Row<'_>) -> Described {
        let mut stats = StatSet::new();
        for i in 1..=6 {
            let Some(stat) = m.row(&format!("Stat{i}")) else { continue };
            let v = m.nums(&format!("Stat{i}Value"));
            stats.insert(stat.str("Id"), StatRange::new(v[0], v[1]));
        }
        let mut out = self.describe_stats(&mut stats);
        out.mod_tags = describe_mod_tags(store, m.get("ImplicitTags"));
        out
    }

    /// `describeScalability(fileName)`: per stripped line, whether each value scales and its formats.
    pub fn describe_scalability(&self, store: &DatStore, file_name: &str) -> HashMap<String, Vec<Option<Scalability>>> {
        let file = self.loaded(file_name).expect("stat file not loaded");
        let stats_dat = store.dat("stats");
        let mut out: HashMap<String, Vec<Option<Scalability>>> = HashMap::new();
        let mut keys: Vec<&String> = file.by_stat.keys().collect();
        keys.sort();
        for key in keys {
            let descriptor = &file.descriptors[file.by_stat[key]];
            let Some(stats) = &descriptor.stats else { continue };
            let scalability: Vec<Option<bool>> = stats
                .iter()
                .map(|s| {
                    let row = stats_dat.get_row_str("Id", s).unwrap_or_else(|| panic!("attempt to index a nil value (stat {s})"));
                    match row.get("IsScalable") {
                        Value::Bool(b) => Some(b),
                        _ => None,
                    }
                })
                .collect();
            for wording in &descriptor.lang {
                let mut formats: HashMap<i64, Vec<String>> = HashMap::new();
                for (k, v) in &wording.specials {
                    if let SpecialValue::Num(n) = v {
                        formats.entry(*n as i64).or_default().push(k.clone());
                    }
                }
                let mut in_order = Vec::new();
                let stripped = pat::replace_with(&wording.text, "[%+%-]?(%b{})", |c| {
                    let n = pat::matches(&c.str(0), "%d").map_or(0, |d| d.str(0).parse::<i64>().unwrap()) + 1;
                    in_order.push(Some(Scalability {
                        is_scalable: scalability.get(n as usize - 1).copied().flatten(),
                        formats: formats.get(&n).cloned(),
                    }));
                    Some("#".into())
                });
                let Some(prior) = out.get_mut(&stripped) else {
                    out.insert(stripped, in_order);
                    continue;
                };
                // Prefer the wording with fewer format functions, slot by slot (ipairs stops at a hole).
                for (j, slot) in prior.iter_mut().enumerate() {
                    let Some(p) = slot else { break };
                    let prior_count = p.formats.as_ref().map_or(0, Vec::len);
                    let new_count = formats.get(&(j as i64 + 1)).map_or(0, Vec::len);
                    if prior_count > new_count {
                        *slot = in_order.get(j).cloned().flatten();
                    }
                }
            }
        }
        out
    }
}

#[derive(Clone, Debug)]
pub struct Scalability {
    pub is_scalable: Option<bool>,
    pub formats: Option<Vec<String>>,
}

/// `describeModTags(modTags)`: the tags' ids, quoted and comma separated.
pub fn describe_mod_tags(store: &DatStore, tags: Value<'_>) -> String {
    let Value::List(tags) = tags else { return String::new() };
    let tags_dat = store.dat("Tags");
    let mut out = String::new();
    for tag in tags.iter().take_while(|t| !t.is_nil()) {
        let row = tag.as_row().expect("mod tag is not a row");
        if !out.is_empty() {
            out.push_str(", ");
        }
        out.push('"');
        out.push_str(&tags_dat.cell_text(row.index, 0));
        out.push('"');
    }
    out
}

fn describe_with(file: &StatFile, stats: &mut StatSet) -> Described {
    let mut missing = Vec::new();
    let mut chosen: Vec<usize> = Vec::new();
    for (s, v) in stats.iter() {
        if s == "Type" {
            continue;
        }
        match file.by_stat.get(s) {
            Some(&d) if file.descriptors[d].stats.is_some() => {
                if (v.min != 0.0 || v.max != 0.0) && !chosen.contains(&d) {
                    chosen.push(d);
                }
            }
            _ => missing.push(s.clone()),
        }
    }
    chosen.sort_by(|&a, &b| file.descriptors[a].order.partial_cmp(&file.descriptors[b].order).unwrap());

    let mut lines = Vec::new();
    let mut orders = Vec::new();
    for d in chosen {
        let descriptor = &file.descriptors[d];
        let ids = descriptor.stats.as_ref().unwrap();
        let mut val: Vec<StatRange> = ids
            .iter()
            .map(|s| {
                let mut r = stats.get(s).cloned().unwrap_or(StatRange::new(0.0, 0.0));
                r.fmt = "d".into();
                r
            })
            .collect();
        let mut desc = match_limit(&descriptor.lang, &val);
        if desc.is_none() {
            // Ranges starting or ending at 0 with no wording for 0: retry as if they started at 1 / ended at -1.
            let mut adjusted = val.clone();
            for s in &mut adjusted {
                if s.min == 0.0 && s.max > 0.0 {
                    s.min = 1.0;
                } else if s.min < 0.0 && s.max == 0.0 {
                    s.max = -1.0;
                }
            }
            desc = match_limit(&descriptor.lang, &adjusted);
        }
        if let Some(desc) = desc {
            for (k, v) in &desc.specials {
                apply_special(k, v, &mut val);
            }
            let text = format_text(&desc.text, &val);
            let mut order = descriptor.order;
            for c in pat::gmatch(&format!("{text}\\n"), "([^\\]+)\\n") {
                lines.push(sanitise_text(&c.str(0)));
                orders.push(order);
                order += 0.1;
            }
        }
        for (s, r) in ids.iter().zip(val) {
            if let Some(entry) = stats.get_mut(s) {
                *entry = r;
            }
        }
    }
    Described { lines, orders, missing, mod_tags: String::new() }
}

fn match_limit<'d>(lang: &'d [Desc], val: &[StatRange]) -> Option<&'d Desc> {
    lang.iter().find(|desc| {
        desc.limits.iter().enumerate().all(|(i, (lo, hi))| {
            let v = val.get(i).unwrap_or_else(|| panic!("attempt to index a nil value (limit {i})")).min;
            if *lo == Bound::Not {
                return Some(v) != num(hi);
            }
            let cmp = |b: &Bound| num(b).expect("attempt to compare number with string");
            let out = (*hi != Bound::Any && v > cmp(hi)) || (*lo != Bound::Any && v < cmp(lo));
            !out
        })
    })
}

fn num(b: &Bound) -> Option<f64> {
    match b {
        Bound::Num(n) => Some(*n),
        _ => None,
    }
}

/// Markers `describeStats` skips without reporting them.
const SILENT_SPECIALS: &[&str] = &["reminderstring", "canonical_line", "canonical_stat"];

/// Conversion functions `describeStats` applies; others are reported and skipped.
const KNOWN_SPECIALS: &[&str] = &[
    "negate",
    "invert_chance",
    "negate_and_double",
    "passive_hash",
    "divide_by_two_0dp",
    "divide_by_three",
    "divide_by_four",
    "divide_by_five",
    "divide_by_six",
    "divide_by_ten_0dp",
    "divide_by_ten_1dp",
    "divide_by_ten_1dp_if_required",
    "divide_by_twelve",
    "divide_by_fifteen_0dp",
    "divide_by_twenty",
    "divide_by_twenty_then_double_0dp",
    "divide_by_fifty",
    "divide_by_one_hundred",
    "divide_by_one_hundred_0dp",
    "divide_by_one_hundred_1dp",
    "divide_by_one_hundred_2dp_if_required",
    "divide_by_one_hundred_2dp",
    "divide_by_one_hundred_and_negate",
    "divide_by_one_thousand",
    "divide_by_ten_thousand_1dp",
    "per_minute_to_per_second",
    "per_minute_to_per_second_0dp",
    "per_minute_to_per_second_1dp",
    "per_minute_to_per_second_2dp_if_required",
    "per_minute_to_per_second_2dp",
    "milliseconds_to_seconds",
    "milliseconds_to_seconds_halved",
    "milliseconds_to_seconds_0dp",
    "milliseconds_to_seconds_1dp",
    "milliseconds_to_seconds_2dp",
    "milliseconds_to_seconds_2dp_if_required",
    "deciseconds_to_seconds",
    "30%_of_value",
    "60%_of_value",
    "mod_value_to_item_class",
    "one_hundred_divide_by_value",
    "multiplicative_damage_modifier",
    "multiplicative_permyriad_damage_modifier",
    "times_one_point_five",
    "double",
    "multiply_by_four",
    "multiply_by_four_and_negate",
    "multiply_by_ten",
    "times_twenty",
    "multiply_by_one_hundred",
    "plus_two_hundred",
];

fn apply_special(k: &str, v: &SpecialValue, val: &mut [StatRange]) {
    if !KNOWN_SPECIALS.contains(&k) {
        if !SILENT_SPECIALS.contains(&k) {
            // The original passes `k` as a second argument to a one-argument `print`.
            eprintln!("Unknown description function: %s");
        }
        return;
    }
    let idx = match v {
        SpecialValue::Num(n) => *n as usize,
        _ => panic!("attempt to index field '?' (a nil value) for {k}"),
    };
    let Some(r) = val.get_mut(idx.wrapping_sub(1)) else {
        panic!("attempt to index field '?' (a nil value) for {k} {idx}");
    };
    let (min, max) = (r.min, r.max);
    let g = |r: &mut StatRange| r.fmt = "g".into();
    match k {
        "negate" => (r.min, r.max) = (-max, -min),
        "invert_chance" => (r.min, r.max) = (100.0 - max, 100.0 - min),
        "negate_and_double" => (r.min, r.max) = (-2.0 * max, -2.0 * min),
        "passive_hash" => {
            if min < 0.0 {
                (r.min, r.max) = (min + 65536.0, max + 65536.0);
            }
        }
        "divide_by_two_0dp" => (r.min, r.max) = (round(min / 2.0, None), round(max / 2.0, None)),
        // The original divides the already divided minimum for the maximum.
        "divide_by_three" => {
            r.min = min / 3.0;
            r.max = r.min / 3.0;
            g(r);
        }
        "divide_by_four" => {
            r.min = min / 4.0;
            r.max = r.min / 4.0;
            g(r);
        }
        "divide_by_five" => scale(r, 5.0, None),
        "divide_by_six" => scale(r, 6.0, None),
        "divide_by_ten_0dp" => (r.min, r.max) = (round(min / 10.0, None), round(max / 10.0, None)),
        "divide_by_ten_1dp" | "divide_by_ten_1dp_if_required" => scale(r, 10.0, Some(1)),
        "divide_by_twelve" => scale(r, 12.0, None),
        "divide_by_fifteen_0dp" => (r.min, r.max) = (round(min / 15.0, None), round(max / 15.0, None)),
        "divide_by_twenty" => scale(r, 20.0, None),
        "divide_by_twenty_then_double_0dp" => (r.min, r.max) = (round(min / 20.0, None) * 2.0, round(max / 20.0, None) * 2.0),
        "divide_by_fifty" => scale(r, 50.0, None),
        "divide_by_one_hundred" => scale(r, 100.0, None),
        "divide_by_one_hundred_0dp" => {
            (r.min, r.max) = (round(min / 100.0, None), round(max / 100.0, None));
            g(r);
        }
        "divide_by_one_hundred_1dp" => scale(r, 100.0, Some(1)),
        "divide_by_one_hundred_2dp_if_required" | "divide_by_one_hundred_2dp" => scale(r, 100.0, Some(2)),
        "divide_by_one_hundred_and_negate" => {
            (r.min, r.max) = (-min / 100.0, -max / 100.0);
            g(r);
        }
        "divide_by_one_thousand" => scale(r, 1000.0, None),
        "divide_by_ten_thousand_1dp" => scale(r, 10000.0, Some(1)),
        "per_minute_to_per_second" => scale(r, 60.0, None),
        "per_minute_to_per_second_0dp" => (r.min, r.max) = (round(min / 60.0, None), round(max / 60.0, None)),
        "per_minute_to_per_second_1dp" => scale(r, 60.0, Some(1)),
        "per_minute_to_per_second_2dp_if_required" | "per_minute_to_per_second_2dp" => scale(r, 60.0, Some(2)),
        "milliseconds_to_seconds" => scale(r, 1000.0, None),
        "milliseconds_to_seconds_halved" => {
            (r.min, r.max) = (min / 1000.0 / 2.0, max / 1000.0 / 2.0);
            g(r);
        }
        "milliseconds_to_seconds_0dp" => (r.min, r.max) = (round(min / 1000.0, None), round(max / 1000.0, None)),
        "milliseconds_to_seconds_1dp" => scale(r, 1000.0, Some(1)),
        "milliseconds_to_seconds_2dp" | "milliseconds_to_seconds_2dp_if_required" => scale(r, 1000.0, Some(2)),
        "deciseconds_to_seconds" => {
            (r.min, r.max) = (min / 10.0, max / 10.0);
            r.fmt = ".2f".into();
        }
        "30%_of_value" => (r.min, r.max) = (min * 0.3, max * 0.3),
        "60%_of_value" => (r.min, r.max) = (min * 0.6, max * 0.6),
        "mod_value_to_item_class" => panic!("attempt to index global 'ItemClasses' (a nil value)"),
        "one_hundred_divide_by_value" => {
            (r.min, r.max) = (round(100.0 / min, Some(2)), round(100.0 / max, Some(2)));
            g(r);
        }
        "multiplicative_damage_modifier" => (r.min, r.max) = (100.0 + min, 100.0 + max),
        "multiplicative_permyriad_damage_modifier" => {
            (r.min, r.max) = (100.0 + min / 100.0, 100.0 + max / 100.0);
            g(r);
        }
        "times_one_point_five" => (r.min, r.max) = (min * 1.5, max * 1.5),
        "double" => (r.min, r.max) = (min * 2.0, max * 2.0),
        "multiply_by_four" => (r.min, r.max) = (min * 4.0, max * 4.0),
        "multiply_by_four_and_negate" => (r.min, r.max) = (-min * 4.0, -max * 4.0),
        "multiply_by_ten" => (r.min, r.max) = (min * 10.0, max * 10.0),
        "times_twenty" => (r.min, r.max) = (min * 20.0, max * 20.0),
        "multiply_by_one_hundred" => (r.min, r.max) = (min * 100.0, max * 100.0),
        "plus_two_hundred" => (r.min, r.max) = (min + 200.0, max + 200.0),
        _ => {}
    }
}

/// `min / div` (rounded to `dec` places when given), switching to `%g`.
fn scale(r: &mut StatRange, div: f64, dec: Option<i32>) {
    match dec {
        Some(d) => (r.min, r.max) = (round(r.min / div, Some(d)), round(r.max / div, Some(d))),
        None => (r.min, r.max) = (r.min / div, r.max / div),
    }
    r.fmt = "g".into();
}

fn format_text(text: &str, val: &[StatRange]) -> String {
    let range = |v: &StatRange, sign: &str| {
        if v.min == v.max {
            fmt(&format!("%{sign}{}", v.fmt), &[LV::Num(v.min)])
        } else {
            fmt(&format!("(%{sign}{0}-%{sign}{0})", v.fmt), &[LV::Num(v.min), LV::Num(v.max)])
        }
    };
    let get = |n: &str| val.get(n.parse::<usize>().unwrap()).unwrap_or_else(|| panic!("attempt to index local 'v' (a nil value)"));
    let s = pat::replace_with(text, "{(%d)}", |c| Some(range(get(&c.str(0)), "")));
    let s = pat::replace_with(&s, "{}", |_| Some(range(&val[0], "")));
    let s = pat::replace_with(&s, "{(%d?):([%+%-]?)d?}", |c| {
        let n = if c.str(0).is_empty() { "0".to_string() } else { c.str(0).into_owned() };
        let sign = c.str(1);
        let v = get(&n);
        if v.min == v.max {
            return Some(fmt(&format!("%{sign}{}", v.fmt), &[LV::Num(v.min)]));
        }
        if sign == "+" || sign == "-" {
            return Some(if v.max < 0.0 {
                fmt(&format!("-(%{0}-%{0})", v.fmt), &[LV::Num(-v.min), LV::Num(-v.max)])
            } else {
                fmt(&format!("+(%{0}-%{0})", v.fmt), &[LV::Num(v.min), LV::Num(v.max)])
            });
        }
        Some(range(v, &sign))
    });
    pat::replace(&s, "%%%%", "%%")
}
