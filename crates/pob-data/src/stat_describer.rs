//! Stat descriptions (`Modules/StatDescriber.lua`): turns stat id/value pairs into the
//! game's display lines using the dumped `Data/StatDescriptions` scopes.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::rc::Rc;

use anyhow::{Context, Result};
use pob_core::common::{floor_to, round, round_to};
use pob_core::lua_format::lua_format;
use pob_core::{Table, Value};
use pob_lua_pattern::{Captures, replace_with};

/// A stat value or roll range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StatRange {
    pub min: f64,
    pub max: f64,
}

impl StatRange {
    pub fn fixed(v: f64) -> Self {
        Self { min: v, max: v }
    }
}

struct ScopeData {
    index: HashMap<String, usize>,
    descriptors: Vec<Value>,
}

struct Scope {
    /// This scope's data followed by its ancestors'.
    chain: Vec<Rc<ScopeData>>,
}

thread_local! {
    static SCOPES: RefCell<HashMap<String, Rc<Scope>>> = RefCell::new(HashMap::new());
}

struct Described<'a> {
    depth: usize,
    order: usize,
    descriptor: &'a Value,
}

struct Val {
    min: Value,
    max: Value,
    fmt: String,
}

/// `describeStats(stats, scopeName, quality)`: the description lines, and for each
/// line the last stat that contributed to it.
pub fn describe_stats(stats: &BTreeMap<String, StatRange>, scope_name: &str, quality: bool) -> Result<(Vec<String>, HashMap<String, String>)> {
    let root = get_scope(&crate::GameData::default_dir(), scope_name)?;
    let mut chosen: BTreeMap<String, Described> = BTreeMap::new();
    for (stat, v) in stats {
        if v.min == 0.0 && v.max == 0.0 {
            continue;
        }
        for (depth, scope) in root.chain.iter().enumerate() {
            let Some(&order) = scope.index.get(stat) else { continue };
            let descriptor = &scope.descriptors[order - 1];
            if !descriptor.idx(1).is_nil() {
                let first = descriptor.get("stats").idx(1).as_str().unwrap_or_default().to_string();
                chosen.insert(first, Described { depth: depth + 1, order, descriptor });
            }
            break;
        }
    }
    let mut ordered: Vec<&Described> = chosen.values().collect();
    ordered.sort_by(|a, b| b.depth.cmp(&a.depth).then(a.order.cmp(&b.order)));

    let mut out = Vec::new();
    let mut line_map = HashMap::new();
    for d in ordered {
        let mut vals = Vec::new();
        let mut last_stat = None;
        for s in d.descriptor.get("stats").as_table().map(|t| t.seq.as_slice()).unwrap_or_default() {
            let s = s.as_str().unwrap_or_default();
            let range = match stats.get(s) {
                Some(r) => {
                    last_stat = Some(s.to_string());
                    *r
                }
                None => StatRange::fixed(0.0),
            };
            vals.push(Val { min: Value::Num(range.min), max: Value::Num(range.max), fmt: "d".into() });
        }
        let Some(desc) = match_limit(d.descriptor.idx(1), &vals, quality) else { continue };
        for spec in desc.as_table().map(|t| t.seq.as_slice()).unwrap_or_default() {
            apply_special(&mut vals, spec);
        }
        let text = render(desc.get("text").as_str().unwrap_or_default(), &vals)?;
        let with_terminator = format!("{text}\\n");
        for caps in pob_lua_pattern::gmatch(&with_terminator, "([^\\]+)\\n") {
            let line = caps.str(0).into_owned();
            out.push(line.clone());
            if let Some(s) = &last_stat {
                line_map.insert(line, s.clone());
            }
        }
    }
    Ok((out, line_map))
}

fn get_scope(dir: &Path, name: &str) -> Result<Rc<Scope>> {
    if let Some(s) = SCOPES.with(|c| c.borrow().get(name).cloned()) {
        return Ok(s);
    }
    let normalized = name.strip_prefix("specific_skill_stat_descriptions/").unwrap_or(name);
    let specific = dir.join("stat_descriptions/specific").join(format!("{normalized}.json"));
    let path = if specific.exists() { specific } else { dir.join("stat_descriptions").join(format!("{normalized}.json")) };
    let bytes = std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    let mut table: Table = serde_json::from_slice(&bytes).with_context(|| format!("parsing {}", path.display()))?;
    let parent = match table.map.remove("parent") {
        Some(Value::Str(p)) => Some(get_scope(dir, &p)?),
        _ => None,
    };
    let index = table.map.iter().filter_map(|(k, v)| v.as_num().map(|n| (k.clone(), n as usize))).collect();
    let data = Rc::new(ScopeData { index, descriptors: std::mem::take(&mut table.seq) });
    let mut chain = vec![data];
    if let Some(parent) = parent {
        chain.extend(parent.chain.iter().cloned());
    }
    let scope = Rc::new(Scope { chain });
    SCOPES.with(|c| c.borrow_mut().insert(name.to_string(), scope.clone()));
    Ok(scope)
}

