//! `Classes/TradeQueryRequests.lua`: searches and item fetches against the official trade
//! API, paced by the [`RateLimiter`].
//!
//! The Lua queues callbacks and drains the queue each frame; here every call blocks until
//! its answer is in, so a [`TradeRequests`] belongs on a worker thread. Waiting for the
//! rate limiter sleeps on its [`Clock`].

mod item_text;
pub mod url;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::{Value as Json, json};

pub use self::item_text::{escape_ggg_string, item_text, parse_fetch_response};
use self::url::{HOST, b64_gzip_decode, build_url, parse_search_url};
use crate::generator::integral_numbers;
use crate::rate_limiter::{BLOCKED_UNTIL_LIMITS_KNOWN, RateLimiter, parse_header};
use crate::transport::{Clock, HttpRequest, HttpResponse, Transport};

pub const NO_MATCHES: &str = "No Matching Results Found";
/// Each repeat of a clipped search moves the minimum weight past another 10k items.
const MAX_SEARCHES: usize = 5;
/// The trade site's search result cap.
const RESULT_CAP: f64 = 10000.0;
const FETCH_BLOCK: usize = 10;

/// A fetched listing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TradeItem {
    pub amount: Option<f64>,
    pub currency: Option<String>,
    /// `~b/o`, `~price`, ...
    pub price_type: Option<String>,
    pub item_string: String,
    pub whisper: Option<String>,
    pub trader: Option<String>,
    /// The weighted sum the trade site computed, from the first pseudo mod.
    pub weight: f64,
    pub id: String,
}

/// The `api/trade2/search` response.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchResponse {
    pub id: Option<String>,
    pub total: f64,
    pub result: Vec<String>,
}

/// What the requests report while they wait.
#[derive(Clone, Debug, PartialEq)]
pub enum Notice {
    /// Seconds until the next request (`onRateLimit`).
    RateLimited(i64),
    /// A search got an id, so it can be linked (`callbackQueryId`).
    QueryId(String),
    /// The token was rejected (`main.api:ResetDetails()`).
    AuthInvalid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Search,
    Fetch,
}

impl Kind {
    fn policy(self) -> &'static str {
        RateLimiter::policy_name(if self == Kind::Search { "search" } else { "fetch" }).expect("known policy")
    }
}

pub struct TradeRequests {
    transport: Box<dyn Transport>,
    clock: Box<dyn Clock>,
    pub limiter: RateLimiter,
    /// Items fetched per search: 10 per page.
    pub max_fetch_per_search: usize,
    /// The OAuth access token.
    pub token: Option<String>,
    notify: Box<dyn FnMut(Notice) + Send>,
    cancel: Arc<AtomicBool>,
}

