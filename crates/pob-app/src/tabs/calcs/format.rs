//! `Modules/CalcFormat.lua`: cell and subsection header formats.
//!
//! - `{output:Key}` (or `{output:Ns.Key}`) inserts the output value as is;
//! - `{p:output:Key}` inserts it rounded to `p` decimals with thousands separators;
//! - `{p:mod:i,j}` combines the modifiers of the cell's entries `i`, `j` (1-based).

use pob_calc::model::ActorRef;
use pob_core::lua_fmt::num_to_string;
use pob_core::{ModType, Value};
use pob_lua_pattern::{gmatch, replace_with};

use super::query::{entry_cfg, entry_store, output_value};
use super::sections::Cell;
use crate::format::{NumberFormat, format_num_sep};

/// `formatCalcStr(str, actor, colData)`.
pub fn format_calc_str(text: &str, actor: &ActorRef, cell: Option<&Cell>, num: &NumberFormat) -> String {
    let text = replace_with(text, "{output:([%a%.:]+)}", |caps| {
        Some(match output_value(actor, &caps.str(0)) {
            Value::Str(s) => s,
            Value::Num(n) => num_to_string(n),
            _ => String::new(),
        })
    });
    let text = replace_with(&text, "{(%d+):output:([%a%.:]+)}", |caps| {
        let value = output_value(actor, &caps.str(1)).as_num().unwrap_or(0.0);
        Some(format_calc_val(value, precision(&caps.str(0)), num))
    });
    replace_with(&text, "{(%d+):mod:([%d,]+)}", |caps| {
        let indices: Vec<usize> = gmatch(&caps.str(1), "%d+").filter_map(|c| c.str(0).parse().ok()).collect();
        Some(combine_entries(actor, cell, &indices).map_or_else(|| "?".to_string(), |total| format_calc_val(total, precision(&caps.str(0)), num)))
    })
}

/// `formatCalcVal(val, p)`: `formatNumSep(tostring(round(val, p)))`.
pub fn format_calc_val(value: f64, precision: i32, num: &NumberFormat) -> String {
    format_num_sep(&num_to_string(pob_core::common::round_to(value, precision)), num)
}

fn precision(digits: &str) -> i32 {
    digits.parse().unwrap_or(0)
}

/// The total of the listed entries' modifiers: summed, or for `MORE` (the first entry's type)
/// multiplied and shown as a percentage. `None` when an entry has no modifier type.
fn combine_entries(actor: &ActorRef, cell: Option<&Cell>, indices: &[usize]) -> Option<f64> {
    let entries = cell?.entries;
    let first = indices.first().and_then(|i| entries.get(i.checked_sub(1)?))?;
    let mod_type = first.mod_type?;
    let more = mod_type == ModType::More;
    let mut total = if more { 1.0 } else { 0.0 };
    for index in indices {
        let Some(entry) = index.checked_sub(1).and_then(|i| entries.get(i)) else { break };
        let Some(store) = entry_store(entry, actor) else { break };
        let cfg = entry_cfg(entry, actor);
        let value = store.combine(entry.mod_type?, Some(&cfg), entry.mod_name.names()).as_num().unwrap_or(0.0);
        if more {
            total *= value;
        } else {
            total += value;
        }
    }
    Some(if more { (total - 1.0) * 100.0 } else { total })
}
