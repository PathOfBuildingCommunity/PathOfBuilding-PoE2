//! The description line grammar shared by `Export/statdesc.lua` and
//! `Scripts/statdesc.lua`: `<limits> [quality] "<text>" [special tokens]`.

use pob_lua_pattern as pat;

use crate::lua_util::tonumber;

/// One bound of a stat limit: a number, `#` (any), `!` (negation marker), or
/// whatever text failed to parse (Lua keeps the raw string).
#[derive(Clone, Debug, PartialEq)]
pub enum Bound {
    Any,
    Not,
    Num(f64),
    Str(String),
    Nil,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SpecialValue {
    True,
    Num(f64),
    Str(String),
}

#[derive(Clone, Debug)]
pub struct Desc {
    pub text: String,
    pub limits: Vec<(Bound, Bound)>,
    pub specials: Vec<(String, SpecialValue)>,
    /// The quality keyword when it contains `gem_quality`.
    pub quality: Option<String>,
}

/// Parses a description line, or `None` when it is not one. `escape` turns the
/// quoted text into the stored `text`.
pub fn parse_desc_line(line: &str, escape: impl Fn(&str) -> String) -> Option<Desc> {
    let caps = pat::matches(line, "([%d%-#| !]+)%s*([%w_]*)%s*\"(.-)\"%s*(.*)")?;
    let (limits_text, quality, text, special) = (caps.str(0), caps.str(1), caps.str(2), caps.str(3));
    let text = pat::replace(&escape(&text), "\\([^nb])", "\\n%1");
    let limits = pat::gmatch(&limits_text, "[!%d%-#|]+").map(|c| parse_limit(&c.str(0))).collect();
    let tokens: Vec<String> = pat::gmatch(&special, "([%w%%_]+)").map(|c| c.str(0).into_owned()).collect();
    let mut specials = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        if tokens[i] == "canonical_line" {
            specials.push((tokens[i].clone(), SpecialValue::True));
            i += 1;
            continue;
        }
        let Some(value) = tokens.get(i + 1) else {
            i += 1;
            continue;
        };
        let v = tonumber(value).map_or_else(|| SpecialValue::Str(value.clone()), SpecialValue::Num);
        specials.push((tokens[i].clone(), v));
        i += 2;
    }
    let quality = pat::find(&quality, "gem_quality", 1, false).map(|_| quality.to_string());
    Some(Desc { text, limits, specials, quality })
}

fn parse_limit(s: &str) -> (Bound, Bound) {
    if s == "#" {
        return (Bound::Any, Bound::Any);
    }
    if pat::matches(s, "^%-?%d+$").is_some() {
        let n = tonumber(s).unwrap();
        return (Bound::Num(n), Bound::Num(n));
    }
    if let Some(c) = pat::matches(s, "^!(-?%d+)$") {
        return (Bound::Not, Bound::Num(tonumber(&c.str(0)).unwrap()));
    }
    let Some(c) = pat::matches(s, "([%d%-#]+)|([%d%-#]+)") else {
        return (Bound::Nil, Bound::Nil);
    };
    let bound = |t: &str| match tonumber(t) {
        Some(n) => Bound::Num(n),
        None if t == "#" => Bound::Any,
        None => Bound::Str(t.to_string()),
    };
    (bound(&c.str(0)), bound(&c.str(1)))
}
