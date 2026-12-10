//! `spec/System/TestBaryanicLeylines_spec.lua`: the Non-Unique Time-Lost Jewel radius mod
//! and `data.resolveTimeLostRadiusIndex`, each checked against the Lua original too.

use std::sync::{Mutex, OnceLock};

use pob_core::ModType;
use pob_oracle::Oracle;
use pob_tree::JewelRadii;

static ORACLE: OnceLock<Mutex<Oracle>> = OnceLock::new();

fn lua_eval(code: &str) -> serde_json::Value {
    let oracle = ORACLE.get_or_init(|| Mutex::new(Oracle::boot(&Oracle::repo_root()).unwrap()));
    let oracle = oracle.lock().unwrap_or_else(|e| e.into_inner());
    oracle.eval_json(code).unwrap()
}

#[test]
fn baryanic_leylines_parses_non_unique_time_lost_jewel_radius_modifier() {
    let (mods, extra) = pob_modparser::parse_mod("Non-Unique Time-Lost Jewels have 40% increased radius", false);
    assert_eq!(extra, None);
    let sum: f64 = mods
        .unwrap_or_default()
        .iter()
        .filter(|m| m.name == "NonUniqueTimeLostJewelRadius" && m.ty == ModType::Inc)
        .map(|m| m.num())
        .sum();
    assert_eq!(sum, 40.0);

    let lua_sum = lua_eval(
        r#"newBuild()
        build.configTab.input.customMods = "Non-Unique Time-Lost Jewels have 40% increased radius\n"
        build.configTab:BuildModList()
        runCallback("OnFrame")
        return build.calcsTab.mainEnv.modDB:Sum("INC", nil, "NonUniqueTimeLostJewelRadius")"#,
    );
    assert_eq!(lua_sum.as_f64(), Some(40.0));
}

#[test]
fn baryanic_leylines_resolve_time_lost_radius_index_returns_upgraded_tier_at_40_and_falls_back_otherwise() {
    let latest = lua_eval("return latestTreeVersion");
    let radii = JewelRadii::for_version(pob_data::global(), latest.as_str().unwrap()).unwrap();
    let outer = |base: usize| radii.radii[radii.resolve_time_lost_radius_index(Some(base), 40.0).unwrap() - 1].outer;
    assert_eq!(outer(1), 1400.0);
    assert_eq!(outer(2), 1610.0);
    assert_eq!(outer(3), 1820.0);
    assert_eq!(outer(4), 2100.0);

    assert_eq!(radii.resolve_time_lost_radius_index(Some(1), 0.0), Some(1));
    assert_eq!(radii.resolve_time_lost_radius_index(Some(1), 39.0), Some(1));
    // The Rust signature takes the summed mod, which has no `nil`; Lua's `nil` case is checked on the oracle only.
    assert_eq!(lua_eval("return data.resolveTimeLostRadiusIndex(1, nil)").as_u64(), Some(1));

    for (base, pct) in [(1, 40.0), (2, 40.0), (3, 40.0), (4, 40.0), (1, 0.0), (1, 39.0)] {
        let lua = lua_eval(&format!("return data.resolveTimeLostRadiusIndex({base}, {pct})"));
        assert_eq!(radii.resolve_time_lost_radius_index(Some(base), pct), lua.as_u64().map(|n| n as usize), "({base}, {pct})");
    }
}
