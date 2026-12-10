//! Reader for Lua data chunks of the form `return <table constructor>`, such as
//! `TreeData/<version>/tree.lua`, producing JSON.
//!
//! A table whose keys are exactly `1..n` becomes an array, an empty table `[]`, and any
//! other table an object with integer keys written in decimal. Numbers with an integral
//! value become JSON integers, since Lua does not tell `2` and `2.0` apart.

use std::collections::BTreeMap;

use serde_json::{Map, Number, Value as Json};

/// Parses `return <expression>`, where the expression is a literal.
pub fn parse_return(text: &str) -> Result<Json, String> {
    let mut reader = Reader { src: text.as_bytes(), pos: 0 };
    reader.skip_trivia()?;
    if !reader.eat_word("return") {
        return Err(reader.error("expected `return`"));
    }
    let value = reader.value()?;
    reader.skip_trivia()?;
    if reader.pos < reader.src.len() {
        return Err(reader.error("trailing input"));
    }
    Ok(value.unwrap_or(Json::Null))
}

enum Key {
    Int(i64),
    Str(String),
}

struct Reader<'a> {
    src: &'a [u8],
    pos: usize,
}

impl Reader<'_> {
    /// A literal; `None` for `nil`.
    fn value(&mut self) -> Result<Option<Json>, String> {
        self.skip_trivia()?;
        match self.peek() {
            Some(b'{') => self.table().map(Some),
            Some(b'"' | b'\'') => self.quoted_string().map(|s| Some(Json::String(s))),
            Some(b'[') if self.long_bracket_level().is_some() => self.long_string().map(|s| Some(Json::String(s))),
            Some(b'-' | b'.' | b'0'..=b'9') => self.number().map(|n| Some(number(n))),
            _ if self.eat_word("true") => Ok(Some(Json::Bool(true))),
            _ if self.eat_word("false") => Ok(Some(Json::Bool(false))),
            _ if self.eat_word("nil") => Ok(None),
            _ => Err(self.error("expected a value")),
        }
    }

    fn table(&mut self) -> Result<Json, String> {
        self.pos += 1;
        let mut fields = Fields::default();
        let mut next_index = 1;
        loop {
            self.skip_trivia()?;
            if self.eat(b'}') {
                break;
            }
            let key = self.field_key()?;
            let value = self.value()?;
            let key = key.unwrap_or_else(|| {
                let k = Key::Int(next_index);
                next_index += 1;
                k
            });
            fields.set(key, value);
            self.skip_trivia()?;
            if !self.eat(b',') && !self.eat(b';') {
                if !self.eat(b'}') {
                    return Err(self.error("expected `,` or `}`"));
                }
                break;
            }
        }
        Ok(fields.into_json())
    }

    /// The `key =` / `[key] =` part of a field, consumed; `None` for a positional field.
    fn field_key(&mut self) -> Result<Option<Key>, String> {
        if self.peek() == Some(b'[') && self.long_bracket_level().is_none() {
            self.pos += 1;
            let key = match self.value()? {
                Some(Json::String(s)) => Key::Str(s),
                Some(Json::Number(n)) if let Some(i) = n.as_i64() => Key::Int(i),
                _ => return Err(self.error("unsupported table key")),
            };
            self.skip_trivia()?;
            if !self.eat(b']') {
                return Err(self.error("expected `]`"));
            }
            self.expect_assign()?;
            return Ok(Some(key));
        }
        let start = self.pos;
        let len = self.src[start..].iter().take_while(|&&c| c == b'_' || c.is_ascii_alphanumeric()).count();
        if len == 0 || self.src[start].is_ascii_digit() {
            return Ok(None);
        }
        self.pos += len;
        self.skip_trivia()?;
        if self.peek() == Some(b'=') && self.src.get(self.pos + 1) != Some(&b'=') {
            self.pos += 1;
            return Ok(Some(Key::Str(String::from_utf8_lossy(&self.src[start..start + len]).into_owned())));
        }
        self.pos = start;
        Ok(None)
    }

    fn expect_assign(&mut self) -> Result<(), String> {
        self.skip_trivia()?;
        if self.eat(b'=') { Ok(()) } else { Err(self.error("expected `=`")) }
    }

    fn quoted_string(&mut self) -> Result<String, String> {
        let quote = self.src[self.pos];
        self.pos += 1;
        let mut out = Vec::new();
        loop {
            let Some(c) = self.peek() else { return Err(self.error("unfinished string")) };
            self.pos += 1;
            match c {
                b'\\' => self.escape(&mut out)?,
                b'\n' => return Err(self.error("unfinished string")),
                c if c == quote => break,
                c => out.push(c),
            }
        }
        String::from_utf8(out).map_err(|_| self.error("string is not UTF-8"))
    }

    fn escape(&mut self, out: &mut Vec<u8>) -> Result<(), String> {
        let Some(c) = self.peek() else { return Err(self.error("unfinished escape")) };
        self.pos += 1;
        let byte = match c {
            b'a' => 7,
            b'b' => 8,
            b'f' => 12,
            b'n' | b'\n' => b'\n',
            b'r' => b'\r',
            b't' => b'\t',
            b'v' => 11,
            b'\\' | b'"' | b'\'' => c,
            b'0'..=b'9' => {
                let start = self.pos - 1;
                while self.pos - start < 3 && self.peek().is_some_and(|d| d.is_ascii_digit()) {
                    self.pos += 1;
                }
                let digits = std::str::from_utf8(&self.src[start..self.pos]).unwrap_or_default();
                digits.parse::<u8>().map_err(|_| self.error("decimal escape too large"))?
            }
            _ => return Err(self.error("unsupported escape")),
        };
        out.push(byte);
        Ok(())
    }

    /// The level of a long bracket (`[[` is 0, `[==[` is 2) opening at the cursor.
    fn long_bracket_level(&self) -> Option<usize> {
        let rest = self.src.get(self.pos + 1..)?;
        let level = rest.iter().take_while(|&&c| c == b'=').count();
        (rest.get(level) == Some(&b'[')).then_some(level)
    }

    fn long_string(&mut self) -> Result<String, String> {
        let level = self.long_bracket_level().unwrap_or_default();
        self.pos += level + 2;
        if self.peek() == Some(b'\n') {
            self.pos += 1;
        }
        let close = format!("]{}]", "=".repeat(level));
        let len = self.src[self.pos..].windows(close.len()).position(|w| w == close.as_bytes()).ok_or_else(|| self.error("unfinished long string"))?;
        let text = String::from_utf8(self.src[self.pos..self.pos + len].to_vec()).map_err(|_| self.error("string is not UTF-8"))?;
        self.pos += len + close.len();
        Ok(text)
    }

    fn number(&mut self) -> Result<f64, String> {
        let start = self.pos;
        let negative = self.eat(b'-');
        let value = if self.src[self.pos..].starts_with(b"0x") || self.src[self.pos..].starts_with(b"0X") {
            self.pos += 2;
            let digits = self.take_while(|c| c.is_ascii_hexdigit());
            u64::from_str_radix(digits, 16).map(|v| v as f64).map_err(|_| self.error("bad hex number"))?
        } else {
            self.pos = start + usize::from(negative);
            let mut end = self.pos;
            while end < self.src.len() {
                let c = self.src[end];
                let exponent_sign = matches!(c, b'+' | b'-') && matches!(self.src[end - 1], b'e' | b'E');
                if !(c.is_ascii_digit() || matches!(c, b'.' | b'e' | b'E') || exponent_sign) {
                    break;
                }
                end += 1;
            }
            let text = std::str::from_utf8(&self.src[self.pos..end]).unwrap_or_default();
            self.pos = end;
            text.parse::<f64>().map_err(|_| self.error("bad number"))?
        };
        Ok(if negative { -value } else { value })
    }

    fn take_while(&mut self, pred: impl Fn(u8) -> bool) -> &str {
        let start = self.pos;
        while self.peek().is_some_and(&pred) {
            self.pos += 1;
        }
        std::str::from_utf8(&self.src[start..self.pos]).unwrap_or_default()
    }

    fn skip_trivia(&mut self) -> Result<(), String> {
        loop {
            while self.peek().is_some_and(|c| c.is_ascii_whitespace()) {
                self.pos += 1;
            }
            if !self.src[self.pos..].starts_with(b"--") {
                return Ok(());
            }
            self.pos += 2;
            if self.peek() == Some(b'[') && self.long_bracket_level().is_some() {
                self.long_string()?;
                continue;
            }
            while self.peek().is_some_and(|c| c != b'\n') {
                self.pos += 1;
            }
        }
    }

    /// Consumes `word` when it is not the prefix of a longer name.
    fn eat_word(&mut self, word: &str) -> bool {
        let end = self.pos + word.len();
        let matches = self.src[self.pos..].starts_with(word.as_bytes())
            && !self.src.get(end).is_some_and(|&c| c == b'_' || c.is_ascii_alphanumeric());
        if matches {
            self.pos = end;
        }
        matches
    }

    fn eat(&mut self, c: u8) -> bool {
        let matches = self.peek() == Some(c);
        if matches {
            self.pos += 1;
        }
        matches
    }

    fn peek(&self) -> Option<u8> {
        self.src.get(self.pos).copied()
    }

    fn error(&self, what: &str) -> String {
        let line = self.src[..self.pos.min(self.src.len())].iter().filter(|&&c| c == b'\n').count() + 1;
        format!("{what} at line {line}")
    }
}

