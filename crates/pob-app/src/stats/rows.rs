//! `buildMode:RefreshStatList` / `AddDisplayStatList`: the side bar rows and warnings.

use std::collections::{BTreeMap, BTreeSet};

use pob_core::lua_format::lua_format;
use pob_core::{Table, Value};
use pob_lua_pattern::gmatch;

use super::breakdown::{BreakdownKeys, LineBreakdown, StatActor, stat_breakdown_key};
use super::format::format_stat;
use super::table::{DISPLAY_STATS, DisplayStat, MINION_DISPLAY_STATS};
use crate::format::{ColorCode, NumberFormat};

type WarningText = fn(&str) -> String;

/// One side bar line. A row without `left` is vertical space.
#[derive(Clone, Debug, PartialEq)]
pub struct StatRow {
    pub height: f32,
    pub left: Option<String>,
    pub right: Option<String>,
    /// Centred info lines (skill parts, sources, info messages).
    pub centered: bool,
    /// Stat lines: the breakdown hovering and clicking the line shows.
    pub breakdown: Option<LineBreakdown>,
}

impl StatRow {
    fn space(height: f32) -> Self {
        Self { height, left: None, right: None, centered: false, breakdown: None }
    }
    fn label(height: f32, text: String) -> Self {
        Self { height, left: Some(text), right: None, centered: false, breakdown: None }
    }
    fn pair(left: String, right: String) -> Self {
        Self { height: 16.0, left: Some(left), right: Some(right), centered: false, breakdown: None }
    }
    fn centered(height: f32, text: String) -> Self {
        Self { height, left: Some(text), right: None, centered: true, breakdown: None }
    }
}

/// What the side bar needs from one actor after a calculation.
#[derive(Clone, Debug, Default)]
pub struct ActorStats {
    /// `actor.output`, nested outputs included as tables.
    pub output: Table,
    /// The main skill's `activeEffect.statSet.skillFlags`.
    pub skill_flags: BTreeSet<String>,
    pub info_message: Option<String>,
    pub info_message2: Option<String>,
    pub disable_reason: Option<String>,
    /// `actor.breakdown`, when the calculation made one.
    pub breakdowns: Option<BreakdownKeys>,
}

#[derive(Clone, Debug, Default)]
pub struct SidebarStats {
    pub player: ActorStats,
    pub minion: Option<ActorStats>,
    /// `env.itemWarnings`.
    pub item_warnings: BTreeMap<String, Vec<String>>,
}

/// The rows and warning lines for the side bar.
pub fn stat_rows(stats: &SidebarStats, fmt: &NumberFormat) -> (Vec<StatRow>, Vec<String>) {
    let mut list = StatList { rows: Vec::new(), warnings: Vec::new(), fmt };
    list.info_messages(&stats.player);
    if let Some(minion) = &stats.minion {
        list.rows.push(StatRow::label(18.0, "^7Minion:".into()));
        list.info_messages(minion);
        list.add_display_stats(MINION_DISPLAY_STATS, minion, StatActor::Minion);
        list.rows.push(StatRow::space(10.0));
        list.rows.push(StatRow::label(18.0, "^7Player:".into()));
    }
    if stats.player.skill_flags.contains("disable") {
        list.rows.push(StatRow::label(16.0, "^7Skill disabled:".into()));
        list.rows.push(StatRow::centered(14.0, stats.player.disable_reason.clone().unwrap_or_default()));
    }
    list.add_display_stats(DISPLAY_STATS, &stats.player, StatActor::Player);
    list.item_warnings(&stats.item_warnings);
    (list.rows, list.warnings)
}

struct StatList<'a> {
    rows: Vec<StatRow>,
    warnings: Vec<String>,
    fmt: &'a NumberFormat,
}

