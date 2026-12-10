//! `Scripts/minions.lua`: expands the `Export/Minions` templates into
//! `Data/Spectres.lua` and `Data/Minions.lua`.

mod object_type;
mod spawn;
mod stat_map;

use anyhow::Result;
use pob_lua_pattern as pat;

use super::{lua_error, process_template_file};
use crate::context::Ctx;
use crate::dat::{Row, Value};
use crate::lua_util::{num, round};
use object_type::ot_stats;
use spawn::SpawnIndex;
use stat_map::SkillStatMap;

const ITEM_CLASS_MAP: &[(&str, &str)] = &[
    ("Claw", "Claw"),
    ("Dagger", "Dagger"),
    ("Wand", "Wand"),
    ("One Hand Sword", "One Hand Sword"),
    ("Thrusting One Hand Sword", "One Hand Sword"),
    ("One Hand Axe", "One Hand Axe"),
    ("One Hand Mace", "One Hand Mace"),
    ("Crossbow", "Crossbow"),
    ("Bow", "Bow"),
    ("Fishing Rod", "Fishing Rod"),
    ("Staff", "Staff"),
    ("Warstaff", "Warstaff"),
    ("Two Hand Sword", "Two Hand Sword"),
    ("Two Hand Axe", "Two Hand Axe"),
    ("Two Hand Mace", "Two Hand Mace"),
    ("Shield", "Shield"),
    ("Sceptre", "One Hand Mace"),
    ("Flail", "Flail"),
    ("Spear", "Spear"),
    ("Talisman", "Talisman"),
    ("Unarmed", "None"),
];

const DAMAGE_FIXUPS: &[(&str, &str)] = &[
    ("MonsterSpeedAndDamageFixupSmall", "0.11"),
    ("MonsterSpeedAndDamageFixupLarge", "0.22"),
    ("MonsterSpeedAndDamageFixupComplete", "0.33"),
];

const RESISTANCES: &[(&str, &str)] = &[
    ("fireResist", "NormalFire"),
    ("coldResist", "NormalCold"),
    ("lightningResist", "NormalLightning"),
    ("chaosResist", "NormalChaos"),
    ("companionFireResist", "RareFire"),
    ("companionColdResist", "RareCold"),
    ("companionLightningResist", "RareLightning"),
    ("companionChaosResist", "RareChaos"),
];

/// Directive state for one template file. `extra_flags` survives `#monster` and
/// is only cleared by a successful `#emit`.
#[derive(Default)]
struct State {
    variety_id: String,
    name: String,
    limit: Option<String>,
    extra_flags: Vec<String>,
    extra_mods: Vec<String>,
    extra_skills: Vec<String>,
}

/// A monster mod line source: a `Mods` row or an `.ot` stat, with its stats in order.
struct ModStats {
    id: String,
    stats: Vec<(String, Option<f64>)>,
}

pub fn run(ctx: &Ctx) -> Result<()> {
    let stat_map = SkillStatMap::load(ctx)?;
    let spawns = SpawnIndex::build(ctx)?;
    for name in ["Spectres", "Minions"] {
        let mut state = State::default();
        process_template_file(ctx, name, "Export/Minions/", "Data/", |directive, args, out| {
            match directive {
                "monster" | "spectre" => state.monster(args),
                "limit" => state.limit = Some(args.to_string()),
                "flags" => state.extra_flags.extend(words(args)),
                "mod" => state.extra_mods.push(args.to_string()),
                "skill" => state.extra_skills.push(args.to_string()),
                "emit" => emit(ctx, &stat_map, &spawns, &mut state, out)?,
                _ => return Ok(false),
            }
            Ok(true)
        })?;
    }
    eprintln!("Minion data exported.");
    Ok(())
}

impl State {
    /// `#monster <MonsterId> [<Name>|#] [<ExtraSkills>...]`; `#` names it by its id.
    fn monster(&mut self, args: &str) {
        self.limit = None;
        self.extra_mods.clear();
        self.extra_skills.clear();
        let mut variety_id = None;
        let mut name = None;
        for arg in words(args) {
            if variety_id.is_none() {
                variety_id = Some(arg);
            } else if name.is_none() {
                name = Some(if arg == "#" { variety_id.clone().unwrap_or_default() } else { arg });
            } else {
                self.extra_skills.push(arg);
            }
        }
        self.variety_id = variety_id.unwrap_or_else(|| args.to_string());
        self.name = name.unwrap_or_else(|| args.to_string());
    }
}

