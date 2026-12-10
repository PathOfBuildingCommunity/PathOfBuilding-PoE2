//! The trade site search URL of the Buy Similar popup (`buildURL` in
//! `CompareBuySimilar.lua`).

use pob_trade::requests::url::{HOST, b64_gzip_encode};
use serde_json::{Map, Value, json};

use crate::format::ColorCode;

/// The realm dropdown only offers PoE2.
const REALM: &str = "poe2";

/// Listed status labels and their trade API values.
pub const LISTED_STATUS: [(&str, &str); 4] =
    [("Instant Buyout", "securable"), ("Instant Buyout & In Person", "available"), ("In Person (Online)", "online"), ("Any", "any")];

/// A mod of the item with the trade stats it matches; several mods matching the same
/// stats are summed into one entry.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModEntry {
    pub formatted_lines: Vec<String>,
    /// "enchant", "implicit" or "explicit".
    pub mod_type: &'static str,
    /// The trade site lists the stat as a dropdown option, searched by exact value.
    pub is_option: bool,
    /// The trade stat is the inverse of the mod (reduced vs increased).
    pub invert: bool,
    pub trade_ids: Vec<String>,
    pub value: Option<f64>,
}

/// A defence value of a non-unique armour piece.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DefenceEntry {
    pub label: &'static str,
    pub value: f64,
    pub trade_key: &'static str,
}

/// A checkbox row with its min/max fields.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RangeFilter {
    pub checked: bool,
    pub min: Option<f64>,
    pub max: Option<f64>,
}

/// What the search is for.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchItem {
    /// `item.title or item.name`.
    pub title: String,
    pub base_name: Option<String>,
    pub unique: bool,
    pub category: Option<&'static str>,
}

/// The popup selections.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchOptions {
    pub league: String,
    /// Index into [`LISTED_STATUS`].
    pub listed: usize,
    pub use_base_type: bool,
    pub ilvl_min: Option<f64>,
    pub ilvl_max: Option<f64>,
    /// Parallel to the defence entries.
    pub defences: Vec<RangeFilter>,
    /// Parallel to the mod entries.
    pub mods: Vec<RangeFilter>,
}

/// `buildURL`: the trade search URL for the item and the popup selections.
pub fn build_url(item: &SearchItem, defences: &[DefenceEntry], mods: &[ModEntry], options: &SearchOptions) -> Option<String> {
    let query = build_query(item, defences, mods, options);
    let league = if options.league.trim().is_empty() || options.league == "Loading..." { "Standard" } else { options.league.as_str() };
    let code = b64_gzip_encode(&query.to_string())?;
    Some(pob_trade::requests::url::build_url(&format!("{HOST}trade2/search"), Some(REALM), league, Some(&code)))
}

fn build_query(item: &SearchItem, defences: &[DefenceEntry], mods: &[ModEntry], options: &SearchOptions) -> Value {
    let listed = LISTED_STATUS.get(options.listed).map_or("available", |(_, api)| api);
    let mut query = Map::new();
    query.insert("status".into(), json!({ "option": listed }));
    let mut filters = Map::new();
    if item.unique {
        let name = pob_lua_pattern::replace(&item.title, "^Foulborn%s+", "");
        query.insert("name".into(), json!(name));
        if let Some(base) = &item.base_name {
            query.insert("type".into(), json!(base));
        }
    } else {
        if let Some(category) = item.category {
            filters.insert("type_filters".into(), json!({ "filters": { "category": { "option": category } } }));
        }
        if options.use_base_type
            && let Some(base) = &item.base_name
        {
            query.insert("type".into(), json!(base));
        }
        if options.ilvl_min.is_some() || options.ilvl_max.is_some() {
            filters.insert("misc_filters".into(), json!({ "filters": { "ilvl": min_max(options.ilvl_min, options.ilvl_max) } }));
        }
        let armour: Map<String, Value> = defences
            .iter()
            .zip(&options.defences)
            .filter(|(_, f)| f.checked && (f.min.is_some() || f.max.is_some()))
            .map(|(d, f)| (d.trade_key.to_string(), min_max(f.min, f.max)))
            .collect();
        if !armour.is_empty() {
            filters.insert("equipment_filters".into(), json!({ "filters": armour }));
        }
    }
    let mut and_filters = Vec::new();
    let mut count_groups = Vec::new();
    for (entry, filter) in mods.iter().zip(&options.mods).filter(|(_, f)| f.checked) {
        match entry.trade_ids.as_slice() {
            [] => {}
            [id] => and_filters.push(stat_filter(entry, filter, id)),
            ids => {
                let group: Vec<Value> = ids.iter().map(|id| stat_filter(entry, filter, id)).collect();
                count_groups.push(json!({ "type": "count", "value": { "min": 1 }, "filters": group }));
            }
        }
    }
    let mut stats = vec![json!({ "type": "and", "filters": and_filters })];
    stats.extend(count_groups);
    query.insert("stats".into(), Value::Array(stats));
    if !filters.is_empty() {
        query.insert("filters".into(), Value::Object(filters));
    }
    Value::Object(query)
}

