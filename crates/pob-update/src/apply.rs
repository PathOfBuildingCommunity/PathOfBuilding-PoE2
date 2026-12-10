//! `UpdateApply.lua`: the staged files moved into the release folder, the dropped files
//! deleted and the new manifest written, all or nothing.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};

use crate::manifest::{LOCAL_MANIFEST, install_path};
use crate::stage::{FILES_DIR, NEW_MANIFEST, PLAN_FILE, Plan};

/// How long a file another process holds open (an antivirus scan, the exiting app) is
/// retried, as `UpdateApply.lua` loops until it can open the destination.
const LOCKED_WAIT: Duration = Duration::from_secs(10);

const BACKUP_DIR: &str = "backup";

pub fn read_plan(staging: &Path) -> Result<Plan> {
    let path = staging.join(PLAN_FILE);
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("parsing {}", path.display()))
}

/// Applies the staged update. A failure moves every file it replaced or deleted back, so the
/// release folder stays the old release.
pub fn apply(staging: &Path) -> Result<Plan> {
    let plan = read_plan(staging)?;
    let mut journal = Journal { backup: staging.join(BACKUP_DIR), moved: Vec::new() };
    if let Err(e) = apply_changes(&plan, staging, &mut journal) {
        journal.roll_back();
        return Err(e);
    }
    for leftover in [BACKUP_DIR, FILES_DIR, PLAN_FILE, NEW_MANIFEST] {
        let path = staging.join(leftover);
        let _ = fs::remove_dir_all(&path).or_else(|_| fs::remove_file(&path));
    }
    Ok(plan)
}

fn apply_changes(plan: &Plan, staging: &Path, journal: &mut Journal) -> Result<()> {
    let install = &plan.install_dir;
    for name in &plan.changes.update {
        let dest = release_path(install, name)?;
        let staged = release_path(&staging.join(FILES_DIR), name)?;
        journal.set_aside(&dest, name)?;
        place(&staged, &dest).with_context(|| format!("updating '{}'", dest.display()))?;
    }
    for name in &plan.changes.delete {
        journal.set_aside(&release_path(install, name)?, name)?;
    }
    let manifest = install.join(LOCAL_MANIFEST);
    journal.set_aside(&manifest, LOCAL_MANIFEST)?;
    place(&staging.join(NEW_MANIFEST), &manifest).with_context(|| format!("updating '{}'", manifest.display()))
}

fn release_path(dir: &Path, name: &str) -> Result<PathBuf> {
    install_path(dir, name).with_context(|| format!("'{name}' leaves the release folder"))
}

/// The files moved out of the release folder, to put back on failure.
struct Journal {
    backup: PathBuf,
    /// Each destination touched, with where its old file went (`None`: there was none).
    moved: Vec<(PathBuf, Option<PathBuf>)>,
}

impl Journal {
    /// Moves `path`'s current file into the backup folder.
    fn set_aside(&mut self, path: &Path, name: &str) -> Result<()> {
        if !path.exists() {
            self.moved.push((path.to_path_buf(), None));
            return Ok(());
        }
        let saved = self.backup.join(name);
        place(path, &saved).with_context(|| format!("moving '{}' aside", path.display()))?;
        self.moved.push((path.to_path_buf(), Some(saved)));
        Ok(())
    }

    fn roll_back(self) {
        for (path, saved) in self.moved.into_iter().rev() {
            let _ = fs::remove_file(&path);
            if let Some(saved) = saved
                && let Err(e) = place(&saved, &path)
            {
                eprintln!("Couldn't restore '{}': {e}", path.display());
            }
        }
    }
}

/// Moves `from` to `to`, creating `to`'s folder; a copy and delete across volumes. Retried
/// while the file is held open elsewhere.
fn place(from: &Path, to: &Path) -> io::Result<()> {
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent)?;
    }
    let deadline = Instant::now() + LOCKED_WAIT;
    loop {
        let result = fs::rename(from, to).or_else(|_| fs::copy(from, to).and_then(|_| fs::remove_file(from)));
        match result {
            Err(e) if e.kind() != io::ErrorKind::NotFound && Instant::now() < deadline => std::thread::sleep(Duration::from_millis(100)),
            other => return other,
        }
    }
}
