//! Lua 5.1 / LuaJIT string patterns: `find`, `match`, `gmatch` and `gsub`.
//!
//! This is a direct port of LuaJIT's `lib_string.c` matcher so that results are
//! byte-identical to the original Path of Building, which relies on Lua patterns
//! (not regular expressions) for mod parsing and most text handling.
//!
//! Semantics worth knowing:
//! - Matching is byte-oriented. Character classes (`%a`, `%d`, ...) follow the C
//!   locale, so bytes >= 0x80 are never letters, digits, spaces or punctuation.
//! - Positions exposed to callers are 1-based, as in Lua.
//! - Malformed patterns are programming errors: the plain functions panic with the
//!   same message Lua would raise, and the `try_` variants return [`PatternError`].

use std::borrow::Cow;
use std::fmt;

const MAX_CAPTURES: usize = 32;
const MAX_RECURSION: usize = 200;
const ESC: u8 = b'%';
const SPECIALS: &[u8] = b"^$*+?.([%-";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PatternError {
    MalformedEndsWithEscape,
    MalformedMissingBracket,
    MissingBracketAfterFrontier,
    UnbalancedPattern,
    TooManyCaptures,
    InvalidCaptureIndex,
    InvalidPatternCapture,
    UnfinishedCapture,
    TooComplex,
}

impl fmt::Display for PatternError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::MalformedEndsWithEscape => "malformed pattern (ends with '%')",
            Self::MalformedMissingBracket => "malformed pattern (missing ']')",
            Self::MissingBracketAfterFrontier => "missing '[' after '%f' in pattern",
            Self::UnbalancedPattern => "unbalanced pattern",
            Self::TooManyCaptures => "too many captures",
            Self::InvalidCaptureIndex => "invalid capture index",
            Self::InvalidPatternCapture => "invalid pattern capture",
            Self::UnfinishedCapture => "unfinished capture",
            Self::TooComplex => "pattern too complex",
        })
    }
}

impl std::error::Error for PatternError {}

type PResult<T> = Result<T, PatternError>;

/// A single capture: either a substring or a position capture `()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Capture<'s> {
    Str(&'s [u8]),
    /// 1-based position in the subject.
    Position(usize),
}

impl<'s> Capture<'s> {
    pub fn as_bytes(&self) -> Option<&'s [u8]> {
        match *self {
            Capture::Str(b) => Some(b),
            Capture::Position(_) => None,
        }
    }

    /// The capture as text. Position captures render as their decimal position,
    /// which is how Lua coerces them when concatenated or substituted.
    pub fn text(&self) -> Cow<'s, str> {
        match *self {
            Capture::Str(b) => String::from_utf8_lossy(b),
            Capture::Position(p) => Cow::Owned(p.to_string()),
        }
    }

    pub fn position(&self) -> Option<usize> {
        match *self {
            Capture::Position(p) => Some(p),
            Capture::Str(_) => None,
        }
    }
}

/// The values a successful match yields: the explicit captures, or the whole match
/// when the pattern has none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Captures<'s> {
    items: Vec<Capture<'s>>,
}

impl<'s> Captures<'s> {
    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn get(&self, i: usize) -> Option<Capture<'s>> {
        self.items.get(i).copied()
    }

    /// Text of capture `i` (0-based). Panics if out of range.
    pub fn str(&self, i: usize) -> Cow<'s, str> {
        self.items[i].text()
    }

    pub fn iter(&self) -> impl Iterator<Item = Capture<'s>> + '_ {
        self.items.iter().copied()
    }

    pub fn as_slice(&self) -> &[Capture<'s>] {
        &self.items
    }

    /// All captures as owned strings.
    pub fn strings(&self) -> Vec<String> {
        self.items.iter().map(|c| c.text().into_owned()).collect()
    }
}

impl<'s> std::ops::Index<usize> for Captures<'s> {
    type Output = Capture<'s>;
    fn index(&self, i: usize) -> &Capture<'s> {
        &self.items[i]
    }
}

