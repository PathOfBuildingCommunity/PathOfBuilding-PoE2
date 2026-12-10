//! Radius jewel parity: builds with radius jewels socketed in tree jewel sockets and
//! nodes allocated in their radius, covering conversion, `Other`, Time-Lost (the cached
//! stats path, with and without a corrupted-effect scale), `Self`, `SelfUnalloc`,
//! `Threshold` and `ExtraJewelFunc` functions.
//!
//! Compared against the Lua: after `calcs.initEnv`, the player mod database, every
//! processed node's final mod list and each radius jewel's data; after
//! `calcs.buildOutput` in MAIN and CALCS, every player and minion output.
//! `RADIUS_JEWEL_PARITY_CASE=<name>` runs a single case.
//!
//! The Lua `refreshJewelStatCache` runs every radius jewel function on stand-in nodes
//! without a `modList`, so conversion functions raise an error there and any build with
//! one fails to calculate. The cases in [`SEEDED_CASES`] keep both implementations from
//! refreshing that cache by giving every mode an empty one after each wipe.

mod common;

use std::collections::BTreeSet;

use common::{Case, item_bases, lua_build_xml, rare_item};
use pob_calc::calcs::{build_output, set_radius_jewel_data, wipe_global_cache};
use pob_calc::model::{Mode, Output};
use pob_calc::setup::init_env;
use pob_core::modifier::format_source_mod;
use pob_core::{Mod, Table, Value};
use pob_oracle::Oracle;
use serde_json::{Map, Value as Json, json};

/// Cases with conversion functions, which the Lua stat cache refresh can't run.
const SEEDED_CASES: [&str; 2] = ["conversions", "extra jewel funcs"];

const LUA_DUMP: &str = r#"
if not __radiusSeedInstalled then
    __radiusSeedInstalled = true
    local wipe = wipeGlobalCache
    function wipeGlobalCache()
        wipe()
        if __seedRadiusJewelCache then
            for _, cache in pairs(GlobalCache.cachedData) do cache.radiusJewelData = { } end
        end
    end
end
local function cleanMod(m)
    local c = { name = m.name, type = m.type, value = m.value, flags = m.flags, keywordFlags = m.keywordFlags, source = m.source }
    for i, tag in ipairs(m) do c[i] = tag end
    return c
