//! Runs a busted spec case from `spec/System` against the Rust calculations.
//!
//! The case runs in the Lua oracle exactly as busted would run it: the spec builds its
//! inputs through the Lua UI (`newBuild`, `PasteSocketGroup`, `CreateDisplayItemFromRaw`,
//! config input, ...). After every `CalcsTab:BuildOutput` the build is saved and
//! `pob_engine::load_build` + `calcs::build_output` recalculate it in Rust, and the spec's
//! reads of `build.calcsTab.mainEnv/mainOutput/calcsEnv/calcsOutput` return the Rust
//! results (see `rust_calcs.lua`), so the spec's own assertions check the Rust values.
//! Every value handed to the spec is also compared with the Lua value, and a case
//! fails when the two differ or when the spec read no Rust value at all.

#![allow(dead_code)]

mod objects;

use std::sync::{Mutex, MutexGuard, OnceLock};

use pob_calc::model::Mode;
use pob_oracle::Oracle;
use pob_oracle::mlua::{self, Lua, MultiValue, Value as LuaValue};
use serde_json::Value as Json;

const RUNNER: &str = include_str!("../../../pob-oracle/lua/busted_lite.lua");
const HARNESS: &str = include_str!("rust_calcs.lua");

static ORACLE: OnceLock<Mutex<Oracle>> = OnceLock::new();

/// Runs the spec case `name` (its describe names and test name joined by spaces) from
/// `spec/System/<file>` and panics with the reason when it fails.
pub fn run(file: &str, name: &str) {
    let oracle = oracle();
    objects::clear();
    let result = run_case(&oracle, file, name);
    objects::clear();
    if let Err(message) = result {
        panic!("{file} > {name}\n{message}");
    }
}

pub fn oracle() -> MutexGuard<'static, Oracle> {
    let lock = ORACLE.get_or_init(|| Mutex::new(boot()));
    lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn boot() -> Oracle {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("booting the Lua oracle");
    register(oracle.lua()).expect("registering the Rust calculation functions");
    let harness: mlua::Table = oracle.lua().load(HARNESS).set_name("rust_calcs").eval().expect("loading rust_calcs.lua");
    oracle.lua().globals().set("__rs_harness", harness).expect("storing the harness");
    oracle
}

fn register(lua: &Lua) -> mlua::Result<()> {
    let globals = lua.globals();
    globals.set(
        "__rs_calc",
        lua.create_function(|lua, (xml, mods, enemy_mods, alloc): (String, mlua::Table, mlua::Table, mlua::Table)| {
            calc(lua, &xml, mods, enemy_mods, alloc)
        })?,
    )?;
    globals.set("__rs_get", lua.create_function(|lua, (id, key): (usize, String)| objects::get(lua, id, key))?)?;
    globals.set(
        "__rs_call",
        lua.create_function(|lua, (id, method, args): (usize, String, MultiValue)| objects::call(lua, id, method, args))?,
    )?;
    globals.set(
        "__rs_misc_calculator",
        lua.create_function(|lua, (xml, mods, enemy_mods): (String, mlua::Table, mlua::Table)| misc_calculator(lua, &xml, mods, enemy_mods))?,
    )?;
    globals.set(
        "__rs_misc_calc",
        lua.create_function(|lua, (id, slot, raw): (usize, Option<String>, Option<String>)| objects::misc_calc(lua, id, slot, raw))?,
    )?;
    globals.set("__rs_parse_mod", lua.create_function(|lua, line: String| objects::parse_mod(lua, line))?)?;
    globals.set("__rs_gem_group_count", lua.create_function(|_, xml: String| gem_group_count(&xml))?)?;
    globals.set(
        "__rs_taken_hit",
        lua.create_function(|lua, (id, raw, ty): (usize, f64, String)| objects::taken_hit(lua, id, raw, ty))?,
    )?;
    globals.set("__rs_action_speed_mod", lua.create_function(|_, id: usize| objects::action_speed_mod(id))?)?;
    globals.set(
        "__rs_reduce_pools",
        lua.create_function(|lua, (id, damages): (usize, mlua::Table)| objects::reduce_pools(lua, id, damages))?,
    )?;
    Ok(())
}