/// Result of [`find`]: 1-based inclusive bounds plus any explicit captures.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found<'s> {
    pub start: usize,
    pub end: usize,
    pub captures: Vec<Capture<'s>>,
}

// ---------------------------------------------------------------------------
// Public API

/// `string.find(s, pat, init, plain)`.
pub fn find<'s>(s: &'s str, pat: &str, init: i64, plain: bool) -> Option<Found<'s>> {
    try_find(s.as_bytes(), pat.as_bytes(), init, plain).unwrap_or_else(|e| panic!("{e} in pattern {pat:?}"))
}

pub fn try_find<'s>(s: &'s [u8], pat: &[u8], init: i64, plain: bool) -> PResult<Option<Found<'s>>> {
    let st = start_index(s.len(), init);
    if plain || !has_specials(pat) {
        return Ok(memfind(&s[st..], pat).map(|i| Found {
            start: st + i + 1,
            end: st + i + pat.len(),
            captures: Vec::new(),
        }));
    }
    let (anchor, pat) = strip_anchor(pat);
    let mut ms = MatchState::new(s, pat);
    let mut s1 = st;
    loop {
        ms.reset();
        if let Some(e) = ms.do_match(s1, 0)? {
            return Ok(Some(Found {
                start: s1 + 1,
                end: e,
                captures: ms.captures(None)?,
            }));
        }
        s1 += 1;
        if s1 > s.len() || anchor {
            return Ok(None);
        }
    }
}

/// `string.match(s, pat)`.
pub fn matches<'s>(s: &'s str, pat: &str) -> Option<Captures<'s>> {
    match_at(s, pat, 1)
}

/// `string.match(s, pat, init)`.
pub fn match_at<'s>(s: &'s str, pat: &str, init: i64) -> Option<Captures<'s>> {
    try_match(s.as_bytes(), pat.as_bytes(), init).unwrap_or_else(|e| panic!("{e} in pattern {pat:?}"))
}

pub fn try_match<'s>(s: &'s [u8], pat: &[u8], init: i64) -> PResult<Option<Captures<'s>>> {
    let st = start_index(s.len(), init);
    let (anchor, pat) = strip_anchor(pat);
    let mut ms = MatchState::new(s, pat);
    let mut s1 = st;
    loop {
        ms.reset();
        if let Some(e) = ms.do_match(s1, 0)? {
            return Ok(Some(Captures { items: ms.captures(Some((s1, e)))? }));
        }
        s1 += 1;
        if s1 > s.len() || anchor {
            return Ok(None);
        }
    }
}

/// `string.gmatch(s, pat)`. As in Lua 5.1 / LuaJIT, a leading `^` is not an
/// anchor here and matches a literal `^`.
pub fn gmatch<'s, 'p>(s: &'s str, pat: &'p str) -> GMatch<'s, 'p> {
    GMatch { src: s.as_bytes(), pat: pat.as_bytes(), pos: 0, done: false }
}

pub struct GMatch<'s, 'p> {
    src: &'s [u8],
    pat: &'p [u8],
    pos: usize,
    done: bool,
}

impl<'s> Iterator for GMatch<'s, '_> {
    type Item = Captures<'s>;

    fn next(&mut self) -> Option<Captures<'s>> {
        if self.done {
            return None;
        }
        let mut ms = MatchState::new(self.src, self.pat);
        let mut src = self.pos;
        while src <= self.src.len() {
            ms.reset();
            match ms.do_match(src, 0) {
                Ok(Some(e)) => {
                    self.pos = if e == src { e + 1 } else { e };
                    return Some(Captures {
                        items: ms.captures(Some((src, e))).unwrap_or_else(|err| panic!("{err}")),
                    });
                }
                Ok(None) => src += 1,
                Err(err) => panic!("{err} in pattern {:?}", String::from_utf8_lossy(self.pat)),
            }
        }
        self.done = true;
        None
    }
}

