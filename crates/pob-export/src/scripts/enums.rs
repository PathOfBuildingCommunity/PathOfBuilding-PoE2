//! `Scripts/enums.lua`: writes the enum tables the game does not ship as
//! `.datc64` files, into the extraction folder where the loader finds them.

use anyhow::Result;

use crate::context::Ctx;
use crate::dat::table::utf8_to_utf16;

const PASSIVE_SKILL_TYPES: &[&str] = &["Passive Tree", "Atlas Tree"];

const MOD_DOMAINS: &[&str] = &[
    "Generic Modifiers",
    "Flask / Charm",
    "Monster",
    "Treasure chest",
    "Strongboxes & Chest Spawn",
    "Map",
    "7",
    "Sanctum",
    "9",
    "Crafted",
    "Jewel",
    "Sextant",
    "Additional Areas",
    "14",
    "Fragments & Scarabs",
    "Dummy",
    "17",
    "Map Drop Quantity monster mods",
    "Map Drop Quantity",
    "Synthesis Map",
    "Synthesis Map",
    "Unique Jewel",
    "Heist",
    "Heist",
    "26",
    "Veiled Prefixes",
    "Expedition",
    "Jun",
    "Sentinel",
    "Maven Memory Lines",
    "33",
    "Breach Tower",
    "Ultimatum",
];

const MOD_GENERATION_TYPES: &[&str] = &[
    "Prefix",
    "Suffix",
    "Item Exclusive",
    "Nemesis",
    "Corruption",
    "Bloodline",
    "Torment",
    "MapEclipse",
    "Talisman",
    "10",
    "Essence",
    "12",
    "Bestiary",
    "Map & Delve",
    "Map World",
    "Synthesized Monster",
    "Synthesized Map",
    "Blight",
    "19",
    "Monster Affliction",
    "21",
    "22",
    "Expedition Map",
    "24",
    "25",
    "Hellscape",
];

const PASSIVE_NODE_TYPES: &[&str] = &["Small", "Notable", "N/A"];

pub const ENUM_TABLES: &[(&str, &[&str])] = &[
    ("passiveSkillTypes.datc64", PASSIVE_SKILL_TYPES),
    ("modDomains.datc64", MOD_DOMAINS),
    ("modGenerationTypes.datc64", MOD_GENERATION_TYPES),
    ("passiveNodeTypes.datc64", PASSIVE_NODE_TYPES),
];

pub fn run(ctx: &Ctx) -> Result<()> {
    write_all(&ctx.ws.data)
}

/// Writes the enum tables under `data_dir/data/balance`.
pub fn write_all(data_dir: &std::path::Path) -> Result<()> {
    let dir = data_dir.join("data/balance");
    std::fs::create_dir_all(&dir)?;
    for (file, values) in ENUM_TABLES {
        std::fs::write(dir.join(file), encode(values))?;
        eprintln!("Wrote {} enum types to {file}", values.len());
    }
    Ok(())
}

/// A one-column string table: row count, string offsets, the `0xBB` marker,
/// then the NUL-terminated UTF-16 strings.
fn encode(values: &[&str]) -> Vec<u8> {
    let mut out = (values.len() as u32).to_le_bytes().to_vec();
    let mut offset = 8u64;
    for v in values {
        out.extend_from_slice(&offset.to_le_bytes());
        offset += utf8_to_utf16(v).len() as u64 + 2;
    }
    out.extend_from_slice(&[0xBB; 8]);
    for v in values {
        out.extend_from_slice(&utf8_to_utf16(v));
        out.extend_from_slice(&[0, 0]);
    }
    out
}
