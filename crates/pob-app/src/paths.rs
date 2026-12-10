//! Where user data lives: `<Documents>/Path of Building (PoE2)/`, or the program folder of a
//! standalone copy; its `Settings.xml` and the builds folder (`main:ChangeUserPath`).

use std::path::{Path, PathBuf};

use crate::settings::Settings;

const USER_DIR: &str = "Path of Building (PoE2)";

#[derive(Clone, Debug)]
pub struct UserPaths {
    pub user_path: PathBuf,
}

impl UserPaths {
    /// `override_dir`; else the program folder of a standalone copy; else `GetUserPath()`
    /// (the Documents folder) plus the PoE2 subfolder. `None` when there is no Documents
    /// folder (`main:OpenPathPopup` then asks for one).
    pub fn resolve(override_dir: Option<PathBuf>) -> Option<Self> {
        let exe_dir = std::env::current_exe().ok().and_then(|exe| exe.parent().map(Path::to_path_buf));
        let user_path = override_dir.or_else(|| exe_dir.filter(|dir| is_standalone(dir))).or_else(|| Some(dirs::document_dir()?.join(USER_DIR)))?;
        Some(Self { user_path })
    }

    /// The folder `resolve` falls back to when asking: the home folder's PoE2 subfolder.
    pub fn fallback() -> Self {
        Self { user_path: dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")).join(USER_DIR) }
    }

    pub fn settings_file(&self) -> PathBuf {
        self.user_path.join("Settings.xml")
    }

    /// The trade data files `InitMods` rebuilds.
    pub fn data_dir(&self) -> PathBuf {
        self.user_path.join("Data")
    }

    pub fn default_build_path(&self) -> PathBuf {
        self.user_path.join("Builds")
    }

    /// The builds folder: the settings override when set, else `Builds/`.
    pub fn build_path(&self, settings: &Settings) -> PathBuf {
        settings.build_path.as_deref().filter(|p| !p.trim().is_empty()).map_or_else(|| self.default_build_path(), PathBuf::from)
    }

    /// Creates the user folder and the builds folder, as `MakeDir` does on start.
    pub fn ensure_dirs(&self, settings: &Settings) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.user_path)?;
        std::fs::create_dir_all(self.build_path(settings))
    }
}

/// `launch.installedMode` off in a packaged program folder (its `data/` beside the
/// executable, `docs/standalone-layout.md`): user data stays beside the program. An installer
/// leaves `installed.cfg` there to keep it in Documents. Repository builds use Documents, as
/// Lua's dev mode would put it in the source tree.
fn is_standalone(exe_dir: &Path) -> bool {
    exe_dir.join("data").is_dir() && !exe_dir.join("installed.cfg").exists()
}

/// `subPath` joined onto the builds folder; sub paths use `/` separators and end with one.
pub fn join_sub_path(build_path: &Path, sub_path: &str) -> PathBuf {
    sub_path.split('/').filter(|s| !s.is_empty()).fold(build_path.to_path_buf(), |p, s| p.join(s))
}
