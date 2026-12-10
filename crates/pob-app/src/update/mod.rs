//! The update check and in-place update (`launch:CheckForUpdate`, `UpdateCheck.lua`,
//! `launch:ApplyUpdate`). The newest GitHub release newer than this build is downloaded and
//! staged (`pob_update`) when it publishes a manifest for this platform and this copy is a
//! release folder with its own `manifest.xml`; otherwise its release page is offered.

mod checker;
mod http;
mod popup;
mod release;

#[cfg(test)]
mod e2e_tests;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use pob_update::{Fetch, LOCAL_MANIFEST, Manifest, ReleaseFiles, STAGING_DIR, Staged, Target};

pub use checker::{UpdateButton, UpdateChecker};
pub use http::FixtureFile;
pub use popup::{PopupAction, UpdatePopup};
pub use release::Release;
use release::newest_update;

pub const RELEASES_URL: &str = "https://api.github.com/repos/PathOfBuildingCommunity/PathOfBuilding-PoE2/releases";

#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    Available(Update),
    UpToDate,
    Failed(String),
}

/// A newer release; `staged` when it was downloaded to be applied in place.
#[derive(Clone, Debug, PartialEq)]
pub struct Update {
    pub release: Release,
    pub staged: Option<Staged>,
}

/// The release folder this executable runs from, which an update replaces files of.
#[derive(Clone, Debug)]
pub struct Install {
    pub dir: PathBuf,
    pub manifest: Manifest,
    /// `<user path>/Update`.
    pub staging: PathBuf,
    pub exe_name: String,
}

impl Install {
    /// `None` when the executable's folder has no release manifest (not a release folder).
    pub fn current(user_path: &Path) -> Option<Self> {
        let exe = std::env::current_exe().ok()?;
        let dir = exe.parent()?.to_path_buf();
        let manifest = Manifest::load(&dir.join(LOCAL_MANIFEST)).ok()?;
        Some(Self { exe_name: exe.file_name()?.to_string_lossy().into_owned(), staging: user_path.join(STAGING_DIR), dir, manifest })
    }
}

/// One check: the releases list, the newest release newer than `current`, and with an
/// install to update, its changed files staged. `progress` gets the button's text.
pub fn check(fetch: &mut dyn Fetch, current: &str, include_prereleases: bool, install: Option<&Install>, progress: &mut dyn FnMut(String)) -> Outcome {
    let body = match pob_update::get_text(fetch, RELEASES_URL) {
        Ok(body) => body,
        Err(reason) => return Outcome::Failed(pob_update::manifest_unavailable(&reason)),
    };
    if body.is_empty() {
        return Outcome::Failed("No data returned".into());
    }
    let release = match newest_update(&body, current, include_prereleases) {
        Ok(Some(release)) => release,
        Ok(None) => return Outcome::UpToDate,
        Err(e) => return Outcome::Failed(format!("{e:#}")),
    };
    let manifest_url = release.asset_url(&pob_update::manifest_name(&pob_update::platform()));
    let (Some(install), Some(manifest_url)) = (install, manifest_url) else {
        return Outcome::Available(Update { release, staged: None });
    };
    let asset_url = |name: &str| release.asset_url(name);
    let files = ReleaseFiles { manifest_url: &manifest_url, asset_url: &asset_url };
    let target = Target { install_dir: &install.dir, local: &install.manifest, staging_dir: &install.staging, relaunch: &install.exe_name };
    match pob_update::stage(fetch, &files, &target, progress) {
        Ok(Some(staged)) => Outcome::Available(Update { release, staged: Some(staged) }),
        Ok(None) => Outcome::UpToDate,
        Err(message) => Outcome::Failed(message),
    }
}
