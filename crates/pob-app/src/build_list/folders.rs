//! `FolderListControl`'s folder list (the Save As dialog): the folders directly in a sub path,
//! sorted by the build list's sort mode.

use std::cmp::Ordering;
use std::path::Path;
use std::time::UNIX_EPOCH;

use super::scan::natural_sort_less;
use crate::paths::join_sub_path;

#[derive(Clone, Debug, PartialEq)]
pub struct Folder {
    pub name: String,
    /// Seconds since the epoch.
    pub modified: Option<f64>,
}

/// `FolderListClass:BuildList`.
pub fn scan_folders(build_path: &Path, sub_path: &str, sort_mode: &str) -> Vec<Folder> {
    let Ok(entries) = std::fs::read_dir(join_sub_path(build_path, sub_path)) else { return Vec::new() };
    let mut folders: Vec<Folder> = entries
        .flatten()
        .filter_map(|entry| {
            let meta = entry.metadata().ok().filter(|m| m.is_dir())?;
            let modified = meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs_f64());
            Some(Folder { name: entry.file_name().to_string_lossy().into_owned(), modified })
        })
        .collect();
    sort_folders(&mut folders, sort_mode);
    folders
}

/// `FolderListClass:SortList`: last edited first in "EDITED" mode, otherwise (and on equal
/// times) natural name order.
pub fn sort_folders(folders: &mut [Folder], sort_mode: &str) {
    let less = |a: &Folder, b: &Folder| {
        if sort_mode == "EDITED" {
            let (ma, mb) = (a.modified.unwrap_or(0.0), b.modified.unwrap_or(0.0));
            if ma != mb {
                return ma > mb;
            }
        }
        natural_sort_less(&a.name, &b.name)
    };
    folders.sort_by(|a, b| {
        if less(a, b) {
            Ordering::Less
        } else if less(b, a) {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    });
}
