//! Fetched results: evaluation against the build, sorting (`SortFetchResults`) and the
//! purchase search of the whisper button.

use serde_json::{Value as Json, json};

use pob_items::Item;

use crate::generator::TradeCalc;
use crate::requests::TradeItem;
use crate::requests::url::{HOST, b64_gzip_encode, build_url};
use crate::stats::{StatDetail, StatWeight, Stats, compute_stat_details, reduce_output, result_score_percent, weighted_ratio_outputs};

/// `sortModes`, in the dropdown's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortMode {
    StatValue,
    StatValuePrice,
    Price,
    Weight,
}

impl SortMode {
    pub const ALL: [SortMode; 4] = [SortMode::StatValue, SortMode::StatValuePrice, SortMode::Price, SortMode::Weight];

    pub fn label(self) -> &'static str {
        match self {
            SortMode::StatValue => "(Highest) Stat Value",
            SortMode::StatValuePrice => "Stat Value / Price",
            SortMode::Price => "(Lowest) Price",
            SortMode::Weight => "(Highest) Weighted Sum",
        }
    }
}

/// A result's value to the build (`GetResultEvaluation`).
#[derive(Clone, Debug, PartialEq)]
pub struct Evaluation {
    pub weight: f64,
    pub details: Vec<StatDetail>,
}

impl Evaluation {
    /// `TradeQuery:GetResultEvaluation`'s arithmetic, given the output with the item.
    pub fn new(base: &Stats, with_item: &Stats, weights: &[StatWeight]) -> Self {
        let reduced = reduce_output(with_item, weights);
        Self { weight: weighted_ratio_outputs(base, &reduced, weights), details: compute_stat_details(base, with_item, weights) }
    }

    pub fn score_percent(&self) -> Option<f64> {
        result_score_percent(&self.details)
    }
}

/// `GetResultEvaluation` for an item in `slot_name`. Megalomaniac rows (no slot) compare
/// the build with itself: Lua only adds nodes with a `recipes` field, which tree nodes
/// never have.
pub fn evaluate(calc: &dyn TradeCalc, slot_name: Option<&str>, item_text: &str, weights: &[StatWeight]) -> Evaluation {
    let base = calc.base_output();
    let Some(slot_name) = slot_name else { return Evaluation::new(base, base, weights) };
    let item = Item::new(calc.item_context(), item_text, None, false);
    Evaluation::new(base, &calc.with_item(slot_name, &item), weights)
}

/// `SortFetchResults` could not price every result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MissingConversionRates;

/// The result indices in display order. `weights` are the evaluations' weights and
/// `prices` the prices in divines, `None` when a rate is missing.
pub fn sort_results(mode: SortMode, weights: &[f64], prices: Option<&[f64]>) -> Result<Vec<usize>, MissingConversionRates> {
    let mut keyed: Vec<(usize, f64)> = match mode {
        SortMode::Weight => return Ok((0..weights.len()).collect()),
        SortMode::StatValue => weights.iter().copied().enumerate().collect(),
        // Weights spread little while prices span orders of magnitude, so the price only
        // costs a little: weight - k * log10(price).
        SortMode::StatValuePrice => {
            let prices = prices.ok_or(MissingConversionRates)?;
            weights.iter().zip(prices).map(|(w, p)| w - 0.1 * p.log10()).enumerate().collect()
        }
        SortMode::Price => prices.ok_or(MissingConversionRates)?.iter().copied().enumerate().collect(),
    };
    if mode == SortMode::Price {
        keyed.sort_by(|a, b| a.1.total_cmp(&b.1));
    } else {
        keyed.sort_by(|a, b| b.1.total_cmp(&a.1));
    }
    Ok(keyed.into_iter().map(|(i, _)| i).collect())
}

/// The whisper button's text: whisper for a fixed price, otherwise search for the item.
pub fn whisper_label(item: &TradeItem, price: Option<&str>) -> String {
    let verb = if item.whisper.is_some() && item.price_type.as_deref() != Some("~b/o") { "Whisper" } else { "Search" };
    match price {
        Some(p) => format!("{verb} for {p}"),
        None => verb.to_string(),
    }
}

