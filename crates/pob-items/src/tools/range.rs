//! `itemLib.applyRange`: resolves "(min-max)" ranges in a mod line to a roll and
//! applies value scalars, using the stat's scalability data where it exists.

use pob_core::Value;

use super::{apply_antonyms, apply_value_scalar, format_value};
use crate::context::ItemContext;
use crate::lua::{coerce, gsub, gsub_fn, has_plain, match1, tostr};

/// A roll between 0 and 1: one for every range in the line, or one per range.
#[derive(Clone, Debug, PartialEq)]
pub enum Range {
    Single(f64),
    /// Per-range rolls; ranges past the end use 0.5.
    Multi(Vec<f64>),
}

impl Range {
    fn at(&self, index: usize) -> f64 {
        match self {
            Range::Single(r) => *r,
            Range::Multi(list) => list.get(index).copied().unwrap_or(0.5),
        }
    }
}

impl From<f64> for Range {
    fn from(r: f64) -> Self {
        Range::Single(r)
    }
}

const RANGE_PATTERN: &str = "([%+-]?)%((%-?%d+%.?%d*)%-(%-?%d+%.?%d*)%)";

/// `itemLib.applyRange(line, range, valueScalar, baseValueScalar)`.
pub fn apply_range(
    ctx: &ItemContext,
    line: &str,
    range: impl Into<Range>,
    value_scalar: Option<f64>,
    base_value_scalar: Option<f64>,
) -> String {
    let range = range.into();
    let mut values: Vec<String> = Vec::new();
    let mut range_index = 0;
    let stripped = gsub_fn(line, RANGE_PATTERN, |c| {
        let value_range = range.at(range_index);
        range_index += 1;
        let (sign, min, max) = (c.str(0), coerce(&c.str(1)), coerce(&c.str(2)));
        let mut value = min + value_range * (max - min);
        if sign == "-" {
            value *= -1.0;
        }
        Some(if sign == "+" && value > 0.0 {
            format!("+{}", tostr(value))
        } else {
            tostr(value)
        })
    });
    let stripped = apply_antonyms(&stripped, "%-(%d+%.?%d*%%) (%a+)");
    let stripped = gsub_fn(&stripped, "(%-?%d+%.?%d*)", |c| {
        values.push(c.str(0).into_owned());
        Some("#".into())
    });

    match find_scalable_line(&stripped, &values) {
        Some((scalable_line, scalable_values)) => format_scalable(
            &scalable_line,
            scalable_values,
            value_scalar,
            base_value_scalar,
        ),
        None => apply_range_fallback(ctx, line, &range, value_scalar, base_value_scalar),
    }
}

fn scalability(key: &str) -> Option<&'static Value> {
    let key = gsub(key, "+#", "#");
    let v = pob_data::global().mod_scalability.get(&key);
    (!v.is_nil()).then_some(v)
}

/// The line with only its scalable values replaced by `#`, trying substitutions from
/// the most numbers substituted back down to none, so a narrower unscalable entry wins
/// over a generic scalable one.
fn find_scalable_line(line: &str, values: &[String]) -> Option<(String, Vec<String>)> {
    for count in (1..=values.len()).rev() {
        let mut indices = Vec::new();
        if let Some(found) = check_substitution_combinations(0, count, &mut indices, line, values) {
            return Some(found);
        }
    }
    scalability(line).map(|_| (line.to_string(), values.to_vec()))
}

fn check_substitution_combinations(
    start: usize,
    count: usize,
    indices: &mut Vec<usize>,
    line: &str,
    values: &[String],
) -> Option<(String, Vec<String>)> {
    if indices.len() == count {
        let mut modified = line.to_string();
        for (substituted, &i) in indices.iter().enumerate() {
            modified = replace_nth_hash(&modified, &values[i], i + 1 - substituted);
        }
        scalability(&modified)?;
        let remaining = values
            .iter()
            .enumerate()
            .filter(|(i, _)| !indices.contains(i))
            .map(|(_, v)| v.clone())
            .collect();
        return Some((modified, remaining));
    }
    for j in start..values.len() {
        indices.push(j);
        if let Some(found) = check_substitution_combinations(j + 1, count, indices, line, values) {
            return Some(found);
        }
        indices.pop();
    }
    None
}

