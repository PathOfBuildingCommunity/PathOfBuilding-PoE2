//! `pob-export compare`: file-by-file comparison of two output trees.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq, Eq)]
pub enum Status {
    Identical,
    /// Same lines, different order (typically Lua `pairs` iteration).
    OrderOnly,
    Differs { changed_lines: usize },
    OnlyLeft,
    OnlyRight,
}

pub struct Entry {
    pub rel: String,
    pub status: Status,
}

/// Compares every file under `left` and `right` (paths matched case-insensitively,
/// line endings ignored), optionally restricted to paths starting with `prefix`.
pub fn compare(left: &Path, right: &Path, prefix: Option<&str>) -> Vec<Entry> {
    let mut files: BTreeMap<String, (Option<PathBuf>, Option<PathBuf>)> = BTreeMap::new();
    for (root, is_left) in [(left, true), (right, false)] {
        for path in walk(root) {
            let rel = path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
            if prefix.is_some_and(|p| !rel.to_lowercase().starts_with(&p.to_lowercase())) {
                continue;
            }
            let slot = files.entry(rel.to_lowercase()).or_default();
            if is_left { slot.0 = Some(path) } else { slot.1 = Some(path) }
        }
    }
    files
        .into_iter()
        .map(|(rel, pair)| {
            let status = match pair {
                (Some(a), Some(b)) => compare_files(&a, &b),
                (Some(_), None) => Status::OnlyLeft,
                _ => Status::OnlyRight,
            };
            Entry { rel, status }
        })
        .collect()
}

fn compare_files(a: &Path, b: &Path) -> Status {
    let (Ok(a), Ok(b)) = (std::fs::read(a), std::fs::read(b)) else {
        return Status::Differs { changed_lines: usize::MAX };
    };
    if a == b {
        return Status::Identical;
    }
    let a = String::from_utf8_lossy(&a).replace("\r\n", "\n");
    let b = String::from_utf8_lossy(&b).replace("\r\n", "\n");
    if a == b {
        return Status::Identical;
    }
    let mut la: Vec<&str> = a.lines().collect();
    let mut lb: Vec<&str> = b.lines().collect();
    let changed = la.iter().zip(&lb).filter(|(x, y)| x != y).count() + la.len().abs_diff(lb.len());
    la.sort_unstable();
    lb.sort_unstable();
    if la == lb { Status::OrderOnly } else { Status::Differs { changed_lines: changed } }
}

fn walk(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() { stack.push(p) } else { out.push(p) }
        }
    }
    out
}
