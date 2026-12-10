//! `Scripts/flavourText.lua`.

use std::collections::{BTreeMap, HashMap};

use anyhow::Result;
use pob_lua_pattern as pat;

use super::utils::{STable, SVal, save_table_to_file, str_array};
use crate::context::Ctx;
use crate::lua_util::sanitise_text;

/// Uniques whose stash layout name doesn't match their flavour text id.
const FORCED_NAMES: [(&str, &str); 5] = [
    ("FourUniqueSceptre6", "Guiding Palm"),
    ("FourUniqueSceptre6a", "Guiding Palm of the Heart"),
    ("FourUniqueSceptre6b", "Guiding Palm of the Eye"),
    ("FourUniqueSceptre6c", "Guiding Palm of the Mind"),
    ("VaalLimbReplacements", "Transcendent Limb"),
];

pub fn run(ctx: &Ctx) -> Result<()> {
    let origins: Vec<(String, String)> = ctx
        .dat("UniqueOrigins")
        .rows()
        .map(|o| {
            let name = o.row("Unique").map_or("nil".into(), |w| sanitise_text(&w.str("Text2")));
            (name, o.row("Origin").expect("UniqueOrigins.Origin").str("Id"))
        })
        .collect();

    let mut names = HashMap::new();
    let mut unmatched = BTreeMap::new();
    let mut origin_of = HashMap::new();
    for row in ctx.dat("UniqueStashLayout").rows() {
        // Words.Text2 rather than Text: Text has "The Immortan" where the item is "The Road Warrior".
        let name = sanitise_text(&row.row("WordsKey").expect("WordsKey").str("Text2"));
        let id = normalize_id(&row.row("ItemVisualIdentity").expect("ItemVisualIdentity").str("Id"));
        names.insert(id.clone(), name.clone());
        unmatched.insert(id.clone(), name.clone());
        if let Some((_, origin)) = origins.iter().find(|(n, _)| *n == name) {
            origin_of.insert(id, origin.clone());
        }
    }

    let mut out = Vec::new();
    for row in ctx.dat("FlavourText").rows() {
        let full_id = row.str("Id");
        let id = normalize_id(&full_id);
        let forced = FORCED_NAMES.iter().find(|(k, _)| *k == id).map(|(_, v)| v.to_string());
        let Some(name) = forced.or_else(|| names.get(&id).cloned()) else { continue };
        let mut entry = STable::default();
        entry.set("id", full_id.into());
        entry.set("name", name.into());
        if let Some(origin) = origin_of.get(&id) {
            entry.set("origin", origin.as_str().into());
        }
        entry.set("text", str_array(clean_and_split(&row.str("Text"))));
        out.push(SVal::Table(entry));
        unmatched.remove(&id);
    }
    save_table_to_file(ctx, "Data/FlavourText.lua", &SVal::Table(STable { array: out, map: Vec::new() }), None)?;

    eprintln!("Flavour Texts exported.");
    eprintln!("Unique items from UniqueStashLayout without flavour text:");
    for (id, name) in unmatched {
        eprintln!("Id: {id}, Name: {name}");
    }
    Ok(())
}

/// The id up to its first underscore: stash layouts suffix variants (`FourUniqueRing33_a`)
/// that flavour text ids lack.
fn normalize_id(id: &str) -> String {
    pat::matches(id, "^[^_]+").map(|c| c.str(0).into_owned()).expect("id without a leading underscore")
}

/// Non-empty trimmed lines.
fn clean_and_split(text: &str) -> Vec<String> {
    let text = text.replace("\r\n", "\n");
    pat::gmatch(&text, "[^\n]+")
        .map(|c| pat::matches(&c.str(0), "^%s*(.-)%s*$").map_or(String::new(), |t| t.str(0).into_owned()))
        .filter(|l| !l.is_empty())
        .collect()
}
