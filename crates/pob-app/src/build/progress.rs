//! `buildMode:EstimatePlayerProgress`: the point counter in the top bar, the estimated level
//! (used in auto level mode) and the point warnings.

use pob_core::Value;
use pob_core::lua_format::lua_format;
use pob_tree::spec::AllocCounts;

use crate::format::ColorCode;

#[cfg(test)]
mod spec_tests;

#[derive(Clone, Copy, Debug)]
struct Act {
    level: f64,
    quest_points: f64,
}

/// The act thresholds derived from `data.questRewards`.
#[derive(Clone, Debug)]
pub struct Acts {
    acts: Vec<Act>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Progress {
    pub level: f64,
    pub point_display: String,
    pub tooltip: String,
    pub warnings: Vec<String>,
}

impl Acts {
    pub fn load() -> Self {
        let path = pob_data::GameData::default_dir().join("quest_rewards.json");
        let quests: Vec<serde_json::Value> = std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        Self::from_quests(&quests)
    }

    fn from_quests(quests: &[serde_json::Value]) -> Self {
        let mut acts = vec![Act { level: 1.0, quest_points: 0.0 }];
        for quest in quests {
            let Some(points) = quest.get("questPoints").and_then(serde_json::Value::as_f64) else { continue };
            let cruel = quest.get("Type").and_then(serde_json::Value::as_str) == Some("Cruel");
            let index = quest.get("Act").and_then(serde_json::Value::as_f64).unwrap_or(0.0) as usize + if cruel { 3 } else { 0 };
            let area_level = quest.get("AreaLevel").and_then(serde_json::Value::as_f64).unwrap_or(1.0);
            match acts.get_mut(index) {
                Some(act) => {
                    act.quest_points += points;
                    act.level = act.level.max(area_level);
                }
                None => {
                    let previous = acts.last().map_or(0.0, |a| a.quest_points);
                    acts.push(Act { level: area_level, quest_points: points + previous });
                }
            }
        }
        Self { acts }
    }

    /// `self.maxWeaponSets`.
    pub fn max_weapon_sets(&self) -> f64 {
        self.acts.last().map_or(0.0, |a| a.quest_points)
    }

    pub fn estimate(&self, counts: &AllocCounts, extra: f64, extra_weapon_sets: f64) -> Progress {
        let used = counts.used as f64;
        let (ws1, ws2) = (counts.weapon_set1 as f64, counts.weapon_set2 as f64);
        let max_weapon_sets = self.max_weapon_sets();
        let used_max = 99.0 + max_weapon_sets + extra;
        let asc_max = 8.0;
        let mut act = 0;
        let mut level;
        loop {
            act += 1;
            let a = self.acts[act - 1];
            level = (used + 1.0 - a.quest_points - extra - ws1.min(ws2)).max(a.level).min(100.0);
            if act == self.acts.len() || level <= self.acts[act].level {
                break;
            }
        }
        let lab = match level {
            l if l < 33.0 => "",
            l if l < 55.0 => "\nLabyrinth: Normal Lab",
            l if l < 68.0 => "\nLabyrinth: Cruel Lab",
            l if l < 75.0 => "\nLabyrinth: Merciless Lab",
            l if l < 90.0 => "\nLabyrinth: Uber Lab",
            _ => "",
        };
        let normal = used - ws1.min(ws2);
        let weapon_cap = max_weapon_sets + extra_weapon_sets;
        let mut warnings = Vec::new();
        if normal > used_max {
            warnings.push("You have too many passive points allocated".to_string());
        }
        if counts.ascendancy as f64 > asc_max {
            warnings.push("You have too many ascendancy points allocated".to_string());
        }
        if counts.secondary_ascendancy as f64 > 8.0 {
            warnings.push("You have too many secondary ascendancy points allocated".to_string());
        }
        let mut weapon_warning = false;
        for (set, count) in [(1, ws1), (2, ws2)] {
            if count > weapon_cap {
                weapon_warning = true;
                warnings.push(format!("You have allocated {} too many weapon set {set} passives", (weapon_cap - count).abs()));
            }
        }
        if !weapon_warning && ws1 != ws2 {
            warnings.push(format!("You have {} Weapon set {} passives available", (ws2 - ws1).abs(), if ws1 < ws2 { 1 } else { 2 }));
        }
        let act_label = if act == self.acts.len() { "Endgame".to_string() } else { format!("Act {act}") };
        let n = |v: f64| Value::Num(v);
        let s = |v: &str| Value::Str(v.to_string());
        let point_display = lua_format(
            "%s%3d / %3d %s%2d / %2d %s%2d / %2d   %s%d / %d",
            &[
                s(if normal > used_max { ColorCode::Negative.escape() } else { "^7" }),
                n(normal),
                n(used_max),
                s(ColorCode::Negative.escape()),
                n(ws1),
                n(weapon_cap),
                s(ColorCode::Positive.escape()),
                n(ws2),
                n(weapon_cap),
                s(if counts.ascendancy as f64 > asc_max { ColorCode::Negative.escape() } else { "^7" }),
                n(counts.ascendancy as f64),
                n(asc_max),
            ],
        )
        .unwrap_or_default();
        let tooltip = lua_format(
            "Required Level: %d\nEstimated Progress:\nAct: %s\nExtra Skillpoints: %d%s",
            &[n(level), Value::Str(act_label), n(extra), s(lab)],
        )
        .unwrap_or_default();
        Progress { level, point_display, tooltip, warnings }
    }
}
