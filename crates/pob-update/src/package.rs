//! The release assets `cargo xtask dist` writes beside the release folder: the zip, its
//! `.sha256` and the published manifest.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use zip::CompressionMethod;
use zip::write::SimpleFileOptions;

use crate::hash::sha256_file;
use crate::manifest::{LOCAL_MANIFEST, Manifest, Package, manifest_name, package_name};

/// Formats that are compressed already, stored as they are.
const STORED_SUFFIXES: &[&str] = &[".png", ".jpg", ".jpeg", ".webp", ".zst"];

pub struct Published {
    pub zip: PathBuf,
    pub checksum: PathBuf,
    pub manifest: PathBuf,
    pub files: usize,
}

/// Writes `manifest.xml` into the release folder `dist`, zips the folder under its own name
/// into `out_dir`, then writes the zip's `<zip>.sha256` and the published manifest (the
/// release folder's plus the zip) there.
pub fn publish(dist: &Path, version: &str, platform: &str, out_dir: &Path) -> Result<Published> {
    let mut manifest = Manifest::scan(dist, version, platform).with_context(|| format!("hashing {}", dist.display()))?;
    fs::write(dist.join(LOCAL_MANIFEST), manifest.to_xml())?;
    fs::create_dir_all(out_dir)?;
    let root = dist.file_name().context("the release folder has no name")?.to_string_lossy().into_owned();
    let name = package_name(platform);
    let zip = out_dir.join(&name);
    write_zip(dist, &root, manifest.files.keys().map(String::as_str).chain([LOCAL_MANIFEST]), &zip)?;
    let sha256 = sha256_file(&zip)?;
    let checksum = out_dir.join(format!("{name}.sha256"));
    fs::write(&checksum, format!("{sha256}  {name}\n"))?;
    manifest.package = Some(Package { name, root, sha256, size: fs::metadata(&zip)?.len() });
    let published = out_dir.join(manifest_name(platform));
    fs::write(&published, manifest.to_xml())?;
    Ok(Published { zip, checksum, manifest: published, files: manifest.files.len() })
}

fn write_zip<'a>(dist: &Path, root: &str, names: impl Iterator<Item = &'a str>, zip: &Path) -> Result<()> {
    let mut writer = zip::ZipWriter::new(File::create(zip).with_context(|| format!("creating {}", zip.display()))?);
    for name in names {
        let lower = name.to_ascii_lowercase();
        let method = if STORED_SUFFIXES.iter().any(|s| lower.ends_with(s)) { CompressionMethod::Stored } else { CompressionMethod::Deflated };
        writer.start_file(format!("{root}/{name}"), SimpleFileOptions::default().compression_method(method))?;
        io::copy(&mut File::open(dist.join(name))?, &mut writer).with_context(|| format!("zipping {name}"))?;
    }
    writer.finish()?;
    Ok(())
}
