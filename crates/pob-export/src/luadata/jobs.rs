//! The `data/*.json` files generated from Lua data modules: the job list of
//! `crates/pob-oracle/lua/dump_data.lua`, plus the passive tree data.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use anyhow::{Context, Result, bail};
use pob_core::flags::{KeywordFlag, ModFlag};
use pob_core::SkillType;

use super::encode::to_json;
use super::interp::{Chunk, Interp};
use super::value::{Func, Key, Native, Table, Value};

const SKILL_FILES: &[&str] = &["act_str", "act_dex", "act_int", "other", "minion", "spectre", "sup_str", "sup_dex", "sup_int"];
const ITEM_TYPES: &[&str] = &[
    "axe", "bow", "claw", "crossbow", "dagger", "fishing", "flail", "focus", "mace", "spear", "staff", "sceptre", "sword",
    "talisman", "wand", "body", "gloves", "helmet", "boots", "shield", "quiver", "amulet", "ring", "belt", "jewel", "flask",
    "incursionlimb",
];
/// The arguments `Data/SkillStatMap.lua` and the skill files are called with.
pub const SKILL_MAKERS: &[Native] = &[Native::SkillMod, Native::FlagMod, Native::SkillDataMod];
const MINION_MAKERS: &[Native] = &[Native::SkillMod, Native::FlagMod];

/// The folders Lua modules are read from, earlier ones shadowing later ones (an export
/// output tree over `src/`).
pub struct Sources {
    pub roots: Vec<PathBuf>,
}

impl Sources {
    pub fn resolve(&self, rel: &str) -> Option<PathBuf> {
        self.roots.iter().map(|root| root.join(rel)).find(|p| p.is_file())
    }

    /// Names in `rel` (across all roots) ending in `suffix`, with the suffix removed.
    fn list(&self, rel: &str, suffix: &str) -> BTreeSet<String> {
        let entries = self.roots.iter().filter_map(|root| std::fs::read_dir(root.join(rel)).ok()).flatten().flatten();
        entries.filter_map(|e| e.file_name().to_str()?.strip_suffix(suffix).map(str::to_string)).collect()
    }
}

