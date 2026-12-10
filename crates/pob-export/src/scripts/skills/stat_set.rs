//! The `#set <GrantedEffectStatSetsId>` and `#mods` directives: per-level stat
//! values of a stat set, merged onto the skill's first set for later sets.

use std::collections::{BTreeMap, HashSet};
use std::fmt::Write;

use anyhow::Result;
use pob_lua_pattern as pat;

use super::skill::active_skill;
use super::{Exporter, FileState, SetLevel, SetState, Skill, lua_error};
use crate::dat::Row;
use crate::lj_table::LjTable;
use crate::lua_util::{num, sanitise_text};

/// The fields of a `GrantedEffectStatSets` row the export reads, merged with
/// the skill's first set for later sets.
#[derive(Clone)]
pub(super) struct StatSetData<'a> {
    implicit_stats: Vec<Row<'a>>,
    constant_stats: Vec<Row<'a>>,
    constant_stats_values: Vec<f64>,
    base_effectiveness: f64,
    incremental_effectiveness: f64,
    damage_incremental_effectiveness: f64,
}

/// One `GrantedEffectStatSetsPerLevel` row, with later sets' lists prefixed by
/// the first set's.
struct StatRow<'a> {
    gem_level: f64,
    attack_crit_chance: f64,
    offhand_crit_chance: f64,
    base_multiplier: f64,
    actor_level: f64,
    base_resolved_values: Vec<Option<f64>>,
    float_stats: Vec<Row<'a>>,
    float_stats_values: Vec<f64>,
    stat_interpolations: Vec<f64>,
    interpolation_bases: Vec<Row<'a>>,
    additional_stats: Vec<Row<'a>>,
    additional_stats_values: Vec<Option<f64>>,
    additional_boolean_stats: Vec<Row<'a>>,
    /// Only set for later sets; the dat table has no such column.
    base_stats: Option<Vec<Row<'a>>>,
}

/// Stat ids seen in this set and the order of the first level's stats.
#[derive(Default)]
struct StatOrder {
    seen: HashSet<String>,
    order: Vec<String>,
}

