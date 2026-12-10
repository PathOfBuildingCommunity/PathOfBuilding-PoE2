//! Monster experience levels (`Modules/Data.lua` `effectiveMonsterLevel`,
//! `data.monsterExperienceLevelMap`) and the per-monster-level experience multipliers the
//! character level box's tooltip lists (`Build.lua` `controls.characterLevel.tooltipFunc`).

use pob_core::Value;

use crate::GameData;

/// One line of the "Experience multiplier" tooltip.
#[derive(Clone, Debug, PartialEq)]
pub struct ExperienceMultiplier {
    pub monster_level: u32,
    /// The map tier of monster levels 68 and above.
    pub tier: Option<u32>,
    /// 1.0 is full experience.
    pub multiplier: f64,
}

impl ExperienceMultiplier {
    /// The tooltip line: `"<level>[ (Tier <n>)]: <percent>%"`.
    pub fn line(&self) -> String {
        let tier = self.tier.map(|t| format!(" (Tier {t})")).unwrap_or_default();
        format!("{}{tier}: {:.1}%", self.monster_level, self.multiplier * 100.0)
    }
}

impl GameData {
    /// `effectiveMonsterLevel(areaLevel)`: above the penalty-free area level, monsters
    /// count as a lower level for the experience penalty.
    pub fn effective_monster_level(&self, area_level: f64) -> f64 {
        let free = self.misc_num("maxExperiencePenaltyFreeAreaLevel");
        if area_level <= free {
            return area_level;
        }
        area_level - triangular(area_level - free) * self.misc_num("experiencePenaltyMultiplier")
    }

    /// `data.monsterExperienceLevelMap`: the effective monster level of area levels
    /// 1 to `MaxEnemyLevel + 2`, index 0 being area level 1.
    pub fn monster_experience_level_map(&self) -> Vec<f64> {
        if let Some(map) = self.constant("monsterExperienceLevelMap").as_table() {
            return map.seq.iter().filter_map(Value::as_num).collect();
        }
        let max = self.misc_num("MaxEnemyLevel") as u32 + 2;
        (1..=max).map(|level| self.effective_monster_level(level as f64)).collect()
    }

    /// The experience multiplier against each monster level for a character of
    /// `player_level`, leaving out multipliers of 1% or less (the tooltip's lines).
    pub fn experience_multipliers(&self, player_level: f64) -> Vec<ExperienceMultiplier> {
        let safe_zone = 3.0 + (player_level / 16.0).floor();
        let mut out = Vec::new();
        for (index, exp_level) in self.monster_experience_level_map().into_iter().enumerate() {
            let monster_level = index as u32 + 1;
            let multiplier = experience_multiplier(player_level, exp_level, safe_zone);
            if multiplier <= 0.01 {
                continue;
            }
            let tier = (monster_level >= 68).then(|| monster_level - 67);
            out.push(ExperienceMultiplier { monster_level, tier, multiplier });
        }
        out
    }
}

fn experience_multiplier(player_level: f64, exp_level: f64, safe_zone: f64) -> f64 {
    let diff = (player_level - exp_level).abs() - safe_zone;
    let mut mult = if diff <= 0.0 { 1.0 } else { ((player_level + 5.0) / (player_level + 5.0 + diff.powf(2.5))).powf(1.5) };
    if player_level >= 95.0 {
        let penalty = [0.935, 0.885, 0.813, 0.7175, 0.6].get((player_level - 95.0) as usize).copied().unwrap_or(0.0);
        mult *= (1.0 / (1.0 + 0.1 * (player_level - 94.0))) * penalty;
    }
    mult
}

/// `triangular(n)`: the n-th triangular number.
fn triangular(n: f64) -> f64 {
    n * (n + 1.0) / 2.0
}