impl StatList<'_> {
    fn info_messages(&mut self, actor: &ActorStats) {
        let Some(message) = &actor.info_message else { return };
        let custom = ColorCode::Custom.escape();
        if message.len() > 40 {
            for caps in gmatch(message, "([^:]+)") {
                self.rows.push(StatRow::centered(14.0, format!("{custom}{}", caps.str(0))));
            }
        } else {
            self.rows.push(StatRow::centered(14.0, format!("{custom}{message}")));
        }
        if let Some(message2) = &actor.info_message2 {
            self.rows.push(StatRow::centered(14.0, format!("^8{message2}")));
        }
    }

    fn add_display_stats(&mut self, list: &[DisplayStat], actor: &ActorStats, actor_kind: StatActor) {
        let output = &actor.output;
        for stat in list {
            if stat.flag.is_some_and(|f| !actor.skill_flags.contains(f)) {
                continue;
            }
            let label_color = stat.color.map_or("^7", ColorCode::escape);
            if let Some(name) = stat.stat {
                let line = LineBreakdown {
                    key: stat_breakdown_key(stat, name, actor.breakdowns.as_ref()),
                    mod_names: stat.mod_names,
                    ignored_sections: stat.ignored_sections,
                    actor: actor_kind,
                    colour: label_color,
                };
                self.add_stat(stat, name, line, output);
                continue;
            }
            if let (Some(label), Some(cond)) = (stat.label, stat.cond) {
                if cond(f64::NAN, output) {
                    let value = output.get(stat.label_stat.unwrap_or_default()).map(Value::to_lua_string).unwrap_or_default();
                    let note = stat.val.unwrap_or_default();
                    self.rows.push(StatRow::pair(format!("{label_color}{label}:"), format!("^7{value}%^x808080 ({note})")));
                }
                continue;
            }
            if self.rows.last().is_none_or(|r| r.left.is_some()) {
                self.rows.push(StatRow::space(6.0));
            }
        }
        self.cost_warnings(output);
    }

    fn add_stat(&mut self, stat: &DisplayStat, name: &str, line: LineBreakdown, output: &Table) {
        let mut value = output.get(name).cloned().unwrap_or_default();
        if let Some(child) = stat.child_stat
            && value.truthy()
        {
            value = value.get(child).clone();
        }
        if !value.truthy() {
            return;
        }
        let v = value.as_num().unwrap_or(f64::NAN);
        let cond_met = stat.cond.map(|c| c(v, output));
        let shown = cond_met.unwrap_or(value.as_num() != Some(0.0));
        if shown {
            let over_cap = stat.over_cap_stat.and_then(|k| output.get(k)).and_then(Value::as_num);
            if name == "SkillDPS" {
                self.skill_dps_rows(&value, over_cap);
            } else if !stat.hide_stat {
                let warned = output.get(&format!("{name}Warning")).is_some_and(Value::truthy)
                    || (stat.warn_color && stat.warn.is_some_and(|w| w(v, output).is_some()));
                let color = warned.then(|| ColorCode::Negative.escape());
                let label = format!("{}{}:", line.colour, stat.label.unwrap_or_default());
                let mut row = StatRow::pair(label, format_stat(stat, v, over_cap, color, self.fmt));
                row.breakdown = Some(line);
                self.rows.push(row);
            }
        }
        if let Some(warn) = stat.warn
            && cond_met.unwrap_or(true)
            && let Some(line) = warn(v, output)
        {
            self.insert_warning(line);
        }
    }

    fn skill_dps_rows(&mut self, value: &Value, over_cap: Option<f64>) {
        let Some(table) = value.as_table() else { return };
        let label_color = ColorCode::Custom.escape();
        let mut skills: Vec<&Value> = table.seq.iter().collect();
        let total = |s: &Value| s.get("dps").num_or(0.0) * s.get("count").num_or(0.0);
        skills.sort_by(|a, b| total(b).partial_cmp(&total(a)).unwrap_or(std::cmp::Ordering::Equal));
        let format = DisplayStat { fmt: "1.f", ..DisplayStat::SEPARATOR };
        for skill in skills {
            let name = skill.get("name").to_lua_string();
            let trigger = skill.get("trigger").as_str().filter(|t| !t.is_empty());
            let trigger_str = trigger.map(|t| format!("{} ({t}){label_color}", ColorCode::Warning.escape())).unwrap_or_default();
            let count = skill.get("count").as_num().unwrap_or(1.0);
            let left = if count == 1.0 {
                format!("{label_color}{name}{trigger_str}:")
            } else {
                let count_str = lua_format("%g", &[Value::Num(count)]).unwrap_or_default();
                format!("{label_color}{count_str}x {name}{trigger_str}:")
            };
            let dps = skill.get("dps").num_or(0.0) * count;
            self.rows.push(StatRow::pair(left, format_stat(&format, dps, over_cap, None, self.fmt)));
            if let Some(part) = skill.get("skillPart").as_str() {
                self.rows.push(StatRow::centered(14.0, format!("^8{part}")));
            }
            if let Some(source) = skill.get("source").as_str() {
                self.rows.push(StatRow::centered(14.0, format!("{}from {source}", ColorCode::Warning.escape())));
            }
        }
    }

    fn cost_warnings(&mut self, output: &Table) {
        let es_protects_mana = output.get("EnergyShieldProtectsMana").is_some_and(Value::truthy);
        let pools = [
            ("Energy Shield", "ESCostWarningList"),
            ("Life", "LifeCostWarningList"),
            ("Mana", "ManaCostWarningList"),
            ("Rage", "RageCostWarningList"),
            ("Runic Ward", "WardCostWarningList"),
        ];
        for (pool, key) in pools {
            let Some(skills) = list_strings(output, key) else { continue };
            let pool = if es_protects_mana && pool == "Mana" { "Energy Shield and Mana" } else { pool };
            self.insert_warning(format!("You do not have enough {pool} to use: {}", skills.join(", ")));
        }
        for (pool, key) in [("Unreserved Mana", "ManaPercentCostPercentCostWarningList"), ("Unreserved life", "LifePercentCostPercentCostWarningList")] {
            let Some(skills) = list_strings(output, key) else { continue };
            self.insert_warning(format!("You do not have enough {pool}% to use: {}", skills.join(", ")));
        }
        if output.get("EternalLifeWarning").is_some_and(Value::truthy) {
            self.insert_warning(
                "You cannot pay Life costs of skills while You have Energy Shield and have Eternal Life allocated".to_string(),
            );
        }
    }

    /// `InsertItemWarnings` for the warnings the calculation records as plain strings.
    fn item_warnings(&mut self, warnings: &BTreeMap<String, Vec<String>>) {
        let kinds: [(&str, WarningText); 5] = [
            ("jewelLimitWarning", |w| format!("You are exceeding jewel limit with the jewel {w}")),
            ("augmentLimitWarning", |w| format!("You are exceeding augment limit with: {w}")),
            ("socketLimitWarning", |w| format!("You have too many gems in your {w} socket group")),
            ("lineageSupportGemLimitWarning", str::to_string),
            ("gemGroupCountWarning", str::to_string),
        ];
        for (key, line) in kinds {
            for warning in warnings.get(key).into_iter().flatten() {
                self.insert_warning(line(warning));
            }
        }
    }

    fn insert_warning(&mut self, line: String) {
        if !self.warnings.contains(&line) {
            self.warnings.push(line);
        }
    }
}

/// `output[key]` as a list of strings, when present.
fn list_strings(output: &Table, key: &str) -> Option<Vec<String>> {
    let table = output.get(key)?.as_table()?;
    Some(table.seq.iter().map(Value::to_lua_string).collect())
}
