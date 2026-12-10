//! Data sources (`main.datSources`, "Manage GGPK versions"): where a source's tables come
//! from and which spec file describes them, kept in a settings file outside `src/` (the
//! Lua tool keeps them in `src/Export/Settings.xml`).

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

/// Where extracted game files go when a source reads the game install, like the Lua
/// tool's `src/Export/ggpk` folder.
pub const EXTRACT_DIR: &str = "target/export-data";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DatSource {
    pub label: String,
    /// Game install (Steam folder or `Content.ggpk`) to extract the tables from.
    #[serde(default)]
    pub ggpk_path: String,
    /// Folder of already extracted tables; used when `ggpk_path` is empty.
    #[serde(default)]
    pub dat_file_path: String,
    /// Spec file, relative to `src/Export` unless absolute.
    #[serde(default = "default_spec")]
    pub spec: String,
}

impl DatSource {
    /// `GGPKData.oozPath`: the extracted files' folder.
    pub fn data_dir(&self, root: &Path) -> PathBuf {
        let dir = if self.ggpk_path.trim().is_empty() { self.dat_file_path.trim() } else { EXTRACT_DIR };
        root.join(dir)
    }

    pub fn spec_path(&self, root: &Path) -> PathBuf {
        let spec = if self.spec.ends_with(".lua") { self.spec.clone() } else { format!("{}.lua", self.spec) };
        root.join("src/Export").join(spec)
    }

    /// The edit popup's Save button is enabled with a name, a path and a spec file.
    pub fn is_complete(&self) -> bool {
        let filled = |s: &str| !s.trim().is_empty();
        filled(&self.label) && (filled(&self.ggpk_path) || filled(&self.dat_file_path)) && filled(&self.spec)
    }
}

fn default_spec() -> String {
    "spec.lua".into()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub sources: Vec<DatSource>,
    /// Label of the source last loaded (`<DatSource>`).
    pub current: Option<String>,
}

impl Default for Settings {
    /// One source reading `pob-export extract`'s output with the repository's spec.
    fn default() -> Self {
        let source = DatSource { label: "Default".into(), ggpk_path: String::new(), dat_file_path: EXTRACT_DIR.into(), spec: default_spec() };
        Self { current: Some(source.label.clone()), sources: vec![source] }
    }
}

impl Settings {
    /// `LoadSettings`; a missing file gives the defaults.
    pub fn load(path: &Path) -> Result<Self> {
        let Ok(text) = std::fs::read_to_string(path) else { return Ok(Self::default()) };
        let mut settings: Settings = serde_json::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
        if settings.sources.is_empty() {
            settings = Self::default();
        }
        Ok(settings)
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, serde_json::to_string_pretty(self)?).with_context(|| format!("writing {}", path.display()))
    }

    pub fn current_index(&self) -> Option<usize> {
        let label = self.current.as_ref()?;
        self.sources.iter().position(|s| &s.label == label)
    }

    /// `GGPKSourceListClass:OnSelDelete`: the last source can't be deleted.
    pub fn delete(&mut self, index: usize) -> bool {
        if self.sources.len() <= 1 || index >= self.sources.len() {
            return false;
        }
        self.sources.remove(index);
        true
    }
}
