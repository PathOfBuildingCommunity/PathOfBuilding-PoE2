//! Printing the comparison.

use std::time::Duration;

use serde_json::Value as Json;

use crate::args::Options;
use crate::compare::close;

pub struct Diff {
    pub stat: String,
    pub lua: Option<Json>,
    pub rust: Option<Json>,
}

pub struct SavedCheck {
    pub stat: String,
    pub saved: f64,
    pub lua: Option<f64>,
    pub rust: Option<f64>,
}

pub struct BuildResult {
    pub stats: usize,
    pub rust_vs_lua: Vec<Diff>,
    pub saved: Vec<SavedCheck>,
}

pub fn print_build(name: &str, result: &BuildResult, took: Duration, options: &Options) {
    let verdict = if result.rust_vs_lua.is_empty() { "MATCH" } else { "DIFF " };
    let mut line = format!("{verdict} {name}: rust vs lua {}/{} stats differ", result.rust_vs_lua.len(), result.stats);
    let rust_only: Vec<&SavedCheck> = result.saved.iter().filter(|c| !matches(c.rust, c.saved) && matches(c.lua, c.saved)).collect();
    if !result.saved.is_empty() {
        let equal = result.saved.iter().filter(|c| matches(c.rust, c.saved)).count();
        line += &format!("; saved stats {equal}/{} equal rust, {} differ in rust only", result.saved.len(), rust_only.len());
    }
    println!("{line}  ({:.1}s)", took.as_secs_f64());
    if options.quiet {
        return;
    }
    let limit = if options.limit == 0 { usize::MAX } else { options.limit };
    for diff in result.rust_vs_lua.iter().take(limit) {
        println!("      {}: lua {} rust {}", diff.stat, show(&diff.lua), show(&diff.rust));
    }
    if result.rust_vs_lua.len() > limit {
        println!("      ... {} more (--limit 0 shows all)", result.rust_vs_lua.len() - limit);
    }
    for check in rust_only.iter().take(limit) {
        println!("      saved {}: {} = lua, rust {}", check.stat, check.saved, check.rust.map_or("<missing>".into(), |v| v.to_string()));
    }
}

pub fn print_total(builds: usize, all_match: bool, took: Duration) {
    let verdict = if all_match { "all builds match the Lua" } else { "some builds differ from the Lua" };
    println!("{builds} builds, {verdict}  ({:.1}s)", took.as_secs_f64());
}

fn matches(value: Option<f64>, saved: f64) -> bool {
    value.is_some_and(|v| close(v, saved))
}

fn show(value: &Option<Json>) -> String {
    value.as_ref().map_or("<missing>".into(), Json::to_string)
}
