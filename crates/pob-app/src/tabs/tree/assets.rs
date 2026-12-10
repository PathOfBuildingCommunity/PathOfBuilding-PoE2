//! Tree artwork: the sprite catalog (`ddsMap` / `assets` of `PassiveTree.lua`) and a background
//! loader that decodes texture layers off the UI thread.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};

use eframe::egui::{self, ColorImage, Pos2, Rect, TextureHandle, TextureId, TextureOptions, TextureWrapMode};
use serde_json::Value as Json;

use super::dds::DdsArray;

/// Layers larger than this are halved until they fit, to bound GPU memory.
const MAX_LAYER_SIZE: usize = 1024;

#[derive(Clone, Debug)]
pub struct Sheet {
    pub path: PathBuf,
    pub is_dds: bool,
    /// Size of one layer, in pixels.
    pub width: f32,
    pub height: f32,
    /// Line connector art is tiled along the line.
    pub repeat: bool,
}

/// A named piece of art: a region of one layer of a sheet. `width`/`height` are the art's
/// size in tree units before node target sizes override them.
#[derive(Clone, Copy, Debug)]
pub struct Sprite {
    pub sheet: usize,
    pub layer: usize,
    pub uv: Rect,
    pub width: f32,
    pub height: f32,
}

pub struct Catalog {
    pub sheets: Vec<Sheet>,
    pub sprites: HashMap<String, Sprite>,
}

/// Images from `Assets/` under the asset root used by the tree view.
pub const RING: &str = "Assets/ring.png";
pub const SMALL_RING: &str = "Assets/small_ring.png";
pub const SHADED_OUTER_RING: &str = "Assets/ShadedOuterRing.png";
pub const SHADED_OUTER_RING_FLIPPED: &str = "Assets/ShadedOuterRingFlipped.png";
pub const SHADED_INNER_RING: &str = "Assets/ShadedInnerRing.png";
pub const SHADED_INNER_RING_FLIPPED: &str = "Assets/ShadedInnerRingFlipped.png";

impl Catalog {
    /// Reads the sprite names of the tree data; the art lives in `tree_dir`, and
    /// `asset_root` holds `Assets/`.
    pub fn load(tree_data: &Json, tree_dir: &Path, asset_root: &Path) -> Self {
        let mut catalog = Self { sheets: Vec::new(), sprites: HashMap::new() };
        if let Some(assets) = tree_data.get("assets").and_then(Json::as_object) {
            for (name, files) in assets {
                let Some(file) = files.get(0).and_then(Json::as_str) else { continue };
                catalog.add_png(name, &tree_dir.join(file), name.contains("LineConnector"));
            }
        }
        if let Some(dds) = tree_data.get("ddsCoords").and_then(Json::as_object) {
            // Sprite names repeat across the coloured and the disabled icon sheets; the
            // coloured ones are drawn tinted for unallocated nodes.
            let mut files: Vec<_> = dds.iter().filter(|(f, _)| !f.starts_with("skills-disabled")).collect();
            files.sort_by_key(|(f, _)| f.as_str());
            for (file, coords) in files {
                catalog.add_dds_sheet(&tree_dir.join(file), file, coords);
            }
        }
        for name in [RING, SMALL_RING, SHADED_OUTER_RING, SHADED_OUTER_RING_FLIPPED, SHADED_INNER_RING, SHADED_INNER_RING_FLIPPED] {
            catalog.add_png(name, &asset_root.join(name), false);
        }
        catalog
    }

    pub fn get(&self, name: &str) -> Option<&Sprite> {
        self.sprites.get(name)
    }

    fn add_png(&mut self, name: &str, path: &Path, repeat: bool) {
        let Ok((w, h)) = image::image_dimensions(path) else { return };
        let sheet = self.sheet_index(Sheet { path: path.to_path_buf(), is_dds: false, width: w as f32, height: h as f32, repeat });
        let full = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        self.sprites.insert(name.to_string(), Sprite { sheet, layer: 0, uv: full, width: w as f32, height: h as f32 });
    }

    /// `applyDDSCoords`: `[x, y, w, h, layer]` regions or bare layer numbers (1-based).
    fn add_dds_sheet(&mut self, path: &Path, file: &str, coords: &Json) {
        let Some((width, height)) = sheet_size_from_name(file) else { return };
        let Some(entries) = coords.as_object() else { return };
        let sheet = self.sheet_index(Sheet { path: path.to_path_buf(), is_dds: true, width, height, repeat: false });
        for (name, coord) in entries {
            let sprite = match coord {
                Json::Number(n) => {
                    let layer = n.as_u64().unwrap_or(1).saturating_sub(1) as usize;
                    Sprite { sheet, layer, uv: Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), width, height }
                }
                Json::Array(a) if a.len() >= 5 => {
                    let v = |i: usize| a[i].as_f64().unwrap_or(0.0) as f32;
                    let uv = Rect::from_min_max(Pos2::new(v(0) / width, v(1) / height), Pos2::new((v(0) + v(2)) / width, (v(1) + v(3)) / height));
                    Sprite { sheet, layer: (v(4) as usize).saturating_sub(1), uv, width: v(2), height: v(3) }
                }
                _ => continue,
            };
            self.sprites.insert(name.clone(), sprite);
        }
    }

    fn sheet_index(&mut self, sheet: Sheet) -> usize {
        if let Some(i) = self.sheets.iter().position(|s| s.path == sheet.path) {
            self.sheets[i].repeat |= sheet.repeat;
            return i;
        }
        self.sheets.push(sheet);
        self.sheets.len() - 1
    }
}

