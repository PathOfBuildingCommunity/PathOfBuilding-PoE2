//! `Scripts/legionPassives.lua`.

use std::collections::HashMap;

use anyhow::Result;
use pob_lua_pattern as pat;

use super::utils::{SKey, STable, SVal, lua_sort, math_random, save_table_to_file, str_array};
use crate::context::Ctx;
use crate::dat::{Row, Value};
use crate::statdesc::{StatRange, StatSet};

/// Legion nodes don't belong to a tree group, so they all share this arbitrary one.
const LEGION_PASSIVE_GROUP: f64 = 1e9;

/// Known errors in the dat files: (row id, field to match, expected value, corrected id).
const DAT_ERRORS: [(&str, &str, &str, &str); 6] = [
    ("templar_notable_minimum_frenzy_charge", "Name", "Powerful Faith", "templar_notable_minimum_power_charge"),
    ("templar_notable_minimum_power_charge", "Name", "Frenzied Faith", "templar_notable_minimum_frenzy_charge"),
    ("karui_notable_add_physical_taken_as_fire", "Id", "karui_notable_add_physical_taken_as_fire", "karui_notable_add_rage_on_melee_hit"),
    ("karui_notable_add_faster_burn", "Id", "karui_notable_add_faster_burn", "karui_notable_add_faster_ignite"),
    ("maraketh_notable_add_ailment_avoid", "Id", "maraketh_notable_add_ailment_avoid", "maraketh_notable_add_stun_avoid"),
    ("maraketh_notable_add_flask_effect", "Id", "maraketh_notable_add_flask_effect", "maraketh_notable_add_alchemists_genius"),
];

/// Immortal Ambition's wording isn't in the stat descriptions.
const IMMORTAL_AMBITION_SD: [&str; 5] = [
    "Energy Shield starts at zero",
    "Cannot Recharge or Regenerate Energy Shield",
    "Lose 5% of Energy Shield per second",
    "Life Leech effects are not removed when Unreserved Life is Filled",
    "Life Leech effects Recover Energy Shield instead while on Full Life",
];

pub fn run(ctx: &Ctx) -> Result<()> {
    ctx.load_stat_file("passive_skill_stat_descriptions.csd");

    let mut ks_count = -1.0;
    let mut nodes = Vec::new();
    for row in ctx.dat("AlternatePassiveSkills").rows() {
        let passive_type = row.nums("PassiveType");
        let ks = passive_type.contains(&4.0);
        if ks {
            ks_count += 1.0;
        }
        let id = fixed_id(&row);
        let mut node = STable::default();
        node.set("id", id.as_str().into());
        node.set("icon", row.str("DDSIcon").into());
        node.set("ks", ks.into());
        node.set("not", passive_type.contains(&3.0).into());
        node.set("dn", row.str("Name").into());
        node.set("m", false.into());
        node.set("isJewelSocket", false.into());
        node.set("isMultipleChoice", false.into());
        node.set("isMultipleChoiceOption", false.into());
        node.set("passivePointsGranted", 0.0.into());
        node.set("spc", STable::default().into());
        let mut parsed = parse_stats(ctx, &row);
        if id == "vaal_keystone_2_v2" {
            parsed.sd = IMMORTAL_AMBITION_SD.iter().map(|s| s.to_string()).collect();
        }
        parsed.store(&mut node);
        node.set("g", LEGION_PASSIVE_GROUP.into());
        node.set("o", SVal::Num(if ks { 4.0 } else { 3.0 }));
        let oidx = if ks { ks_count * 3.0 } else { (math_random(ctx) * 1e5).floor() };
        node.set("oidx", oidx.into());
        node.set("sa", 0.0.into());
        node.set("da", 0.0.into());
        node.set("ia", 0.0.into());
        node.set("out", STable::default().into());
        node.set("in", STable::default().into());
        nodes.push(SVal::Table(node));
    }

    let mut group = STable::default();
    group.set("x", (-6500.0).into());
    group.set("y", (-6500.0).into());
    group.set("oo", STable::default().into());
    group.set("n", SVal::Table(STable { array: (1..=nodes.len()).map(|i| SVal::Num(i as f64)).collect(), map: Vec::new() }));
    let mut groups = STable::default();
    groups.set_num(LEGION_PASSIVE_GROUP, group.into());

    let mut additions = Vec::new();
    for row in ctx.dat("AlternatePassiveAdditions").rows() {
        let id = fixed_id(&row);
        let mut addition = STable::default();
        addition.set("id", id.as_str().into());
        addition.set("dn", addition_name(&id).into());
        parse_stats(ctx, &row).store(&mut addition);
        additions.push(SVal::Table(addition));
    }

    let mut data = STable::default();
    data.set("nodes", STable { array: nodes, map: Vec::new() }.into());
    data.set("groups", groups.into());
    data.set("additions", STable { array: additions, map: Vec::new() }.into());
    save_table_to_file(ctx, "Data/TimelessJewelData/LegionPassives.lua", &SVal::Table(data), None)?;

    eprintln!("Legion passives exported.");
    Ok(())
}

