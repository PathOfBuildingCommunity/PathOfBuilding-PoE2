//! Deserializers for Lua-shaped collections in the JSON dump.
//!
//! Lua tables keyed by integers serialise as arrays when the keys are exactly 1..n and
//! as objects otherwise; a table whose keys include 1..n *and* others keeps the 1..n
//! part under `"[]"`. These helpers accept every form.

use std::collections::{BTreeMap, BTreeSet};

use pob_core::{SkillType, Value};
use serde::de::{Deserialize, Deserializer, Error};

/// Integer-keyed entries (Lua index -> value) from an array, object, or mixed table.
fn int_keyed(v: Value) -> Result<BTreeMap<u32, Value>, String> {
    let mut out = BTreeMap::new();
    match v {
        Value::Nil => {}
        Value::Table(t) => {
            for (i, x) in t.seq.into_iter().enumerate() {
                out.insert(i as u32 + 1, x);
            }
            for (k, x) in t.map {
                let idx: u32 = k.parse().map_err(|_| format!("non-integer key {k:?}"))?;
                out.insert(idx, x);
            }
        }
        other => return Err(format!("expected table, got {other:?}")),
    }
    Ok(out)
}

/// A set of skill types written as `{ [SkillType.X] = true, ... }`.
pub fn skill_type_set<'de, D: Deserializer<'de>>(d: D) -> Result<BTreeSet<SkillType>, D::Error> {
    let map = int_keyed(Value::deserialize(d)?).map_err(D::Error::custom)?;
    Ok(map.into_iter().filter(|(_, v)| v.truthy()).map(|(k, _)| SkillType(k as u16)).collect())
}

/// An optional set of skill types.
pub fn opt_skill_type_set<'de, D: Deserializer<'de>>(d: D) -> Result<Option<BTreeSet<SkillType>>, D::Error> {
    skill_type_set(d).map(Some)
}

/// A list of skill type ids (e.g. `requireSkillTypes`), which may include the
/// OR/AND/NOT pseudo-types.
pub fn skill_type_list<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<SkillType>, D::Error> {
    let map = int_keyed(Value::deserialize(d)?).map_err(D::Error::custom)?;
    Ok(map.into_values().filter_map(|v| v.as_num()).map(|n| SkillType(n as u16)).collect())
}

/// A set of strings written as `{ name = true, ... }`.
pub fn string_set<'de, D: Deserializer<'de>>(d: D) -> Result<BTreeSet<String>, D::Error> {
    match Value::deserialize(d)? {
        Value::Nil => Ok(BTreeSet::new()),
        Value::Table(t) => Ok(t.map.into_iter().filter(|(_, v)| v.truthy()).map(|(k, _)| k).collect()),
        other => Err(D::Error::custom(format!("expected set, got {other:?}"))),
    }
}

pub fn opt_string_set<'de, D: Deserializer<'de>>(d: D) -> Result<Option<BTreeSet<String>>, D::Error> {
    string_set(d).map(Some)
}

/// A 1-based Lua array that may be written as `{}` when empty.
pub fn lua_array<'de, D: Deserializer<'de>, T: for<'a> Deserialize<'a>>(d: D) -> Result<Vec<T>, D::Error> {
    let map = int_keyed(Value::deserialize(d)?).map_err(D::Error::custom)?;
    if let Some((&last, _)) = map.last_key_value() {
        if last as usize != map.len() {
            return Err(D::Error::custom("sparse array where a sequence was expected"));
        }
    }
    map.into_values()
        .map(|v| serde_json::to_value(&v).and_then(serde_json::from_value).map_err(D::Error::custom))
        .collect()
}

/// An integer-keyed table that may be sparse.
pub fn int_map<'de, D: Deserializer<'de>, T: for<'a> Deserialize<'a>>(d: D) -> Result<BTreeMap<u32, T>, D::Error> {
    let map = int_keyed(Value::deserialize(d)?).map_err(D::Error::custom)?;
    map.into_iter()
        .map(|(k, v)| {
            let t = serde_json::to_value(&v).and_then(serde_json::from_value).map_err(D::Error::custom)?;
            Ok((k, t))
        })
        .collect()
}
