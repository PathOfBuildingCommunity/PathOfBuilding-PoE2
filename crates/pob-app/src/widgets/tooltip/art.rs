//! Art loaded on first use and kept for the window: `Assets/*.png` images, the gem icon /
//! gem background sheets of `data.skillAssets` and the monster category icons of
//! `data.assets`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use eframe::egui::{self, ColorImage, Context, Id, Pos2, Rect, TextureHandle, TextureId, TextureOptions};

use crate::tabs::tree::assets::decode_png;
use crate::tabs::tree::dds::DdsArray;

/// A texture region.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Image {
    pub texture: TextureId,
    pub uv: Rect,
}

const FULL_UV: Rect = Rect { min: Pos2::ZERO, max: Pos2 { x: 1.0, y: 1.0 } };

#[derive(Default)]
struct Store {
    /// By file and 0-based layer; `None` when the file is missing or unreadable.
    textures: HashMap<(PathBuf, u32), Option<TextureHandle>>,
    sheets: HashMap<PathBuf, Option<DdsArray>>,
}

#[derive(Clone, Default)]
struct Art(Arc<Mutex<Store>>);

/// `Assets/<file>`.
pub fn asset(ctx: &Context, file: &str) -> Option<Image> {
    let path = pob_data::paths::ui_asset(file);
    let texture = with_store(ctx, |store| texture(&mut store.textures, ctx, &path, 0, || decode_png(&path)))?;
    Some(Image { texture, uv: FULL_UV })
}

/// `getSkillAssetByName`: a gem icon by its icon path, or a gem background by skill id.
pub fn skill_asset(ctx: &Context, name: &str) -> Option<Image> {
    atlas_image(ctx, &pob_data::global().skill_assets, name)
}

/// `getMonsterTypeImages`: a monster category icon (`Beast`, `Humanoid`...).
pub fn monster_category(ctx: &Context, name: &str) -> Option<Image> {
    atlas_image(ctx, &pob_data::global().assets, name)
}

fn atlas_image(ctx: &Context, atlas: &pob_data::AssetAtlas, name: &str) -> Option<Image> {
    let found = atlas.find(name)?;
    let path = pob_data::paths::asset_root().join(&found.sheet);
    let layer = found.coord.layer().saturating_sub(1);
    with_store(ctx, |Store { textures, sheets }| {
        let sheet = sheets.entry(path.clone()).or_insert_with(|| DdsArray::load(&path).ok()).as_ref()?;
        let size = [sheet.width as usize, sheet.height as usize];
        let texture = texture(textures, ctx, &path, layer, || sheet.decode_layer(layer).map(|rgba| ColorImage::from_rgba_unmultiplied(size, &rgba)))?;
        let [u0, v0, u1, v1] = found.coord.uv(f64::from(sheet.width), f64::from(sheet.height)).map(|v| v as f32);
        Some(Image { texture, uv: Rect::from_min_max(Pos2::new(u0, v0), Pos2::new(u1, v1)) })
    })
}

fn with_store<R>(ctx: &Context, f: impl FnOnce(&mut Store) -> Option<R>) -> Option<R> {
    let art = ctx.data_mut(|d| d.get_temp_mut_or_default::<Art>(Id::NULL.with("tooltip_art")).clone());
    let mut store = art.0.lock().unwrap_or_else(|e| e.into_inner());
    f(&mut store)
}

fn texture(textures: &mut HashMap<(PathBuf, u32), Option<TextureHandle>>, ctx: &Context, path: &Path, layer: u32, decode: impl FnOnce() -> Option<ColorImage>) -> Option<TextureId> {
    let slot = textures
        .entry((path.to_path_buf(), layer))
        .or_insert_with(|| decode().map(|image| ctx.load_texture(format!("tooltip-{}-{layer}", path.display()), image, TextureOptions::LINEAR)));
    slot.as_ref().map(TextureHandle::id)
}

/// A TGA image (a font atlas) with its size in pixels.
pub fn tga(ctx: &Context, path: &Path) -> Option<(TextureId, [usize; 2])> {
    with_store(ctx, |store| {
        texture(&mut store.textures, ctx, path, 0, || decode_tga(path))?;
        store.textures.get(&(path.to_path_buf(), 0))?.as_ref().map(|t| (t.id(), t.size()))
    })
}

fn decode_tga(path: &Path) -> Option<ColorImage> {
    let bytes = std::fs::read(path).ok()?;
    let image = image::load_from_memory_with_format(&bytes, image::ImageFormat::Tga).ok()?.to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    Some(ColorImage::from_rgba_unmultiplied(size, &image.into_raw()))
}

/// Draws `image` stretched over `rect`, tinted.
pub fn paint(painter: &egui::Painter, image: Image, rect: Rect, tint: egui::Color32) {
    painter.image(image.texture, rect, image.uv, tint);
}
