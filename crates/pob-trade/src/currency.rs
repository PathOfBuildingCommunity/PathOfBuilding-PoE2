//! Currency values (`TradeQuery:PullCXData`, `ConvertCurrencyToDivs`,
//! `GetTotalPriceString`): the currency exchange's rates turned into divine values per
//! league.

use std::collections::BTreeMap;

use pob_core::lua_fmt::num_to_string;
use serde_json::Value as Json;

pub const STATIC_URL: &str = "https://www.pathofexile.com/api/trade2/data/static";
const CX_URL: &str = "https://web.poecdn.com/api/currency-exchange";
const DIVINE: &str = "Metadata/Items/Currency/CurrencyModValues";
const CHAOS: &str = "Metadata/Items/Currency/CurrencyRerollRare";
/// Rates are refetched at most this often.
pub const REFRESH_SECONDS: i64 = 61 * 60;

/// Currency short id (`divine`, `chaos`, ...) -> value in divine orbs.
pub type Rates = BTreeMap<String, f64>;

/// The currency exchange URL of the hour before `now`.
pub fn cx_url(realm: &str, now: i64) -> String {
    let mut url = CX_URL.to_string();
    if realm != "pc" {
        url.push('/');
        url.push_str(realm);
    }
    let hour = 60 * 60;
    format!("{url}/{}", (now.div_euclid(hour) - 1) * hour)
}

/// Rates per league from the static trade data (short ids by name) and a currency
/// exchange response.
pub fn process_cx(static_body: &str, cx_body: &str, currency_names: &BTreeMap<String, String>) -> Result<BTreeMap<String, Rates>, String> {
    let static_data: Json = serde_json::from_str(static_body).map_err(|_| "Could not decode static trade data".to_string())?;
    let cx: Json = serde_json::from_str(cx_body).map_err(|_| "Malformed CX API response".to_string())?;
    if let Some(message) = cx.get("error").map(|e| e["message"].as_str().unwrap_or("").to_string()) {
        return Err(format!("CX error: {message}"));
    }
    let ids_by_name: BTreeMap<&str, &str> = currency_names.iter().map(|(id, name)| (name.as_str(), id.as_str())).collect();
    // Not every bulk trade item is exported as currency.
    let short_names: BTreeMap<&str, &str> = static_data["result"][0]["entries"]
        .as_array()
        .ok_or("Failed to process CX response")?
        .iter()
        .filter(|e| e["id"] != "sep")
        .filter_map(|e| Some((*ids_by_name.get(e["text"].as_str()?)?, e["id"].as_str()?)))
        .collect();

    struct Quote<'a> {
        currency: &'a str,
        price: f64,
        stock: f64,
    }
    let is_general = |id: &str| id == DIVINE || id == CHAOS;
    let mut leagues: BTreeMap<String, BTreeMap<&str, Quote>> = BTreeMap::new();
    for market in cx["markets"].as_array().ok_or("Failed to process CX response")? {
        let league = leagues.entry(market["league"].as_str().unwrap_or("").to_string()).or_default();
        let (Some(mut from), Some(mut to)) = (market["market_pair"][0].as_str(), market["market_pair"][1].as_str()) else { continue };
        // Every currency is priced in chaos or divines.
        if is_general(from) && to != DIVINE {
            std::mem::swap(&mut from, &mut to);
        }
        let ratio = |id: &str| market["lowest_ratio"][id].as_f64().unwrap_or(0.0);
        let (Some(&from_short), Some(&to_short)) = (short_names.get(from), short_names.get(to)) else { continue };
        if !is_general(to) || ratio(from) == 0.0 {
            continue;
        }
        let quote = Quote { currency: to_short, price: ratio(to) / ratio(from), stock: market["highest_stock"][from].as_f64().unwrap_or(0.0) };
        // Only the most traded quote is kept.
        if league.get(from_short).is_none_or(|q| q.stock < quote.stock) {
            league.insert(from_short, quote);
        }
    }

    let mut out = BTreeMap::new();
    for (name, quotes) in leagues {
        let mut rates = Rates::new();
        for (from, quote) in &quotes {
            if quote.currency == "divine" {
                rates.insert(from.to_string(), quote.price);
            } else if let Some(divine) = quotes.get(quote.currency).filter(|d| d.currency == "divine") {
                rates.insert(from.to_string(), divine.price * quote.price);
            }
        }
        if rates.is_empty() {
            continue;
        }
        rates.insert("divine".into(), 1.0);
        out.insert(name, rates);
    }
    Ok(out)
}

/// `ConvertCurrencyToDivs`.
pub fn to_divines(rates: Option<&Rates>, currency: &str, amount: f64) -> Option<f64> {
    rates?.get(currency).map(|r| amount * r)
}

