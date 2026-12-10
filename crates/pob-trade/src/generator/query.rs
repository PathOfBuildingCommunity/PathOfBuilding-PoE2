//! `FinishQuery`'s query table: the weighted sum group, the user's required and blocked
//! stats and the option filters, within the trade site's complexity limit.

use serde_json::{Map, Value as Json, json};

use super::{QueryOptions, SpecialItem};

/// `self.tradeTypes` of the generator: the `status` option of each trade type.
pub const TRADE_STATUSES: [&str; 5] = ["securable", "available", "onlineleague", "online", "any"];

/// The trade site's maximum query complexity, less the weighted group (54), the rarity and
/// category filters (4) and the `and` group (4).
const COMPLEXITY_BUDGET: i32 = 200 - 54 - 4 - 4;

/// A weighted trade stat.
#[derive(Clone, Debug, PartialEq)]
pub struct ModWeight {
    pub trade_mod_id: String,
    pub weight: f64,
    pub mean_stat_diff: f64,
    pub invert: bool,
}

/// Sorts by mean stat difference rather than weight, so stats that can contribute more
/// come first.
pub fn sort_weights(weights: &mut [ModWeight]) {
    weights.sort_by(|a, b| {
        if a.mean_stat_diff == b.mean_stat_diff {
            return b.weight.abs().total_cmp(&a.weight.abs());
        }
        b.mean_stat_diff.total_cmp(&a.mean_stat_diff)
    });
}

/// The query table and, when no stat could be weighted, the error Lua reports with it.
pub fn build_query(weights: &[ModWeight], min_weight: f64, category_query: Option<&str>, special: Option<SpecialItem>, options: &QueryOptions) -> (Json, Option<String>) {
    let status = TRADE_STATUSES.get(options.trade_type_index.saturating_sub(1)).copied().unwrap_or(TRADE_STATUSES[0]);
    let mut filters = match special {
        Some(_) => Map::new(),
        None => {
            let mut type_filters = Map::new();
            if let Some(category) = category_query {
                type_filters.insert("category".into(), json!({ "option": category }));
            }
            type_filters.insert("rarity".into(), json!({ "option": "nonunique" }));
            Map::from_iter([("type_filters".to_string(), json!({ "filters": type_filters }))])
        }
    };
    let mut query = Map::new();
    let mut budget = COMPLEXITY_BUDGET;

    if let Some(special) = special {
        for (key, value) in [("name", special.name()), ("type", special.base_type())] {
            budget -= 2;
            query.insert(key.into(), json!(value));
        }
    }
    let mut and_filters = Vec::new();
    for entry in &options.required_mods {
        budget -= 4;
        and_filters.push(json!({ "id": entry.trade_id, "value": min_value(entry.value) }));
    }
    let mut not_filters = Vec::new();
    for entry in &options.blocked_mods {
        budget -= 4;
        not_filters.push(json!({ "id": entry.trade_id, "value": min_value(entry.value) }));
    }
    if !options.include_mirrored {
        budget -= 3;
        filters.insert("misc_filters".into(), json!({ "disabled": false, "filters": { "mirrored": false } }));
    }
    if let Some(price) = options.max_price.filter(|p| *p > 0.0) {
        budget -= 3;
        let mut price_filter = Map::new();
        if let Some(currency) = &options.max_price_type {
            price_filter.insert("option".into(), json!(currency));
        }
        price_filter.insert("max".into(), json!(price));
        filters.insert("trade_filters".into(), json!({ "filters": { "price": price_filter } }));
    }
    if let Some(level) = options.max_level.filter(|l| *l > 0.0) {
        budget -= 3;
        filters.insert("req_filters".into(), json!({ "disabled": false, "filters": { "lvl": { "max": level } } }));
    }
    if let Some(sockets) = options.sockets.filter(|s| *s > 0.0) {
        budget -= 3;
        filters.insert("equipment_filters".into(), json!({ "disabled": false, "filters": { "rune_sockets": { "min": sockets } } }));
    }

    let mut weight_filters = Vec::new();
    for entry in weights {
        // Leaves room for the exact search's account name and price filters.
        if budget < 8 {
            break;
        }
        budget -= 4;
        let weight = if entry.invert { -entry.weight } else { entry.weight };
        weight_filters.push(json!({ "id": entry.trade_mod_id, "value": { "weight": weight } }));
    }
    let error = weight_filters.is_empty().then(|| "Could not generate search, found no mods to search for".to_string());

    query.insert("filters".into(), Json::Object(filters));
    query.insert("status".into(), json!({ "option": status }));
    query.insert(
        "stats".into(),
        json!([
            { "type": "weight", "value": { "min": min_weight }, "filters": weight_filters },
            { "type": "and", "filters": and_filters },
            { "type": "not", "filters": not_filters },
        ]),
    );
    let mut query = Json::Object(query);
    integral_numbers(&mut query);
    (query, error)
}