/// `replaceNthInstance(input, "#", replacement, n)`.
fn replace_nth_hash(input: &str, replacement: &str, n: usize) -> String {
    let mut count = 0;
    gsub_fn(input, "#", |_| {
        count += 1;
        (count == n).then(|| replacement.to_string())
    })
}

fn format_scalable(
    line: &str,
    mut values: Vec<String>,
    value_scalar: Option<f64>,
    base_value_scalar: Option<f64>,
) -> String {
    let entries = scalability(line)
        .and_then(Value::as_table)
        .map(|t| t.seq.clone())
        .unwrap_or_default();
    let scaled =
        base_value_scalar.is_some_and(|b| b != 1.0) || value_scalar.is_some_and(|s| s != 1.0);
    for (i, entry) in entries.iter().enumerate() {
        let Some(value) = values.get(i) else { continue };
        let format = ScaleFormat::of(entry);
        let value = coerce(value);
        values[i] = if entry.get("isScalable").truthy() && scaled {
            format_value(
                value,
                base_value_scalar,
                value_scalar,
                format.precision,
                format.display_precision,
                format.if_required,
            )
        } else {
            format_value(
                value,
                Some(1.0),
                Some(1.0),
                format.precision,
                format.display_precision,
                format.if_required,
            )
        };
    }
    let mut out = line.to_string();
    for replacement in &values {
        out = crate::lua::gsub_once(&out, "#", replacement);
    }
    out
}

struct ScaleFormat {
    precision: f64,
    display_precision: Option<i32>,
    if_required: bool,
}

impl ScaleFormat {
    fn of(entry: &Value) -> Self {
        let mut f = ScaleFormat {
            precision: 1.0,
            display_precision: None,
            if_required: false,
        };
        let Some(formats) = entry.get("formats").as_table() else {
            return f;
        };
        for format in formats.seq.iter().filter_map(Value::as_str) {
            let (precision, display, if_required) = match format {
                "divide_by_two_0dp" => (2.0, Some(0), true),
                "divide_by_three" => (3.0, None, false),
                "divide_by_four" => (4.0, None, false),
                "divide_by_five" => (5.0, None, false),
                "divide_by_six" => (6.0, None, false),
                "divide_by_ten_0dp" => (10.0, Some(0), false),
                "divide_by_ten_1dp" => (10.0, Some(1), false),
                "divide_by_ten_1dp_if_required" => (10.0, Some(1), true),
                "divide_by_twelve" => (12.0, None, false),
                "divide_by_fifteen_0dp" => (15.0, Some(0), false),
                "divide_by_twenty" => (20.0, None, false),
                "divide_by_twenty_then_double_0dp" => (10.0, Some(0), false),
                "divide_by_one_hundred" | "divide_by_one_hundred_and_negate" => {
                    (100.0, None, false)
                }
                "divide_by_one_hundred_0dp" => (100.0, Some(0), false),
                "divide_by_one_hundred_1dp" => (100.0, Some(1), false),
                "divide_by_one_hundred_2dp" => (100.0, Some(2), false),
                "divide_by_one_hundred_2dp_if_required" => (100.0, Some(2), true),
                "divide_by_one_thousand" => (1000.0, None, false),
                "divide_by_ten_thousand_1dp" => (10000.0, Some(1), false),
                "per_minute_to_per_second" => (60.0, None, false),
                "per_minute_to_per_second_0dp" => (60.0, Some(0), false),
                "per_minute_to_per_second_1dp" => (60.0, Some(1), false),
                "per_minute_to_per_second_2dp" => (60.0, Some(2), false),
                "per_minute_to_per_second_2dp_if_required" => (60.0, Some(2), true),
                "milliseconds_to_seconds" | "milliseconds_to_seconds_halved" => {
                    (1000.0, None, false)
                }
                "milliseconds_to_seconds_0dp" => (1000.0, Some(0), false),
                "milliseconds_to_seconds_1dp" => (1000.0, Some(1), false),
                "milliseconds_to_seconds_2dp" => (1000.0, Some(2), false),
                "locations_to_metres" => (10.0, Some(1), false),
                "milliseconds_to_seconds_2dp_if_required" => (1000.0, Some(2), true),
                "deciseconds_to_seconds" => (10.0, None, false),
                _ => continue,
            };
            // Later formats overwrite earlier ones field by field, as the Lua chain of
            // assignments does; formats without a display precision leave it untouched.
            f.precision = precision;
            if display.is_some() {
                f.display_precision = display;
            }
            if if_required {
                f.if_required = true;
            }
        }
        f
    }
}

