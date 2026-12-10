//! `spec/System/TestStatDescriber_spec.lua`: loading scopes by name and describing stats.
//! Each case also runs the Lua `Modules/StatDescriber` on the same input.

use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

use pob_data::stat_describer::{StatRange, describe_stats};
use pob_oracle::Oracle;

static ORACLE: OnceLock<Mutex<Oracle>> = OnceLock::new();

/// The spec's case body: describing `stats` in `scope` succeeds with `expected_lines`
/// lines, or fails when `expected_lines` is `None`.
fn check(scope: &str, stats: &[(&str, f64)], expected_lines: Option<usize>) {
    let ranges: BTreeMap<String, StatRange> = stats.iter().map(|&(id, v)| (id.to_string(), StatRange::fixed(v))).collect();
    let got = describe_stats(&ranges, scope, false).map(|(lines, _)| lines.len());
    match expected_lines {
        Some(n) => assert_eq!(got.as_ref().ok(), Some(&n), "{scope}: {got:?}"),
        None => assert!(got.is_err(), "{scope} loaded: {got:?}"),
    }
    assert_eq!(lua_line_count(scope, stats), expected_lines, "Lua describe in {scope}");
}

/// `#describe(stats, scope)` in Lua; `None` when it raises.
fn lua_line_count(scope: &str, stats: &[(&str, f64)]) -> Option<usize> {
    let fields: String = stats.iter().map(|(id, v)| format!("[{id:?}] = {v}, ")).collect();
    let code = format!(
        r#"local ok, out, lineMap = pcall(require("Modules/StatDescriber"), {{ {fields}}}, {scope:?})
        return ok and type(out) == "table" and type(lineMap) == "table" and #out or false"#
    );
    let oracle = ORACLE.get_or_init(|| Mutex::new(Oracle::boot(&Oracle::repo_root()).unwrap()));
    let oracle = oracle.lock().unwrap_or_else(|e| e.into_inner());
    oracle.eval_json(&code).unwrap().as_u64().map(|n| n as usize)
}

#[test]
fn should_load_lowercase_prefixed_herald_scope() {
    check("specific_skill_stat_descriptions/herald_of_thunder_statset_1", &[], Some(0));
}

#[test]
fn should_load_herald_scope_without_prefix() {
    check("herald_of_thunder_statset_1", &[], Some(0));
}

#[test]
fn should_load_alchemist_boon_scope() {
    check("alchemist_boon", &[], Some(0));
}

#[test]
fn should_load_skill_stat_descriptions() {
    check("skill_stat_descriptions", &[], Some(0));
}

#[test]
fn should_generate_output_for_life_stat() {
    check("stat_descriptions", &[("base_maximum_life", 50.0)], Some(1));
}

#[test]
fn should_generate_output_for_alchemist_boon_flask_recovery() {
    check("alchemist_boon", &[("recovery_from_flasks_applies_to_allies_in_presence_%", 30.0)], Some(1));
}

#[test]
fn should_generate_output_for_fireball_area_radius() {
    check("fireball", &[("active_skill_base_area_of_effect_radius", 15.0)], Some(1));
}

#[test]
fn should_fail_for_nonexistent_scope() {
    check("definitely_nonexistent_scope_12345", &[], None);
}

#[test]
fn should_fail_for_nonexistent_prefixed_scope() {
    check("specific_skill_stat_descriptions/definitely_nonexistent_scope_12345", &[], None);
}
