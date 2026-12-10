//! `UpdateCheck.lua`'s download half: the published manifest, the files that differ, the
//! staging folder and the plan the helper applies.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::diff::{Changes, diff};
use crate::fetch::{self, Fetch};
use crate::hash::{sha1_file, sha256_file};
use crate::manifest::{Manifest, Package, install_path};

/// The staging folder's name under the user folder (Lua's `Update/`).
pub const STAGING_DIR: &str = "Update";
pub(crate) const FILES_DIR: &str = "files";
pub(crate) const PLAN_FILE: &str = "plan.json";
pub(crate) const NEW_MANIFEST: &str = "manifest.xml";

pub const INVALID_REMOTE: &str = "Invalid remote manifest";
pub const DOWNLOAD_FAILED: &str = "One or more files couldn't be downloaded.\nCheck your internet connectivity,\nor try again later.";

/// Lua's message when the version manifest can't be downloaded.
pub fn manifest_unavailable(reason: &str) -> String {
    format!("Couldn't download version manifest.\nReason: {reason}\nCheck your internet connectivity.\nIf you are using a proxy, specify it in Options.")
}

/// Where a release's files are.
pub struct ReleaseFiles<'a> {
    pub manifest_url: &'a str,
    /// The download URL of a release asset by name.
    pub asset_url: &'a dyn Fn(&str) -> Option<String>,
}

/// The installed release being updated.
pub struct Target<'a> {
    pub install_dir: &'a Path,
    pub local: &'a Manifest,
    pub staging_dir: &'a Path,
    /// The executable to start again once the files are replaced, relative to `install_dir`.
    pub relaunch: &'a str,
}

/// What the helper does after the app exits; `plan.json` in the staging folder.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    pub version: String,
    pub install_dir: PathBuf,
    pub relaunch: String,
    pub changes: Changes,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Staged {
    pub dir: PathBuf,
    pub plan: Plan,
}

/// Downloads the published manifest and, when files differ, the release zip; extracts the
/// changed files into the staging folder and verifies each against its sha1. `None` when
/// nothing differs. `progress` gets Lua's `"Downloading <n>/<total>"`. A failure leaves no
/// staging folder behind and comes back as the message Lua shows.
pub fn stage(fetch: &mut dyn Fetch, release: &ReleaseFiles, target: &Target, progress: &mut dyn FnMut(String)) -> Result<Option<Staged>, String> {
    let text = fetch::get_text(fetch, release.manifest_url).map_err(|reason| manifest_unavailable(&reason))?;
    let remote = Manifest::parse(&text).map_err(|e| {
        eprintln!("Update check failed: invalid remote manifest ({e:#})");
        INVALID_REMOTE.to_string()
    })?;
    let Some(package) = &remote.package else { return Err(INVALID_REMOTE.into()) };
    let Some(package_url) = (release.asset_url)(&package.name) else { return Err(INVALID_REMOTE.into()) };
    let changes = diff(target.local, &remote, target.install_dir);
    if changes.is_empty() {
        return Ok(None);
    }
    let dir = target.staging_dir;
    let _ = fs::remove_dir_all(dir);
    let plan = Plan { version: remote.version.clone(), install_dir: target.install_dir.to_path_buf(), relaunch: target.relaunch.into(), changes };
    let staged = fs::create_dir_all(dir)
        .map_err(|e| e.to_string())
        .and_then(|()| extract_changed(fetch, &package_url, package, &remote, &plan.changes, dir, progress))
        .and_then(|()| write_plan(dir, &text, &plan).map_err(|e| e.to_string()));
    if let Err(reason) = staged {
        eprintln!("Update failed: {reason}");
        let _ = fs::remove_dir_all(dir);
        return Err(DOWNLOAD_FAILED.into());
    }
    Ok(Some(Staged { dir: dir.to_path_buf(), plan }))
}

/// The zip, checked against the manifest's size and sha256, then each changed file out of
/// it, checked against its sha1. The zip is removed afterwards.
fn extract_changed(fetch: &mut dyn Fetch, url: &str, package: &Package, remote: &Manifest, changes: &Changes, dir: &Path, progress: &mut dyn FnMut(String)) -> Result<(), String> {
    let total = changes.update.len();
    if total == 0 {
        return Ok(());
    }
    let zip_path = dir.join("package.zip");
    progress(format!("Downloading 1/{total}"));
    fetch::download(fetch, url, &zip_path)?;
    verify_package(&zip_path, package)?;
    let file = File::open(&zip_path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("opening {}: {e}", package.name))?;
    for (index, name) in changes.update.iter().enumerate() {
        progress(format!("Downloading {}/{total}", index + 1));
        let dest = install_path(&dir.join(FILES_DIR), name).ok_or_else(|| format!("'{name}' leaves the release folder"))?;
        extract(&mut archive, &entry_name(package, name), &dest)?;
        let sha1 = sha1_file(&dest).map_err(|e| e.to_string())?;
        if Some(&sha1) != remote.files.get(name) {
            return Err(format!("Hash mismatch on '{name}'"));
        }
    }
    drop(archive);
    let _ = fs::remove_file(&zip_path);
    Ok(())
}

fn verify_package(path: &Path, package: &Package) -> Result<(), String> {
    let size = fs::metadata(path).map_err(|e| e.to_string())?.len();
    let sha256 = sha256_file(path).map_err(|e| e.to_string())?;
    if size != package.size || sha256 != package.sha256 {
        return Err(format!("Hash mismatch on '{}'", package.name));
    }
    Ok(())
}

fn entry_name(package: &Package, name: &str) -> String {
    match package.root.is_empty() {
        true => name.to_string(),
        false => format!("{}/{name}", package.root),
    }
}

fn extract(archive: &mut zip::ZipArchive<File>, entry: &str, dest: &Path) -> Result<(), String> {
    let mut file = archive.by_name(entry).map_err(|e| format!("Couldn't extract '{entry}' ({e})"))?;
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut out = File::create(dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    io::copy(&mut file, &mut out).map_err(|e| format!("Couldn't extract '{entry}' ({e})"))?;
    Ok(())
}

fn write_plan(dir: &Path, manifest_text: &str, plan: &Plan) -> io::Result<()> {
    fs::write(dir.join(NEW_MANIFEST), manifest_text)?;
    fs::write(dir.join(PLAN_FILE), serde_json::to_string_pretty(plan)?)
}