impl<'a> Exporter<'a> {
    pub(super) fn set(&mut self, state: &mut FileState<'a>, args: &str, out: &mut String) -> Result<()> {
        let ctx = self.ctx;
        let Some(original) = ctx.dat("GrantedEffectStatSets").get_row_str("Id", args) else {
            eprintln!("{args} is not a valid Granted Effect");
            return lua_error("table index is nil");
        };
        let stats_per_level = self.lists.get("GrantedEffectStatSetsPerLevel", "GrantedEffectStatSets", Some(original));
        let Some(skill) = state.skill.as_mut() else { return lua_error("attempt to index field 'skill' (a nil value)") };
        let label = match original.row("LabelType") {
            Some(label_type) => label_type.str("Label"),
            None => skill.display_name.clone(),
        };
        let label = sanitise_text(&label);
        if !skill.has_sets {
            out.push_str("\tstatSets = {\n");
        }
        skill.has_sets = true;
        let mut set = SetState::default();
        let mut remove_stats: Vec<String> = original.rows("RemoveStats").iter().map(|s| s.str("Id")).collect();
        let use_set_attack_multi = original.bool("UseSetAttackMulti");
        let mut stat_set = StatSetData::read(&original);
        if skill.set_index == 1 {
            skill.base_stat_set = Some(stat_set.clone());
        } else {
            stat_set = stat_set.merged_onto(base_stat_set(skill)?);
        }

        let mut stat_order = StatOrder::default();
        let resolve_values = stats_per_level.len() > 5;
        for (indx, stat_row) in stats_per_level.iter().enumerate() {
            let mut row = StatRow::read(stat_row);
            let base_row = skill.base_stat_rows.get(indx).copied().flatten();
            let mut level = SetLevel {
                level: row.gem_level,
                values: Vec::new(),
                extra: BTreeMap::new(),
                stat_interpolation: LjTable::new(),
                actor_level: 1.0,
            };
            if skill.set_index != 1 {
                apply_base_level(skill, indx, use_set_attack_multi, base_row, &mut row, &mut level)?;
            }
            level.stat_interpolation = interpolation_table(&row.stat_interpolations);
            level.actor_level = row.actor_level;
            let mut temp_remove_stats = remove_stats.clone();
            if !remove_stats.is_empty() {
                let Some(base_stats) = &row.base_stats else {
                    return lua_error("Unknown key BaseStats for grantedeffectstatsetsperlevel.datc64");
                };
                drop_absent_remove_stats(base_stats, &mut remove_stats, &mut temp_remove_stats);
            }
            let first_level = indx == 0;
            let mut order_index = 1;
            for (i, stat) in row.float_stats.iter().enumerate() {
                let id = stat.str("Id");
                if take_first(&mut temp_remove_stats, &id) {
                    set_at(&mut row.base_resolved_values, i, 0.0);
                }
                stat_order.add_stat(&mut set, &mut level, stat, &id, first_level, &mut order_index, &label);
                if resolve_values {
                    level.values.extend(row.base_resolved_values.get(i).copied().flatten());
                    let at = if skill.set_index != 1 { level.values.len() } else { order_index };
                    level.stat_interpolation.set(at as f64, Some("1".into()));
                } else {
                    let (Some(value), Some(base)) = (row.float_stats_values.get(i), row.interpolation_bases.get(i)) else {
                        return lua_error("attempt to perform arithmetic on a nil value");
                    };
                    let base = base.num("Value");
                    level.values.push(value / if base > 0.00001 { base } else { 0.00001 });
                }
                order_index += 1;
            }
            for (i, stat) in row.additional_stats.iter().enumerate() {
                let id = stat.str("Id");
                if take_first(&mut temp_remove_stats, &id) {
                    set_at(&mut row.additional_stats_values, i, 0.0);
                }
                stat_order.add_stat(&mut set, &mut level, stat, &id, first_level, &mut order_index, &label);
                level.values.extend(row.additional_stats_values.get(i).copied().flatten());
                level.stat_interpolation.set(order_index as f64, Some("1".into()));
                order_index += 1;
            }
            for stat in &row.additional_boolean_stats {
                let id = stat.str("Id");
                if take_first(&mut temp_remove_stats, &id) || !stat_order.seen.insert(id.clone()) {
                    continue;
                }
                if stat.bool("CannotGrantToMinion") && !set.cannot_grant_to_minion.contains(&id) {
                    set.cannot_grant_to_minion.push(id.clone());
                }
                set.stats.push(id);
            }
            set.levels.push(level);
        }
        for stat in &stat_set.implicit_stats {
            let id = stat.str("Id");
            if !take_first(&mut remove_stats, &id) && stat_order.seen.insert(id.clone()) {
                set.stats.push(id);
            }
        }
        for (i, stat) in stat_set.constant_stats.iter().enumerate() {
            let id = stat.str("Id");
            if !take_first(&mut remove_stats, &id) {
                set.constant_stats.push((id, stat_set.constant_stats_values.get(i).copied()));
            }
        }

        writeln!(out, "\t\t[{}] = {{", skill.set_index)?;
        writeln!(out, "\t\t\tlabel = \"{label}\",")?;
        if stat_set.base_effectiveness != 1.0 {
            writeln!(out, "\t\t\tbaseEffectiveness = {},", num(stat_set.base_effectiveness))?;
        }
        if stat_set.incremental_effectiveness != 0.0 {
            writeln!(out, "\t\t\tincrementalEffectiveness = {},", num(stat_set.incremental_effectiveness))?;
        }
        if stat_set.damage_incremental_effectiveness != 0.0 {
            writeln!(out, "\t\t\tdamageIncrementalEffectiveness = {},", num(stat_set.damage_incremental_effectiveness))?;
        }
        let Some(granted) = state.granted else { return lua_error("attempt to index field 'granted' (a nil value)") };
        state.stat_description_scope = if granted.bool("IsSupport") {
            let gem_effects = self.lists.get("GemEffects", "AdditionalGrantedEffects", Some(granted));
            if let Some(first) = gem_effects.first() {
                skill.is_meta |= first.rows("Tags").iter().any(|t| t.str("Id") == "meta");
            }
            if skill.is_meta { "meta_gem_stat_descriptions" } else { "gem_stat_descriptions" }.to_string()
        } else {
            stat_description_scope(&active_skill(&granted)?.str("StatDescription"), skill.set_index)
        };
        writeln!(out, "\t\t\tstatDescriptionScope = \"{}\",", state.stat_description_scope)?;
        skill.set_index += 1;
        state.set = Some(set);
        Ok(())
    }

