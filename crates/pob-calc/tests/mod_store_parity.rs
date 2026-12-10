//! Randomised ModDB/ModList scenarios evaluated by both the Rust store and the Lua one.

use std::collections::HashMap;
use std::rc::Rc;

use pob_calc::{ModCfg, ModStore, StoreRef};
use pob_core::lua_fmt::format_g;
use pob_core::modifier::format_value;
use pob_core::{Mod, ModTag, ModType, SkillType, TagType, Value};
use pob_oracle::Oracle;
use serde_json::{Value as Json, json};

const SCENARIOS: usize = 400;
const QUERIES: usize = 25;
const NAMES: &[&str] = &["Life", "Damage", "Speed", "Armour", "Multiplier:Rage", "Condition:Moving", "Multiplier:Charge"];
const VARS: &[&str] = &["Rage", "Charge", "Moving", "Hit", "Low"];
const SOURCES: &[&str] = &["Item:1:Ring", "Tree:123", "Skill:Fireball", "Base", "Config"];
const SKILLS: &[&str] = &["Fireball", "Spark", "Ice Nova", "Fire"];
const SLOTS: &[&str] = &["Weapon 1", "Ring 1", "Body Armour"];

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn chance(&mut self, pct: u64) -> bool {
        self.next() % 100 < pct
    }
    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.below(items.len())]
    }
    fn num(&mut self) -> f64 {
        let n = self.below(41) as f64 - 10.0;
        if self.chance(25) { n + 0.5 } else { n }
    }
}

/// Tags that do arithmetic on the value; Lua errors when applying them to flags, and
/// `Limit`/`DistanceRamp` also error on table values.
fn tag_allowed(kind: usize, ty: ModType) -> bool {
    match ty {
        ModType::Flag => !matches!(kind, 1 | 3 | 10 | 11),
        ModType::List => !matches!(kind, 3 | 10),
        _ => true,
    }
}

fn random_tag(r: &mut Rng, ty: ModType) -> ModTag {
    let mut kind = r.below(13);
    while !tag_allowed(kind, ty) {
        kind = r.below(13);
    }
    let mut tag = match kind {
        0 => {
            let t = ModTag::new(TagType::Condition);
            let t = if r.chance(30) { t.with("varList", Value::list([r.pick(VARS), r.pick(VARS)])) } else { t.with("var", r.pick(VARS)) };
            if r.chance(30) { t.with("neg", true) } else { t }
        }
        1 => {
            let mut t = ModTag::new(TagType::Multiplier).with("var", r.pick(VARS));
            if r.chance(40) {
                t.set("div", (r.below(4) + 1) as f64);
            }
            if r.chance(30) {
                t.set("limit", (r.below(10) + 1) as f64);
                if r.chance(40) {
                    t.set("limitTotal", true);
                }
            }
            if r.chance(20) {
                t.set("base", r.num());
            }
            if r.chance(10) {
                t.set("invert", true);
            }
            if ty != ModType::List && r.chance(20) {
                t.set("globalLimit", 15.0);
                t.set("globalLimitKey", "key");
            }
            t
        }
        2 => {
            let t = ModTag::new(TagType::MultiplierThreshold).with("var", r.pick(VARS)).with("threshold", r.below(5) as f64);
            match r.below(3) {
                0 => t.with("upper", true),
                1 => t.with("equals", true),
                _ => t,
            }
        }
        3 => ModTag::new(TagType::Limit).with("limit", (r.below(10) + 1) as f64).with("neg", r.chance(30)),
        4 => {
            let t = ModTag::new(TagType::SkillName).with("skillName", r.pick(SKILLS));
            let t = if r.chance(30) { t.with("partialMatch", true) } else { t };
            if r.chance(20) { t.with("neg", true) } else { t }
        }
        5 => ModTag::new(TagType::SkillType).with("skillType", (r.below(4) + 1) as f64).with("neg", r.chance(20)),
        6 => ModTag::new(TagType::SlotName).with("slotName", r.pick(SLOTS)).with("neg", r.chance(20)),
        7 => ModTag::new(TagType::ModFlagOr).with("modFlags", (1u64 << r.below(4)) as f64),
        8 => ModTag::new(TagType::KeywordFlagAnd).with("keywordFlags", (1u64 << r.below(4)) as f64),
        9 => ModTag::new(TagType::SkillPart).with("skillPart", (r.below(3) + 1) as f64),
        10 => {
            let ramp = Value::list([Value::list([0.0, 1.0]), Value::list([20.0, 0.5]), Value::list([40.0, 0.0])]);
            ModTag::new(TagType::DistanceRamp).with("ramp", ramp)
        }
        11 => {
            let mut t = ModTag::new(TagType::PerStat).with("stat", r.pick(&["Str", "Dex"]));
            if r.chance(50) {
                t.set("div", (r.below(10) + 1) as f64);
            }
            if r.chance(30) {
                t.set("limit", (r.below(10) + 1) as f64);
            }
            t
        }
        _ => ModTag::new(TagType::StatThreshold).with("stat", r.pick(&["Str", "Dex"])).with("threshold", (r.below(40)) as f64).with("upper", r.chance(30)),
    };
    if tag.get("neg") == &Value::Bool(false) {
        tag.fields.retain(|(k, _)| k != "neg");
    }
    tag
}

