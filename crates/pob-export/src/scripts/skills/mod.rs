//! `Scripts/skills.lua`: `Data/Skills/*.lua` from the `Export/Skills/*.txt`
//! templates, then `Data/Gems.lua` for every gem a template emitted.

mod gems;
mod row_lists;
mod skill;
mod stat_check;
mod stat_set;

use std::collections::{HashMap, HashSet};

use anyhow::Result;
use pob_lua_pattern as pat;

use super::{lua_error, process_template_file};
use crate::context::Ctx;
use crate::dat::Row;
use crate::lj_table::LjTable;
use row_lists::RowLists;
use stat_check::StatDescriptionIndex;

const TEMPLATES: &[&str] = &["act_str", "act_dex", "act_int", "other", "minion", "spectre", "sup_str", "sup_dex", "sup_int"];

/// Supports named by their full base type, so the " Support" suffix is kept.
const FULL_NAME_GEMS: &[&str] = &["Metadata/Items/Gems/SupportGemBarrage"];

const WEAPON_CLASSES: &[(&str, &str)] = &[
    ("Claw", "Claw"),
    ("Dagger", "Dagger"),
    ("One Hand Sword", "One Hand Sword"),
    ("Thrusting One Hand Sword", "Thrusting One Hand Sword"),
    ("One Hand Axe", "One Hand Axe"),
    ("One Hand Mace", "One Hand Mace"),
    ("Bow", "Bow"),
    ("Crossbow", "Crossbow"),
    ("Fishing Rod", "Fishing Rod"),
    ("Warstaff", "Staff"),
    ("Two Hand Sword", "Two Hand Sword"),
    ("Two Hand Axe", "Two Hand Axe"),
    ("Two Hand Mace", "Two Hand Mace"),
    ("Unarmed", "None"),
    ("Flail", "Flail"),
    ("Spear", "Spear"),
    ("Talisman", "Talisman"),
];

pub fn run(ctx: &Ctx) -> Result<()> {
    let mut exporter = Exporter::new(ctx);
    for name in TEMPLATES {
        let mut state = FileState::default();
        process_template_file(ctx, name, "Export/Skills/", "Data/Skills/", |directive, args, out| {
            exporter.directive(&mut state, directive, args, out)
        })?;
    }
    gems::write(ctx, &exporter.lists, &exporter.gems, &exporter.true_gem_names)?;
    eprintln!("Skill data exported.");
    Ok(())
}

/// State shared by every template file.
struct Exporter<'a> {
    ctx: &'a Ctx,
    /// Gem effect ids emitted with a gem, written to `Gems.lua`.
    gems: HashSet<String>,
    /// Gem effect id to its `GemEffects.Name`, filled as skills find their gem.
    true_gem_names: HashMap<String, String>,
    /// Gem effect id to the first skill gem listing it.
    gem_by_effect: HashMap<String, Row<'a>>,
    lists: RowLists<'a>,
    stat_descriptions: StatDescriptionIndex,
}

/// The per-file `state` table handed to each directive.
#[derive(Default)]
struct FileState<'a> {
    no_gem: bool,
    add_skill_types: Option<Vec<String>>,
    info_granted_id: String,
    skill: Option<Skill<'a>>,
    granted: Option<Row<'a>>,
    from_spec: Option<String>,
    minion_list: Option<Vec<String>>,
    set: Option<SetState>,
    stat_description_scope: String,
}

struct Skill<'a> {
    display_name: String,
    /// The `#skill` stat set rows per level, which later sets build on.
    base_stat_rows: Vec<Option<Row<'a>>>,
    base_stat_set: Option<stat_set::StatSetData<'a>>,
    /// `extra.baseMultiplier` of each `#skill` level.
    level_base_multipliers: Vec<Option<f64>>,
    has_sets: bool,
    set_index: usize,
    add_skill_types: Option<Vec<String>>,
    is_meta: bool,
}

#[derive(Default)]
struct SetState {
    base_flags: Vec<String>,
    mods: Vec<String>,
    levels: Vec<SetLevel>,
    stats: Vec<String>,
    cannot_grant_to_minion: Vec<String>,
    constant_stats: Vec<(String, Option<f64>)>,
}

struct SetLevel {
    level: f64,
    values: Vec<f64>,
    extra: std::collections::BTreeMap<&'static str, f64>,
    /// Rendered entries, `"0"` for the placeholders of missing stats.
    stat_interpolation: LjTable<String>,
    actor_level: f64,
}

impl<'a> Exporter<'a> {
    fn new(ctx: &'a Ctx) -> Self {
        let mut gem_by_effect = HashMap::new();
        for gem in ctx.dat("SkillGems").rows() {
            for variant in gem.rows("GemEffects") {
                gem_by_effect.entry(variant.str("Id")).or_insert(gem);
            }
        }
        Self {
            ctx,
            gems: HashSet::new(),
            true_gem_names: HashMap::new(),
            gem_by_effect,
            lists: RowLists::new(ctx),
            stat_descriptions: StatDescriptionIndex::default(),
        }
    }

    fn directive(&mut self, state: &mut FileState<'a>, name: &str, args: &str, out: &mut String) -> Result<bool> {
        match name {
            "noGem" => state.no_gem = true,
            "hideFromSideBar" => out.push_str("\thideFromSideBar = true,\n"),
            "addSkillTypes" => state.add_skill_types = Some(words(args)),
            "skill" => self.skill(state, args, out)?,
            "skillEnd" => skill_end(state, out)?,
            "set" => self.set(state, args, out)?,
            "from" => state.from_spec = Some(args.to_string()),
            "minionList" => state.minion_list = Some(words(args)),
            "flags" => current_set(state)?.base_flags.extend(words(args)),
            "baseMod" => current_set(state)?.mods.push(args.to_string()),
            "mods" => self.mods(state, args, out)?,
            _ => return Ok(false),
        }
        Ok(true)
    }
}

fn skill_end(state: &mut FileState<'_>, out: &mut String) -> Result<()> {
    let Some(skill) = state.skill.take() else { return lua_error("attempt to index field 'skill' (a nil value)") };
    if skill.has_sets {
        out.push_str("\t}\n");
    }
    out.push('}');
    state.from_spec = None;
    state.minion_list = None;
    Ok(())
}

fn current_set<'s>(state: &'s mut FileState<'_>) -> Result<&'s mut SetState> {
    match state.set.as_mut() {
        Some(set) => Ok(set),
        None => lua_error("attempt to index local 'set' (a nil value)"),
    }
}

/// `"SkillType." .. Id` of an `ActiveSkillType` row.
fn map_ast(t: &Row<'_>) -> String {
    format!("SkillType.{}", t.str("Id"))
}

fn weapon_class(item_class_id: &str) -> Option<&'static str> {
    WEAPON_CLASSES.iter().find(|(k, _)| *k == item_class_id).map(|(_, v)| *v)
}

fn words(args: &str) -> Vec<String> {
    pat::gmatch(args, "%a+").map(|c| c.str(0).into_owned()).collect()
}
