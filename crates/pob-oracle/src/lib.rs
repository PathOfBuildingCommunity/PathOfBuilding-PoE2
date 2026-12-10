//! Reference oracle: boots the original Lua implementation headlessly so Rust
//! ports can be diffed against it on identical inputs.
//!
//! The Lua code resolves modules relative to the process working directory, so
//! [`Oracle::boot`] changes the working directory to `src/` (once per process).
//! Several oracles may run concurrently on different threads; each owns an
//! independent Lua state.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use anyhow::{Context, Result};
pub use mlua;
use mlua::{Lua, LuaSerdeExt, Value};

static PROCESS_SETUP: OnceLock<Result<(), String>> = OnceLock::new();

pub struct Oracle {
    lua: Lua,
}

impl Oracle {
    /// Boots the headless Lua application found under `repo_root/src`.
    pub fn boot(repo_root: &Path) -> Result<Self> {
        Self::boot_with(repo_root, "")
    }

    /// As [`Oracle::boot`], with Lua `print` (and so `ConPrintf`) silenced from the start.
    pub fn boot_quiet(repo_root: &Path) -> Result<Self> {
        Self::boot_with(repo_root, "print = function() end")
    }

    fn boot_with(repo_root: &Path, prelude: &str) -> Result<Self> {
        let src = repo_root.join("src");
        PROCESS_SETUP
            .get_or_init(|| {
                std::env::set_current_dir(&src).map_err(|e| format!("chdir {}: {e}", src.display()))?;
                // SAFETY: runs once, before any Lua state exists; mirrors the CI flag that disables ModCache.
                unsafe { std::env::set_var("CI", "1") };
                Ok(())
            })
            .clone()
            .map_err(anyhow::Error::msg)?;

        let lua = unsafe { Lua::unsafe_new() };
        lua.load(prelude).exec().context("oracle prelude")?;
        lua.load(
            r#"
            package.path = "../runtime/lua/?.lua;../runtime/lua/?/init.lua;" .. package.path
            package.cpath = "../runtime/?.dll;" .. package.cpath
            arg = {}
            dofile("HeadlessWrapper.lua")
            "#,
        )
        .set_name("oracle-boot")
        .exec()
        .context("booting HeadlessWrapper.lua")?;
        Ok(Self { lua })
    }

    pub fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().expect("repo root")
    }

    pub fn lua(&self) -> &Lua {
        &self.lua
    }

    pub fn exec(&self, code: &str) -> Result<()> {
        self.lua.load(code).exec().map_err(|e| anyhow::anyhow!("{e}"))
    }

    pub fn eval_json(&self, code: &str) -> Result<serde_json::Value> {
        let v: Value = self.lua.load(code).eval().map_err(|e| anyhow::anyhow!("{e}"))?;
        Ok(self.lua.from_value(v)?)
    }

    pub fn new_build(&self) -> Result<()> {
        self.exec("newBuild()")
    }

    pub fn load_build_xml(&self, xml: &str) -> Result<()> {
        self.lua.globals().set("__oracle_xml", xml)?;
        self.exec("loadBuildFromXML(__oracle_xml)")
    }

    /// Numeric and boolean entries of `build.calcsTab.mainOutput`, keyed by stat name.
    pub fn main_output(&self) -> Result<serde_json::Map<String, serde_json::Value>> {
        let v = self.eval_json(
            r#"
            local out = {}
            for k, v in pairs(build.calcsTab.mainOutput) do
                local t = type(v)
                if type(k) == "string" and (t == "number" or t == "boolean") then
                    if t ~= "number" or (v == v and v ~= math.huge and v ~= -math.huge) then
                        out[k] = v
                    end
                end
            end
            return out
            "#,
        )?;
        match v {
            serde_json::Value::Object(m) => Ok(m),
            _ => Ok(Default::default()),
        }
    }
}
