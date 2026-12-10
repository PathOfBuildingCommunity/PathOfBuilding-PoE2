//! Converts PoB's Lua data modules into JSON under `data/` by running the Lua application
//! (see `lua/dump_data.lua` for the encoding conventions). A migration and oracle tool:
//! `pob-export json` regenerates the same files without Lua (see `data/README.md`).

use std::path::Path;

use anyhow::{Context, Result};
use pob_oracle::Oracle;
use pob_oracle::mlua::{Function, Table};

const DUMPER: &str = include_str!("../../lua/dump_data.lua");

fn main() -> Result<()> {
    let root = Oracle::repo_root();
    let out_dir = root.join("data");
    let oracle = Oracle::boot(&root)?;
    let lua = oracle.lua();
    let dump: Table = lua.load(DUMPER).set_name("dump_data").eval().map_err(lua_err)?;
    let jobs: Table = dump.get("jobs").map_err(lua_err)?;
    let module_job: Function = dump.get("moduleJob").map_err(lua_err)?;

    let src = root.join("src");
    let mut extra = Vec::new();
    for sub in ["Data/StatDescriptions", "Data/StatDescriptions/Specific_Skill_Stat_Descriptions"] {
        for entry in std::fs::read_dir(src.join(sub))? {
            let name = entry?.file_name().to_string_lossy().into_owned();
            if let Some(stem) = name.strip_suffix(".lua") {
                let out = if sub.ends_with("Specific_Skill_Stat_Descriptions") {
                    format!("stat_descriptions/specific/{stem}")
                } else {
                    format!("stat_descriptions/{stem}")
                };
                extra.push((out, format!("{sub}/{stem}")));
            }
        }
    }
    for stem in ["LegionPassives", "LegionTradeIds", "NodeIndexMapping"] {
        extra.push((format!("timeless_jewels/{stem}"), format!("Data/TimelessJewelData/{stem}")));
    }
    extra.push(("tree/legion".into(), "TreeData/legion/tree-legion".into()));
    for (name, path) in extra {
        let job: Table = module_job.call((name, path)).map_err(lua_err)?;
        jobs.push(job).map_err(lua_err)?;
    }

    let to_json: Function = dump.get("toJSON").map_err(lua_err)?;
    let mut total = 0usize;
    for job in jobs.sequence_values::<Table>() {
        let job = job.map_err(lua_err)?;
        let name: String = job.get(1).map_err(lua_err)?;
        let loader: Function = job.get(2).map_err(lua_err)?;
        let value: pob_oracle::mlua::Value = loader.call(()).map_err(|e| anyhow::anyhow!("{name}: {e}"))?;
        let json: pob_oracle::mlua::String = to_json.call(value).map_err(|e| anyhow::anyhow!("{name}: {e}"))?;
        let bytes = json.as_bytes();
        // Validate before writing so a malformed dump never lands in data/.
        serde_json::from_slice::<serde_json::Value>(&bytes).with_context(|| format!("{name}: invalid JSON"))?;
        write(&out_dir, &name, &bytes)?;
        total += bytes.len();
    }
    eprintln!("wrote {:.1} MB to {}", total as f64 / 1e6, out_dir.display());
    Ok(())
}

fn write(dir: &Path, name: &str, bytes: &[u8]) -> Result<()> {
    let path = dir.join(format!("{name}.json"));
    std::fs::create_dir_all(path.parent().unwrap())?;
    std::fs::write(&path, bytes).with_context(|| format!("writing {}", path.display()))
}

fn lua_err(e: pob_oracle::mlua::Error) -> anyhow::Error {
    anyhow::anyhow!("{e}")
}
