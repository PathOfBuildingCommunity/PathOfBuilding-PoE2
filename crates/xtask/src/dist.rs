//! The standalone release folder: the two executables, the data root and the asset root
//! that `pob_data::paths` finds beside them.

use std::fmt;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};

pub const FOLDER_NAME: &str = "PathOfBuilding-PoE2";

const BINARIES: &[&str] = &["pob", "pob-cli"];

/// `src/` folders whose images are packaged under `assets/` with the same relative layout.
const ASSET_DIRS: &[&str] = &["TreeData", "Assets"];

/// SimpleGraphic bitmap font faces drawn from their atlases, copied from
/// `runtime/SimpleGraphic/Fonts` to `assets/Fonts` (`pob_data::paths::font_dir`).
const FONT_FACES: &[&str] = &["Liberation Sans Bold"];

/// Repository-root text files the About popup shows, copied to the top of `assets/`
/// (`pob_data::paths::app_text_file`).
const TEXT_FILES: &[&str] = &["help.txt", "changelog.txt"];

/// What the executables load as images; the rest of `src/` (Lua code, the raw `tree.json`
/// exports, ...) stays behind.
const IMAGE_SUFFIXES: &[&str] = &[".png", ".jpg", ".jpeg", ".webp", ".dds", ".dds.zst"];

pub struct Summary {
    out: String,
    data_files: usize,
    image_files: usize,
    text_files: usize,
    bytes: u64,
}

impl fmt::Display for Summary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mb = self.bytes as f64 / 1e6;
        write!(f, "{}: {} executables, {} data files, {} images, {} text files, {mb:.1} MB", self.out, BINARIES.len(), self.data_files, self.image_files, self.text_files)
    }
}

pub fn build_release(root: &Path) -> Result<()> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut cmd = Command::new(cargo);
    cmd.current_dir(root).args(["build", "--release"]);
    for bin in BINARIES {
        cmd.args(["--bin", bin]);
    }
    let status = cmd.status().context("running cargo build")?;
    if !status.success() {
        bail!("cargo build failed ({status})");
    }
    Ok(())
}

/// Replaces `out` with a fresh copy of the release executables in `release_dir`, `data/`,
/// the images under `src/` and the About popup's text files.
pub fn assemble(root: &Path, release_dir: &Path, out: &Path) -> Result<Summary> {
    if out.exists() {
        std::fs::remove_dir_all(out).with_context(|| format!("removing {}", out.display()))?;
    }
    std::fs::create_dir_all(out)?;
    let mut summary = Summary { out: out.display().to_string(), data_files: 0, image_files: 0, text_files: 0, bytes: 0 };
    for bin in BINARIES {
        let name = format!("{bin}{}", std::env::consts::EXE_SUFFIX);
        let from = release_dir.join(&name);
        summary.bytes += std::fs::copy(&from, out.join(&name)).with_context(|| format!("copying {} (build it first)", from.display()))?;
    }
    let (count, bytes) = copy_tree(&root.join("data"), &out.join("data"), &|_| true)?;
    summary.data_files = count;
    summary.bytes += bytes;
    for dir in ASSET_DIRS {
        let (count, bytes) = copy_tree(&root.join("src").join(dir), &out.join("assets").join(dir), &is_image)?;
        summary.image_files += count;
        summary.bytes += bytes;
    }
    let fonts = root.join("runtime/SimpleGraphic/Fonts");
    let (count, bytes) = copy_tree(&fonts, &out.join("assets/Fonts"), &|name| FONT_FACES.iter().any(|face| is_font_file(name, face)))?;
    summary.image_files += count;
    summary.bytes += bytes;
    std::fs::create_dir_all(out.join("assets"))?;
    for name in TEXT_FILES {
        let from = root.join(name);
        summary.bytes += std::fs::copy(&from, out.join("assets").join(name)).with_context(|| format!("copying {}", from.display()))?;
        summary.text_files += 1;
    }
    Ok(summary)
}

/// The update assets of the release folder `out`, written beside it: `manifest.xml` inside,
/// then the zip, its `.sha256` and `manifest-<platform>.xml` (`pob_update::publish`).
pub fn publish(out: &Path) -> Result<pob_update::Published> {
    let parent = out.parent().context("the release folder has no parent folder")?;
    pob_update::publish(out, env!("CARGO_PKG_VERSION"), &pob_update::platform(), parent)
}

/// Copies the files of `from` that `keep` accepts into `to`, recursively; returns the
/// file count and byte total.
fn copy_tree(from: &Path, to: &Path, keep: &dyn Fn(&str) -> bool) -> Result<(usize, u64)> {
    let mut totals = (0, 0);
    let entries = std::fs::read_dir(from).with_context(|| format!("reading {}", from.display()))?;
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            let (count, bytes) = copy_tree(&path, &to.join(&name), keep)?;
            totals = (totals.0 + count, totals.1 + bytes);
            continue;
        }
        if !keep(&name) {
            continue;
        }
        std::fs::create_dir_all(to)?;
        let bytes = std::fs::copy(&path, to.join(&name)).with_context(|| format!("copying {}", path.display()))?;
        totals = (totals.0 + 1, totals.1 + bytes);
    }
    Ok(totals)
}

/// `<face>.tgf` or `<face>.<height>.tga`.
fn is_font_file(name: &str, face: &str) -> bool {
    let Some(rest) = name.strip_prefix(face).and_then(|r| r.strip_prefix('.')) else { return false };
    rest == "tgf" || rest.strip_suffix(".tga").is_some_and(|h| h.parse::<u32>().is_ok())
}

fn is_image(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    IMAGE_SUFFIXES.iter().any(|suffix| lower.ends_with(suffix))
}

#[cfg(test)]
mod tests;
