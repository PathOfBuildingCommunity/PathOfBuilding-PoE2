//! Whole DDS textures: loading, `StackTextures` (same-sized images as the layers of one
//! texture array) and `Save` to `.dds` / `.dds.zst`, as SimpleGraphic's texture handle does
//! for the asset sheet scripts.

use std::io::Read;
use std::path::Path;

use anyhow::{Context, Result, bail};

use super::{DDPF_ALPHAPIXELS, DDPF_FOURCC, DDPF_RGB, DX10_LEN, HEADER_LEN};

const DDSD_CAPS: u32 = 0x1;
const DDSD_HEIGHT: u32 = 0x2;
const DDSD_WIDTH: u32 = 0x4;
const DDSD_PITCH: u32 = 0x8;
const DDSD_PIXELFORMAT: u32 = 0x1000;
const DDSD_MIPMAPCOUNT: u32 = 0x2_0000;
const DDSD_LINEARSIZE: u32 = 0x8_0000;
const DDSCAPS_TEXTURE: u32 = 0x1000;
const DDSCAPS_MIPMAP: u32 = 0x40_0000;
const D3D10_RESOURCE_DIMENSION_TEXTURE2D: u32 = 3;

/// Pixel layouts the game's UI textures use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    Bc1,
    Bc2,
    Bc3,
    Bc7,
    Rgba8,
    Bgra8,
}

impl Layout {
    pub fn is_block(self) -> bool {
        !matches!(self, Layout::Rgba8 | Layout::Bgra8)
    }

    fn bits_per_pixel(self) -> u32 {
        match self {
            Layout::Bc1 => 4,
            Layout::Bc2 | Layout::Bc3 | Layout::Bc7 => 8,
            Layout::Rgba8 | Layout::Bgra8 => 32,
        }
    }

    fn unit_bytes(self) -> usize {
        match self {
            Layout::Bc1 => 8,
            Layout::Bc2 | Layout::Bc3 | Layout::Bc7 => 16,
            Layout::Rgba8 | Layout::Bgra8 => 4,
        }
    }

    /// Bytes of one mip level.
    pub fn level_size(self, width: u32, height: u32) -> usize {
        let (w, h) = (width.max(1) as usize, height.max(1) as usize);
        if self.is_block() { w.div_ceil(4) * h.div_ceil(4) * self.unit_bytes() } else { w * h * self.unit_bytes() }
    }

    fn from_dxgi(code: u32) -> Option<Self> {
        Some(match code {
            70..=72 => Layout::Bc1,
            73..=75 => Layout::Bc2,
            76..=78 => Layout::Bc3,
            97..=99 => Layout::Bc7,
            27..=29 => Layout::Rgba8,
            87 | 90 | 91 => Layout::Bgra8,
            _ => return None,
        })
    }

    /// The DXGI format a legacy (pre-DX10 header) pixel format maps to.
    fn legacy_dxgi(self) -> u32 {
        match self {
            Layout::Bc1 => 71,
            Layout::Bc2 => 74,
            Layout::Bc3 => 77,
            Layout::Bc7 => 98,
            Layout::Rgba8 => 28,
            Layout::Bgra8 => 87,
        }
    }
}

/// A texture array with its full mip chain: `data` holds layer 0's mips (largest first),
/// then layer 1's, and so on.
#[derive(Clone, Debug)]
pub struct Texture {
    pub width: u32,
    pub height: u32,
    pub mips: u32,
    pub layers: u32,
    pub layout: Layout,
    pub dxgi: u32,
    pub data: Vec<u8>,
}

