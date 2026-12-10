//! Node stat line parsing (`PassiveTree:ProcessStats`, `PassiveSpec:NodeAdditionOrReplacementFromString`).

use std::sync::Arc;

use pob_core::modifier::format_mod;
use pob_core::{Mod, ModType, Value};

use crate::node::{NodeContent, NodeType, StatLine};

/// `modLib.parseMod`: the parsed mods (if recognised) and any unparsed remainder.
pub trait StatParser: Send + Sync {
    fn parse(&self, line: &str) -> (Option<Vec<Mod>>, Option<String>);
}

impl<F> StatParser for F
where
    F: Fn(&str) -> (Option<Vec<Mod>>, Option<String>) + Send + Sync,
{
    fn parse(&self, line: &str) -> (Option<Vec<Mod>>, Option<String>) {
        self(line)
    }
}

/// A parser that recognises nothing; every node ends up flagged `unknown`.
pub struct NoParser;

impl StatParser for NoParser {
    fn parse(&self, _line: &str) -> (Option<Vec<Mod>>, Option<String>) {
        (None, None)
    }
}

/// `PassiveTree:ProcessStats(node, startIndex)`. `start_index` is 1-based as in Lua.
/// `source_id` is the node id used in mod sources (`"Tree:<id>"`).
pub fn process_stats(content: &mut NodeContent, node_type: NodeType, source_id: &str, parser: &dyn StatParser, start_index: usize) {
    if start_index == 1 {
        content.mod_key.clear();
        content.mods.clear();
        content.mod_list.clear();
    }
    let source = format!("Tree:{source_id}");
    let mut i = start_index - 1;
    while i < content.sd.len() {
        if content.sd[i].contains('\n') {
            let sd = Arc::make_mut(&mut content.sd);
            let joined = sd.remove(i);
            for (offset, part) in joined.split('\n').filter(|p| !p.is_empty()).enumerate() {
                sd.insert(i + offset, part.to_string());
            }
            if i >= sd.len() {
                break;
            }
        }
        let parsed = parse_line_combining(&content.sd, i, parser, &mut content.mods);
        record_line(content, i, parsed);
        i += 1;
        while content.mods.get(i).is_some_and(Option::is_some) {
            i += 1;
        }
    }

    for line in content.mods.iter_mut().skip(start_index - 1).flatten() {
        if line.extra.is_some() {
            continue;
        }
        let Some(list) = line.list.as_mut() else { continue };
        for m in list.iter_mut() {
            m.set_source(&source);
        }
        content.mod_list.extend(list.iter().cloned());
    }
    if node_type == NodeType::Keystone {
        content.keystone_mod = Some(keystone_mod(&content.dn, source_id));
    }
}

/// `modLib.createMod("Keystone", "LIST", node.dn, "Tree"..node.id)` (the source has no colon in Lua).
pub fn keystone_mod(dn: &str, source_id: &str) -> Mod {
    Mod::new("Keystone", ModType::List, Value::Str(dn.to_string())).with_source(format!("Tree{source_id}"))
}

/// Parses line `i`; when that fails, tries joining it with the following lines.
/// As in Lua, a failed search leaves the result of the longest attempted combination.
fn parse_line_combining(sd: &[String], i: usize, parser: &dyn StatParser, mods: &mut Vec<Option<StatLine>>) -> (Option<Vec<Mod>>, Option<String>) {
    let line = &sd[i];
    let (mut list, mut extra) = parser.parse(line);
    if list.is_some() && extra.is_none() {
        return (list, extra);
    }
    let mut comb = line.clone();
    for end in i + 1..sd.len() {
        comb.push(' ');
        comb.push_str(&sd[end]);
        (list, extra) = parser.parse(&comb);
        if list.is_some() && extra.is_none() {
            for ci in i + 1..=end {
                set_line(mods, ci, StatLine { list: Some(Vec::new()), extra: None, combined: true });
            }
            break;
        }
    }
    (list, extra)
}

fn record_line(content: &mut NodeContent, i: usize, (list, extra): (Option<Vec<Mod>>, Option<String>)) {
    match (&list, &extra) {
        (None, _) => content.unknown = true,
        (Some(_), Some(_)) => content.extra = true,
        (Some(mods), None) => {
            for m in mods {
                content.mod_key.push('[');
                content.mod_key.push_str(&format_mod(m));
                content.mod_key.push(']');
            }
        }
    }
    set_line(&mut content.mods, i, StatLine { list, extra, combined: false });
}

fn set_line(mods: &mut Vec<Option<StatLine>>, i: usize, line: StatLine) {
    if mods.len() <= i {
        mods.resize(i + 1, None);
    }
    mods[i] = Some(line);
}

/// `PassiveSpec:NodeAdditionOrReplacementFromString`: parses `sd` (which may hold several
/// newline-separated lines) and either replaces the node's stats or appends to them.
pub fn add_or_replace_from_string(content: &mut NodeContent, node_id: &str, sd: &str, replacement: bool, parser: &dyn StatParser) {
    let mut addition = NodeContent::new("", vec![sd.to_string()]);
    process_stats(&mut addition, NodeType::Normal, node_id, parser, 1);
    let added_mods = addition.mod_list;
    if replacement {
        content.sd = addition.sd;
        content.mods = addition.mods;
        content.mod_key = addition.mod_key;
        content.mod_list = added_mods;
        return;
    }
    let mut sd = (*content.sd).clone();
    sd.extend(addition.sd.iter().cloned());
    content.sd = Arc::new(sd);
    content.mods.extend(addition.mods);
    content.mod_key.push_str(&addition.mod_key);
    let mut mod_list = added_mods;
    mod_list.append(&mut content.mod_list);
    content.mod_list = mod_list;
}
