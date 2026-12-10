//! `pob-export json` run over `src/` must reproduce the committed `data/` exactly, so the
//! JSON and the Lua data modules cannot drift apart.

use std::collections::BTreeSet;
use std::path::Path;

use pob_export::luadata::{Shape, Sources, jobs};
use pob_export::paths::repo_root;

/// `data/` files with no Lua module counterpart: they are the source of truth (see
/// `data/README.md`).
const JSON_ONLY: &[&str] = &["constants", "uniques_generated"];

#[test]
fn lua_modules_match_data_json() {
    let mismatches = mismatched_jobs(|shape| !matches!(shape, Shape::Tree));
    assert!(mismatches.is_empty(), "differ from data/: {mismatches:#?}");
}

#[test]
fn tree_json_matches_tree_lua() {
    let mismatches = mismatched_jobs(|shape| matches!(shape, Shape::Tree));
    assert!(mismatches.is_empty(), "differ from data/: {mismatches:#?}");
}

#[test]
fn every_data_file_is_generated_or_json_only() {
    let root = repo_root();
    let sources = Sources { roots: vec![root.join("src")] };
    let generated: BTreeSet<String> = jobs::jobs(&sources).into_iter().map(|job| job.name).collect();
    let mut stray = Vec::new();
    for name in json_files(&root.join("data"), "") {
        if !generated.contains(&name) && !JSON_ONLY.contains(&name.as_str()) {
            stray.push(name);
        }
    }
    assert!(stray.is_empty(), "data/ files with no generator: {stray:?}");
}

/// Jobs selected by `filter` whose output is not byte-identical to `data/`, noting
/// whether they at least parse to the same JSON value.
fn mismatched_jobs(filter: impl Fn(Shape) -> bool) -> Vec<String> {
    let root = repo_root();
    let sources = Sources { roots: vec![root.join("src")] };
    let selected: Vec<_> = jobs::jobs(&sources).into_iter().filter(|job| filter(job.shape)).collect();
    assert!(!selected.is_empty(), "no jobs selected");
    let mut mismatches = Vec::new();
    for job in selected {
        let produced = jobs::run(&job, &sources).unwrap_or_else(|e| panic!("{}: {e:#}", job.module));
        let path = jobs::output_path(&root.join("data"), &job);
        let committed = std::fs::read(&path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()));
        if produced == committed {
            continue;
        }
        let parse = |bytes: &[u8]| serde_json::from_slice::<serde_json::Value>(bytes).ok();
        let same_value = parse(&produced).is_some() && parse(&produced) == parse(&committed);
        mismatches.push(format!("{} ({})", job.name, if same_value { "same value, different bytes" } else { "different value" }));
    }
    mismatches
}

/// `.json` files under `dir`, as paths relative to `data/` without the extension.
fn json_files(dir: &Path, prefix: &str) -> Vec<String> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.path().is_dir() {
            out.extend(json_files(&entry.path(), &format!("{prefix}{name}/")));
        } else if let Some(stem) = name.strip_suffix(".json") {
            out.push(format!("{prefix}{stem}"));
        }
    }
    out
}
