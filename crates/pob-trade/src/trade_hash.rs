//! `tradeHelpers.findTradeHash`: the trade site stat hashes a mod line matches, found by
//! matching the line against every stat description form and hashing the description's
//! stats the way the game does (`HashStats`, `murmurHash2`).

use std::sync::OnceLock;

use pob_lua_pattern as lp;
use serde::Deserialize;
use serde_json::Value as Json;

use crate::helpers::mod_line_value;

/// The seed of a stat's hash field.
const STAT_HASH_SEED: u32 = 0xC58F_1A7B;
/// The seed of the trade hash over the stat hashes.
const TRADE_SEED: u32 = 0x0231_2233;
const NUMBER: &str = "%d+%.?%d*";

/// Time-lost jewel lines have no stat descriptions of their own: the prefix is dropped and
/// its stat added to the hash.
const TIME_LOST_PREFIXES: [(&str, &str); 2] = [
    ("^notable passive skills in radius also grant ", "local_jewel_mod_stats_added_to_notable_passives"),
    ("^small passive skills in radius also grant ", "local_jewel_mod_stats_added_to_small_passives"),
];

/// What a mod line matched.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TradeHash {
    /// Several when the line is ambiguous.
    pub hashes: Vec<u32>,
    /// `None` when the line has no sensible number.
    pub value: Option<f64>,
    /// The trade site value is the negation of the line's.
    pub negate: bool,
}

#[derive(Deserialize)]
struct RawFile {
    #[serde(rename = "[]")]
    entries: Vec<RawEntry>,
}

#[derive(Deserialize)]
struct RawEntry {
    #[serde(default)]
    stats: Vec<String>,
    #[serde(rename = "[]", default, deserialize_with = "lua_seq")]
    forms: Vec<LuaSeq<RawForm>>,
}

#[derive(Deserialize)]
struct RawForm {
    text: String,
    #[serde(default, deserialize_with = "lua_seq")]
    limit: Vec<LuaSeq<Json>>,
    #[serde(rename = "[]", default, deserialize_with = "lua_seq")]
    flags: Vec<Flag>,
}

/// A Lua sequence; an empty one is dumped as `{}`.
#[derive(Deserialize)]
#[serde(bound = "T: serde::de::DeserializeOwned")]
struct LuaSeq<T>(#[serde(deserialize_with = "lua_seq")] Vec<T>);

fn lua_seq<'de, D: serde::Deserializer<'de>, T: serde::de::DeserializeOwned>(d: D) -> Result<Vec<T>, D::Error> {
    match Json::deserialize(d)? {
        Json::Array(items) => items.into_iter().map(|v| serde_json::from_value(v).map_err(serde::de::Error::custom)).collect(),
        _ => Ok(Vec::new()),
    }
}

#[derive(Deserialize)]
struct Flag {
    k: String,
    #[serde(default)]
    v: Json,
}

struct Entry {
    stats: Vec<String>,
    forms: Vec<Form>,
    /// `canonical_stat`: the 1-based stat the trade value comes from.
    canonical_stat: Option<i64>,
    canonical_negated: bool,
}

struct Form {
    /// The lowercased text, for lines without numbers.
    text: String,
    /// The full-line Lua pattern with a capture per value.
    pattern: String,
    /// The stat (1-based) of each value, left to right.
    group_indexes: Vec<i64>,
    negate: bool,
    /// The first limit of each stat, when it is a number.
    limits: Vec<Option<f64>>,
}

/// `findTradeHash`.
pub fn find_trade_hash(line: &str) -> TradeHash {
    let mut line = line.to_ascii_lowercase();
    let mut extra_stat = None;
    for (prefix, stat) in TIME_LOST_PREFIXES {
        if lp::find(&line, prefix, 1, false).is_some() {
            line = lp::replace(&line, prefix, "");
            extra_stat = Some(stat);
            break;
        }
    }
    let mut out = TradeHash::default();
    for entry in entries() {
        match_entry(&mut out, entry, &line, extra_stat);
    }
    out
}

fn match_entry(out: &mut TradeHash, entry: &Entry, line: &str, extra_stat: Option<&str>) {
    for form in &entry.forms {
        if line == form.text {
            insert(&mut out.hashes, hash_stats(&entry.stats, extra_stat));
            out.negate = false;
            out.value = implied_value(form, entry.canonical_stat);
            return;
        }
        let Some(captures) = lp::matches(line, &form.pattern) else { continue };
        let mut matched_canonical = false;
        for (i, capture) in captures.iter().enumerate() {
            let text = capture.text();
            let number = text.parse::<f64>().ok().or_else(|| mod_line_value(&text, false));
            let canonical = entry.canonical_stat.is_some_and(|c| form.group_indexes.get(i) == Some(&c));
            if (number.is_some() && entry.canonical_stat.is_none()) || canonical {
                out.negate = form.negate != entry.canonical_negated;
                insert(&mut out.hashes, hash_stats(&entry.stats, extra_stat));
                out.value = number;
                matched_canonical = true;
                break;
            }
        }
        if entry.canonical_stat.is_some()
            && !matched_canonical
            && let Some(implied) = implied_value(form, entry.canonical_stat)
        {
            out.negate = form.negate != entry.canonical_negated;
            insert(&mut out.hashes, hash_stats(&entry.stats, extra_stat));
            out.value = Some(implied);
        }
    }
}

fn insert(hashes: &mut Vec<u32>, hash: u32) {
    if !hashes.contains(&hash) {
        hashes.push(hash);
    }
}

/// `impliedValue`: forms that leave the stat out of their text (often 100% chances) carry
/// its value in their limits.
fn implied_value(form: &Form, canonical_stat: Option<i64>) -> Option<f64> {
    let index = canonical_stat.unwrap_or(1);
    form.limits.get(usize::try_from(index - 1).ok()?).copied().flatten()
}

/// `HashStats`: the trade hash of a stat description's stats.
pub fn hash_stats(stats: &[String], extra_stat: Option<&str>) -> u32 {
    let mut bytes = Vec::with_capacity((stats.len() + 1) * 4);
    for stat in stats.iter().map(String::as_str).chain(extra_stat) {
        bytes.extend_from_slice(&murmur_hash2(stat.as_bytes(), STAT_HASH_SEED).to_le_bytes());
    }
    murmur_hash2(&bytes, TRADE_SEED)
}

/// MurmurHash2 (32-bit).
pub fn murmur_hash2(key: &[u8], seed: u32) -> u32 {
    const M: u32 = 0x5BD1_E995;
    let mut h = seed ^ key.len() as u32;
    let mut chunks = key.chunks_exact(4);
    for chunk in &mut chunks {
        let mut k = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]).wrapping_mul(M);
        k ^= k >> 24;
        h = h.wrapping_mul(M) ^ k.wrapping_mul(M);
    }
    let tail = chunks.remainder();
    if !tail.is_empty() {
        let mut last = [0u8; 4];
        last[..tail.len()].copy_from_slice(tail);
        h = (h ^ u32::from_le_bytes(last)).wrapping_mul(M);
    }
    h ^= h >> 13;
    h = h.wrapping_mul(M);
    h ^ (h >> 15)
}