    pub(super) fn mods(&mut self, state: &mut FileState<'a>, args: &str, out: &mut String) -> Result<()> {
        let Some(set) = state.set.take() else {
            eprintln!("No statSet set, you're likely missing a #set directive in the .txt file");
            return Ok(());
        };
        if !args.contains("noBaseFlags") {
            out.push_str("\t\t\tbaseFlags = {\n");
            for flag in &set.base_flags {
                out.push_str(&format!("\t\t\t\t{flag} = true,\n"));
            }
            out.push_str("\t\t\t},\n");
        }
        if !args.contains("noBaseMods") && !set.mods.is_empty() {
            out.push_str("\t\t\tbaseMods = {\n");
            for m in &set.mods {
                out.push_str(&format!("\t\t\t\t{m},\n"));
            }
            out.push_str("\t\t\t},\n");
        }
        if !args.contains("noStats") {
            write_stats(&set, out)?;
        }
        if !args.contains("noLevels") {
            write_levels(&set.levels, out);
        }
        out.push_str("\t\t},\n");
        self.validate_stats(state, &set);
        Ok(())
    }

    fn validate_stats(&mut self, state: &FileState<'_>, set: &SetState) {
        let scope = &state.stat_description_scope;
        let mut print_header = true;
        let stats = set.stats.iter().map(|s| ("Stat", s));
        let constants = set.constant_stats.iter().map(|(s, _)| ("Constant Stat", s));
        for (kind, stat) in stats.chain(constants) {
            if self.stat_descriptions.contains(&self.ctx.ws, scope, stat) {
                continue;
            }
            if print_header {
                print_header = false;
                eprintln!("====================================\nSkill {}: ", state.info_granted_id);
            }
            eprintln!("{kind} {stat} not found in stat description {scope}");
        }
    }
}

impl<'a> StatSetData<'a> {
    fn read(row: &Row<'a>) -> Self {
        Self {
            implicit_stats: row.rows("ImplicitStats"),
            constant_stats: row.rows("ConstantStats"),
            constant_stats_values: row.nums("ConstantStatsValues"),
            base_effectiveness: row.num("BaseEffectiveness"),
            incremental_effectiveness: row.num("IncrementalEffectiveness"),
            damage_incremental_effectiveness: row.num("DamageIncrementalEffectiveness"),
        }
    }

    fn merged_onto(self, base: &Self) -> Self {
        Self {
            implicit_stats: concat(&base.implicit_stats, self.implicit_stats),
            constant_stats: concat(&base.constant_stats, self.constant_stats),
            constant_stats_values: concat(&base.constant_stats_values, self.constant_stats_values),
            base_effectiveness: if self.base_effectiveness == 1.0 { base.base_effectiveness } else { self.base_effectiveness },
            incremental_effectiveness: if self.incremental_effectiveness == 0.0 {
                base.incremental_effectiveness
            } else {
                self.incremental_effectiveness
            },
            damage_incremental_effectiveness: if self.damage_incremental_effectiveness == 0.0 {
                base.damage_incremental_effectiveness
            } else {
                self.damage_incremental_effectiveness
            },
        }
    }
}

impl<'a> StatRow<'a> {
    fn read(row: &Row<'a>) -> Self {
        Self {
            gem_level: row.num("GemLevel"),
            attack_crit_chance: row.num("AttackCritChance"),
            offhand_crit_chance: row.num("OffhandCritChance"),
            base_multiplier: row.num("BaseMultiplier"),
            actor_level: row.num("ActorLevel"),
            base_resolved_values: row.nums("BaseResolvedValues").into_iter().map(Some).collect(),
            float_stats: row.rows("FloatStats"),
            float_stats_values: row.nums("FloatStatsValues"),
            stat_interpolations: row.nums("StatInterpolations"),
            interpolation_bases: row.rows("InterpolationBases"),
            additional_stats: row.rows("AdditionalStats"),
            additional_stats_values: row.nums("AdditionalStatsValues").into_iter().map(Some).collect(),
            additional_boolean_stats: row.rows("AdditionalBooleanStats"),
            base_stats: None,
        }
    }

