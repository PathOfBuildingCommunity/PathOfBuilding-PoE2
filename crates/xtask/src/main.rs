//! `cargo xtask <task>`: repository tasks that are not part of any crate.
//!
//! - `dist [--out DIR] [--no-build]`: builds release `pob` and `pob-cli`, assembles the
//!   standalone folder (default `<target dir>/dist/PathOfBuilding-PoE2`) with its
//!   `manifest.xml`, and writes the release assets the updater reads beside it (the zip, its
//!   `.sha256`, the published manifest); see `docs/standalone-layout.md`.

mod dist;

use std::path::{Path, PathBuf};

use anyhow::{Result, bail};

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((task, rest)) = args.split_first() else { bail!("usage: cargo xtask dist [--out DIR] [--no-build]") };
    match task.as_str() {
        "dist" => run_dist(rest),
        other => bail!("unknown task `{other}` (available: dist)"),
    }
}

fn run_dist(args: &[String]) -> Result<()> {
    let root = repo_root();
    let target = target_dir(&root);
    let mut out = target.join("dist").join(dist::FOLDER_NAME);
    let mut build = true;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--out" => {
                let Some(dir) = iter.next() else { bail!("--out needs a value") };
                out = root.join(dir);
            }
            "--no-build" => build = false,
            other => bail!("unknown option `{other}`"),
        }
    }
    if build {
        dist::build_release(&root)?;
    }
    let summary = dist::assemble(&root, &target.join("release"), &out)?;
    println!("{summary}");
    let published = dist::publish(&out)?;
    println!("{}: {} files\n{}\n{}", published.manifest.display(), published.files, published.zip.display(), published.checksum.display());
    Ok(())
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).expect("crates/xtask sits two levels below the root").to_path_buf()
}

/// `CARGO_TARGET_DIR` (relative to the root) or `<root>/target`, where cargo builds.
fn target_dir(root: &Path) -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR").filter(|v| !v.is_empty()).map_or_else(|| root.join("target"), |dir| root.join(dir))
}
