//! `TradeQueryGenerator:InitMods` on a saved copy of the trade site's stat list: the Rust
//! rebuild against the Lua's, with the Lua's download and file writes stubbed.

use pob_oracle::Oracle;
use pob_trade::data::{QUERY_MODS_FILE, QueryMods, TRADE_STATS_FILE, query_mods, trade_stats};
use pob_trade::init_mods::{STATS_URL, generate, init_mods, parse_stats};
use pob_trade::transport::{HttpRequest, HttpResponse, Transport};
use serde_json::Value as Json;

/// Every 4th entry of each category in reverse order, plus an entry with an option list.
const FIXTURE: &str = include_str!("fixtures/trade_stats.json");

/// Builds the generator with `curl.easy` replaying the fixture and the two data files
/// written to memory instead of `src/Data`.
const LUA_RUN: &str = r#"
local dkjson = require "dkjson"
local body = __trade_stats
local stubCurl = {
    easy = function()
        local easy = { }
        function easy:setopt_url(url) __stats_url = url end
        function easy:setopt_useragent() end
        function easy:setopt_writefunction(fn) self.write = fn end
        function easy:perform() self.write(body) return true end
        function easy:close() end
        return easy
    end,
}
local realRequire = require
require = function(name)
    if name == "lcurl.safe" then return stubCurl end
    return realRequire(name)
end
local written = { }
local realOpen = io.open
io.open = function(path, mode)
    if path == "Data/QueryMods.lua" or path == "./Data/TradeSiteStats.lua" then
        if mode == "r" then return nil end
        return { write = function(_, text) written[path] = text end, close = function() return true end }
    end
    return realOpen(path, mode)
end
-- The generator matches against `require("Data.TradeSiteStats")`, which reads the file
-- InitMods just wrote.
package.loaded["Data.TradeSiteStats"] = nil
package.preload["Data.TradeSiteStats"] = function() return assert(load(written["./Data/TradeSiteStats.lua"]))() end
-- A base implicit line can be the first line of several exclusive mods; the Lua takes the
-- first `pairs` finds, the Rust the first by name.
local realPairs = pairs
pairs = function(t)
    if t == data.itemMods.Exclusive then return pairsSortByKey(t) end
    return realPairs(t)
end
local ok, gen = pcall(function() return new("TradeQueryGenerator"):TradeQueryGenerator({ }) end)
pairs = realPairs
io.open = realOpen
require = realRequire
if not ok then error(gen) end
return dkjson.encode({ url = __stats_url, modData = gen.modData, wroteMods = written["Data/QueryMods.lua"] ~= nil, wroteStats = written["./Data/TradeSiteStats.lua"] ~= nil })
"#;

struct FixtureTransport {
    requests: Vec<String>,
}

impl Transport for FixtureTransport {
    fn send(&mut self, request: &HttpRequest) -> HttpResponse {
        self.requests.push(request.url.clone());
        HttpResponse { header: "HTTP/1.1 200 OK".into(), body: FIXTURE.to_string(), error: None }
    }
}

#[test]
fn init_mods_matches_lua() {
    let stats = parse_stats(FIXTURE).expect("fixture parses");
    let rust = generate(&stats, pob_data::global());

    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    oracle.lua().globals().set("__trade_stats", FIXTURE).unwrap();
    let encoded: String = oracle.lua().load(LUA_RUN).eval().expect("lua InitMods");
    let lua: Json = serde_json::from_str(&encoded).unwrap();
    assert_eq!(lua["url"], STATS_URL);
    assert_eq!((lua["wroteMods"].as_bool(), lua["wroteStats"].as_bool()), (Some(true), Some(true)));

    let lua_mods = without_options(lua["modData"].clone());
    let rust_mods = serde_json::to_value(&rust).unwrap();
    let mut diffs = Vec::new();
    compare(&lua_mods, &rust_mods, String::new(), &mut diffs);
    assert!(diffs.is_empty(), "{} differences, first: {:#?}", diffs.len(), &diffs[..diffs.len().min(20)]);
    let counts: Vec<(String, usize)> = rust.iter().map(|(kind, mods)| (kind.clone(), mods.len())).collect();
    assert!(rust["Explicit"].len() > 100 && rust["Implicit"].len() > 10 && rust["Rune"].len() > 10, "{counts:?}");
}

#[test]
fn init_mods_writes_and_installs_the_rebuild() {
    let dir = std::env::temp_dir().join(format!("pob-trade-init-mods-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut transport = FixtureTransport { requests: Vec::new() };

    init_mods(&mut transport, &dir, false).unwrap();
    assert!(transport.requests.is_empty(), "the shipped table is kept unless asked to refresh");

    init_mods(&mut transport, &dir, true).unwrap();
    assert_eq!(transport.requests, [STATS_URL]);
    let stats = parse_stats(FIXTURE).unwrap();
    assert!(stats.iter().all(|c| c.entries.windows(2).all(|w| (&w[0].text, &w[0].id) <= (&w[1].text, &w[1].id))));
    assert_eq!(trade_stats(), stats.as_slice());
    let expected = generate(&stats, pob_data::global());
    assert_eq!(query_mods(), &expected);
    let written: QueryMods = serde_json::from_str(&std::fs::read_to_string(dir.join(QUERY_MODS_FILE)).unwrap()).unwrap();
    assert_eq!(written, expected);
    assert!(dir.join(TRADE_STATS_FILE).is_file());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn api_errors_are_reported() {
    let err = parse_stats(r#"{"error":{"code":1,"message":"Resource not found"}}"#).unwrap_err();
    assert_eq!(err.to_string(), "Error received from api/trade2/data/stats: Resource not found");
}

/// The Lua keeps the whole API entry as `tradeMod`; the Rust only what searches use.
fn without_options(mut mods: Json) -> Json {
    for entry in mods.as_object_mut().into_iter().flat_map(|m| m.values_mut()).flat_map(|t| t.as_object_mut()).flat_map(|t| t.values_mut()) {
        if let Some(trade_mod) = entry.get_mut("tradeMod").and_then(Json::as_object_mut) {
            trade_mod.remove("option");
        }
    }
    mods
}

/// dkjson writes empty tables as arrays; numbers compare by value.
fn compare(lua: &Json, rust: &Json, path: String, diffs: &mut Vec<String>) {
    match (lua, rust) {
        (Json::Array(a), Json::Object(o)) if a.is_empty() && o.is_empty() => {}
        (Json::Object(a), Json::Object(b)) => {
            for key in a.keys().chain(b.keys().filter(|k| !a.contains_key(*k))) {
                compare(a.get(key).unwrap_or(&Json::Null), b.get(key).unwrap_or(&Json::Null), format!("{path}/{key}"), diffs);
            }
        }
        (Json::Number(a), Json::Number(b)) if a.as_f64() == b.as_f64() => {}
        _ if lua == rust => {}
        _ => diffs.push(format!("{path}: lua {lua} rust {rust}")),
    }
}
