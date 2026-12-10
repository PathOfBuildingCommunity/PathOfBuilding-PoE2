//! `SearchHost.lua`: the type-to-search state of dropdowns and its matching rules.
//!
//! A search term is split into words; each word matches case-insensitively (ASCII letters
//! only, as Lua's `%a` in the C locale) and literally (every other byte is escaped). Words
//! must match left to right unless the order is ignored.

use std::ops::Range;

/// `searchInfos[i]`: whether an entry matches, and the byte ranges of its matched words.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MatchInfo {
    pub matches: bool,
    pub ranges: Vec<Range<usize>>,
}

/// `splitWords`: the runs of non-whitespace (Lua `%S+`).
pub fn split_words(term: &str) -> Vec<&str> {
    term.split(is_lua_space).filter(|w| !w.is_empty()).collect()
}

/// `matchWords`: each word found after the previous match (or anywhere with `ignore_order`,
/// ranges then sorted and merged).
pub fn match_words(words: &[&str], value: &str, ignore_order: bool) -> MatchInfo {
    let mut info = MatchInfo { matches: true, ranges: Vec::new() };
    let mut last_end = 0;
    for word in words {
        match find_caseless(value.as_bytes(), word.as_bytes(), last_end) {
            Some(range) => {
                if !ignore_order {
                    last_end = range.end;
                }
                info.ranges.push(range);
            }
            None => info.matches = false,
        }
    }
    if ignore_order {
        info.ranges.sort_by_key(|r| r.start);
        let mut merged: Vec<Range<usize>> = Vec::with_capacity(info.ranges.len());
        for range in info.ranges.drain(..) {
            match merged.last_mut() {
                // Lua's ranges are inclusive: `next.from <= this.to` is `start < end` here.
                Some(last) if range.start < last.end => last.end = last.end.max(range.end),
                _ => merged.push(range),
            }
        }
        info.ranges = merged;
    }
    info
}

/// `matchTerm`: one [`MatchInfo`] per entry; empty when the term is empty.
pub fn match_term<S: AsRef<str>>(term: &str, list: &[S], ignore_order: bool) -> Vec<MatchInfo> {
    if term.is_empty() {
        return Vec::new();
    }
    let words = split_words(term);
    list.iter().map(|value| match_words(&words, value.as_ref(), ignore_order)).collect()
}

/// A dropdown's search: the term typed while it is open and the entries it matches.
#[derive(Clone, Debug, Default)]
pub struct SearchState {
    pub term: String,
    pub infos: Vec<MatchInfo>,
    pub match_count: usize,
}

impl SearchState {
    /// `IsSearchActive`.
    pub fn is_active(&self) -> bool {
        !self.term.is_empty()
    }

    /// `OnSearchChar`: a space is ignored at the start and after another space, control
    /// characters always. Returns whether the term changed.
    pub fn on_char(&mut self, c: char) -> bool {
        if is_lua_space(c) && (self.term.is_empty() || self.term.ends_with(is_lua_space)) {
            return false;
        }
        if c.is_control() {
            return false;
        }
        self.term.push(c);
        true
    }

    /// `OnSearchKeyDown` Backspace: drops the last character. Returns whether it applied.
    pub fn backspace(&mut self) -> bool {
        self.term.pop().is_some()
    }

    /// `UpdateSearch` + `UpdateMatchCount` over `values` (the entries' searchable text).
    pub fn update<S: AsRef<str>>(&mut self, values: &[S], ignore_order: bool) {
        self.infos = match_term(&self.term, values, ignore_order);
        self.match_count = self.infos.iter().filter(|i| i.matches).count();
    }

    /// `ResetSearch`.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// `DropIndexToListIndex`: the entry shown on filtered row `row` (0-based).
    pub fn row_to_index(&self, row: usize, len: usize) -> Option<usize> {
        if !self.is_active() {
            return (row < len).then_some(row);
        }
        self.infos.iter().enumerate().filter(|(_, i)| i.matches).nth(row).map(|(index, _)| index)
    }

    /// `ListIndexToDropIndex`: the filtered row of entry `index`, `None` when filtered out.
    pub fn index_to_row(&self, index: usize, len: usize) -> Option<usize> {
        if !self.is_active() {
            return (index < len).then_some(index);
        }
        if !self.infos.get(index).is_some_and(|i| i.matches) {
            return None;
        }
        Some(self.infos[..index].iter().filter(|i| i.matches).count())
    }

    /// `GetDropCount`.
    pub fn row_count(&self, len: usize) -> usize {
        if self.is_active() { self.match_count } else { len }
    }
}

/// Lua's `%s`: space, `\t`, `\n`, `\v`, `\f`, `\r`.
fn is_lua_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\u{b}' | '\u{c}' | '\r')
}

/// `string.find(value, caselessPattern, from + 1)`.
fn find_caseless(value: &[u8], word: &[u8], from: usize) -> Option<Range<usize>> {
    if word.is_empty() || from + word.len() > value.len() {
        return None;
    }
    (from..=value.len() - word.len()).find(|&start| value[start..start + word.len()].eq_ignore_ascii_case(word)).map(|start| start..start + word.len())
}

#[cfg(test)]
mod tests;
