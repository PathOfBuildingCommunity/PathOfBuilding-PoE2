//! Socket group processing: resolving gem instances against `data.gems` and
//! `data.skills`, gem level defaults and validation, and display labels.

use std::borrow::Cow;

use pob_core::common::round;
use pob_data::{Gem, GrantedEffect};
use pob_lua_pattern::{replace, replace_with, try_match};

use super::{GemInstance, SkillsTab, SocketGroup};

const COLOR_NORMAL: &str = "^xC8C8C8";
const COLOR_STRENGTH: &str = "^xE05030";
const COLOR_DEXTERITY: &str = "^x70FF70";
const COLOR_INTELLIGENCE: &str = "^x7070FF";
const COLOR_UNRESOLVED: &str = "^8";

impl SkillsTab {
    /// `ProcessSocketGroup`: resolves each gem, fills in colour, level and
    /// requirements, and normalises the weapon sets the group applies to.
    pub fn process_socket_group(group: &mut SocketGroup) {
        for gem in &mut group.gem_list {
            process_gem(gem);
        }
        let locked_set = (group.source_item.is_some() || group.source.as_deref() == Some("Default Attack"))
            .then(|| group.slot.as_deref().and_then(slot_weapon_set))
            .flatten();
        match locked_set {
            Some(set) => {
                group.set1 = set != 2;
                group.set2 = set != 1;
            }
            None => {
                group.set1 = group.forced_both || group.set1;
                group.set2 = group.forced_both || group.set2;
            }
        }
        if !group.set1 && !group.set2 {
            group.set1 = true;
            group.set2 = true;
        }
    }

    /// `ProcessGemLevel`: the level a newly added gem defaults to.
    pub fn process_gem_level(&mut self, gem: Option<&Gem>, character_level: f64) -> f64 {
        let Some(gem) = gem else { return 1.0 };
        let natural_max = gem.natural_max_level;
        match self.default_gem_level.as_str() {
            "awakenedMaximum" => natural_max + 1.0,
            "corruptedMaximum" => {
                // No granted effect sets `plusVersionOf`, so every gem takes the corruption default.
                self.default_corruption_level = 1.0;
                self.default_corruption_state = true;
                natural_max
            }
            "normalMaximum" => {
                self.default_corruption_level = 0.0;
                self.default_corruption_state = false;
                natural_max
            }
            _ => {
                self.default_corruption_level = 0.0;
                self.default_corruption_state = false;
                let Some(effect) = pob_data::global().gem_effect(gem) else { return 1.0 };
                let mut max_level = natural_max;
                if !has_level(effect, max_level) {
                    max_level = effect.level_count() as f64;
                }
                let mut level = max_level;
                while level >= 1.0 {
                    if effect.levels.get(&(level as u32)).is_some_and(|l| l.level_requirement <= character_level) {
                        return level;
                    }
                    level -= 1.0;
                }
                1.0
            }
        }
    }
}

impl SocketGroup {
    /// The label shown for the group: its own label, else the names of its enabled
    /// active skills (computed by `CalcSetup` in MAIN mode in Lua).
    pub fn compute_display_label(&self) -> String {
        if let Some(label) = self.label.as_deref().filter(|l| has_non_space(l)) {
            return label.to_string();
        }
        let data = pob_data::global();
        let mut names: Vec<String> = Vec::new();
        for gem in &self.gem_list {
            let Some(effect) = gem.effect() else { continue };
            if effect.support || !gem.enabled {
                continue;
            }
            if effect.name.starts_with("Companion:") || effect.name.starts_with("Spectre:") {
                names.push(gem.name_spec.clone());
                continue;
            }
            let gem_name = gem.gem_data.as_deref().and_then(|id| data.gem(id)).map(|g| gem_name(g).into_owned());
            names.push(gem_name.unwrap_or_else(|| effect.name.clone()));
        }
        if names.is_empty() { "<No active skills>".to_string() } else { names.join(", ") }
    }

    pub fn update_display_label(&mut self) {
        self.display_label = Some(self.compute_display_label());
    }
}