fn random_mod(r: &mut Rng) -> Mod {
    let ty = [ModType::Base, ModType::Inc, ModType::More, ModType::Flag, ModType::Override, ModType::List, ModType::Max][r.below(7)];
    let value = match ty {
        ModType::Flag => Value::Bool(true),
        ModType::List => Value::Table(Box::new(pob_core::Table::new().with("key", "k").with("value", r.num()))),
        _ => Value::Num(r.num()),
    };
    let mut m = Mod::new(r.pick(NAMES), ty, value).with_source(r.pick(SOURCES));
    m.flags = if r.chance(30) { 1 << r.below(4) } else { 0 };
    m.keyword_flags = if r.chance(30) { 1 << r.below(4) } else { 0 };
    // Tagged multiplier/condition mods could reference themselves and recurse forever.
    let self_referential = m.name.contains(':');
    for _ in 0..r.below(3) {
        if !self_referential {
            m.tags.push(random_tag(r, ty));
        }
    }
    m
}

struct StoreSpec {
    db: bool,
    mods: Vec<Mod>,
    conditions: Vec<(String, bool)>,
    multipliers: Vec<(String, f64)>,
}

fn random_cfg(r: &mut Rng) -> Option<Json> {
    if r.chance(15) {
        return None;
    }
    let mut cfg = serde_json::Map::new();
    if r.chance(50) {
        cfg.insert("flags".into(), json!(if r.chance(50) { 15 } else { r.below(16) }));
    }
    if r.chance(50) {
        cfg.insert("keywordFlags".into(), json!(if r.chance(50) { 15 } else { r.below(16) }));
    }
    if r.chance(15) {
        let src = r.pick(SOURCES);
        cfg.insert("source".into(), json!(src.split(':').next().unwrap()));
    }
    if r.chance(50) {
        cfg.insert("skillName".into(), json!(r.pick(SKILLS)));
    }
    if r.chance(50) {
        cfg.insert("skillTypes".into(), json!([r.below(4) + 1, r.below(4) + 1]));
    }
    if r.chance(40) {
        cfg.insert("slotName".into(), json!(r.pick(SLOTS)));
    }
    if r.chance(40) {
        cfg.insert("skillPart".into(), json!(r.below(3) + 1));
    }
    if r.chance(40) {
        cfg.insert("skillDist".into(), json!(r.below(50)));
    }
    if r.chance(30) {
        cfg.insert("skillCond".into(), json!({ r.pick(VARS): true }));
    }
    if r.chance(60) {
        cfg.insert("skillStats".into(), json!({ "Str": r.below(60), "Dex": r.below(60) }));
    }
    Some(Json::Object(cfg))
}

fn rust_cfg(j: &Option<Json>) -> Option<ModCfg> {
    let j = j.as_ref()?;
    let num = |k: &str| j.get(k).and_then(Json::as_f64);
    let s = |k: &str| j.get(k).and_then(Json::as_str).map(str::to_string);
    let map = |k: &str| -> HashMap<String, Json> { j.get(k).and_then(Json::as_object).map(|o| o.clone().into_iter().collect()).unwrap_or_default() };
    Some(ModCfg {
        flags: num("flags").unwrap_or(0.0) as u64,
        keyword_flags: num("keywordFlags").unwrap_or(0.0) as u64,
        source: s("source"),
        skill_name: s("skillName"),
        slot_name: s("slotName"),
        skill_part: num("skillPart"),
        skill_dist: num("skillDist"),
        skill_types: j
            .get("skillTypes")
            .and_then(Json::as_array)
            .map(|a| pob_calc::mod_store::skill_types(a.iter().filter_map(Json::as_u64).map(|n| SkillType(n as u16)))),
        skill_cond: pob_calc::mod_store::SkillCond::from_map(
            map("skillCond").into_iter().map(|(k, v)| (k, v.as_bool().unwrap_or(false))).collect(),
        ),
        skill_stats: j.get("skillStats").map(|_| {
            let out = pob_calc::model::Output::new_ref();
            for (k, v) in map("skillStats") {
                out.borrow_mut().set(k, v.as_f64().unwrap_or(0.0));
            }
            out
        }),
        ..Default::default()
    })
}