/// Writes whole numbers without a fraction, as Lua's JSON encoder does.
pub fn integral_numbers(v: &mut Json) {
    match v {
        Json::Number(n) => {
            if let Some(f) = n.as_f64().filter(|f| f.fract() == 0.0 && f.abs() < 1e15) {
                *v = json!(f as i64);
            }
        }
        Json::Object(map) => map.values_mut().for_each(integral_numbers),
        Json::Array(list) => list.iter_mut().for_each(integral_numbers),
        _ => {}
    }
}

fn min_value(value: Option<f64>) -> Json {
    match value {
        Some(v) => json!({ "min": v }),
        None => json!({}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // "Filter prioritization" of spec/System/TestTradeQueryGenerator_spec.lua.
    #[test]
    fn sockets_count_against_the_budget() {
        let weights: Vec<ModWeight> = (1..=40)
            .map(|i| ModWeight { trade_mod_id: format!("explicit.stat_{i}"), weight: 1.0, mean_stat_diff: 41.0 - i as f64, invert: false })
            .collect();
        let options = QueryOptions { include_mirrored: false, sockets: Some(3.0), trade_type_index: 1, ..Default::default() };
        let (query, error) = build_query(&weights, 0.0, Some("accessory.ring"), None, &options);
        assert!(error.is_none());
        assert_eq!(query["stats"][0]["filters"].as_array().unwrap().len(), 32);
        assert_eq!(query["filters"]["equipment_filters"]["filters"]["rune_sockets"]["min"], 3.0);
        assert_eq!(query["status"]["option"], "securable");
        assert_eq!(query["filters"]["type_filters"]["filters"]["category"]["option"], "accessory.ring");
    }

    #[test]
    fn no_weights_is_an_error() {
        let (query, error) = build_query(&[], 5.0, Some("accessory.ring"), None, &QueryOptions { include_mirrored: true, ..Default::default() });
        assert!(error.is_some());
        assert_eq!(query["stats"][0]["value"]["min"], 5.0);
        assert!(query["filters"].get("misc_filters").is_none());
    }

    #[test]
    fn special_items_search_by_name() {
        let w = [ModWeight { trade_mod_id: "enchant.stat_1".into(), weight: 2.0, mean_stat_diff: 2.0, invert: true }];
        let (query, _) = build_query(&w, 1.0, None, Some(SpecialItem::Megalomaniac), &QueryOptions::default());
        assert_eq!(query["name"], "Megalomaniac");
        assert_eq!(query["type"], "Diamond");
        assert!(query["filters"].get("type_filters").is_none());
        assert_eq!(query["stats"][0]["filters"][0]["value"]["weight"], -2.0);
    }

    #[test]
    fn sorting_breaks_ties_by_weight() {
        let w = |id: &str, weight: f64, diff: f64| ModWeight { trade_mod_id: id.into(), weight, mean_stat_diff: diff, invert: false };
        let mut list = vec![w("a", 1.0, 5.0), w("b", 3.0, 10.0), w("c", -4.0, 5.0)];
        sort_weights(&mut list);
        let ids: Vec<&str> = list.iter().map(|m| m.trade_mod_id.as_str()).collect();
        assert_eq!(ids, ["b", "c", "a"]);
    }
}
