//! `Scripts/bases.lua`: item bases per class (`Data/Bases/*.lua`) and the rare
//! item templates (`Data/Rares.lua`).

mod base;
mod it_file;
mod rares;

use std::collections::{HashMap, HashSet};

use anyhow::Result;
use pob_lua_pattern as pat;

use super::{lua_error, process_template_file};
use crate::context::Ctx;
use crate::lua_util::tonumber;

pub(super) use base::granted_skill;

const ITEM_TYPES: &[&str] = &[
    "axe", "bow", "claw", "crossbow", "dagger", "fishing", "flail", "mace", "sceptre", "spear", "staff", "sword", "wand", "helmet",
    "body", "focus", "gloves", "boots", "shield", "quiver", "traptool", "amulet", "ring", "belt", "jewel", "flask", "talisman",
    "incursionlimb",
];

/// Directive state of one template file.
#[derive(Default)]
struct State {
    item_type: Option<String>,
    sub_type: Option<String>,
    force_show: bool,
    force_hide: bool,
    socket_limit: Option<f64>,
}

/// What the templates of one run share.
#[derive(Default)]
struct Bases {
    /// Visible base with the highest damage/defence sum, as (name, sum), by type then sub type.
    best: HashMap<String, HashMap<String, (String, f64)>>,
    /// Type and sub type of every visible base, by display name.
    all: HashMap<String, (String, Option<String>)>,
    emitted: HashSet<String>,
    /// Ids named by a `#base` directive; `#baseMatch` skips them.
    explicit: HashSet<String>,
    /// `#baseGroup` mod lists, by group name.
    group_mods: HashMap<String, String>,
}

pub fn run(ctx: &Ctx) -> Result<()> {
    ctx.load_stat_file("stat_descriptions.csd");
    let mut bases = Bases::default();
    for name in ITEM_TYPES {
        for line in ctx.ws.read_lines(&format!("Export/Bases/{name}.txt"))? {
            if let Some(c) = pat::matches(&line, "^#base ([%w/_]+)") {
                bases.explicit.insert(c.str(0).into_owned());
            }
        }
        template(ctx, &mut bases, name, "Data/Bases/")?;
    }
    eprintln!("Item bases exported.");
    template(ctx, &mut bases, "Rares", "Data/")?;
    eprintln!("Rare Item Templates Generated and Verified");
    Ok(())
}

fn template(ctx: &Ctx, bases: &mut Bases, name: &str, out_dir: &str) -> Result<()> {
    let mut state = State::default();
    process_template_file(ctx, name, "Export/Bases/", out_dir, |spec, args, out| {
        match spec {
            "type" => state.item_type = Some(args.to_string()),
            "subType" => state.sub_type = Some(args.to_string()),
            "forceShow" => state.force_show = args == "true",
            "forceHide" => state.force_hide = args == "true",
            "socketLimit" => state.socket_limit = tonumber(args),
            "base" => base::write(ctx, bases, &state, args, out)?,
            "baseMatch" => base_match(ctx, bases, &state, args, out)?,
            "baseGroup" => rares::base_group(bases, args)?,
            "setBestBase" => rares::set_best_base(bases, args, out)?,
            "setBase" => rares::set_base(bases, args, out)?,
            _ => return Ok(false),
        }
        Ok(true)
    })
}

/// `#baseMatch [column] pattern`: every base whose column (default `Id`) matches.
fn base_match(ctx: &Ctx, bases: &mut Bases, state: &State, args: &str, out: &mut String) -> Result<()> {
    let args: Vec<&str> = args.split_ascii_whitespace().collect();
    let (key, value) = match args.as_slice() {
        [] => return lua_error("bad argument #1 to 'match' (string expected, got nil)"),
        [value] => ("Id", *value),
        [key, value, ..] => (*key, *value),
    };
    for row in ctx.dat("BaseItemTypes").get_row_list_match(key, value) {
        let id = row.str("Id");
        if !bases.explicit.contains(&id) {
            base::write(ctx, bases, state, &id, out)?;
        }
    }
    Ok(())
}