/// The pre-scalability-data implementation, used when no scalability entry matches.
fn apply_range_fallback(
    ctx: &ItemContext,
    line: &str,
    range: &Range,
    value_scalar: Option<f64>,
    base_value_scalar: Option<f64>,
) -> String {
    let mut precision_same = true;
    let test_line = if !has_plain(line, "-") {
        line.to_string()
    } else {
        let mut index = 0;
        let rounded = gsub_fn(line, "(%+?)%((%-?%d+%.?%d*)%-(%-?%d+%.?%d*)%)", |c| {
            let r = range.at(index);
            index += 1;
            let min = coerce(&c.str(1));
            let max_precision = min + r * (coerce(&c.str(2)) - min);
            let min_precision = (max_precision + 0.5).floor();
            if min_precision != max_precision {
                precision_same = false;
            }
            Some(format!(
                "{}{}",
                if min_precision < 0.0 {
                    "".into()
                } else {
                    c.str(0)
                },
                tostr(min_precision)
            ))
        });
        apply_antonyms(&rounded, "%-(%d+%%) (%a+)")
    };
    if precision_same
        && value_scalar.is_none_or(|s| s == 1.0)
        && base_value_scalar.is_none_or(|b| b == 1.0)
    {
        return test_line;
    }

    let data = pob_data::global();
    let mut precision = None;
    if let (Some(mods), None) = ctx.parse_mod(&test_line) {
        for m in &mods {
            let sub = match m.value.get("mod") {
                Value::Mod(inner) => inner.as_ref(),
                _ => m,
            };
            if let (Value::Num(_), Some(p)) =
                (&sub.value, data.high_precision(&sub.name, sub.ty.as_str()))
            {
                precision = Some(p);
            }
        }
    }
    if precision.is_none() && match1(line, "(%d+%.%d*)").is_some() {
        precision = Some(data.default_high_precision());
    }
    let mut numbers = 0;
    let mut index = 0;
    let ranged = gsub_fn(line, "(%+?)%((%-?%d+%.?%d*)%-(%-?%d+%.?%d*)%)", |c| {
        numbers += 1;
        let r = range.at(index);
        index += 1;
        let power = 10f64.powf(precision.unwrap_or(0.0));
        let (min, max) = (coerce(&c.str(1)), coerce(&c.str(2)));
        let num_val = ((min + r * (max - min)) * power + 0.5).floor() / power;
        Some(format!(
            "{}{}",
            if num_val < 0.0 { "".into() } else { c.str(0) },
            tostr(num_val)
        ))
    });
    let ranged = apply_antonyms(&ranged, "%-(%d+%%) (%a+)");
    if numbers == 0 && match1(&ranged, "(%d+%.?%d*)%%? ").is_some() {
        numbers = 1;
    }
    apply_value_scalar(&ranged, value_scalar, base_value_scalar, numbers, precision)
}
