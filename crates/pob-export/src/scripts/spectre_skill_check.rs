//! `Scripts/spectreSkillCheck.lua`: reports spectres in `Data/Spectres.lua`
//! whose skill list has no skill defined in the spectre, minion or other skill files.

use std::collections::{BTreeMap, HashSet};

use anyhow::Result;
use pob_lua_pattern as pat;

use crate::context::Ctx;

const SKILL_FILES: &[&str] = &["Data/Skills/Spectre.lua", "Data/Skills/Minion.lua", "Data/Skills/Other.lua"];

pub fn run(ctx: &Ctx) -> Result<()> {
    let mut known = HashSet::new();
    for file in SKILL_FILES {
        let Ok(lines) = ctx.ws.read_lines(file) else { continue };
        for line in lines {
            if let Some(c) = pat::matches(&line, "skills%[%\"(.-)%\"%]") {
                known.insert(c.str(0).into_owned());
            }
        }
    }

    // The Lua tool visits spectres in hash order, which varies per run; sort for a stable report.
    let mut missing = 0;
    for (id, skills) in &parse_spectres(ctx) {
        if skills.iter().any(|s| known.contains(s)) {
            continue;
        }
        missing += 1;
        eprintln!("No spectre skill: {id}");
    }
    eprintln!("Total Spectres without at least one skill: {missing}");
    Ok(())
}

/// Spectre ids with the quoted names inside their `skillList = { ... }`.
/// A later definition of the same id replaces the earlier one.
fn parse_spectres(ctx: &Ctx) -> BTreeMap<String, Vec<String>> {
    let mut spectres = BTreeMap::new();
    let Ok(lines) = ctx.ws.read_lines("Data/Spectres.lua") else { return spectres };
    let mut current: Option<String> = None;
    let mut in_skill_list = false;
    for line in lines {
        if let Some(c) = pat::matches(&line, "minions%[%\"(.-)%\"%]") {
            let id = c.str(0).into_owned();
            spectres.insert(id.clone(), Vec::new());
            current = Some(id);
        }
        if pat::find(&line, "skillList%s*=%s*{", 1, false).is_some() {
            in_skill_list = true;
        }
        if in_skill_list && let Some(skills) = current.as_ref().and_then(|id| spectres.get_mut(id)) {
            skills.extend(pat::gmatch(&line, "%\"(.-)%\"").map(|c| c.str(0).into_owned()));
        }
        if in_skill_list && line.contains('}') {
            in_skill_list = false;
        }
    }
    spectres
}
