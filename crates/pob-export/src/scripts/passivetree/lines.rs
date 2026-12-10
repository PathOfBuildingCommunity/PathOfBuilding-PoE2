//! Orbit line art: the connection textures converted to PNG (`Tree/nvtt.lua`'s batch
//! file, which is written and also carried out in-process), the GIMP scripts that cut
//! them into per-orbit images (`Tree/GimpBatch/gimp_batch.lua`, written but not run, as
//! `generateAssets = false` leaves them in Lua), and the `assets` entries naming those images.

use std::path::{Path, PathBuf};

use anyhow::Result;
use pob_lua_pattern as pat;

use crate::context::Ctx;
use crate::dat::DatStore;
use crate::dds::Texture;
use crate::lua_lit::LitTable;

use super::tree::{arr, s, set};

/// Connection art decomposed into orbit images.
const CONNECTION_ARTS: [&str; 3] = ["Character", "CharacterAscendancy", "CharacterPlanned"];
const CONNECTION_TYPES: [&str; 3] = ["Normal", "Intermediate", "IntermediateActive"];

pub struct LinesFile {
    pub file: String,
    pub mask: String,
    basename: String,
    first: String,
    prefix: String,
    postfix: String,
}

const EXTENSION: &str = ".png";
const TOTAL: u32 = 10;

pub fn lines_files(store: &DatStore) -> Vec<LinesFile> {
    let mut files = Vec::new();
    for id in CONNECTION_ARTS {
        let Some(art) = store.dat("PassiveSkillTreeConnectionArt").get_row_str("Id", id) else {
            eprintln!("Connection art {id} not found");
            continue;
        };
        for type_name in CONNECTION_TYPES {
            files.push(LinesFile::new(id, type_name, art.str(type_name), art.str("Mask")));
        }
    }
    files
}

/// Each orbit image basename with the PNG its line texture converts to under `data`.
pub fn orbit_sources(store: &DatStore, data: &Path) -> Vec<(String, PathBuf)> {
    lines_files(store).into_iter().map(|f| (f.basename, data.join(to_png(&f.file).to_lowercase()))).collect()
}

/// The `assets` entries of every connection art, which `passivetree_ggg.lua`
/// spells out literally.
pub fn add_orbit_assets(assets: &mut LitTable) {
    let files: Vec<LinesFile> = CONNECTION_ARTS
        .iter()
        .flat_map(|id| CONNECTION_TYPES.map(|t| LinesFile::new(id, t, String::new(), String::new())))
        .collect();
    add_assets(assets, &files);
}

impl LinesFile {
    fn new(id: &str, type_name: &str, file: String, mask: String) -> Self {
        Self {
            file,
            mask,
            basename: format!("{id}_orbit_{}", type_name.to_ascii_lowercase()),
            first: format!("{id}LineConnector"),
            prefix: format!("{id}Orbit"),
            postfix: if type_name == "IntermediateActive" { "Active".into() } else { type_name.into() },
        }
    }
}

/// Every texture and mask, in order (duplicates kept).
pub fn dds_list(files: &[LinesFile]) -> Vec<String> {
    files.iter().flat_map(|f| [f.file.clone(), f.mask.clone()]).collect()
}

/// `nvtt.ExportDDSToPng`: writes `export_<name>.bat` converting each texture to PNG.
pub fn export_dds_to_png(ctx: &Ctx, ooz_path: &str, rel_dir: &str, name: &str, list: &[String]) -> Result<()> {
    let mut sh = String::from("@echo off\n");
    for file in list {
        let output = backslashes(&format!("{ooz_path}{}", to_png(file)));
        let input = backslashes(&format!("{ooz_path}{file}"));
        sh.push_str(&format!(
            "if not exist \"{output}\" (\n\tnvtt_export.exe -o \"{output}\" \"{input}\"\n) else (\n\techo File {output} already exists\n)\n"
        ));
    }
    ctx.ws.write_text(&format!("{rel_dir}export_{name}.bat"), &sh)
}

/// What `export_<name>.bat` does with `nvtt_export.exe`: converts each texture under
/// `data` to a PNG beside it (top mip level), skipping PNGs that already exist.
pub fn convert_dds_to_png(data: &Path, list: &[String]) -> Result<()> {
    for file in list {
        let output = data.join(to_png(file).to_lowercase());
        if output.exists() {
            eprintln!("File {} already exists", output.display());
            continue;
        }
        let texture = Texture::load(&data.join(file.to_lowercase()))?;
        texture.decode(0).save_png(&output)?;
    }
    Ok(())
}

/// `gimpBatch.extract_lines_from_image` with the textures renamed to PNG: one
/// Script-Fu file per art plus a log of the GIMP commands.
pub fn extract_lines_from_image(ctx: &Ctx, name: &str, files: &[LinesFile], from_path: &str, to_path: &str, rel_dir: &str, script: &str) -> Result<()> {
    eprintln!("{to_path}log_{name}.txt");
    let mut log = String::new();
    for f in files {
        let src = format!("{from_path}{}", to_png(&f.file));
        let mask = format!("{from_path}{}", to_png(&f.mask));
        let content = format!(
            "(load \"{}\")\n\n(extract-lines-pob \"{}\" \"{}\" {TOTAL} \"{}\" \"{}\" \"{EXTENSION}\" 0)",
            double_backslashes(script),
            double_backslashes(&src),
            double_backslashes(&mask),
            double_backslashes(to_path),
            f.basename,
        );
        let script_name = format!("script_{name}_{}.scm", f.basename);
        ctx.ws.write_text(&format!("{rel_dir}{script_name}"), &content)?;
        let script_path = double_backslashes(&format!("{to_path}{script_name}"));
        log.push_str(&format!(
            "gimp-console-3.exe --batch-interpreter plug-in-script-fu-eval -i -b \"(load \\\"{script_path}\\\")\" -b \"(gimp-quit 0)\"\n"
        ));
    }
    ctx.ws.write_text(&format!("{rel_dir}log_{name}.txt"), &log)
}

/// `tree.assets` entries for the orbit images the GIMP script produces: the
/// connector, then orbits 1-9 mapped onto the cut images.
pub fn add_assets(assets: &mut LitTable, files: &[LinesFile]) {
    for f in files {
        let mut curve = 9;
        for i in 0..TOTAL {
            let (name, middle) = match i {
                0 => (format!("{}{}", f.first, f.postfix), 0),
                3 => {
                    curve -= 1;
                    let middle = curve;
                    curve -= 1;
                    (format!("{}{i}{}", f.prefix, f.postfix), middle)
                }
                7 => (format!("{}{i}{}", f.prefix, f.postfix), 7),
                _ => {
                    let middle = curve;
                    curve -= 1;
                    (format!("{}{i}{}", f.prefix, f.postfix), middle)
                }
            };
            set(assets, &name, arr([s(format!("{}{middle}{EXTENSION}", f.basename))]));
        }
    }
}

/// `file:gsub(".dds", ".png")` (`.` matching any character, as written).
fn to_png(file: &str) -> String {
    pat::replace(file, ".dds", ".png")
}

/// `nvtt.lua`'s `escape_path`.
fn backslashes(path: &str) -> String {
    path.replace('/', "\\")
}

/// `gimp_batch.lua`'s `escape_path`.
fn double_backslashes(path: &str) -> String {
    path.replace(['\\', '/'], "\\\\")
}

