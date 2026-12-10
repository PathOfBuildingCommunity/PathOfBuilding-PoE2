//! `Classes/TradeQueryRateLimiter.lua`: tracks the trade API's rate limit policies from
//! the `X-Rate-Limit-*` headers (<https://www.pathofexile.com/forum/view-thread/2079853>)
//! and the requests made, and says when the next request may go out.
//!
//! Times are whole seconds (`os.time()`).

use std::collections::{BTreeMap, HashMap};

use pob_lua_pattern as lp;

/// Returned while the first request of a policy is in flight and its limits are unknown:
/// effectively blocks until the response arrives.
pub const BLOCKED_UNTIL_LIMITS_KNOWN: i64 = 1_956_528_000;

/// `request` count and `timeout` seconds of one window.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bucket {
    pub request: i64,
    pub timeout: i64,
    decremented: bool,
}

impl Bucket {
    pub fn new(request: i64, timeout: i64) -> Self {
        Self { request, timeout, decremented: false }
    }
}

/// A rule (`Ip`, `Account`): limits and current state, keyed by window seconds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rule {
    pub limits: BTreeMap<i64, Bucket>,
    pub state: BTreeMap<i64, Bucket>,
}

/// A policy's rules, keyed by lower-cased rule name.
pub type Policy = BTreeMap<String, Rule>;

/// One policy parsed from response headers.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParsedPolicy {
    pub name: String,
    pub rules: Policy,
    /// Absolute time from `Retry-After`.
    pub retry_after: Option<i64>,
}

#[derive(Clone, Debug, Default)]
pub struct RequestHistory {
    /// Request times, newest first.
    pub timestamps: Vec<i64>,
    pub max_window: Option<i64>,
    pub last_check: Option<i64>,
}

pub struct RateLimiter {
    pub policies: HashMap<String, Policy>,
    pub retry_after: HashMap<String, i64>,
    pub last_update: HashMap<String, i64>,
    pub request_history: HashMap<String, RequestHistory>,
    /// Requests left unused under each limit, for the user's own trade site use.
    pub limit_margin: i64,
    request_id: u64,
    /// Requests in flight per policy. The state is replaced from a response only when none
    /// are pending, as then no local change is unaccounted for.
    pending: HashMap<String, Vec<u64>>,
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new()
    }
}

impl RateLimiter {
    pub fn new() -> Self {
        let pending = ["trade-search-request-limit", "trade-fetch-request-limit", "character-list-request-limit-poe2", "character-request-limit-poe2"]
            .into_iter()
            .map(|p| (p.to_string(), Vec::new()))
            .collect();
        Self {
            policies: HashMap::new(),
            retry_after: HashMap::new(),
            last_update: HashMap::new(),
            request_history: HashMap::new(),
            limit_margin: 1,
            request_id: 0,
            pending,
        }
    }

