//! `manifest.xml`: the release version and the sha1 of every file of the release folder,
//! in the `<PoBVersion>` layout of Lua's manifest. The copy published beside a release also
//! names the zip holding the files (`<Source>`).

use std::collections::BTreeMap;
use std::io;
use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::hash::sha1_file;

/// The installed release's manifest, at the top of the release folder.
pub const LOCAL_MANIFEST: &str = "manifest.xml";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Manifest {
    pub version: String,
    /// `<os>-<arch>`: a release folder runs on one platform only.
    pub platform: String,
    /// The zip that holds the files; only the published manifest has one.
    pub package: Option<Package>,
    /// Paths relative to the release folder with `/` separators, and their sha1.
    pub files: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Package {
    /// The release asset's name.
    pub name: String,
    /// The folder inside the zip that holds the release folder's files.
    pub root: String,
    pub sha256: String,
    pub size: u64,
}

/// The platform this build runs on, as manifests and asset names write it.
pub fn platform() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}

/// The release asset holding the release folder.
pub fn package_name(platform: &str) -> String {
    format!("PathOfBuilding-PoE2-{platform}.zip")
}

/// The release asset holding the published manifest.
pub fn manifest_name(platform: &str) -> String {
    format!("manifest-{platform}.xml")
}

impl Manifest {
    /// Every file under `dir` except the manifest itself.
    pub fn scan(dir: &Path, version: &str, platform: &str) -> io::Result<Self> {
        let mut files = BTreeMap::new();
        scan_dir(dir, "", &mut files)?;
        files.remove(LOCAL_MANIFEST);
        Ok(Self { version: version.into(), platform: platform.into(), package: None, files })
    }

    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        Self::parse(&text)
    }

    /// A manifest without a version or files, or with a path leaving the release folder, is
    /// invalid.
    pub fn parse(text: &str) -> Result<Self> {
        let elements = elements(text)?;
        let Some((root, _)) = elements.first() else { bail!("no <PoBVersion> element") };
        if root != "PoBVersion" {
            bail!("the root element is <{root}>, not <PoBVersion>");
        }
        let mut manifest = Self::default();
        for (elem, attrs) in &elements[1..] {
            let attr = |key: &str| attrs.get(key).cloned().with_context(|| format!("<{elem}> has no {key}"));
            match elem.as_str() {
                "Version" => {
                    manifest.version = attr("number")?;
                    manifest.platform = attrs.get("platform").cloned().unwrap_or_default();
                }
                "Source" => {
                    let size = attr("size")?.parse().context("<Source> size")?;
                    manifest.package = Some(Package { name: attr("url")?, root: attrs.get("root").cloned().unwrap_or_default(), sha256: hex_digest(attr("sha256")?, 64)?, size });
                }
                "File" => {
                    let name = attr("name")?;
                    if install_path(Path::new(""), &name).is_none() {
                        bail!("'{name}' leaves the release folder");
                    }
                    manifest.files.insert(name, hex_digest(attr("sha1")?, 40)?);
                }
                _ => {}
            }
        }
        if manifest.version.is_empty() || manifest.files.is_empty() {
            bail!("no version or no files");
        }
        Ok(manifest)
    }

    pub fn to_xml(&self) -> String {
        let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<PoBVersion>\n");
        out.push_str(&format!("\t<Version number=\"{}\" platform=\"{}\" />\n", escape(&self.version), escape(&self.platform)));
        if let Some(p) = &self.package {
            out.push_str(&format!("\t<Source part=\"default\" url=\"{}\" root=\"{}\" sha256=\"{}\" size=\"{}\" />\n", escape(&p.name), escape(&p.root), p.sha256, p.size));
        }
        for (name, sha1) in &self.files {
            out.push_str(&format!("\t<File name=\"{}\" sha1=\"{sha1}\" />\n", escape(name)));
        }
        out.push_str("</PoBVersion>\n");
        out
    }
}

/// `name` under `dir`; `None` when it is empty, absolute or climbs out with `..`.
pub fn install_path(dir: &Path, name: &str) -> Option<PathBuf> {
    let relative = Path::new(name);
    let normal = relative.components().all(|c| matches!(c, Component::Normal(_)));
    (normal && !name.is_empty() && !name.contains(['\\', ':'])).then(|| dir.join(relative))
}

fn scan_dir(dir: &Path, prefix: &str, files: &mut BTreeMap<String, String>) -> io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if entry.file_type()?.is_dir() {
            scan_dir(&entry.path(), &format!("{name}/"), files)?;
            continue;
        }
        files.insert(name, sha1_file(&entry.path())?);
    }
    Ok(())
}

fn hex_digest(value: String, len: usize) -> Result<String> {
    if value.len() != len || !value.bytes().all(|b| b.is_ascii_hexdigit()) {
        bail!("'{value}' is not a {len}-digit hex digest");
    }
    Ok(value.to_ascii_lowercase())
}

/// The tags of the document in order, with their attributes. The manifest is a flat list of
/// empty elements under the root, so text, nesting and comments are not needed.
fn elements(text: &str) -> Result<Vec<(String, BTreeMap<String, String>)>> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('<') {
        let after = &rest[start + 1..];
        let end = after.find('>').context("unclosed tag")?;
        let tag = after[..end].trim().trim_end_matches('/').trim_end();
        rest = &after[end + 1..];
        if tag.starts_with(['?', '!', '/']) {
            continue;
        }
        let (name, attrs) = tag.split_once(char::is_whitespace).unwrap_or((tag, ""));
        out.push((name.to_string(), attributes(attrs)?));
    }
    Ok(out)
}

fn attributes(mut text: &str) -> Result<BTreeMap<String, String>> {
    let mut attrs = BTreeMap::new();
    loop {
        text = text.trim_start();
        if text.is_empty() {
            return Ok(attrs);
        }
        let (key, value) = text.split_once('=').context("attribute without a value")?;
        let value = value.trim_start();
        let quote = value.chars().next().filter(|c| matches!(c, '"' | '\'')).context("unquoted attribute")?;
        let len = value[1..].find(quote).context("unterminated attribute")?;
        attrs.insert(key.trim().to_string(), unescape(&value[1..1 + len]));
        text = &value[len + 2..];
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&")
}