/// `group-background_160_164_BC7.dds.zst` -> (160, 164).
fn sheet_size_from_name(file: &str) -> Option<(f32, f32)> {
    let parts: Vec<&str> = file.split('_').collect();
    let [.., w, h, _fmt] = parts.as_slice() else { return None };
    Some((w.parse().ok()?, h.parse().ok()?))
}

struct Request {
    sheet: usize,
    layer: usize,
    path: PathBuf,
    is_dds: bool,
    /// Bytes per layer, to decode cheap art first.
    cost: f32,
}

struct Loaded {
    sheet: usize,
    layer: usize,
    image: Option<ColorImage>,
}

enum Slot {
    Pending,
    Ready(TextureHandle),
    Failed,
}

/// Uploads sprite layers as egui textures, decoding them on a worker thread on first use.
pub struct TextureCache {
    requests: Sender<Request>,
    results: Receiver<Loaded>,
    slots: HashMap<(usize, usize), Slot>,
}

impl TextureCache {
    pub fn new(ctx: &egui::Context) -> Self {
        let (requests, worker_requests) = channel();
        let (worker_results, results) = channel();
        let ctx = ctx.clone();
        std::thread::Builder::new()
            .name("tree-art".into())
            .spawn(move || decode_worker(worker_requests, worker_results, ctx))
            .expect("spawning the texture worker");
        Self { requests, results, slots: HashMap::new() }
    }

    /// The texture for a sprite's layer, or `None` while it loads.
    pub fn texture(&mut self, catalog: &Catalog, sprite: &Sprite) -> Option<TextureId> {
        let key = (sprite.sheet, sprite.layer);
        match self.slots.get(&key) {
            Some(Slot::Ready(handle)) => Some(handle.id()),
            Some(_) => None,
            None => {
                let sheet = &catalog.sheets[sprite.sheet];
                let request = Request { sheet: sprite.sheet, layer: sprite.layer, path: sheet.path.clone(), is_dds: sheet.is_dds, cost: sheet.width * sheet.height };
                self.slots.insert(key, if self.requests.send(request).is_ok() { Slot::Pending } else { Slot::Failed });
                None
            }
        }
    }

    /// Uploads finished layers; returns whether any are still loading.
    pub fn poll(&mut self, ctx: &egui::Context, catalog: &Catalog) -> bool {
        while let Ok(loaded) = self.results.try_recv() {
            let key = (loaded.sheet, loaded.layer);
            let slot = match loaded.image {
                Some(image) => {
                    let wrap = if catalog.sheets[loaded.sheet].repeat { TextureWrapMode::Repeat } else { TextureWrapMode::ClampToEdge };
                    let options = TextureOptions { wrap_mode: wrap, mipmap_mode: Some(egui::TextureFilter::Linear), ..TextureOptions::LINEAR };
                    Slot::Ready(ctx.load_texture(format!("tree-art-{}-{}", loaded.sheet, loaded.layer), image, options))
                }
                None => Slot::Failed,
            };
            self.slots.insert(key, slot);
        }
        self.slots.values().any(|s| matches!(s, Slot::Pending))
    }
}

fn decode_worker(requests: Receiver<Request>, results: Sender<Loaded>, ctx: egui::Context) {
    let mut queue: Vec<Request> = Vec::new();
    let mut sheets: HashMap<PathBuf, Option<DdsArray>> = HashMap::new();
    loop {
        loop {
            match requests.try_recv() {
                Ok(r) => queue.push(r),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return,
            }
        }
        if queue.is_empty() {
            match requests.recv() {
                Ok(r) => queue.push(r),
                Err(_) => return,
            }
            continue;
        }
        let cheapest = (0..queue.len()).min_by(|a, b| queue[*a].cost.total_cmp(&queue[*b].cost)).unwrap_or(0);
        let request = queue.swap_remove(cheapest);
        let image = if request.is_dds { decode_dds_layer(&mut sheets, &request) } else { decode_png(&request.path) };
        if results.send(Loaded { sheet: request.sheet, layer: request.layer, image }).is_err() {
            return;
        }
        ctx.request_repaint();
    }
}

fn decode_dds_layer(sheets: &mut HashMap<PathBuf, Option<DdsArray>>, request: &Request) -> Option<ColorImage> {
    let array = sheets.entry(request.path.clone()).or_insert_with(|| DdsArray::load(&request.path).ok()).as_ref()?;
    let rgba = array.decode_layer(request.layer as u32)?;
    Some(shrink(array.width as usize, array.height as usize, rgba))
}

pub(crate) fn decode_png(path: &Path) -> Option<ColorImage> {
    let image = image::open(path).ok()?.to_rgba8();
    let (w, h) = image.dimensions();
    Some(shrink(w as usize, h as usize, image.into_raw()))
}

/// Halves the image (2x2 box filter) until it fits [`MAX_LAYER_SIZE`].
fn shrink(mut w: usize, mut h: usize, mut rgba: Vec<u8>) -> ColorImage {
    while w.max(h) > MAX_LAYER_SIZE && w >= 2 && h >= 2 {
        let (nw, nh) = (w / 2, h / 2);
        let mut out = vec![0u8; nw * nh * 4];
        for y in 0..nh {
            for x in 0..nw {
                for c in 0..4 {
                    let p = |dx: usize, dy: usize| rgba[((y * 2 + dy) * w + x * 2 + dx) * 4 + c] as u32;
                    out[(y * nw + x) * 4 + c] = ((p(0, 0) + p(1, 0) + p(0, 1) + p(1, 1)) / 4) as u8;
                }
            }
        }
        (w, h, rgba) = (nw, nh, out);
    }
    ColorImage::from_rgba_unmultiplied([w, h], &rgba)
}
