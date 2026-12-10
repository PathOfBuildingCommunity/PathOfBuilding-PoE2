//! Shared helpers for the parity tests: the Lua oracle and a mod parser.

#![allow(dead_code)]

use pob_build::config::ModParser;
use pob_build::xml::{XmlChild, XmlNode};
use pob_core::Mod;
use pob_oracle::Oracle;
use serde_json::Value as Json;

pub fn oracle() -> Oracle {
    Oracle::boot(&Oracle::repo_root()).expect("booting the Lua oracle")
}

/// Passes `value` to Lua as the global `name`, decoded with dkjson.
pub fn set_json(oracle: &Oracle, name: &str, value: &Json) {
    oracle.lua().globals().set("__json_text", value.to_string()).expect("set global");
    oracle.exec(&format!("{name} = require('dkjson').decode(__json_text)")).expect("decode json");
}

/// The Rust mod parser, accepting only fully parsed lines like `mods and not extra`.
pub struct RustModParser;

impl ModParser for RustModParser {
    fn parse_mod(&self, line: &str) -> Option<Vec<Mod>> {
        match pob_modparser::parse_mod(line, false) {
            (Some(mods), None) => Some(mods),
            _ => None,
        }
    }
}

/// Lua tables come back from `eval_json` as `{}` or `[]` when empty.
pub fn as_list(v: &Json) -> Vec<Json> {
    match v {
        Json::Array(a) => a.clone(),
        _ => Vec::new(),
    }
}

pub fn as_object(v: &Json) -> serde_json::Map<String, Json> {
    match v {
        Json::Object(o) => o.clone(),
        _ => serde_json::Map::new(),
    }
}

/// The first differences between two XML trees, as readable paths.
pub fn xml_diff(a: &XmlNode, b: &XmlNode, limit: usize) -> Vec<String> {
    let mut out = Vec::new();
    diff_node(a, b, &a.elem, &mut out, limit);
    out
}

fn diff_node(a: &XmlNode, b: &XmlNode, path: &str, out: &mut Vec<String>, limit: usize) {
    if out.len() >= limit {
        return;
    }
    if a.elem != b.elem {
        out.push(format!("{path}: element {} vs {}", a.elem, b.elem));
        return;
    }
    for key in a.attrib.keys().chain(b.attrib.keys().filter(|k| !a.attrib.contains_key(*k))) {
        if a.attrib.get(key) != b.attrib.get(key) {
            out.push(format!("{path} @{key}: {:?} vs {:?}", a.attrib.get(key), b.attrib.get(key)));
        }
    }
    if a.children.len() != b.children.len() {
        out.push(format!("{path}: {} vs {} children", a.children.len(), b.children.len()));
    }
    for (i, (ca, cb)) in a.children.iter().zip(&b.children).enumerate() {
        match (ca, cb) {
            (XmlChild::Node(na), XmlChild::Node(nb)) => {
                diff_node(na, nb, &format!("{path}/{}[{i}]", na.elem), out, limit)
            }
            (XmlChild::Text(ta), XmlChild::Text(tb)) if ta != tb => {
                out.push(format!("{path}[{i}] text: {ta:?} vs {tb:?}"));
            }
            (XmlChild::Text(_), XmlChild::Text(_)) => {}
            _ => out.push(format!("{path}[{i}]: text vs element")),
        }
    }
}