/// How a module's value is obtained (the loader calls in `dump_data.lua`).
#[derive(Clone, Copy, Debug)]
pub enum Shape {
    /// `LoadModule(path)`.
    Returns,
    /// `LoadModule(path)(makers...)`.
    Called(&'static [Native]),
    /// `local t = {} LoadModule(path)(t, makers...) return t`.
    Fills(&'static [Native]),
    /// A `tree.lua` read by `pob_core::lua_literal`, as compact JSON (what pob-tree loads).
    Tree,
}

#[derive(Clone, Debug)]
pub struct Job {
    /// Output path under `data/`, without `.json`.
    pub name: String,
    /// Module path relative to `src/`, without `.lua`.
    pub module: String,
    pub shape: Shape,
}

/// Every generated file, in `dump_data.lua`'s order, then the tree data.
pub fn jobs(sources: &Sources) -> Vec<Job> {
    use Shape::*;
    let mut jobs: Vec<Job> = [
        ("misc", "Data/Misc", Returns),
        ("mod_scalability", "Data/ModScalability", Returns),
        ("mods/item", "Data/ModItem", Returns),
        ("mods/flask", "Data/ModFlask", Returns),
        ("mods/charm", "Data/ModCharm", Returns),
        ("mods/incursion_limb", "Data/ModIncursionLimb", Returns),
        ("mods/jewel", "Data/ModJewel", Returns),
        ("mods/corrupted", "Data/ModCorrupted", Returns),
        ("mods/runes", "Data/ModRunes", Returns),
        ("mods/item_exclusive", "Data/ModItemExclusive", Returns),
        ("mods/veiled", "Data/ModVeiled", Returns),
        ("mods/map", "Data/ModMap", Returns),
        ("essences", "Data/Essence", Returns),
        ("liquid_emotions", "Data/LiquidEmotions", Returns),
        ("costs", "Data/Costs", Returns),
        ("inventory_slots", "Data/InventorySlots", Returns),
        ("bosses", "Data/Bosses", Returns),
        ("boss_skills", "Data/BossSkills", Returns),
        ("skill_stat_map", "Data/SkillStatMap", Called(SKILL_MAKERS)),
        ("gems", "Data/Gems", Returns),
        ("character_melee_skills", "Data/CharacterMeleeSkills", Returns),
        ("assets", "Data/Assets", Returns),
        ("skill_assets", "Data/Skills/SkillAssets", Returns),
        ("minions", "Data/Minions", Called(MINION_MAKERS)),
        ("spectres", "Data/Spectres", Called(MINION_MAKERS)),
        ("verisium_crafts", "Data/VerisiumCrafts", Returns),
        ("rares", "Data/Rares", Returns),
        ("quest_rewards", "Data/QuestRewards", Returns),
        ("flavour_text", "Data/FlavourText", Returns),
        ("world_areas", "Data/WorldAreas", Fills(&[])),
        ("cluster_jewels", "Data/ClusterJewels", Returns),
        ("pantheons", "Data/Pantheons", Returns),
        ("query_mods", "Data/QueryMods", Returns),
        ("trade_site_stats", "Data/TradeSiteStats", Returns),
        ("currency_names", "Data/CurrencyNames", Returns),
        ("uniques_race", "Data/Uniques/Special/race", Returns),
    ]
    .into_iter()
    .map(|(name, module, shape)| Job { name: name.into(), module: module.into(), shape })
    .collect();
    let mut add = |name: String, module: String, shape: Shape| jobs.push(Job { name, module, shape });
    for name in SKILL_FILES {
        add(format!("skills/{name}"), format!("Data/Skills/{name}"), Shape::Fills(SKILL_MAKERS));
    }
    for name in ITEM_TYPES {
        add(format!("bases/{name}"), format!("Data/Bases/{name}"), Shape::Fills(&[]));
        add(format!("uniques/{name}"), format!("Data/Uniques/{name}"), Shape::Returns);
    }
    for stem in sources.list("Data/StatDescriptions", ".lua") {
        add(format!("stat_descriptions/{stem}"), format!("Data/StatDescriptions/{stem}"), Shape::Returns);
    }
    let specific = "Data/StatDescriptions/Specific_Skill_Stat_Descriptions";
    for stem in sources.list(specific, ".lua") {
        add(format!("stat_descriptions/specific/{stem}"), format!("{specific}/{stem}"), Shape::Returns);
    }
    for stem in ["LegionPassives", "LegionTradeIds", "NodeIndexMapping"] {
        add(format!("timeless_jewels/{stem}"), format!("Data/TimelessJewelData/{stem}"), Shape::Returns);
    }
    add("tree/legion".into(), "TreeData/legion/tree-legion".into(), Shape::Returns);
    for version in tree_versions(sources) {
        add(format!("tree/{version}"), format!("TreeData/{version}/tree"), Shape::Tree);
    }
    jobs
}

/// The `TreeData/<major>_<minor>` folders holding a `tree.lua`.
fn tree_versions(sources: &Sources) -> BTreeSet<String> {
    let dirs = sources.roots.iter().filter_map(|root| std::fs::read_dir(root.join("TreeData")).ok()).flatten().flatten();
    let is_version = |name: &str| name.split_once('_').is_some_and(|(a, b)| [a, b].iter().all(|p| !p.is_empty() && p.bytes().all(|c| c.is_ascii_digit())));
    dirs.filter_map(|e| e.file_name().to_str().map(str::to_string))
        .filter(|name| is_version(name) && sources.resolve(&format!("TreeData/{name}/tree.lua")).is_some())
        .collect()
}

/// The JSON a job produces.
pub fn run(job: &Job, sources: &Sources) -> Result<Vec<u8>> {
    let rel = format!("{}.lua", job.module);
    let Some(path) = sources.resolve(&rel) else { bail!("{rel} not found") };
    let src = std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    if let Shape::Tree = job.shape {
        let text = String::from_utf8(src).with_context(|| format!("{} is not UTF-8", path.display()))?;
        let value = pob_core::lua_literal::parse_return(&text).map_err(|e| anyhow::anyhow!("{rel}: {e}"))?;
        return Ok(serde_json::to_vec(&value)?);
    }
    Ok(to_json(&evaluate(&rel, &src, job.shape)?))
}

/// Runs the module `src` (reported as `chunk_name`) and obtains its value as `shape`
/// says. `Shape::Tree` is not a Lua evaluation and is rejected.
pub fn evaluate(chunk_name: &str, src: &[u8], shape: Shape) -> Result<Value> {
    let chunk = Chunk::new(chunk_name, src)?;
    let interp = Interp::new(globals());
    let module = first(interp.run_chunk(&chunk)?);
    Ok(match shape {
        Shape::Returns => module,
        Shape::Called(makers) => first(interp.call(&module, natives(makers))?),
        Shape::Fills(makers) => {
            let target = Value::table(Table::default());
            let mut args = vec![target.clone()];
            args.extend(natives(makers));
            interp.call(&module, args)?;
            target
        }
        Shape::Tree => bail!("{chunk_name}: tree data is not evaluated"),
    })
}

fn first(values: Vec<Value>) -> Value {
    values.into_iter().next().unwrap_or(Value::Nil)
}

fn natives(list: &[Native]) -> Vec<Value> {
    list.iter().map(|n| Value::Func(Rc::new(Func::Native(*n)))).collect()
}

/// The globals of `Data/Global.lua` the modules read: `SkillType`, `ModFlag`,
/// `KeywordFlag`, `OR64` and LuaJIT's `bit.bor`.
pub(super) fn globals() -> HashMap<String, Value> {
    let named = |entries: &mut dyn Iterator<Item = (&str, f64)>| {
        let mut t = Table::default();
        for (name, value) in entries {
            t.set(Key::Str(name.as_bytes().into()), Value::Num(value));
        }
        Value::table(t)
    };
    let mut bit = Table::default();
    bit.set(Key::Str(b"bor".as_slice().into()), Value::Func(Rc::new(Func::Native(Native::BitOr))));
    HashMap::from([
        ("SkillType".to_string(), named(&mut SkillType::ALL.iter().map(|(n, t)| (*n, f64::from(t.0))))),
        ("ModFlag".to_string(), named(&mut ModFlag::NAMES.iter().map(|(n, v)| (*n, *v as f64)))),
        ("KeywordFlag".to_string(), named(&mut KeywordFlag::NAMES.iter().map(|(n, v)| (*n, *v as f64)))),
        ("bit".to_string(), Value::table(bit)),
        ("OR64".to_string(), Value::Func(Rc::new(Func::Native(Native::Or64)))),
    ])
}

/// Where a job's output goes under `data_dir`.
pub fn output_path(data_dir: &Path, job: &Job) -> PathBuf {
    data_dir.join(format!("{}.json", job.name))
}