    /// Prefixes every list with the first set's row at the same level.
    fn merge_base(&mut self, base: &Row<'a>, base_set: &StatSetData<'a>) {
        let mut values = base.nums("BaseResolvedValues").into_iter().map(Some).collect::<Vec<_>>();
        values.append(&mut self.base_resolved_values);
        self.base_resolved_values = values;
        let base_float_stats = base.rows("FloatStats");
        let base_additional_stats = base.rows("AdditionalStats");
        self.float_stats = concat(&base_float_stats, std::mem::take(&mut self.float_stats));
        self.float_stats_values = concat(&base.nums("FloatStatsValues"), std::mem::take(&mut self.float_stats_values));
        self.stat_interpolations = concat(&base.nums("StatInterpolations"), std::mem::take(&mut self.stat_interpolations));
        self.interpolation_bases = concat(&base.rows("InterpolationBases"), std::mem::take(&mut self.interpolation_bases));
        self.additional_stats = concat(&base_additional_stats, std::mem::take(&mut self.additional_stats));
        let mut values = base.nums("AdditionalStatsValues").into_iter().map(Some).collect::<Vec<_>>();
        values.append(&mut self.additional_stats_values);
        self.additional_stats_values = values;
        let mut base_stats = concat(&base_set.implicit_stats, base_set.constant_stats.clone());
        base_stats.extend(base_float_stats);
        base_stats.extend(base_additional_stats);
        self.base_stats = Some(base_stats);
    }
}

impl StatOrder {
    /// Registers a stat of one level, padding the level with zeroes for stats
    /// of the first level that this level lacks.
    #[allow(clippy::too_many_arguments)]
    fn add_stat(
        &mut self,
        set: &mut SetState,
        level: &mut SetLevel,
        stat: &Row<'_>,
        id: &str,
        first_level: bool,
        order_index: &mut usize,
        label: &str,
    ) {
        if first_level || !self.seen.contains(id) {
            self.seen.insert(id.to_string());
            set.stats.push(id.to_string());
            if !first_level {
                eprintln!("{label}: stat missing from earlier levels: {id}");
                return;
            }
            self.order.push(id.to_string());
            if stat.bool("CannotGrantToMinion") && !set.cannot_grant_to_minion.iter().any(|s| s == id) {
                set.cannot_grant_to_minion.push(id.to_string());
            }
            return;
        }
        if self.order.get(*order_index - 1).is_some_and(|s| s == id) {
            return;
        }
        while *order_index < self.order.len() && self.order[*order_index - 1] != id {
            level.values.push(0.0);
            if level.stat_interpolation.len() < self.order.len() {
                insert_at(&mut level.stat_interpolation, *order_index, "0".into());
            }
            *order_index += 1;
        }
    }
}

/// Stat-row values that depend on the skill's first set, for sets after it.
fn apply_base_level<'a>(
    skill: &Skill<'a>,
    indx: usize,
    use_set_attack_multi: bool,
    base_row: Option<Row<'a>>,
    row: &mut StatRow<'a>,
    level: &mut SetLevel,
) -> Result<()> {
    let Some(base_row) = base_row else { return lua_error("attempt to index local 'baseStatRow' (a nil value)") };
    if row.attack_crit_chance != 0.0 {
        level.extra.insert("critChance", (base_row.num("AttackCritChance") + row.attack_crit_chance) / 100.0);
    }
    if row.offhand_crit_chance != 0.0 {
        level.extra.insert("critChance", (base_row.num("OffhandCritChance") + row.offhand_crit_chance) / 100.0);
    }
    if row.base_multiplier != 0.0 {
        if !use_set_attack_multi && skill.level_base_multipliers.get(indx).is_none() {
            return lua_error("attempt to index field '?' (a nil value)");
        }
        level.extra.insert("baseMultiplier", row.base_multiplier / 10000.0 + 1.0);
    }
    row.merge_base(&base_row, base_stat_set(skill)?);
    Ok(())
}

fn base_stat_set<'s, 'a>(skill: &'s Skill<'a>) -> Result<&'s StatSetData<'a>> {
    match &skill.base_stat_set {
        Some(base) => Ok(base),
        None => lua_error("attempt to index a nil value"),
    }
}