/// A table's fields as a constructor leaves them: a later field replaces an earlier one
/// with the same key, and a `nil` value leaves the key unset.
#[derive(Default)]
struct Fields {
    ints: BTreeMap<i64, Json>,
    strs: Map<String, Json>,
}

impl Fields {
    fn set(&mut self, key: Key, value: Option<Json>) {
        match (key, value) {
            (Key::Int(k), Some(v)) => {
                self.ints.insert(k, v);
            }
            (Key::Int(k), None) => {
                self.ints.remove(&k);
            }
            (Key::Str(k), Some(v)) => {
                self.strs.insert(k, v);
            }
            (Key::Str(k), None) => {
                self.strs.remove(&k);
            }
        }
    }

    fn into_json(self) -> Json {
        let is_sequence = self.strs.is_empty() && self.ints.keys().copied().eq(1..=self.ints.len() as i64);
        if is_sequence {
            return Json::Array(self.ints.into_values().collect());
        }
        let mut map = self.strs;
        map.extend(self.ints.into_iter().map(|(k, v)| (k.to_string(), v)));
        Json::Object(map)
    }
}

fn number(n: f64) -> Json {
    const EXACT_INTEGERS: f64 = 9_007_199_254_740_992.0;
    if n.fract() == 0.0 && n.abs() < EXACT_INTEGERS {
        return Json::Number(Number::from(n as i64));
    }
    Number::from_f64(n).map_or(Json::Null, Json::Number)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::parse_return;

    #[test]
    fn reads_table_constructors() {
        let text = r#"return {
            -- comment
            name = "a\"b\n\65",
            ["key with space"] = 'x',
            list = { 1, 2.5, -3e2, 0x10, true, false },
            sparse = { [2] = "two", [4] = "four" },
            mixed = { "first", tag = "t" },
            empty = {},
            gone = nil,
            long = [==[raw ]] text]==],
        }"#;
        let got = parse_return(text).unwrap();
        assert_eq!(got["name"], "a\"b\nA");
        assert_eq!(got["key with space"], "x");
        assert_eq!(got["list"], json!([1, 2.5, -300, 16, true, false]));
        assert_eq!(got["sparse"], json!({ "2": "two", "4": "four" }));
        assert_eq!(got["mixed"], json!({ "1": "first", "tag": "t" }));
        assert_eq!(got["empty"], json!([]));
        assert!(got.get("gone").is_none());
        assert_eq!(got["long"], "raw ]] text");
    }

    #[test]
    fn escaped_newline_continues_the_string() {
        assert_eq!(parse_return("return \"a\\\nb\"").unwrap(), json!("a\nb"));
    }
}
