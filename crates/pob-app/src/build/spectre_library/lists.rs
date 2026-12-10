//! The lists and figures of the spectre and beast library (`buildMode:OpenSpectreLibrary`,
//! `MinionListControl`, `MinionSearchListControl`, `SpawnListControl`).

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::sync::OnceLock;

use pob_core::Value;
use pob_core::lua_fmt::num_to_string;
use pob_core::lua_format::lua_format;
use pob_data::MinionData;
use serde::Deserialize;

use crate::format::ColorCode;
use crate::tabs::tree::search::{escape_literal, match_or_pattern};

pub const CATEGORIES: [&str; 6] = ["Beast", "Humanoid", "Eldritch", "Construct", "Demon", "Undead"];

/// `sortModeDropDown`.
pub const SORT_LABELS: [&str; 14] = [
    "Sort by Names",
    "Sort by Life + ES",
    "Sort by Life",
    "Sort by Energy Shield",
    "Sort by Attack Speed",
    "Sort by Base Damage",
    "Sort by Companion Reservation",
    "Sort by Spectre Reservation",
    "Sort by Fire Resistance",
    "Sort by Cold Resistance",
    "Sort by Lightning Resistance",
    "Sort by Chaos Resistance",
    "Sort by Total Resistance",
    "Sort by Movement Speed",
];

/// `searchModeDropDown`.
pub const SEARCH_MODES: [&str; 3] = ["Names", "Skills", "Both"];

/// The loader marks the minions that came from `Data/Spectres.lua`.
const SPECTRE_LIMIT: &str = "ActiveSpectreLimit";

/// `minionGemLevel`'s default.
pub const DEFAULT_GEM_LEVEL: f64 = 20.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Library {
    Spectre,
    Beast,
}

impl Library {
    pub fn plural(self) -> &'static str {
        match self {
            Library::Spectre => "Spectres",
            Library::Beast => "Beasts",
        }
    }

    /// Beasts show their companion resistances.
    pub fn companion(self) -> bool {
        self == Library::Beast
    }

    fn recommended_flag(self) -> &'static str {
        match self {
            Library::Spectre => "recommendedSpectre",
            Library::Beast => "recommendedBeast",
        }
    }
}

/// The category checkboxes and "Show All" (`monsterTypeSort`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SourceFilter {
    pub categories: [bool; 6],
    pub show_all: bool,
}

impl Default for SourceFilter {
    fn default() -> Self {
        Self { categories: [true; 6], show_all: false }
    }
}

/// `buildSourceList`: the spectres of the checked categories (beasts only for the beast
/// library), only the recommended ones unless "Show All" is checked.
pub fn source_list(library: Library, filter: &SourceFilter) -> Vec<String> {
    let spectres: Vec<&MinionData> = pob_data::global().minions.values().filter(|m| m.limit.as_deref() == Some(SPECTRE_LIMIT)).collect();
    let categories: &[&str] = if library == Library::Beast { &CATEGORIES[..1] } else { &CATEGORIES };
    let mut out = Vec::new();
    for (index, category) in categories.iter().enumerate() {
        if !filter.categories[index] {
            continue;
        }
        let members = spectres.iter().filter(|m| m.monster_category.as_deref() == Some(category));
        out.extend(members.filter(|m| filter.show_all || m.extra_flags.get(library.recommended_flag()).copied().unwrap_or(false)).map(|m| m.id.clone()));
    }
    out
}

/// `ListFilterChanged`: entries whose name, or a skill's name, holds the search.
pub fn filter_list(list: &[String], search: &str, mode: usize) -> Vec<String> {
    let pattern = escape_literal(&search.to_lowercase());
    if !pattern.chars().any(|c| !c.is_whitespace()) {
        return list.to_vec();
    }
    let data = pob_data::global();
    let matches = |text: &str| match_or_pattern(&text.to_lowercase(), &pattern).unwrap_or(false);
    list.iter()
        .filter(|id| {
            let Some(minion) = data.minions.get(*id) else { return false };
            let by_name = mode != 1 && matches(&minion.name);
            let by_skill = mode != 0 && minion.skill_list.iter().filter_map(|s| data.skill(s)).any(|s| matches(&s.name));
            by_name || by_skill
        })
        .cloned()
        .collect()
}

/// `sortSourceList`: by the chosen figure (`SORT_LABELS`), ties by name.
pub fn sort_list(list: &mut [String], mode: usize, companion: bool) {
    let minions = &pob_data::global().minions;
    let key = |id: &String| minions.get(id).map(|m| (m.name.clone(), sort_value(m, mode, companion)));
    list.sort_by(|a, b| {
        let (Some((name_a, value_a)), Some((name_b, value_b))) = (key(a), key(b)) else { return Ordering::Equal };
        if mode == 0 || value_a == value_b {
            return name_a.cmp(&name_b);
        }
        let ascending = matches!(mode, 4 | 6 | 7);
        let order = value_a.partial_cmp(&value_b).unwrap_or(Ordering::Equal);
        if ascending { order } else { order.reverse() }
    });
}