fn emit(ctx: &Ctx, stat_map: &SkillStatMap, spawns: &SpawnIndex, state: &mut State, out: &mut String) -> Result<()> {
    let Some(variety) = ctx.dat("MonsterVarieties").get_row_str("Id", &state.variety_id) else {
        eprintln!("Invalid Variety: {}", state.variety_id);
        return Ok(());
    };
    let spawn = spawns.locations(&variety.str("Name"))?;
    let Some(monster_type) = variety.row("Type") else { return lua_error("attempt to index field 'Type' (a nil value)") };

    out.push_str(&format!("minions[\"{}\"] = {{\n", state.name));
    out.push_str(&format!("\tname = \"{}\",\n", variety.str("Name")));
    out.push_str("\tmonsterTags = { ");
    for tag in variety.rows("Tags") {
        out.push_str(&format!("\"{}\", ", tag.str("Id")));
    }
    out.push_str("},\n");
    if !state.extra_flags.is_empty() {
        out.push_str("\textraFlags = {\n");
        for flag in &state.extra_flags {
            out.push_str(&format!("\t\t{flag} = true,\n"));
        }
        out.push_str("\t},\n");
    }
    write_stats(out, &variety, &monster_type, state)?;
    out.push_str("\tspawnLocation = {\n");
    for name in &spawn {
        out.push_str(&format!("\t\t\"{name}\",\n"));
    }
    out.push_str("\t},\n");
    out.push_str("\tskillList = {\n");
    let skills = variety.rows("GrantedEffects").iter().map(|e| e.str("Id")).chain(state.extra_skills.iter().cloned()).collect::<Vec<_>>();
    for skill in skills {
        out.push_str(&format!("\t\t\"{skill}\",\n"));
    }
    out.push_str("\t},\n");
    out.push_str("\tmodList = {\n");
    for m in mod_stats(ctx, &variety) {
        write_mod(out, stat_map, &m)?;
    }
    for m in &state.extra_mods {
        out.push_str(&format!("\t\t{m},\n"));
    }
    out.push_str("\t},\n");
    out.push_str("}\n");
    state.extra_flags.clear();
    Ok(())
}

fn write_stats(out: &mut String, variety: &Row<'_>, monster_type: &Row<'_>, state: &State) -> Result<()> {
    let mut field = |key: &str, value: String| out.push_str(&format!("\t{key} = {value},\n"));
    field("life", num(variety.num("LifeMultiplier") / 100.0));
    if monster_type.bool("BaseDamageIgnoresAttackSpeed") {
        field("baseDamageIgnoresAttackSpeed", "true".into());
    }
    for (key, col) in [("energyShield", "EnergyShield"), ("armour", "Armour"), ("evasion", "Evasion")] {
        let v = monster_type.num(col);
        if v != 0.0 {
            field(key, num(v / 100.0));
        }
    }
    let Some(resists) = monster_type.raw_list("Resistances").first().and_then(Value::as_row) else {
        return lua_error("attempt to index field '?' (a nil value)");
    };
    for (key, col) in RESISTANCES {
        let Some(v) = resists.raw_list(col).first().and_then(Value::as_num) else {
            return lua_error("bad argument to 'write' (string expected, got nil)");
        };
        field(key, num(v));
    }
    field("damage", num(variety.num("DamageMultiplier") / 100.0));
    field("damageSpread", num(monster_type.num("DamageSpread") / 100.0));
    field("attackTime", num(variety.num("AttackDuration") / 1000.0));
    field("attackRange", num(variety.num("MaximumAttackRange")));
    // Minions don't need accuracy as of 0.3; 1 keeps consumers working.
    field("accuracy", "1".into());
    field("critChance", num(round(variety.num("AttackCrit") * 100.0, Some(2))));
    for m in variety.rows("Mods") {
        let id = m.str("Id");
        if let Some((_, fixup)) = DAMAGE_FIXUPS.iter().find(|(k, _)| *k == id) {
            field("damageFixup", fixup.to_string());
        }
    }
    for (key, col) in [("weaponType1", "MainHandItemClass"), ("weaponType2", "OffHandItemClass")] {
        let Some(class) = variety.row(col) else { continue };
        let class_id = class.str("Id");
        if let Some((_, weapon)) = ITEM_CLASS_MAP.iter().find(|(k, _)| *k == class_id) {
            field(key, format!("\"{weapon}\""));
        }
    }
    if let Some(limit) = &state.limit {
        field("limit", format!("\"{limit}\""));
    }
    field("baseMovementSpeed", num(variety.num("MovementSpeed")));
    let experience = variety.num("ExperienceMultiplier") / 100.0;
    field("spectreReservation", num((experience.powf(0.75) * 50.0).floor()));
    field("companionReservation", num((experience.sqrt() * 100.0).floor() / 100.0 * 30.0));
    if let Some(category) = variety.row("MonsterCategory") {
        field("monsterCategory", format!("\"{}\"", category.str("Type")));
    }
    Ok(())
}

/// `Mods`, then `SpecialMods`, then the `.ot` file's stats.
fn mod_stats(ctx: &Ctx, variety: &Row<'_>) -> Vec<ModStats> {
    let mut list: Vec<ModStats> = variety
        .rows("Mods")
        .into_iter()
        .chain(variety.rows("SpecialMods"))
        .map(|m| {
            let stats = (1..=6)
                .filter_map(|i| {
                    let stat = m.row(&format!("Stat{i}"))?;
                    let value = m.raw_list(&format!("Stat{i}Value")).first().and_then(Value::as_num);
                    Some((stat.str("Id"), value))
                })
                .collect();
            ModStats { id: m.str("Id"), stats }
        })
        .collect();
    list.extend(ot_stats(ctx, &variety.str("ObjectType")).into_iter().map(|s| ModStats { id: s.id.clone(), stats: vec![(s.id, s.value)] }));
    list
}

fn write_mod(out: &mut String, stat_map: &SkillStatMap, m: &ModStats) -> Result<()> {
    for (stat, value) in &m.stats {
        let Some(value) = *value else { return lua_error("attempt to concatenate a nil value") };
        let stats = format!(" [{stat} = {}]", num(value));
        match stat_map.mod_call(stat, value)? {
            Some(call) => out.push_str(&format!("\t\t{call}), -- {}{stats}\n", m.id)),
            None => out.push_str(&format!("\t\t-- {}{stats}\n", m.id)),
        }
    }
    Ok(())
}

fn words(s: &str) -> Vec<String> {
    pat::gmatch(s, "%S+").map(|c| c.str(0).into_owned()).collect()
}