/// Replacement for [`gsub`].
pub enum Repl<'r> {
    /// Template string supporting `%0`-`%9` and `%%`.
    Str(&'r str),
    /// Called with the captures (or the whole match when there are none). Returning
    /// `None` keeps the original match, like returning `nil`/`false` in Lua.
    Func(&'r mut dyn FnMut(&Captures<'_>) -> Option<String>),
}

/// `string.gsub(s, pat, repl[, max])`. Returns the new string and the number of
/// substitutions made.
pub fn gsub(s: &str, pat: &str, repl: Repl<'_>, max: Option<usize>) -> (String, usize) {
    let (bytes, n) =
        try_gsub(s.as_bytes(), pat.as_bytes(), repl, max).unwrap_or_else(|e| panic!("{e} in pattern {pat:?}"));
    (bytes_to_string(bytes), n)
}

/// Convenience: `gsub` with a template string, returning only the new string.
pub fn replace(s: &str, pat: &str, repl: &str) -> String {
    gsub(s, pat, Repl::Str(repl), None).0
}

/// Convenience: `gsub` with a function, returning only the new string.
pub fn replace_with(s: &str, pat: &str, mut f: impl FnMut(&Captures<'_>) -> Option<String>) -> String {
    gsub(s, pat, Repl::Func(&mut f), None).0
}

pub fn try_gsub(src: &[u8], pat: &[u8], mut repl: Repl<'_>, max: Option<usize>) -> PResult<(Vec<u8>, usize)> {
    let max_s = max.unwrap_or(src.len() + 1);
    let (anchor, pat) = strip_anchor(pat);
    let mut ms = MatchState::new(src, pat);
    let mut out = Vec::with_capacity(src.len());
    let mut pos = 0;
    let mut n = 0;
    while n < max_s {
        ms.reset();
        let e = ms.do_match(pos, 0)?;
        if let Some(e) = e {
            n += 1;
            ms.add_value(&mut out, pos, e, &mut repl)?;
        }
        match e {
            Some(e) if e > pos => pos = e,
            _ if pos < src.len() => {
                out.push(src[pos]);
                pos += 1;
            }
            _ => break,
        }
        if anchor {
            break;
        }
    }
    out.extend_from_slice(&src[pos..]);
    Ok((out, n))
}

/// Escapes `s` so it matches literally. Every ASCII punctuation character is
/// prefixed with `%`, which Lua always treats as a literal.
pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if c.is_ascii_punctuation() {
            out.push('%');
        }
        out.push(c);
    }
    out
}

// ---------------------------------------------------------------------------
// Matcher

#[derive(Clone, Copy)]
enum CapLen {
    Unfinished,
    Position,
    Len(usize),
}

struct MatchState<'s, 'p> {
    src: &'s [u8],
    pat: &'p [u8],
    level: usize,
    depth: usize,
    capture: [(usize, CapLen); MAX_CAPTURES],
}

impl<'s, 'p> MatchState<'s, 'p> {
    fn new(src: &'s [u8], pat: &'p [u8]) -> Self {
        Self { src, pat, level: 0, depth: 0, capture: [(0, CapLen::Unfinished); MAX_CAPTURES] }
    }

    fn reset(&mut self) {
        self.level = 0;
        self.depth = 0;
    }

    /// Pattern byte at `i`, or NUL past the end (C strings are NUL-terminated).
    #[inline]
    fn p(&self, i: usize) -> u8 {
        self.pat.get(i).copied().unwrap_or(0)
    }

    /// Subject byte at `i`, or NUL at/after the end.
    #[inline]
    fn s(&self, i: usize) -> u8 {
        self.src.get(i).copied().unwrap_or(0)
    }

