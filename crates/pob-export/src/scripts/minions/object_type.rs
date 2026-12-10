//! `getOTStats`: the `Stats` blocks of a monster's `.ot` file and its ancestors.

use std::collections::HashSet;

use pob_lua_pattern as pat;

use crate::context::Ctx;
use crate::dat::table::utf16_to_utf8;
use crate::lua_util::{non_empty_lines, tonumber};

pub struct OtStat {
    pub id: String,
    /// `tonumber` of the assigned text; `None` when it is not numeric.
    pub value: Option<f64>,
}

/// Stats of `ot_file` (without the `.ot` extension), each parent's stats spliced in
/// where its `extends` line appears.
pub fn ot_stats(ctx: &Ctx, ot_file: &str) -> Vec<OtStat> {
    let mut out = Vec::new();
    collect(ctx, ot_file, &mut out, &mut HashSet::new());
    out
}

fn collect(ctx: &Ctx, ot_file: &str, out: &mut Vec<OtStat>, visited: &mut HashSet<String>) {
    if !visited.insert(ot_file.to_string()) {
        return;
    }
    let file = format!("{ot_file}.ot");
    let Some(bytes) = ctx.get_file(&file) else {
        eprintln!("Invalid OT File location: {file}");
        return;
    };
    let text = utf16_to_utf8(&bytes, 0);
    let mut in_stats = false;
    for line in non_empty_lines(&text) {
        if let Some(c) = pat::matches(line, "extends \"(.+)\"") {
            let parent = c.str(0);
            if parent != "Metadata/Monsters/Monster" && parent != "nothing" {
                collect(ctx, &parent, out, visited);
            }
        }
        if line.starts_with("Stats") {
            in_stats = true;
        } else if in_stats && line.starts_with('}') {
            in_stats = false;
        } else if in_stats && line.contains('=') && !line.contains("//") {
            let squeezed = pat::replace(line, "%s+", "");
            if let Some(c) = pat::matches(&squeezed, "^(.-)=(.+)$") {
                out.push(OtStat { id: c.str(0).into_owned(), value: tonumber(&c.str(1)) });
            }
        }
    }
}
