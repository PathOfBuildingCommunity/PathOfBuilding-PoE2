//! Shared fixtures: the Lua oracle, an oracle-backed stat parser and the Rust tree.

#![allow(dead_code)]

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use pob_core::{Mod, Value};
use pob_data::GameData;
use pob_oracle::Oracle;
use pob_oracle::mlua::Function;
use pob_tree::{PassiveSpec, PassiveTree, SpecContext, StatParser};

/// `treeVersionList` of `GameVersions.lua`; the last entry is `latestTreeVersion`.
pub const TREE_VERSIONS: [&str; 5] = ["0_1", "0_2", "0_3", "0_4", "0_5"];
pub const LATEST_TREE_VERSION: &str = TREE_VERSIONS[TREE_VERSIONS.len() - 1];

pub struct Fixture {
    pub oracle: Arc<Oracle>,
    pub tree: Arc<PassiveTree>,
    pub ctx: SpecContext,
    parser: Arc<dyn StatParser>,
}

impl Fixture {
    pub fn new() -> Self {
        Self::for_version(LATEST_TREE_VERSION)
    }

    /// Lua's `build.spec` becomes a fresh spec of `version`, so `build.spec.tree` is that tree.
    pub fn for_version(version: &str) -> Self {
        let oracle = Arc::new(Oracle::boot(&Oracle::repo_root()).unwrap());
        oracle
            .exec(
                r#"
                __pt_dump = dofile("../crates/pob-oracle/lua/dump_data.lua")
                function __pt_parse(line)
                    local list, extra = modLib.parseMod(line)
                    return __pt_dump.toJSON({ list = list or false, extra = extra or false })
                end
                function __pt_json(v) return __pt_dump.toJSON(v) end
                "#,
            )
            .unwrap();
        if version != LATEST_TREE_VERSION {
            oracle.exec(&format!(r#"build.spec = new("PassiveSpec"):PassiveSpec(build, "{version}")"#)).unwrap();
        }
        let parser: Arc<dyn StatParser> = Arc::new(LuaParser { oracle: oracle.clone(), cache: Mutex::new(HashMap::new()) });
        let tree = load_tree(version, parser.as_ref());
        Self { oracle, tree, ctx: SpecContext::new(parser.clone()), parser }
    }

    pub fn spec(&self) -> PassiveSpec {
        PassiveSpec::new(self.tree.clone(), self.ctx.clone())
    }

    /// Another tree version, with stats parsed by the same oracle.
    pub fn tree(&self, version: &str) -> Arc<PassiveTree> {
        load_tree(version, self.parser.as_ref())
    }

    /// Evaluates a Lua chunk whose result is encoded with the data dumper (stable for mixed tables).
    pub fn lua(&self, code: &str) -> serde_json::Value {
        let wrapped = format!("return __pt_json((function() {code} end)())");
        let s = self.oracle.eval_json(&wrapped).unwrap();
        serde_json::from_str(s.as_str().expect("json string")).unwrap()
    }

    pub fn exec(&self, code: &str) {
        self.oracle.exec(code).unwrap();
    }
}

fn load_tree(version: &str, parser: &dyn StatParser) -> Arc<PassiveTree> {
    Arc::new(PassiveTree::load(version, &GameData::load_default().unwrap(), parser).unwrap())
}

/// `modLib.parseMod` evaluated in the oracle, cached per line.
struct LuaParser {
    oracle: Arc<Oracle>,
    cache: Mutex<HashMap<String, (Option<Vec<Mod>>, Option<String>)>>,
}

impl StatParser for LuaParser {
    fn parse(&self, line: &str) -> (Option<Vec<Mod>>, Option<String>) {
        if let Some(hit) = self.cache.lock().unwrap().get(line) {
            return hit.clone();
        }
        let f: Function = self.oracle.lua().globals().get("__pt_parse").unwrap();
        let json: String = f.call(line).unwrap();
        let v: Value = serde_json::from_str(&json).unwrap();
        let list = match v.get("list") {
            Value::Table(t) => Some(t.seq.iter().filter_map(|m| m.as_mod().cloned()).collect()),
            _ => None,
        };
        let extra = v.get("extra").as_str().map(str::to_string);
        let out = (list, extra);
        self.cache.lock().unwrap().insert(line.to_string(), out.clone());
        out
    }
}

/// A JSON array, accepting `{}` (an empty Lua table) as empty.
pub fn list(v: &serde_json::Value) -> Vec<serde_json::Value> {
    match v {
        serde_json::Value::Array(a) => a.clone(),
        _ => Vec::new(),
    }
}

pub fn ids(v: &serde_json::Value) -> Vec<u32> {
    let mut out: Vec<u32> = list(v).iter().map(|x| x.as_u64().unwrap() as u32).collect();
    out.sort_unstable();
    out
}

pub fn strings(v: &serde_json::Value) -> Vec<String> {
    list(v).iter().map(|x| x.as_str().unwrap().to_string()).collect()
}

/// Deterministic xorshift for picking test targets.
pub struct Rng(pub u64);

impl Rng {
    pub fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}
