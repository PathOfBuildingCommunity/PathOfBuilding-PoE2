//! `buildMode:FormatStat`.

use pob_core::Value;
use pob_core::lua_format::lua_format;

use super::table::DisplayStat;
use crate::format::{ColorCode, NumberFormat, format_num_sep};

/// A side bar value: scaled for `pc`/`mod` stats, formatted with the stat's `fmt`, coloured
/// (white, or red when negative) and followed by the over-cap amount when positive.
pub fn format_stat(stat: &DisplayStat, value: f64, over_cap: Option<f64>, color_override: Option<&str>, fmt: &NumberFormat) -> String {
    let scaled = value * if stat.pc || stat.is_mod { 100.0 } else { 1.0 } - if stat.is_mod { 100.0 } else { 0.0 };
    let mut color = color_override.unwrap_or(if value >= 0.0 { "^7" } else { ColorCode::Negative.escape() });
    if stat.label == Some("Unreserved Life") && value == 0.0 {
        color = ColorCode::Negative.escape();
    }
    let text = lua_format(&format!("%{}", stat.fmt), &[Value::Num(scaled)]).unwrap_or_default();
    let mut out = format!("{color}{}", format_num_sep(&text, fmt));
    if let Some(over) = over_cap.filter(|v| *v > 0.0) {
        out.push_str(&format!("^x808080 (+{}%)", lua_format("%d", &[Value::Num(over)]).unwrap_or_default()));
    }
    out
}
