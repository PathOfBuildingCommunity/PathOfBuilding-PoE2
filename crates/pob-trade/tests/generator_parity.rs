//! The weighted searches of `TradeQueryGenerator` against the Lua for builds generated in
//! the Lua UI: every weighted trade stat, the minimum weight and the query table.

#[path = "../../pob-engine/tests/common/mod.rs"]
mod common;

use std::collections::BTreeMap;

use pob_items::ItemContext;
use pob_oracle::Oracle;
use pob_trade::generator::{BuildCalc, GeneratorJob, ModFilter, QueryOptions, QuerySlot};
use pob_trade::stats::default_weights;
use serde_json::{Value as Json, json};

/// Relative tolerance for weights: both sides run the same calculations, but float
/// summation order differs.
const TOLERANCE: f64 = 1e-6;

const LUA_RUN: &str = r#"
local dkjson = require "dkjson"
local input = dkjson.decode(__trade_input)
local items = build.itemsTab
local slot
if input.socket then
    for nodeId, socket in pairs(items.sockets) do
        if socket.selItemId ~= 0 and (not slot or nodeId < slot.nodeId) then slot = socket end
    end
else
    slot = items.slots[input.slot]
end
local gen = new("TradeQueryGenerator"):TradeQueryGenerator(items.tradeQuery)
gen.tradeTypeIndex = input.tradeTypeIndex
local result = { }
gen.requesterCallback = function(_, query, err) result.query = query; result.err = err end
local options = input.options
options.statWeights = {
    { label = "Full DPS", stat = "FullDPS", weightMult = 1.0 },
    { label = "Effective Hit Pool", stat = "TotalEHP", weightMult = 0.5 },
}
gen:StartQuery(slot, options)
local co = gen.calcContext.co
while coroutine.status(co) ~= "dead" do
    local ok, err = coroutine.resume(co, gen)
    if not ok then error(err) end
end
gen.calcContext.co = nil
gen:FinishQuery()
result.slotName = slot.slotName
result.weights = gen.modWeights
return dkjson.encode(result)
"#;

struct SlotCase {
    build: &'static str,
    slot: &'static str,
    options: Json,
}

fn slot_cases() -> Vec<SlotCase> {
    let plain = || json!({ "includeCorrupted": true, "includeMirrored": true });
    vec![
        SlotCase { build: "spell caster", slot: "Ring 1", options: plain() },
        SlotCase { build: "spell caster", slot: "Body Armour", options: json!({ "includeCorrupted": false, "includeMirrored": false, "maxLevel": 70, "sockets": 2 }) },
        SlotCase { build: "spell caster", slot: "Weapon 1", options: json!({ "includeCorrupted": true, "includeMirrored": true, "includeRunes": true, "maxPrice": 5, "maxPriceType": "divine" }) },
        SlotCase { build: "bow attacks", slot: "Gloves", options: plain() },
        SlotCase { build: "bow attacks", slot: "Amulet", options: json!({ "includeCorrupted": true, "includeMirrored": false }) },
        SlotCase { build: "minions", slot: "Helmet", options: plain() },
        SlotCase { build: "two hand mace", slot: "Belt", options: plain() },
        SlotCase { build: "uniques and jewels", slot: "<socket>", options: json!({ "includeCorrupted": true, "includeMirrored": true, "jewelType": "Base" }) },
        SlotCase { build: "uniques and jewels", slot: "<socket>", options: json!({ "includeCorrupted": false, "includeMirrored": true, "jewelType": "Radius" }) },
    ]
}

