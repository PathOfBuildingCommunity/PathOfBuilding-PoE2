//! The modifier lists of "Add Modifier to Item" (`buildMods`), one per crafting source.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::sync::OnceLock;

use pob_core::Value;
use pob_items::Item;
use serde::Deserialize;

/// One entry of a source's list.
#[derive(Clone, Debug, PartialEq)]
pub struct ModChoice {
    pub label: String,
    pub lines: Vec<String>,
    pub tags: Vec<String>,
    /// `mod.type`: "Prefix", "Suffix", ...
    pub affix: Option<String>,
    pub desecrated: bool,
}

/// `data.runeInfluences`: the spawn tags the influence runes of each socket type grant.
const RUNE_INFLUENCES: [(&str, &[&str]); 6] = [
    ("boots", &["chronomancy"]),
    ("gloves", &["marksman", "decay"]),
    ("helmet", &["berserking"]),
    ("weapon", &["destruction"]),
    ("caster", &["destruction"]),
    ("body armour", &["soul"]),
];

const JEWEL_COLOURS: [&str; 4] = ["Ruby", "Emerald", "Sapphire", "Diamond"];

/// An entry of `data.emotions` (`Data/LiquidEmotions.lua`).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Emotion {
    name: String,
    radius_jewel: bool,
    tier_level: f64,
    mods: BTreeMap<String, BTreeMap<String, String>>,
}

fn emotions() -> &'static BTreeMap<String, Emotion> {
    static EMOTIONS: OnceLock<BTreeMap<String, Emotion>> = OnceLock::new();
    EMOTIONS.get_or_init(|| {
        let path = pob_data::global().dir.join("liquid_emotions.json");
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        serde_json::from_str(&text).unwrap_or_default()
    })
}

fn mod_lines(m: &Value) -> Vec<String> {
    m.as_table().map(|t| t.seq.iter().map(Value::to_lua_string).collect()).unwrap_or_default()
}

fn choice(m: &Value, label: String, desecrated: bool) -> ModChoice {
    ModChoice { label, lines: mod_lines(m), tags: mod_lines(m.get("modTags")), affix: m.get("type").as_str().map(str::to_string), desecrated }
}

fn affix_label(m: &Value) -> String {
    format!("{}   ^8[{}]", m.get("affix").to_lua_string(), mod_lines(m).join("/"))
}

/// "PREFIX" / "SUFFIX": the item's affixes of that kind it can roll, by stat order then
/// highest level first.
pub fn affix_choices(item: &Item, kind: &str) -> Vec<ModChoice> {
    let Some(affixes) = item.affixes else { return Vec::new() };
    let mut mods: Vec<&Value> = affixes.map.values().filter(|m| m.get("type").as_str().is_some_and(|t| t.eq_ignore_ascii_case(kind)) && item.get_mod_spawn_weight(m, None, None) > 0.0).collect();
    mods.sort_by(|a, b| stat_order_cmp(a, b, false));
    mods.into_iter().map(|m| choice(m, affix_label(m), false)).collect()
}

/// Lua's affix sort: fewer lines first when the stat orders match so far, then by stat
/// order, then by level descending.
fn stat_order_cmp(a: &Value, b: &Value, by_order_len: bool) -> Ordering {
    let len = |m: &Value| if by_order_len { m.get("statOrder").as_table().map_or(0, |t| t.seq.len()) } else { m.as_table().map_or(0, |t| t.seq.len()) };
    let order = |m: &Value, i: usize| m.get("statOrder").idx(i + 1).num_or(0.0);
    for i in 0..len(a).max(len(b)) {
        if i >= len(a) {
            return Ordering::Less;
        }
        if i >= len(b) {
            return Ordering::Greater;
        }
        let (x, y) = (order(a, i), order(b, i));
        if x != y {
            return x.total_cmp(&y);
        }
    }
    b.get("level").num_or(0.0).total_cmp(&a.get("level").num_or(0.0))
}

pub fn essence_choices(item: &Item) -> Vec<ModChoice> {
    let data = pob_data::global();
    let Some(essences) = data.essences.as_table() else { return Vec::new() };
    let item_type = match item.item_type.as_deref() {
        Some("Staff") => item.base.and_then(|b| b.sub_type.clone()).unwrap_or_default(),
        other => other.unwrap_or_default().to_string(),
    };
    let exclusive = data.item_mods.get("Exclusive").and_then(|v| v.as_table());
    let mut list: Vec<(&Value, ModChoice)> = essences
        .map
        .values()
        .filter_map(|essence| {
            let id = essence.get("mods").get(&item_type).as_str()?;
            let m = item.affixes.and_then(|a| a.get(id)).or_else(|| exclusive.and_then(|e| e.get(id)))?;
            let label = format!("{}   ^8[{}] ({})", essence.get("name").to_lua_string(), mod_lines(m).join("/"), m.get("type").as_str().unwrap_or("Suffix"));
            Some((essence, choice(m, label, false)))
        })
        .collect();
    list.sort_by(|(a, _), (b, _)| {
        let (ta, tb) = (a.get("type").num_or(0.0), b.get("type").num_or(0.0));
        tb.total_cmp(&ta).then_with(|| b.get("tierLevel").num_or(0.0).total_cmp(&a.get("tierLevel").num_or(0.0)))
    });
    list.into_iter().map(|(_, c)| c).collect()
}

