//! spec/System/TestTradeQueryRequests_spec.lua, against a scripted transport and clock.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use super::url::b64_gzip_encode;
use super::*;

const START: i64 = 1_000;

#[derive(Clone, Default)]
struct Script {
    responses: Arc<Mutex<VecDeque<HttpResponse>>>,
    sent: Arc<Mutex<Vec<HttpRequest>>>,
}

impl Transport for Script {
    fn send(&mut self, request: &HttpRequest) -> HttpResponse {
        self.sent.lock().unwrap().push(request.clone());
        self.responses.lock().unwrap().pop_front().expect("an unexpected request")
    }
}

#[derive(Clone)]
struct FakeClock(Arc<Mutex<i64>>);

impl Clock for FakeClock {
    fn now(&self) -> i64 {
        *self.0.lock().unwrap()
    }

    fn sleep(&self, seconds: i64) {
        *self.0.lock().unwrap() += seconds;
    }
}

fn ok(body: &str) -> HttpResponse {
    HttpResponse { header: "HTTP/1.1 200 OK".into(), body: body.into(), error: None }
}

fn search(total: usize, ids: &[&str]) -> HttpResponse {
    ok(&json!({ "id": "searchId", "total": total, "result": ids }).to_string())
}

fn fetch(ids: &[&str], weight: f64) -> HttpResponse {
    let result: Vec<Json> = ids
        .iter()
        .map(|id| json!({ "id": id, "listing": { "price": { "amount": 1, "currency": "chaos" }, "account": { "name": "a" } }, "item": { "rarity": "Rare", "typeLine": "Gold Ring", "pseudoMods": [format!("Sum: {weight}")] } }))
        .collect();
    ok(&json!({ "result": result }).to_string())
}

fn requests(responses: Vec<HttpResponse>) -> (TradeRequests, Script, FakeClock, Arc<Mutex<Vec<Notice>>>) {
    let script = Script { responses: Arc::new(Mutex::new(responses.into())), ..Default::default() };
    let clock = FakeClock(Arc::new(Mutex::new(START)));
    let mut r = TradeRequests::new(Box::new(script.clone()), Box::new(clock.clone()));
    let notices = Arc::new(Mutex::new(Vec::new()));
    let sink = notices.clone();
    r.on_notice(move |n| sink.lock().unwrap().push(n));
    (r, script, clock, notices)
}

fn ids(n: usize) -> Vec<String> {
    (1..=n).map(|i| format!("item{i}")).collect()
}

#[test]
fn passes_401_errors_on() {
    let body = r#"{"error":"invalid_token","error_description":"The access token provided is invalid or has expired"}"#;
    let header = "HTTP/1.1 401 Unauthorized\nContent-Type: application/json\nWWW-Authenticate: Bearer realm=\"pathofexile:production\", error=\"invalid_token\"";
    let (mut r, _, _, notices) = requests(vec![HttpResponse { header: header.into(), body: body.into(), error: Some("Response code: 401".into()) }]);
    let result = r.search_with_query(Some("poe2"), "Standard", "{}");
    assert!(result.unwrap_err().contains("Response code: 401"));
    assert_eq!(*notices.lock().unwrap(), vec![Notice::AuthInvalid]);
}

#[test]
fn retries_429_with_exponential_backoff() {
    let limited = || HttpResponse { header: "HTTP/1.1 429 Too Many Requests".into(), body: String::new(), error: Some("Response code: 429".into()) };
    let mut responses: Vec<HttpResponse> = (0..7).map(|_| limited()).collect();
    responses.push(search(1, &["item1"]));
    let (mut r, script, clock, notices) = requests(responses);
    let result = r.perform_search(Some("poe2"), "Standard", "{}");
    assert_eq!(result.unwrap().result, vec!["item1".to_string()]);
    assert_eq!(script.sent.lock().unwrap().len(), 8);
    let backoffs: Vec<i64> = notices.lock().unwrap().iter().filter_map(|n| if let Notice::RateLimited(s) = n { Some(*s) } else { None }).collect();
    // 2, 4, .. 64 capped to 60, as reported right after each 429.
    for expected in [2, 4, 8, 16, 32, 60, 60] {
        assert!(backoffs.contains(&expected), "{expected} in {backoffs:?}");
    }
    assert_eq!(clock.now(), START + 2 + 4 + 8 + 16 + 32 + 60 + 60);
}

#[test]
fn honours_retry_after_when_longer() {
    let limited = HttpResponse { header: "HTTP/1.1 429 Too Many Requests\nretry-after: 30".into(), body: String::new(), error: Some("Response code: 429".into()) };
    let (mut r, _, clock, _) = requests(vec![limited, search(1, &["item1"])]);
    r.perform_search(None, "Standard", "{}").unwrap();
    assert_eq!(clock.now(), START + 30);
}