/// Drops remove-stats absent from the level's base stats, skipping the entry
/// after each removal as `pairs` does when `table.remove` shifts the array.
fn drop_absent_remove_stats(base_stats: &[Row<'_>], remove_stats: &mut Vec<String>, temp: &mut Vec<String>) {
    let mut i = 0;
    while i < remove_stats.len() {
        if !base_stats.iter().any(|s| s.str("Id") == remove_stats[i]) {
            temp.remove(i);
            remove_stats.remove(i);
        }
        i += 1;
    }
}

fn write_stats(set: &SetState, out: &mut String) -> Result<()> {
    if !set.constant_stats.is_empty() {
        out.push_str("\t\t\tconstantStats = {\n");
        for (id, value) in &set.constant_stats {
            let Some(value) = value else { return lua_error("bad argument #3 to 'write' (string expected, got nil)") };
            out.push_str(&format!("\t\t\t\t{{ \"{id}\", {} }},\n", num(*value)));
        }
        out.push_str("\t\t\t},\n");
    }
    out.push_str("\t\t\tstats = {\n");
    for id in &set.stats {
        out.push_str(&format!("\t\t\t\t\"{id}\",\n"));
    }
    out.push_str("\t\t\t},\n");
    if !set.cannot_grant_to_minion.is_empty() {
        out.push_str("\t\t\tnotMinionStat = {\n");
        for id in &set.cannot_grant_to_minion {
            out.push_str(&format!("\t\t\t\t\"{id}\",\n"));
        }
        out.push_str("\t\t\t},\n");
    }
    Ok(())
}

fn write_levels(levels: &[SetLevel], out: &mut String) {
    out.push_str("\t\t\tlevels = {\n");
    for level in levels {
        out.push_str(&format!("\t\t\t\t[{}] = {{ ", num(level.level)));
        for v in &level.values {
            out.push_str(&format!("{}, ", num(*v)));
        }
        for (k, v) in &level.extra {
            out.push_str(&format!("{k} = {}, ", num(*v)));
        }
        if !level.stat_interpolation.is_empty() {
            out.push_str("statInterpolation = { ");
            for v in ipairs(&level.stat_interpolation) {
                out.push_str(&format!("{v}, "));
            }
            out.push_str("}, ");
        }
        out.push_str(&format!("actorLevel = {}, ", num(level.actor_level)));
        out.push_str("},\n");
    }
    out.push_str("\t\t\t},\n");
}

/// `statDescriptionScope` of an active skill's stat set: the description file
/// path flattened to a name, with `statset_0` renumbered for the set.
fn stat_description_scope(path: &str, set_index: usize) -> String {
    let s = pat::replace(path, "^Data/StatDescriptions/", "");
    let s = pat::replace(&s, "specific_skill_stat_descriptions/", "");
    let s = pat::replace(&s, "statset_0", &format!("statset_{}", set_index - 1));
    let s = pat::replace(&s, "/$", "");
    let s = pat::replace(&s, "/", "_");
    pat::replace(&s, ".csd", "")
}

/// Removes the first occurrence of `id`, as the `pairs` + `table.remove` + `break` loops do.
fn take_first(list: &mut Vec<String>, id: &str) -> bool {
    let Some(k) = list.iter().position(|v| v == id) else { return false };
    list.remove(k);
    true
}

/// `table.insert(t, pos, value)` as LuaJIT implements it: shifts `pos..=#t` up by one.
fn insert_at(t: &mut LjTable<String>, pos: usize, value: String) {
    let mut i = t.len() + 1;
    while i > pos {
        let moved = t.get((i - 1) as f64).cloned();
        t.set(i as f64, moved);
        i -= 1;
    }
    t.set(pos as f64, Some(value));
}

fn interpolation_table(values: &[f64]) -> LjTable<String> {
    let mut t = LjTable::new();
    for v in values {
        t.push(num(*v));
    }
    t
}

fn ipairs<V>(t: &LjTable<V>) -> impl Iterator<Item = &V> {
    (1..).map_while(|i| t.get(i as f64))
}

fn set_at(list: &mut Vec<Option<f64>>, i: usize, value: f64) {
    if list.len() <= i {
        list.resize(i + 1, None);
    }
    list[i] = Some(value);
}

fn concat<T: Clone>(first: &[T], second: Vec<T>) -> Vec<T> {
    let mut out = first.to_vec();
    out.extend(second);
    out
}