end
local function listMods(list)
    local out = { }
    for _, m in ipairs(list or { }) do out[#out + 1] = cleanMod(m) end
    return out
end
local function scalars(t)
    local out = { }
    for k, v in pairs(t or { }) do
        local tv = type(v)
        if type(k) == "string" and (tv == "number" or tv == "boolean" or tv == "string") then out[k] = v end
    end
    return out
end
function __radiusEnvDump()
    calcs = build.calcsTab.calcs
    wipeGlobalCache()
    local env = calcs.initEnv(build, "MAIN")
    wipeGlobalCache()
    local out = { modDB = { }, nodes = { }, rads = { } }
    for _, l in pairs(env.modDB.mods) do for _, m in ipairs(l) do out.modDB[#out.modDB + 1] = cleanMod(m) end end
    local function addNode(id, node)
        if node.finalModList then out.nodes[tostring(id)] = listMods(node.finalModList) end
    end
    for id, node in pairs(env.allocNodes) do addNode(id, node) end
    for id, node in pairs(env.extraRadiusNodeList) do addNode(id, node) end
    for i, rad in ipairs(env.radiusJewelList) do
        out.rads[i] = { nodeId = rad.nodeId, type = rad.type, nodes = 0, effectScale = rad.effectScale, data = scalars(rad.data) }
        for _ in pairs(rad.nodes) do out.rads[i].nodes = out.rads[i].nodes + 1 end
    end
    return __dump.toJSON(out)
end
function __radiusOutputDump(mode)
    calcs = build.calcsTab.calcs
    wipeGlobalCache()
    local env = calcs.buildOutput(build, mode)
    wipeGlobalCache()
    local out = { player = scalars(env.player.output) }
    if env.minion then out.minion = scalars(env.minion.output) end
    return __dump.toJSON(out)
end
"#;

#[test]
fn radius_jewels_match_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("booting the Lua oracle");
    common::prepare(&oracle);
    oracle.exec(LUA_DUMP).expect("load radius jewel dumper");
    let only = std::env::var("RADIUS_JEWEL_PARITY_CASE").ok();
    let mut failures = Vec::new();
    let mut covered = Coverage::default();
    for case in cases(&oracle).iter().filter(|c| only.as_deref().is_none_or(|o| c.name == o)) {
        let seed = SEEDED_CASES.contains(&case.name.as_str());
        oracle.exec(&format!("__seedRadiusJewelCache = {seed}; wipeGlobalCache()")).expect("set cache seeding");
        let xml = lua_build_xml(&oracle, case);
        let lua_env = eval(&oracle, "return __radiusEnvDump()");
        let (rust_env, changed_nodes) = rust_env_dump(&xml, seed);
        covered.add(&lua_env);
        let mut diffs = Vec::new();
        if changed_nodes == 0 {
            diffs.push("no radius jewel changed a node".into());
        }
        common::diff("env", &normalise_lua_env(&lua_env), &rust_env, &mut diffs);
        for mode in [Mode::Main, Mode::Calcs] {
            let lua = eval(&oracle, &format!("return __radiusOutputDump(\"{}\")", mode.as_str()));
            let rust = rust_output_dump(&xml, mode, seed);
            compare_outputs(mode, &lua, &rust, &mut diffs);
        }
        if !diffs.is_empty() {
            let shown = diffs.iter().take(60).map(String::as_str).collect::<Vec<_>>().join("\n  ");
            failures.push(format!("{}: {} differences (lua vs rust)\n  {shown}", case.name, diffs.len()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
    if only.is_none() {
        covered.assert_complete();
    }
}

fn eval(oracle: &Oracle, code: &str) -> Json {
    let text: String = oracle.lua().load(code).eval().expect("Lua dump");
    serde_json::from_str(&text).expect("dump json")
}

/// Radius jewel function types the cases exercise with at least one node in radius, and
/// `scaled` once a corrupted jewel's effect scale applied.
#[derive(Default)]
struct Coverage(BTreeSet<String>);

impl Coverage {
    fn add(&mut self, lua_env: &Json) {
        for rad in lua_env["rads"].as_array().into_iter().flatten() {
            if rad["nodes"].as_u64().unwrap_or(0) > 0 {
                self.0.insert(rad["type"].as_str().unwrap_or("").to_string());
            }
            if rad["effectScale"].is_number() {
                self.0.insert("scaled".into());
            }
        }
    }

    fn assert_complete(&self) {
        for ty in ["Other", "Self", "SelfUnalloc", "Threshold", "scaled"] {
            assert!(self.0.contains(ty), "no case has a `{ty}` radius jewel with nodes in radius: {:?}", self.0);
        }
    }
}

fn cases(oracle: &Oracle) -> Vec<Case> {
    let bases = item_bases(oracle);
    let rare = |ty: &str, mods: &str| rare_item(&bases, ty, mods);
    let jewel = |base: &str, radius: &str, mods: &str| format!("Rarity: RARE\nParity Jewel\n{base}\nRadius: {radius}\n--\n{mods}");
    let mace_build = |name: &str, jewels: Vec<String>| Case {
        name: name.into(),
        class_id: 6,
        nodes: 6,
        radius_nodes: 10,
        groups: vec!["Label: Main\nBoneshatter 20/0  1".into(), "Raise Zombie 10/0  1".into()],
        items: vec![
            rare("Two Hand Mace", "Adds 5 to 9 Physical Damage"),
            rare("Body Armour", "+60 to maximum Life\n+100 to maximum Energy Shield\n+20% to Fire Resistance"),
            rare("Belt", "+40 to maximum Life"),
        ],
        jewels,
        config: json!({ "conditionFullLife": true, "enemyIsBoss": "Boss" }),
        ..Default::default()
    };
    vec![
        mace_build("conversions", vec![
            jewel("Ruby", "Large", "Strength from Passives in Radius is Transformed to Dexterity\nIncreases and Reductions to Life in Radius are Transformed to apply to Energy Shield"),
            jewel(
                "Emerald",
                "Large",
                "Increases and Reductions to Energy Shield in Radius are Transformed to apply to Armour at 200% of their value\n\
                 Passives granting Fire Resistance or all Elemental Resistances in Radius also grant Chance to Block at 50% of its value\n\
                 Melee and Melee Weapon Type modifiers in Radius are Transformed to Bow Modifiers\n\
                 Increases and Reductions to Physical Damage in Radius are Transformed to apply to Cold Damage",
            ),
            jewel(
                "Sapphire",
                "Very Large",
                "Increases and Reductions to other Damage Types in Radius are Transformed to apply to Fire Damage\n\
                 Increases and Reductions to Life in Radius are Transformed to apply to Mana at 50% of their value\n\
                 Dexterity from Passives in Radius is Transformed to Intelligence",
            ),
        ]),
        mace_build("node replacements", vec![
            jewel("Ruby", "Large", "Notable Passive Skills in Radius grant nothing\nSmall Passive Skills in Radius also grant 4% increased Armour"),
            jewel("Emerald", "Large", "Allocated Small Passive Skills in Radius grant nothing\nNotable Passive Skills in Radius also grant 10% increased maximum Life"),
            jewel("Sapphire", "Large", "50% increased Effect of non-Keystone Passive Skills in Radius\nConquered Small Passive Skills also grant +5 to Dexterity"),
            jewel(
                "Diamond",
                "Medium",
                "Notable Passive Skills in Radius are Transformed to instead grant: 10% increased Mana Cost of Skills and 20% increased Spell Damage",
            ),
        ]),
        mace_build("minion notables", vec![
            jewel("Ruby", "Large", "Notable Passive Skills in Radius are Transformed to instead grant: Minions take 20% increased Damage"),
            jewel("Emerald", "Large", "Notable Passive Skills in Radius are Transformed to instead grant: Minions have 10% reduced Movement Speed"),
        ]),
        mace_build("time-lost", vec![
            "The Adorned".into(),
            jewel(
                "Time-Lost Ruby",
                "Medium",
                "20% increased Effect of Small Passive Skills in Radius\nSmall Passive Skills in Radius also grant +5 to Strength\n\
                 Notable Passive Skills in Radius also grant 10% increased Damage",
            ),
            "Rarity: MAGIC\nTime-Lost Emerald\nRadius: Large\n--\n15% increased Effect of Notable Passive Skills in Radius\n\
             Small Passive Skills in Radius also grant 3% increased maximum Life\n--\nCorrupted"
                .into(),
            jewel("Time-Lost Diamond", "Small", "Small Passive Skills in Radius also grant +4 to Intelligence"),
        ]),
        mace_build("self and unallocated", vec![
            jewel(
                "Ruby",
                "Large",
                "Small Passive Skills in Radius also grant +4 to Intelligence\nAdds 1 to Maximum Life per 3 Intelligence Allocated in Radius\n\
                 -1 Strength per 1 Strength on Allocated Passives in Radius",
            ),
            jewel(
                "Emerald",
                "Large",
                "Small Passive Skills in Radius also grant +6 to Dexterity\n1% increased Evasion Rating per 3 Dexterity Allocated in Radius\n\
                 +15 to maximum Mana per 10 Dexterity on Unallocated Passives in Radius",
            ),
            jewel("Sapphire", "Very Large", "Grants all bonuses of Unallocated Small Passive Skills in Radius"),
            jewel("Diamond", "Small", "Adds 1 maximum Lightning Damage to Attacks per 1 Dexterity Allocated in Radius"),
        ]),
        mace_build("thresholds", vec![
            jewel(
                "Ruby",
                "Very Large",
                "Small Passive Skills in Radius also grant +10 to Strength\nWith at least 40 Strength in Radius, Hits with Cleave Fortify\n\
                 With at least 40 Strength in Radius, Heavy Strike has a 20% chance to deal Double Damage",
            ),
            jewel(
                "Emerald",
                "Very Large",
                "Small Passive Skills in Radius also grant +10 to Dexterity\n\
                 With 40 total Dexterity and Strength in Radius, Prismatic Skills deal 50% less Lightning Damage\n\
                 With at least 40 Dexterity in Radius, Dual Strike has 15% increased Attack Speed while wielding a Claw",
            ),
            jewel("Sapphire", "Small", "With at least 40 Intelligence in Radius, Raised Zombies' Slam Attack deals 30% increased Damage"),
        ]),
        Case {
            items: vec![
                rare("Two Hand Mace", "Adds 5 to 9 Physical Damage"),
                rare("Ring", "Non-unique Jewels cause Small and Notable Passive Skills in a Large Radius to also grant +4 to Strength"),
                rare(
                    "Amulet",
                    "Non-unique Jewels cause Increases and Reductions to other Damage Types in a Large Radius to be Transformed to apply to Cold Damage",
                ),
            ],
            ..mace_build("extra jewel funcs", vec![
                "Rarity: RARE\nParity Jewel\nRuby\n--\n10% increased Attack Speed".into(),
                jewel("Sapphire", "Medium", "Small Passive Skills in Radius also grant +3 to Dexterity"),
            ])
        },
    ]
}

/// The Rust `initEnv` dump in the Lua dump's shape, and how many nodes in a jewel's radius
/// ended with mods other than their own. A first, discarded `initEnv` stands in for the
/// calculations the Lua UI already ran, which threshold closures remember.
fn rust_env_dump(xml: &str, seed: bool) -> (Json, usize) {
    let build = pob_engine::load_build(xml).expect("Rust loads the build");
    wipe(seed);
    drop(init_env(&build, Mode::Main, Default::default(), None));
    wipe(seed);
    let env = init_env(&build, Mode::Main, Default::default(), None).env;
    wipe(seed);
    let processed: BTreeSet<_> = env.alloc_nodes.borrow().keys().chain(env.extra_radius_node_list.borrow().keys()).copied().collect();
    let in_radius: BTreeSet<_> = env.radius_jewel_list.borrow().iter().flat_map(|r| r.nodes.iter().copied()).collect();
    let spec = env.spec.borrow();
    let mut nodes = Map::new();
    let mut changed = 0;
    for (id, list) in env.node_final_mod_lists.borrow().iter().filter(|(id, _)| processed.contains(id)) {
        let formatted = format_mods(list.mods().iter().map(|m| format_rust_mod(m)));
        let own = spec.nodes.get(id).map(|n| format_mods(n.content.mod_list.iter().map(format_rust_mod)));
        if in_radius.contains(id) && own.as_ref() != Some(&formatted) {
            changed += 1;
        }
        nodes.insert(id.to_string(), formatted);
    }
    let rads: Vec<Json> = env
        .radius_jewel_list
        .borrow()
        .iter()
        .map(|rad| {
            json!({
                "nodeId": rad.node_id, "type": rad.ty, "nodes": rad.nodes.len(), "effectScale": rad.effect_scale,
                "data": scalars_of(&rad.data.borrow()),
            })
        })
        .collect();
    let dump = json!({
        "modDB": format_mods(env.mod_db.mods().iter().map(|m| format_rust_mod(m))),
        "nodes": nodes,
        "rads": rads,
    });
    (dump, changed)
}

fn rust_output_dump(xml: &str, mode: Mode, seed: bool) -> Json {
    wipe(seed);
    let build = pob_engine::load_build(xml).expect("Rust loads the build");
    let _main_env = (mode == Mode::Calcs).then(|| build_output(&build, Mode::Main));
    let env = build_output(&build, mode);
    wipe(seed);
    let mut out = json!({ "player": output_scalars(&env.player.output().borrow()) });
    if let Some(minion) = env.minion() {
        out["minion"] = output_scalars(&minion.output().borrow());
    }
    out
}

/// `wipeGlobalCache()`, seeding an empty radius jewel cache like the patched Lua.
fn wipe(seed: bool) {
    wipe_global_cache();
    if seed {
        for mode in [Mode::Main, Mode::Calcs, Mode::Calculator] {
            set_radius_jewel_data(mode, Default::default());
        }
    }
}

/// Replaces the Lua mod tables by sorted formatted mods.
fn normalise_lua_env(lua: &Json) -> Json {
    let format = |list: &Json| {
        format_mods(list.as_array().into_iter().flatten().map(|m| {
            let mut m = m.clone();
            if m["value"].get("func").is_some() {
                m["value"]["func"] = json!(FUNCTION);
            }
            let value: Value = serde_json::from_value(m.clone()).expect("mod value");
            value.as_mod().map(format_source_mod).unwrap_or_else(|| format!("<not a mod: {m}>"))
        }))
    };
    let nodes: Map<String, Json> =
        lua["nodes"].as_object().into_iter().flatten().map(|(id, list)| (id.clone(), format(list))).collect();
    json!({ "modDB": format(&lua["modDB"]), "nodes": nodes, "rads": lua["rads"].clone() })
}

/// What a function value formats as: the Lua has a closure, the Rust its descriptor.
const FUNCTION: &str = "<function>";

fn format_rust_mod(m: &Mod) -> String {
    let mut m = m.clone();
    if let Value::Table(value) = &mut m.value
        && value.map.contains_key("func")
    {
        value.set("func", FUNCTION);
    }
    format_source_mod(&m)
}

fn format_mods(mods: impl Iterator<Item = String>) -> Json {
    let mut out: Vec<String> = mods.collect();
    out.sort();
    json!(out)
}

fn scalars_of(t: &Table) -> Json {
    let mut out = Map::new();
    for (k, v) in &t.map {
        match v {
            Value::Num(n) => out.insert(k.clone(), json!(n)),
            Value::Str(s) => out.insert(k.clone(), json!(s)),
            Value::Bool(b) => out.insert(k.clone(), json!(b)),
            _ => None,
        };
    }
    Json::Object(out)
}

fn output_scalars(output: &Output) -> Json {
    let mut out = Map::new();
    for (key, value) in output.values() {
        match value {
            Value::Num(n) if n.is_nan() => out.insert(key.clone(), json!("NaN")),
            Value::Num(n) if n.is_infinite() => out.insert(key.clone(), json!(if *n > 0.0 { "Infinity" } else { "-Infinity" })),
            Value::Num(n) => out.insert(key.clone(), json!(n)),
            Value::Bool(b) => out.insert(key.clone(), json!(b)),
            Value::Str(s) => out.insert(key.clone(), json!(s)),
            _ => None,
        };
    }
    Json::Object(out)
}

/// Every key either side has, exact for integers and relative 1e-9 otherwise.
fn compare_outputs(mode: Mode, lua: &Json, rust: &Json, out: &mut Vec<String>) {
    for section in ["player", "minion"] {
        let (l, r) = (&lua[section], &rust[section]);
        let keys: BTreeSet<&String> = l.as_object().into_iter().flat_map(|m| m.keys()).chain(r.as_object().into_iter().flat_map(|m| m.keys())).collect();
        for key in keys {
            let (lv, rv) = (l.get(key.as_str()), r.get(key.as_str()));
            if !values_match(lv, rv) {
                let show = |v: Option<&Json>| v.map_or("<missing>".to_string(), Json::to_string);
                out.push(format!("{} {section}.{key}: lua={} rust={}", mode.as_str(), show(lv), show(rv)));
            }
        }
    }
}

fn values_match(lua: Option<&Json>, rust: Option<&Json>) -> bool {
    match (lua, rust) {
        (Some(Json::Number(a)), Some(Json::Number(b))) => {
            let (a, b) = (a.as_f64().unwrap_or(f64::NAN), b.as_f64().unwrap_or(f64::NAN));
            if a.fract() == 0.0 && b.fract() == 0.0 {
                return a == b;
            }
            (a - b).abs() <= 1e-9 * a.abs().max(b.abs())
        }
        (a, b) => a == b,
    }
}
