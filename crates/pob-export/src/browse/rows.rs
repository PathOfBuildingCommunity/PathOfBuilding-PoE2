//! `RowListControl`: the grid's columns (`BuildColumns`), cell text (`GetRowValue`) and
//! column sorting (`ReSort`).

use std::cmp::Ordering;
use std::fmt::Write;

use crate::dat::DatStore;
use crate::dat::table::DatTable;
use crate::lua_util::tonumber;

/// A grid column: the row number, a spec column, or the unspecced rest of the row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColKind {
    RowNumber,
    Spec(usize),
    Trailing,
}

/// `BuildColumns`: `#`, each spec column, then the bytes the spec doesn't cover.
pub fn columns(table: &DatTable) -> Vec<ColKind> {
    let mut cols = vec![ColKind::RowNumber];
    cols.extend((0..table.spec.len()).map(ColKind::Spec));
    if table.row_size > table.spec_size {
        cols.push(ColKind::Trailing);
    }
    cols
}

/// `GetRowValue`: the text of a cell (row 1-based). Spec cells show their value, or
/// their bytes in hex when `raw` (ALT held); the trailing bytes are always hex.
pub fn cell_text(store: &DatStore, table: usize, row: usize, col: ColKind, raw: bool) -> String {
    match col {
        ColKind::RowNumber => format!("{row:5}"),
        ColKind::Spec(c) if !raw => store.table(table).cell_text(row, c),
        ColKind::Spec(c) => hex(store.tables[table].cell_raw(row - 1, c), ""),
        ColKind::Trailing => {
            let t = &store.tables[table];
            hex(t.cell_raw(row - 1, t.spec.len()), " ")
        }
    }
}

fn hex(bytes: &[u8], sep: &str) -> String {
    let mut out = String::with_capacity(bytes.len() * 3);
    for (i, b) in bytes.iter().enumerate() {
        if i > 0 {
            out.push_str(sep);
        }
        write!(out, "{b:02X}").unwrap();
    }
    out
}

/// The sort state of `ReSort`: the column last sorted and its direction.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SortState {
    pub col: Option<ColKind>,
    pub asc: bool,
}

impl SortState {
    /// `ReSort(col)`: ascending, or the other direction when `col` was sorted last.
    /// Blank cells go last either way; cells that are both numbers compare as numbers.
    pub fn sort(&mut self, rows: &mut [usize], col: ColKind, text: impl Fn(usize) -> String) {
        let asc = if self.col == Some(col) { !self.asc } else { true };
        let mut keyed: Vec<(SortKey, usize)> = rows.iter().map(|&r| (SortKey::of(&text(r)), r)).collect();
        keyed.sort_by(|(a, _), (b, _)| a.cmp(b, asc));
        for (slot, (_, row)) in rows.iter_mut().zip(keyed) {
            *slot = row;
        }
        *self = SortState { col: Some(col), asc };
    }
}

enum SortKey {
    Num(f64),
    Text(String),
    Blank,
}

impl SortKey {
    fn of(text: &str) -> Self {
        if text.trim().is_empty() {
            return SortKey::Blank;
        }
        match tonumber(text) {
            Some(n) if !n.is_nan() => SortKey::Num(n),
            _ => SortKey::Text(text.to_string()),
        }
    }

    /// Lua's comparator compares a number with a non-number as strings, which is not a
    /// total order; numbers go before text here instead (which is what the string
    /// comparison gives for digits against letters).
    fn cmp(&self, other: &Self, asc: bool) -> Ordering {
        let ord = match (self, other) {
            (SortKey::Blank, SortKey::Blank) => return Ordering::Equal,
            (SortKey::Blank, _) => return Ordering::Greater,
            (_, SortKey::Blank) => return Ordering::Less,
            (SortKey::Num(a), SortKey::Num(b)) => a.total_cmp(b),
            (SortKey::Text(a), SortKey::Text(b)) => a.as_bytes().cmp(b.as_bytes()),
            (SortKey::Num(_), SortKey::Text(_)) => Ordering::Less,
            (SortKey::Text(_), SortKey::Num(_)) => Ordering::Greater,
        };
        if asc { ord } else { ord.reverse() }
    }
}

/// The league name of the extracted data (`main.leagueLabel`): the string at byte 8 of
/// `LeagueNames`' last row.
pub fn league_label(store: &DatStore) -> Option<String> {
    let t = store.try_dat("leaguenames")?.raw();
    let last = t.row_count.checked_sub(1)?;
    match t.read_value(crate::dat::spec::DataType::String, t.row_start(last) + 8) {
        crate::dat::table::RawValue::Str(s) => Some(s),
        _ => None,
    }
}
