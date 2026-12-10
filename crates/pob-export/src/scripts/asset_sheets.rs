//! `Scripts/ScriptResources/AssetSheets.lua`: collects game images into sheets,
//! stacks same-sized, same-format textures into one `.dds.zst` per size and
//! records where each icon landed.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use pob_lua_pattern as pat;

use crate::context::Ctx;
use crate::dat::table::utf16_to_utf8;
use crate::dds::{self, Texture};
use crate::lua_lit::{Lit, LitTable};
use crate::lua_util::{non_empty_lines, tonumber};

/// An image's sub-rectangle `x, y, w, h`; any part may be missing in `uiimages1.txt`.
pub type Rect = [Option<f64>; 4];

pub struct UiImage {
    pub path: Option<String>,
    pub rect: Rect,
}

/// `parseUIImages`: images by lowercase name, plus each path's rectangle when
/// every image using that path agrees on it.
pub struct UiImages {
    pub images: HashMap<String, UiImage>,
    rects: HashMap<String, Option<Rect>>,
}

/// `metadata` of `addToSheet`: the name the icon is published under (the icon
/// path itself when `None`) and its crop.
#[derive(Clone, Default)]
pub struct Meta {
    pub alias: Option<String>,
    pub rect: Option<Rect>,
}

impl Meta {
    pub fn alias(alias: impl Into<String>) -> Self {
        Self { alias: Some(alias.into()), rect: None }
    }
}

/// Section name -> metadata entries, in insertion order.
type Sections = Vec<(String, Vec<Meta>)>;

/// An icon of a sheet, its sections, and the texture file it was read from.
type StackEntry<'a> = (&'a String, &'a Sections, Option<PathBuf>);

pub struct Sheet {
    pub name: String,
    /// icon path -> sections.
    files: BTreeMap<String, Sections>,
}

/// File name -> published name -> coordinates, as `sheet.ddsCoords`.
pub type DdsCoords = BTreeMap<String, BTreeMap<String, Coord>>;

pub enum Coord {
    Position(f64),
    Rect([f64; 4], f64),
}

pub fn new_sheet(name: &str) -> Sheet {
    Sheet { name: name.to_string(), files: BTreeMap::new() }
}

pub fn parse_ui_images(ctx: &Ctx, file: &str) -> UiImages {
    let bytes = ctx.get_file(file).unwrap_or_default();
    let text = utf16_to_utf8(&bytes, 0);
    let mut images = HashMap::new();
    for line in non_empty_lines(&text) {
        let mut name = String::new();
        for (index, field) in pat::gmatch(line, "\"?([^%s\"]+)\"?").enumerate() {
            let field = field.str(0);
            match index {
                0 => {
                    name = field.to_ascii_lowercase();
                    images.insert(name.clone(), UiImage { path: None, rect: [None; 4] });
                }
                1 => images.get_mut(&name).unwrap().path = Some(field.to_ascii_lowercase()),
                2..=5 => images.get_mut(&name).unwrap().rect[index - 2] = tonumber(&field),
                _ => {}
            }
        }
    }
    let mut rects: HashMap<String, Option<Rect>> = HashMap::new();
    for img in images.values() {
        let Some(path) = &img.path else { continue };
        match rects.get(path) {
            None => {
                rects.insert(path.clone(), Some(img.rect));
            }
            Some(Some(rect)) if *rect != img.rect => {
                rects.insert(path.clone(), None);
            }
            _ => {}
        }
    }
    UiImages { images, rects }
}

/// `addToSheet`: an icon is listed once per section, once per alias (or once
/// without an alias).
pub fn add_to_sheet(sheet: &mut Sheet, ui: &UiImages, icon: Option<&str>, section: &str, mut meta: Meta) {
    let Some(icon) = icon.filter(|i| !i.is_empty()) else {
        return;
    };
    if let Some(Some(rect)) = ui.rects.get(&icon.to_ascii_lowercase()) {
        meta.rect = Some(*rect);
    }
    let sections = sheet.files.entry(icon.to_string()).or_default();
    if let Some((_, metas)) = sections.iter_mut().find(|(s, _)| s == section) {
        if metas.iter().any(|m| m.alias == meta.alias) {
            return;
        }
        metas.push(meta);
        return;
    }
    sections.push((section.to_string(), vec![meta]));
}

