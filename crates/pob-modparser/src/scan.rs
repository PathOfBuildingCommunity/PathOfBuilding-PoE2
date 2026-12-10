//! Pattern tables and `scan`, which finds the best-matching pattern in a line.

use std::collections::HashMap;
use std::sync::Arc;

use pob_core::Value;
use pob_lua_pattern as lp;

/// A Lua function stored in a pattern table, called with the scan captures.
pub type EntryFn = Arc<dyn Fn(&[Value]) -> Value + Send + Sync>;

/// A pattern-table function that also returns the unparsed remainder (Lua's second return value).
pub type EntryFnExtra = Arc<dyn Fn(&[Value]) -> (Value, Option<String>) + Send + Sync>;

/// The value of a pattern-table entry: a table (copied on use) or a function.
#[derive(Clone)]
pub enum Entry {
    Static(Value),
    Func(EntryFn),
    FuncExtra(EntryFnExtra),
}

impl Entry {
    pub fn func(f: impl Fn(&[Value]) -> Value + Send + Sync + 'static) -> Self {
        Entry::Func(Arc::new(f))
    }

    pub fn func_extra(f: impl Fn(&[Value]) -> (Value, Option<String>) + Send + Sync + 'static) -> Self {
        Entry::FuncExtra(Arc::new(f))
    }

    pub fn call(&self, args: &[Value]) -> Value {
        self.call_extra(args).0
    }

    /// Both return values of the entry; only functions can leave a remainder.
    pub fn call_extra(&self, args: &[Value]) -> (Value, Option<String>) {
        match self {
            Entry::Static(v) => (v.clone(), None),
            Entry::Func(f) => (f(args), None),
            Entry::FuncExtra(f) => f(args),
        }
    }

    pub fn as_static(&self) -> Option<&Value> {
        match self {
            Entry::Static(v) => Some(v),
            Entry::Func(_) | Entry::FuncExtra(_) => None,
        }
    }
}

impl From<Value> for Entry {
    fn from(v: Value) -> Self {
        Entry::Static(v)
    }
}

/// A Lua table keyed by pattern. Assigning an existing key replaces its value in
/// place, so iteration follows first-insertion order.
#[derive(Clone, Default)]
pub struct PatternList {
    entries: Vec<(String, Entry)>,
    positions: HashMap<String, usize>,
}

impl PatternList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, pattern: impl Into<String>, entry: impl Into<Entry>) {
        let pattern = pattern.into();
        let entry = entry.into();
        if let Some(&i) = self.positions.get(&pattern) {
            self.entries[i].1 = entry;
            return;
        }
        self.positions.insert(pattern.clone(), self.entries.len());
        self.entries.push((pattern, entry));
    }

    pub fn get(&self, pattern: &str) -> Option<&Entry> {
        self.positions.get(pattern).map(|&i| &self.entries[i].1)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &Entry)> {
        self.entries.iter().map(|(p, e)| (p.as_str(), e))
    }

    /// Re-keys every entry through `f`, keeping the order.
    pub fn map_keys(self, f: impl Fn(&str) -> String) -> Self {
        let mut out = Self::new();
        for (k, e) in self.entries {
            out.set(f(&k), e);
        }
        out
    }
}

/// The outcome of [`scan`].
pub struct ScanMatch<'a> {
    pub entry: &'a Entry,
    /// Up to five captures (strings, or numbers for position captures).
    pub caps: Vec<Value>,
}

/// `scan(line, patternList, plain)`: the match that starts earliest, then ends
/// latest, then has the longest pattern. Returns the match and the line with the
/// matched span removed; without a match the line is returned unchanged.
///
/// Lua iterates the table with `pairs`, so a full tie is decided by hash order; here
/// the entry inserted first wins.
pub fn scan<'a>(line: &str, list: &'a PatternList, plain: bool) -> (Option<ScanMatch<'a>>, String) {
    let lower = line.to_ascii_lowercase();
    let mut best: Option<(usize, usize, usize)> = None;
    let mut best_caps = Vec::new();
    for (i, (pattern, _)) in list.entries.iter().enumerate() {
        let Some(found) = lp::find(&lower, pattern, 1, plain) else {
            continue;
        };
        let better = match best {
            None => true,
            Some((start, end, bi)) => {
                found.start < start
                    || (found.start == start
                        && (found.end > end
                            || (found.end == end && pattern.len() > list.entries[bi].0.len())))
            }
        };
        if better {
            best = Some((found.start, found.end, i));
            best_caps = found
                .captures
                .iter()
                .take(5)
                .map(capture_for_value)
                .collect();
        }
    }
    let Some((start, end, i)) = best else {
        return (None, line.to_string());
    };
    let bytes = line.as_bytes();
    let mut rest = bytes[..start - 1].to_vec();
    rest.extend_from_slice(&bytes[end..]);
    let entry = &list.entries[i].1;
    let rest = String::from_utf8(rest)
        .unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned());
    (
        Some(ScanMatch {
            entry,
            caps: best_caps,
        }),
        rest,
    )
}

fn capture_for_value(c: &lp::Capture<'_>) -> Value {
    match c {
        lp::Capture::Position(p) => Value::Num(*p as f64),
        lp::Capture::Str(b) => Value::Str(String::from_utf8_lossy(b).into_owned()),
    }
}

/// Every capture of `s:find(pat)` with `init = 1`, or `None` without a match.
pub fn find_captures(s: &str, pat: &str) -> Option<Vec<Value>> {
    lp::find(s, pat, 1, false).map(|f| f.captures.iter().map(capture_for_value).collect())
}
