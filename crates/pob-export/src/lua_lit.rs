//! Parser for Lua files that are a single literal table (`return { ... }`), such
//! as `spec.lua` and the generated stat description and mod files.

use anyhow::{Result, bail};

#[derive(Clone, Debug, PartialEq)]
pub enum Lit {
    Nil,
    Bool(bool),
    Num(f64),
    Str(String),
    Table(LitTable),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LitTable {
    /// Entries in source order; positional entries get keys 1, 2, ...
    pub entries: Vec<(Lit, Lit)>,
}

impl LitTable {
    pub fn get(&self, key: &str) -> Option<&Lit> {
        self.entries.iter().find(|(k, _)| matches!(k, Lit::Str(s) if s == key)).map(|(_, v)| v)
    }

    pub fn index(&self, i: usize) -> Option<&Lit> {
        self.entries.iter().find(|(k, _)| matches!(k, Lit::Num(n) if *n == i as f64)).map(|(_, v)| v)
    }

    /// Values at 1, 2, ... up to the first gap.
    pub fn array(&self) -> Vec<&Lit> {
        (1..).map_while(|i| self.index(i)).collect()
    }
}

impl Lit {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Lit::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_num(&self) -> Option<f64> {
        match self {
            Lit::Num(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Lit::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_table(&self) -> Option<&LitTable> {
        match self {
            Lit::Table(t) => Some(t),
            _ => None,
        }
    }
}

/// Parses `return <expr>` (leading comments allowed).
pub fn parse_return(src: &str) -> Result<Lit> {
    let mut p = Parser { s: src.as_bytes(), pos: 0 };
    p.skip_ws();
    if !p.eat_word("return") {
        bail!("expected `return` at byte {}", p.pos);
    }
    let v = p.value()?;
    p.skip_ws();
    Ok(v)
}

/// Parses a module of the shape `return function(var) var[key] = <literal> ... end`
/// (the generated `Data/Bases/*.lua`), returning the assignments in source order.
pub fn parse_assignment_function(src: &str, var: &str) -> Result<Vec<(Lit, Lit)>> {
    let mut p = Parser { s: src.as_bytes(), pos: 0 };
    p.skip_ws();
    if !p.eat_word("return") {
        bail!("expected `return` at byte {}", p.pos);
    }
    p.skip_ws();
    if !p.eat_word("function") {
        bail!("expected `function` at byte {}", p.pos);
    }
    for token in ["(", var, ")"] {
        p.skip_ws();
        if !p.s[p.pos..].starts_with(token.as_bytes()) {
            bail!("expected `{token}` at byte {}", p.pos);
        }
        p.pos += token.len();
    }
    let mut out = Vec::new();
    loop {
        p.skip_ws();
        if p.eat_word("end") {
            return Ok(out);
        }
        if !p.eat_word(var) {
            bail!("expected `{var}[...] =` at byte {}", p.pos);
        }
        p.skip_ws();
        let Some(key) = p.key()? else { bail!("expected `[key] =` at byte {}", p.pos) };
        let value = p.value()?;
        out.push((key, value));
    }
}

struct Parser<'a> {
    s: &'a [u8],
    pos: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.s.get(self.pos).copied()
    }

    fn skip_ws(&mut self) {
        loop {
            while self.peek().is_some_and(|c| c.is_ascii_whitespace()) {
                self.pos += 1;
            }
            if !self.s[self.pos..].starts_with(b"--") {
                return;
            }
            self.pos += 2;
            if let Some(level) = self.long_bracket_level() {
                self.long_string_body(level);
                continue;
            }
            while self.peek().is_some_and(|c| c != b'\n') {
                self.pos += 1;
            }
        }
    }

    fn eat_word(&mut self, w: &str) -> bool {
        let end = self.pos + w.len();
        if self.s.get(self.pos..end) != Some(w.as_bytes()) {
            return false;
        }
        if self.s.get(end).is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_') {
            return false;
        }
        self.pos = end;
        true
    }

    fn value(&mut self) -> Result<Lit> {
        self.skip_ws();
        let Some(c) = self.peek() else { bail!("unexpected end of input") };
        match c {
            b'{' => self.table(),
            b'"' | b'\'' => Ok(Lit::Str(self.quoted()?)),
            b'[' => match self.long_bracket_level() {
                Some(level) => Ok(Lit::Str(self.long_string_body(level))),
                None => bail!("unexpected `[` at byte {}", self.pos),
            },
            b'-' | b'.' | b'0'..=b'9' => self.number(),
            _ if self.eat_word("true") => Ok(Lit::Bool(true)),
            _ if self.eat_word("false") => Ok(Lit::Bool(false)),
            _ if self.eat_word("nil") => Ok(Lit::Nil),
            _ if self.eat_word("math.huge") => Ok(Lit::Num(f64::INFINITY)),
            _ => bail!("unexpected `{}` at byte {}", c as char, self.pos),
        }
    }

