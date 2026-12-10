//! `ImportTab:ImportQuestRewardConfig`: the character's quest reward stats matched back to
//! the quest reward options of the configuration.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use pob_build::config::{ConfigTab, ConfigValue};
use pob_lua_pattern::{matches, replace};
use serde_json::Value as Json;

use super::json::{JsonExt, escape_ggg_string, lua_number};

/// Stats three or more quests share can't be split greedily (two +30 Spirit quests make
/// 40 and 70 ambiguous), so their totals resolve to fixed sets of quests (`Info`).
const DISAMBIGUATION: [(&str, &[(f64, &[&str])]); 1] = [(
    "+# to spirit",
    &[
        (30.0, &["King In The Mists"]),
        (40.0, &["Lythara"]),
        (60.0, &["King In The Mists", "Ignagduk"]),
        (70.0, &["King In The Mists", "Lythara"]),
        (100.0, &["King In The Mists", "Ignagduk", "Lythara"]),
    ],
)];

const BOSS_FACES_KEY: &str = "# broken boss faces";

/// Sets the quest reward inputs (and the broken boss faces placeholder) from the stats.
/// Returns whether anything changed.
pub fn import_quest_rewards(config: &mut ConfigTab, quest_stats: &[String]) -> bool {
    let mut updated = false;
    let mut totals: HashMap<String, f64> = HashMap::new();
    for stat in quest_stats {
        let (key, value) = stat_key(stat);
        if key != BOSS_FACES_KEY {
            *totals.entry(key).or_default() += value;
            continue;
        }
        if config.placeholder("configBossFaceBroken") != Some(&ConfigValue::Num(value)) {
            config.set_placeholder("configBossFaceBroken", Some(value));
            updated = true;
        }
    }
    let resolved = resolve_ambiguous(&mut totals);
    for quest in quest_rewards() {
        if quest.get("useConfig") != Some(&Json::Bool(true)) {
            continue;
        }
        let field = |k: &str| quest.str(k).unwrap_or_default();
        let var = format!("quest{}{}{}", field("Description"), field("Area"), field("Info"));
        let value = if let Some(stat) = quest.str("Stat") {
            ConfigValue::Bool(resolved.contains(field("Info")) || take_quest(&mut totals, stat))
        } else if let Some(options) = quest.get("Options").and_then(Json::as_array) {
            let chosen = options.iter().filter_map(Json::as_str).find(|o| take_quest(&mut totals, o));
            chosen.map(|o| ConfigValue::Str(o.to_string())).or_else(|| config.default_state(&var, None)).unwrap_or(ConfigValue::Str("None".into()))
        } else {
            continue;
        };
        if config.input(&var) != Some(&value) {
            config.set_input(&var, Some(value));
            updated = true;
        }
    }
    updated
}

/// A stat line as a number-less key and its value: "+30 to [Spirit|Spirit]" is
/// ("+# to spirit", 30).
fn stat_key(text: &str) -> (String, f64) {
    let text = escape_ggg_string(text).to_lowercase();
    let text = text.trim();
    (mod_line_template(text), mod_line_value(text).unwrap_or(0.0))
}

/// `tradeHelpers.modLineTemplate`.
fn mod_line_template(line: &str) -> String {
    replace(line, "%-?[%d]+%.?[%d]*", "#")
}

/// `tradeHelpers.modLineValue`: the midpoint of "X to Y", else the first number.
fn mod_line_value(line: &str) -> Option<f64> {
    if let Some(c) = matches(line, "(%-?%d+%.?%d*) to (%-?%d+%.?%d*)") {
        return Some((lua_number(&c.str(0))? + lua_number(&c.str(1))?) / 2.0);
    }
    matches(line, "%-?[%d]+%.?[%d]*").and_then(|c| lua_number(&c.str(0)))
}

/// Takes the totals the disambiguation table resolves, returning the quests they credit.
fn resolve_ambiguous(totals: &mut HashMap<String, f64>) -> HashSet<&'static str> {
    let mut resolved = HashSet::new();
    for (stat, by_total) in DISAMBIGUATION {
        let total = totals.get(stat).copied().unwrap_or(0.0);
        let Some((_, quests)) = by_total.iter().find(|(t, _)| *t == total) else { continue };
        resolved.extend(quests.iter().copied());
        totals.insert(stat.to_string(), 0.0);
    }
    resolved
}

/// Whether the totals still hold every line of a reward; if so the lines are consumed so a
/// later quest can't claim them again.
fn take_quest(totals: &mut HashMap<String, f64>, reward: &str) -> bool {
    let lines: Vec<(String, f64)> = reward.split(['\r', '\n']).filter(|l| !l.is_empty()).map(stat_key).collect();
    if lines.iter().any(|(key, value)| totals.get(key).copied().unwrap_or(0.0) < *value) {
        return false;
    }
    for (key, value) in lines {
        *totals.entry(key).or_default() -= value;
    }
    true
}