    /// `GetPolicyName`.
    pub fn policy_name(key: &str) -> Option<&'static str> {
        match key {
            "search" => Some("trade-search-request-limit"),
            "fetch" => Some("trade-fetch-request-limit"),
            _ => None,
        }
    }

    /// `ParsePolicy`. `now` resolves `Retry-After`.
    pub fn parse_policy(header: &str, policy: &str, now: i64) -> ParsedPolicy {
        let headers = parse_header(header);
        let name = headers.get("x-rate-limit-policy").cloned().unwrap_or_else(|| policy.to_string());
        let retry_after = headers.get("retry-after").and_then(|v| v.trim().parse::<i64>().ok()).map(|s| now + s);
        let mut rules = Policy::new();
        let rule_names: Vec<String> = headers.get("x-rate-limit-rules").map(|r| r.split(',').filter(|s| !s.is_empty()).map(str::to_lowercase).collect()).unwrap_or_default();
        for rule_name in rule_names {
            let buckets = |key: String| headers.get(&key).map(|v| parse_buckets(v)).unwrap_or_default();
            let rule = Rule { limits: buckets(format!("x-rate-limit-{rule_name}")), state: buckets(format!("x-rate-limit-{rule_name}-state")) };
            rules.insert(rule_name, rule);
        }
        ParsedPolicy { name, rules, retry_after }
    }

    /// `UpdateFromHeader`.
    pub fn update_from_header(&mut self, header: &str, policy: &str, now: i64) {
        let mut parsed = Self::parse_policy(header, policy, now);
        let key = parsed.name.clone();
        self.request_history.entry(key.clone()).or_default();
        if let Some(retry_after) = parsed.retry_after {
            self.retry_after.insert(key.clone(), retry_after);
        }
        if self.limit_margin > 0 {
            reduce_limits(self.limit_margin, &mut parsed.rules);
        }
        let pending = self.pending.get(&key).map_or(0, Vec::len);
        match self.policies.get_mut(&key) {
            Some(current) if pending > 0 => {
                for (rule_name, rule) in &parsed.rules {
                    for (window, state) in &rule.state {
                        let Some(old) = current.get_mut(rule_name).and_then(|r| r.state.get_mut(window)) else { continue };
                        if state.request > old.request {
                            old.request = state.request;
                        }
                    }
                }
            }
            _ => {
                self.policies.insert(key.clone(), parsed.rules.clone());
            }
        }
        self.last_update.insert(key.clone(), now);
        let max_window = parsed.rules.values().flat_map(|r| r.limits.keys().copied()).max().unwrap_or(0);
        self.request_history.entry(key).or_default().max_window = Some(max_window);
    }

    /// `NextRequestTime`: the earliest time the policy allows another request.
    pub fn next_request_time(&mut self, policy: &str, now: i64) -> i64 {
        let mut next = now;
        if !self.policies.contains_key(policy) {
            // The first request goes out to learn the limits; others wait for its response.
            let pending = self.pending.get(policy).is_some_and(|p| !p.is_empty());
            return if pending { BLOCKED_UNTIL_LIMITS_KNOWN } else { now };
        }
        if let Some(&retry) = self.retry_after.get(policy)
            && retry >= now
        {
            return next.max(retry);
        }
        self.age_out_requests(policy, now);
        let last_update = self.last_update.get(policy).copied().unwrap_or(now);
        let timestamps = self.request_history.get(policy).map(|h| h.timestamps.clone()).unwrap_or_default();
        for rule in self.policies[policy].values() {
            for (window, limit) in &rule.limits {
                let Some(state) = rule.state.get(window) else { continue };
                // The extra second covers the low resolution of the clock.
                if state.timeout > 0 {
                    next = next.max(last_update + state.timeout + 1);
                }
                if state.request < limit.request {
                    continue;
                }
                let in_window = timestamps.iter().take_while(|&&t| t >= now - window).count();
                next = match in_window {
                    // At the limit with no recent requests of ours: requests made elsewhere.
                    0 => next.max(last_update + limit.timeout + 1),
                    n => next.max(timestamps[n - 1] + window + 1),
                };
            }
        }
        next
    }

    /// `InsertRequest`: records a request going out; returns its id for
    /// [`RateLimiter::finish_request`].
    pub fn insert_request(&mut self, policy: &str, timestamp: Option<i64>, now: i64) -> u64 {
        let timestamp = timestamp.unwrap_or(now);
        let history = self.request_history.entry(policy.to_string()).or_default();
        let index = history.timestamps.iter().position(|&t| timestamp >= t).unwrap_or(0);
        history.timestamps.insert(index, timestamp);
        if let Some(rules) = self.policies.get_mut(policy) {
            for rule in rules.values_mut() {
                for bucket in rule.state.values_mut() {
                    bucket.request += 1;
                }
            }
            self.last_update.insert(policy.to_string(), now);
        }
        let id = self.request_id;
        self.request_id += 1;
        self.pending.entry(policy.to_string()).or_default().push(id);
        id
    }

    /// `FinishRequest`.
    pub fn finish_request(&mut self, policy: &str, id: u64) {
        if let Some(pending) = self.pending.get_mut(policy) {
            pending.retain(|&p| p != id);
        }
    }

    /// `AgeOutRequests`: lowers each window's count by the requests that left it since the
    /// last check, and forgets requests older than every window.
    pub fn age_out_requests(&mut self, policy: &str, now: i64) {
        let history = self.request_history.entry(policy.to_string()).or_default();
        let last_check = *history.last_check.get_or_insert(now);
        if last_check == now {
            return;
        }
        let Some(rules) = self.policies.get_mut(policy) else { return };
        for i in (0..history.timestamps.len()).rev() {
            let timestamp = history.timestamps[i];
            for rule in rules.values_mut() {
                for (window, bucket) in rule.state.iter_mut() {
                    if timestamp >= last_check - window && timestamp < now - window && !bucket.decremented {
                        bucket.request = (bucket.request - 1).max(0);
                        bucket.decremented = true;
                    }
                }
            }
            if history.max_window.is_some_and(|max| timestamp < now - max) {
                history.timestamps.remove(i);
            }
        }
        for rule in rules.values_mut() {
            for bucket in rule.state.values_mut() {
                bucket.decremented = false;
            }
        }
        history.last_check = Some(now);
    }
}

/// `ParseHeader`: lower-cased header names to values.
pub fn parse_header(header: &str) -> HashMap<String, String> {
    lp::gmatch(header, "([%a%d%-]+): ([%g ]+)").map(|c| (c.str(0).to_lowercase(), c.str(1).into_owned())).collect()
}

/// `8:10:60,15:60:120` -> window -> (requests, timeout).
fn parse_buckets(value: &str) -> BTreeMap<i64, Bucket> {
    value
        .split(',')
        .filter_map(|bucket| {
            let mut parts = bucket.split(':').map(|p| p.trim().parse::<i64>().ok());
            let (request, window, timeout) = (parts.next()??, parts.next()??, parts.next()??);
            Some((window, Bucket::new(request, timeout)))
        })
        .collect()
}

/// `ReduceLimits`.
fn reduce_limits(margin: i64, rules: &mut Policy) {
    for rule in rules.values_mut() {
        for bucket in rule.limits.values_mut() {
            bucket.request = (bucket.request - margin).max(1);
        }
    }
}

#[cfg(test)]
mod tests;
