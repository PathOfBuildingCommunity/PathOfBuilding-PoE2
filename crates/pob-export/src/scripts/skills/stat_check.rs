//! `checkModInStatDescription`: whether a stat id is described by a generated
//! `Data/StatDescriptions` file or one of its parents.

use std::collections::{HashMap, HashSet};

use anyhow::{Result, bail};
use pob_lua_pattern as pat;

use crate::lua_lit::{Lit, parse_return};
use crate::paths::Workspace;

const WHITELIST: &[&str] = &["is_area_damage"];

#[derive(Default)]
pub(super) struct StatDescriptionIndex {
    loaded: HashMap<String, Option<DescribedStats>>,
}

struct DescribedStats {
    stats: HashSet<String>,
    parent: Option<String>,
}

impl StatDescriptionIndex {
    pub(super) fn contains(&mut self, ws: &Workspace, scope: &str, stat: &str) -> bool {
        if WHITELIST.contains(&stat) {
            return true;
        }
        let mut search_in = pat::replace(scope, ".csd", "");
        loop {
            if !self.loaded.contains_key(&search_in) {
                match load(ws, &search_in) {
                    Ok(described) => self.loaded.insert(search_in.clone(), described),
                    Err(e) => {
                        eprintln!("Error loading stat description: {e:#}");
                        return false;
                    }
                };
            }
            let Some(described) = &self.loaded[&search_in] else { return false };
            if described.stats.contains(stat) {
                return true;
            }
            match &described.parent {
                Some(parent) if !parent.is_empty() => search_in = parent.clone(),
                _ => return false,
            }
        }
    }
}

fn load(ws: &Workspace, name: &str) -> Result<Option<DescribedStats>> {
    let text = ws
        .read_text(&format!("Data/StatDescriptions/{name}.lua"))
        .or_else(|_| ws.read_text(&format!("Data/StatDescriptions/Specific_Skill_Stat_Descriptions/{name}.lua")))?;
    let Lit::Table(table) = parse_return(&text)? else {
        return Ok(None);
    };
    let mut stats = HashSet::new();
    let mut parent = None;
    for (key, value) in table.entries {
        let Lit::Str(key) = key else { continue };
        if matches!(value, Lit::Nil | Lit::Bool(false)) {
            continue;
        }
        if key == "parent" {
            match value {
                Lit::Str(p) => parent = Some(p),
                _ => bail!("{name}: parent is not a string"),
            }
        }
        stats.insert(key);
    }
    Ok(Some(DescribedStats { stats, parent }))
}