/// The search that finds this one listing: the weighted sum narrowed around the item's
/// (rounded) weight, and the seller's account. Returns the trade site URL.
pub fn purchase_url(last_query: &str, item: &TradeItem, realm: Option<&str>, league: &str) -> Option<String> {
    let query = purchase_query(last_query, item)?;
    let encoded = b64_gzip_encode(&query.to_string())?;
    Some(format!("{}/{encoded}", build_url(&format!("{HOST}trade2/search"), realm, league, None)))
}

/// The query part of [`purchase_url`].
pub fn purchase_query(last_query: &str, item: &TradeItem) -> Option<Json> {
    let mut exact: Json = serde_json::from_str(last_query).ok()?;
    let query = exact.get_mut("query")?;
    if let Some(group) = query.pointer_mut("/stats/0").filter(|g| g["type"] == "weight") {
        // The site sums float weights but only reports whole numbers.
        group["value"] = json!({ "min": lua_floor_1(item.weight) - 1.0, "max": lua_round_1(item.weight) + 1.0 });
    }
    let filters = query.as_object_mut()?.entry("filters").or_insert_with(|| json!({}));
    let trade = filters.as_object_mut()?.entry("trade_filters").or_insert_with(|| json!({ "filters": {} }));
    let trade_filters = trade.as_object_mut()?.entry("filters").or_insert_with(|| json!({}));
    trade_filters.as_object_mut()?.insert("account".into(), json!({ "input": item.trader }));
    Some(query.take())
}

/// `floor(val, 1)`.
fn lua_floor_1(v: f64) -> f64 {
    (v * 10.0 + 0.0001).floor() / 10.0
}

/// `round(val, 1)`.
fn lua_round_1(v: f64) -> f64 {
    (v * 10.0 + 0.5).floor() / 10.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(weight: f64) -> TradeItem {
        TradeItem { trader: Some("ExampleAccount".into()), weight, price_type: Some("~b/o".into()), ..Default::default() }
    }

    // "purchase search filters" of spec/System/TestTradeQuery_spec.lua.
    #[test]
    fn purchase_query_keeps_group_semantics() {
        for group in [json!({ "type": "and", "filters": [] }), json!({ "type": "count", "value": { "min": 1 }, "filters": [] }), json!({ "type": "weight", "value": { "min": 10 }, "filters": [] })] {
            let last = json!({ "query": { "stats": [group.clone()] } }).to_string();
            let query = purchase_query(&last, &item(100.0)).unwrap();
            if group["type"] == "weight" {
                assert_eq!(query["stats"][0]["value"], json!({ "min": 99.0, "max": 101.0 }));
            } else {
                assert_eq!(query["stats"][0], group);
            }
            assert_eq!(query["filters"]["trade_filters"]["filters"]["account"], json!({ "input": "ExampleAccount" }));
        }
        assert!(purchase_url(&json!({ "query": { "stats": [] } }).to_string(), &item(1.0), Some("poe2"), "Standard").unwrap().starts_with(&format!("{HOST}trade2/search/poe2/Standard/")));
    }

    #[test]
    fn whisper_labels() {
        let mut i = item(1.0);
        assert_eq!(whisper_label(&i, Some("5 chaos")), "Search for 5 chaos");
        i.whisper = Some("@x hi".into());
        i.price_type = Some("~price".into());
        assert_eq!(whisper_label(&i, None), "Whisper");
    }

    #[test]
    fn sorting() {
        let weights = [1.0, 3.0, 2.0];
        assert_eq!(sort_results(SortMode::Weight, &weights, None), Ok(vec![0, 1, 2]));
        assert_eq!(sort_results(SortMode::StatValue, &weights, None), Ok(vec![1, 2, 0]));
        assert_eq!(sort_results(SortMode::Price, &weights, None), Err(MissingConversionRates));
        assert_eq!(sort_results(SortMode::Price, &weights, Some(&[5.0, 1.0, 3.0])), Ok(vec![1, 2, 0]));
        // Scores 1, 2.7 and 2.2.
        assert_eq!(sort_results(SortMode::StatValuePrice, &weights, Some(&[1.0, 1000.0, 0.01])), Ok(vec![1, 2, 0]));
    }
}