/// `getFilter`: options search their exact value, inverted stats swap and negate the range.
fn stat_filter(entry: &ModEntry, filter: &RangeFilter, id: &str) -> Value {
    let mut out = Map::new();
    out.insert("id".into(), json!(id));
    if entry.is_option {
        out.insert("value".into(), json!({ "min": entry.value, "max": entry.value }));
    } else if entry.value.is_some() {
        let (mut min, mut max) = (filter.min, filter.max);
        if entry.invert {
            (min, max) = (max.map(|v| -v), min.map(|v| -v));
        }
        if min.is_some() || max.is_some() {
            out.insert("value".into(), min_max(min, max));
        }
    }
    Value::Object(out)
}

fn min_max(min: Option<f64>, max: Option<f64>) -> Value {
    let mut out = Map::new();
    if let Some(min) = min {
        out.insert("min".into(), json!(min));
    }
    if let Some(max) = max {
        out.insert("max".into(), json!(max));
    }
    Value::Object(out)
}

/// `getSlotDiffLabel`: how the primary build's item in a slot compares with the compared
/// build's, by name.
pub fn slot_diff_label(primary: Option<&str>, compare: Option<&str>) -> String {
    match (primary, compare) {
        (None, None) => "^8(both empty)".into(),
        (Some(p), Some(c)) if p == c => format!("{}(match)", ColorCode::Positive.escape()),
        (None, Some(_)) => format!("{}(missing)", ColorCode::Negative.escape()),
        (Some(_), None) => format!("{}(extra)", ColorCode::Tip.escape()),
        (Some(_), Some(_)) => format!("{}(different)", ColorCode::Warning.escape()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(ids: &[&str], value: Option<f64>) -> ModEntry {
        ModEntry { formatted_lines: vec!["x".into()], mod_type: "explicit", trade_ids: ids.iter().map(|s| s.to_string()).collect(), value, ..Default::default() }
    }

    fn decode(url: &str) -> Value {
        let code = url.rsplit('/').next().unwrap();
        serde_json::from_str(&pob_trade::requests::url::b64_gzip_decode(code).unwrap()).unwrap()
    }

    #[test]
    fn url_has_realm_encoded_league_and_query() {
        let item = SearchItem { title: "Grim Bite".into(), base_name: Some("Iron Ring".into()), unique: false, category: Some("accessory.ring") };
        let mods = [entry(&["explicit.stat_1"], Some(40.0)), entry(&["explicit.stat_2", "explicit.stat_3"], Some(10.0)), entry(&[], Some(5.0))];
        let options = SearchOptions {
            league: "Rise of the Abyssal".into(),
            listed: 0,
            use_base_type: true,
            ilvl_min: Some(80.0),
            mods: vec![
                RangeFilter { checked: true, min: Some(40.0), max: None },
                RangeFilter { checked: true, min: Some(10.0), max: Some(20.0) },
                RangeFilter { checked: true, min: Some(5.0), max: None },
            ],
            ..Default::default()
        };
        let url = build_url(&item, &[], &mods, &options).unwrap();
        assert!(url.starts_with("https://www.pathofexile.com/trade2/search/poe2/Rise%20of%20the%20Abyssal/"), "{url}");
        let query = &decode(&url);
        assert_eq!(query["status"]["option"], "securable");
        assert_eq!(query["type"], "Iron Ring");
        assert_eq!(query["filters"]["type_filters"]["filters"]["category"]["option"], "accessory.ring");
        assert_eq!(query["filters"]["misc_filters"]["filters"]["ilvl"], json!({ "min": 80.0 }));
        assert_eq!(query["stats"][0]["filters"], json!([{ "id": "explicit.stat_1", "value": { "min": 40.0 } }]));
        assert_eq!(query["stats"][1]["type"], "count");
        assert_eq!(query["stats"][1]["filters"][1], json!({ "id": "explicit.stat_3", "value": { "min": 10.0, "max": 20.0 } }));
        assert_eq!(query["stats"].as_array().unwrap().len(), 2, "mods without trade ids are left out");
    }

    #[test]
    fn unique_searches_by_name_and_inverted_ranges_flip() {
        let item = SearchItem { title: "Foulborn Andvarius".into(), base_name: Some("Gold Ring".into()), unique: true, category: Some("accessory.ring") };
        let mut inverted = entry(&["explicit.stat_9"], Some(-10.0));
        inverted.invert = true;
        let options = SearchOptions { mods: vec![RangeFilter { checked: true, min: Some(5.0), max: Some(8.0) }], ..Default::default() };
        let url = build_url(&item, &[], &[inverted], &options).unwrap();
        assert!(url.contains("/poe2/Standard/"));
        let query = &decode(&url);
        assert_eq!(query["name"], "Andvarius");
        assert_eq!(query["type"], "Gold Ring");
        assert!(query.get("filters").is_none());
        assert_eq!(query["stats"][0]["filters"][0]["value"], json!({ "min": -8.0, "max": -5.0 }));
    }

    #[test]
    fn slot_diff_labels() {
        assert_eq!(slot_diff_label(None, None), "^8(both empty)");
        assert_eq!(slot_diff_label(Some("A"), Some("A")), "^x33FF77(match)");
        assert_eq!(slot_diff_label(None, Some("A")), "^xDD0022(missing)");
        assert_eq!(slot_diff_label(Some("A"), None), "^x80A080(extra)");
        assert_eq!(slot_diff_label(Some("A"), Some("B")), "^xFF9922(different)");
    }
}
