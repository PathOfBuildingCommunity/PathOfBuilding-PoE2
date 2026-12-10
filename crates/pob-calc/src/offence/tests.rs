//! The pure offence helpers against the Lua oracle. The Lua helpers are file-local, so
//! their source is cut out of `CalcOffence.lua` and loaded into the oracle on its own.

use pob_core::{Mod, ModType, Table};
use pob_oracle::Oracle;
use serde_json::Value as Json;

use super::helpers::{calc_area_mod, calc_hit_resist, calc_molten_strike_tertiary_radius, calc_radius, calc_radius_breakpoints, calc_skill_cooldown};
use crate::mod_store::{ModCfg, ModStore};

/// The upvalue prelude of `CalcOffence.lua` (the `local m_floor = math.floor` block).
const PRELUDE: &str = "local m_floor, m_ceil, m_min, m_max, m_sqrt, unpack = math.floor, math.ceil, math.min, math.max, math.sqrt, unpack\n";

fn oracle() -> Oracle {
    Oracle::boot(&Oracle::repo_root()).expect("booting the Lua oracle")
}

/// The source of the Lua definitions from `start` up to (not including) `end`.
fn lua_source(start: &str, end: &str) -> String {
    let path = Oracle::repo_root().join("src/Modules/CalcOffence.lua");
    let text = std::fs::read_to_string(path).expect("reading CalcOffence.lua");
    let from = text.find(start).unwrap_or_else(|| panic!("{start} not found"));
    let to = from + text[from..].find(end).unwrap_or_else(|| panic!("{end} not found"));
    text[from..to].to_string()
}

fn load_helpers(oracle: &Oracle) {
    let area = lua_source("local function calcAreaMod(", "---Computes and sets the breakdown for Molten Strike");
    let resist = lua_source("local calcPenResist = function", "-- Generic multi-instance effective roll helpers");
    oracle
        .exec(&format!(
            "{PRELUDE}{area}{resist}\n__offence = {{ calcAreaMod = calcAreaMod, calcRadius = calcRadius, \
             calcRadiusBreakpoints = calcRadiusBreakpoints, calcMoltenStrikeTertiaryRadius = calcMoltenStrikeTertiaryRadius, \
             calcHitResist = calcHitResist }}"
        ))
        .expect("loading the offence helpers");
}

fn eval_num(oracle: &Oracle, code: &str) -> f64 {
    oracle.eval_json(&format!("return {code}")).expect(code).as_f64().unwrap_or(f64::NAN)
}

fn eval_list(oracle: &Oracle, code: &str) -> Vec<Option<f64>> {
    let v = oracle.eval_json(&format!("return {{ {code} }}")).expect(code);
    match v {
        Json::Array(items) => items.iter().map(Json::as_f64).collect(),
        Json::Object(map) => (1..=4).map(|i| map.get(&i.to_string()).and_then(Json::as_f64)).collect(),
        _ => Vec::new(),
    }
}

#[test]
fn area_and_radius_helpers_match_lua() {
    let oracle = oracle();
    load_helpers(&oracle);
    let incs = [-0.6, -0.15, 0.0, 0.07, 0.33, 0.5, 1.25, 2.4];
    let mores = [0.0, 0.5, 0.8, 1.0, 1.15, 1.44, 2.0];
    for inc in incs {
        for more in mores {
            let lua = eval_num(&oracle, &format!("__offence.calcAreaMod({}, {})", 1.0 + inc, more));
            assert_eq!(calc_area_mod(1.0 + inc, more), lua, "calcAreaMod({}, {more})", 1.0 + inc);
        }
    }
    for base in [8.0, 13.0, 20.0, 27.0, 40.0] {
        for area in [0.5, 0.97, 1.0, 1.32, 1.8, 2.5] {
            for radius_mod in [None, Some(0.8), Some(1.3)] {
                let lua_mod = radius_mod.map_or("nil".to_string(), |r| r.to_string());
                let lua = eval_num(&oracle, &format!("__offence.calcRadius({base}, {area}, {lua_mod})"));
                assert_eq!(calc_radius(base, area, radius_mod), lua, "calcRadius({base}, {area}, {lua_mod})");
            }
            let lua = eval_list(&oracle, &format!("__offence.calcRadiusBreakpoints({base}, {area}, 1.1, 1.2)"));
            let rust = calc_radius_breakpoints(base, area, 1.1, Some(1.2));
            let rust: Vec<Option<f64>> = match rust {
                Some((i, m, r, l)) => vec![Some(i), Some(m), Some(r), Some(l)],
                None => vec![None; 4],
            };
            assert_eq!(rust, lua.iter().copied().chain(std::iter::repeat(None)).take(4).collect::<Vec<_>>(), "calcRadiusBreakpoints({base}, {area})");
            let lua = eval_num(&oracle, &format!("__offence.calcMoltenStrikeTertiaryRadius({base}, 6, {area}, 1.4)"));
            assert_eq!(calc_molten_strike_tertiary_radius(base, 6.0, area, 1.4), lua);
        }
    }
}

