//! `pob-export images`: inspects textures and compares exported images with reference
//! ones pixel by pixel (the sprite sheets against the committed `.dds.zst`, the converted
//! line textures against the orbit crops cut from them).

use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::{Path, PathBuf};

use anyhow::Result;

use crate::dds::{Rgba, Texture};

/// Header facts of a `.dds` / `.dds.zst` file.
pub fn describe(path: &Path) -> Result<String> {
    let t = Texture::load(path)?;
    let bytes = dds_bytes(path)?;
    let u32_at = |o: usize| bytes.get(o..o + 4).map_or(0, |b| u32::from_le_bytes(b.try_into().unwrap()));
    Ok(format!(
        "{}: {}x{} {:?} (DXGI {}), {} mips, {} layers, {} bytes of data; header flags {:#x}, pitch {}, pf flags {:#x}, caps {:#x}/{:#x}, dx10 misc {:#x}/{:#x}",
        path.display(),
        t.width,
        t.height,
        t.layout,
        t.dxgi,
        t.mips,
        t.layers,
        t.data.len(),
        u32_at(8),
        u32_at(20),
        u32_at(80),
        u32_at(108),
        u32_at(112),
        u32_at(136),
        u32_at(144),
    ))
}

/// Pixel agreement of two images (or of all layers of two texture arrays).
#[derive(Clone, Debug, Default)]
pub struct Similarity {
    pub pixels: u64,
    pub identical: u64,
    /// Sum of absolute channel differences.
    pub abs_diff: u64,
    pub max_diff: u8,
    pub sq_diff: f64,
    /// Set when the compressed payloads are byte-identical.
    pub same_blocks: bool,
    /// Set when the whole (decompressed) DDS files are byte-identical, headers included.
    pub same_file: bool,
}

impl Similarity {
    pub fn add(&mut self, a: &[u8], b: &[u8]) {
        for (pa, pb) in a.as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0) {
            self.pixels += 1;
            if pa == pb {
                self.identical += 1;
                continue;
            }
            for (x, y) in pa.iter().zip(pb) {
                let d = x.abs_diff(*y);
                self.abs_diff += d as u64;
                self.sq_diff += (d as f64).powi(2);
                self.max_diff = self.max_diff.max(d);
            }
        }
    }

    pub fn merge(&mut self, o: &Similarity) {
        self.pixels += o.pixels;
        self.identical += o.identical;
        self.abs_diff += o.abs_diff;
        self.sq_diff += o.sq_diff;
        self.max_diff = self.max_diff.max(o.max_diff);
    }

    pub fn identical_pct(&self) -> f64 {
        if self.pixels == 0 { 100.0 } else { self.identical as f64 * 100.0 / self.pixels as f64 }
    }

    /// Peak signal-to-noise ratio over all channels; infinite when identical.
    pub fn psnr(&self) -> f64 {
        let mse = self.sq_diff / (self.pixels.max(1) * 4) as f64;
        if mse == 0.0 { f64::INFINITY } else { 10.0 * (255.0f64.powi(2) / mse).log10() }
    }

    pub fn summary(&self) -> String {
        let blocks = match (self.same_file, self.same_blocks) {
            (true, _) => ", DDS file byte-identical",
            (false, true) => ", payload byte-identical",
            _ => "",
        };
        format!(
            "{:.4}% pixels identical, mean abs diff {:.4}, max {}, PSNR {:.2} dB ({} px{blocks})",
            self.identical_pct(),
            self.abs_diff as f64 / (self.pixels.max(1) * 4) as f64,
            self.max_diff,
            self.psnr(),
            self.pixels
        )
    }
}

/// Compares two texture files: every layer's top mip, decoded.
pub fn compare_textures(a: &Path, b: &Path) -> Result<Similarity> {
    let (ta, tb) = (Texture::load(a)?, Texture::load(b)?);
    if (ta.width, ta.height, ta.layers) != (tb.width, tb.height, tb.layers) {
        anyhow::bail!("shape differs: {}x{}x{} vs {}x{}x{}", ta.width, ta.height, ta.layers, tb.width, tb.height, tb.layers);
    }
    let mut sim = Similarity::default();
    for layer in 0..ta.layers {
        sim.add(&ta.decode(layer).pixels, &tb.decode(layer).pixels);
    }
    sim.same_blocks = ta.layout == tb.layout && ta.level(0, 0).len() == tb.level(0, 0).len() && (0..ta.layers).all(|l| ta.level(l, 0) == tb.level(l, 0));
    sim.same_file = dds_bytes(a)? == dds_bytes(b)?;
    Ok(sim)
}

fn dds_bytes(path: &Path) -> Result<Vec<u8>> {
    let bytes = std::fs::read(path)?;
    if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("zst")) { crate::dds::texture::decompress(&bytes) } else { Ok(bytes) }
}