/// `GetTotalPriceString`: the summed price per currency, most valuable currency first
/// (by name when a rate is missing).
pub fn total_price_string(prices: &[(String, f64)], rates: Option<&Rates>) -> String {
    let mut sums: Vec<(String, f64)> = Vec::new();
    for (currency, amount) in prices {
        match sums.iter_mut().find(|(c, _)| c == currency) {
            Some((_, sum)) => *sum += amount,
            None => sums.push((currency.clone(), *amount)),
        }
    }
    let empty = Rates::new();
    let rates = rates.unwrap_or(&empty);
    let before = |a: &str, b: &str| match (rates.get(a), rates.get(b)) {
        (Some(x), Some(y)) => x > y,
        _ => a > b,
    };
    // An insertion sort keeps the Lua comparator, which is not a total order when only
    // some currencies have rates.
    for i in 1..sums.len() {
        let mut j = i;
        while j > 0 && before(&sums[j].0, &sums[j - 1].0) {
            sums.swap(j, j - 1);
            j -= 1;
        }
    }
    sums.iter().map(|(c, v)| format!("{} {c}", num_to_string(*v))).collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const EXALT: &str = "Metadata/Items/Currency/CurrencyAddModToRare";
    const ALCH: &str = "Metadata/Items/Currency/CurrencyUpgradeToRare";

    fn names() -> BTreeMap<String, String> {
        [(DIVINE, "Divine Orb"), (CHAOS, "Chaos Orb"), (EXALT, "Exalted Orb"), (ALCH, "Orb of Alchemy")].iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    fn static_body() -> String {
        json!({ "result": [{ "entries": [
            { "id": "sep", "text": "" },
            { "id": "divine", "text": "Divine Orb" },
            { "id": "chaos", "text": "Chaos Orb" },
            { "id": "exalted", "text": "Exalted Orb" },
            { "id": "alch", "text": "Orb of Alchemy" },
        ] }] })
        .to_string()
    }

    fn market(from: &str, to: &str, ratios: (f64, f64), stock: f64) -> Json {
        json!({ "league": "Standard", "market_pair": [from, to], "lowest_ratio": { from: ratios.0, to: ratios.1 }, "highest_stock": { from: stock, to: stock } })
    }

    fn rates(markets: Vec<Json>) -> Result<BTreeMap<String, Rates>, String> {
        process_cx(&static_body(), &json!({ "markets": markets }).to_string(), &names())
    }

    // spec/System/TestTradeQueryCurrency_spec.lua
    #[test]
    fn converts_chained_markets() {
        let out = rates(vec![market(EXALT, DIVINE, (10.0, 1.0), 100.0), market(CHAOS, DIVINE, (200.0, 1.0), 500.0), market(ALCH, CHAOS, (5.0, 1.0), 1000.0)]).unwrap();
        let standard = &out["Standard"];
        assert_eq!(standard["divine"], 1.0);
        assert_eq!(standard["exalted"], 0.1);
        assert_eq!(standard["chaos"], 0.005);
        assert_eq!(standard["alch"], 0.001);
    }

    #[test]
    fn keeps_the_highest_stock_quote() {
        let out = rates(vec![market(EXALT, DIVINE, (10.0, 1.0), 50.0), market(EXALT, DIVINE, (5.0, 1.0), 200.0)]).unwrap();
        assert_eq!(out["Standard"]["exalted"], 0.2);
    }

    #[test]
    fn skips_zero_ratios() {
        assert!(!rates(vec![market(EXALT, DIVINE, (0.0, 1.0), 100.0)]).unwrap().contains_key("Standard"));
    }

    #[test]
    fn api_errors() {
        assert_eq!(process_cx(&static_body(), r#"{"error":{"message":"kaput"}}"#, &names()), Err("CX error: kaput".to_string()));
        assert_eq!(process_cx(&static_body(), "<html>", &names()), Err("Malformed CX API response".to_string()));
    }

    #[test]
    fn urls_and_conversion() {
        assert_eq!(cx_url("poe2", 7200 + 5), format!("{CX_URL}/poe2/3600"));
        assert_eq!(cx_url("pc", 3600), format!("{CX_URL}/0"));
        let r = Rates::from([("chaos".to_string(), 0.1)]);
        assert_eq!(to_divines(Some(&r), "chaos", 5.0), Some(0.5));
        assert_eq!(to_divines(Some(&r), "exotic", 10.0), None);
        assert_eq!(to_divines(None, "chaos", 1.0), None);
    }

    #[test]
    fn total_price() {
        let prices: Vec<(String, f64)> = [("chaos", 5.0), ("div", 10.0), ("exalted", 1.0)].iter().map(|(c, a)| (c.to_string(), *a)).collect();
        assert_eq!(total_price_string(&prices, None), "1 exalted, 10 div, 5 chaos");
        let r: Rates = [("chaos", 0.1), ("exalted", 0.05), ("div", 1.0), ("mirror", 700.0)].iter().map(|(c, v)| (c.to_string(), *v)).collect();
        assert_eq!(total_price_string(&prices, Some(&r)), "10 div, 5 chaos, 1 exalted");
        let partial: Rates = [("chaos", 0.1), ("exalted", 0.05)].iter().map(|(c, v)| (c.to_string(), *v)).collect();
        total_price_string(&prices, Some(&partial));
        let summed = vec![("chaos".to_string(), 2.0), ("chaos".to_string(), 3.5)];
        assert_eq!(total_price_string(&summed, None), "5.5 chaos");
    }
}