    fn do_match(&mut self, s: usize, p: usize) -> PResult<Option<usize>> {
        self.depth += 1;
        if self.depth > MAX_RECURSION {
            return Err(PatternError::TooComplex);
        }
        let r = self.match_inner(s, p);
        self.depth -= 1;
        r
    }

    fn match_inner(&mut self, mut s: usize, mut p: usize) -> PResult<Option<usize>> {
        loop {
            if p >= self.pat.len() {
                return Ok(Some(s));
            }
            match self.pat[p] {
                b'(' => {
                    return if self.p(p + 1) == b')' {
                        self.start_capture(s, p + 2, CapLen::Position)
                    } else {
                        self.start_capture(s, p + 1, CapLen::Unfinished)
                    };
                }
                b')' => return self.end_capture(s, p + 1),
                b'$' if p + 1 == self.pat.len() => {
                    return Ok(if s == self.src.len() { Some(s) } else { None });
                }
                ESC if self.p(p + 1) == b'b' => match self.match_balance(s, p + 2)? {
                    Some(ns) => {
                        s = ns;
                        p += 4;
                        continue;
                    }
                    None => return Ok(None),
                },
                ESC if self.p(p + 1) == b'f' => {
                    p += 2;
                    if self.p(p) != b'[' {
                        return Err(PatternError::MissingBracketAfterFrontier);
                    }
                    let ep = self.class_end(p)?;
                    let prev = if s == 0 { 0 } else { self.s(s - 1) };
                    if self.match_bracket_class(prev, p, ep - 1) || !self.match_bracket_class(self.s(s), p, ep - 1) {
                        return Ok(None);
                    }
                    p = ep;
                    continue;
                }
                ESC if self.p(p + 1).is_ascii_digit() => match self.match_capture(s, self.p(p + 1))? {
                    Some(ns) => {
                        s = ns;
                        p += 2;
                        continue;
                    }
                    None => return Ok(None),
                },
                _ => {
                    let ep = self.class_end(p)?;
                    let m = s < self.src.len() && self.single_match(self.src[s], p, ep);
                    match self.p(ep) {
                        b'?' => {
                            if m {
                                if let Some(res) = self.do_match(s + 1, ep + 1)? {
                                    return Ok(Some(res));
                                }
                            }
                            p = ep + 1;
                            continue;
                        }
                        b'*' => return self.max_expand(s, p, ep),
                        b'+' => return if m { self.max_expand(s + 1, p, ep) } else { Ok(None) },
                        b'-' => return self.min_expand(s, p, ep),
                        _ => {
                            if !m {
                                return Ok(None);
                            }
                            s += 1;
                            p = ep;
                            continue;
                        }
                    }
                }
            }
        }
    }

    fn class_end(&self, mut p: usize) -> PResult<usize> {
        let c = self.p(p);
        p += 1;
        match c {
            ESC => {
                if p >= self.pat.len() {
                    return Err(PatternError::MalformedEndsWithEscape);
                }
                Ok(p + 1)
            }
            b'[' => {
                if self.p(p) == b'^' {
                    p += 1;
                }
                loop {
                    if p >= self.pat.len() {
                        return Err(PatternError::MalformedMissingBracket);
                    }
                    let c = self.pat[p];
                    p += 1;
                    if c == ESC && p < self.pat.len() {
                        p += 1;
                    }
                    if self.p(p) == b']' {
                        break;
                    }
                }
                Ok(p + 1)
            }
            _ => Ok(p),
        }
    }

    fn single_match(&self, c: u8, p: usize, ep: usize) -> bool {
        match self.pat[p] {
            b'.' => true,
            ESC => match_class(c, self.p(p + 1)),
            b'[' => self.match_bracket_class(c, p, ep - 1),
            pc => pc == c,
        }
    }

