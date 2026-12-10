//! Where the runtime finds its files. Two roots, each resolved once per process:
//!
//! - the **data root**: the JSON game data (`*.json`, `tree/<version>.json`, ...);
//! - the **asset root**: images, laid out like the original `src/` folder
//!   (`TreeData/<version>/*.png|*.dds.zst`, `Assets/*.png`), plus `Fonts/`.
//!
//! Each root is the first of:
//! 1. the environment override (`POB_DATA_DIR` / `POB_ASSETS_DIR`);
//! 2. `<exe dir>/data` / `<exe dir>/assets` (the packaged layout);
//! 3. inside the repository the executable or working directory sits in: `<repo>/data`
//!    and `<repo>/src` (the Lua tree, from which only image files are read). Setting
//!    `POB_NO_DEV_FALLBACK` to anything but `0` or an empty string disables this step.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub const DATA_ENV: &str = "POB_DATA_DIR";
pub const ASSETS_ENV: &str = "POB_ASSETS_DIR";
pub const NO_DEV_FALLBACK_ENV: &str = "POB_NO_DEV_FALLBACK";

/// A resolved root and the rule that chose it.
#[derive(Clone, Debug)]
pub struct Root {
    pub path: PathBuf,
    pub source: Source,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Env(&'static str),
    ExeDir,
    DevRepo,
    /// Nothing exists at any candidate; the path is the packaged location, so errors
    /// name where the files were expected.
    Missing,
}

/// The data root.
pub fn data_root() -> &'static Path {
    &data().path
}

/// The asset root.
pub fn asset_root() -> &'static Path {
    &assets().path
}

/// `data/tree/<version>.json`: the table `TreeData/<version>/tree.lua` returns, as JSON.
pub fn tree_data_file(tree_version: &str) -> PathBuf {
    data_root().join("tree").join(format!("{tree_version}.json"))
}

/// The folder holding a tree version's art (`TreeData/<version>/`).
pub fn tree_art_dir(tree_version: &str) -> PathBuf {
    asset_root().join("TreeData").join(tree_version)
}

/// An image from the UI asset folder (`Assets/<name>`).
pub fn ui_asset(name: &str) -> PathBuf {
    asset_root().join("Assets").join(name)
}

/// SimpleGraphic's bitmap fonts (`<name>.tgf`, `<name>.<height>.tga`): `Fonts/` in the asset
/// root when packaged, the host's `runtime/SimpleGraphic/Fonts` in a checkout.
pub fn font_dir() -> PathBuf {
    let root = assets();
    match root.source {
        Source::DevRepo => root.path.parent().unwrap_or(&root.path).join("runtime/SimpleGraphic/Fonts"),
        _ => root.path.join("Fonts"),
    }
}

/// A text file the About popup shows (`help.txt`, `changelog.txt`): in the asset root when
/// packaged, at the repository root in a checkout, where Lua's dev mode reads `../<name>`.
pub fn app_text_file(name: &str) -> PathBuf {
    let root = assets();
    match root.source {
        Source::DevRepo => root.path.parent().unwrap_or(&root.path).join(name),
        _ => root.path.join(name),
    }
}

/// Whether the assets come from a repository checkout (Lua's dev mode).
pub fn is_dev_checkout() -> bool {
    assets().source == Source::DevRepo
}

/// Both roots and how each was chosen, one per line.
pub fn describe() -> String {
    format!("data root: {}\nasset root: {}", data(), assets())
}

impl fmt::Display for Root {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let source = match self.source {
            Source::Env(var) => format!("from {var}"),
            Source::ExeDir => "beside the executable".to_string(),
            Source::DevRepo => "repository fallback".to_string(),
            Source::Missing => "not found".to_string(),
        };
        write!(f, "{} ({source})", self.path.display())
    }
}

fn data() -> &'static Root {
    static ROOT: OnceLock<Root> = OnceLock::new();
    ROOT.get_or_init(|| resolve(DATA_ENV, "data", "data"))
}

fn assets() -> &'static Root {
    static ROOT: OnceLock<Root> = OnceLock::new();
    ROOT.get_or_init(|| resolve(ASSETS_ENV, "assets", "src"))
}

fn resolve(env: &'static str, dist_dir: &str, repo_dir: &str) -> Root {
    if let Some(path) = std::env::var_os(env).filter(|v| !v.is_empty()) {
        return Root { path: PathBuf::from(path), source: Source::Env(env) };
    }
    let exe_dir = std::env::current_exe().ok().and_then(|exe| exe.parent().map(Path::to_path_buf));
    let packaged = exe_dir.as_deref().map(|dir| dir.join(dist_dir));
    if let Some(path) = packaged.as_ref().filter(|p| p.is_dir()) {
        return Root { path: path.clone(), source: Source::ExeDir };
    }
    if dev_fallback_enabled() {
        let mut starts = exe_dir.into_iter().chain(std::env::current_dir().ok());
        if let Some(repo) = starts.find_map(|start| find_repo(&start)) {
            return Root { path: repo.join(repo_dir), source: Source::DevRepo };
        }
    }
    Root { path: packaged.unwrap_or_else(|| PathBuf::from(dist_dir)), source: Source::Missing }
}

fn dev_fallback_enabled() -> bool {
    std::env::var(NO_DEV_FALLBACK_ENV).map_or(true, |v| v.is_empty() || v == "0")
}

/// The nearest ancestor of `start` that is this workspace's checkout.
fn find_repo(start: &Path) -> Option<PathBuf> {
    start.ancestors().find(|dir| dir.join("crates/pob-data/Cargo.toml").is_file() && dir.join("data").is_dir()).map(Path::to_path_buf)
}