#[test]
fn hit_resist_and_hit_chance_match_lua() {
    let oracle = oracle();
    load_helpers(&oracle);
    for resist in [-60.0, -10.0, 0.0, 25.0, 75.0] {
        for (min_pen, pen) in [(0.0, 0.0), (0.0, 30.0), (-20.0, 100.0)] {
            for (cannot, ignore) in [(false, false), (false, true), (true, true)] {
                let lua = eval_num(&oracle, &format!("__offence.calcHitResist({resist}, {min_pen}, {pen}, {cannot}, {ignore})"));
                assert_eq!(calc_hit_resist(resist, min_pen, pen, cannot, ignore), lua, "calcHitResist({resist}, {min_pen}, {pen}, {cannot}, {ignore})");
            }
        }
    }
    for evasion in [0.0, 150.0, 1200.0, 9000.0] {
        for accuracy in [-5.0, 0.0, 80.0, 700.0, 4000.0] {
            for uncapped in [false, true] {
                let lua = eval_num(&oracle, &format!("require('Modules.CalcBase').hitChance({evasion}, {accuracy}, {uncapped})"));
                assert_eq!(crate::defence::hit_chance(evasion, accuracy, uncapped), lua, "hitChance({evasion}, {accuracy}, {uncapped})");
            }
        }
    }
}

/// Mods, then `skillData.cooldown` and `skillData.storedUses`.
type CooldownCase = (&'static [(&'static str, ModType, f64)], Option<f64>, Option<f64>);

#[test]
fn skill_cooldown_matches_lua() {
    let oracle = oracle();
    let cases: [CooldownCase; 5] = [
        (&[], Some(4.0), None),
        (&[("CooldownRecovery", ModType::Inc, 35.0)], Some(2.5), None),
        (&[("CooldownRecovery", ModType::Base, 1.2), ("CooldownRecovery", ModType::More, -20.0)], Some(6.0), Some(2.0)),
        (&[("CooldownRecoveryFromTemporalis", ModType::Base, -3.9), ("CooldownChanceNotConsume", ModType::Base, 15.0)], Some(4.0), None),
        (&[("AdditionalCooldownUses", ModType::Base, 1.0), ("CooldownRecovery", ModType::Base, 0.5)], None, None),
    ];
    for (mods, cooldown, stored_uses) in cases {
        let store = ModStore::new_list(None);
        let mut lua_mods = String::new();
        for (name, ty, value) in mods {
            store.add_mod(Mod::new(*name, *ty, *value).with_source("Test"));
            lua_mods.push_str(&format!("ml:NewMod('{name}', '{}', {value}, 'Test')\n", ty.as_str()));
        }
        let mut data = Table::new();
        let lua_opt = |v: Option<f64>| v.map_or("nil".to_string(), |v| v.to_string());
        if let Some(c) = cooldown {
            data.set("cooldown", c);
        }
        if let Some(u) = stored_uses {
            data.set("storedUses", u);
        }
        let lua = oracle
            .eval_json(&format!(
                "local ml = new('ModList')\n{lua_mods}local a, b, c, d, e = calcSkillCooldown(ml, {{ }}, {{ cooldown = {}, storedUses = {} }})\n\
                 return {{ a, b, c, d, e }}",
                lua_opt(cooldown),
                lua_opt(stored_uses)
            ))
            .expect("calcSkillCooldown");
        let r = calc_skill_cooldown(&store, &ModCfg::default(), &data);
        let rust = serde_json::json!([
            r.cooldown,
            r.rounded,
            r.added_cooldown,
            r.no_cooldown_chance,
            r.unrounded_cooldown
        ]);
        // Lua integers come back as JSON integers; compare numbers by value.
        let norm = |v: &Json| -> Vec<String> {
            v.as_array().map(|a| a.iter().map(|x| x.as_f64().map_or_else(|| x.to_string(), |n| n.to_string())).collect()).unwrap_or_default()
        };
        assert_eq!(norm(&rust), norm(&lua), "calcSkillCooldown with {mods:?}");
    }
}