/// The item's prefixes and suffixes, then the desecrated-only mods, by stat order.
pub fn desecrated_choices(item: &Item) -> Vec<ModChoice> {
    let data = pob_data::global();
    let desecrated_tag = |m: &Value| mod_lines(m.get("modTags")).iter().any(|t| matches!(t.as_str(), "ulaman_mod" | "amanamu_mod" | "kurgal_mod" | "unveiled_mod"));
    let mut list: Vec<(&Value, bool)> = Vec::new();
    if let Some(affixes) = item.affixes {
        list.extend(affixes.map.values().filter(|m| matches!(m.get("type").as_str(), Some("Prefix" | "Suffix")) && item.get_mod_spawn_weight(m, None, None) > 0.0).map(|m| (m, false)));
    }
    if let Some(mods) = data.item_mods.get("Desecrated").and_then(|v| v.as_table()) {
        list.extend(mods.map.values().filter(|m| desecrated_tag(m) && item.get_mod_spawn_weight(m, None, None) > 0.0).map(|m| (m, true)));
    }
    list.sort_by(|(a, sa), (b, sb)| sb.cmp(sa).then_with(|| stat_order_cmp(a, b, true)));
    list.into_iter()
        .map(|(m, specific)| {
            let label = if specific {
                format!("{}   ^8[{}] ({}) (Desecrated)", m.get("affix").to_lua_string(), mod_lines(m).join("/"), m.get("type").as_str().unwrap_or("Suffix"))
            } else {
                affix_label(m)
            };
            choice(m, label, true)
        })
        .collect()
}

/// "RUNEINFLUENCED": affixes that only spawn with a tag the item's influence runes grant.
pub fn rune_influenced_choices(item: &Item) -> Vec<ModChoice> {
    let (Some(affixes), Some(_)) = (item.affixes, item.base) else { return Vec::new() };
    let (broad, specific) = item.get_socketed_augment_types();
    let lookup = |key: &str| RUNE_INFLUENCES.iter().find(|(k, _)| *k == key).map(|(_, tags)| *tags);
    let tags = lookup(&specific).or_else(|| broad.as_deref().and_then(lookup)).unwrap_or_default();
    let mut list: Vec<&Value> = Vec::new();
    for tag in tags {
        let include = |t: &str| t == *tag;
        list.extend(affixes.map.values().filter(|m| has_spawn_tag(m, tag) && item.get_mod_spawn_weight(m, Some(&include), None) > 0.0));
    }
    list.sort_by(|a, b| stat_order_cmp(a, b, true));
    list.into_iter().map(|m| choice(m, affix_label(m), false)).collect()
}

/// `modHasSpawnTag`: the tag is a weight key with a positive weight.
fn has_spawn_tag(m: &Value, tag: &str) -> bool {
    let keys = mod_lines(m.get("weightKey"));
    keys.iter().enumerate().any(|(i, key)| key == tag && m.get("weightVal").idx(i + 1).num_or(0.0) > 0.0)
}

/// "EMOTION": the Liquid Emotion mods of a Ruby, Emerald, Sapphire or Diamond jewel,
/// highest tier first.
pub fn emotion_choices(item: &Item) -> Vec<ModChoice> {
    let Some(base) = item.base else { return Vec::new() };
    let radius_jewel = base.sub_type.as_deref().is_some_and(|s| s.contains("Radius"));
    let base_name = item.base_name.as_deref().unwrap_or("");
    let Some(colour) = JEWEL_COLOURS.iter().find(|c| base_name.contains(*c)) else { return Vec::new() };
    let jewel_mods = pob_data::global().item_mods.get("Jewel").and_then(Value::as_table);
    let mut list: Vec<(&Emotion, ModChoice)> = Vec::new();
    for emotion in emotions().values().filter(|e| e.radius_jewel == radius_jewel) {
        for id in emotion.mods.get(*colour).into_iter().flat_map(BTreeMap::values) {
            let Some(m) = jewel_mods.and_then(|t| t.get(id)) else { continue };
            let label = format!("{} ^8[{}] ({})", emotion.name, mod_lines(m).join("/"), m.get("type").as_str().unwrap_or(""));
            list.push((emotion, choice(m, label, false)));
        }
    }
    list.sort_by(|(a, _), (b, _)| b.tier_level.total_cmp(&a.tier_level).then_with(|| b.name.cmp(&a.name)));
    list.into_iter().map(|(_, c)| c).collect()
}