fn sort_value(m: &MinionData, mode: usize, companion: bool) -> f64 {
    let resists = resists(m, companion);
    match mode {
        1 => m.life,
        2 => m.life * (1.0 - m.energy_shield.unwrap_or(0.0)),
        3 => m.energy_shield.unwrap_or(0.0) * m.life,
        4 => m.attack_time,
        5 => m.damage,
        6 => m.companion_reservation.unwrap_or(0.0),
        7 => m.spectre_reservation.unwrap_or(0.0),
        8..=11 => resists[mode - 8],
        12 => resists.iter().sum(),
        13 => m.base_movement_speed,
        _ => 0.0,
    }
}

/// Fire, cold, lightning and chaos resistance; beasts use their companion values.
fn resists(m: &MinionData, companion: bool) -> [f64; 4] {
    if companion {
        [m.companion_fire_resist, m.companion_cold_resist, m.companion_lightning_resist, m.companion_chaos_resist]
    } else {
        [m.fire_resist, m.cold_resist, m.lightning_resist, m.chaos_resist]
    }
}

/// The "Minion Stats" panel (`UpdateMinionDisplay`).
#[derive(Clone, Debug, PartialEq)]
pub struct MinionStats {
    pub name: String,
    pub life: f64,
    pub energy_shield: f64,
    pub armour: f64,
    pub evasion: f64,
    pub block: f64,
    /// The coloured "fire / cold / lightning / chaos" line.
    pub resists: String,
    pub movement_speed: String,
    pub spawn_locations: Vec<String>,
}

pub fn minion_stats(id: &str, gem_level: f64, companion: bool) -> Option<MinionStats> {
    let minion = pob_data::global().minions.get(id)?;
    let level = (gem_level.max(1.0) * 2.0).min(100.0);
    let mut life = misc_level("monsterAllyLifeTable", level) * minion.life;
    let energy_shield = minion.energy_shield.map_or(0.0, |share| life * share);
    life -= energy_shield;
    let armour = misc_level("monsterArmourTable", level) * (1.0 + minion.armour.unwrap_or(0.0));
    let evasion = misc_level("monsterEvasionTable", level) * (1.0 + minion.evasion.unwrap_or(0.0));
    let block = minion.mod_list.iter().find(|m| m.name == "BlockChance").and_then(|m| m.value.as_num()).unwrap_or(0.0);
    let [fire, cold, lightning, chaos] = resists(minion, companion).map(num_to_string);
    Some(MinionStats {
        name: minion.name.clone(),
        life: round(life),
        energy_shield: round(energy_shield),
        armour: round(armour),
        evasion: round(evasion),
        block,
        resists: format!(
            "{}{fire}^7 / {}{cold}^7 / {}{lightning}^7 / {}{chaos}",
            ColorCode::Fire.escape(),
            ColorCode::Cold.escape(),
            ColorCode::Lightning.escape(),
            ColorCode::Chaos.escape()
        ),
        movement_speed: format!("{} m/s", num_to_string(minion.base_movement_speed / 10.0)),
        spawn_locations: spawn_locations(minion),
    })
}

fn misc_level(table: &str, level: f64) -> f64 {
    pob_data::global().misc.get(table).map_or(Value::Nil, |t| t.idx(level as usize).clone()).num_or(0.0)
}

/// Lua's `round`: half away from zero for the positive figures shown here.
fn round(v: f64) -> f64 {
    (v + 0.5).floor()
}

fn spawn_locations(minion: &MinionData) -> Vec<String> {
    minion.spawn_location.as_table().map(|t| t.seq.iter().map(Value::to_lua_string).collect()).unwrap_or_default()
}

