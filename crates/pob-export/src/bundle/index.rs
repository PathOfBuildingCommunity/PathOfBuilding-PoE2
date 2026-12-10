use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};

use super::{decompress, hash, read_u32, read_u64};

#[derive(Clone, Copy, Debug)]
pub struct FileRecord {
    pub bundle: u32,
    pub offset: u32,
    pub size: u32,
}

/// The `Bundles2/_.index.bin` table: every file path and where its bytes live.
pub struct BundleIndex {
    dir: PathBuf,
    bundles: Vec<String>,
    /// Paths as stored in the index, paired with their records.
    pub files: Vec<(String, FileRecord)>,
}

impl BundleIndex {
    /// Loads the index from a Steam install directory or its `Bundles2` folder.
    pub fn open(game_dir: &Path) -> Result<Self> {
        let dir = if game_dir.join("_.index.bin").exists() { game_dir.to_path_buf() } else { game_dir.join("Bundles2") };
        let raw = std::fs::read(dir.join("_.index.bin")).with_context(|| format!("reading {}", dir.display()))?;
        let data = decompress(&raw).context("decompressing _.index.bin")?;
        let mut r = Reader { b: &data, pos: 0 };

        let bundle_count = r.u32() as usize;
        let mut bundles = Vec::with_capacity(bundle_count);
        for _ in 0..bundle_count {
            let len = r.u32() as usize;
            bundles.push(String::from_utf8_lossy(r.bytes(len)).into_owned());
            r.u32();
        }

        let file_count = r.u32() as usize;
        let mut by_hash = HashMap::with_capacity(file_count);
        for _ in 0..file_count {
            let hash = r.u64();
            let record = FileRecord { bundle: r.u32(), offset: r.u32(), size: r.u32() };
            by_hash.insert(hash, record);
        }

        let rep_count = r.u32() as usize;
        let mut reps = Vec::with_capacity(rep_count);
        for _ in 0..rep_count {
            r.u64();
            let offset = r.u32() as usize;
            let size = r.u32() as usize;
            r.u32();
            reps.push((offset, size));
        }
        let rep_data = decompress(&data[r.pos..]).context("decompressing path representations")?;

        let mut paths = Vec::with_capacity(file_count);
        for (offset, size) in reps {
            decode_paths(&rep_data[offset..offset + size], &mut paths);
        }
        let hasher = pick_hasher(&paths, &by_hash);
        let files = paths
            .into_iter()
            .filter_map(|p| by_hash.get(&hasher(&p)).map(|rec| (p, *rec)))
            .collect::<Vec<_>>();
        ensure!(!files.is_empty(), "no index paths matched a file record");
        Ok(Self { dir, bundles, files })
    }

    /// Reads one file's bytes, decompressing its bundle (cached by the caller via `BundleCache`).
    pub fn read(&self, record: FileRecord, cache: &mut BundleCache) -> Result<Vec<u8>> {
        let name = &self.bundles[record.bundle as usize];
        if cache.name.as_deref() != Some(name) {
            let path = self.dir.join(format!("{name}.bundle.bin"));
            let raw = std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
            cache.data = decompress(&raw).with_context(|| format!("decompressing {name}"))?;
            cache.name = Some(name.clone());
        }
        let start = record.offset as usize;
        Ok(cache.data[start..start + record.size as usize].to_vec())
    }

    pub fn bundle_of(&self, record: FileRecord) -> &str {
        &self.bundles[record.bundle as usize]
    }
}

/// The most recently decompressed bundle; extraction sorts files by bundle to reuse it.
#[derive(Default)]
pub struct BundleCache {
    name: Option<String>,
    data: Vec<u8>,
}

/// Path representations alternate between a "base" phase that accumulates
/// prefixes and an output phase that emits full paths built from them.
fn decode_paths(mut b: &[u8], out: &mut Vec<String>) {
    let mut bases: Vec<String> = Vec::new();
    let mut base_phase = false;
    while b.len() >= 4 {
        let index = u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
        b = &b[4..];
        if index == 0 {
            base_phase = !base_phase;
            if base_phase {
                bases.clear();
            }
            continue;
        }
        let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
        let part = String::from_utf8_lossy(&b[..end]);
        b = &b[(end + 1).min(b.len())..];
        let full = match bases.get(index - 1) {
            Some(base) => format!("{base}{part}"),
            None => part.into_owned(),
        };
        if base_phase {
            bases.push(full);
        } else {
            out.push(full);
        }
    }
}

fn pick_hasher(paths: &[String], by_hash: &HashMap<u64, FileRecord>) -> fn(&str) -> u64 {
    let sample = paths.iter().take(64);
    let murmur_hits = sample.clone().filter(|p| by_hash.contains_key(&hash::murmur64a(p))).count();
    let fnv_hits = sample.filter(|p| by_hash.contains_key(&hash::fnv1a64(p))).count();
    if murmur_hits >= fnv_hits { hash::murmur64a } else { hash::fnv1a64 }
}

struct Reader<'a> {
    b: &'a [u8],
    pos: usize,
}

impl Reader<'_> {
    fn u32(&mut self) -> u32 {
        let v = read_u32(self.b, self.pos);
        self.pos += 4;
        v
    }

    fn u64(&mut self) -> u64 {
        let v = read_u64(self.b, self.pos);
        self.pos += 8;
        v
    }

    fn bytes(&mut self, len: usize) -> &[u8] {
        let s = &self.b[self.pos..self.pos + len];
        self.pos += len;
        s
    }
}