fn fmt(v: &Value) -> String {
    match v {
        Value::Num(n) => format_g(*n, 17),
        Value::Nil => "nil".into(),
        Value::Bool(b) => b.to_string(),
        other => format_value(other),
    }
}

fn run_rust(stores: &[StoreSpec], queries: &[Json]) -> Vec<String> {
    let mut chain: Option<StoreRef> = None;
    for spec in stores {
        let store = if spec.db { ModStore::new_db(chain.clone()) } else { ModStore::new_list(chain.clone()) };
        for m in &spec.mods {
            store.add_mod(Rc::new(m.clone()));
        }
        for (k, v) in &spec.conditions {
            store.set_condition(k.clone(), *v);
        }
        for (k, v) in &spec.multipliers {
            store.set_multiplier(k.clone(), *v);
        }
        chain = Some(store);
    }
    let top = chain.unwrap();
    queries
        .iter()
        .map(|q| {
            let cfg = rust_cfg(&q.get("cfg").cloned().filter(|c| !c.is_null()));
            let cfg = cfg.as_ref();
            let names: Vec<&str> = q["names"].as_array().unwrap().iter().map(|n| n.as_str().unwrap()).collect();
            let ty = q.get("type").and_then(Json::as_str).and_then(ModType::parse);
            match q["op"].as_str().unwrap() {
                "Sum" => format_g(top.sum(ty.unwrap(), cfg, &names), 17),
                "More" => format_g(top.more(cfg, &names), 17),
                "Flag" => top.flag(cfg, &names).to_string(),
                "Override" => fmt(&top.override_value(cfg, &names)),
                "List" => top.list(cfg, &names).iter().map(fmt).collect::<Vec<_>>().join(";"),
                "Tabulate" => top
                    .tabulate(ty, cfg, &names)
                    .iter()
                    .map(|r| format!("{}|{}|{}", fmt(&r.value), r.m.name, r.m.source.as_deref().unwrap_or("")))
                    .collect::<Vec<_>>()
                    .join(";"),
                "Max" => top.max(cfg, &names).map_or("nil".into(), |v| format_g(v, 17)),
                "HasMod" => top.has_mod(ty.unwrap(), cfg, &names).to_string(),
                "GetMultiplier" => format_g(top.get_multiplier(names[0], cfg, false), 17),
                "GetCondition" => top.get_condition(names[0], cfg, false).to_string(),
                op => panic!("unknown op {op}"),
            }
        })
        .collect()
}

const LUA_RUNNER: &str = r#"
local dkjson = require("dkjson")
local function toLua(v)
    if type(v) ~= "table" then return v end
    local t = {}
    for k, x in pairs(v) do
        if k == "[]" then
            for i, y in ipairs(x) do t[i] = toLua(y) end
        else
            t[tonumber(k) or k] = toLua(x)
        end
    end
    return t
end
local function fmt(v)
    if type(v) == "number" then return string.format("%.17g", v) end
    if v == nil then return "nil" end
    if type(v) == "boolean" then return tostring(v) end
    return modLib.formatValue(v)
