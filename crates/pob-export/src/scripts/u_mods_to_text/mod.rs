//! `Scripts/uModsToText.lua`: expands the mod ids in `Export/Uniques/*.lua` into
//! mod text, writing `Data/Uniques/*.lua`.

mod unique;

use std::collections::HashMap;

use anyhow::{Context, Result};

use super::{has_run, mark_ran};
use crate::context::Ctx;
use crate::lua_lit::{Lit, LitTable, parse_assignment_function, parse_return};

const ITEM_TYPES: &[&str] = &[
    "axe", "bow", "claw", "crossbow", "dagger", "fishing", "flail", "mace", "sceptre", "spear", "staff", "sword", "talisman", "wand",
    "helmet", "body", "focus", "gloves", "boots", "shield", "quiver", "traptool", "amulet", "ring", "belt", "jewel", "flask",
    "soulcore", "incursionlimb",
];

/// The fields of a generated item base that the unique text depends on.
struct ItemBase {
    hidden: bool,
    implicit: Option<String>,
    implicit_mod_types: Vec<Vec<String>>,
    req_level: Option<f64>,
}

/// The fields of a generated mod (`ModItemExclusive.lua`, `ModVeiled.lua`) that the unique text depends on.
struct UniqueMod {
    lines: Vec<String>,
    stat_order: Vec<f64>,
    level: Option<f64>,
    unscalable: bool,
    mod_tags: Option<Vec<String>>,
}

pub fn run(ctx: &Ctx) -> Result<()> {
    // `mods.lua` and `soulcores.lua` define the global this script checks before
    // running `mods.lua` itself, so a "Run All" regenerates the mods first.
    if !has_run(ctx, &["mods", "soulcores"]) {
        mark_ran(ctx, "mods");
        super::mods::run(ctx)?;
    }
    let item_bases = load_item_bases(ctx)?;
    let unique_mods = load_mods(ctx, "Data/ModItemExclusive.lua")?;
    let veiled_mods = load_mods(ctx, "Data/ModVeiled.lua")?;
    let exporter = unique::Exporter { ctx, item_bases: &item_bases, unique_mods: &unique_mods, veiled_mods: &veiled_mods };
    for name in ITEM_TYPES {
        exporter.export(name)?;
    }
    eprintln!("Unique text updated.");
    Ok(())
}

/// Item bases by display name. A visible base wins over a hidden one; among
/// equals the first in file order wins, where the Lua tool takes whichever its
/// (randomised) string-key `pairs` order yields first.
fn load_item_bases(ctx: &Ctx) -> Result<HashMap<String, ItemBase>> {
    let mut by_id: Vec<(String, ItemBase)> = Vec::new();
    let mut id_slots: HashMap<String, usize> = HashMap::new();
    for name in ITEM_TYPES {
        let rel = format!("Data/Bases/{name}.lua");
        if !ctx.ws.resolve(&rel).exists() {
            continue;
        }
        let entries = parse_assignment_function(&ctx.ws.read_text(&rel)?, "itemBases").with_context(|| format!("parsing {rel}"))?;
        for (key, value) in entries {
            let (Some(id), Some(t)) = (key.as_str(), value.as_table()) else { continue };
            let base_name = t.get("name").and_then(Lit::as_str).unwrap_or_default().to_string();
            let base = item_base(t);
            match id_slots.get(id) {
                Some(&slot) => by_id[slot] = (base_name, base),
                None => {
                    id_slots.insert(id.to_string(), by_id.len());
                    by_id.push((base_name, base));
                }
            }
        }
    }
    let mut by_name: HashMap<String, ItemBase> = HashMap::new();
    for (name, base) in by_id {
        if by_name.get(&name).is_none_or(|existing| existing.hidden) {
            by_name.insert(name, base);
        }
    }
    Ok(by_name)
}

fn item_base(t: &LitTable) -> ItemBase {
    ItemBase {
        hidden: t.get("hidden").is_some_and(|h| !matches!(h, Lit::Nil | Lit::Bool(false))),
        implicit: t.get("implicit").and_then(Lit::as_str).map(str::to_string),
        implicit_mod_types: t
            .get("implicitModTypes")
            .and_then(Lit::as_table)
            .map(|types| types.array().into_iter().map(|tags| tags.as_table().map(strings).unwrap_or_default()).collect())
            .unwrap_or_default(),
        req_level: t.get("req").and_then(Lit::as_table).and_then(|r| r.get("level")).and_then(Lit::as_num),
    }
}

fn load_mods(ctx: &Ctx, rel: &str) -> Result<HashMap<String, UniqueMod>> {
    let lit = parse_return(&ctx.ws.read_text(rel)?).with_context(|| format!("parsing {rel}"))?;
    let Lit::Table(mods) = lit else { anyhow::bail!("{rel} does not return a table") };
    let mut out = HashMap::new();
    for (key, value) in mods.entries {
        let (Some(id), Lit::Table(t)) = (key.as_str(), value) else { continue };
        let unique_mod = UniqueMod {
            lines: strings(&t),
            stat_order: t.get("statOrder").and_then(Lit::as_table).map(|o| o.array().iter().filter_map(|n| n.as_num()).collect()).unwrap_or_default(),
            level: t.get("level").and_then(Lit::as_num),
            unscalable: t.get("unscalable").is_some_and(|u| !matches!(u, Lit::Nil | Lit::Bool(false))),
            mod_tags: t.get("modTags").and_then(Lit::as_table).map(strings),
        };
        out.insert(id.to_string(), unique_mod);
    }
    Ok(out)
}

/// The `ipairs` part of a table, as strings.
fn strings(t: &LitTable) -> Vec<String> {
    t.array().into_iter().map_while(|v| v.as_str().map(str::to_string)).collect()
}