/// Compares the `.dds`/`.dds.zst`/`.png` files `left` and `right` have in common
/// (matched by relative path, case-insensitively) and lists the ones only one side has
/// (on the right, only those of the kinds the left has).
pub fn compare_dirs(left: &Path, right: &Path) -> Result<String> {
    let (l, r) = (image_files(left), image_files(right));
    let mut out = String::new();
    let mut total = Similarity::default();
    for (rel, lp) in &l {
        let Some(rp) = r.get(rel) else {
            writeln!(out, "only-left   {rel}")?;
            continue;
        };
        let result = if rel.ends_with(".png") { compare_pngs(lp, rp) } else { compare_textures(lp, rp) };
        match result {
            Ok(sim) => {
                writeln!(out, "{rel}: {}", sim.summary())?;
                total.merge(&sim);
            }
            Err(e) => writeln!(out, "{rel}: {e:#}")?,
        }
    }
    let left_kinds: Vec<&str> = l.keys().map(|k| kind(k)).collect();
    for rel in r.keys().filter(|k| !l.contains_key(*k) && left_kinds.contains(&kind(k))) {
        writeln!(out, "only-right  {rel}")?;
    }
    writeln!(out, "total: {}", total.summary())?;
    Ok(out)
}

fn compare_pngs(a: &Path, b: &Path) -> Result<Similarity> {
    let (ia, ib) = (Rgba::load_png(a)?, Rgba::load_png(b)?);
    if (ia.width, ia.height) != (ib.width, ib.height) {
        anyhow::bail!("size differs: {}x{} vs {}x{}", ia.width, ia.height, ib.width, ib.height);
    }
    let mut sim = Similarity::default();
    sim.add(&ia.pixels, &ib.pixels);
    Ok(sim)
}

fn kind(rel: &str) -> &'static str {
    if rel.ends_with(".png") { "png" } else { "dds" }
}

fn image_files(root: &Path) -> BTreeMap<String, PathBuf> {
    let mut out = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let rel = path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/").to_lowercase();
            if rel.ends_with(".dds") || rel.ends_with(".dds.zst") || rel.ends_with(".png") {
                out.insert(rel, path);
            }
        }
    }
    out
}

/// Checks the orbit images `extract_lines.scm` cut out of the converted line textures
/// (`<art>_orbit_<type><n>.png` in `orbit_dir`) against `sources`, the converted
/// texture of each `<art>_orbit_<type>` basename. Image 0 is a plain rectangle crop found
/// by search; the others are masked crops anchored at the texture's bottom-right
/// corner, compared where they are opaque.
pub fn compare_orbits(orbit_dir: &Path, sources: &[(String, PathBuf)]) -> Result<String> {
    let mut out = String::new();
    let mut total = Similarity::default();
    for (basename, source) in sources {
        let src = Rgba::load_png(source)?;
        for n in 0..10 {
            let path = orbit_dir.join(format!("{basename}{n}.png"));
            let Ok(crop) = Rgba::load_png(&path) else { continue };
            let found = if n == 0 { find_crop(&src, &crop) } else { anchored_bottom_right(&src, &crop) };
            let Some((x, y)) = found else {
                writeln!(out, "{basename}{n}: not found in {}", source.display())?;
                continue;
            };
            let sim = opaque_similarity(&src, &crop, x, y);
            writeln!(out, "{basename}{n} at {x},{y}: {}", sim.summary())?;
            total.merge(&sim);
        }
    }
    writeln!(out, "total (opaque pixels): {}", total.summary())?;
    Ok(out)
}

fn anchored_bottom_right(src: &Rgba, crop: &Rgba) -> Option<(u32, u32)> {
    Some((src.width.checked_sub(crop.width)?, src.height.checked_sub(crop.height)?))
}

/// The top-left position where `crop` matches `src` exactly on its opaque pixels, else
/// the position matching most of them.
fn find_crop(src: &Rgba, crop: &Rgba) -> Option<(u32, u32)> {
    let (max_x, max_y) = (src.width.checked_sub(crop.width)?, src.height.checked_sub(crop.height)?);
    let probes: Vec<(u32, u32)> = (0..crop.height).flat_map(|y| (0..crop.width).map(move |x| (x, y))).filter(|&(x, y)| crop.pixel(x, y)[3] == 255).collect();
    let mut best = (0usize, (0, 0));
    for y in 0..=max_y {
        for x in 0..=max_x {
            let mut hits = 0;
            for (i, &(px, py)) in probes.iter().enumerate() {
                if src.pixel(x + px, y + py) != crop.pixel(px, py) {
                    // Give up early on positions that are clearly wrong.
                    if i >= 16 && hits * 2 < i {
                        break;
                    }
                    continue;
                }
                hits += 1;
            }
            if hits == probes.len() {
                return Some((x, y));
            }
            if hits > best.0 {
                best = (hits, (x, y));
            }
        }
    }
    Some(best.1)
}

fn opaque_similarity(src: &Rgba, crop: &Rgba, x: u32, y: u32) -> Similarity {
    let mut sim = Similarity::default();
    for cy in 0..crop.height {
        for cx in 0..crop.width {
            let c = crop.pixel(cx, cy);
            if c[3] != 255 {
                continue;
            }
            sim.add(&c, &src.pixel(x + cx, y + cy));
        }
    }
    sim
}