    /// `p` points at `[`, `ec` at the closing `]`.
    fn match_bracket_class(&self, c: u8, mut p: usize, ec: usize) -> bool {
        let mut sig = true;
        if self.p(p + 1) == b'^' {
            sig = false;
            p += 1;
        }
        loop {
            p += 1;
            if p >= ec {
                break;
            }
            if self.pat[p] == ESC {
                p += 1;
                if match_class(c, self.p(p)) {
                    return sig;
                }
            } else if self.p(p + 1) == b'-' && p + 2 < ec {
                p += 2;
                if self.pat[p - 2] <= c && c <= self.pat[p] {
                    return sig;
                }
            } else if self.pat[p] == c {
                return sig;
            }
        }
        !sig
    }

    fn match_balance(&self, s: usize, p: usize) -> PResult<Option<usize>> {
        if p >= self.pat.len() || p + 1 >= self.pat.len() {
            return Err(PatternError::UnbalancedPattern);
        }
        if self.s(s) != self.pat[p] {
            return Ok(None);
        }
        let (b, e) = (self.pat[p], self.pat[p + 1]);
        let mut cont = 1;
        let mut s = s;
        loop {
            s += 1;
            if s >= self.src.len() {
                return Ok(None);
            }
            let c = self.src[s];
            if c == e {
                cont -= 1;
                if cont == 0 {
                    return Ok(Some(s + 1));
                }
            } else if c == b {
                cont += 1;
            }
        }
    }

    fn max_expand(&mut self, s: usize, p: usize, ep: usize) -> PResult<Option<usize>> {
        let mut i = 0;
        while s + i < self.src.len() && self.single_match(self.src[s + i], p, ep) {
            i += 1;
        }
        loop {
            if let Some(res) = self.do_match(s + i, ep + 1)? {
                return Ok(Some(res));
            }
            if i == 0 {
                return Ok(None);
            }
            i -= 1;
        }
    }

    fn min_expand(&mut self, mut s: usize, p: usize, ep: usize) -> PResult<Option<usize>> {
        loop {
            if let Some(res) = self.do_match(s, ep + 1)? {
                return Ok(Some(res));
            }
            if s < self.src.len() && self.single_match(self.src[s], p, ep) {
                s += 1;
            } else {
                return Ok(None);
            }
        }
    }

    fn start_capture(&mut self, s: usize, p: usize, what: CapLen) -> PResult<Option<usize>> {
        let level = self.level;
        if level >= MAX_CAPTURES {
            return Err(PatternError::TooManyCaptures);
        }
        self.capture[level] = (s, what);
        self.level = level + 1;
        let res = self.do_match(s, p)?;
        if res.is_none() {
            self.level -= 1;
        }
        Ok(res)
    }

    fn end_capture(&mut self, s: usize, p: usize) -> PResult<Option<usize>> {
        let l = self.capture_to_close()?;
        self.capture[l].1 = CapLen::Len(s - self.capture[l].0);
        let res = self.do_match(s, p)?;
        if res.is_none() {
            self.capture[l].1 = CapLen::Unfinished;
        }
        Ok(res)
    }

    fn capture_to_close(&self) -> PResult<usize> {
        (0..self.level)
            .rev()
            .find(|&l| matches!(self.capture[l].1, CapLen::Unfinished))
            .ok_or(PatternError::InvalidPatternCapture)
    }

    fn match_capture(&self, s: usize, digit: u8) -> PResult<Option<usize>> {
        let l = (digit as usize).wrapping_sub(b'1' as usize);
        if l >= self.level {
            return Err(PatternError::InvalidCaptureIndex);
        }
        let (init, len) = self.capture[l];
        let len = match len {
            CapLen::Unfinished => return Err(PatternError::InvalidCaptureIndex),
            CapLen::Position => return Ok(None),
            CapLen::Len(n) => n,
        };
        if self.src.len() - s >= len && self.src[init..init + len] == self.src[s..s + len] {
            Ok(Some(s + len))
        } else {
            Ok(None)
        }
    }

