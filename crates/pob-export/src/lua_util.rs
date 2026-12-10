//! Ports of the `Modules/Common.lua` helpers the scripts call, with identical output.

use pob_core::lua_fmt::num_to_string;
use pob_lua_pattern as pat;

use crate::lua_lit::{Lit, LitTable};

/// `tostring(number)`.
pub fn num(v: f64) -> String {
    num_to_string(v)
}

/// `round(val, dec)`: half-up via `floor(x + 0.5)`.
pub fn round(val: f64, dec: Option<i32>) -> f64 {
    match dec {
        Some(d) => (val * 10f64.powi(d) + 0.5).floor() / 10f64.powi(d),
        None => (val + 0.5).floor(),
    }
}

/// `escapeGGGString`: strips `<tag>{text}` markup and `[Link|Text]` references.
pub fn escape_ggg_string(text: &str) -> String {
    let s = pat::replace(text, "<[^>]+>{([^}]+)}", "%1");
    let s = pat::replace(&s, "%[([^|%]]+)%]", "%1");
    pat::replace(&s, "%[[^|]+|([^|]+)%]", "%1")
}

/// `sanitiseText`: maps common non-ASCII punctuation to ASCII and every other
/// high byte to `?`, but only when the text has a high byte or `<`.
pub fn sanitise_text(text: &str) -> String {
    if !text.bytes().any(|b| b >= 128 || b == b'<') {
        return text.to_string();
    }
    let s = pat::replace(text, "%b<>", "");
    let mut b = s.into_bytes();
    for (from, to) in [
        (&b"\xE2\x80\x90"[..], &b"-"[..]),
        (b"\xE2\x80\x91", b"-"),
        (b"\xE2\x80\x92", b"-"),
        (b"\xE2\x80\x93", b"-"),
        (b"\xE2\x80\x94", b"-"),
        (b"\xE2\x80\x95", b"-"),
        (b"\xE2\x88\x92", b"-"),
    ] {
        b = replace_bytes(&b, from, to);
    }
    b = remove_bullets(&b);
    for (from, to) in [
        (&b"\xC3\xA4"[..], &b"a"[..]),
        (b"\xC3\xB6", b"o"),
        (b"\xC3\xAD", b"i"),
        (b"\xC3\xB3", b"o"),
        (b"\x96", b"-"),
        (b"\x97", b"-"),
        (b"\xE4", b"a"),
        (b"\xF6", b"o"),
    ] {
        b = replace_bytes(&b, from, to);
    }
    b.iter().map(|&c| if c >= 128 { '?' } else { c as char }).collect()
}

/// `gsub("\226\128\162 ?", "")`.
fn remove_bullets(b: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i..].starts_with(b"\xE2\x80\xA2") {
            i += 3;
            if b.get(i) == Some(&b' ') {
                i += 1;
            }
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    out
}

fn replace_bytes(b: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i..].starts_with(from) {
            out.extend_from_slice(to);
            i += from.len();
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    out
}

/// `murmurHash2` over bytes, as `Common.lua` computes it.
pub fn murmur_hash2(key: &[u8], seed: u32) -> u32 {
    const M: u32 = 0x5bd1_e995;
    let mut h = seed ^ key.len() as u32;
    let (chunks, rest) = key.as_chunks::<4>();
    for c in chunks {
        let mut k = u32::from_le_bytes(*c);
        k = k.wrapping_mul(M);
        k ^= k >> 24;
        k = k.wrapping_mul(M);
        h = h.wrapping_mul(M);
        h ^= k;
    }
    if !rest.is_empty() {
        // `bytesToInt` past the end reads zero bytes.
        let mut tail = [0u8; 4];
        tail[..rest.len()].copy_from_slice(rest);
        h ^= u32::from_le_bytes(tail);
        h = h.wrapping_mul(M);
    }
    h ^= h >> 13;
    h = h.wrapping_mul(M);
    h ^= h >> 15;
    h
}

