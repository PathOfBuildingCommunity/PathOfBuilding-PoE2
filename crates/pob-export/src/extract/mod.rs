//! Pulls the files the exporter reads out of the game's bundles (`GGPKData:ExtractFiles`).
//!
//! The original tool shells out to `bun_extract_file.exe`; that path is kept and
//! preferred when the binary exists. Otherwise the bundles are read natively.

pub mod needed;

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};

use crate::bundle::{BundleCache, BundleIndex, FileRecord};

pub enum Backend {
    Bun(PathBuf),
    Native(Box<BundleIndex>),
}

pub struct Extractor {
    game_dir: PathBuf,
    out_dir: PathBuf,
    backend: Backend,
}

impl Extractor {
    /// Uses `bun` when given or found, else reads the bundles natively.
    pub fn new(game_dir: &Path, out_dir: &Path, bun: Option<PathBuf>) -> Result<Self> {
        let backend = match bun.filter(|p| p.exists()) {
            Some(exe) => Backend::Bun(exe),
            None => Backend::Native(Box::new(BundleIndex::open(game_dir)?)),
        };
        std::fs::create_dir_all(out_dir)?;
        Ok(Self { game_dir: game_dir.to_path_buf(), out_dir: out_dir.to_path_buf(), backend })
    }

    /// `GGPKData:CleanDir`: deletes the previously extracted `Data` and `Metadata`
    /// folders before a re-export, so files dropped from the game don't linger.
    pub fn clean_dir(out_dir: &Path) -> Result<()> {
        for dir in ["data", "metadata"] {
            let path = out_dir.join(dir);
            if path.exists() {
                std::fs::remove_dir_all(&path).with_context(|| format!("deleting {}", path.display()))?;
            }
        }
        Ok(())
    }

    pub fn backend_name(&self) -> String {
        match &self.backend {
            Backend::Bun(exe) => format!("bun_extract_file ({})", exe.display()),
            Backend::Native(_) => "native bundle reader".into(),
        }
    }

    /// Extracts everything `GetNeededFiles` lists: the tables and item templates by
    /// name, then the object templates and stat descriptions by regex.
    pub fn extract_needed(&self) -> Result<usize> {
        let mut names: Vec<String> = needed::DAT_FILES.iter().map(|f| format!("{f}c64")).collect();
        names.extend(needed::IT_FILES.iter().map(|s| s.to_string()));
        let mut count = self.extract(&names, false)?;
        let patterns: Vec<String> = needed::OT_PATTERNS.iter().chain(needed::CSD_PATTERNS).map(|s| s.to_string()).collect();
        count += self.extract(&patterns, true)?;
        Ok(count)
    }

    /// Extracts `names` (exact paths, or regexes when `regex`), lower-cased as the original manifest is.
    pub fn extract(&self, names: &[String], regex: bool) -> Result<usize> {
        let names: Vec<String> = names.iter().map(|n| n.to_lowercase()).collect();
        match &self.backend {
            Backend::Bun(exe) => self.extract_with_bun(exe, &names, regex),
            Backend::Native(index) => self.extract_native(index, &names, regex),
        }
    }

    fn extract_with_bun(&self, exe: &Path, names: &[String], regex: bool) -> Result<usize> {
        let mut cmd = Command::new(exe);
        cmd.current_dir(&self.out_dir).arg("extract-files");
        if regex {
            cmd.arg("--regex");
        }
        cmd.arg(&self.game_dir).arg(".").stdin(Stdio::piped());
        let mut child = cmd.spawn().with_context(|| format!("starting {}", exe.display()))?;
        let mut stdin = child.stdin.take().expect("piped stdin");
        for name in names {
            writeln!(stdin, "{name}")?;
        }
        drop(stdin);
        let status = child.wait()?;
        if !status.success() {
            bail!("{} exited with {status}", exe.display());
        }
        Ok(names.len())
    }

    fn extract_native(&self, index: &BundleIndex, names: &[String], regex: bool) -> Result<usize> {
        let selected = if regex { select_by_regex(index, names)? } else { select_by_name(index, names) };
        let mut selected: Vec<(&str, FileRecord)> = selected;
        selected.sort_by(|a, b| index.bundle_of(a.1).cmp(index.bundle_of(b.1)).then(a.1.offset.cmp(&b.1.offset)));
        let mut cache = BundleCache::default();
        for (path, record) in &selected {
            let bytes = index.read(*record, &mut cache)?;
            let dest = self.out_dir.join(path);
            std::fs::create_dir_all(dest.parent().unwrap())?;
            std::fs::write(&dest, bytes).with_context(|| format!("writing {}", dest.display()))?;
        }
        Ok(selected.len())
    }
}

fn select_by_name<'a>(index: &'a BundleIndex, names: &[String]) -> Vec<(&'a str, FileRecord)> {
    let by_lower: HashMap<String, (&str, FileRecord)> =
        index.files.iter().map(|(p, r)| (p.to_lowercase(), (p.as_str(), *r))).collect();
    let mut out = Vec::new();
    for name in names {
        match by_lower.get(name) {
            Some(hit) => out.push(*hit),
            None => eprintln!("not in index: {name}"),
        }
    }
    out
}

fn select_by_regex<'a>(index: &'a BundleIndex, patterns: &[String]) -> Result<Vec<(&'a str, FileRecord)>> {
    let set = regex::RegexSet::new(patterns).context("compiling extraction regexes")?;
    Ok(index.files.iter().filter(|(p, _)| set.is_match(p)).map(|(p, r)| (p.as_str(), *r)).collect())
}
