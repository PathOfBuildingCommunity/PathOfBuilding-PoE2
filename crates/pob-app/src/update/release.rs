//! The GitHub releases list: picking the newest release that is newer than this build.

use anyhow::{Context, Result};
use serde::Deserialize;

/// A published release offered as an update.
#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    /// The tag without a leading `v`.
    pub version: String,
    pub name: String,
    /// `YYYY/MM/DD`, as the changelog writes dates.
    pub date: String,
    pub notes: String,
    /// The release page, where the downloads are.
    pub url: String,
    pub assets: Vec<Asset>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Asset {
    pub name: String,
    #[serde(rename = "browser_download_url")]
    pub url: String,
}

impl Release {
    pub fn asset_url(&self, name: &str) -> Option<String> {
        self.assets.iter().find(|a| a.name == name).map(|a| a.url.clone())
    }
}

#[derive(Deserialize)]
struct ApiRelease {
    tag_name: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    body: Option<String>,
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    assets: Vec<Asset>,
}

/// The tag prefix of the app's releases. The repository also carries the Lua PoB's `v<version>`
/// tags, whose numbers overlap the app's; releases tagged any other way are not updates.
const TAG_PREFIX: &str = "rust-v";

/// The newest release newer than `current` in a `/releases` response; pre-releases count
/// only for beta testers. `None` when this build is up to date.
pub fn newest_update(body: &str, current: &str, include_prereleases: bool) -> Result<Option<Release>> {
    let releases: Vec<ApiRelease> = serde_json::from_str(body).context("parsing the releases list")?;
    let current = version_key(current);
    let newest = releases
        .into_iter()
        .filter(|r| !r.draft && (include_prereleases || !r.prerelease))
        .filter_map(|r| Some((r.tag_name.strip_prefix(TAG_PREFIX)?.to_string(), r)))
        .map(|(version, r)| (version_key(&version), version, r))
        .filter(|(key, _, _)| *key > current)
        .max_by(|(a, _, _), (b, _, _)| a.cmp(b));
    Ok(newest.map(|(_, version, r)| {
        let date = r.published_at.as_deref().and_then(|d| d.get(..10)).map(|d| d.replace('-', "/")).unwrap_or_default();
        let name = r.name.filter(|n| !n.trim().is_empty()).unwrap_or_else(|| version.clone());
        Release { name, version, date, notes: r.body.unwrap_or_default(), url: r.html_url, assets: r.assets }
    }))
}

/// Semantic version precedence: the numbers, then a release above its pre-releases, then the
/// pre-release identifiers (numbers below words). Trailing `.0`s and build metadata don't
/// count.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct VersionKey {
    core: Vec<u64>,
    release: bool,
    pre: Vec<Identifier>,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Identifier {
    Number(u64),
    Word(String),
}

/// `v0.24.1-beta.2` gives `[0, 24, 1]`, a pre-release, `[beta, 2]`.
pub fn version_key(version: &str) -> VersionKey {
    let version = version.trim().trim_start_matches(['v', 'V']);
    let version = version.split('+').next().unwrap_or_default();
    let (core, pre) = version.split_once('-').map_or((version, None), |(core, pre)| (core, Some(pre)));
    let mut core: Vec<u64> = core.split('.').map(|part| part.trim().parse().unwrap_or(0)).collect();
    while core.last() == Some(&0) {
        core.pop();
    }
    let identifier = |part: &str| part.parse().map_or_else(|_| Identifier::Word(part.to_string()), Identifier::Number);
    VersionKey { core, release: pre.is_none(), pre: pre.map(|p| p.split('.').map(identifier).collect()).unwrap_or_default() }
}