    fn one_capture(&self, i: usize, whole: Option<(usize, usize)>) -> PResult<Capture<'s>> {
        if i >= self.level {
            return match (i, whole) {
                (0, Some((s, e))) => Ok(Capture::Str(&self.src[s..e])),
                _ => Err(PatternError::InvalidCaptureIndex),
            };
        }
        let (init, len) = self.capture[i];
        match len {
            CapLen::Unfinished => Err(PatternError::UnfinishedCapture),
            CapLen::Position => Ok(Capture::Position(init + 1)),
            CapLen::Len(n) => Ok(Capture::Str(&self.src[init..init + n])),
        }
    }

    /// Lua's `push_captures`: with `whole` set and no explicit captures, yields the
    /// whole match; without `whole` (as in `find`) yields only explicit captures.
    fn captures(&self, whole: Option<(usize, usize)>) -> PResult<Vec<Capture<'s>>> {
        let n = if self.level == 0 && whole.is_some() { 1 } else { self.level };
        (0..n).map(|i| self.one_capture(i, whole)).collect()
    }

    fn add_value(&self, out: &mut Vec<u8>, s: usize, e: usize, repl: &mut Repl<'_>) -> PResult<()> {
        match repl {
            Repl::Str(news) => {
                let news = news.as_bytes();
                let mut i = 0;
                while i < news.len() {
                    let c = news[i];
                    if c != ESC {
                        out.push(c);
                        i += 1;
                        continue;
                    }
                    i += 1;
                    let d = news.get(i).copied().unwrap_or(0);
                    if !d.is_ascii_digit() {
                        out.push(d);
                    } else if d == b'0' {
                        out.extend_from_slice(&self.src[s..e]);
                    } else {
                        match self.one_capture((d - b'1') as usize, Some((s, e)))? {
                            Capture::Str(b) => out.extend_from_slice(b),
                            Capture::Position(p) => out.extend_from_slice(p.to_string().as_bytes()),
                        }
                    }
                    i += 1;
                }
            }
            Repl::Func(f) => {
                let caps = Captures { items: self.captures(Some((s, e)))? };
                match f(&caps) {
                    Some(v) => out.extend_from_slice(v.as_bytes()),
                    None => out.extend_from_slice(&self.src[s..e]),
                }
            }
        }
        Ok(())
    }
}

fn match_class(c: u8, cl: u8) -> bool {
    let res = match cl.to_ascii_lowercase() {
        b'a' => c.is_ascii_alphabetic(),
        b'c' => c.is_ascii_control(),
        b'd' => c.is_ascii_digit(),
        b'g' => c.is_ascii_graphic(),
        b'l' => c.is_ascii_lowercase(),
        b'p' => c.is_ascii_punctuation(),
        // C isspace: space, \t, \n, \v, \f, \r
        b's' => matches!(c, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r'),
        b'u' => c.is_ascii_uppercase(),
        b'w' => c.is_ascii_alphanumeric(),
        b'x' => c.is_ascii_hexdigit(),
        b'z' => c == 0,
        _ => return cl == c,
    };
    if cl.is_ascii_lowercase() { res } else { !res }
}

/// LuaJIT's start-index handling for `find`/`match`: negative counts from the end,
/// and starts past the end clamp to the end.
fn start_index(len: usize, init: i64) -> usize {
    let len_i = len as i64;
    let st = if init < 0 { init + len_i } else { init - 1 };
    st.clamp(0, len_i) as usize
}

fn strip_anchor(pat: &[u8]) -> (bool, &[u8]) {
    match pat.first() {
        Some(b'^') => (true, &pat[1..]),
        _ => (false, pat),
    }
}

fn has_specials(pat: &[u8]) -> bool {
    pat.iter().any(|c| SPECIALS.contains(c))
}

fn memfind(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    hay.windows(needle.len()).position(|w| w == needle)
}

fn bytes_to_string(b: Vec<u8>) -> String {
    String::from_utf8(b).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
}
