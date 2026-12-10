//! The `#skill <GrantedEffectId> [<Display name>]` directive: skill header,
//! skill types and the per-level data of the granted effect.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use anyhow::Result;
use pob_lua_pattern as pat;

use super::{Exporter, FULL_NAME_GEMS, FileState, Skill, lua_error, map_ast, weapon_class};
use crate::context::Ctx;
use crate::dat::{Row, Value};
use crate::lua_util::{escape_ggg_string, num, sanitise_text};

struct Level {
    level: f64,
    extra: BTreeMap<&'static str, f64>,
    cost: BTreeMap<String, f64>,
}

struct QualityStat {
    id: String,
    value: f64,
    set_indexes: Vec<f64>,
}

impl<'a> Exporter<'a> {
    pub(super) fn skill(&mut self, state: &mut FileState<'a>, args: &str, out: &mut String) -> Result<()> {
        let (granted_id, display_name) = match pat::matches(args, "(%w+) (.+)") {
            Some(c) => (c.str(0).into_owned(), c.str(1).into_owned()),
            None => (args.to_string(), args.to_string()),
        };
        state.info_granted_id = granted_id.clone();
        writeln!(out, "skills[\"{granted_id}\"] = {{")?;
        let ctx = self.ctx;
        let Some(granted) = ctx.dat("GrantedEffects").get_row_str("Id", &granted_id) else {
            eprintln!("Unknown GE: \"{granted_id}\"");
            return Ok(());
        };
        let gem_effects = ctx.dat("GemEffects");
        let granted_value = Value::Row(granted);
        let mut secondary_effect = false;
        let mut gem_effect = gem_effects.get_row("GrantedEffect", &granted_value);
        if gem_effect.is_none() {
            gem_effect = gem_effects.get_row("AdditionalGrantedEffects", &granted_value);
            secondary_effect = gem_effect.is_some();
        }
        let skill_gem = gem_effect.and_then(|effect| self.find_gem(effect));
        let is_support = granted.bool("IsSupport");
        let per_level = self.lists.get("GrantedEffectsPerLevel", "GrantedEffect", Some(granted));
        let mut gem_levels = per_level.len();
        let mut skill = Skill {
            display_name: String::new(),
            base_stat_rows: Vec::new(),
            base_stat_set: None,
            level_base_multipliers: Vec::new(),
            has_sets: false,
            set_index: 1,
            add_skill_types: state.add_skill_types.take(),
            is_meta: false,
        };
        state.granted = Some(granted);
        match (skill_gem, gem_effect) {
            (Some(gem), Some(effect)) if !state.no_gem => {
                self.gems.insert(effect.str("Id"));
                if is_support {
                    let base = gem.row("BaseItemType").expect("gem base type");
                    let name = base.str("Name");
                    let name = if FULL_NAME_GEMS.contains(&base.str("Id").as_str()) { name } else { name.replace(" Support", "") };
                    skill.display_name = sanitise_text(&name);
                    writeln!(out, "\tname = \"{}\",", skill.display_name)?;
                    let description = effect.str("Description");
                    if !description.is_empty() {
                        writeln!(out, "\tdescription = \"{}\",", escape_description(&description))?;
                    }
                    gem_levels = 1;
                } else {
                    let active_name = active_skill(&granted)?.str("DisplayName");
                    skill.display_name = match self.true_gem_names.get(&effect.str("Id")) {
                        Some(name) if !secondary_effect => name.clone(),
                        _ => active_name.clone(),
                    };
                    writeln!(out, "\tname = \"{}\",", sanitise_text(&skill.display_name))?;
                    writeln!(out, "\tbaseTypeName = \"{active_name}\",")?;
                }
            }
            _ => {
                let mut display_name = display_name;
                if display_name == args && !is_support {
                    display_name = match gem_effect.and_then(|e| self.true_gem_names.get(&e.str("Id"))) {
                        Some(name) => name.clone(),
                        None => active_skill(&granted)?.str("DisplayName"),
                    };
                }
                skill.display_name = sanitise_text(&display_name);
                writeln!(out, "\tname = \"{display_name}\",")?;
                out.push_str("\thidden = true,\n");
            }
        }
        if let Some(icon) = granted.row("ActiveSkill").and_then(|a| a.get("Icon").as_str().map(str::to_string)) {
            writeln!(out, "\ticon = \"{icon}\",")?;
        }
        if let Some(from) = &state.from_spec {
            writeln!(out, "\tfrom{} = true,", capitalize_lower(from))?;
        }
        if let Some(minions) = &state.minion_list {
            out.push_str("\tminionList = {\n");
            for minion in minions {
                writeln!(out, "\t\t\"{minion}\",")?;
            }
            out.push_str("\t},\n");
        }
        state.no_gem = false;
        if let Some(gem) = skill_gem {
            writeln!(out, "\tcolor = {},", gem_color(&gem))?;
        }

        let levels = self.levels(&granted, skill_gem, &per_level, gem_levels, &mut skill)?;
        let quality = if skill_gem.is_some() && is_support { None } else { Some(quality_stats(ctx, &granted)?) };
        if is_support {
            write_support_types(ctx, &granted, skill_gem, out)?;
        } else {
            write_active_types(&granted, &skill, out)?;
        }
        if let Some((quality, alt_quality)) = quality {
            write_quality_stats(out, "qualityStats", &quality)?;
            write_quality_stats(out, "altQualityStats", &alt_quality)?;
        }
        write_levels(out, &levels)?;
        state.skill = Some(skill);
        Ok(())
    }

