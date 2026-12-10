//! `tradeHelpers.findTradeHash` against the Lua on mod lines from the item, jewel and
//! corruption mod tables (ranges rolled at their minimum, maximum and midpoint).

use pob_oracle::Oracle;
use pob_trade::trade_hash::{find_trade_hash, hash_stats, murmur_hash2};
use serde_json::{Value as Json, json};

const LUA_RUN: &str = r#"
local dkjson = require "dkjson"
local tradeHelpers = LoadModule("Classes/TradeHelpers")
local lines = dkjson.decode(__trade_lines)
local out = { }
for i, line in ipairs(lines) do
    local hashes, value, negate = tradeHelpers.findTradeHash(line)
    out[i] = { hashes = hashes, value = value or dkjson.null, negate = not not negate }
end
local stats = { }
for i, list in ipairs(dkjson.decode(__trade_stats)) do
    stats[i] = HashStats(list)
end
return dkjson.encode({ lines = out, stats = stats, murmur = murmurHash2("hello world", 0x1234) })
"#;

/// Every 7th mod line of the tables, each roll (min, max, midpoint) of its ranges.
fn sample_lines() -> Vec<String> {
    let dir = pob_data::GameData::default_dir();
    let mut lines = Vec::new();
    for file in ["mods/item.json", "mods/jewel.json", "mods/corrupted.json"] {
        let text = std::fs::read_to_string(dir.join(file)).unwrap();
        let mods: serde_json::Map<String, Json> = serde_json::from_str(&text).unwrap();
        for m in mods.values().step_by(7) {
            for line in m["[]"].as_array().into_iter().flatten().filter_map(Json::as_str) {
                for roll in [0.0, 1.0, 0.5] {
                    lines.push(rolled(line, roll));
                }
            }
        }
    }
    lines.extend(
        [
            "Notable Passive Skills in Radius also grant 10% increased Damage",
            "Small Passive Skills in Radius also grant +5 to Strength",
            "Adds 3 to 7 Fire Damage to Attacks",
            "10% reduced Mana Cost of Skills",
            "+12% to all Elemental Resistances",
            "Has no stat description at all",
        ]
        .map(String::from),
    );
    lines.sort();
    lines.dedup();
    lines
}

fn rolled(line: &str, roll: f64) -> String {
    pob_lua_pattern::replace_with(line, "%((%-?[%d%.]+)%-(%-?[%d%.]+)%)", |c| {
        let (min, max): (f64, f64) = (c.str(0).parse().ok()?, c.str(1).parse().ok()?);
        Some(pob_core::lua_fmt::num_to_string((min + (max - min) * roll).round()))
    })
}

#[test]
fn trade_hashes_match_lua() {
    let lines = sample_lines();
    let stat_lists = json!([["base_maximum_life"], ["local_minimum_added_fire_damage", "local_maximum_added_fire_damage"], ["%_chance_to_gain_power_charge_on_placing_a_totem"]]);
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let globals = oracle.lua().globals();
    globals.set("__trade_lines", serde_json::to_string(&lines).unwrap()).unwrap();
    globals.set("__trade_stats", stat_lists.to_string()).unwrap();
    let encoded: String = oracle.lua().load(LUA_RUN).eval().expect("lua findTradeHash");
    let lua: Json = serde_json::from_str(&encoded).unwrap();

    assert_eq!(lua["murmur"].as_f64(), Some(f64::from(murmur_hash2(b"hello world", 0x1234))));
    for (i, list) in stat_lists.as_array().unwrap().iter().enumerate() {
        let stats: Vec<String> = serde_json::from_value(list.clone()).unwrap();
        assert_eq!(lua["stats"][i].as_f64(), Some(f64::from(hash_stats(&stats, None))), "{stats:?}");
    }
    let mut matched = 0;
    for (line, expected) in lines.iter().zip(lua["lines"].as_array().unwrap()) {
        let rust = find_trade_hash(line);
        let hashes: Vec<f64> = expected["hashes"].as_array().map(|a| a.iter().filter_map(Json::as_f64).collect()).unwrap_or_default();
        assert_eq!(rust.hashes.iter().map(|h| f64::from(*h)).collect::<Vec<_>>(), hashes, "hashes of {line:?}");
        assert_eq!(rust.value, expected["value"].as_f64(), "value of {line:?}");
        if !hashes.is_empty() {
            assert_eq!(rust.negate, expected["negate"].as_bool().unwrap(), "negate of {line:?}");
            matched += 1;
        }
    }
    assert!(matched * 2 > lines.len(), "only {matched} of {} lines matched a stat", lines.len());
}