/// `__rs_calc(xml, configMods, enemyConfigMods, allocNodes)`: the MAIN and CALCS
/// environments of the saved build plus the spec-added config mods and the spec's
/// `{ id, allocMode }` allocated nodes, as handles. CALCS reads gem state that only a MAIN
/// pass sets, so MAIN runs first, as in the UI.
fn calc(lua: &Lua, xml: &str, mods: mlua::Table, enemy_mods: mlua::Table, alloc: mlua::Table) -> mlua::Result<(LuaValue, LuaValue)> {
    pob_calc::calcs::wipe_global_cache();
    let build = load(xml, mods, enemy_mods)?;
    let mut nodes = Vec::new();
    for pair in alloc.sequence_values::<mlua::Table>() {
        let pair = pair?;
        nodes.push((pair.get::<pob_tree::NodeId>(1)?, pair.get::<u8>(2)?));
    }
    force_alloc(&build, &nodes);
    let main = pob_calc::calcs::build_output(&build, Mode::Main);
    let calcs = pob_calc::calcs::build_output(&build, Mode::Calcs);
    pob_calc::calcs::wipe_global_cache();
    Ok((objects::handle(lua, objects::Obj::Env(main))?, objects::handle(lua, objects::Obj::Env(calcs))?))
}

/// The saved build with the spec-added config mods.
fn load(xml: &str, mods: mlua::Table, enemy_mods: mlua::Table) -> mlua::Result<std::rc::Rc<pob_calc::model::CalcBuild>> {
    let build = pob_engine::load_build(xml).map_err(|e| mlua::Error::runtime(format!("Rust load_build: {e:#}")))?;
    for (store, list) in [(&build.config.mod_list, mods), (&build.config.enemy_mod_list, enemy_mods)] {
        for m in list.sequence_values::<mlua::Table>() {
            let table = objects::lua_to_table(&m?)?;
            store.add_mod(pob_core::Mod::from_table(table).map_err(mlua::Error::runtime)?);
        }
    }
    Ok(build)
}

/// Specs allocate nodes by setting `node.alloc`, `node.allocMode` and `spec.allocNodes[id]`
/// directly, without a path to them. Loading the saved build drops such unconnected
/// nodes (in Lua as in Rust), so the same `(id, allocMode)` state is set on the Rust spec.
pub fn force_alloc(build: &pob_calc::model::CalcBuild, nodes: &[(pob_tree::NodeId, u8)]) {
    let mut spec = build.spec.borrow_mut();
    for &(id, alloc_mode) in nodes {
        let Some(node) = spec.nodes.get_mut(&id) else { continue };
        node.alloc = true;
        node.alloc_mode = alloc_mode;
        spec.alloc_nodes.insert(id);
    }
}

/// `__rs_misc_calculator(xml, configMods, enemyConfigMods)`: `calcs.getMiscCalculator` on
/// the saved build, as a handle.
fn misc_calculator(lua: &Lua, xml: &str, mods: mlua::Table, enemy_mods: mlua::Table) -> mlua::Result<LuaValue> {
    pob_calc::calcs::wipe_global_cache();
    let build = load(xml, mods, enemy_mods)?;
    let calculator = pob_calc::calcs::MiscCalculator::new(&build);
    objects::handle(lua, objects::Obj::Misc(std::rc::Rc::new(calculator)))
}

/// `GlobalGemAssignments["GemGroupCount"]` of the saved build, from a MAIN pass.
fn gem_group_count(xml: &str) -> mlua::Result<f64> {
    pob_calc::calcs::wipe_global_cache();
    let build = pob_engine::load_build(xml).map_err(|e| mlua::Error::runtime(format!("Rust load_build: {e:#}")))?;
    let env = pob_calc::calcs::build_output(&build, Mode::Main);
    pob_calc::calcs::wipe_global_cache();
    Ok(pob_calc::perform::gem_group_count(&env))
}

