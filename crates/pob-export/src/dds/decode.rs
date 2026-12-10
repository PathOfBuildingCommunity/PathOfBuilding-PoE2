//! Decoding texture levels to RGBA8, for PNG output and pixel comparisons.

use super::texture::{Layout, Texture};

/// An RGBA8 image, rows top to bottom.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rgba {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl Texture {
    /// The given layer's top mip level as RGBA8.
    pub fn decode(&self, layer: u32) -> Rgba {
        let (w, h) = (self.width as usize, self.height as usize);
        let src = self.level(layer, 0);
        let mut pixels = vec![0u8; w * h * 4];
        match self.layout {
            Layout::Rgba8 => pixels.copy_from_slice(src),
            Layout::Bgra8 => {
                for (o, i) in pixels.as_chunks_mut::<4>().0.iter_mut().zip(src.as_chunks::<4>().0) {
                    o.copy_from_slice(&[i[2], i[1], i[0], i[3]]);
                }
            }
            layout => decode_blocks(layout, src, w, h, &mut pixels),
        }
        Rgba { width: self.width, height: self.height, pixels }
    }
}

impl Rgba {
    pub fn save_png(&self, path: &std::path::Path) -> anyhow::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        image::save_buffer(path, &self.pixels, self.width, self.height, image::ColorType::Rgba8)?;
        Ok(())
    }

    pub fn load_png(path: &std::path::Path) -> anyhow::Result<Self> {
        let img = image::open(path)?.to_rgba8();
        Ok(Self { width: img.width(), height: img.height(), pixels: img.into_raw() })
    }

    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let i = (y as usize * self.width as usize + x as usize) * 4;
        self.pixels[i..i + 4].try_into().unwrap()
    }
}

fn decode_blocks(layout: Layout, src: &[u8], width: usize, height: usize, out: &mut [u8]) {
    let blocks_x = width.div_ceil(4);
    let block_bytes = src.len() / (blocks_x * height.div_ceil(4)).max(1);
    let mut block = [0u8; 4 * 4 * 4];
    for (index, chunk) in src.chunks_exact(block_bytes).enumerate() {
        let (bx, by) = (index % blocks_x * 4, index / blocks_x * 4);
        match layout {
            Layout::Bc1 => bcdec_rs::bc1(chunk, &mut block, 16),
            Layout::Bc2 => bcdec_rs::bc2(chunk, &mut block, 16),
            Layout::Bc3 => bcdec_rs::bc3(chunk, &mut block, 16),
            _ => bcdec_rs::bc7(chunk, &mut block, 16),
        }
        for row in 0..4.min(height - by) {
            let cols = 4.min(width - bx);
            let dst = ((by + row) * width + bx) * 4;
            out[dst..dst + cols * 4].copy_from_slice(&block[row * 16..row * 16 + cols * 4]);
        }
    }
}
