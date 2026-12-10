//! `UpdateCheck.lua`'s update and delete lists.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::hash::sha1_file;
use crate::manifest::{Manifest, install_path};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Changes {
    /// Files of the new release to write.
    pub update: Vec<String>,
    /// Files of the installed release that the new one dropped.
    pub delete: Vec<String>,
}

impl Changes {
    pub fn is_empty(&self) -> bool {
        self.update.is_empty() && self.delete.is_empty()
    }
}

/// Remote files the local manifest lists with another sha1 or not at all, plus those it
/// agrees on that are missing or changed on disk (Lua's "Integrity check failed, it will be
/// replaced"); local files the remote manifest doesn't list. Files no manifest lists, such
/// as the user's settings and builds, are never touched.
pub fn diff(local: &Manifest, remote: &Manifest, install_dir: &Path) -> Changes {
    let update = remote
        .files
        .iter()
        .filter(|(name, sha1)| local.files.get(*name) != Some(sha1) || !matches_on_disk(install_dir, name, sha1))
        .map(|(name, _)| name.clone())
        .collect();
    let delete = local.files.keys().filter(|name| !remote.files.contains_key(*name)).cloned().collect();
    Changes { update, delete }
}

fn matches_on_disk(install_dir: &Path, name: &str, sha1: &str) -> bool {
    install_path(install_dir, name).and_then(|path| sha1_file(&path).ok()).is_some_and(|on_disk| on_disk == sha1)
}
