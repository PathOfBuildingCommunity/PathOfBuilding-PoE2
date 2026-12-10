//! `calcs.buildOutput(build, "MAIN"/"CALCS")` parity for the `calcs.perform` / `calcs.defence`
//! outputs: builds generated through the Lua UI are run through the full pipeline by
//! both implementations, and the player output, the minion output and the player,
//! enemy and minion conditions and multipliers are compared.
//!
//! The compared keys are the ones the Lua sets with `calcs.offence` and `calcs.triggers`
//! stubbed out (the ones perform, defence and buildOutput produce) plus every key the
//! Rust sets. Keys whose Lua value depends on an unported part of offence go in
//! [`AWAITING_OFFENCE`]. `PERFORM_PARITY_CASE=<name>` runs a single case.

mod common;

use std::collections::BTreeSet;

use common::{Case, cases, item_bases, lua_build_xml, rare_item};
use pob_calc::model::{Mode, Output};
use pob_calc::mod_store::StoreRef;
use pob_core::Value;
use pob_oracle::Oracle;
use serde_json::{Map, Value as Json, json};

/// Keys whose Lua value depends on `calcs.offence`/`calcs.triggers` output that the Rust
/// port doesn't reproduce yet, as `("<section>.<key>", reason)`; section is `player`,
/// `minion`, `conditions`, `multipliers`, `enemyConditions`, `enemyMultipliers`,
/// `minionConditions` or `minionMultipliers`. Empty while every case matches.
const AWAITING_OFFENCE: &[(&str, &str)] = &[];

const LUA_PERFORM_DUMP: &str = r#"
local function scalars(t)
    local out = { }
    for k, v in pairs(t or { }) do
        local tv = type(v)
        if type(k) == "string" and (tv == "number" or tv == "boolean") then out[k] = v end
    end
    return out