#[test]
fn weight_adjusted_search_stops_after_five_searches() {
    let all = ids(11);
    let all_refs: Vec<&str> = all.iter().map(String::as_str).collect();
    let mut responses = Vec::new();
    for _ in 0..4 {
        responses.push(search(10000, &["item1"]));
        responses.push(fetch(&["item1"], 100.0));
    }
    responses.push(search(11, &all_refs));
    responses.push(fetch(&all_refs[..10], 50.0));
    let (mut r, script, _, _) = requests(responses);
    let query = r#"{"query":{"stats":[{"value":{"min":0}}]}}"#;
    let (items, final_query) = r.search_with_query_weight_adjusted(None, "league", query);
    assert_eq!(items.unwrap().len(), 10);
    let searches = script.sent.lock().unwrap().iter().filter(|s| s.url.contains("/search/")).count();
    assert_eq!(searches, 5);
    // Each clipped search moves the minimum halfway to the best item's weight.
    let min = serde_json::from_str::<Json>(&final_query).unwrap()["query"]["stats"][0]["value"]["min"].as_f64().unwrap();
    assert_eq!(min, 93.75);
}

#[test]
fn weight_adjusted_search_lowers_the_minimum_when_too_few_match() {
    let (mut r, _, _, _) = requests(vec![search(3, &["a", "b", "c"]), search(12, &["a", "b"]), fetch(&["a", "b"], 10.0)]);
    let (items, query) = r.search_with_query_weight_adjusted(None, "league", r#"{"query":{"stats":[{"type":"weight","value":{"min":80}}]}}"#);
    assert_eq!(items.unwrap().len(), 2);
    assert!(query.contains("\"min\":40"));
}

#[test]
fn weight_adjusted_search_fills_from_the_previous_search() {
    // Only the last allowed search can come back short of the fetch count.
    let mut responses = Vec::new();
    for _ in 0..4 {
        responses.push(search(10000, &["a", "b", "c", "d", "f", "g"]));
        responses.push(fetch(&["a", "b", "c"], 100.0));
    }
    responses.push(search(2, &["a", "e"]));
    responses.push(fetch(&["a", "e"], 120.0));
    responses.push(fetch(&["d", "f"], 90.0));
    let (mut r, script, _, _) = requests(responses);
    r.max_fetch_per_search = 6;
    let (items, _) = r.search_with_query_weight_adjusted(None, "league", r#"{"query":{"stats":[{"type":"weight","value":{"min":10}}]}}"#);
    let ids: Vec<String> = items.unwrap().into_iter().map(|i| i.id).collect();
    assert_eq!(ids, ["a", "e", "b", "c", "d", "f"]);
    let sent = script.sent.lock().unwrap();
    assert_eq!(sent.len(), 11);
    assert_eq!(sent[10].url, format!("{HOST}api/trade2/fetch/d,f?query=searchId"));
}

#[test]
fn fetches_up_to_max_fetch_per_search() {
    let all = ids(11);
    let refs: Vec<&str> = all.iter().map(String::as_str).collect();
    let (mut r, script, _, _) = requests(vec![fetch(&refs[..10], 1.0)]);
    let items = r.fetch_results(&all, "queryId").unwrap();
    assert_eq!(items.len(), 10);
    let sent = script.sent.lock().unwrap();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].url, format!("{HOST}api/trade2/fetch/{}?query=queryId", all[..10].join(",")));
}

fn url_for(query: &str) -> String {
    format!("{HOST}trade2/search/poe2/Standard/{}", b64_gzip_encode(query).unwrap())
}

