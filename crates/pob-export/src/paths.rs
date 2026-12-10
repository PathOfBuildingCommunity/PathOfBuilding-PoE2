//! Where the exporter reads and writes. Script paths are relative to `src/`;
//! generated files go to `out` and shadow `src` for later reads, so a run never
//! writes into the source tree.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

pub struct Workspace {
    pub src: PathBuf,
    pub out: PathBuf,
    /// Root of the extracted game files (the original tool's `oozPath`).
    pub data: PathBuf,
}

impl Workspace {
    /// `OUT/rel` when an earlier script generated it, else `src/rel`.
    pub fn resolve(&self, rel: &str) -> PathBuf {
        let generated = self.out.join(rel);
        if generated.exists() { generated } else { self.src.join(rel) }
    }

    /// Reads a source-tree file the way Lua's text-mode `io.open(.., "r")` does on Windows.
    pub fn read_text(&self, rel: &str) -> Result<String> {
        let path = self.resolve(rel);
        let raw = std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
        Ok(text_mode_read(&String::from_utf8_lossy(&raw)))
    }

    /// Lines as Lua's `io.lines` yields them.
    pub fn read_lines(&self, rel: &str) -> Result<Vec<String>> {
        Ok(self.read_text(rel)?.split_terminator('\n').map(str::to_string).collect())
    }

    /// Writes `OUT/rel` the way Lua's text-mode `io.open(.., "w")` does on Windows.
    pub fn write_text(&self, rel: &str, contents: &str) -> Result<()> {
        let path = self.out.join(rel);
        std::fs::create_dir_all(path.parent().unwrap())?;
        std::fs::write(&path, text_mode_write(contents)).with_context(|| format!("writing {}", path.display()))
    }

    /// Reads an extracted game file by its (case-insensitive) bundle path.
    pub fn game_file(&self, name: &str) -> Option<Vec<u8>> {
        std::fs::read(self.data.join(name.to_lowercase())).ok()
    }
}

#[cfg(windows)]
fn text_mode_write(s: &str) -> String {
    s.replace('\n', "\r\n")
}

#[cfg(not(windows))]
fn text_mode_write(s: &str) -> String {
    s.to_string()
}

#[cfg(windows)]
fn text_mode_read(s: &str) -> String {
    s.replace("\r\n", "\n")
}

#[cfg(not(windows))]
fn text_mode_read(s: &str) -> String {
    s.to_string()
}

/// Entries of `dir` matching a `*`/`?` wildcard (case-insensitive), in the order
/// the OS lists them, like SimpleGraphic's `NewFileSearch`.
pub fn list_dir(dir: &Path, pattern: &str, dirs: bool) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().map(|t| t.is_dir() == dirs).unwrap_or(false))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| wildcard(pattern.as_bytes(), name.as_bytes()))
        .collect()
}

fn wildcard(p: &[u8], s: &[u8]) -> bool {
    match (p.first(), s.first()) {
        (None, None) => true,
        (Some(b'*'), _) => wildcard(&p[1..], s) || (!s.is_empty() && wildcard(p, &s[1..])),
        (Some(b'?'), Some(_)) => wildcard(&p[1..], &s[1..]),
        (Some(a), Some(b)) if a.eq_ignore_ascii_case(b) => wildcard(&p[1..], &s[1..]),
        _ => false,
    }
}

/// `p` made absolute, with forward slashes and no trailing slash (how the Lua tool
/// spells paths).
pub(crate) fn slash(p: &Path) -> String {
    let abs = std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
    abs.to_string_lossy().replace('\\', "/").trim_end_matches('/').to_string()
}

/// Repository root: the nearest ancestor of the working directory holding
/// `src/Export/spec.lua`, else the one this crate was built from.
pub fn repo_root() -> PathBuf {
    let mut dir = std::env::current_dir().ok();
    while let Some(d) = dir {
        if d.join("src/Export/spec.lua").exists() {
            return d;
        }
        dir = d.parent().map(Path::to_path_buf);
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().expect("repo root")
}
