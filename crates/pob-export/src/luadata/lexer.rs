//! Lua 5.1 tokens, with LuaJIT's string escapes and newline handling.

use anyhow::{Result, bail};

#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    Name(String),
    Str(Vec<u8>),
    Num(f64),
    /// A keyword or an operator.
    Sym(&'static str),
    Eof,
}

#[derive(Clone, Debug)]
pub struct Token {
    pub tok: Tok,
    pub line: u32,
}

const KEYWORDS: &[&str] = &[
    "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "if", "in", "local", "nil", "not", "or", "repeat",
    "return", "then", "true", "until", "while",
];

/// Longest first, so `...` wins over `..` and `.`.
const SYMBOLS: &[&str] = &[
    "...", "..", "==", "~=", "<=", ">=", "::", "+", "-", "*", "/", "%", "^", "#", "<", ">", "=", "(", ")", "{", "}", "[", "]", ";", ":", ",", ".",
];

pub fn tokenize(src: &[u8]) -> Result<Vec<Token>> {
    let mut lexer = Lexer { src, pos: 0, line: 1 };
    let mut out = Vec::new();
    loop {
        let token = lexer.next()?;
        let eof = token.tok == Tok::Eof;
        out.push(token);
        if eof {
            return Ok(out);
        }
    }
}

struct Lexer<'a> {
    src: &'a [u8],
    pos: usize,
    line: u32,
}

