//! The bits of Lua value semantics the item code relies on: string-to-number
//! coercion (`tonumber`, arithmetic on numeric strings) and `tostring`.

use pob_core::lua_fmt::num_to_string;
use pob_lua_pattern as lp;

/// LuaJIT's `tonumber(s)` for strings: surrounding whitespace, an optional sign, a
/// decimal literal with optional fraction/exponent, or `0x` hexadecimal.
pub fn tonumber(s: &str) -> Option<f64> {
    let t = s.trim_matches(|c: char| c.is_ascii_whitespace());
    let (neg, body) = match t.as_bytes().first() {
        Some(b'-') => (true, &t[1..]),
        Some(b'+') => (false, &t[1..]),
        _ => (false, t),
    };
    let n = if let Some(hex) = body.strip_prefix("0x").or_else(|| body.strip_prefix("0X")) {
        if hex.is_empty() || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        hex.bytes().fold(0f64, |acc, b| {
            acc * 16.0 + f64::from((b as char).to_digit(16).unwrap_or(0))
        })
    } else {
        if !is_decimal_literal(body) {
            return None;
        }
        body.parse::<f64>().ok()?
    };
    Some(if neg { -n } else { n })
}

fn is_decimal_literal(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = 0;
    let digits = |i: &mut usize| {
        let start = *i;
        while *i < b.len() && b[*i].is_ascii_digit() {
            *i += 1;
        }
        *i - start
    };
    let int = digits(&mut i);
    let mut frac = 0;
    if i < b.len() && b[i] == b'.' {
        i += 1;
        frac = digits(&mut i);
    }
    if int + frac == 0 {
        return false;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        i += 1;
        if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
            i += 1;
        }
        if digits(&mut i) == 0 {
            return false;
        }
    }
    i == b.len()
}

/// A numeric string used in arithmetic. Every caller passes a pattern capture made
/// of digits, so a failed conversion is a logic error (Lua would raise one too).
pub fn coerce(s: &str) -> f64 {
    tonumber(s).unwrap_or_else(|| panic!("attempt to perform arithmetic on a string value ({s:?})"))
}

/// `tostring(n)`.
pub fn tostr(n: f64) -> String {
    num_to_string(n)
}

/// `s:match(pat)` returning the first capture (or the whole match).
pub fn match1(s: &str, pat: &str) -> Option<String> {
    lp::matches(s, pat).map(|c| c.str(0).into_owned())
}

/// `s:match(pat)` returning every capture.
pub fn match_all(s: &str, pat: &str) -> Option<Vec<String>> {
    lp::matches(s, pat).map(|c| c.strings())
}

/// `s:find(pat) ~= nil`.
pub fn has(s: &str, pat: &str) -> bool {
    lp::find(s, pat, 1, false).is_some()
}

/// `s:find(text, 1, true) ~= nil`.
pub fn has_plain(s: &str, text: &str) -> bool {
    s.contains(text)
}

/// `s:gsub(pat, repl)` with a template replacement, discarding the count.
pub fn gsub(s: &str, pat: &str, repl: &str) -> String {
    lp::replace(s, pat, repl)
}

/// `s:gsub(pat, repl, 1)`.
pub fn gsub_once(s: &str, pat: &str, repl: &str) -> String {
    lp::gsub(s, pat, lp::Repl::Str(repl), Some(1)).0
}

/// `s:gsub(pat, func)`.
pub fn gsub_fn(s: &str, pat: &str, f: impl FnMut(&lp::Captures<'_>) -> Option<String>) -> String {
    lp::replace_with(s, pat, f)
}

/// `s:gsub(pat, repl)` returning the substitution count as well.
pub fn gsub_count(s: &str, pat: &str, repl: &str) -> (String, usize) {
    lp::gsub(s, pat, lp::Repl::Str(repl), None)
}

/// `s:lower()` (ASCII only, like the C locale).
pub fn lower(s: &str) -> String {
    s.to_ascii_lowercase()
}