/// `getStatDescData`: `stat_descriptions` with each form's match pattern.
fn entries() -> &'static [Entry] {
    static CELL: OnceLock<Vec<Entry>> = OnceLock::new();
    CELL.get_or_init(|| {
        let path = pob_data::global().dir.join("stat_descriptions/stat_descriptions.json");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()));
        let file: RawFile = serde_json::from_str(&text).unwrap_or_else(|e| panic!("parsing {}: {e}", path.display()));
        file.entries.into_iter().filter_map(entry).collect()
    })
}

fn entry(raw: RawEntry) -> Option<Entry> {
    let forms = raw.forms.into_iter().next()?.0;
    if forms.is_empty() {
        return None;
    }
    let mut canonical_stat = None;
    let mut canonical_negated = false;
    for (index, form) in forms.iter().enumerate() {
        let mut negate = false;
        for flag in &form.flags {
            if is_negate(flag) {
                negate = true;
            }
            if flag.k == "canonical_stat" {
                canonical_stat = flag.v.as_i64();
            }
            if index == 0 || (flag.k == "canonical_line" && truthy(&flag.v)) {
                canonical_negated = negate;
            }
        }
    }
    let forms = forms.into_iter().map(form).collect();
    Some(Entry { stats: raw.stats, forms, canonical_stat, canonical_negated })
}

fn form(raw: RawForm) -> Form {
    let group_indexes = lp::gmatch(&raw.text, "{.-}")
        .enumerate()
        .map(|(i, group)| match lp::matches(&group.str(0), "{(%d+):?.*}") {
            Some(c) => c.str(0).parse::<i64>().unwrap_or(0) + 1,
            None => i as i64 + 1,
        })
        .collect();
    let text = lp::replace(&raw.text, "\nPassage", "");
    Form {
        pattern: line_pattern(&text),
        text: text.to_ascii_lowercase(),
        group_indexes,
        negate: raw.flags.iter().any(is_negate),
        limits: raw.limit.iter().map(|l| l.0.first().and_then(lua_tonumber)).collect(),
    }
}

/// The description text as a full-line pattern: case-insensitive, signs optional, a
/// `# to #` pair captured as one value (the trade site uses the midpoint).
fn line_pattern(text: &str) -> String {
    let lower = text.to_ascii_lowercase();
    let unsigned = lp::replace(&lp::replace(&lower, "%-{", "{"), "%+{", "{");
    let escaped = lp::replace(&unsigned, "([%(%)%.%%%+%-%*%?%[%]%^%$])", "%%%1");
    let ranges = lp::replace(&escaped, "{.-} to {.-}", &format!("({NUMBER} to {NUMBER})").replace('%', "%%"));
    let values = lp::replace(&ranges, "{.-}", &format!("%+?(%-?{NUMBER})").replace('%', "%%"));
    format!("^{values}$")
}

fn is_negate(flag: &Flag) -> bool {
    matches!(flag.k.as_str(), "negate" | "negate_and_double") && flag.v.as_f64() == Some(1.0)
}

fn truthy(v: &Json) -> bool {
    !matches!(v, Json::Null | Json::Bool(false))
}

fn lua_tonumber(v: &Json) -> Option<f64> {
    match v {
        Json::Number(n) => n.as_f64(),
        Json::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn murmur_of_nothing_is_zero() {
        assert_eq!(murmur_hash2(b"", 0), 0);
    }

    #[test]
    fn patterns_capture_values() {
        assert_eq!(line_pattern("{0}% increased Damage"), "^%+?(%-?%d+%.?%d*)%% increased damage$");
        assert_eq!(line_pattern("Adds {0} to {1} Fire Damage"), "^adds (%d+%.?%d* to %d+%.?%d*) fire damage$");
    }
}