fn process_gem(gem: &mut GemInstance) {
    let data = pob_data::global();
    gem.color = COLOR_UNRESOLVED.into();
    let prev_default_level =
        gem.gem_data.as_deref().and_then(|id| data.gem(id)).map(|g| g.natural_max_level).or(gem.new.then_some(20.0));
    gem.gem_data = None;
    gem.granted_effect = None;
    if let Some(gem_id) = gem.gem_id.clone() {
        gem.err_msg = None;
        if let Some(gem_data) = data.gem(&gem_id) {
            gem.gem_data = Some(gem_id);
            if !gem.name_spec.starts_with("Companion:") && !gem.name_spec.starts_with("Spectre:") {
                gem.name_spec = gem_name(gem_data).into_owned();
            }
            gem.skill_id = Some(gem_data.granted_effect_id.clone());
        }
    } else if let Some(skill_id) = gem.skill_id.clone() {
        gem.err_msg = None;
        match data.gem_for_skill.get(&skill_id).filter(|_| data.skill(&skill_id).is_some()) {
            Some(gem_id) => {
                gem.gem_data = Some(gem_id.clone());
                gem.name_spec = gem_name(&data.gems[gem_id]).into_owned();
            }
            None => gem.granted_effect = data.skill(&skill_id).map(|_| skill_id),
        }
    } else if has_non_space(&gem.name_spec) {
        match find_skill_gem(&gem.name_spec) {
            Ok(found) => {
                gem.err_msg = None;
                gem.gem_id = Some(found.id.clone());
                gem.skill_id = Some(found.granted_effect_id.clone());
                gem.name_spec = gem_name(found).into_owned();
                gem.gem_data = Some(found.id.clone());
            }
            Err(msg) => {
                gem.err_msg = Some(msg);
                gem.gem_id = None;
                gem.skill_id = None;
            }
        }
    } else {
        gem.err_msg = None;
        gem.skill_id = None;
    }
    if gem
        .gem_data
        .as_deref()
        .and_then(|id| data.gem(id))
        .and_then(|g| data.gem_effect(g))
        .is_some_and(|e| e.hide_from_side_bar)
    {
        gem.err_msg = Some(format!("{} cannot be used as an active skill", gem.name_spec));
        gem.gem_data = None;
    }
    let Some(effect) = gem.effect() else { return };
    gem.color = match effect.color {
        Some(1) => COLOR_STRENGTH,
        Some(2) => COLOR_DEXTERITY,
        Some(3) => COLOR_INTELLIGENCE,
        _ => COLOR_NORMAL,
    }
    .into();
    let gem_data = gem.gem_data.as_deref().and_then(|id| data.gem(id));
    if let (Some(prev), Some(g)) = (prev_default_level, gem_data)
        && g.natural_max_level != prev
    {
        gem.level = Some(g.natural_max_level);
        gem.natural_max_level = gem.level;
    } else if gem.new {
        gem.level = gem_data.map(|g| g.natural_max_level);
        gem.natural_max_level = gem.level;
        gem.new = false;
    }
    validate_gem_level(gem, effect, gem_data);
    let Some(g) = gem_data else { return };
    let req_level = gem.level.and_then(|l| effect.levels.get(&(l as u32))).map(|l| l.level_requirement).unwrap_or(0.0);
    gem.req_level = Some(req_level);
    gem.req_str = Some(gem_stat_requirement(req_level, g.req_str, effect.support));
    gem.req_dex = Some(gem_stat_requirement(req_level, g.req_dex, effect.support));
    gem.req_int = Some(gem_stat_requirement(req_level, g.req_int, effect.support));
}

/// `calcLib.validateGemLevel`: clamps the level into the skill's level range,
/// falling back to the natural maximum and then to the first defined level.
/// A missing level (which makes Lua's `m_max` raise) is treated as 1.
fn validate_gem_level(gem: &mut GemInstance, effect: &GrantedEffect, gem_data: Option<&Gem>) {
    let mut level = gem.level.unwrap_or(1.0);
    if !has_level(effect, level) {
        level = f64::max(1.0, level);
        let count = effect.level_count();
        if count > 0 {
            level = f64::min(count as f64, level);
        }
    }
    if !has_level(effect, level)
        && let Some(g) = gem_data
    {
        level = g.natural_max_level;
    }
    if !has_level(effect, level)
        && let Some(first) = effect.levels.keys().next()
    {
        level = f64::from(*first);
    }
    gem.level = Some(level);
}

fn has_level(effect: &GrantedEffect, level: f64) -> bool {
    level.fract() == 0.0 && level >= 1.0 && effect.levels.contains_key(&(level as u32))
}

/// `calcLib.getGemStatRequirement`.
pub fn gem_stat_requirement(level: f64, multi: f64, is_support: bool) -> f64 {
    if multi == 0.0 || is_support {
        return 0.0;
    }
    let req = round((5.0 + (level - 3.0) * 1.7) * (multi / 100.0).powf(0.9)) + 4.0;
    if req < 8.0 { 0.0 } else { req }
}

/// The weapon set a slot belongs to (`itemsTab.slots[name].weaponSet`): the weapon
/// slots and their six jewel sockets are set 1, their swap counterparts set 2.
pub fn slot_weapon_set(slot: &str) -> Option<u8> {
    let rest = slot.strip_prefix("Weapon 1").or_else(|| slot.strip_prefix("Weapon 2"))?;
    let (set, rest) = match rest.strip_prefix(" Swap") {
        Some(rest) => (2, rest),
        None => (1, rest),
    };
    let is_jewel_socket =
        rest.strip_prefix(" Jewel Socket ").is_some_and(|n| matches!(n, "1" | "2" | "3" | "4" | "5" | "6"));
    (rest.is_empty() || is_jewel_socket).then_some(set)
}