/// `HashStats`: the trade hash of a list of stat ids.
pub fn hash_stats(stats: &[String], extra: Option<&str>) -> u32 {
    let mut bytes = Vec::with_capacity(stats.len() * 4 + 4);
    for s in stats.iter().map(String::as_str).chain(extra) {
        bytes.extend_from_slice(&murmur_hash2(s.as_bytes(), 0xC58F_1A7B).to_le_bytes());
    }
    murmur_hash2(&bytes, 0x0231_2233)
}

/// `writeLuaTable(out, t, indent)`: keys sorted (numbers before strings), one per line when indented.
pub fn write_lua_table(out: &mut String, t: &LitTable, indent: Option<usize>) {
    out.push('{');
    if indent.is_some() {
        out.push('\n');
    }
    let mut keys: Vec<&(Lit, Lit)> = t.entries.iter().filter(|(_, v)| *v != Lit::Nil).collect();
    keys.sort_by(|(a, _), (b, _)| match (a, b) {
        (Lit::Num(x), Lit::Num(y)) => x.partial_cmp(y).unwrap(),
        (Lit::Str(x), Lit::Str(y)) => x.as_bytes().cmp(y.as_bytes()),
        (Lit::Num(_), _) => std::cmp::Ordering::Less,
        _ => std::cmp::Ordering::Greater,
    });
    let n = keys.len();
    for (i, (k, v)) in keys.into_iter().enumerate() {
        if let Some(ind) = indent {
            out.push_str(&"\t".repeat(ind));
        }
        match k {
            Lit::Str(s) if is_bare_key(s) => {
                out.push_str(s);
                out.push('=');
            }
            Lit::Num(x) => {
                out.push('[');
                out.push_str(&num(*x));
                out.push_str("]=");
            }
            Lit::Str(s) => {
                out.push('[');
                out.push_str(&q_fmt(s));
                out.push_str("]=");
            }
            other => panic!("unsupported table key {other:?}"),
        }
        match v {
            Lit::Table(t) => write_lua_table(out, t, indent.map(|i| i + 1)),
            Lit::Str(s) => out.push_str(&q_fmt(s)),
            Lit::Num(x) if *x == f64::INFINITY => out.push_str("math.huge"),
            Lit::Num(x) => out.push_str(&num(*x)),
            Lit::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Lit::Nil => unreachable!(),
        }
        if i + 1 < n {
            out.push(',');
        }
        if indent.is_some() {
            out.push('\n');
        }
    }
    if let Some(ind) = indent {
        out.push_str(&"\t".repeat(ind - 1));
    }
    out.push('}');
}

fn is_bare_key(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty() && b[0].is_ascii_alphabetic() && b.iter().all(u8::is_ascii_alphanumeric) && s != "hexproof" && s != "in"
}

fn q_fmt(s: &str) -> String {
    format!("\"{}\"", s.replace('\n', "\\n").replace('"', "\\\""))
}

/// Lines as `text:gmatch("[^\r\n]+")` yields them (blank lines skipped).
pub fn non_empty_lines(text: &str) -> impl Iterator<Item = &str> {
    text.split(['\r', '\n']).filter(|l| !l.is_empty())
}

/// `string.format` with Lua semantics.
pub fn fmt(spec: &str, args: &[pob_core::Value]) -> String {
    pob_core::lua_format::lua_format(spec, args).unwrap_or_else(|e| panic!("string.format({spec:?}): {e}"))
}

/// `tonumber(s)` for strings: decimal or hex, surrounding whitespace allowed.
pub fn tonumber(s: &str) -> Option<f64> {
    let t = s.trim_matches(|c: char| c.is_ascii_whitespace());
    let (neg, body) = match t.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    let v = if let Some(hex) = body.strip_prefix("0x").or_else(|| body.strip_prefix("0X")) {
        if hex.is_empty() || !hex.bytes().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        hex.bytes().fold(0f64, |acc, c| acc * 16.0 + (c as char).to_digit(16).unwrap() as f64)
    } else {
        let ok = !body.is_empty()
            && body.bytes().all(|c| c.is_ascii_digit() || matches!(c, b'.' | b'e' | b'E' | b'+' | b'-'))
            && body.bytes().next().is_some_and(|c| c.is_ascii_digit() || c == b'.');
        if !ok {
            return None;
        }
        body.parse::<f64>().ok()?
    };
    Some(if neg { -v } else { v })
}