fn run_case(oracle: &Oracle, file: &str, name: &str) -> Result<(), String> {
    let lua = oracle.lua();
    let runner: mlua::Table = lua.load(RUNNER).set_name("busted_lite").eval().map_err(|e| e.to_string())?;
    let harness: mlua::Table = lua.globals().get("__rs_harness").map_err(|e| e.to_string())?;
    let reset: mlua::Function = harness.get("reset").map_err(|e| e.to_string())?;
    reset.call::<()>(()).map_err(|e| e.to_string())?;
    let run: mlua::Function = runner.get("run").map_err(|e| e.to_string())?;
    let results: mlua::Table =
        run.call((format!("../spec/System/{file}"), "builds", name)).map_err(|e| format!("busted runner: {e}"))?;
    let results: Json = lua_to_json(lua, LuaValue::Table(results))?;
    let rows = results.as_array().cloned().unwrap_or_default();
    if rows.is_empty() {
        return Err(format!("no spec case named {name:?} in {file}"));
    }
    let mut problems = Vec::new();
    for row in &rows {
        let status = row["status"].as_str().unwrap_or("");
        if status != "success" {
            problems.push(format!("[{status}] {}", row["message"].as_str().unwrap_or("")));
        }
    }
    let state: Json = lua_to_json(lua, LuaValue::Table(harness))?;
    for error in state["calcErrors"].as_array().into_iter().flatten() {
        problems.push(format!("Rust calculation failed: {}", error.as_str().unwrap_or("")));
    }
    let mismatches: Vec<&str> = state["mismatches"].as_array().into_iter().flatten().filter_map(Json::as_str).collect();
    if !mismatches.is_empty() {
        let shown: Vec<&str> = mismatches.iter().take(20).copied().collect();
        problems.push(format!("Rust differs from Lua ({}):\n  {}", mismatches.len(), shown.join("\n  ")));
    }
    if state["rustReads"].as_f64().unwrap_or(0.0) == 0.0 && problems.is_empty() {
        problems.push("the spec read no Rust-calculated value".into());
    }
    if problems.is_empty() { Ok(()) } else { Err(problems.join("\n")) }
}

fn lua_to_json(lua: &Lua, value: LuaValue) -> Result<Json, String> {
    use mlua::LuaSerdeExt;
    let plain = strip_functions(lua, value).map_err(|e| e.to_string())?;
    lua.from_value(plain).map_err(|e| e.to_string())
}

/// The harness table also holds functions and proxies, which don't serialise.
fn strip_functions(lua: &Lua, value: LuaValue) -> mlua::Result<LuaValue> {
    let LuaValue::Table(t) = value else { return Ok(value) };
    let out = lua.create_table()?;
    for pair in t.pairs::<LuaValue, LuaValue>() {
        let (k, v) = pair?;
        match &v {
            LuaValue::Function(_) => {}
            LuaValue::Table(inner) if inner.metatable().is_some() => {}
            LuaValue::Table(_) => {
                let key_is_proxy_cache = matches!(&k, LuaValue::String(s) if s.to_str().is_ok_and(|s| s == "proxies"));
                if !key_is_proxy_cache {
                    out.set(k, strip_functions(lua, v)?)?;
                }
            }
            _ => out.set(k, v)?,
        }
    }
    Ok(LuaValue::Table(out))
}

/// One `#[test]` per spec case: `spec_cases! { "TestX_spec.lua"; test_name: "full case name", ... }`.
macro_rules! spec_cases {
    ($file:literal; $($test:ident : $name:literal),* $(,)?) => {
        $(
            #[test]
            fn $test() {
                spec_harness::run($file, $name);
            }
        )*
    };
}
pub(crate) use spec_cases;
