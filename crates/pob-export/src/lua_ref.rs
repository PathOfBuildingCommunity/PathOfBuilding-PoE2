//! Runs the original Lua exporter headlessly (PoB's LuaJIT through `pob-oracle`)
//! so the Rust generators can be diffed against it on the same extracted files.

use std::path::Path;

use anyhow::{Context, Result};
use pob_oracle::mlua::{self, Function, Lua, Table};

use crate::dds::Texture;
use crate::extract::Extractor;
use crate::paths::{list_dir, slash};

const HARNESS: &str = include_str!("../lua/harness.lua");

pub struct LuaExporter {
    lua: Lua,
    harness: Table,
}

impl LuaExporter {
    /// Boots the exporter against extracted files in `data_dir`, writing into `out_dir`.
    /// Changes the process working directory to `src/Export`, as the scripts expect.
    pub fn boot(repo: &Path, data_dir: &Path, out_dir: &Path, extractor: Option<Extractor>) -> Result<Self> {
        let src = repo.join("src");
        std::env::set_current_dir(src.join("Export")).context("entering src/Export")?;
        let lua = unsafe { Lua::unsafe_new() };
        register_host(&lua, extractor).map_err(lua_err)?;
        lua.load(
            r#"
            package.path = "../../runtime/lua/?.lua;../../runtime/lua/?/init.lua;" .. package.path
            package.cpath = "../../runtime/?.dll;" .. package.cpath
            "#,
        )
        .exec()
        .map_err(lua_err)?;
        let harness: Table = lua
            .load(HARNESS)
            .set_name("@harness.lua")
            .call((slash(&src), slash(out_dir), slash(data_dir)))
            .map_err(lua_err)?;
        Ok(Self { lua, harness })
    }

    pub fn scripts(&self) -> Result<Vec<String>> {
        let f: Function = self.harness.get("scripts").map_err(lua_err)?;
        f.call(()).map_err(lua_err)
    }

    /// Runs one script; `false` when it raised an error (already printed).
    pub fn run(&self, script: &str) -> Result<bool> {
        let f: Function = self.harness.get("run").map_err(lua_err)?;
        f.call(script).map_err(lua_err)
    }

    pub fn lua(&self) -> &Lua {
        &self.lua
    }
}

fn register_host(lua: &Lua, extractor: Option<Extractor>) -> mlua::Result<()> {
    let g = lua.globals();
    g.set(
        "__mkdirs",
        lua.create_function(|_, dir: String| {
            if !dir.is_empty() {
                std::fs::create_dir_all(&dir).map_err(mlua::Error::external)?;
            }
            Ok(())
        })?,
    )?;
    g.set(
        "__listDir",
        lua.create_function(|_, (dir, pattern, dirs): (String, String, bool)| Ok(list_dir(Path::new(&dir), &pattern, dirs)))?,
    )?;
    g.set(
        "__ddsInfo",
        lua.create_function(|lua, path: String| {
            let Some(info) = crate::dds::info(Path::new(&path)) else {
                return Ok(None);
            };
            let t = lua.create_table()?;
            t.set("width", info.width)?;
            t.set("height", info.height)?;
            t.set("layerCount", info.layer_count)?;
            t.set("mipCount", info.mip_count)?;
            t.set("formatStr", info.format)?;
            Ok(Some(t))
        })?,
    )?;
    g.set(
        "__ddsStackSave",
        lua.create_function(|_, (sources, dest): (Vec<String>, String)| {
            if sources.is_empty() || sources.iter().any(String::is_empty) {
                eprintln!("{dest}: missing source textures, not written");
                return Ok(false);
            }
            let textures = sources.iter().map(|p| Texture::load(Path::new(p))).collect::<anyhow::Result<Vec<_>>>().map_err(mlua::Error::external)?;
            Texture::stack(&textures).and_then(|t| t.save(Path::new(&dest))).map_err(mlua::Error::external)?;
            Ok(true)
        })?,
    )?;
    g.set(
        "__extract",
        lua.create_function(move |_, (list, regex): (Vec<String>, bool)| {
            let Some(ex) = &extractor else {
                eprintln!("extraction requested but no game directory was given; skipping {} files", list.len());
                return Ok(());
            };
            ex.extract(&list, regex).map_err(mlua::Error::external)?;
            Ok(())
        })?,
    )?;
    Ok(())
}

fn lua_err(e: mlua::Error) -> anyhow::Error {
    anyhow::anyhow!("{e}")
}
