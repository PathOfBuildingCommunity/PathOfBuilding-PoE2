//! `dkjson` (runtime/lua/dkjson.lua) as the tree scripts use it: `json.encode`
//! without options, and `json.decode` into plain tables.

use anyhow::{Result, bail};

use crate::lua_lit::{Lit, LitTable};
use crate::lua_util::num;

/// `json.encode(value)`: compact, object keys sorted (numbers first), tables
/// with only positive integer keys written as arrays unless too sparse.
pub fn encode(v: &Lit) -> String {
    let mut out = String::new();
    encode_into(&mut out, v);
    out
}

/// `json.decode(text)` with `null` read as nil: objects keep string keys in
/// source order, arrays get keys 1..n, and nil members are left out.
pub fn decode(text: &str) -> Result<Lit> {
    let mut p = Parser { b: text.as_bytes(), i: 0 };
    p.ws();
    p.value()
}

fn encode_into(out: &mut String, v: &Lit) {
    match v {
        Lit::Nil => out.push_str("null"),
        Lit::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Lit::Num(n) if !n.is_finite() => out.push_str("null"),
        Lit::Num(n) => out.push_str(&num(*n)),
        Lit::Str(s) => quote_into(out, s),
        Lit::Table(t) => encode_table(out, t),
    }
}

fn encode_table(out: &mut String, t: &LitTable) {
    let entries: Vec<&(Lit, Lit)> = t.entries.iter().filter(|(_, v)| *v != Lit::Nil).collect();
    if let Some(max) = array_len(&entries) {
        out.push('[');
        for i in 1..=max {
            encode_into(out, t.index(i).unwrap_or(&Lit::Nil));
            if i < max {
                out.push(',');
            }
        }
        out.push(']');
        return;
    }
    let mut keys = entries;
    keys.sort_by(|(a, _), (b, _)| match (a, b) {
        (Lit::Num(x), Lit::Num(y)) => x.total_cmp(y),
        (Lit::Str(x), Lit::Str(y)) => x.as_bytes().cmp(y.as_bytes()),
        (Lit::Num(_), _) => std::cmp::Ordering::Less,
        _ => std::cmp::Ordering::Greater,
    });
    out.push('{');
    for (i, (k, v)) in keys.into_iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        match k {
            Lit::Num(n) => quote_into(out, &num(*n)),
            Lit::Str(s) => quote_into(out, s),
            other => panic!("type '{other:?}' is not supported as a key by JSON."),
        }
        out.push(':');
        encode_into(out, v);
    }
    out.push('}');
}

/// dkjson's `isarray`: `Some(max)` when every key is a positive integer (or a
/// numeric `n`) and the table is not too sparse.
fn array_len(entries: &[&(Lit, Lit)]) -> Option<usize> {
    let (mut max, mut n, mut array_len) = (0f64, 0f64, 0f64);
    for (k, v) in entries {
        match (k, v) {
            (Lit::Str(s), Lit::Num(len)) if s == "n" => {
                array_len = *len;
                max = max.max(*len);
            }
            (Lit::Num(k), _) if *k >= 1.0 && k.floor() == *k => {
                max = max.max(*k);
                n += 1.0;
            }
            _ => return None,
        }
    }
    if max > 10.0 && max > array_len && max > n * 2.0 {
        return None;
    }
    Some(max as usize)
}

fn quote_into(out: &mut String, s: &str) {
    out.push('"');
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c < 0x20 || c == b'"' || c == b'\\' || c == 0x7f {
            push_escaped(out, c as u32);
            i += 1;
            continue;
        }
        if let Some(len) = special_sequence(&b[i..]) {
            push_escaped(out, decode_utf8(&b[i..i + len]));
            i += len;
            continue;
        }
        let ch_len = utf8_len(c).min(b.len() - i);
        out.push_str(&s[i..i + ch_len]);
        i += ch_len;
    }
    out.push('"');
}

/// The invisible or line-breaking code points dkjson escapes so the output stays
/// safe for JavaScript.
fn special_sequence(b: &[u8]) -> Option<usize> {
    let at = |i: usize| b.get(i).copied().unwrap_or(0);
    let (c0, c1, c2) = (at(0), at(1), at(2));
    if matches!((c0, c1), (194, 128..=159 | 173) | (216, 128..=132) | (220, 143)) {
        return Some(2);
    }
    let three = matches!(
        (c0, c1, c2),
        (225, 158, 180 | 181) | (226, 128, 140..=143 | 168..=175) | (226, 129, 160..=175) | (239, 187, 191) | (239, 191, 176..=191)
    );
    three.then_some(3)
}

fn push_escaped(out: &mut String, cp: u32) {
    match cp {
        0x22 => out.push_str("\\\""),
        0x5c => out.push_str("\\\\"),
        0x08 => out.push_str("\\b"),
        0x0c => out.push_str("\\f"),
        0x0a => out.push_str("\\n"),
        0x0d => out.push_str("\\r"),
        0x09 => out.push_str("\\t"),
        _ => out.push_str(&format!("\\u{cp:04x}")),
    }
}

fn decode_utf8(b: &[u8]) -> u32 {
    match b.len() {
        2 => (b[0] as u32 - 0xc0) * 0x40 + b[1] as u32 - 0x80,
        _ => ((b[0] as u32 - 0xe0) * 0x40 + b[1] as u32 - 0x80) * 0x40 + b[2] as u32 - 0x80,
    }
}