/// The row's `Id` after `fixDatErrors`.
fn fixed_id(row: &Row) -> String {
    let id = row.str("Id");
    let Some(&(_, field, expected, fixed)) = DAT_ERRORS.iter().find(|e| e.0 == id) else { return id };
    let actual = if row.has_col(field) { row.get(field) } else { Value::Nil };
    match actual.as_str() == Some(expected) {
        true => fixed.to_string(),
        false => id,
    }
}

/// Additions have no name, so one is built from the id minus its first two words.
fn addition_name(id: &str) -> String {
    let spaced = id.replace('_', " ");
    let trimmed = pat::replace(&pat::replace(&spaced, "^%w* ", ""), "^%w* ", "");
    pat::replace_with(&trimmed, "(%l)(%w*)", |c| Some(format!("{}{}", c.str(0).to_uppercase(), c.str(1))))
}

struct StatEntry {
    id: String,
    range: StatRange,
    index: f64,
    order: f64,
}

struct ParsedStats {
    sd: Vec<String>,
    /// Keyed by stat id, later duplicates replacing earlier ones.
    stats: Vec<StatEntry>,
    sorted: Vec<String>,
}

impl ParsedStats {
    fn store(self, target: &mut STable) {
        target.set("sd", str_array(self.sd));
        let mut stats = STable::default();
        for e in self.stats {
            let mut t = STable::default();
            if !e.range.fmt.is_empty() {
                t.set("fmt", e.range.fmt.into());
            }
            t.set("index", e.index.into());
            t.set("max", e.range.max.into());
            t.set("min", e.range.min.into());
            t.set("statOrder", e.order.into());
            stats.map.push((SKey::Str(e.id), t.into()));
        }
        target.set("stats", stats.into());
        target.set("sortedStats", str_array(self.sorted));
    }
}

/// `parseStats`: describes each stat alone, then orders lines and stats by description order.
fn parse_stats(ctx: &Ctx, row: &Row) -> ParsedStats {
    let describer = ctx.stats.borrow();
    let mut sd = Vec::new();
    let mut desc_orders: HashMap<String, f64> = HashMap::new();
    let mut stats: Vec<StatEntry> = Vec::new();
    for (i, stat) in row.rows("StatsKeys").iter().enumerate() {
        let idx = i + 1;
        let id = stat.str("Id");
        let range = row.nums(&format!("Stat{idx}"));
        let mut set = StatSet::new();
        // An empty format marks a stat the describer never touched, which keeps no `fmt` key.
        set.insert(id.clone(), StatRange { min: range[0], max: range[1], fmt: String::new() });
        let described = describer.describe_stats(&mut set);
        let entry = StatEntry {
            range: set.remove(&id).expect("described stat"),
            index: idx as f64,
            order: described.orders.first().copied().unwrap_or(99999.0),
            id,
        };
        match stats.iter_mut().find(|e| e.id == entry.id) {
            Some(slot) => *slot = entry,
            None => stats.push(entry),
        }
        for (line, order) in described.lines.into_iter().zip(described.orders) {
            desc_orders.insert(line.clone(), order);
            sd.push(line);
        }
    }
    lua_sort(&mut sd, &mut |a: &String, b: &String| desc_orders[a] < desc_orders[b]);

    let mut sorted: Vec<String> = stats.iter().map(|e| e.id.clone()).collect();
    sorted.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    let order_of: HashMap<&str, f64> = stats.iter().map(|e| (e.id.as_str(), e.order)).collect();
    lua_sort(&mut sorted, &mut |a: &String, b: &String| order_of[a.as_str()] < order_of[b.as_str()]);
    ParsedStats { sd, stats, sorted }
}