/// `MinionListControl:AddValueTooltip`: (size, text, centred) lines.
pub fn minion_tooltip(id: &str, companion: bool) -> Vec<(f32, String, bool)> {
    let data = pob_data::global();
    let Some(m) = data.minions.get(id) else { return Vec::new() };
    let fmt = |pattern: &str, args: &[Value]| lua_format(pattern, args).unwrap_or_default();
    let reservation = |v: Option<f64>| v.map_or_else(|| "nil".to_string(), num_to_string);
    let mut lines = vec![(20.0, format!("^7{}", m.name), true), (10.0, String::new(), false)];
    let mut line = |text: String| lines.push((14.0, text, false));
    let spirit = ColorCode::Spirit.escape();
    line(fmt("^7Spectre Reservation: %s%d", &[spirit.into(), reservation(m.spectre_reservation).into()]));
    line(fmt("^7Companion Reservation: %s%s%%", &[spirit.into(), reservation(m.companion_reservation).into()]));
    line(format!("^7Category: {}", m.monster_category.as_deref().unwrap_or_default()));
    line(fmt("^7Life Multiplier: x%.2f", &[m.life.into()]));
    if let Some(es) = m.energy_shield {
        line(fmt("^7Energy Shield: %d%% of base Life", &[(es * 100.0).into()]));
    }
    if let Some(armour) = m.armour {
        line(fmt("^7Armour Multiplier: x%.2f", &[(1.0 + armour).into()]));
    }
    if let Some(evasion) = m.evasion {
        line(fmt("^7Evasion Multiplier: x%.2f", &[(1.0 + evasion).into()]));
    }
    let [fire, cold, lightning, chaos] = resists(m, companion);
    line(fmt(
        "^7Resistances: %s%d ^7/ %s%d ^7/ %s%d ^7/ %s%d",
        &[
            ColorCode::Fire.escape().into(),
            fire.into(),
            ColorCode::Cold.escape().into(),
            cold.into(),
            ColorCode::Lightning.escape().into(),
            lightning.into(),
            ColorCode::Chaos.escape().into(),
            chaos.into(),
        ],
    ));
    line(fmt("^7Base Damage: x%.2f", &[m.damage.into()]));
    line(fmt("^7Base Attack Speed: %.2f", &[(1.0 / m.attack_time).into()]));
    line(fmt("^7Base Movement Speed: %.2f", &[(m.base_movement_speed / 10.0).into()]));
    let skills: Vec<String> = m
        .skill_list
        .iter()
        .filter_map(|id| data.skill(id))
        .map(|skill| format!("^7Skill: {}{}", skill_color(skill.color), skill.name))
        .collect();
    if !m.skill_list.is_empty() {
        lines.push((10.0, String::new(), false));
        lines.extend(skills.into_iter().map(|s| (14.0, s, false)));
    }
    lines.push((10.0, String::new(), false));
    for (i, location) in spawn_locations(m).iter().enumerate() {
        let coloured = match pob_lua_pattern::matches(location, "^(.-)%s*(%b())%s*$") {
            Some(c) => format!("{}{} ^7{}", ColorCode::Relic.escape(), c.str(0), c.str(1)),
            None => format!("{}{location}", ColorCode::Relic.escape()),
        };
        let prefix = if i == 0 { "^7Spawn: " } else { "^7            " };
        lines.push((14.0, format!("{prefix}{coloured}"), false));
    }
    lines
}

/// `data.skillColorMap`.
fn skill_color(color: Option<u8>) -> &'static str {
    match color {
        Some(1) => ColorCode::Strength.escape(),
        Some(2) => ColorCode::Dexterity.escape(),
        Some(3) => ColorCode::Intelligence.escape(),
        _ => ColorCode::Normal.escape(),
    }
}

/// An entry of `data.worldAreas`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WorldArea {
    name: String,
    #[serde(default)]
    description: Option<String>,
    #[serde(default, deserialize_with = "pob_data::serde_util::lua_array")]
    boss_varieties: Vec<String>,
    #[serde(default, deserialize_with = "pob_data::serde_util::lua_array")]
    monster_varieties: Vec<String>,
    #[serde(default, deserialize_with = "pob_data::serde_util::lua_array")]
    tags: Vec<String>,
    level: f64,
}

fn world_areas() -> &'static BTreeMap<String, WorldArea> {
    static AREAS: OnceLock<BTreeMap<String, WorldArea>> = OnceLock::new();
    AREAS.get_or_init(|| {
        let path = pob_data::global().dir.join("world_areas.json");
        std::fs::read_to_string(path).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
    })
}

const BIOMES: [(&str, &str); 9] = [
    ("water_biome", "Water"),
    ("mountain_biome", "Mountain"),
    ("grass_biome", "Grass"),
    ("forest_biome", "Forest"),
    ("swamp_biome", "Swamp"),
    ("desert_biome", "Desert"),
    ("faridun_city", "Faridun City"),
    ("ezomyte_city", "Ezomyte City"),
    ("vaal_city", "Vaal City"),
];

/// `SpawnListControl:AddValueTooltip`: the area with spectres of that name.
pub fn spawn_tooltip(location: &str) -> Vec<(f32, String)> {
    if location == "Found in Maps" {
        return Vec::new();
    }
    let Some(area) = world_areas().values().find(|a| a.name == location && !a.monster_varieties.is_empty()) else {
        return vec![(18.0, format!("^7World area not found: {location}"))];
    };
    let mut lines = vec![(18.0, area.name.clone())];
    if let Some(description) = area.description.as_deref().filter(|d| !d.is_empty()) {
        lines.push((14.0, format!("{}\"{description}\"", ColorCode::Currency.escape())));
    }
    if !area.boss_varieties.is_empty() {
        lines.push((14.0, format!("{}Bosses: ^7{}", ColorCode::Unique.escape(), area.boss_varieties.join(", "))));
    }
    lines.push((14.0, format!("^7Area Level: {}", num_to_string(area.level))));
    let biomes: Vec<&str> = area.tags.iter().filter_map(|tag| BIOMES.iter().find(|(t, _)| t == tag).map(|(_, name)| *name)).collect();
    if !biomes.is_empty() {
        lines.push((14.0, format!("^7Biome: {}", biomes.join(", "))));
    }
    lines.push((10.0, String::new()));
    lines.push((14.0, "^7Spectres:".into()));
    lines.extend(area.monster_varieties.iter().map(|m| (14.0, format!(" - {m}"))));
    lines
}
