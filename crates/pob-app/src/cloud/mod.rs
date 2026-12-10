//! Files a cloud provider (OneDrive and the like) keeps online only: reading one while the
//! provider can't supply it shows `main:OpenCloudErrorPopup` instead of the generic error.

mod popup;
mod provider;
#[cfg(test)]
mod tests;

use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub use popup::CloudErrorPopup;
pub use provider::{CloudProvider, cloud_provider};

/// The placeholder attributes of a file whose data is not on the disk.
const FILE_ATTRIBUTE_OFFLINE: u32 = 0x1000;
const FILE_ATTRIBUTE_RECALL_ON_OPEN: u32 = 0x4_0000;
const FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS: u32 = 0x40_0000;
const PLACEHOLDER_ATTRIBUTES: u32 = FILE_ATTRIBUTE_OFFLINE | FILE_ATTRIBUTE_RECALL_ON_OPEN | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS;

/// `ERROR_FILE_OFFLINE` and the `ERROR_CLOUD_FILE_*` codes.
const CLOUD_ERRORS: [i32; 33] = [
    358, 362, 363, 364, 365, 366, 374, 375, 377, 378, 379, 380, 381, 382, 383, 386, 387, 388, 389, 390, 391, 392, 393, 394, 395, 396, 397, 398, 404, 426, 434, 475, 4350,
];

/// A read that failed because the file is a cloud placeholder its provider didn't supply.
#[derive(Debug)]
pub struct CloudReadError {
    pub path: PathBuf,
    pub source: io::Error,
}

impl std::fmt::Display for CloudReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Cannot read file '{}': {}", self.path.display(), self.source)
    }
}

impl std::error::Error for CloudReadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

/// `std::fs::read_to_string` (an open failure keeps its `io::Error`, for `NotFound`), with
/// a cloud failure as [`CloudReadError`]: a file that opens but can't be read, as
/// `LoadXMLFile`'s "file returns nil", or one a cloud provider holds.
pub fn read_to_string(path: &Path) -> anyhow::Result<String> {
    let cloud_error = |source| anyhow::Error::new(CloudReadError { path: path.to_path_buf(), source });
    let mut file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(source) if is_cloud_read_error(path, &source) => return Err(cloud_error(source)),
        Err(source) => return Err(anyhow::Error::new(source).context(format!("reading {}", path.display()))),
    };
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).map_err(cloud_error)?;
    String::from_utf8(bytes).map_err(|e| anyhow::anyhow!("reading {}: {e}", path.display()))
}

fn is_cloud_read_error(path: &Path, error: &io::Error) -> bool {
    is_cloud_failure(file_attributes(path), error.raw_os_error())
}

/// A cloud failure: the file carries a placeholder attribute, or the error is one the Cloud
/// Files API gives.
pub fn is_cloud_failure(attributes: Option<u32>, os_error: Option<i32>) -> bool {
    attributes.is_some_and(|a| a & PLACEHOLDER_ATTRIBUTES != 0) || os_error.is_some_and(|code| CLOUD_ERRORS.contains(&code))
}

#[cfg(windows)]
fn file_attributes(path: &Path) -> Option<u32> {
    use std::os::windows::fs::MetadataExt;
    std::fs::symlink_metadata(path).ok().map(|m| m.file_attributes())
}

#[cfg(not(windows))]
fn file_attributes(_path: &Path) -> Option<u32> {
    None
}

static REPORTS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// `main:OpenCloudErrorPopup(fileName)` from code without the app at hand (the builds folder
/// scan): the app opens the popup on its next frame.
pub fn report(path: &Path) {
    REPORTS.lock().unwrap_or_else(|e| e.into_inner()).push(path.to_path_buf());
}

/// The files reported since the last call.
pub fn take_reports() -> Vec<PathBuf> {
    std::mem::take(&mut *REPORTS.lock().unwrap_or_else(|e| e.into_inner()))
}

/// Takes the reports of `path` only, so tests running at the same time keep theirs.
#[cfg(test)]
pub fn take_reports_of(path: &Path) -> usize {
    let mut reports = REPORTS.lock().unwrap_or_else(|e| e.into_inner());
    let before = reports.len();
    reports.retain(|p| p != path);
    before - reports.len()
}