/// `extractSheetFiles`: every icon of every sheet (and its 4k variant), then `extra`.
pub fn extract_sheet_files(ctx: &Ctx, sheets: &[&Sheet], use_4k: bool, extra: &[String]) -> Result<()> {
    let mut seen = std::collections::HashSet::new();
    let mut list = Vec::new();
    let icons = sheets.iter().flat_map(|s| s.files.keys());
    for icon in icons {
        let variants = [Some(icon.clone()), use_4k.then(|| icon_4k(icon))];
        for name in variants.into_iter().flatten() {
            if seen.insert(name.clone()) {
                list.push(name);
            }
        }
    }
    for file in extra {
        if seen.insert(file.clone()) {
            list.push(file.clone());
        }
    }
    if list.is_empty() {
        return Ok(());
    }
    ctx.extract_list(&list, false)
}

/// `calculateDDSPack`: groups the sheet's icons by `<width>_<height>_<format>`
/// (icons sorted by path, positions 1-based within each group) and writes each group
/// as a texture array `<sheet>_<ident>.dds.zst` into `to_rel` (relative to the output tree).
pub fn calculate_dds_pack(ctx: &Ctx, sheet: &Sheet, to_rel: &str, use_4k: bool) -> Result<DdsCoords> {
    let mut stacks: BTreeMap<String, Vec<StackEntry>> = BTreeMap::new();
    for (icon, sections) in &sheet.files {
        let loaded = use_4k.then(|| load_texture(ctx, &icon_4k(icon))).flatten();
        let (ident, path) = match loaded.or_else(|| load_texture(ctx, icon)) {
            Some((i, path)) => (format!("{}_{}_{}", i.width, i.height, i.format), Some(path)),
            None => ("0_0_<unknown>".to_string(), None),
        };
        stacks.entry(ident).or_default().push((icon, sections, path));
    }
    let mut coords = DdsCoords::new();
    for (ident, stack) in stacks {
        let name = format!("{}_{ident}.dds.zst", sheet.name);
        let paths: Option<Vec<&PathBuf>> = stack.iter().map(|(_, _, path)| path.as_ref()).collect();
        match paths {
            Some(paths) => save_stack(&paths, &ctx.ws.out.join(to_rel).join(&name))?,
            None => eprintln!("{name}: missing source textures, not written"),
        }
        let file = coords.entry(name).or_default();
        for (index, (icon, sections, _)) in stack.into_iter().enumerate() {
            let position = (index + 1) as f64;
            for meta in sections.iter().flat_map(|(_, metas)| metas) {
                let key = meta.alias.clone().unwrap_or_else(|| icon.clone());
                let coord = match meta.rect {
                    Some([Some(x), Some(y), Some(w), Some(h)]) => Coord::Rect([x, y, w, h], position),
                    _ => Coord::Position(position),
                };
                file.insert(key, coord);
            }
        }
    }
    Ok(coords)
}

/// `StackTextures` + `Save`.
fn save_stack(paths: &[&PathBuf], dest: &Path) -> Result<()> {
    let textures = paths.iter().map(|p| Texture::load(p)).collect::<Result<Vec<_>>>()?;
    Texture::stack(&textures).with_context(|| format!("stacking {}", dest.display()))?.save(dest)
}

/// `sheet.ddsCoords` as the Lua table the scripts write out.
pub fn coords_to_lit(coords: DdsCoords) -> Vec<(String, LitTable)> {
    coords
        .into_iter()
        .map(|(file, icons)| {
            let entries = icons
                .into_iter()
                .map(|(name, coord)| {
                    let v = match coord {
                        Coord::Position(p) => Lit::Num(p),
                        Coord::Rect(r, p) => {
                            let items = r.into_iter().chain([p]).enumerate();
                            Lit::Table(LitTable { entries: items.map(|(i, v)| (Lit::Num((i + 1) as f64), Lit::Num(v))).collect() })
                        }
                    };
                    (Lit::Str(name), v)
                })
                .collect();
            (file, LitTable { entries })
        })
        .collect()
}

fn load_texture(ctx: &Ctx, icon: &str) -> Option<(dds::TextureInfo, PathBuf)> {
    let path = ctx.ws.data.join(icon.to_ascii_lowercase());
    Some((dds::info(&path)?, path))
}

/// `icon:gsub("(.*/)([^/]+)$", "%14k/%2")`.
fn icon_4k(icon: &str) -> String {
    pat::replace(icon, "(.*/)([^/]+)$", "%14k/%2")
}