impl Texture {
    /// Reads a `.dds` file, or a zstd-compressed `.dds.zst`.
    pub fn load(path: &Path) -> Result<Self> {
        let bytes = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
        let bytes = if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("zst")) { decompress(&bytes)? } else { bytes };
        Self::parse(&bytes).with_context(|| format!("parsing {}", path.display()))
    }

    pub fn parse(b: &[u8]) -> Result<Self> {
        if b.len() < HEADER_LEN || &b[..4] != b"DDS " {
            bail!("not a DDS file");
        }
        let u32_at = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap());
        let (height, width, mips) = (u32_at(12), u32_at(16), u32_at(28).max(1));
        let flags = u32_at(80);
        let four_cc = &b[84..88];
        let (layout, dxgi, layers, start) = if flags & DDPF_FOURCC != 0 && four_cc == b"DX10" {
            if b.len() < HEADER_LEN + DX10_LEN {
                bail!("truncated DX10 header");
            }
            let dxgi = u32_at(128);
            let layout = Layout::from_dxgi(dxgi).with_context(|| format!("unsupported DXGI format {dxgi}"))?;
            (layout, dxgi, u32_at(140).max(1), HEADER_LEN + DX10_LEN)
        } else {
            let layout = legacy_layout(flags, four_cc, u32_at(88), u32_at(92))?;
            (layout, layout.legacy_dxgi(), 1, HEADER_LEN)
        };
        let mut tex = Self { width, height, mips, layers, layout, dxgi, data: Vec::new() };
        let len = tex.layer_size() * layers as usize;
        let Some(data) = b.get(start..start + len) else { bail!("DDS payload truncated ({} of {len} bytes)", b.len() - start) };
        tex.data = data.to_vec();
        Ok(tex)
    }

    pub fn layer_size(&self) -> usize {
        (0..self.mips).map(|m| self.layout.level_size(self.width >> m, self.height >> m)).sum()
    }

    /// Bytes of one mip level of one layer.
    pub fn level(&self, layer: u32, mip: u32) -> &[u8] {
        let before: usize = (0..mip).map(|m| self.layout.level_size(self.width >> m, self.height >> m)).sum();
        let start = self.layer_size() * layer as usize + before;
        &self.data[start..start + self.layout.level_size(self.width >> mip, self.height >> mip)]
    }

    /// `StackTextures`: the layers of every texture, in order, as one array. Every input
    /// shares the first one's size and layout; the array keeps the mip levels all of them have.
    pub fn stack(textures: &[Texture]) -> Result<Texture> {
        let Some(first) = textures.first() else { bail!("no textures to stack") };
        let mips = textures.iter().map(|t| t.mips).min().unwrap_or(1);
        let mut out = Texture { width: first.width, height: first.height, mips, layers: 0, layout: first.layout, dxgi: first.dxgi, data: Vec::new() };
        for tex in textures {
            if (tex.width, tex.height, tex.layout) != (first.width, first.height, first.layout) {
                bail!("cannot stack a {}x{} {:?} texture onto {}x{} {:?}", tex.width, tex.height, tex.layout, first.width, first.height, first.layout);
            }
            for layer in 0..tex.layers {
                for mip in 0..mips {
                    out.data.extend_from_slice(tex.level(layer, mip));
                }
            }
            out.layers += tex.layers;
        }
        Ok(out)
    }

    /// The texture as a DDS file with a DX10 header (which carries the array size), with
    /// the header fields gli's `save_dds` (SimpleGraphic's writer) fills in.
    pub fn to_dds(&self) -> Vec<u8> {
        let mut h = vec![0u8; HEADER_LEN + DX10_LEN];
        let mut put = |o: usize, v: u32| h[o..o + 4].copy_from_slice(&v.to_le_bytes());
        let (size_flag, pitch) = if self.layout.is_block() { (DDSD_LINEARSIZE, self.data.len() as u32) } else { (DDSD_PITCH, self.width * 4) };
        put(4, 124);
        put(8, DDSD_CAPS | DDSD_HEIGHT | DDSD_WIDTH | DDSD_PIXELFORMAT | DDSD_MIPMAPCOUNT | size_flag);
        put(12, self.height);
        put(16, self.width);
        put(20, pitch);
        put(28, self.mips);
        put(76, 32);
        put(80, DDPF_FOURCC);
        put(88, self.layout.bits_per_pixel());
        let masks = match self.layout {
            Layout::Rgba8 => [0xFF, 0xFF00, 0xFF_0000, 0xFF00_0000],
            Layout::Bgra8 => [0xFF_0000, 0xFF00, 0xFF, 0xFF00_0000],
            _ => [0; 4],
        };
        for (i, mask) in masks.into_iter().enumerate() {
            put(92 + i * 4, mask);
        }
        put(108, DDSCAPS_TEXTURE | if self.mips > 1 { DDSCAPS_MIPMAP } else { 0 });
        put(128, self.dxgi);
        put(132, D3D10_RESOURCE_DIMENSION_TEXTURE2D);
        put(140, self.layers);
        h[..4].copy_from_slice(b"DDS ");
        h[84..88].copy_from_slice(b"DX10");
        h.extend_from_slice(&self.data);
        h
    }

    /// `Save`: writes the DDS, zstd-compressed when the name ends in `.zst`.
    pub fn save(&self, path: &Path) -> Result<()> {
        let dds = self.to_dds();
        let bytes = if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("zst")) { compress(&dds) } else { dds };
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, bytes).with_context(|| format!("writing {}", path.display()))
    }
}

