//! Zstandard-compressed DDS texture arrays (`*.dds.zst`), the format SimpleGraphic loads
//! the passive tree sprite sheets from. Each array layer is one image; layers are decoded
//! to RGBA on demand.

use std::io::Read;
use std::path::Path;

use anyhow::{Context, Result, bail};

const DDS_MAGIC: &[u8; 4] = b"DDS ";
const HEADER_LEN: usize = 128;
const DX10_HEADER_LEN: usize = 20;
const DDPF_FOURCC: u32 = 0x4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Bc1,
    Bc7,
    Rgba8,
    Bgra8,
}

impl Format {
    fn from_dxgi(code: u32) -> Option<Self> {
        Some(match code {
            71 | 72 => Format::Bc1,
            98 | 99 => Format::Bc7,
            28 | 29 => Format::Rgba8,
            87 | 91 => Format::Bgra8,
            _ => return None,
        })
    }

    fn from_fourcc(code: &[u8]) -> Option<Self> {
        Some(match code {
            b"DXT1" => Format::Bc1,
            _ => return None,
        })
    }

    fn is_block(self) -> bool {
        matches!(self, Format::Bc1 | Format::Bc7)
    }

    fn block_bytes(self) -> usize {
        match self {
            Format::Bc1 => 8,
            Format::Bc7 => 16,
            Format::Rgba8 | Format::Bgra8 => 4,
        }
    }

    fn level_size(self, width: u32, height: u32) -> usize {
        if self.is_block() {
            width.div_ceil(4) as usize * height.div_ceil(4) as usize * self.block_bytes()
        } else {
            width as usize * height as usize * 4
        }
    }
}

/// A decompressed DDS file: the header plus the raw (still block-compressed) payload.
pub struct DdsArray {
    pub width: u32,
    pub height: u32,
    pub layers: u32,
    format: Format,
    layer_stride: usize,
    data: Vec<u8>,
}

impl DdsArray {
    pub fn load(path: &Path) -> Result<Self> {
        let file = std::fs::File::open(path).with_context(|| format!("opening {}", path.display()))?;
        let mut bytes = Vec::new();
        if path.extension().is_some_and(|e| e == "zst") {
            ruzstd::decoding::StreamingDecoder::new(file)
                .map_err(|e| anyhow::anyhow!("{e}"))?
                .read_to_end(&mut bytes)
                .with_context(|| format!("decompressing {}", path.display()))?;
        } else {
            std::io::BufReader::new(file).read_to_end(&mut bytes)?;
        }
        Self::parse(bytes)
    }

    pub fn parse(mut bytes: Vec<u8>) -> Result<Self> {
        if bytes.len() < HEADER_LEN || &bytes[..4] != DDS_MAGIC {
            bail!("not a DDS file");
        }
        let u32_at = |offset: usize| u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
        let height = u32_at(12);
        let width = u32_at(16);
        let mip_count = u32_at(28).max(1);
        let pf_flags = u32_at(80);
        let fourcc = &bytes[84..88];
        let (format, layers, data_start) = if pf_flags & DDPF_FOURCC != 0 && fourcc == b"DX10" {
            let format = Format::from_dxgi(u32_at(HEADER_LEN)).with_context(|| format!("unsupported DXGI format {}", u32_at(HEADER_LEN)))?;
            (format, u32_at(HEADER_LEN + 12).max(1), HEADER_LEN + DX10_HEADER_LEN)
        } else if pf_flags & DDPF_FOURCC != 0 {
            (Format::from_fourcc(fourcc).context("unsupported FourCC")?, 1, HEADER_LEN)
        } else {
            (Format::Bgra8, 1, HEADER_LEN)
        };
        let layer_stride = (0..mip_count).map(|mip| format.level_size((width >> mip).max(1), (height >> mip).max(1))).sum();
        bytes.drain(..data_start);
        if bytes.len() < layer_stride * layers as usize {
            bail!("DDS payload truncated");
        }
        Ok(Self { width, height, layers, format, layer_stride, data: bytes })
    }

    /// The top mip level of a layer (0-based) as tightly packed RGBA8.
    pub fn decode_layer(&self, layer: u32) -> Option<Vec<u8>> {
        if layer >= self.layers {
            return None;
        }
        let start = self.layer_stride * layer as usize;
        let src = &self.data[start..start + self.format.level_size(self.width, self.height)];
        let (w, h) = (self.width as usize, self.height as usize);
        let mut out = vec![0u8; w * h * 4];
        match self.format {
            Format::Rgba8 => out.copy_from_slice(src),
            Format::Bgra8 => {
                for (o, i) in out.as_chunks_mut::<4>().0.iter_mut().zip(src.as_chunks::<4>().0) {
                    o.copy_from_slice(&[i[2], i[1], i[0], i[3]]);
                }
            }
            Format::Bc1 | Format::Bc7 => decode_blocks(self.format, src, w, h, &mut out),
        }
        Some(out)
    }
}

fn decode_blocks(format: Format, src: &[u8], width: usize, height: usize, out: &mut [u8]) {
    let blocks_x = width.div_ceil(4);
    let block_bytes = format.block_bytes();
    let mut block = [0u8; 4 * 4 * 4];
    for (index, chunk) in src.chunks_exact(block_bytes).enumerate() {
        let (bx, by) = (index % blocks_x * 4, index / blocks_x * 4);
        match format {
            Format::Bc1 => bcdec_rs::bc1(chunk, &mut block, 16),
            _ => bcdec_rs::bc7(chunk, &mut block, 16),
        }
        for row in 0..4.min(height - by) {
            let cols = 4.min(width - bx);
            let dst = ((by + row) * width + bx) * 4;
            out[dst..dst + cols * 4].copy_from_slice(&block[row * 16..row * 16 + cols * 4]);
        }
    }
}