    fn table(&mut self) -> Result<Lit> {
        self.pos += 1;
        let mut t = LitTable::default();
        let mut next_index = 1;
        loop {
            self.skip_ws();
            match self.peek() {
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Lit::Table(t));
                }
                Some(b',' | b';') => {
                    self.pos += 1;
                    continue;
                }
                None => bail!("unterminated table"),
                _ => {}
            }
            if let Some(key) = self.key()? {
                let v = self.value()?;
                t.entries.push((key, v));
            } else {
                let v = self.value()?;
                t.entries.push((Lit::Num(next_index as f64), v));
                next_index += 1;
            }
        }
    }

    /// `name =` or `[expr] =`; restores the position when neither is present.
    fn key(&mut self) -> Result<Option<Lit>> {
        let start = self.pos;
        if self.peek() == Some(b'[') && self.long_bracket_level().is_none() {
            self.pos += 1;
            let k = self.value()?;
            self.skip_ws();
            if self.peek() != Some(b']') {
                bail!("expected `]` at byte {}", self.pos);
            }
            self.pos += 1;
            self.skip_ws();
            if self.peek() != Some(b'=') {
                bail!("expected `=` at byte {}", self.pos);
            }
            self.pos += 1;
            return Ok(Some(k));
        }
        self.pos = start;
        let ident_end = self.s[self.pos..]
            .iter()
            .position(|c| !(c.is_ascii_alphanumeric() || *c == b'_'))
            .map_or(self.s.len(), |n| self.pos + n);
        if ident_end == self.pos || self.s[self.pos].is_ascii_digit() {
            return Ok(None);
        }
        let name = String::from_utf8_lossy(&self.s[self.pos..ident_end]).into_owned();
        self.pos = ident_end;
        self.skip_ws();
        if self.peek() == Some(b'=') && self.s.get(self.pos + 1) != Some(&b'=') {
            self.pos += 1;
            return Ok(Some(Lit::Str(name)));
        }
        self.pos = start;
        Ok(None)
    }

    fn number(&mut self) -> Result<Lit> {
        let start = self.pos;
        let neg = self.peek() == Some(b'-');
        if neg {
            self.pos += 1;
            self.skip_ws();
            if self.eat_word("math.huge") {
                return Ok(Lit::Num(f64::NEG_INFINITY));
            }
        }
        let num_start = self.pos;
        if self.s[self.pos..].starts_with(b"0x") || self.s[self.pos..].starts_with(b"0X") {
            self.pos += 2;
            while self.peek().is_some_and(|c| c.is_ascii_hexdigit()) {
                self.pos += 1;
            }
            let digits = std::str::from_utf8(&self.s[num_start + 2..self.pos])?;
            let v = u64::from_str_radix(digits, 16)? as f64;
            return Ok(Lit::Num(if neg { -v } else { v }));
        }
        while self.peek().is_some_and(|c| c.is_ascii_digit() || matches!(c, b'.' | b'e' | b'E')) {
            let was_exp = matches!(self.peek(), Some(b'e' | b'E'));
            self.pos += 1;
            if was_exp && matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
        }
        let text = std::str::from_utf8(&self.s[num_start..self.pos])?;
        let Ok(v) = text.parse::<f64>() else { bail!("bad number at byte {start}") };
        Ok(Lit::Num(if neg { -v } else { v }))
    }

    fn quoted(&mut self) -> Result<String> {
        let quote = self.s[self.pos];
        self.pos += 1;
        let mut out = Vec::new();
        loop {
            let Some(c) = self.peek() else { bail!("unterminated string") };
            self.pos += 1;
            if c == quote {
                break;
            }
            if c != b'\\' {
                out.push(c);
                continue;
            }
            let Some(e) = self.peek() else { bail!("unterminated escape") };
            self.pos += 1;
            match e {
                b'n' => out.push(b'\n'),
                b't' => out.push(b'\t'),
                b'r' => out.push(b'\r'),
                b'a' => out.push(7),
                b'b' => out.push(8),
                b'f' => out.push(12),
                b'v' => out.push(11),
                b'\n' => out.push(b'\n'),
                b'0'..=b'9' => {
                    let mut v = (e - b'0') as u32;
                    for _ in 0..2 {
                        match self.peek() {
                            Some(d @ b'0'..=b'9') => {
                                v = v * 10 + (d - b'0') as u32;
                                self.pos += 1;
                            }
                            _ => break,
                        }
                    }
                    out.push(v as u8);
                }
                other => out.push(other),
            }
        }
        Ok(String::from_utf8_lossy(&out).into_owned())
    }

    /// At `[` followed by `=`* and `[`: consumes the opener and returns its level.
    fn long_bracket_level(&mut self) -> Option<usize> {
        if self.peek() != Some(b'[') {
            return None;
        }
        let mut i = self.pos + 1;
        while self.s.get(i) == Some(&b'=') {
            i += 1;
        }
        if self.s.get(i) != Some(&b'[') {
            return None;
        }
        let level = i - self.pos - 1;
        self.pos = i + 1;
        Some(level)
    }

    fn long_string_body(&mut self, level: usize) -> String {
        let close = format!("]{}]", "=".repeat(level));
        if self.peek() == Some(b'\r') {
            self.pos += 1;
        }
        if self.peek() == Some(b'\n') {
            self.pos += 1;
        }
        let rest = &self.s[self.pos..];
        let end = rest.windows(close.len()).position(|w| w == close.as_bytes()).unwrap_or(rest.len());
        let body = String::from_utf8_lossy(&rest[..end]).into_owned();
        self.pos = (self.pos + end + close.len()).min(self.s.len());
        body
    }
}
