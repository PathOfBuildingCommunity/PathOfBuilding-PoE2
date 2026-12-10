//! `GetCloudProvider(path)` (`_SimpleGraphic.def.lua`): the sync provider of the sync root
//! holding a file, through the Cloud Files API as the SimpleGraphic host asks it
//! (`CfGetSyncRootInfoByPath` with `CF_SYNC_ROOT_INFO_PROVIDER`).

use std::path::Path;

/// `name, version, status`: `ProviderName`, `ProviderVersion` and `ProviderStatus`
/// (`CF_SYNC_PROVIDER_STATUS`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CloudProvider {
    pub name: String,
    pub version: String,
    pub status: u32,
}

/// The provider, or `None` when the file is under no sync root (or not on Windows).
#[cfg(windows)]
pub fn cloud_provider(path: &Path) -> Option<CloudProvider> {
    use std::os::windows::ffi::OsStrExt;

    use windows_sys::Win32::Storage::CloudFilters::{CF_SYNC_ROOT_INFO_PROVIDER, CF_SYNC_ROOT_PROVIDER_INFO, CfGetSyncRootInfoByPath};

    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let mut info = CF_SYNC_ROOT_PROVIDER_INFO::default();
    let mut returned = 0u32;
    // SAFETY: `wide` is NUL-terminated and `info` is a writable buffer of the size passed.
    let hr = unsafe {
        CfGetSyncRootInfoByPath(wide.as_ptr(), CF_SYNC_ROOT_INFO_PROVIDER, (&raw mut info).cast(), size_of::<CF_SYNC_ROOT_PROVIDER_INFO>() as u32, &mut returned)
    };
    if hr < 0 {
        return None;
    }
    Some(CloudProvider { name: wide_str(&info.ProviderName), version: wide_str(&info.ProviderVersion), status: info.ProviderStatus })
}

#[cfg(not(windows))]
pub fn cloud_provider(_path: &Path) -> Option<CloudProvider> {
    None
}

#[cfg(windows)]
fn wide_str(chars: &[u16]) -> String {
    let len = chars.iter().position(|c| *c == 0).unwrap_or(chars.len());
    String::from_utf16_lossy(&chars[..len])
}