#[test]
fn generated_queries_match_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("booting the Lua oracle");
    common::prepare(&oracle);
    let cases = common::cases(&oracle);
    let mut failures = Vec::new();
    let mut current = String::new();
    let mut xml = String::new();
    for case in slot_cases() {
        if current != case.build {
            let build = cases.iter().find(|c| c.name == case.build).expect("build case");
            xml = common::lua_build_xml(&oracle, build);
            current = case.build.to_string();
        }
        let label = format!("{} / {} {}", case.build, case.slot, case.options);
        let lua = lua_query(&oracle, &case);
        let rust = rust_query(&xml, lua["slotName"].as_str().expect("slot name"), &case.options);
        let diffs = compare(&lua, &rust);
        let count = lua["weights"].as_array().map_or(0, Vec::len);
        assert!(count > 0 || case.slot == "<socket>", "{label}: Lua weighted nothing");
        eprintln!("{label}: {count} weighted stats, {} differences", diffs.len());
        if !diffs.is_empty() {
            failures.push(format!("{label}:\n  {}", diffs.join("\n  ")));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

fn lua_query(oracle: &Oracle, case: &SlotCase) -> Json {
    let input = json!({ "slot": case.slot, "socket": case.slot == "<socket>", "options": case.options, "tradeTypeIndex": 2 });
    oracle.lua().globals().set("__trade_input", input.to_string()).expect("set input");
    let text: String = oracle.lua().load(LUA_RUN).eval().expect("Lua generates the query");
    serde_json::from_str(&text).expect("Lua result JSON")
}

fn rust_query(xml: &str, slot_name: &str, options: &Json) -> Json {
    let build = pob_engine::load_build(xml).expect("Rust loads the build");
    let calc = BuildCalc::new(&build, ItemContext::new(&pob_engine::parse_item_line));
    let slot = QuerySlot { slot_name: slot_name.to_string(), item: calc.slot_item(slot_name) };
    let num = |k: &str| options[k].as_f64();
    let options = QueryOptions {
        stat_weights: default_weights(),
        include_corrupted: options["includeCorrupted"].as_bool().unwrap_or(false),
        include_mirrored: options["includeMirrored"].as_bool().unwrap_or(false),
        include_runes: options["includeRunes"].as_bool().unwrap_or(false),
        jewel_type: options["jewelType"].as_str().map(str::to_string),
        max_price: num("maxPrice"),
        max_price_type: options["maxPriceType"].as_str().map(str::to_string),
        max_level: num("maxLevel"),
        sockets: num("sockets"),
        required_mods: Vec::<ModFilter>::new(),
        trade_type_index: 2,
        ..Default::default()
    };
    let job = GeneratorJob::start(Box::new(calc), Some(slot), options).expect("searchable slot");
    let done = job.run();
    let weights: Vec<Json> =
        done.weights.iter().map(|w| json!({ "tradeModId": w.trade_mod_id, "weight": w.weight, "meanStatDiff": w.mean_stat_diff })).collect();
    json!({ "query": done.query, "err": done.error, "weights": weights })
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= TOLERANCE * a.abs().max(b.abs()).max(1.0)
}

fn compare(lua: &Json, rust: &Json) -> Vec<String> {
    let mut diffs = Vec::new();
    let weights = |v: &Json| -> BTreeMap<String, (f64, f64)> {
        v["weights"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|w| (w["tradeModId"].as_str().unwrap_or_default().to_string(), (w["weight"].as_f64().unwrap_or(f64::NAN), w["meanStatDiff"].as_f64().unwrap_or(f64::NAN))))
            .collect()
    };
    let (lw, rw) = (weights(lua), weights(rust));
    for (id, l) in &lw {
        match rw.get(id) {
            None => diffs.push(format!("{id}: weight {} (mean {}) only in Lua", l.0, l.1)),
            Some(r) if !close(l.0, r.0) || !close(l.1, r.1) => diffs.push(format!("{id}: lua weight {} mean {}, rust weight {} mean {}", l.0, l.1, r.0, r.1)),
            _ => {}
        }
    }
    for (id, r) in &rw {
        if !lw.contains_key(id) {
            diffs.push(format!("{id}: weight {} (mean {}) only in Rust", r.0, r.1));
        }
    }
    if lua["err"] != rust["err"] && !(lua["err"].is_null() && rust["err"].is_null()) {
        diffs.push(format!("error: lua {} rust {}", lua["err"], rust["err"]));
    }
    let (lq, rq) = (&lua["query"], &rust["query"]);
    let lmin = lq["stats"][0]["value"]["min"].as_f64().unwrap_or(f64::NAN);
    let rmin = rq["stats"][0]["value"]["min"].as_f64().unwrap_or(f64::NAN);
    if !close(lmin, rmin) {
        diffs.push(format!("minimum weight: lua {lmin} rust {rmin}"));
    }
    let filter_ids = |q: &Json| -> Vec<String> { q["stats"][0]["filters"].as_array().into_iter().flatten().filter_map(|f| f["id"].as_str().map(str::to_string)).collect() };
    let (lf, rf) = (filter_ids(lq), filter_ids(rq));
    if lf.len() != rf.len() {
        diffs.push(format!("weighted filters: lua {} rust {}", lf.len(), rf.len()));
    } else if lf != rf {
        // Stats with the same effect tie, and the Lua sort is not stable.
        let mean = |id: &str| lw.get(id).map_or(f64::NAN, |w| w.1);
        for (l, r) in lf.iter().zip(&rf) {
            if l != r && !close(mean(l), mean(r)) {
                diffs.push(format!("weighted filter order: lua {l} rust {r}"));
                break;
            }
        }
    }
    let strip = |q: &Json| {
        let mut q = q.clone();
        if let Some(stats) = q.get_mut("stats").and_then(Json::as_array_mut) {
            stats[0]["filters"] = json!([]);
            stats[0]["value"] = json!({});
        }
        normalise_empty(&mut q);
        q
    };
    let (ls, rs) = (strip(lq), strip(rq));
    if ls != rs {
        diffs.push(format!("query: lua {ls}\n  rust {rs}"));
    }
    diffs
}

/// dkjson writes empty tables as arrays.
fn normalise_empty(v: &mut Json) {
    match v {
        Json::Object(map) if map.is_empty() => *v = json!([]),
        Json::Object(map) => map.values_mut().for_each(normalise_empty),
        Json::Array(list) => list.iter_mut().for_each(normalise_empty),
        _ => {}
    }
}
