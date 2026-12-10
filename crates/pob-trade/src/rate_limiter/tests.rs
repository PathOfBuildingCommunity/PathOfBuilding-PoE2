//! spec/System/TestTradeQueryRateLimiter_spec.lua, plus state transitions over a sequence
//! of responses.

use super::*;

const NOW: i64 = 1_700_000_000;

fn policy(window: i64, limit: i64, state: i64) -> Policy {
    Policy::from([("ip".to_string(), Rule { limits: BTreeMap::from([(window, Bucket::new(limit, 60))]), state: BTreeMap::from([(window, Bucket::new(state, 0))]) })])
}

#[test]
fn parses_basic_headers() {
    let headers = parse_header("X-Rate-Limit-Policy: test\nRetry-After: 5\nContent-Type: json");
    assert_eq!(headers["x-rate-limit-policy"], "test");
    assert_eq!(headers["retry-after"], "5");
    assert_eq!(headers["content-type"], "json");
}

#[test]
fn parses_full_policy() {
    let header = "X-Rate-Limit-Policy: trade-search-request-limit\nX-Rate-Limit-Rules: Ip,Account\nX-Rate-Limit-Ip: 8:10:60,15:60:120\nX-Rate-Limit-Ip-State: 7:10:60,14:60:120\nX-Rate-Limit-Account: 2:5:60\nX-Rate-Limit-Account-State: 1:5:60\nRetry-After: 10";
    let parsed = RateLimiter::parse_policy(header, "fallback", NOW);
    assert_eq!(parsed.name, "trade-search-request-limit");
    assert_eq!(parsed.retry_after, Some(NOW + 10));
    let ip = &parsed.rules["ip"];
    assert_eq!(ip.limits[&10].request, 8);
    assert_eq!(ip.limits[&10].timeout, 60);
    assert_eq!(ip.state[&10].request, 7);
    assert_eq!(ip.limits[&60].timeout, 120);
    assert_eq!(parsed.rules["account"].limits[&5].request, 2);
}

#[test]
fn parses_crlf_headers_and_falls_back_to_the_given_policy() {
    let header = "HTTP/1.1 200 OK\r\nX-Rate-Limit-Rules: Ip\r\nX-Rate-Limit-Ip: 5:10:60\r\nX-Rate-Limit-Ip-State: 1:10:0\r\n";
    let parsed = RateLimiter::parse_policy(header, "trade-fetch-request-limit", NOW);
    assert_eq!(parsed.name, "trade-fetch-request-limit");
    assert_eq!(parsed.rules["ip"].state[&10].request, 1);
}

#[test]
fn applies_margin_to_limits() {
    let mut limiter = RateLimiter::new();
    limiter.update_from_header("X-Rate-Limit-Policy: test\nX-Rate-Limit-Rules: Ip\nX-Rate-Limit-Ip: 5:10:60\nX-Rate-Limit-Ip-State: 4:10:60", "test", NOW);
    assert_eq!(limiter.policies["test"]["ip"].limits[&10].request, 4);
    assert_eq!(limiter.request_history["test"].max_window, Some(10));
}

#[test]
fn blocks_on_retry_after() {
    let mut limiter = RateLimiter::new();
    limiter.policies.insert("test".into(), Policy::new());
    limiter.retry_after.insert("test".into(), NOW + 10);
    assert_eq!(limiter.next_request_time("test", NOW), NOW + 10);
}

#[test]
fn blocks_on_window_limit() {
    let mut limiter = RateLimiter::new();
    limiter.policies.insert("test".into(), policy(10, 1, 1));
    limiter.request_history.insert("test".into(), RequestHistory { timestamps: vec![NOW - 5], ..Default::default() });
    limiter.last_update.insert("test".into(), NOW - 5);
    assert_eq!(limiter.next_request_time("test", NOW), NOW - 5 + 10 + 1);
}