fn match_limit<'a>(lang: &'a Value, vals: &[Val], quality: bool) -> Option<&'a Value> {
    let descs = lang.as_table()?;
    descs.seq.iter().find(|desc| {
        if !quality && desc.get("gem_quality").truthy() {
            return false;
        }
        let limits = desc.get("limit").as_table().map(|t| t.seq.as_slice()).unwrap_or_default();
        limits.iter().enumerate().all(|(i, limit)| {
            let min = vals.get(i).and_then(|v| v.min.as_num()).unwrap_or(0.0);
            let (lo, hi) = (limit.idx(1), limit.idx(2));
            if lo.as_str() == Some("!") {
                return hi.as_num() != Some(min);
            }
            let above = hi.as_str() != Some("#") && hi.as_num().is_some_and(|h| min > h);
            let below = lo.as_str() != Some("#") && lo.as_num().is_some_and(|l| min < l);
            !(above || below)
        })
    })
}

fn apply_special(vals: &mut [Val], spec: &Value) {
    let (Some(k), Some(idx)) = (spec.get("k").as_str(), spec.get("v").as_num()) else { return };
    let Some(v) = vals.get_mut(idx as usize - 1) else { return };
    let (min, max) = (v.min.num_or(0.0), v.max.num_or(0.0));
    let set = |v: &mut Val, lo: f64, hi: f64, fmt: Option<&str>| {
        v.min = Value::Num(lo);
        v.max = Value::Num(hi);
        if let Some(f) = fmt {
            v.fmt = f.to_string();
        }
    };
    let div = |d: f64| (min / d, max / d);
    let g = Some("g");
    match k {
        "negate" => set(v, -max, -min, None),
        "invert_chance" => set(v, 100.0 - max, 100.0 - min, None),
        "negate_and_double" => set(v, -2.0 * max, -2.0 * min, None),
        "divide_by_two_0dp" => set(v, round(min / 2.0), round(max / 2.0), None),
        "divide_by_three" => set(v, div(3.0).0, div(3.0).1, g),
        "divide_by_four" => set(v, div(4.0).0, div(4.0).1, g),
        "divide_by_five" => set(v, div(5.0).0, div(5.0).1, g),
        "divide_by_six" => set(v, div(6.0).0, div(6.0).1, g),
        "divide_by_ten_0dp" => set(v, round(min / 10.0), round(max / 10.0), None),
        "divide_by_ten_1dp" | "divide_by_ten_1dp_if_required" => set(v, round_to(min / 10.0, 1), round_to(max / 10.0, 1), g),
        "divide_by_twelve" => set(v, div(12.0).0, div(12.0).1, g),
        "divide_by_fifteen_0dp" => set(v, round(min / 15.0), round(max / 15.0), None),
        "divide_by_twenty" => set(v, div(20.0).0, div(20.0).1, g),
        "divide_by_twenty_then_double_0dp" => set(v, round(min / 20.0) * 2.0, round(max / 20.0) * 2.0, None),
        "divide_by_fifty" => set(v, div(50.0).0, div(50.0).1, g),
        "divide_by_one_hundred" => set(v, div(100.0).0, div(100.0).1, g),
        "divide_by_one_hundred_0dp" => set(v, round(min / 100.0), round(max / 100.0), g),
        "divide_by_one_hundred_1dp" => set(v, round_to(min / 100.0, 1), round_to(max / 100.0, 1), g),
        "divide_by_one_hundred_2dp_if_required" | "divide_by_one_hundred_2dp" => set(v, round_to(min / 100.0, 2), round_to(max / 100.0, 2), g),
        "divide_by_one_hundred_and_negate" => set(v, -min / 100.0, -max / 100.0, g),
        "divide_by_one_thousand" => set(v, div(1000.0).0, div(1000.0).1, g),
        "divide_by_ten_thousand_1dp" => set(v, round_to(min / 10000.0, 1), round_to(max / 10000.0, 1), g),
        "per_minute_to_per_second" => set(v, floor_to(min / 60.0, 1), floor_to(max / 60.0, 1), g),
        "per_minute_to_per_second_0dp" => set(v, round(min / 60.0), round(max / 60.0), None),
        "per_minute_to_per_second_1dp" => set(v, round_to(min / 60.0, 1), round_to(max / 60.0, 1), g),
        "per_minute_to_per_second_2dp_if_required" | "per_minute_to_per_second_2dp" => set(v, round_to(min / 60.0, 2), round_to(max / 60.0, 2), g),
        "milliseconds_to_seconds" => set(v, div(1000.0).0, div(1000.0).1, g),
        "milliseconds_to_seconds_halved" => set(v, min / 1000.0 / 2.0, max / 1000.0 / 2.0, g),
        "milliseconds_to_seconds_0dp" => set(v, round(min / 1000.0), round(max / 1000.0), None),
        "milliseconds_to_seconds_1dp" => set(v, round_to(min / 1000.0, 1), round_to(max / 1000.0, 1), g),
        "milliseconds_to_seconds_2dp" | "milliseconds_to_seconds_2dp_if_required" => set(v, round_to(min / 1000.0, 2), round_to(max / 1000.0, 2), g),
        "deciseconds_to_seconds" => set(v, div(10.0).0, div(10.0).1, Some(".2f")),
        "30%_of_value" => set(v, min * 0.3, max * 0.3, None),
        "60%_of_value" => set(v, min * 0.6, max * 0.6, None),
        "one_hundred_divide_by_value" => set(v, round_to(100.0 / min, 2), round_to(100.0 / max, 2), g),
        "multiplicative_damage_modifier" => set(v, 100.0 + min, 100.0 + max, None),
        "multiplicative_permyriad_damage_modifier" => set(v, 100.0 + min / 100.0, 100.0 + max / 100.0, g),
        "times_one_point_five" => set(v, min * 1.5, max * 1.5, None),
        "double" => set(v, min * 2.0, max * 2.0, None),
        "multiply_by_four" => set(v, min * 4.0, max * 4.0, None),
        "multiply_by_four_and_negate" => set(v, -min * 4.0, -max * 4.0, None),
        "multiply_by_ten" => set(v, min * 10.0, max * 10.0, None),
        "times_twenty" => set(v, min * 20.0, max * 20.0, None),
        "multiply_by_one_hundred" => set(v, min * 100.0, max * 100.0, None),
        "plus_two_hundred" => set(v, min + 200.0, max + 200.0, None),
        _ => {}
    }
}

