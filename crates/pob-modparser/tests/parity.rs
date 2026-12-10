//! `parse_mod` must agree with `modLib.parseMod` on every real mod line: item, flask,
//! charm, jewel, rune and soul core mods, essences, unique items, passive tree nodes,
//! cluster jewel enchants and every line in the shipped mod cache.

use std::collections::BTreeSet;
use std::panic::{AssertUnwindSafe, catch_unwind};

use pob_core::Value;
use pob_core::modifier::{Mod, format_mod};
use pob_lua_pattern as lp;
use pob_modparser::parse_mod;
use pob_oracle::Oracle;
use serde_json::Value as Json;

/// Lines whose Lua result cannot be reproduced, with the reason.
const KNOWN_EXCEPTIONS: &[(&str, &str)] = &[];

const BATCH: usize = 2000;

const CORPUS_LUA: &str = r#"
local lines, seen = {}, {}
local function add(line)
    if type(line) ~= "string" then return end
    for part in line:gmatch("[^\n]+") do
        if part:match("%S") and not seen[part] then
            seen[part] = true
            table.insert(lines, part)
        end
    end
end
local function addRanged(line)
    if type(line) ~= "string" then return end
    for _, r in ipairs({ 0, 0.5, 1 }) do
        add(itemLib.applyRange(line, r))
    end
end
local function addModLines(mod)
    for _, line in ipairs(mod) do addRanged(line) end
    for _, parts in pairs(mod.tradeHashes or {}) do
        if type(parts) == "table" then addRanged(table.concat(parts, " ")) end
    end
end
local categories = {}
for name in pairs(data.itemMods) do table.insert(categories, name) end
table.sort(categories)
for _, name in ipairs(categories) do
    local ids = {}
    for id in pairs(data.itemMods[name]) do table.insert(ids, id) end
    table.sort(ids)
    for _, id in ipairs(ids) do
        local mod = data.itemMods[name][id]
        if name == "Runes" then
            local slots = {}
            for slot in pairs(mod) do table.insert(slots, slot) end
            table.sort(slots)
            for _, slot in ipairs(slots) do addModLines(mod[slot]) end
        else
            addModLines(mod)
        end
    end
end
for _, essence in pairs(data.essences) do
    for _, modId in pairs(essence.mods or {}) do
        if data.itemMods.Item[modId] then addModLines(data.itemMods.Item[modId]) end
    end
end
local itemTypes = {}
for t in pairs(data.uniques) do table.insert(itemTypes, t) end
table.sort(itemTypes)
for _, t in ipairs(itemTypes) do
    for _, raw in ipairs(data.uniques[t]) do
        local ok, item = pcall(function() return new("Item", raw) end)
        if ok and item then
            for _, key in ipairs({ "enchantModLines", "runeModLines", "implicitModLines", "explicitModLines", "classRequirementModLines" }) do
                for _, modLine in ipairs(item[key] or {}) do
                    local line = modLine.line:gsub("\n", " ")
                    add(itemLib.applyRange(line, modLine.range or 0.5, modLine.valueScalar, modLine.corruptedRange))
                end
            end
        end
    end
end
local tree = main.tree[latestTreeVersion]
local nodeIds = {}
for id in pairs(tree.nodes) do table.insert(nodeIds, id) end
table.sort(nodeIds)
for _, id in ipairs(nodeIds) do
    for _, line in ipairs(tree.nodes[id].sd or {}) do add(line) end
end
local function addClusterText(t)
    for k, v in pairs(t) do
        if type(v) == "table" then
            if k == "enchant" or k == "stats" then
                for _, line in ipairs(v) do add(line) end
            end
            addClusterText(v)
        end
    end
end
addClusterText(LoadModule("Data/ClusterJewels"))
local cached = {}
for line in pairs(LoadModule("Data/ModCache")) do table.insert(cached, line) end
table.sort(cached)
for _, line in ipairs(cached) do add(line) end
return lines
"#;

const PARSE_LUA: &str = r#"
local function clean(s)
    return (s:gsub("function: [%w#]+", "<function>"))
end
local out = {}
for i, line in ipairs(__lines) do
    local ok, modList, extra = pcall(modLib.parseMod, line)
    local r = { extra = false, list = false, err = false }
    if not ok then
        r.err = tostring(modList)
    else
        r.extra = extra or false
        if modList then
            local mods = {}
            for j, m in ipairs(modList) do mods[j] = clean(modLib.formatMod(m)) end
            r.list = mods
            r.holes = table.maxn(modList) ~= #mods
        end
    end
    out[i] = r
end
return out
"#;

#[derive(Debug, PartialEq)]
enum Outcome {
    Parsed {
        mods: Option<Vec<String>>,
        extra: Option<String>,
    },
    Error,
}

