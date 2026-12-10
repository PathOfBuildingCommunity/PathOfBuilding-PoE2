//! In-place updates of the standalone release (`UpdateCheck.lua`, `UpdateApply.lua`,
//! `launch:ApplyUpdate`).
//!
//! `cargo xtask dist` writes a manifest of every file's sha1 into the release folder, zips
//! the folder and writes a release manifest that adds the zip's name and sha256. The app
//! diffs that manifest against its own, downloads the zip, extracts and verifies only the
//! files that changed into a staging folder, and after it exits a copy of the executable
//! replaces them, deletes the files the new release dropped and starts the app again.
//!
//! The release ships one zip rather than one download per file as Lua's repository manifest
//! does: GitHub release assets are a flat list of names, which can't hold the folder layout
//! of ~1,400 files. This is Lua's zip `Source` path, so only changed files are written.

mod apply;
mod diff;
mod fetch;
mod hash;
mod helper;
mod manifest;
mod package;
mod stage;

#[cfg(test)]
mod tests;

pub use apply::{apply, read_plan};
pub use diff::{Changes, diff};
pub use fetch::{Fetch, download, get_text};
pub use hash::{sha1_file, sha256_file};
pub use helper::{APPLY_ARG, finish_previous, run_helper, spawn_helper};
pub use manifest::{LOCAL_MANIFEST, Manifest, Package, install_path, manifest_name, package_name, platform};
pub use package::{Published, publish};
pub use stage::{DOWNLOAD_FAILED, INVALID_REMOTE, Plan, ReleaseFiles, STAGING_DIR, Staged, Target, manifest_unavailable, stage};
