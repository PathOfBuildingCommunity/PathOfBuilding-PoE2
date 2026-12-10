//! Reads the game's `Bundles2` archive: the `_.index.bin` file table and the
//! Oodle-compressed `*.bundle.bin` files it points into.

mod hash;
mod index;

use anyhow::{Context, Result, bail, ensure};

pub use index::{BundleCache, BundleIndex, FileRecord};

const HEADER_SIZE: usize = 60;

/// Decompresses a whole `.bundle.bin` file.
pub fn decompress(bytes: &[u8]) -> Result<Vec<u8>> {
    ensure!(bytes.len() >= HEADER_SIZE, "bundle too small ({} bytes)", bytes.len());
    let uncompressed = read_u64(bytes, 20) as usize;
    let block_count = read_u32(bytes, 36) as usize;
    let granularity = read_u32(bytes, 40) as usize;
    let sizes_end = HEADER_SIZE + block_count * 4;
    ensure!(bytes.len() >= sizes_end, "truncated bundle block table");

    let mut out = vec![0u8; uncompressed];
    let mut extractor = oozextract::Extractor::new();
    let mut src = sizes_end;
    let mut dst = 0;
    for block in 0..block_count {
        let size = read_u32(bytes, HEADER_SIZE + block * 4) as usize;
        let Some(input) = bytes.get(src..src + size) else {
            bail!("truncated bundle block {block}");
        };
        let len = granularity.min(uncompressed - dst);
        let written = extractor
            .read_from_slice(input, &mut out[dst..dst + len])
            .map_err(|e| anyhow::anyhow!("oodle block {block}: {e:?}"))
            .context("decompressing bundle")?;
        ensure!(written == len, "block {block}: expected {len} bytes, got {written}");
        src += size;
        dst += len;
    }
    Ok(out)
}

fn read_u32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}

fn read_u64(b: &[u8], o: usize) -> u64 {
    u64::from_le_bytes(b[o..o + 8].try_into().unwrap())
}
