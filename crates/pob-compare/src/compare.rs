//! Loading each build in the Lua and in `pob-cli`, and comparing the outputs.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use anyhow::{Context, Result, bail};
use pob_oracle::Oracle;
use serde_json::{Map, Value as Json};

use crate::args::Options;
use crate::report::{self, BuildResult, Diff, SavedCheck};

/// `true` when Rust matched the Lua on every build.
pub fn run(options: &Options) -> Result<bool> {
    let files = build_files(&options.inputs)?;
    if files.is_empty() {
        bail!("no .xml builds found");
    }
    let cli = pob_cli_path()?;
    let root = match &options.lua_root {
        Some(root) => root.canonicalize().with_context(|| format!("Lua root {}", root.display()))?,
        None => Oracle::repo_root(),
    };
    let started = Instant::now();
    let oracle = Oracle::boot_quiet(&root).with_context(|| format!("booting the Lua in {}", plain(&root.join("src"))))?;
    println!("Lua: {}  ({:.1}s to boot)", plain(&root.join("src")), started.elapsed().as_secs_f64());
    let base = common_base(&files);
    let mut all_match = true;
    for file in &files {
        let started = Instant::now();
        let result = compare_build(&oracle, &cli, file, &options.stats)
            .with_context(|| format!("comparing {}", file.display()))?;
        all_match &= result.rust_vs_lua.is_empty();
        let name = file.strip_prefix(&base).unwrap_or(file).display().to_string();
        report::print_build(&name, &result, started.elapsed(), options);
    }
    report::print_total(files.len(), all_match, started.elapsed());
    Ok(all_match)
}

fn compare_build(oracle: &Oracle, cli: &Path, file: &Path, only: &[String]) -> Result<BuildResult> {
    let xml = std::fs::read_to_string(file)?;
    // `loadBuildFromXML` keeps per-socket radius jewel caches from the previous build.
    oracle.new_build()?;
    oracle.load_build_xml(&xml)?;
    let lua = keep(oracle.main_output()?, only);
    let rust = keep(rust_output(cli, file)?, only);
    let rust_vs_lua = lua
        .iter()
        .filter(|(k, v)| rust.get(*k).is_none_or(|r| !same(v, r)))
        .map(|(k, v)| Diff { stat: k.clone(), lua: Some(v.clone()), rust: rust.get(k).cloned() })
        .chain(rust.iter().filter(|(k, _)| !lua.contains_key(*k)).map(|(k, v)| Diff { stat: k.clone(), lua: None, rust: Some(v.clone()) }))
        .collect();
    let saved = saved_stats(&xml).into_iter().filter(|(stat, _)| only.is_empty() || only.contains(stat)).map(|(stat, value)| {
        let rust_value = rust.get(&stat).and_then(Json::as_f64);
        let lua_value = lua.get(&stat).and_then(Json::as_f64);
        SavedCheck { stat, saved: value, lua: lua_value, rust: rust_value }
    });
    Ok(BuildResult { stats: lua.len(), rust_vs_lua, saved: saved.collect() })
}

fn rust_output(cli: &Path, file: &Path) -> Result<Map<String, Json>> {
    let out = Command::new(cli).arg("calc").arg(file).arg("--json").output().context("running pob-cli")?;
    if !out.status.success() {
        bail!("pob-cli failed: {}", String::from_utf8_lossy(&out.stderr).trim());
    }
    match serde_json::from_slice(&out.stdout)? {
        Json::Object(map) => Ok(map),
        _ => bail!("pob-cli did not print a JSON object"),
    }
}

fn keep(mut map: Map<String, Json>, only: &[String]) -> Map<String, Json> {
    if !only.is_empty() {
        map.retain(|k, _| only.contains(k));
    }
    map
}

/// The `<PlayerStat>` values the saving PoB wrote, from Lua `tostring` (14 significant digits).
fn saved_stats(xml: &str) -> Vec<(String, f64)> {
    xml.lines()
        .filter_map(|line| {
            let rest = line.trim().strip_prefix("<PlayerStat ")?;
            let stat = rest.split("stat=\"").nth(1)?.split('"').next()?;
            let value = rest.split("value=\"").nth(1)?.split('"').next()?;
            Some((stat.to_string(), value.parse().ok()?))
        })
        .collect()
}

fn same(a: &Json, b: &Json) -> bool {
    match (a.as_f64(), b.as_f64()) {
        (Some(x), Some(y)) => close(x, y),
        _ => a == b,
    }
}

pub fn close(x: f64, y: f64) -> bool {
    x == y || (x - y).abs() <= 1e-12 * x.abs().max(y.abs())
}

/// Absolute paths: the Lua oracle changes the working directory when it boots.
fn build_files(inputs: &[PathBuf]) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for input in inputs {
        let path = input.canonicalize().with_context(|| format!("{} not found", input.display()))?;
        if path.is_dir() {
            collect_xml(&path, &mut files)?;
        } else {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

fn collect_xml(dir: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_xml(&path, files)?;
        } else if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("xml")) {
            files.push(path);
        }
    }
    Ok(())
}

fn pob_cli_path() -> Result<PathBuf> {
    let exe = std::env::current_exe()?;
    let cli = exe.with_file_name(format!("pob-cli{}", std::env::consts::EXE_SUFFIX));
    if !cli.is_file() {
        bail!("{} not found; build it with `cargo build --release -p pob-cli` into the same target folder", cli.display());
    }
    Ok(cli)
}

/// Without the `\\?\` prefix `canonicalize` adds on Windows.
fn plain(path: &Path) -> String {
    let text = path.display().to_string();
    text.strip_prefix(r"\\?\").map_or(text.clone(), str::to_string)
}

fn common_base(files: &[PathBuf]) -> PathBuf {
    let mut base = files[0].parent().map(Path::to_path_buf).unwrap_or_default();
    while !files.iter().all(|f| f.starts_with(&base)) {
        if !base.pop() {
            break;
        }
    }
    base
}
