//! Runs `spec/System/*_spec.lua` against the original Lua implementation and writes
//! per-test results to `target/spec-baseline.json`.
//!
//! Usage: `spec-baseline [filter]` — only spec files whose name contains `filter`.

use std::sync::{Arc, Mutex};

use anyhow::Result;
use pob_oracle::Oracle;
use serde_json::{Value, json};

const RUNNER: &str = include_str!("../../lua/busted_lite.lua");

fn main() -> Result<()> {
    let root = Oracle::repo_root();
    let filter = std::env::args().nth(1).unwrap_or_default();
    let mut files: Vec<String> = std::fs::read_dir(root.join("spec/System"))?
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with("_spec.lua") && n.contains(&filter))
        .collect();
    files.sort();

    let queue = Arc::new(Mutex::new(files.clone()));
    let results = Arc::new(Mutex::new(Vec::<Value>::new()));
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).min(8);
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let (queue, results, root) = (queue.clone(), results.clone(), root.clone());
            std::thread::spawn(move || {
                loop {
                    let Some(file) = queue.lock().unwrap().pop() else { break };
                    let started = std::time::Instant::now();
                    let rows = run_file(&root, &file).unwrap_or_else(|e| {
                        vec![json!({ "name": file, "status": "error", "message": format!("{e:#}") })]
                    });
                    let failed = rows.iter().filter(|r| r["status"] != "success" && r["status"] != "pending").count();
                    eprintln!("{file}: {} tests, {failed} not passing ({:.1?})", rows.len(), started.elapsed());
                    let mut res = results.lock().unwrap();
                    for mut r in rows {
                        r["file"] = json!(file);
                        res.push(r);
                    }
                }
            })
        })
        .collect();
    for h in handles {
        h.join().expect("worker panicked");
    }

    let mut results = Arc::try_unwrap(results).unwrap().into_inner()?;
    results.sort_by(|a, b| (a["file"].as_str(), a["name"].as_str()).cmp(&(b["file"].as_str(), b["name"].as_str())));
    let count = |s: &str| results.iter().filter(|r| r["status"] == s).count();
    println!(
        "files: {}  tests: {}  success: {}  failure: {}  error: {}  pending: {}",
        files.len(),
        results.len(),
        count("success"),
        count("failure"),
        count("error"),
        count("pending")
    );
    let out = root.join("target/spec-baseline.json");
    std::fs::write(&out, serde_json::to_string_pretty(&results)?)?;
    println!("wrote {}", out.display());
    Ok(())
}

fn run_file(root: &std::path::Path, file: &str) -> Result<Vec<Value>> {
    let oracle = Oracle::boot(root)?;
    let lua = oracle.lua();
    let runner: pob_oracle::mlua::Table = lua.load(RUNNER).set_name("busted_lite").eval().map_err(|e| anyhow::anyhow!("{e}"))?;
    lua.globals().set("__busted_runner", runner)?;
    lua.globals().set("__spec_file", format!("../spec/System/{file}"))?;
    oracle.eval_json(r#"return __busted_runner.run(__spec_file, "builds")"#).map(|v| match v {
        Value::Array(a) => a,
        _ => Vec::new(),
    })
}
