//! `calcs.initEnv(build, "MAIN")` parity: builds generated through the Lua UI are loaded
//! by both implementations and their environments compared.
//!
//! Mod lists are compared as multisets of `formatSourceMod` lines, and conditions, skill
//! types and flags as sets: the Lua stores mods in hash tables and iterates passive
//! nodes, explode sources and granted skills in hash order. Minions are created the way
//! the prologue of `calcs.perform` does: a fresh database, then `createMinionSkills`.

mod common;

use common::{Case, cases, lua_dump, rust_dump};
use pob_oracle::Oracle;

#[test]
fn init_env_matches_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("booting the Lua oracle");
    common::prepare(&oracle);
    let mut failures = Vec::new();
    for case in cases(&oracle) {
        let (xml, lua) = lua_dump(&oracle, &case);
        let rust = rust_dump(&xml);
        let mut diffs = Vec::new();
        common::diff("", &lua, &rust, &mut diffs);
        if !diffs.is_empty() {
            failures.push(report(&case, &diffs));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

fn report(case: &Case, diffs: &[String]) -> String {
    let shown = diffs.iter().take(60).map(String::as_str).collect::<Vec<_>>().join("\n  ");
    format!("{}: {} differences (lua vs rust)\n  {shown}", case.name, diffs.len())
}