fn fmt_one(fmt: &str, v: &Value) -> Result<String, String> {
    lua_format(&format!("%{fmt}"), std::slice::from_ref(v))
}

fn fmt_range(v: &Val, sign: &str) -> Result<String, String> {
    if v.min == v.max {
        return fmt_one(&format!("{sign}{}", v.fmt), &v.min);
    }
    let f = format!("%{sign}{}", v.fmt);
    lua_format(&format!("({f}-{f})"), &[v.min.clone(), v.max.clone()])
}

fn render(text: &str, vals: &[Val]) -> Result<String> {
    let mut err = None;
    let mut capture_err = |r: Result<String, String>| -> Option<String> {
        r.map_err(|e| err.get_or_insert(e).clone()).ok()
    };
    let nth = |caps: &Captures| vals.get(caps.str(0).parse::<usize>().ok()?);
    let missing = Val { min: Value::Nil, max: Value::Nil, fmt: "d".into() };
    let s = replace_with(text, "{(%d)}", |c| capture_err(fmt_range(nth(c).unwrap_or(&missing), "")));
    let first = vals.first().unwrap_or(&missing);
    let s = replace_with(&s, "{}", |_| capture_err(fmt_range(first, "")));
    let s = replace_with(&s, "{:%+?d}", |_| capture_err(fmt_range(first, "")));
    let s = replace_with(&s, "{(%d):([%+%-]?)d}", |c| {
        let v = nth(c).unwrap_or(&missing);
        let sign = c.str(1).into_owned();
        let sign = sign.as_str();
        if v.min == v.max {
            return capture_err(fmt_one(&format!("{sign}{}", v.fmt), &v.min));
        }
        if sign == "+" || sign == "-" {
            let (lo, hi) = (v.min.num_or(0.0), v.max.num_or(0.0));
            return capture_err(if hi < 0.0 {
                lua_format("-(%d-%d)", &[Value::Num(-lo), Value::Num(-hi)])
            } else {
                lua_format("+(%d-%d)", &[Value::Num(lo), Value::Num(hi)])
            });
        }
        capture_err(fmt_range(v, sign))
    });
    let s = pob_lua_pattern::replace(&s, "%%%%", "%%");
    match err {
        Some(e) => Err(anyhow::anyhow!(e)),
        None => Ok(s),
    }
}