end
local function trueKeys(t)
    local out = { }
    for k, v in pairs(t or { }) do if v then out[#out + 1] = tostring(k) end end
    table.sort(out)
    return out
end
function __performDump(stub, mode)
    calcs = build.calcsTab.calcs
    wipeGlobalCache()
    local offence, triggers = calcs.offence, calcs.triggers
    if stub then
        calcs.offence = function() end
        calcs.triggers = function() end
    end
    local ok, env = pcall(calcs.buildOutput, build, mode)
    calcs.offence, calcs.triggers = offence, triggers
    wipeGlobalCache()
    if not ok then error(env) end
    local out = {
        player = scalars(env.player.output),
        conditions = trueKeys(env.modDB.conditions), multipliers = scalars(env.modDB.multipliers),
        enemyConditions = trueKeys(env.enemyDB.conditions), enemyMultipliers = scalars(env.enemyDB.multipliers),
    }
    if env.minion then
        out.minion = scalars(env.minion.output)
        out.minionConditions = trueKeys(env.minion.modDB.conditions)
        out.minionMultipliers = scalars(env.minion.modDB.multipliers)
    end
    return __dump.toJSON(out)
end
"#;

#[test]
fn perform_matches_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("booting the Lua oracle");
    common::prepare(&oracle);
    oracle.exec(LUA_PERFORM_DUMP).expect("load perform dumper");
    let only = std::env::var("PERFORM_PARITY_CASE").ok();
    let mut all_cases = cases(&oracle);
    all_cases.extend(extra_cases(&oracle));
    let mut failures = Vec::new();
    for case in all_cases.iter().filter(|c| only.as_deref().is_none_or(|o| c.name == o)) {
        let xml = lua_build_xml(&oracle, case);
        for mode in [Mode::Main, Mode::Calcs] {
            let stubbed = lua_perform_dump(&oracle, true, mode);
            let full = lua_perform_dump(&oracle, false, mode);
            let rust = rust_perform_dump(&xml, mode);
            let mut diffs = Vec::new();
            compare(&stubbed, &full, &rust, AWAITING_OFFENCE, &mut diffs);
            if !diffs.is_empty() {
                failures.push(report(case, mode, &diffs));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

fn report(case: &Case, mode: Mode, diffs: &[String]) -> String {
    let shown = diffs.iter().take(80).map(String::as_str).collect::<Vec<_>>().join("\n  ");
    format!("{} ({}): {} differences (lua vs rust)\n  {shown}", case.name, mode.as_str(), diffs.len())
}

/// Builds covering what the base cases miss: auras, curses, charges, defences, block and
/// boss configuration.
fn extra_cases(oracle: &Oracle) -> Vec<Case> {
    let bases = item_bases(oracle);
    let rare = |ty: &str, mods: &str| rare_item(&bases, ty, mods);
    let magic = |base: &str, mods: &str| format!("Rarity: MAGIC\n{base}\nItem Level: 80\n--\n{mods}");
    vec![
        Case {
            name: "auras curses charges".into(),
            class_id: 7,
            nodes: 12,
            groups: vec![
                "Label: Main\nSpark 20/0  1".into(),
                "Purity of Fire 20/0  1".into(),
                "Despair 20/0  1".into(),
                "Vulnerability 20/0  1".into(),
                "Herald of Ash 20/0  1".into(),
                "Grim Feast 20/0  1".into(),
            ],
            items: vec![
                rare("Body Armour", "+80 to maximum Energy Shield\n+30% to Lightning Resistance"),
                rare("Helmet", "+40 to maximum Energy Shield\n+20% to Chaos Resistance"),
                rare("Amulet", "+1 to Level of all Spell Skills\n+30 to Spirit"),
                rare("Wand", "Adds 3 to 9 Lightning Damage to Spells"),
            ],
            config: json!({
                "usePowerCharges": true, "useFrenzyCharges": true, "useEnduranceCharges": true,
                "enemyIsBoss": "Uber", "conditionEnemyShocked": true, "conditionMoving": true,
            }),
            ..Default::default()
        },
        Case {
            name: "armour evasion block".into(),
            class_id: 6,
            nodes: 18,
            groups: vec!["Label: Main\nShield Charge 15/0  1".into(), "Raise Shield 15/0  1".into(), "Infernal Cry 15/0  1".into()],
            items: vec![
                rare("Body Armour", "+200 to Armour\n+150 to Evasion Rating\n+60 to maximum Life"),
                rare("Helmet", "+100 to Evasion Rating\n+20% to Cold Resistance"),
                rare("Gloves", "+80 to Armour\n+10% to all Elemental Resistances"),
                rare("Boots", "+30 to maximum Life\n+25% to Lightning Resistance"),
                rare("One Hand Mace", "Adds 4 to 8 Physical Damage"),
                rare("Shield", "+50 to Armour\n+10% to Fire Resistance\n+40 to maximum Life"),
                rare("Belt", "+40 to maximum Life\n+20 to Strength"),
            ],
            config: json!({ "enemyIsBoss": "Boss", "conditionFullLife": true, "buffFortification": true, "usePowerCharges": true }),
            ..Default::default()
        },
        Case {
            name: "flasks and charms".into(),
            class_id: 6,
            nodes: 12,
            groups: vec!["Label: Main\nBoneshatter 15/0  1".into()],
            items: vec![
                rare("Two Hand Mace", "Adds 5 to 9 Physical Damage"),
                rare("Belt", "+40 to maximum Life\n+1 Charm Slot\n20% increased Flask Effect Duration"),
                rare("Body Armour", "+60 to maximum Life\n+20% to Fire Resistance"),
                magic("Ultimate Life Flask", "30% increased Amount Recovered"),
                magic("Ultimate Mana Flask", "20% increased Recovery rate"),
                magic("Ruby Charm", "20% increased Duration"),
                magic("Silver Charm", "+20 to maximum Charges"),
            ],
            active_flasks: true,
            config: json!({ "conditionLowLife": false, "enemyIsBoss": "Boss" }),
            ..Default::default()
        },
        Case {
            name: "low life no boss".into(),
            class_id: 1,
            nodes: 10,
            groups: vec!["Label: Main\nIce Nova 18/0  1".into(), "Elemental Weakness 18/0  1".into(), "Temporal Chains 18/0  1".into()],
            items: vec![
                rare("Body Armour", "+100 to maximum Energy Shield\n+40 to maximum Mana"),
                rare("Ring", "+15% to all Elemental Resistances"),
                rare("Focus", "+30 to maximum Energy Shield"),
            ],
            config: json!({ "enemyIsBoss": "None", "conditionLowLife": true, "conditionEnemyChilled": true, "enemyLevel": 60 }),
            ..Default::default()
        },
        Case {
            name: "life and energy shield recharge".into(),
            class_id: 7,
            nodes: 10,
            groups: vec!["Label: Main\nSpark 20/0  1".into()],
            items: vec![
                rare("Body Armour", "+100 to maximum Energy Shield\n+60 to maximum Life\nLife Recharges"),
                rare("Helmet", "+40 to maximum Energy Shield\n30% increased Energy Shield Recharge Rate"),
                rare("Wand", "Adds 3 to 9 Lightning Damage to Spells"),
            ],
            config: json!({ "conditionChilled": true, "customMods": "30% reduced Slowing Potency of Debuffs on You" }),
            ..Default::default()
        },
    ]
}

/// The Lua `buildOutput` dump, with offence and triggers stubbed out when `stub` is set.
fn lua_perform_dump(oracle: &Oracle, stub: bool, mode: Mode) -> Json {
    let call = format!("return __performDump({stub}, \"{}\")", mode.as_str());
    let text: String = oracle.lua().load(&call).eval().expect("Lua dumps buildOutput");
    serde_json::from_str(&text).expect("dump json")
}

fn rust_perform_dump(xml: &str, mode: Mode) -> Json {
    pob_calc::calcs::wipe_global_cache();
    let build = pob_engine::load_build(xml).expect("Rust loads the build");
    // CALCS reads gem state (`supportEffect`) only a MAIN pass sets, so as in the UI the
    // main environment is built first and kept alive.
    let _main_env = (mode == Mode::Calcs).then(|| pob_calc::calcs::build_output(&build, Mode::Main));
    let env = pob_calc::calcs::build_output(&build, mode);
    pob_calc::calcs::wipe_global_cache();
    let mut out = json!({
        "player": scalars(&env.player.output().borrow()),
        "conditions": true_keys(&env.mod_db),
        "multipliers": multipliers(&env.mod_db),
        "enemyConditions": true_keys(&env.enemy_db),
        "enemyMultipliers": multipliers(&env.enemy_db),
    });
    if let Some(minion) = env.minion() {
        out["minion"] = scalars(&minion.output().borrow());
        out["minionConditions"] = true_keys(&minion.mod_db());
        out["minionMultipliers"] = multipliers(&minion.mod_db());
    }
    out
}

fn scalars(output: &Output) -> Json {
    let mut out = Map::new();
    for (key, value) in output.values() {
        match value {
            Value::Num(n) => out.insert(key.clone(), num_json(*n)),
            Value::Bool(b) => out.insert(key.clone(), json!(b)),
            _ => None,
        };
    }
    Json::Object(out)
}

fn true_keys(db: &StoreRef) -> Json {
    let mut keys: Vec<String> = db.conditions.borrow().iter().filter(|(_, v)| **v).map(|(k, _)| k.clone()).collect();
    keys.sort();
    json!(keys)
}

fn multipliers(db: &StoreRef) -> Json {
    let map = db.multipliers.borrow();
    let mut out = Map::new();
    for (key, value) in map.iter() {
        out.insert(key.clone(), num_json(*value));
    }
    Json::Object(out)
}

/// Encodes a number like the Lua dumper: integers exactly, non-finite values as strings.
fn num_json(n: f64) -> Json {
    if n.is_nan() {
        return json!("NaN");
    }
    if n.is_infinite() {
        return json!(if n > 0.0 { "Infinity" } else { "-Infinity" });
    }
    json!(n)
}

const SECTIONS: [&str; 8] =
    ["player", "minion", "conditions", "multipliers", "enemyConditions", "enemyMultipliers", "minionConditions", "minionMultipliers"];

/// Compares `rust` against `lua` over the keys `domain` and `rust` have in each section,
/// skipping the excluded keys.
fn compare(domain: &Json, lua: &Json, rust: &Json, excluded: &[(&str, &str)], out: &mut Vec<String>) {
    for section in SECTIONS {
        let (d, l, r) = (&domain[section], &lua[section], &rust[section]);
        let is_excluded = |key: &str| {
            let full = format!("{section}.{key}");
            excluded.iter().any(|(k, _)| *k == full)
        };
        match (d, l, r) {
            (Json::Array(_) | Json::Null, _, _) if section.ends_with("onditions") => {
                let set = |v: &Json| -> BTreeSet<String> {
                    v.as_array().map(|a| a.iter().filter_map(|s| s.as_str().map(String::from)).collect()).unwrap_or_default()
                };
                let (ds, ls, rs) = (set(d), set(l), set(r));
                for key in ls.symmetric_difference(&rs) {
                    if !(ds.contains(key) || rs.contains(key)) || is_excluded(key) {
                        continue;
                    }
                    let side = if ls.contains(key) { "lua only" } else { "rust only" };
                    out.push(format!("{section}.{key}: {side}"));
                }
            }
            _ => {
                let keys: BTreeSet<&String> = d
                    .as_object()
                    .into_iter()
                    .flat_map(|m| m.keys())
                    .chain(r.as_object().into_iter().flat_map(|m| m.keys()))
                    .collect();
                for key in keys {
                    if is_excluded(key) {
                        continue;
                    }
                    let (lv, rv) = (l.get(key.as_str()), r.get(key.as_str()));
                    if !values_match(lv, rv) {
                        let show = |v: Option<&Json>| v.map_or("<missing>".to_string(), Json::to_string);
                        out.push(format!("{section}.{key}: lua={} rust={}", show(lv), show(rv)));
                    }
                }
            }
        }
    }
}

/// Exact for integers, booleans and non-finite values; relative 1e-9 otherwise.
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