impl TradeRequests {
    pub fn new(transport: Box<dyn Transport>, clock: Box<dyn Clock>) -> Self {
        Self {
            transport,
            clock,
            limiter: RateLimiter::new(),
            max_fetch_per_search: 10,
            token: None,
            notify: Box::new(|_| {}),
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn transport(&mut self) -> &mut dyn Transport {
        self.transport.as_mut()
    }

    pub fn on_notice(&mut self, notify: impl FnMut(Notice) + Send + 'static) {
        self.notify = Box::new(notify);
    }

    /// Set to stop waiting for the rate limiter; the waiting request then fails.
    pub fn cancel_flag(&self) -> Arc<AtomicBool> {
        self.cancel.clone()
    }

    /// One rate-limited request (`ProcessQueue`): waits for the policy, and retries a 429
    /// with exponential backoff.
    fn request(&mut self, kind: Kind, url: &str, body: Option<&str>) -> HttpResponse {
        let policy = kind.policy();
        let mut attempts = 0u32;
        let mut retry_time: Option<i64> = None;
        loop {
            if self.cancel.load(Ordering::Relaxed) {
                return HttpResponse { error: Some("Cancelled".into()), ..Default::default() };
            }
            let now = self.clock.now();
            let next = self.limiter.next_request_time(policy, now);
            if next - now > 1 && next != BLOCKED_UNTIL_LIMITS_KNOWN {
                (self.notify)(Notice::RateLimited(next - now));
            }
            let wait_until = next.max(retry_time.unwrap_or(now));
            if now < wait_until {
                self.clock.sleep(1);
                continue;
            }
            let id = self.limiter.insert_request(policy, None, now);
            let response = self.transport.send(&self.http_request(url, body));
            self.limiter.finish_request(policy, id);
            self.limiter.update_from_header(&response.header, policy, self.clock.now());
            if response.status() == Some(429) {
                attempts += 1;
                let retry_after = parse_header(&response.header).get("retry-after").and_then(|v| v.trim().parse::<i64>().ok()).unwrap_or(0);
                let backoff = 2i64.pow(attempts.min(6)).min(60).max(retry_after);
                retry_time = Some(self.clock.now() + backoff);
                (self.notify)(Notice::RateLimited(backoff));
                continue;
            }
            let mut response = response;
            if response.error.as_deref() == Some("Response code: 401") && response.body.contains("invalid_token") {
                response.error = Some("Response code: 401\nAuthorization is invalid. Please Re-Log and reset".into());
                (self.notify)(Notice::AuthInvalid);
            }
            return response;
        }
    }

    fn http_request(&self, url: &str, body: Option<&str>) -> HttpRequest {
        let mut headers = vec![("Content-Type".to_string(), "application/json".to_string())];
        if let Some(token) = &self.token {
            headers.push(("Authorization".into(), format!("Bearer {token}")));
        }
        HttpRequest { url: url.to_string(), body: body.map(str::to_string), headers }
    }

    /// `PerformSearch`: the error comes with the response when there was one.
    pub fn perform_search(&mut self, realm: Option<&str>, league: &str, query: &str) -> Result<SearchResponse, (Option<SearchResponse>, String)> {
        let url = build_url(&format!("{HOST}api/trade2/search"), realm, league, None);
        let response = self.request(Kind::Search, &url, Some(query));
        parse_search_response(&response.body, response.error.as_deref())
    }

    /// `FetchResults`: the first `max_fetch_per_search` listings, ten per request.
    pub fn fetch_results(&mut self, hashes: &[String], query_id: &str) -> Result<Vec<TradeItem>, String> {
        let count = hashes.len().min(self.max_fetch_per_search);
        let mut items = Vec::new();
        for block in hashes[..count].chunks(FETCH_BLOCK) {
            let url = format!("{HOST}api/trade2/fetch/{}?query={query_id}", block.join(","));
            let response = self.request(Kind::Fetch, &url, None);
            if let Some(error) = &response.error {
                return Err(error.clone());
            }
            items.extend(parse_fetch_response(&response.body, None)?);
        }
        Ok(items)
    }

    /// `SearchWithQuery`.
    pub fn search_with_query(&mut self, realm: Option<&str>, league: &str, query: &str) -> Result<Vec<TradeItem>, String> {
        let response = self.perform_search(realm, league, query);
        if let Ok(SearchResponse { id: Some(id), .. }) | Err((Some(SearchResponse { id: Some(id), .. }), _)) = &response {
            (self.notify)(Notice::QueryId(id.clone()));
        }
        let response = response.map_err(|(_, e)| e)?;
        self.fetch_results(&response.result, response.id.as_deref().unwrap_or(""))
    }

    /// `SearchWithQueryWeightAdjusted`: a generated search, repeated with a higher minimum
    /// weight while it is clipped at 10k results, or a lower one while it finds too few.
    /// Returns the items and the final query.
    pub fn search_with_query_weight_adjusted(&mut self, realm: Option<&str>, league: &str, query: &str) -> (Result<Vec<TradeItem>, String>, String) {
        let mut query = query.to_string();
        let result = self.weight_adjusted(realm, league, &mut query);
        (result, query)
    }

    fn weight_adjusted(&mut self, realm: Option<&str>, league: &str, query: &mut String) -> Result<Vec<TradeItem>, String> {
        let max_fetch = self.max_fetch_per_search as f64;
        let mut previous: Option<(String, Vec<String>, Vec<TradeItem>)> = None;
        let mut searches = 0;
        loop {
            let response = self.perform_search(realm, league, query);
            searches += 1;
            let (response, error) = match response {
                Ok(r) => (Some(r), None),
                Err((r, e)) => (r, Some(e)),
            };
            if let Some(id) = response.as_ref().and_then(|r| r.id.clone()) {
                (self.notify)(Notice::QueryId(id));
            }
            let response = match (response, error) {
                (Some(r), None) => r,
                (Some(r), Some(e)) if e == NO_MATCHES && searches < MAX_SEARCHES => r,
                (_, e) => return Err(e.unwrap_or_default()),
            };
            let id = response.id.clone().unwrap_or_default();
            if (response.total > max_fetch && response.total < RESULT_CAP) || searches >= MAX_SEARCHES {
                let mut items = self.fetch_results(&response.result, &id)?;
                let Some((previous_id, previous_ids, previous_items)) = previous.filter(|_| max_fetch > response.total) else { return Ok(items) };
                // Too few items in the last search: fill up from the previous one.
                let mut fetched: Vec<String> = Vec::new();
                for item in &items {
                    if !fetched.contains(&item.id) {
                        fetched.push(item.id.clone());
                    }
                }
                for item in previous_items {
                    if items.len() >= self.max_fetch_per_search {
                        break;
                    }
                    if !fetched.contains(&item.id) {
                        fetched.push(item.id.clone());
                        items.push(item);
                    }
                }
                let fill = self.max_fetch_per_search.saturating_sub(items.len());
                if fill > 0 {
                    let unfetched: Vec<String> = previous_ids.into_iter().filter(|i| !fetched.contains(i)).take(fill).collect();
                    items.extend(self.fetch_results(&unfetched, &previous_id)?);
                }
                return Ok(items);
            }
            if response.total < max_fetch {
                set_min_weight(query, |min| min / 2.0);
                continue;
            }
            let first: Vec<String> = response.result.iter().take(FETCH_BLOCK).cloned().collect();
            let items = self.fetch_results(&first, &id)?;
            let highest = items.first().map_or(0.0, |i| i.weight);
            set_min_weight(query, |min| (highest + min) / 2.0);
            previous = Some((id, response.result, items));
        }
    }

    /// `SearchWithURL`: runs a pasted search. Searches with a weighted group are sorted by
    /// it, with that group moved first as purchase links expect; the user's bounds are left
    /// alone. Returns the items and the query that ran.
    pub fn search_with_url(&mut self, url: &str) -> (Result<Vec<TradeItem>, String>, Option<String>) {
        let (search, query) = match prepare_url_search(url) {
            Ok(v) => v,
            Err(e) => return (Err(e.to_string()), None),
        };
        let result = self.search_with_query(search.realm.as_deref(), &search.league, &query);
        (result, Some(query))
    }

    /// `FetchLeagues`: the realm's trade leagues, or Standard and Hardcore with the error.
    pub fn fetch_leagues(&mut self, realm: &str) -> (Vec<String>, Option<String>) {
        let mut request = HttpRequest { url: format!("{HOST}api/trade2/data/leagues"), ..Default::default() };
        request.headers.push(("Authorization".into(), format!("Bearer {}", self.token.as_deref().unwrap_or(""))));
        let response = self.transport.send(&request);
        if let Some(error) = response.error {
            return (vec!["Standard".into(), "Hardcore".into()], Some(error));
        }
        parse_leagues(&response.body, realm)
    }

    /// A plain GET outside the rate limiter (static data, currency exchange).
    pub fn get(&mut self, url: &str) -> Result<String, String> {
        let response = self.transport.send(&HttpRequest { url: url.to_string(), ..Default::default() });
        match response.error {
            Some(e) => Err(e),
            None => Ok(response.body),
        }
    }
}

/// The search response and its error, as `PerformSearch` hands them on.
pub fn parse_search_response(body: &str, transport_error: Option<&str>) -> Result<SearchResponse, (Option<SearchResponse>, String)> {
    if let Some(e) = transport_error.filter(|e| !e.contains("Response code: 400")) {
        return Err((None, e.to_string()));
    }
    let Ok(json) = serde_json::from_str::<Json>(body) else { return Err((None, "Failed to Get Trade response".into())) };
    let response = SearchResponse {
        id: json["id"].as_str().map(str::to_string),
        total: json["total"].as_f64().unwrap_or(0.0),
        result: json["result"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(str::to_string)).collect(),
    };
    if response.result.is_empty() {
        let error = &json["error"];
        let message = if error.is_null() {
            NO_MATCHES.to_string()
        } else {
            match (error.get("code"), error["message"].as_str()) {
                (Some(code), Some(message)) if !code.is_null() => {
                    if message.contains("Logging in will increase this limit") {
                        "Authorization is invalid. Please Re-Log and reset".to_string()
                    } else {
                        format!("[ {}: {message} ]", json_text(code))
                    }
                }
                _ => "Encountered unknown error, check console for details.".to_string(),
            }
        };
        return Err((Some(response), message));
    }
    match transport_error {
        Some(e) => Err((Some(response), e.to_string())),
        None => Ok(response),
    }
}

/// The parts of a pasted URL and the query to POST for it.
pub fn prepare_url_search(url: &str) -> Result<(url::SearchUrl, String), &'static str> {
    let search = parse_search_url(url)?;
    let text = b64_gzip_decode(&search.query).ok_or("URL is malformed")?;
    let mut decoded: Json = serde_json::from_str(&text).map_err(|_| "URL is malformed")?;
    let stats = decoded.get_mut("stats").and_then(Json::as_array_mut).filter(|s| s.first().is_some_and(Json::is_object)).ok_or("URL is malformed")?;
    if stats.iter().any(|g| !g.is_object() || !g["type"].is_string()) {
        return Err("URL is malformed");
    }
    let weight_group = stats.iter().position(|g| g["type"] == "weight");
    let sort = match weight_group {
        Some(i) => {
            stats.swap(0, i);
            json!({ "statgroup.0": "desc" })
        }
        None => json!({ "price": "asc" }),
    };
    let query = json!({ "query": decoded, "sort": sort }).to_string();
    Ok((search, query))
}

fn parse_leagues(body: &str, realm: &str) -> (Vec<String>, Option<String>) {
    let Ok(json) = serde_json::from_str::<Json>(body) else { return (Vec::new(), Some("Failed to parse trade leagues JSON".into())) };
    let error = json.get("error").map(json_text);
    let leagues = json["result"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|l| l["realm"].as_str() == Some(realm))
        .filter_map(|l| l["id"].as_str().map(str::to_string))
        .collect();
    (leagues, error)
}

/// `queryJson.query.stats[1].value.min = f(min or 0)`.
fn set_min_weight(query: &mut String, f: impl FnOnce(f64) -> f64) {
    let Ok(mut json) = serde_json::from_str::<Json>(query) else { return };
    let Some(group) = json.pointer_mut("/query/stats/0").and_then(Json::as_object_mut) else { return };
    let value = group.entry("value").or_insert_with(|| json!({ "min": 0 }));
    if !value.is_object() {
        *value = json!({ "min": 0 });
    }
    let min = value["min"].as_f64().unwrap_or(0.0);
    value["min"] = json!(f(min));
    integral_numbers(&mut json);
    *query = json.to_string();
}

fn json_text(v: &Json) -> String {
    match v {
        Json::String(s) => s.clone(),
        Json::Number(n) => n.as_f64().map(pob_core::lua_fmt::num_to_string).unwrap_or_else(|| n.to_string()),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests;
