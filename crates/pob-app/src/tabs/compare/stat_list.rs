//! `CompareTab:DrawStatList`: the side bar stats of both builds next to each other, with
//! the difference coloured by whether the compared build is better.

use pob_core::lua_format::lua_format;
use pob_core::{Table, Value};

use crate::format::{ColorCode, NumberFormat, format_num_sep};
use crate::stats::{ActorStats, DisplayStat, SidebarStats};
use crate::stats::{DISPLAY_STATS, MINION_DISPLAY_STATS};

/// `colorCodes.SPLITPERSONALITY`: the compared build's values.
pub const COMPARE_VALUE_COLOR: &str = "^xFFD62A";

#[derive(Clone, Debug, PartialEq)]
pub enum SummaryRow {
    /// An empty entry of the display stats: a 6 px gap.
    Spacer,
    Stat { label: String, primary: String, compare: String, diff: String },
}

/// The actor whose stats the summary compares: the minion when either main skill has one.
pub fn summary_actors<'a>(primary: &'a SidebarStats, compare: &'a SidebarStats) -> (&'static [DisplayStat], &'a ActorStats, &'a ActorStats) {
    if primary.minion.is_none() && compare.minion.is_none() {
        return (DISPLAY_STATS, &primary.player, &compare.player);
    }
    (MINION_DISPLAY_STATS, primary.minion.as_ref().unwrap_or(&primary.player), compare.minion.as_ref().unwrap_or(&compare.player))
}

pub fn stat_rows(stats: &[DisplayStat], primary: &ActorStats, compare: &ActorStats, num: &NumberFormat) -> Vec<SummaryRow> {
    let mut rows = Vec::new();
    for stat in stats {
        if stat.stat.is_none() && stat.label.is_none() {
            rows.push(SummaryRow::Spacer);
            continue;
        }
        if stat.stat == Some("SkillDPS") || stat.hide_stat {
            continue;
        }
        if !flag_matches(stat, primary) && !flag_matches(stat, compare) {
            continue;
        }
        let label_color = stat.color.map_or("^7", ColorCode::escape);
        if let Some(name) = stat.stat {
            rows.extend(value_row(stat, name, label_color, &primary.output, &compare.output, num));
            continue;
        }
        let (Some(label), Some(cond)) = (stat.label, stat.cond) else { continue };
        let (p, c) = (cond(f64::NAN, &primary.output), cond(f64::NAN, &compare.output));
        if !p && !c {
            continue;
        }
        let val = stat.val.unwrap_or_default();
        rows.push(SummaryRow::Stat {
            label: format!("{label_color}{label}"),
            primary: format!("^7{}", if p { val } else { "-" }),
            compare: format!("{}{}", ColorCode::Warning.escape(), if c { val } else { "-" }),
            diff: String::new(),
        });
    }
    rows
}

fn flag_matches(stat: &DisplayStat, actor: &ActorStats) -> bool {
    stat.flag.is_none_or(|f| actor.skill_flags.contains(f))
}

fn value_row(stat: &DisplayStat, name: &str, label_color: &str, primary: &Table, compare: &Table, num: &NumberFormat) -> Option<SummaryRow> {
    let (mut p, mut c) = (value(primary, name, stat.child_stat), value(compare, name, stat.child_stat));
    if p.is_none() || c.is_none() {
        (p, c) = (Some(0.0), Some(0.0));
    }
    let (p, c) = (p.unwrap_or(0.0), c.unwrap_or(0.0));
    if p == 0.0 && c == 0.0 {
        return None;
    }
    if let Some(cond) = stat.cond
        && !cond(p, primary)
        && !cond(c, compare)
    {
        return None;
    }
    let fmt = if stat.fmt.is_empty() { "d" } else { stat.fmt };
    let scale = if stat.pc || stat.is_mod { 100.0 } else { 1.0 };
    let format = |spec: &str, v: f64| format_num_sep(&lua_format(spec, &[Value::Num(v)]).unwrap_or_default(), num);
    let diff = c - p;
    let mut diff_str = String::new();
    if diff > 0.001 || diff < -0.001 {
        let better = if stat.lower_is_better { diff < 0.0 } else { diff > 0.0 };
        let color = if better { ColorCode::Positive } else { ColorCode::Negative }.escape();
        diff_str = format!("{color}{}", format(&format!("%+{fmt}"), diff * scale));
        if p != 0.0 {
            diff_str += &lua_format(" (%+.1f%%)", &[Value::Num(c / p * 100.0 - 100.0)]).unwrap_or_default();
        }
    }
    Some(SummaryRow::Stat {
        label: format!("{label_color}{}", stat.label.unwrap_or(name)),
        primary: format!("^7{}", format(&format!("%{fmt}"), p * scale)),
        compare: format!("{COMPARE_VALUE_COLOR}{}", format(&format!("%{fmt}"), c * scale)),
        diff: diff_str,
    })
}

/// `output[stat] or 0`, through `childStat`; `None` for a table value, which the Lua zeroes
/// on both sides.
fn value(output: &Table, name: &str, child: Option<&str>) -> Option<f64> {
    let v = output.get(name);
    let v = match child {
        Some(child) => match v {
            Some(Value::Table(_)) => Some(v.unwrap().get(child).clone()),
            _ => None,
        },
        None => v.cloned(),
    };
    match v {
        None | Some(Value::Nil) => Some(0.0),
        Some(Value::Table(_)) => None,
        Some(other) => Some(other.as_num().unwrap_or(0.0)),
    }
}