/// `data.questRewards`.
fn quest_rewards() -> &'static [Json] {
    static REWARDS: OnceLock<Vec<Json>> = OnceLock::new();
    REWARDS.get_or_init(|| {
        let path = pob_data::global().dir.join("quest_rewards.json");
        let text = std::fs::read(&path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()));
        serde_json::from_slice(&text).unwrap_or_else(|e| panic!("parsing {}: {e}", path.display()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quest(info: &str) -> (String, &'static Json) {
        let quest = quest_rewards().iter().find(|q| q.str("Info") == Some(info)).unwrap_or_else(|| panic!("quest {info}"));
        let field = |k: &str| quest.str(k).unwrap_or_default();
        (format!("quest{}{}{}", field("Description"), field("Area"), field("Info")), quest)
    }

    fn import(stats: &[&str]) -> ConfigTab {
        let mut config = ConfigTab::new();
        import_quest_rewards(&mut config, &stats.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        config
    }

    fn checked(config: &ConfigTab, info: &str) -> bool {
        config.input(&quest(info).0) == Some(&ConfigValue::Bool(true))
    }

    fn option(config: &ConfigTab, info: &str) -> Option<String> {
        match config.input(&quest(info).0) {
            Some(ConfigValue::Str(s)) => Some(s.clone()),
            _ => None,
        }
    }

    fn quest_option(info: &str, index: usize) -> String {
        quest(info).1["Options"][index].as_str().unwrap().to_string()
    }

    #[test]
    fn decomposes_rolled_up_totals() {
        let config = import(&[
            "+20 to maximum Life",
            "+60 to [Spirit|Spirit]",
            "+15% to [Resistances|Cold Resistance]",
            "+15% to [Resistances|Fire Resistance]",
            "+15% to [Resistances|Lightning Resistance]",
        ]);
        for info in ["Candlemass", "King In The Mists", "Ignagduk", "Beira", "Blackjaw", "Sisters of Garukhan Shrine"] {
            assert!(checked(&config, info), "{info}");
        }
        for info in ["Tasalio's Test", "Ngamahu's Test", "Tawhoa's Test"] {
            assert_eq!(option(&config, info), Some(quest_option(info, 1)), "{info}");
        }
        assert!(!checked(&config, "Lythara"));
    }

    #[test]
    fn sums_duplicate_spirit_lines() {
        let config = import(&["+30 to [Spirit|Spirit]", "+30 to [Spirit|Spirit]", "+40 to [Spirit|Spirit]"]);
        assert!(checked(&config, "King In The Mists") && checked(&config, "Ignagduk") && checked(&config, "Lythara"));
    }

    #[test]
    fn disambiguates_spirit_totals() {
        let one = |config: &ConfigTab| checked(config, "King In The Mists") as u8 + checked(config, "Ignagduk") as u8;
        let config = import(&["+30 to [Spirit|Spirit]"]);
        assert!(!checked(&config, "Lythara"));
        assert_eq!(one(&config), 1);
        let config = import(&["+70 to [Spirit|Spirit]"]);
        assert!(checked(&config, "Lythara"));
        assert_eq!(one(&config), 1);
        let config = import(&["+40 to [Spirit|Spirit]"]);
        assert!(checked(&config, "Lythara"));
        assert_eq!(one(&config), 0);
    }

    #[test]
    fn selects_options() {
        let config = import(&["30% increased [Charm] Effect Duration", "+1 [Charm] Slot"]);
        assert_eq!(option(&config, "Medallion"), Some(quest_option("Medallion", 1)));
        assert_eq!(option(&config, "Seven Pillars").as_deref(), Some("None"));
        assert!(!checked(&config, "Beira"));

        let config = import(&["30% increased Global [Armour], [Evasion] and [EnergyShield|Energy Shield]"]);
        assert_eq!(option(&config, "Tribal Medicine"), Some(quest_option("Tribal Medicine", 0)));
        assert_eq!(option(&config, "Seven Pillars").as_deref(), Some("None"));

        let config = import(&[
            "+15% of [Armour|Armour] also applies to [ElementalDamage|Elemental Damage]",
            "Gain [Deflect|Deflection Rating] equal to 12% of [Evasion|Evasion Rating]",
            "12% [FasterESRechargeStart|faster start of Energy Shield Recharge]",
        ]);
        assert_eq!(option(&config, "Tribal Medicine"), Some(quest_option("Tribal Medicine", 1)));

        let config = import(&["45% increased Global [Armour], [Evasion] and [EnergyShield|Energy Shield]"]);
        assert_eq!(option(&config, "Tribal Medicine"), Some(quest_option("Tribal Medicine", 0)));
        assert_eq!(option(&config, "Seven Pillars"), Some(quest_option("Seven Pillars", 2)));
    }

    #[test]
    fn imports_broken_boss_faces_as_placeholder() {
        let config = import(&[
            "+20 to maximum Life",
            "5% increased maximum Life",
            "5% increased maximum Mana",
            "+100 to [Spirit|Spirit]",
            "30% increased [Charm] Effect Duration",
            "+5% to [Resistances|Fire Resistance]",
            "+15% to [Resistances|Cold Resistance]",
            "+15% to [Resistances|Lightning Resistance]",
            "30% increased Life Recovery from [Flask|Flasks]",
            "45% increased Global [Armour], [Evasion] and [EnergyShield|Energy Shield]",
            "25% increased [StunThreshold|Stun Threshold]",
            "+1 [Charm] Slot",
            "58 [BrokenFace|Broken Boss Faces]",
        ]);
        assert!(config.input("configBossFaceBroken").is_none());
        assert_eq!(config.placeholder("configBossFaceBroken"), Some(&ConfigValue::Num(58.0)));
        assert_eq!(option(&config, "Seven Pillars"), Some(quest_option("Seven Pillars", 2)));
    }
}
