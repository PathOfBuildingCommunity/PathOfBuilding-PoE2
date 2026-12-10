//! Radius jewel lines (`jewelFuncList`).
//!
//! The Lua stores closures that run against passive nodes during calculation. Here a
//! `JewelFunc` mod carries a descriptor instead: `{ jewelFunc = <source key>,
//! args = <captures> }`, plus `uninvoked = true` where Lua stores the capture-taking
//! factory itself (an `Other` line matched exactly, which has no captures to pass).

mod funcs;
mod per_stat;
mod thresholds;

pub use funcs::{
    AlsoGrant, Conversion, EXTRA_JEWEL_FUNC_KEYS, PerStat, RadiusFunc, Threshold, jewel_func_keys, resolve,
    resolve_radius_func,
};

use pob_core::Value;

use crate::lua::{list, md, seq, tbl};
use crate::scan::{PatternList, find_captures};
use crate::tables::jewel_keys::JEWEL_FUNCS;

/// Keys are lower-cased and double as patterns. Later tables win a shared key, as
/// each Lua loop overwrites the previous one.
pub fn jewel_func_list() -> PatternList {
    let mut l = PatternList::new();
    for (ty, key) in JEWEL_FUNCS {
        l.set(key.to_ascii_lowercase(), tbl! { type = *ty, key = *key });
    }
    l
}

/// The `JewelFunc` mod list for `line_lower`, if it is a radius jewel line.
///
/// Lua tries the patterns in `pairs` order and takes the first that yields a
/// capture; here the first in source order wins.
pub fn parse_jewel_line(list: &PatternList, line_lower: &str) -> Option<Value> {
    for (pattern, entry) in list.iter() {
        let Some(caps) = find_captures(line_lower, pattern) else {
            continue;
        };
        if caps.first().is_none_or(Value::is_nil) {
            continue;
        }
        let info = entry.as_static().expect("jewel entries are static");
        let caps = caps.into_iter().take(5).collect();
        let func = tbl! { jewelFunc = info.get("key").clone(), args = seq(caps) };
        return Some(jewel_mod(func, info.get("type").clone()));
    }
    let info = list
        .get(line_lower)?
        .as_static()
        .expect("jewel entries are static");
    let ty = info.get("type").clone();
    let func = tbl! {
        jewelFunc = info.get("key").clone(),
        args = list![],
        uninvoked = (ty.as_str() == Some("Other")).then_some(true),
    };
    Some(jewel_mod(func, ty))
}

fn jewel_mod(func: Value, ty: Value) -> Value {
    list![md!("JewelFunc", "LIST", tbl! { func = func, type = ty })]
}
