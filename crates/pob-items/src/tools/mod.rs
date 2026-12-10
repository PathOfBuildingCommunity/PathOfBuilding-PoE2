//! `itemLib` (`Modules/ItemTools.lua`).

mod format;
mod range;
mod runeforging;

use pob_core::common::{
    always_positive_round, floor_symmetric, round, round_symmetric, round_symmetric_to,
};
use pob_core::lua_fmt::format_fixed;

pub use format::format_mod_line;
pub use range::{Range, apply_range};
pub use runeforging::add_runeforging_base_variants;

use crate::lua::{coerce, gsub_fn, match1, tostr};

const RUNEFORGED_PREFIXES: &[&str] = &["Runeforged", "Runemastered", "Runefather's"];

/// `itemLib.getRuneforgedPrefix`.
pub fn get_runeforged_prefix(base_name: &str) -> Option<&'static str> {
    RUNEFORGED_PREFIXES.iter().copied().find(|prefix| {
        base_name
            .as_bytes()
            .starts_with(format!("{prefix} ").as_bytes())
    })
}

/// `itemLib.applyValueScalar`: scales the first `numbers` numbers in `line`.
pub fn apply_value_scalar(
    line: &str,
    value_scalar: Option<f64>,
    base_value_scalar: Option<f64>,
    numbers: usize,
    precision: Option<f64>,
) -> String {
    let value_scalar = value_scalar.unwrap_or(1.0);
    if value_scalar == 1.0 && base_value_scalar.is_none_or(|b| b == 1.0) {
        return line.to_string();
    }
    let max = Some(numbers);
    if let Some(precision) = precision {
        let mut f = |c: &pob_lua_pattern::Captures<'_>| {
            let power = 10f64.powf(precision);
            let mut num_val = coerce(&c.str(0));
            if let Some(base) = base_value_scalar {
                num_val = round(num_val * base * power) / power;
            }
            num_val = (num_val * value_scalar * power).floor() / power;
            Some(tostr(num_val))
        };
        return pob_lua_pattern::gsub(
            line,
            "(%d+%.?%d*)",
            pob_lua_pattern::Repl::Func(&mut f),
            max,
        )
        .0;
    }
    let mut f = |c: &pob_lua_pattern::Captures<'_>| {
        let mut num_val = coerce(&c.str(0));
        if let Some(base) = base_value_scalar {
            num_val = round(num_val * base);
        }
        num_val = (num_val * value_scalar + 0.001).floor();
        Some(format!("{}{}", tostr(num_val), c.str(1)))
    };
    pob_lua_pattern::gsub(
        line,
        "(%d+)([^%.])",
        pob_lua_pattern::Repl::Func(&mut f),
        max,
    )
    .0
}

/// `itemLib.formatValue`. `precision` multiplies the value into its internal integer
/// space; `display_precision` is the number of decimals shown; `if_required` drops
/// trailing zeros.
pub fn format_value(
    value: f64,
    base_value_scalar: Option<f64>,
    value_scalar: Option<f64>,
    precision: f64,
    display_precision: Option<i32>,
    if_required: bool,
) -> String {
    let mut value = round_symmetric(value * precision);
    if let Some(base) = base_value_scalar.filter(|b| *b != 1.0) {
        value = always_positive_round(value * base);
    }
    if let Some(scalar) = value_scalar.filter(|s| *s != 1.0) {
        value = floor_symmetric(value * scalar);
    }
    value /= precision;
    let Some(display) = display_precision else {
        // The game shows at most two decimals.
        let decimals = ((precision.log10() + 0.001).floor() as i32).min(2);
        return tostr(round_symmetric_to(value, decimals));
    };
    value = round_symmetric_to(value, display);
    if if_required {
        tostr(value)
    } else {
        format_fixed(value, display.max(0) as usize)
    }
}

/// `antonymFunc`: rewrites "-N word" as "N antonym" where an antonym exists.
pub(crate) fn antonym(num: &str, word: &str) -> String {
    let antonym = match word {
        "increased" => Some("reduced"),
        "reduced" => Some("increased"),
        "more" => Some("less"),
        "less" => Some("more"),
        _ => None,
    };
    match antonym {
        Some(a) => format!("{num} {a}"),
        None => format!("-{num} {word}"),
    }
}

pub(crate) fn apply_antonyms(line: &str, pat: &str) -> String {
    gsub_fn(line, pat, |c| Some(antonym(&c.str(0), &c.str(1))))
}

/// `itemLib.isZeroValueLine`: lines whose value rounds to zero are hidden.
pub fn is_zero_value_line(line: &str) -> bool {
    match1(line, "^%+?0%%? ").is_some()
        || (match1(line, " %+?0%%? ").is_some()
            && match1(line, "0 to [1-9]").is_none()
            && match1(line, "0%% to %d+%%").is_none())
        || match1(line, " 0%-0 ").is_some()
        || match1(line, " 0 to 0 ").is_some()
}
