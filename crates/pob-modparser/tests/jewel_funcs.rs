//! Every radius jewel function key of `jewelFuncList` (and the `ExtraJewelFunc`
//! closures) resolves to an implementation, and a line written from each key parses to a
//! `JewelFunc` mod that resolves to the same key.

use std::collections::BTreeSet;

use pob_core::Value;
use pob_lua_pattern as lp;
use pob_modparser::{EXTRA_JEWEL_FUNC_KEYS, jewel_func_keys, parse_mod, resolve_jewel_func, resolve_radius_func};

/// The tables `jewelFuncList` is built from.
const LUA_TABLES: [(&str, &str); 4] = [
    ("Other", "local jewelOtherFuncs = {"),
    ("Self", "local jewelSelfFuncs = {"),
    ("SelfUnalloc", "local jewelSelfUnallocFuncs = {"),
    ("Threshold", "local jewelThresholdFuncs = {"),
];

/// `(type, key)` for every top-level entry of the four Lua tables.
fn lua_keys() -> BTreeSet<(String, String)> {
    let path = format!("{}/../../src/Modules/ModParser.lua", env!("CARGO_MANIFEST_DIR"));
    let source = std::fs::read_to_string(path).expect("read ModParser.lua");
    let lines: Vec<&str> = source.lines().collect();
    let mut keys = BTreeSet::new();
    for (ty, header) in LUA_TABLES {
        let start = lines.iter().position(|l| *l == header).unwrap_or_else(|| panic!("no `{header}`"));
        for line in lines[start + 1..].iter().take_while(|l| **l != "}") {
            if let Some(c) = lp::matches(line, "^\t%[\"(.-)\"%] = ") {
                keys.insert((ty.to_string(), c.str(0).into_owned()));
            }
        }
    }
    keys
}

#[test]
fn rust_keys_match_the_lua_tables() {
    let rust: BTreeSet<(String, String)> = jewel_func_keys().map(|(t, k)| (t.to_string(), k.to_string())).collect();
    let lua = lua_keys();
    assert!(lua.len() > 100, "found only {} Lua keys", lua.len());
    let missing: Vec<_> = lua.difference(&rust).collect();
    let extra: Vec<_> = rust.difference(&lua).collect();
    assert!(missing.is_empty() && extra.is_empty(), "missing in Rust: {missing:?}\nnot in Lua: {extra:?}");
}

#[test]
fn every_key_resolves() {
    let unresolved: Vec<&str> = jewel_func_keys()
        .map(|(_, key)| key)
        .filter(|key| resolve_jewel_func(key, &sample_args(key)).is_none())
        .collect();
    assert!(unresolved.is_empty(), "keys without an implementation:\n  {}", unresolved.join("\n  "));
}

#[test]
fn every_key_parses_to_its_function() {
    let mut failures = Vec::new();
    for (ty, key) in jewel_func_keys() {
        let line = sample_line(key);
        let (mods, extra) = parse_mod(&line, false);
        let jewel_mod = mods.as_ref().and_then(|m| m.first()).filter(|m| m.name == "JewelFunc");
        let Some(jewel_mod) = jewel_mod.filter(|_| extra.is_none()) else {
            failures.push(format!("{line:?}: no JewelFunc mod ({mods:?}, {extra:?})"));
            continue;
        };
        let func = jewel_mod.value.get("func");
        if jewel_mod.value.get("type").as_str() != Some(ty) || func.get("jewelFunc").as_str() != Some(key) {
            failures.push(format!("{line:?}: parsed as {:?}", jewel_mod.value));
            continue;
        }
        if let Err(e) = resolve_radius_func(func) {
            failures.push(format!("{line:?}: {e}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn extra_jewel_funcs_resolve() {
    let lines = [
        "Non-unique Jewels cause Increases and Reductions to other Damage Types in a Large Radius to be Transformed to apply to Cold Damage",
        "Non-unique Jewels cause Small and Notable Passive Skills in a Large Radius to also grant +4 to Strength",
    ];
    for (line, key) in lines.iter().zip(EXTRA_JEWEL_FUNC_KEYS) {
        let (mods, extra) = parse_mod(line, false);
        assert!(extra.is_none(), "{line}: unparsed {extra:?}");
        let m = mods.as_ref().and_then(|m| m.first()).unwrap_or_else(|| panic!("{line}: no mods"));
        assert_eq!(m.name, "ExtraJewelFunc");
        let func = m.value.get("func");
        assert_eq!(func.get("jewelFunc").as_str(), Some(key));
        resolve_radius_func(func).unwrap_or_else(|e| panic!("{line}: {e}"));
    }
}

/// One plausible capture per group of `key`.
fn sample_args(key: &str) -> Vec<Value> {
    let mut args = Vec::new();
    let mut rest = key;
    while let Some(i) = rest.find('(') {
        let group = &rest[i..rest[i..].find(')').map_or(rest.len(), |j| i + j + 1)];
        args.push(Value::from(sample_capture(group)));
        rest = &rest[i + group.len()..];
    }
    args
}

fn sample_capture(group: &str) -> &'static str {
    match group {
        "(%w+)" => "notable",
        "(.*)" => "10% increased damage",
        "([%d%.]+)" => "1.5",
        _ => "10",
    }
}

/// A mod line `key` matches, with each capture group replaced by a sample value.
fn sample_line(key: &str) -> String {
    let mut line = key.trim_start_matches('^').trim_end_matches('$').to_string();
    for group in ["(%d+)", "(%w+)", "(.*)", "([%d%.]+)"] {
        line = line.replace(group, sample_capture(group));
    }
    for (from, to) in [("%%", "%"), ("%+", "+"), ("%-", "-"), ("%.", "."), ("metres?", "metres")] {
        line = line.replace(from, to);
    }
    line
}