end
function __runScenario(json)
    local sc = dkjson.decode(json)
    local top
    for _, spec in ipairs(sc.stores) do
        local store = spec.db and new("ModDB"):ModDB(top) or new("ModList"):ModList(top)
        for _, m in ipairs(spec.mods) do store:AddMod(toLua(m)) end
        for k, v in pairs(spec.conditions) do store.conditions[k] = v end
        for k, v in pairs(spec.multipliers) do store.multipliers[k] = v end
        top = store
    end
    local out = {}
    for i, q in ipairs(sc.queries) do
        local cfg = q.cfg
        if cfg == dkjson.null then cfg = nil end
        if cfg and cfg.skillTypes then
            local set = {}
            for _, t in ipairs(cfg.skillTypes) do set[t] = true end
            cfg.skillTypes = set
        end
        local n = q.names
        local res
        if q.op == "Sum" then res = fmt(top:Sum(q.type, cfg, unpack(n)))
        elseif q.op == "More" then res = fmt(top:More(cfg, unpack(n)))
        elseif q.op == "Flag" then res = tostring(top:Flag(cfg, unpack(n)) == true)
        elseif q.op == "Override" then res = fmt(top:Override(cfg, unpack(n)))
        elseif q.op == "List" then
            local parts = {}
            for _, v in ipairs(top:List(cfg, unpack(n))) do parts[#parts + 1] = fmt(v) end
            res = table.concat(parts, ";")
        elseif q.op == "Tabulate" then
            local parts = {}
            for _, r in ipairs(top:Tabulate(q.type, cfg, unpack(n))) do
                parts[#parts + 1] = fmt(r.value) .. "|" .. r.mod.name .. "|" .. (r.mod.source or "")
            end
            res = table.concat(parts, ";")
        elseif q.op == "Max" then res = fmt(top:Max(cfg, unpack(n)))
        elseif q.op == "HasMod" then res = tostring(top:HasMod(q.type, cfg, unpack(n)))
        elseif q.op == "GetMultiplier" then res = fmt(top:GetMultiplier(n[1], cfg))
        elseif q.op == "GetCondition" then res = tostring(top:GetCondition(n[1], cfg) and true or false)
        end
        out[i] = res
    end
    return out
end
"#;

#[test]
fn stores_match_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).unwrap();
    oracle.lua().load(LUA_RUNNER).exec().unwrap();
    let run: pob_oracle::mlua::Function = oracle.lua().globals().get("__runScenario").unwrap();

    let mut r = Rng(0x9E37_79B9_7F4A_7C15);
    let mut failures = Vec::new();
    let mut total = 0;
    let mut informative = 0;
    for scenario in 0..SCENARIOS {
        let stores: Vec<StoreSpec> = (0..r.below(3) + 1)
            .map(|_| StoreSpec {
                db: r.chance(60),
                mods: (0..r.below(16) + 6).map(|_| random_mod(&mut r)).collect(),
                conditions: (0..r.below(3)).map(|_| (r.pick(VARS).to_string(), r.chance(70))).collect(),
                multipliers: (0..r.below(3)).map(|_| (r.pick(VARS).to_string(), r.below(8) as f64)).collect(),
            })
            .collect();
        let queries: Vec<Json> = (0..QUERIES)
            .map(|_| {
                let op = r.pick(&["Sum", "More", "Flag", "Override", "List", "Tabulate", "Max", "HasMod", "GetMultiplier", "GetCondition"]);
                let ty = r.pick(&["BASE", "INC", "MORE", "FLAG", "OVERRIDE", "LIST", "MAX"]);
                let names: Vec<&str> = match op {
                    "GetMultiplier" | "GetCondition" => vec![r.pick(VARS)],
                    _ => (0..r.below(3) + 1).map(|_| r.pick(NAMES)).collect(),
                };
                let ty = match op {
                    "Sum" => Some(r.pick(&["BASE", "INC", "MORE", "MAX"])),
                    "Tabulate" if r.chance(20) => None,
                    "Tabulate" | "HasMod" => Some(ty),
                    _ => None,
                };
                json!({ "op": op, "type": ty, "names": names, "cfg": random_cfg(&mut r) })
            })
            .collect();
        let scenario_json = json!({
            "stores": stores.iter().map(|s| json!({
                "db": s.db,
                "mods": s.mods,
                "conditions": s.conditions.iter().cloned().collect::<HashMap<_, _>>(),
                "multipliers": s.multipliers.iter().cloned().collect::<HashMap<_, _>>(),
            })).collect::<Vec<_>>(),
            "queries": queries,
        });
        let lua: Vec<String> = run.call(scenario_json.to_string()).unwrap();
        let rust = run_rust(&stores, &queries);
        for (i, (want, got)) in lua.iter().zip(&rust).enumerate() {
            total += 1;
            if !matches!(want.as_str(), "0" | "1" | "false" | "nil" | "") {
                informative += 1;
            }
            if want != got {
                failures.push(format!("scenario {scenario} query {i} {}\n  lua:  {want}\n  rust: {got}", queries[i]));
            }
        }
    }
    assert!(informative * 4 > total, "only {informative} of {total} queries produced a non-default result");
    assert!(failures.is_empty(), "{} of {total} queries differ:\n{}", failures.len(), failures[..failures.len().min(6)].join("\n"));
}
