//! Trade URLs: `buildUrl`, the gzip + base64url query encoding of `TradeHelpers`
//! (`B64GzipEncode` / `B64GzipDecode`) and the pieces of a pasted search URL.

use std::io::{Read, Write};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use flate2::Compression;
use flate2::read::{GzDecoder, ZlibDecoder};
use flate2::write::GzEncoder;
use pob_lua_pattern as lp;

pub const HOST: &str = "https://www.pathofexile.com/";

/// `buildUrl(root, realm, league, queryId)`: the realm is left out for `pc`, the league is
/// percent-encoded.
pub fn build_url(root: &str, realm: Option<&str>, league: &str, query_id: Option<&str>) -> String {
    let mut url = root.to_string();
    if let Some(realm) = realm.filter(|r| *r != "pc") {
        url.push('/');
        url.push_str(realm);
    }
    url.push('/');
    url.push_str(&encode_league(league));
    if let Some(id) = query_id {
        url.push('/');
        url.push_str(id);
    }
    url
}

fn encode_league(league: &str) -> String {
    let mut out = String::new();
    for b in league.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// `B64GzipEncode`: gzip, then base64 with `+` and `/` swapped for `-` and `_`.
pub fn b64_gzip_encode(text: &str) -> Option<String> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(text.as_bytes()).ok()?;
    let data = encoder.finish().ok()?;
    Some(STANDARD.encode(data).replace('+', "-").replace('/', "_"))
}

/// `B64GzipDecode`. Accepts gzip or zlib framing, like SimpleGraphic's `Inflate`.
pub fn b64_gzip_decode(text: &str) -> Option<String> {
    let normalised: String = text.replace('-', "+").replace('_', "/").chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/')).collect();
    let data = base64::engine::general_purpose::STANDARD_NO_PAD.decode(normalised.trim_end_matches('=')).ok()?;
    let mut out = Vec::new();
    if data.starts_with(&[0x1f, 0x8b]) {
        GzDecoder::new(data.as_slice()).read_to_end(&mut out).ok()?;
    } else {
        ZlibDecoder::new(data.as_slice()).read_to_end(&mut out).ok()?;
    }
    String::from_utf8(out).ok()
}

/// A pasted `trade2/search/[realm/]league/query` URL.
#[derive(Clone, Debug, PartialEq)]
pub struct SearchUrl {
    pub realm: Option<String>,
    pub league: String,
    /// A saved search id, or an encoded query.
    pub query: String,
}

/// The path pieces after `trade2/search/`; `None` for another URL.
pub fn search_url_paths(url: &str) -> Option<Vec<String>> {
    let pattern = format!("{}trade2/search/(.+)$", lp::escape(HOST));
    let sub = lp::matches(url, &pattern)?.str(0).into_owned();
    Some(sub.split('/').filter(|p| !p.is_empty()).map(str::to_string).collect())
}

/// Whether the trader accepts the URL (`validURL`): two or three path pieces.
pub fn is_valid_search_url(url: &str) -> bool {
    search_url_paths(url).is_some_and(|p| p.len() == 2 || p.len() == 3)
}

pub fn parse_search_url(url: &str) -> Result<SearchUrl, &'static str> {
    let paths = search_url_paths(url).ok_or("Invalid URL")?;
    if !(2..=3).contains(&paths.len()) {
        return Err("Invalid URL");
    }
    let realm = (paths.len() == 3).then(|| paths[0].clone());
    Ok(SearchUrl { realm, league: paths[paths.len() - 2].clone(), query: paths[paths.len() - 1].clone() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls() {
        let root = format!("{HOST}api/trade2/search");
        assert_eq!(build_url(&root, Some("poe2"), "Rise of the Abyssal", None), format!("{root}/poe2/Rise%20of%20the%20Abyssal"));
        assert_eq!(build_url(&root, Some("pc"), "Standard", Some("abc")), format!("{root}/Standard/abc"));
        let parsed = parse_search_url(&format!("{HOST}trade2/search/poe2/Standard/Ab12")).unwrap();
        assert_eq!(parsed, SearchUrl { realm: Some("poe2".into()), league: "Standard".into(), query: "Ab12".into() });
        assert_eq!(parse_search_url(&format!("{HOST}trade2/search/Standard/Ab12")).unwrap().realm, None);
        assert_eq!(parse_search_url("https://example.com/"), Err("Invalid URL"));
        assert!(!is_valid_search_url(&format!("{HOST}trade2/search/Standard")));
    }

    #[test]
    fn gzip_round_trip() {
        let query = r#"{"status":{"option":"online"},"stats":[{"type":"and","filters":[]}]}"#;
        let encoded = b64_gzip_encode(query).unwrap();
        assert!(!encoded.contains('+') && !encoded.contains('/'));
        assert_eq!(b64_gzip_decode(&encoded).as_deref(), Some(query));
        assert_eq!(b64_gzip_decode("not base64 gzip"), None);
    }
}