    /// The first skill gem listing `effect`, recording its gem effect name.
    fn find_gem(&mut self, effect: Row<'a>) -> Option<Row<'a>> {
        let id = effect.str("Id");
        let gem = *self.gem_by_effect.get(&id)?;
        let named = self.ctx.dat("GemEffects").get_row_str("Id", &id).expect("gem effect by id");
        let name = named.str("Name");
        if !name.is_empty() {
            self.true_gem_names.insert(id, name);
        }
        Some(gem)
    }

    fn levels(
        &self,
        granted: &Row<'a>,
        skill_gem: Option<Row<'a>>,
        per_level: &[Row<'a>],
        gem_levels: usize,
        skill: &mut Skill<'a>,
    ) -> Result<Vec<Level>> {
        let mut stats_per_level = self.lists.get("GrantedEffectStatSetsPerLevel", "GrantedEffect", Some(*granted));
        let primary_set = self.ctx.dat("GrantedEffectStatSets").get_row_str("Id", &granted.str("Id"));
        let primary_stats_per_level = self.lists.get("GrantedEffectStatSetsPerLevel", "GrantedEffectStatSets", primary_set);
        if primary_stats_per_level.len() >= gem_levels {
            stats_per_level = primary_stats_per_level;
        }
        let progression = skill_gem
            .map(|gem| self.lists.get("ItemExperiencePerLevel", "ItemExperienceType", gem.row("GemLevelProgression")));
        let cost_types = granted.rows("CostType");
        let mut next_level_requirement = 0.0;
        let mut levels = Vec::with_capacity(gem_levels);
        for indx in 0..gem_levels {
            let Some(level_row) = per_level.get(indx) else { return lua_error("attempt to index local 'levelRow' (a nil value)") };
            let stat_row = stats_per_level.get(indx).copied();
            skill.base_stat_rows.push(stat_row);
            let mut level = Level { level: level_row.num("Level"), extra: BTreeMap::new(), cost: BTreeMap::new() };
            let required = progression.as_ref().and_then(|p| p.get(indx)).map_or(0.0, |p| p.num("PlayerLevel"));
            let level_requirement = required.max(next_level_requirement);
            level.extra.insert("levelRequirement", level_requirement);
            next_level_requirement = level_requirement;
            let cost_amounts = level_row.nums("CostAmounts");
            for (i, cost) in cost_types.iter().enumerate() {
                let resource = cost.str("Resource");
                match cost_amounts.get(i) {
                    Some(amount) => level.cost.insert(resource, *amount),
                    None => level.cost.remove(&resource),
                };
            }
            let extra = &mut level.extra;
            let value = |col: &str| level_row.num(col);
            if value("SpiritReservation") != 0.0 {
                extra.insert("spiritReservationFlat", value("SpiritReservation"));
            }
            if value("ReservationMultiplier") != 100.0 {
                extra.insert("reservationMultiplier", value("ReservationMultiplier") - 100.0);
            }
            if value("CostMultiplier") != 100.0 {
                extra.insert("manaMultiplier", value("CostMultiplier") - 100.0);
            }
            if value("AttackSpeedMultiplier") != 0.0 {
                extra.insert("attackSpeedMultiplier", value("AttackSpeedMultiplier"));
            }
            if value("AttackTime") != 0.0 {
                extra.insert("attackTime", value("AttackTime"));
            }
            if value("Cooldown") != 0.0 {
                extra.insert("cooldown", value("Cooldown") / 1000.0);
            }
            if value("PvPDamageMultiplier") != 0.0 {
                extra.insert("PvPDamageMultiplier", value("PvPDamageMultiplier"));
            }
            if value("StoredUses") != 0.0 {
                extra.insert("storedUses", value("StoredUses"));
            }
            if let Some(stat_row) = stat_row {
                if stat_row.num("AttackCritChance") != 0.0 {
                    extra.insert("critChance", stat_row.num("AttackCritChance") / 100.0);
                }
                if stat_row.num("OffhandCritChance") != 0.0 {
                    extra.insert("critChance", stat_row.num("OffhandCritChance") / 100.0);
                }
                if stat_row.num("BaseMultiplier") != 0.0 {
                    extra.insert("baseMultiplier", stat_row.num("BaseMultiplier") / 10000.0 + 1.0);
                }
            }
            if value("VaalSouls") != 0.0 {
                level.cost.insert("Soul".into(), value("VaalSouls"));
            }
            if value("VaalStoredUses") != 0.0 {
                extra.insert("vaalStoredUses", value("VaalStoredUses"));
            }
            if value("SoulGainPreventionDuration") != 0.0 {
                extra.insert("soulPreventionDuration", value("SoulGainPreventionDuration") / 1000.0);
            }
            skill.level_base_multipliers.push(level.extra.get("baseMultiplier").copied());
            levels.push(level);
        }
        Ok(levels)
    }
}

/// `{ qualityStats, altQualityStats }` of a skill that is not a support gem.
fn quality_stats(ctx: &Ctx, granted: &Row<'_>) -> Result<(Vec<QualityStat>, Vec<QualityStat>)> {
    let Some(quality) = ctx.dat("GrantedEffectQualityStats").get_row("GrantedEffect", &Value::Row(*granted)) else {
        return Ok((Vec::new(), Vec::new()));
    };
    let read = |stats: &str, values: &str, indexes: &str| -> Result<Vec<QualityStat>> {
        let values = quality.nums(values);
        let set_indexes = quality.nums(indexes);
        quality
            .rows(stats)
            .iter()
            .enumerate()
            .map(|(i, stat)| match values.get(i) {
                Some(v) => Ok(QualityStat { id: stat.str("Id"), value: v / 1000.0, set_indexes: set_indexes.clone() }),
                None => lua_error("attempt to perform arithmetic on a nil value"),
            })
            .collect()
    };
    Ok((read("GrantedStats", "StatValues", "StatSetIndex")?, read("AltStats", "AltStatValues", "AltStatSetIndex")?))
}

fn write_support_types(ctx: &Ctx, granted: &Row<'_>, skill_gem: Option<Row<'_>>, out: &mut String) -> Result<()> {
    out.push_str("\tsupport = true,\n");
    write_types(out, "\trequireSkillTypes = { ", &granted.rows("SupportTypes"))?;
    let add_types = granted.rows("AddTypes");
    let is_trigger = add_types.iter().any(|t| map_ast(t) == "SkillType.Triggered");
    write_types(out, "\taddSkillTypes = { ", &add_types)?;
    write_types(out, "\texcludeSkillTypes = { ", &granted.rows("ExcludeTypes"))?;
    if let Some(gem) = skill_gem {
        let support_gem = support_gem_of(ctx, &gem)?;
        let family = support_gem.rows("Family");
        if !family.is_empty() {
            out.push_str("\tgemFamily = { ");
            for f in &family {
                write!(out, "\"{}\",", f.str("Id"))?;
            }
            out.push_str("},\n");
        }
        if let (true, Some(flavour)) = (support_gem.bool("Lineage"), support_gem.row("FlavourText")) {
            out.push_str("\tisLineage = true,\n");
            out.push_str("\tflavourText = {");
            for line in clean_and_split(&flavour.str("Text")) {
                write!(out, "\"{line}\", ")?;
            }
            out.push_str("},\n");
        }
    }
    if is_trigger {
        out.push_str("\tisTrigger = true,\n");
    }
    if granted.bool("SupportGemsOnly") {
        out.push_str("\tsupportGemsOnly = true,\n");
    }
    if granted.bool("IgnoreMinionTypes") {
        out.push_str("\tignoreMinionTypes = true,\n");
    }
    Ok(())
}

fn write_active_types(granted: &Row<'_>, skill: &Skill<'_>, out: &mut String) -> Result<()> {
    let active = active_skill(granted)?;
    let description = active.str("Description");
    if !description.is_empty() {
        writeln!(out, "\tdescription = \"{}\",", escape_description(&description))?;
    }
    out.push_str("\tskillTypes = { ");
    for t in active.rows("SkillTypes") {
        write!(out, "[{}] = true, ", map_ast(&t))?;
    }
    for t in skill.add_skill_types.iter().flatten() {
        write!(out, "[SkillType.{t}] = true, ")?;
    }
    out.push_str("},\n");
    let minion_types = active.rows("MinionSkillTypes");
    if !minion_types.is_empty() {
        out.push_str("\tminionSkillTypes = { ");
        for t in &minion_types {
            write!(out, "[{}] = true, ", map_ast(t))?;
        }
        out.push_str("},\n");
    }
    let mut weapon_types = BTreeSet::new();
    if let Some(restrictions) = active.row("WeaponRestrictions") {
        for class in restrictions.rows("WeaponClass") {
            let item_class = class.row("ItemClass").expect("weapon class item class");
            weapon_types.extend(weapon_class(&item_class.str("Id")));
        }
    }
    if !weapon_types.is_empty() {
        out.push_str("\tweaponTypes = {\n");
        for t in weapon_types {
            writeln!(out, "\t\t[\"{t}\"] = true,")?;
        }
        out.push_str("\t},\n");
    }
    let totem = active.num("SkillTotem");
    if totem < 25.0 {
        writeln!(out, "\tskillTotemId = {},", num(totem))?;
    }
    writeln!(out, "\tcastTime = {},", num(granted.num("CastTime") / 1000.0))?;
    if granted.bool("CannotBeSupported") {
        out.push_str("\tcannotBeSupported = true,\n");
    }
    Ok(())
}

fn write_types(out: &mut String, header: &str, types: &[Row<'_>]) -> Result<()> {
    out.push_str(header);
    for t in types {
        write!(out, "{}, ", map_ast(t))?;
    }
    out.push_str("},\n");
    Ok(())
}

fn write_quality_stats(out: &mut String, name: &str, stats: &[QualityStat]) -> Result<()> {
    writeln!(out, "\t{name} = {{")?;
    for stat in stats {
        let indexes: Vec<String> = stat.set_indexes.iter().map(|n| num(*n)).collect();
        writeln!(out, "\t\t{{ \"{}\", {}, {{ {} }} }},", stat.id, num(stat.value), indexes.join(", "))?;
    }
    out.push_str("\t},\n");
    Ok(())
}

fn write_levels(out: &mut String, levels: &[Level]) -> Result<()> {
    out.push_str("\tlevels = {\n");
    for level in levels {
        write!(out, "\t\t[{}] = {{ ", num(level.level))?;
        for (k, v) in &level.extra {
            write!(out, "{k} = {}, ", num(*v))?;
        }
        if !level.cost.is_empty() {
            out.push_str("cost = { ");
            for (k, v) in &level.cost {
                write!(out, "{k} = {}, ", num(*v))?;
            }
            out.push_str("}, ");
        }
        out.push_str("},\n");
    }
    out.push_str("\t},\n");
    Ok(())
}

pub(super) fn active_skill<'a>(granted: &Row<'a>) -> Result<Row<'a>> {
    match granted.row("ActiveSkill") {
        Some(active) => Ok(active),
        None => lua_error("attempt to index field 'ActiveSkill' (a nil value)"),
    }
}

/// The `SupportGems` row of a skill gem, looked up through its base type id.
pub(super) fn support_gem_of<'a>(ctx: &'a Ctx, gem: &Row<'_>) -> Result<Row<'a>> {
    let base_id = gem.row("BaseItemType").expect("gem base type").str("Id");
    let base = ctx.dat("BaseItemTypes").get_row_str("Id", &base_id).map_or(Value::Nil, Value::Row);
    let skill_gem = ctx.dat("SkillGems").get_row("BaseItemType", &base).map_or(Value::Nil, Value::Row);
    match ctx.dat("SupportGems").get_row("SkillGem", &skill_gem) {
        Some(support) => Ok(support),
        None => lua_error("attempt to index local 'supportGem' (a nil value)"),
    }
}

/// 1 red, 2 green, 3 blue, 4 white, by the dominant attribute requirement.
fn gem_color(gem: &Row<'_>) -> u8 {
    if gem.num("Str") >= 50.0 {
        1
    } else if gem.num("Int") >= 50.0 {
        3
    } else if gem.num("Dex") >= 50.0 {
        2
    } else {
        4
    }
}

/// `escapeGGGString` of a description with quotes escaped and newlines as `\n`.
pub(super) fn escape_description(text: &str) -> String {
    escape_ggg_string(&text.replace('"', "\\\"").replace('\r', "").replace('\n', "\\n"))
}

/// Flavour text as trimmed, quote-escaped, non-empty lines.
fn clean_and_split(text: &str) -> Vec<String> {
    let text = text.replace("\r\n", "\n");
    pat::gmatch(&text, "[^\n]+")
        .map(|c| pat::matches(&c.str(0), "^%s*(.-)%s*$").map(|t| t.str(0).into_owned()).unwrap_or_default())
        .filter(|line| !line.is_empty())
        .map(|line| line.replace('"', "\\\""))
        .collect()
}

/// `s:gsub("^%l", string.upper)`.
fn capitalize_lower(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if c.is_ascii_lowercase() => c.to_ascii_uppercase().to_string() + chars.as_str(),
        _ => s.to_string(),
    }
}