/// `SkillsTab:FindSkillGem`: matches a gem name with increasingly loose
/// abbreviation patterns. Gems are scanned in id order, which decides which two
/// names an ambiguity message mentions.
pub fn find_skill_gem(name_spec: &str) -> Result<&'static Gem, String> {
    let class = |c: &pob_lua_pattern::Captures<'_>| {
        let a = c.str(0);
        Some(format!("[{}{}]", a.to_ascii_uppercase(), a.to_ascii_lowercase()))
    };
    let no_space = replace(name_spec, " ", "");
    let patterns = [
        format!("^ {}$", replace_with(name_spec, "%a", class)),
        format!("^{}$", replace(name_spec, "%a", " %0%%l+")),
        format!("^ {}%l+$", replace(&no_space, "%l", "%%l*%0")),
        format!("^{}", replace(&no_space, "%a", ".*%0")),
        format!(
            "^{}",
            replace_with(&no_space, "%a", |c| Some(format!(
                ".*[{}{}]",
                c.str(0).to_ascii_uppercase(),
                c.str(0).to_ascii_lowercase()
            )))
        ),
    ];
    let data = pob_data::global();
    for pattern in &patterns {
        let mut found: Option<&Gem> = None;
        for gem in data.gems.values().filter(|gem| !gem.unique_triggered) {
            let subject = format!(" {}", gem_name(gem));
            // A malformed pattern raises in Lua; treat it as no match.
            if !matches!(try_match(subject.as_bytes(), pattern.as_bytes(), 1), Ok(Some(_))) {
                continue;
            }
            if let Some(prev) = found {
                return Err(format!(
                    "Ambiguous gem name '{name_spec}': matches '{}', '{}'",
                    gem_name(prev),
                    gem_name(gem)
                ));
            }
            found = Some(gem);
        }
        if let Some(gem) = found {
            return Ok(gem);
        }
    }
    Err(format!("Unrecognised gem name '{name_spec}'"))
}

/// `gemData.name` as the Lua sees it: loading the generated uniques renames the
/// spectre and companion gems in place (`Data/Uniques/Special/Generated.lua`).
pub fn gem_name(gem: &Gem) -> Cow<'_, str> {
    const EXCLUDED: [&str; 2] = ["Detonate Minion", "Rhoa Mount"];
    let renamed = !gem.tags.contains("support")
        && !EXCLUDED.contains(&gem.name.as_str())
        && pob_data::global().gem_effect(gem).is_some_and(|e| !e.hidden && !e.from_item && !e.from_tree);
    if !renamed || !gem.name.contains("{0}") {
        return Cow::Borrowed(&gem.name);
    }
    Cow::Owned(gem.name.replace("Spectre: {0}", "Summon Spectre").replace("Companion: {0}", "Tamed Companion"))
}

fn has_non_space(s: &str) -> bool {
    s.bytes().any(|b| !b.is_ascii_whitespace() && b != 0x0b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weapon_slots() {
        assert_eq!(slot_weapon_set("Weapon 1"), Some(1));
        assert_eq!(slot_weapon_set("Weapon 2 Swap"), Some(2));
        assert_eq!(slot_weapon_set("Weapon 1 Jewel Socket 6"), Some(1));
        assert_eq!(slot_weapon_set("Weapon 2 Swap Jewel Socket 1"), Some(2));
        assert_eq!(slot_weapon_set("Weapon 1 Jewel Socket 7"), None);
        assert_eq!(slot_weapon_set("Helmet"), None);
    }

    #[test]
    fn sourced_groups_follow_their_weapon_slot() {
        let group = |slot: &str, source: Option<&str>, set1, set2| SocketGroup {
            slot: Some(slot.into()),
            source: source.map(str::to_string),
            set1,
            set2,
            ..Default::default()
        };
        let mut g = group("Weapon 1 Swap", Some("Default Attack"), true, false);
        SkillsTab::process_socket_group(&mut g);
        assert_eq!((g.set1, g.set2), (false, true));

        let mut g = group("Weapon 1 Swap", None, true, false);
        SkillsTab::process_socket_group(&mut g);
        assert_eq!((g.set1, g.set2), (true, false));

        let mut g = group("Helmet", Some("Default Attack"), false, false);
        SkillsTab::process_socket_group(&mut g);
        assert_eq!((g.set1, g.set2), (true, true));
    }

    #[test]
    fn stat_requirements() {
        assert_eq!(gem_stat_requirement(20.0, 100.0, false), 38.0);
        assert_eq!(gem_stat_requirement(1.0, 100.0, false), 0.0);
        assert_eq!(gem_stat_requirement(20.0, 0.0, false), 0.0);
        assert_eq!(gem_stat_requirement(20.0, 100.0, true), 0.0);
    }
}