#[test]
fn blocks_while_the_first_request_is_pending() {
    let mut limiter = RateLimiter::new();
    let policy = "character-list-request-limit-poe2";
    limiter.insert_request(policy, Some(NOW), NOW);
    assert_eq!(limiter.next_request_time(policy, NOW), BLOCKED_UNTIL_LIMITS_KNOWN);
}

#[test]
fn allows_a_request_after_the_first_finished_without_a_response() {
    let mut limiter = RateLimiter::new();
    let policy = "character-list-request-limit-poe2";
    let id = limiter.insert_request(policy, Some(NOW), NOW);
    limiter.finish_request(policy, id);
    assert_eq!(limiter.next_request_time(policy, NOW), NOW);
}

#[test]
fn ages_out_timestamps_and_decrements() {
    let mut limiter = RateLimiter::new();
    limiter.policies.insert("test".into(), policy(10, 5, 2));
    limiter.request_history.insert("test".into(), RequestHistory { timestamps: vec![NOW - 15, NOW - 5], max_window: Some(10), last_check: Some(NOW - 10) });
    limiter.age_out_requests("test", NOW);
    assert_eq!(limiter.policies["test"]["ip"].state[&10].request, 1);
    assert_eq!(limiter.request_history["test"].timestamps, vec![NOW - 5]);
}

/// A search session: the first response sets the limits, local requests count against
/// them, the window then frees up, and a rate-limited response pushes the next request
/// back.
#[test]
fn state_transitions_over_a_session() {
    let mut limiter = RateLimiter::new();
    let policy = RateLimiter::policy_name("search").unwrap();
    assert_eq!(limiter.next_request_time(policy, NOW), NOW);

    let first = limiter.insert_request(policy, None, NOW);
    assert_eq!(limiter.next_request_time(policy, NOW), BLOCKED_UNTIL_LIMITS_KNOWN);
    limiter.finish_request(policy, first);
    let header = "HTTP/1.1 200 OK\nX-Rate-Limit-Policy: trade-search-request-limit\nX-Rate-Limit-Rules: Ip\nX-Rate-Limit-Ip: 3:10:60\nX-Rate-Limit-Ip-State: 1:10:0";
    limiter.update_from_header(header, policy, NOW);
    // Limit 3 less the margin leaves 2 requests per 10 seconds, one of them used.
    assert_eq!(limiter.policies[policy]["ip"].limits[&10].request, 2);
    assert_eq!(limiter.next_request_time(policy, NOW), NOW);

    let second = limiter.insert_request(policy, None, NOW + 1);
    assert_eq!(limiter.policies[policy]["ip"].state[&10].request, 2);
    // The window holds both requests; the oldest leaves it 11 seconds after it was made.
    assert_eq!(limiter.next_request_time(policy, NOW + 1), NOW + 11);
    // A response while the request is pending only raises counts.
    let lower = "X-Rate-Limit-Policy: trade-search-request-limit\nX-Rate-Limit-Rules: Ip\nX-Rate-Limit-Ip: 3:10:60\nX-Rate-Limit-Ip-State: 1:10:0";
    limiter.update_from_header(lower, policy, NOW + 1);
    assert_eq!(limiter.policies[policy]["ip"].state[&10].request, 2);
    limiter.finish_request(policy, second);

    // Ten seconds on, the first request has left the window.
    assert_eq!(limiter.next_request_time(policy, NOW + 11), NOW + 11);
    assert_eq!(limiter.policies[policy]["ip"].state[&10].request, 1);

    let limited = "HTTP/1.1 429 Too Many Requests\nX-Rate-Limit-Policy: trade-search-request-limit\nX-Rate-Limit-Rules: Ip\nX-Rate-Limit-Ip: 3:10:60\nX-Rate-Limit-Ip-State: 4:10:60\nRetry-After: 60";
    limiter.update_from_header(limited, policy, NOW + 12);
    assert_eq!(limiter.next_request_time(policy, NOW + 12), NOW + 72);
    // After the retry time the state's own timeout still applies.
    assert_eq!(limiter.next_request_time(policy, NOW + 73), NOW + 73);
}
