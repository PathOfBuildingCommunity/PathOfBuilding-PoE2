//! `pob-export json`: converts the Lua data modules under `src/` (or an export output
//! tree) into the JSON the Rust crates load from `data/`, without a Lua runtime. The
//! output matches `pob-oracle`'s `dump-data` byte for byte.

mod encode;
mod interp;
pub mod jobs;
mod lexer;
mod strlib;
#[cfg(test)]
mod tests;
pub mod value;

use std::path::Path;

use anyhow::{Context, Result};

pub use interp::{Chunk, Interp};
pub use jobs::{Job, SKILL_MAKERS, Shape, Sources, evaluate};

#[derive(Debug, Default)]
pub struct Report {
    pub written: usize,
    pub unchanged: usize,
    /// Jobs whose module is missing from every source root.
    pub skipped: Vec<String>,
}

/// Converts every module found in `sources` into `data_dir`, rewriting only files whose
/// contents change.
pub fn convert_all(sources: &Sources, data_dir: &Path) -> Result<Report> {
    let mut report = Report::default();
    for job in jobs::jobs(sources) {
        if sources.resolve(&format!("{}.lua", job.module)).is_none() {
            report.skipped.push(job.module.clone());
            continue;
        }
        let bytes = jobs::run(&job, sources).with_context(|| format!("converting {}", job.module))?;
        let path = jobs::output_path(data_dir, &job);
        if std::fs::read(&path).is_ok_and(|old| old == bytes) {
            report.unchanged += 1;
            continue;
        }
        std::fs::create_dir_all(path.parent().expect("output has a parent"))?;
        std::fs::write(&path, &bytes).with_context(|| format!("writing {}", path.display()))?;
        report.written += 1;
    }
    Ok(report)
}