impl Lexer<'_> {
    fn next(&mut self) -> Result<Token> {
        self.skip_trivia()?;
        let line = self.line;
        let Some(c) = self.peek(0) else { return Ok(Token { tok: Tok::Eof, line }) };
        let tok = match c {
            b'"' | b'\'' => Tok::Str(self.quoted()?),
            b'[' if self.long_bracket_level().is_some() => Tok::Str(self.long_bracket()?),
            b'0'..=b'9' => Tok::Num(self.number()?),
            b'.' if self.peek(1).is_some_and(|d| d.is_ascii_digit()) => Tok::Num(self.number()?),
            c if c == b'_' || c.is_ascii_alphabetic() => {
                let start = self.pos;
                while self.peek(0).is_some_and(|c| c == b'_' || c.is_ascii_alphanumeric()) {
                    self.pos += 1;
                }
                let word = std::str::from_utf8(&self.src[start..self.pos]).expect("ASCII");
                match KEYWORDS.iter().find(|k| **k == word) {
                    Some(k) => Tok::Sym(k),
                    None => Tok::Name(word.to_string()),
                }
            }
            _ => {
                let Some(sym) = SYMBOLS.iter().find(|s| self.src[self.pos..].starts_with(s.as_bytes())) else {
                    bail!("unexpected character {:?} at line {}", c as char, self.line);
                };
                self.pos += sym.len();
                Tok::Sym(sym)
            }
        };
        Ok(Token { tok, line })
    }

    fn skip_trivia(&mut self) -> Result<()> {
        loop {
            match self.peek(0) {
                Some(b'\n' | b'\r') => self.newline(),
                Some(c) if c.is_ascii_whitespace() => self.pos += 1,
                Some(b'-') if self.peek(1) == Some(b'-') => {
                    self.pos += 2;
                    if self.peek(0) == Some(b'[') && self.long_bracket_level().is_some() {
                        self.long_bracket()?;
                        continue;
                    }
                    while self.peek(0).is_some_and(|c| c != b'\n' && c != b'\r') {
                        self.pos += 1;
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    /// Consumes `\n`, `\r`, `\r\n` or `\n\r` as one line break.
    fn newline(&mut self) {
        let first = self.src[self.pos];
        self.pos += 1;
        if self.peek(0).is_some_and(|c| (c == b'\n' || c == b'\r') && c != first) {
            self.pos += 1;
        }
        self.line += 1;
    }

    fn quoted(&mut self) -> Result<Vec<u8>> {
        let quote = self.src[self.pos];
        self.pos += 1;
        let mut out = Vec::new();
        loop {
            let Some(c) = self.peek(0) else { bail!("unfinished string at line {}", self.line) };
            match c {
                b'\n' | b'\r' => bail!("unfinished string at line {}", self.line),
                b'\\' => {
                    self.pos += 1;
                    self.escape(&mut out)?;
                }
                c if c == quote => {
                    self.pos += 1;
                    return Ok(out);
                }
                c => {
                    out.push(c);
                    self.pos += 1;
                }
            }
        }
    }

    fn escape(&mut self, out: &mut Vec<u8>) -> Result<()> {
        let Some(c) = self.peek(0) else { bail!("unfinished escape at line {}", self.line) };
        let byte = match c {
            b'a' => 7,
            b'b' => 8,
            b'f' => 12,
            b'n' => b'\n',
            b'r' => b'\r',
            b't' => b'\t',
            b'v' => 11,
            b'\\' | b'"' | b'\'' => c,
            b'\n' | b'\r' => {
                self.newline();
                out.push(b'\n');
                return Ok(());
            }
            b'x' => {
                let hex = self.src.get(self.pos + 1..self.pos + 3).and_then(|h| std::str::from_utf8(h).ok());
                let Some(byte) = hex.and_then(|h| u8::from_str_radix(h, 16).ok()) else { bail!("bad \\x escape at line {}", self.line) };
                self.pos += 3;
                out.push(byte);
                return Ok(());
            }
            b'z' => {
                self.pos += 1;
                while let Some(c) = self.peek(0).filter(u8::is_ascii_whitespace) {
                    if c == b'\n' || c == b'\r' { self.newline() } else { self.pos += 1 }
                }
                return Ok(());
            }
            b'0'..=b'9' => {
                let start = self.pos;
                while self.pos - start < 3 && self.peek(0).is_some_and(|d| d.is_ascii_digit()) {
                    self.pos += 1;
                }
                let value: u32 = std::str::from_utf8(&self.src[start..self.pos])?.parse()?;
                let Ok(byte) = u8::try_from(value) else { bail!("decimal escape too large at line {}", self.line) };
                out.push(byte);
                return Ok(());
            }
            _ => bail!("invalid escape \\{} at line {}", c as char, self.line),
        };
        self.pos += 1;
        out.push(byte);
        Ok(())
    }

    /// The level of a long bracket (`[[` is 0, `[==[` is 2) opening at the cursor.
    fn long_bracket_level(&self) -> Option<usize> {
        let rest = self.src.get(self.pos + 1..)?;
        let level = rest.iter().take_while(|&&c| c == b'=').count();
        (rest.get(level) == Some(&b'[')).then_some(level)
    }

    /// A long string or comment body; line breaks inside read as `\n`, and one directly
    /// after the opening bracket is dropped.
    fn long_bracket(&mut self) -> Result<Vec<u8>> {
        let level = self.long_bracket_level().unwrap_or_default();
        self.pos += level + 2;
        if matches!(self.peek(0), Some(b'\n' | b'\r')) {
            self.newline();
        }
        let mut out = Vec::new();
        loop {
            match self.peek(0) {
                None => bail!("unfinished long string at line {}", self.line),
                Some(b']') if self.closes_long_bracket(level) => {
                    self.pos += level + 2;
                    return Ok(out);
                }
                Some(b'\n' | b'\r') => {
                    self.newline();
                    out.push(b'\n');
                }
                Some(c) => {
                    out.push(c);
                    self.pos += 1;
                }
            }
        }
    }

    fn closes_long_bracket(&self, level: usize) -> bool {
        let rest = &self.src[self.pos + 1..];
        rest.len() > level && rest[..level].iter().all(|&c| c == b'=') && rest[level] == b']'
    }

    fn number(&mut self) -> Result<f64> {
        let start = self.pos;
        if self.src[self.pos..].starts_with(b"0x") || self.src[self.pos..].starts_with(b"0X") {
            self.pos += 2;
            while self.peek(0).is_some_and(|c| c.is_ascii_hexdigit()) {
                self.pos += 1;
            }
            let digits = std::str::from_utf8(&self.src[start + 2..self.pos])?;
            return Ok(u64::from_str_radix(digits, 16).map_err(|_| anyhow::anyhow!("bad hex number at line {}", self.line))? as f64);
        }
        while let Some(c) = self.peek(0) {
            let exponent_sign = matches!(c, b'+' | b'-') && matches!(self.src[self.pos - 1], b'e' | b'E');
            if !(c.is_ascii_digit() || matches!(c, b'.' | b'e' | b'E') || exponent_sign) {
                break;
            }
            self.pos += 1;
        }
        let text = std::str::from_utf8(&self.src[start..self.pos])?;
        text.parse().map_err(|_| anyhow::anyhow!("bad number {text:?} at line {}", self.line))
    }

    fn peek(&self, offset: usize) -> Option<u8> {
        self.src.get(self.pos + offset).copied()
    }
}