#[test]
fn url_search_by_price_returns_its_query() {
    let decoded = r#"{"stats":[{"type":"and","filters":[{"id":"explicit.stat_3299347043","value":{"min":1}}]}]}"#;
    let (mut r, script, _, notices) = requests(vec![ok(r#"{"total":1,"result":["item1"],"id":"searchId"}"#), fetch(&["item1"], 0.0)]);
    let (items, query) = r.search_with_url(&url_for(decoded));
    assert_eq!(items.unwrap()[0].id, "item1");
    let query: Json = serde_json::from_str(&query.unwrap()).unwrap();
    assert_eq!(query, json!({ "query": serde_json::from_str::<Json>(decoded).unwrap(), "sort": { "price": "asc" } }));
    let sent = script.sent.lock().unwrap();
    assert_eq!(sent[0].url, format!("{HOST}api/trade2/search/poe2/Standard"));
    assert_eq!(sent[1].url, format!("{HOST}api/trade2/fetch/item1?query=searchId"));
    assert!(notices.lock().unwrap().contains(&Notice::QueryId("searchId".into())));
}

#[test]
fn url_search_relays_errors() {
    let forbidden = HttpResponse { header: "HTTP/1.1 403 Forbidden".into(), body: String::new(), error: Some("Response code: 403".into()) };
    let (mut r, _, _, _) = requests(vec![forbidden]);
    let (items, query) = r.search_with_url(&url_for(r#"{"stats":[{"type":"and","filters":[]}]}"#));
    assert_eq!(items, Err("Response code: 403".to_string()));
    assert!(serde_json::from_str::<Json>(&query.unwrap()).unwrap()["query"].is_object());
}

#[test]
fn url_search_moves_the_weighted_group_first() {
    let (_, query) = prepare_url_search(&url_for(r#"{"stats":[{"type":"count","value":{"min":1},"filters":[]},{"type":"weight","value":{"min":10},"filters":[]}]}"#)).unwrap();
    let query: Json = serde_json::from_str(&query).unwrap();
    assert_eq!(query["sort"], json!({ "statgroup.0": "desc" }));
    assert_eq!(query["query"]["stats"][0]["type"], "weight");
    assert_eq!(query["query"]["stats"][0]["value"]["min"], 10);
    assert_eq!(query["query"]["stats"][1]["type"], "count");
}

#[test]
fn url_search_keeps_pasted_bounds() {
    for (bounds, total) in [(json!({ "min": 2000 }), 5), (json!({ "max": -50 }), 10000), (Json::Null, 10000), (json!({ "min": 100, "max": 200 }), 10)] {
        let mut group = json!({ "type": "weight", "filters": [{ "id": "explicit.stat_3299347043", "value": { "weight": 1 } }] });
        if !bounds.is_null() {
            group["value"] = bounds;
        }
        let supplied = json!({ "stats": [group] });
        let (mut r, script, _, _) = requests(vec![ok(&json!({ "total": total, "result": ["item1"], "id": "searchId" }).to_string()), fetch(&["item1"], 1.0)]);
        let (items, query) = r.search_with_url(&url_for(&supplied.to_string()));
        assert_eq!(items.unwrap().len(), 1);
        assert_eq!(serde_json::from_str::<Json>(&query.unwrap()).unwrap(), json!({ "query": supplied, "sort": { "statgroup.0": "desc" } }));
        assert_eq!(script.sent.lock().unwrap().len(), 2, "searched once");
    }
}

#[test]
fn url_search_reports_no_matches() {
    let (mut r, _, _, _) = requests(vec![ok(r#"{"total":0,"result":[],"id":"emptySearch"}"#)]);
    let (items, query) = r.search_with_url(&url_for(r#"{"stats":[{"type":"weight","value":{"min":2000},"filters":[]}]}"#));
    assert_eq!(items, Err(NO_MATCHES.to_string()));
    assert_eq!(serde_json::from_str::<Json>(&query.unwrap()).unwrap()["query"]["stats"][0]["value"]["min"], 2000);
}

#[test]
fn url_search_rejects_malformed_queries() {
    for malformed in [r#"{"stats":[]}"#, r#"{"stats":[{"type":"and"},false]}"#, r#"{"stats":[{}]}"#, "42", "not JSON"] {
        let (mut r, script, _, _) = requests(Vec::new());
        assert_eq!(r.search_with_url(&url_for(malformed)).0, Err("URL is malformed".to_string()), "{malformed}");
        assert!(script.sent.lock().unwrap().is_empty());
    }
    let (mut r, _, _, _) = requests(Vec::new());
    assert_eq!(r.search_with_url(&format!("{HOST}trade2/search/poe2/Standard/%%%")).0, Err("URL is malformed".to_string()));
    assert_eq!(r.search_with_url("https://example.com/").0, Err("Invalid URL".to_string()));
}

#[test]
fn search_errors() {
    assert_eq!(parse_search_response("nope", None), Err((None, "Failed to Get Trade response".into())));
    let err = parse_search_response(r#"{"error":{"code":2,"message":"Invalid query"}}"#, Some("Response code: 400")).unwrap_err();
    assert_eq!(err.1, "[ 2: Invalid query ]");
    let err = parse_search_response(r#"{"error":{"code":3,"message":"Rate limit exceeded; Logging in will increase this limit"}}"#, None).unwrap_err();
    assert_eq!(err.1, "Authorization is invalid. Please Re-Log and reset");
    let err = parse_search_response(r#"{"error":{"message":"?"}}"#, None).unwrap_err();
    assert_eq!(err.1, "Encountered unknown error, check console for details.");
    assert_eq!(parse_search_response("", Some("Response code: 503")), Err((None, "Response code: 503".into())));
}

#[test]
fn leagues_for_the_realm() {
    let body = r#"{"result":[{"id":"Standard","realm":"poe2"},{"id":"Hardcore","realm":"poe2"},{"id":"Settlers","realm":"pc"}]}"#;
    let (mut r, _, _, _) = requests(vec![ok(body)]);
    assert_eq!(r.fetch_leagues("poe2"), (vec!["Standard".to_string(), "Hardcore".to_string()], None));
    let down = HttpResponse { error: Some("Response code: 500".into()), ..Default::default() };
    let (mut r, _, _, _) = requests(vec![down]);
    assert_eq!(r.fetch_leagues("poe2").0, ["Standard", "Hardcore"]);
}