fn utf8_len(lead: u8) -> usize {
    match lead {
        0xf0.. => 4,
        0xe0.. => 3,
        0xc0.. => 2,
        _ => 1,
    }
}

struct Parser<'a> {
    b: &'a [u8],
    i: usize,
}

impl Parser<'_> {
    fn value(&mut self) -> Result<Lit> {
        let v = match self.peek() {
            Some(b'{') => self.object()?,
            Some(b'[') => self.array()?,
            Some(b'"') => Lit::Str(self.string()?),
            Some(b't') => self.literal("true", Lit::Bool(true))?,
            Some(b'f') => self.literal("false", Lit::Bool(false))?,
            Some(b'n') => self.literal("null", Lit::Nil)?,
            Some(_) => self.number()?,
            None => bail!("unexpected end of JSON at {}", self.i),
        };
        self.ws();
        Ok(v)
    }

    fn object(&mut self) -> Result<Lit> {
        self.i += 1;
        self.ws();
        let mut t = LitTable::default();
        if self.eat(b'}') {
            return Ok(Lit::Table(t));
        }
        loop {
            self.ws();
            let key = self.string()?;
            self.ws();
            self.expect(b':')?;
            self.ws();
            let v = self.value()?;
            t.entries.retain(|(k, _)| !matches!(k, Lit::Str(s) if *s == key));
            if v != Lit::Nil {
                t.entries.push((Lit::Str(key), v));
            }
            if self.eat(b'}') {
                return Ok(Lit::Table(t));
            }
            self.expect(b',')?;
        }
    }

    fn array(&mut self) -> Result<Lit> {
        self.i += 1;
        self.ws();
        let mut t = LitTable::default();
        if self.eat(b']') {
            return Ok(Lit::Table(t));
        }
        let mut n = 0;
        loop {
            self.ws();
            let v = self.value()?;
            n += 1;
            if v != Lit::Nil {
                t.entries.push((Lit::Num(n as f64), v));
            }
            if self.eat(b']') {
                return Ok(Lit::Table(t));
            }
            self.expect(b',')?;
        }
    }

    fn string(&mut self) -> Result<String> {
        self.expect(b'"')?;
        let mut out: Vec<u8> = Vec::new();
        loop {
            let Some(c) = self.next() else { bail!("unterminated JSON string") };
            match c {
                b'"' => break,
                b'\\' => self.escape(&mut out)?,
                _ => out.push(c),
            }
        }
        Ok(String::from_utf8_lossy(&out).into_owned())
    }

    fn escape(&mut self, out: &mut Vec<u8>) -> Result<()> {
        let Some(c) = self.next() else { bail!("unterminated JSON escape") };
        let simple = match c {
            b'"' => b'"',
            b'\\' => b'\\',
            b'/' => b'/',
            b'b' => 0x08,
            b'f' => 0x0c,
            b'n' => b'\n',
            b'r' => b'\r',
            b't' => b'\t',
            b'u' => {
                let mut cp = self.hex4()?;
                if (0xd800..0xdc00).contains(&cp) && self.b[self.i..].starts_with(b"\\u") {
                    self.i += 2;
                    let low = self.hex4()?;
                    cp = 0x10000 + ((cp - 0xd800) << 10) + (low - 0xdc00);
                }
                let ch = char::from_u32(cp).unwrap_or('\u{fffd}');
                out.extend_from_slice(ch.encode_utf8(&mut [0; 4]).as_bytes());
                return Ok(());
            }
            other => other,
        };
        out.push(simple);
        Ok(())
    }

    fn hex4(&mut self) -> Result<u32> {
        let Some(h) = self.b.get(self.i..self.i + 4) else { bail!("bad \\u escape") };
        self.i += 4;
        Ok(u32::from_str_radix(std::str::from_utf8(h)?, 16)?)
    }

    fn number(&mut self) -> Result<Lit> {
        let start = self.i;
        while self.peek().is_some_and(|c| c.is_ascii_digit() || matches!(c, b'-' | b'+' | b'.' | b'e' | b'E')) {
            self.i += 1;
        }
        let s = std::str::from_utf8(&self.b[start..self.i])?;
        match s.parse::<f64>() {
            Ok(n) => Ok(Lit::Num(n)),
            Err(_) => bail!("bad JSON number {s:?} at {start}"),
        }
    }

    fn literal(&mut self, word: &str, v: Lit) -> Result<Lit> {
        if !self.b[self.i..].starts_with(word.as_bytes()) {
            bail!("unexpected JSON token at {}", self.i);
        }
        self.i += word.len();
        Ok(v)
    }

    fn ws(&mut self) {
        while self.peek().is_some_and(|c| c.is_ascii_whitespace()) {
            self.i += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.b.get(self.i).copied()
    }

    fn next(&mut self) -> Option<u8> {
        let c = self.peek()?;
        self.i += 1;
        Some(c)
    }

    fn eat(&mut self, c: u8) -> bool {
        if self.peek() != Some(c) {
            return false;
        }
        self.i += 1;
        true
    }

    fn expect(&mut self, c: u8) -> Result<()> {
        if !self.eat(c) {
            bail!("expected '{}' at {}", c as char, self.i);
        }
        Ok(())
    }
}
