//! DDS textures for SimpleGraphic's texture handle: `Texture:Info()` (dimensions plus the
//! `formatStr` names the asset sheets put in their file names), whole-texture loading,
//! stacking and saving (`texture`), and decoding to RGBA (`decode`).

pub mod decode;
pub mod texture;

use std::path::Path;

pub use decode::Rgba;
pub use texture::Texture;

const HEADER_LEN: usize = 128;
const DX10_LEN: usize = 20;
const DDPF_ALPHAPIXELS: u32 = 0x1;
const DDPF_FOURCC: u32 = 0x4;
const DDPF_RGB: u32 = 0x40;

#[derive(Clone, Debug, PartialEq)]
pub struct TextureInfo {
    pub width: u32,
    pub height: u32,
    pub layer_count: u32,
    pub mip_count: u32,
    pub format: &'static str,
}

/// Header info of the DDS file at `path`; `None` when it is missing or not a DDS.
pub fn info(path: &Path) -> Option<TextureInfo> {
    let mut head = [0u8; HEADER_LEN + DX10_LEN];
    let n = read_prefix(path, &mut head)?;
    parse(&head[..n])
}

pub fn parse(b: &[u8]) -> Option<TextureInfo> {
    if b.len() < HEADER_LEN || &b[..4] != b"DDS " {
        return None;
    }
    let u32_at = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap());
    let four_cc = &b[84..88];
    let (format, layer_count) = if u32_at(80) & DDPF_FOURCC != 0 && four_cc == b"DX10" {
        if b.len() < HEADER_LEN + DX10_LEN {
            return None;
        }
        (dxgi_format(u32_at(128)), u32_at(140).max(1))
    } else {
        (legacy_format(u32_at(80), four_cc, u32_at(88)), 1)
    };
    Some(TextureInfo {
        width: u32_at(16),
        height: u32_at(12),
        layer_count,
        mip_count: u32_at(28).max(1),
        format,
    })
}

fn read_prefix(path: &Path, buf: &mut [u8]) -> Option<usize> {
    use std::io::Read;
    let mut f = std::fs::File::open(path).ok()?;
    let mut n = 0;
    while n < buf.len() {
        match f.read(&mut buf[n..]).ok()? {
            0 => break,
            k => n += k,
        }
    }
    Some(n)
}

/// The DXGI formats SimpleGraphic names; sRGB and typeless variants share the name.
fn dxgi_format(dxgi: u32) -> &'static str {
    match dxgi {
        27..=29 => "RGBA",
        70..=72 => "BC1",
        97..=99 => "BC7",
        _ => "<unknown>",
    }
}

fn legacy_format(flags: u32, four_cc: &[u8], bit_count: u32) -> &'static str {
    if flags & DDPF_FOURCC != 0 {
        return if four_cc == b"DXT1" { "BC1" } else { "<unknown>" };
    }
    if flags & DDPF_RGB == 0 {
        return "<unknown>";
    }
    match (bit_count, flags & DDPF_ALPHAPIXELS != 0) {
        (32, true) => "RGBA",
        (24, false) => "RGB",
        _ => "<unknown>",
    }
}