pub fn decompress(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    ruzstd::decoding::StreamingDecoder::new(bytes).map_err(|e| anyhow::anyhow!("zstd: {e}"))?.read_to_end(&mut out).context("zstd")?;
    Ok(out)
}

pub fn compress(bytes: &[u8]) -> Vec<u8> {
    ruzstd::encoding::compress_to_vec(bytes, ruzstd::encoding::CompressionLevel::Fastest)
}

fn legacy_layout(flags: u32, four_cc: &[u8], bit_count: u32, red_mask: u32) -> Result<Layout> {
    if flags & DDPF_FOURCC != 0 {
        return Ok(match four_cc {
            b"DXT1" => Layout::Bc1,
            b"DXT2" | b"DXT3" => Layout::Bc2,
            b"DXT4" | b"DXT5" => Layout::Bc3,
            _ => bail!("unsupported FourCC {:?}", String::from_utf8_lossy(four_cc)),
        });
    }
    if flags & DDPF_RGB == 0 || bit_count != 32 || flags & DDPF_ALPHAPIXELS == 0 {
        bail!("unsupported uncompressed pixel format ({bit_count} bits, flags {flags:#x})");
    }
    Ok(if red_mask == 0xFF { Layout::Rgba8 } else { Layout::Bgra8 })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 4x4 RGBA texture with mips 4x4, 2x2, 1x1, every byte set to `fill`.
    fn rgba(fill: u8) -> Texture {
        let data = vec![fill; (16 + 4 + 1) * 4];
        Texture { width: 4, height: 4, mips: 3, layers: 1, layout: Layout::Rgba8, dxgi: 28, data }
    }

    #[test]
    fn stacks_layers_with_the_common_mips() {
        let mut two_mips = rgba(2);
        two_mips.mips = 2;
        two_mips.data.truncate((16 + 4) * 4);
        let stacked = Texture::stack(&[rgba(1), two_mips]).unwrap();
        assert_eq!((stacked.layers, stacked.mips), (2, 2));
        assert_eq!(stacked.level(0, 1), [1; 16]);
        assert_eq!(stacked.level(1, 0), [2; 64]);
        let mut other = rgba(3);
        other.width = 8;
        assert!(Texture::stack(&[rgba(1), other]).is_err());
    }

    #[test]
    fn saves_and_loads_zstd_dds() {
        let stacked = Texture::stack(&[rgba(7), rgba(9)]).unwrap();
        let path = std::env::temp_dir().join(format!("pob-export-dds-{}.dds.zst", std::process::id()));
        stacked.save(&path).unwrap();
        let loaded = Texture::load(&path);
        let _ = std::fs::remove_file(&path);
        let loaded = loaded.unwrap();
        assert_eq!((loaded.width, loaded.height, loaded.mips, loaded.layers, loaded.layout), (4, 4, 3, 2, Layout::Rgba8));
        assert_eq!(loaded.data, stacked.data);
        assert_eq!(loaded.decode(1).pixel(3, 3), [9; 4]);
    }
}
