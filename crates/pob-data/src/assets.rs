//! Image atlases of UI art (`data.assets`, `Data/Assets.lua`) and of gem icons and gem
//! backgrounds (`data.skillAssets`, `Data/Skills/SkillAssets.lua`): for each sheet file, the
//! region of every named image.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::Result;
use serde::Deserialize;

/// Where an image sits in its sheet (the `coords` of `applyDDSCoords`).
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum DdsCoord {
    /// A whole layer of a texture array (1-based).
    Layer(u32),
    /// `[x, y, width, height, layer]` in pixels, layer 1-based.
    Region([f64; 5]),
}

impl DdsCoord {
    /// The 1-based texture array layer.
    pub fn layer(&self) -> u32 {
        match self {
            DdsCoord::Layer(layer) => *layer,
            DdsCoord::Region(r) => r[4] as u32,
        }
    }

    /// The region as `[u0, v0, u1, v1]` on a `sheet_width` x `sheet_height` sheet; a whole
    /// layer is `[0, 0, 1, 1]`.
    pub fn uv(&self, sheet_width: f64, sheet_height: f64) -> [f64; 4] {
        match self {
            DdsCoord::Layer(_) => [0.0, 0.0, 1.0, 1.0],
            DdsCoord::Region([x, y, w, h, _]) => [x / sheet_width, y / sheet_height, (x + w) / sheet_width, (y + h) / sheet_height],
        }
    }
}

/// A set of sheets, relative to the asset root under `folder`.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct AssetAtlas {
    #[serde(skip)]
    pub folder: &'static str,
    /// Sheet file name -> image name -> region.
    #[serde(rename = "ddsCoords", default)]
    pub sheets: BTreeMap<String, BTreeMap<String, DdsCoord>>,
}

/// An image found in an atlas.
#[derive(Clone, Debug, PartialEq)]
pub struct AtlasImage<'a> {
    /// The sheet, relative to the asset root (`Assets/<file>`, `Data/Skills/<file>`).
    pub sheet: PathBuf,
    pub sheet_file: &'a str,
    pub coord: DdsCoord,
}

impl AssetAtlas {
    /// `data/assets.json`: monster category icons, sheets under `Assets/`.
    pub fn load_assets(data_dir: &Path) -> Result<Self> {
        Self::load(data_dir, "assets", "Assets")
    }

    /// `data/skill_assets.json`: gem icons and gem backgrounds, sheets under `Data/Skills/`.
    pub fn load_skill_assets(data_dir: &Path) -> Result<Self> {
        Self::load(data_dir, "skill_assets", "Data/Skills")
    }

    fn load(data_dir: &Path, name: &str, folder: &'static str) -> Result<Self> {
        let mut atlas: AssetAtlas = crate::read(data_dir, name)?;
        atlas.folder = folder;
        Ok(atlas)
    }

    /// The image named `name` (a gem icon path, a skill id for its background, a monster
    /// category); names are unique across the sheets of an atlas.
    pub fn find(&self, name: &str) -> Option<AtlasImage<'_>> {
        self.sheets.iter().find_map(|(file, images)| {
            images.get(name).map(|coord| AtlasImage { sheet: Path::new(self.folder).join(file), sheet_file: file, coord: *coord })
        })
    }

    /// Every image name with its sheet file.
    pub fn images(&self) -> impl Iterator<Item = (&str, &str, &DdsCoord)> {
        self.sheets.iter().flat_map(|(file, images)| images.iter().map(move |(name, coord)| (name.as_str(), file.as_str(), coord)))
    }
}