#[test]
fn parse_mod_matches_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let corpus: Vec<String> =
        serde_json::from_value(oracle.eval_json(CORPUS_LUA).expect("corpus")).expect("lines");
    assert!(corpus.len() > 10_000, "corpus too small: {}", corpus.len());
    let exceptions: BTreeSet<&str> = KNOWN_EXCEPTIONS.iter().map(|(l, _)| *l).collect();

    let mut mismatches = Vec::new();
    let mut matched = 0;
    let mut stats = Stats::default();
    for batch in corpus.chunks(BATCH) {
        let expected = lua_outcomes(&oracle, batch);
        for (line, want) in batch.iter().zip(expected) {
            let got = rust_outcome(line);
            stats.count(&want);
            if got == want {
                matched += 1;
            } else if !exceptions.contains(line.as_str()) {
                mismatches.push(format!("line: {line:?}\n  lua:  {want:?}\n  rust: {got:?}"));
            }
        }
    }
    let stale: Vec<_> = exceptions
        .iter()
        .filter(|l| !corpus.iter().any(|c| c == *l))
        .collect();
    assert!(
        stale.is_empty(),
        "known exceptions not in the corpus: {stale:?}"
    );
    println!(
        "{} lines, {matched} match, {} mismatch; lua outcomes: {stats:?}",
        corpus.len(),
        mismatches.len()
    );
    assert!(
        mismatches.is_empty(),
        "{} of {} lines differ; first {}:\n{}",
        mismatches.len(),
        corpus.len(),
        mismatches.len().min(40),
        mismatches[..mismatches.len().min(40)].join("\n")
    );
}

/// How the Lua side classified the corpus, to show the comparison is not vacuous.
#[derive(Debug, Default)]
struct Stats {
    parsed: usize,
    mods: usize,
    with_extra: usize,
    unparsed: usize,
    errors: usize,
}

impl Stats {
    fn count(&mut self, o: &Outcome) {
        match o {
            Outcome::Error => self.errors += 1,
            Outcome::Parsed { mods: None, .. } => self.unparsed += 1,
            Outcome::Parsed {
                mods: Some(m),
                extra,
            } => {
                self.mods += m.len();
                if extra.is_some() {
                    self.with_extra += 1;
                } else {
                    self.parsed += 1;
                }
            }
        }
    }
}

fn lua_outcomes(oracle: &Oracle, lines: &[String]) -> Vec<Outcome> {
    let lua = oracle.lua();
    lua.globals()
        .set(
            "__lines",
            lua.create_sequence_from(lines.iter().cloned()).unwrap(),
        )
        .unwrap();
    let Json::Array(results) = oracle.eval_json(PARSE_LUA).expect("parse batch") else {
        panic!("expected an array of results");
    };
    results.into_iter().map(lua_outcome).collect()
}

fn lua_outcome(r: Json) -> Outcome {
    if r["err"].is_string() {
        return Outcome::Error;
    }
    assert!(
        r["holes"] != Json::Bool(true),
        "Lua mod list with holes: {r}"
    );
    let mods = match &r["list"] {
        Json::Bool(false) => None,
        Json::Array(items) => Some(
            items
                .iter()
                .map(|m| m.as_str().unwrap().to_string())
                .collect(),
        ),
        Json::Object(o) if o.is_empty() => Some(Vec::new()),
        other => panic!("unexpected list {other}"),
    };
    let extra = r["extra"].as_str().map(str::to_string);
    Outcome::Parsed { mods, extra }
}

fn rust_outcome(line: &str) -> Outcome {
    match catch_unwind(AssertUnwindSafe(|| parse_mod(line, false))) {
        Ok((mods, extra)) => Outcome::Parsed {
            mods: mods.map(|m| m.iter().map(format_normalised).collect()),
            extra,
        },
        Err(_) => Outcome::Error,
    }
}

/// Formats like Lua, with the closure descriptors of radius jewel functions shown
/// the way the Lua side shows its function values after cleaning.
fn format_normalised(m: &Mod) -> String {
    let mut m = m.clone();
    normalise_value(&mut m.value);
    let s = format_mod(&m);
    lp::replace(&s, "function: [%w#]+", "<function>")
}

fn normalise_value(v: &mut Value) {
    match v {
        Value::Table(t) => {
            if t.map.contains_key("jewelFunc") {
                *v = Value::from("<function>");
                return;
            }
            t.seq.iter_mut().for_each(normalise_value);
            t.map.values_mut().for_each(normalise_value);
        }
        Value::Mod(m) => normalise_value(&mut m.value),
        _ => {}
    }
}
