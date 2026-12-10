//! Mod line parser (`Modules/ModParser.lua`).
//!
//! [`parse_mod`] turns one line of item, passive or skill text into modifiers, the
//! way `modLib.parseMod` does. The pattern tables are built once, on first use.

mod create;
mod immune;
mod jewel;
mod lua;
mod parser;
mod scan;
mod skills;
mod support;
mod tables;

use pob_core::{Mod, Value};

pub use jewel::{
    AlsoGrant, Conversion, EXTRA_JEWEL_FUNC_KEYS, PerStat, RadiusFunc, Threshold, jewel_func_keys, resolve as resolve_jewel_func,
    resolve_radius_func,
};

/// `modLib.parseMod(line, isComb)`: the mods for `line` and the part of the line
/// that was not understood.
///
/// - `(Some(mods), None)`: fully parsed (`mods` may be empty for lines that are
///   recognised but have no effect).
/// - `(Some(mods), Some(extra))`: parsed with leftover text; callers treat the line
///   as unsupported.
/// - `(None, Some(extra))`: no modifier form matched.
/// - `(None, None)`: a special line whose handler rejected the captures.
///
/// `is_combine` only affects the Lua's unsupported-line logging and is accepted for
/// API parity.
pub fn parse_mod(line: &str, is_combine: bool) -> (Option<Vec<Mod>>, Option<String>) {
    let _ = is_combine;
    let (mut mods, mut extra) = parser::parse_line(line, 1);
    if mods.truthy() && extra.is_some() {
        (mods, extra) = parser::parse_line(line, 2);
    }
    (into_mods(mods), extra)
}

/// Reads a Lua mod list the way `ipairs` does: up to the first `nil`.
fn into_mods(list: Value) -> Option<Vec<Mod>> {
    match list {
        Value::Table(t) => Some(
            t.seq
                .into_iter()
                .map_while(|x| match x {
                    Value::Mod(m) => Some(*m),
                    _ => None,
                })
                .collect(),
        ),
        Value::Nil => None,
        other => panic!("mod list must be a table, got {}", lua::type_name(&other)),
    }
}
