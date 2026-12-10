//! All loaded tables plus reference resolution and row lookups (`dat(name)` in
//! the scripts).

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;

use anyhow::Result;

use super::spec::{DataType, Specs};
use super::table::{CellRaw, DatTable, RawValue};
use super::value::{Row, Value};
use crate::extract::needed::DAT_FILES;

const NULL_KEY_32: f64 = 0xFEFE_FEFE_u32 as f64;
const NULL_KEY_64: f64 = 0xFEFE_FEFE_FEFE_FEFE_u64 as f64;

pub struct DatStore {
    pub tables: Vec<DatTable>,
    by_name: HashMap<String, usize>,
    /// Per (table, column): first row index for each value, built on first lookup.
    indexes: RefCell<HashMap<(usize, usize), HashMap<IndexKey, usize>>>,
}

#[derive(Clone, PartialEq, Eq, Hash)]
enum IndexKey {
    Nil,
    Bool(bool),
    Num(u64),
    Str(String),
    Row(usize, usize),
    Unindexable,
}

impl DatStore {
    /// Loads every table `GetNeededFiles` lists that exists under `data_dir`
    /// (in the same case-insensitive name order as `AddDat64Files`).
    pub fn load(data_dir: &Path, specs: &Specs) -> Result<(Self, usize)> {
        let mut names: Vec<&str> = DAT_FILES.to_vec();
        names.sort_by_key(|n| n.to_lowercase());
        let mut tables = Vec::new();
        let mut missing = 0;
        for fname in names {
            let path = data_dir.join(format!("{}c64", fname.to_lowercase()));
            let Ok(raw) = std::fs::read(&path) else {
                missing += 1;
                continue;
            };
            let name = fname.rsplit('/').next().unwrap().trim_end_matches(".dat").to_lowercase();
            let spec = specs.get(&name).cloned().unwrap_or_default();
            tables.push(DatTable::new(&name, raw, spec));
        }
        Ok((Self::from_tables(tables), missing))
    }

    pub fn from_tables(tables: Vec<DatTable>) -> Self {
        // Later duplicates win, as `datFileByName[name] = datFile` does.
        let by_name = tables.iter().enumerate().map(|(i, t)| (t.name.clone(), i)).collect();
        Self { tables, by_name, indexes: RefCell::default() }
    }

    /// `dat(name)`; panics like the Lua helper when the table is not loaded.
    pub fn dat(&self, name: &str) -> Table<'_> {
        self.try_dat(name).unwrap_or_else(|| panic!("{}.dat not found", name.to_lowercase()))
    }

    /// The table at `index` in `tables`.
    pub fn table(&self, index: usize) -> Table<'_> {
        Table { store: self, index }
    }

    /// Replaces a table's spec (the browser's spec editor), dropping lookups built on the old one.
    pub fn set_spec(&mut self, index: usize, spec: Vec<super::spec::ColSpec>) {
        self.tables[index].set_spec(spec);
        self.indexes.get_mut().clear();
    }

    pub fn try_dat(&self, name: &str) -> Option<Table<'_>> {
        self.by_name.get(&name.to_lowercase()).map(|&i| Table { store: self, index: i })
    }

    pub(super) fn cell(&self, table: usize, row: usize, col: &str) -> Value<'_> {
        let t = &self.tables[table];
        let Some(&c) = t.col_map.get(col) else {
            panic!("Unknown key {col} for {}.datc64", t.name);
        };
        self.cell_at(table, row, c)
    }

    fn cell_at(&self, table: usize, row: usize, col: usize) -> Value<'_> {
        let t = &self.tables[table];
        match t.read_cell(row - 1, col) {
            CellRaw::One(v) => self.resolve(table, col, v),
            CellRaw::List(vs) => Value::List(vs.into_iter().map(|v| self.resolve(table, col, v)).collect()),
        }
    }

    fn resolve(&self, table: usize, col: usize, raw: RawValue) -> Value<'_> {
        let spec = &self.tables[table].spec[col];
        match raw {
            RawValue::Bool(b) => Value::Bool(b),
            RawValue::Num(n) => Value::Num(n),
            RawValue::Str(s) => Value::Str(s),
            RawValue::Interval(a, b) => Value::List(vec![Value::Num(a), Value::Num(b)]),
            RawValue::Ref(v) => {
                if v == NULL_KEY_32 || v == NULL_KEY_64 {
                    return Value::Nil;
                }
                let Some(&other) = self.by_name.get(&spec.ref_to) else {
                    return Value::Nil;
                };
                if spec.ty == DataType::Enum && spec.ref_to != self.tables[table].name {
                    return Value::Num(v);
                }
                let index = v + 1.0;
                if index < 1.0 || index > self.tables[other].row_count as f64 {
                    return Value::Nil;
                }
                Value::Row(Row { store: self, table: other, index: index as usize })
            }
        }
    }

    fn index_key(v: &Value<'_>) -> IndexKey {
        match v {
            Value::Nil => IndexKey::Nil,
            Value::Bool(b) => IndexKey::Bool(*b),
            Value::Num(n) => IndexKey::Num(if *n == 0.0 { 0 } else { n.to_bits() }),
            Value::Str(s) => IndexKey::Str(s.clone()),
            Value::Row(r) => IndexKey::Row(r.table, r.index),
            Value::List(_) => IndexKey::Unindexable,
        }
    }
}

/// Handle to one loaded table (`dat("Name")`).
#[derive(Clone, Copy)]
pub struct Table<'a> {
    store: &'a DatStore,
    index: usize,
}

impl<'a> Table<'a> {
    pub fn index(&self) -> usize {
        self.index
    }

    pub fn raw(&self) -> &'a DatTable {
        &self.store.tables[self.index]
    }

    pub fn name(&self) -> &'a str {
        &self.raw().name
    }

    pub fn row_count(&self) -> usize {
        self.raw().row_count
    }

    /// `GetRowByIndex`: `None` outside `1..=row_count`.
    pub fn row(&self, index: usize) -> Option<Row<'a>> {
        (index >= 1 && index <= self.row_count()).then_some(Row { store: self.store, table: self.index, index })
    }

    pub fn rows(&self) -> impl Iterator<Item = Row<'a>> + 'a {
        let (store, table) = (self.store, self.index);
        (1..=self.row_count()).map(move |index| Row { store, table, index })
    }

    fn col(&self, key: &str) -> usize {
        *self.raw().col_map.get(key).unwrap_or_else(|| panic!("Unknown key {key} for {}.datc64", self.name()))
    }

    /// `GetRow(key, value)`: first row whose cell equals `value`.
    pub fn get_row(&self, key: &str, value: &Value<'_>) -> Option<Row<'a>> {
        let col = self.col(key);
        let mut indexes = self.store.indexes.borrow_mut();
        let index = indexes.entry((self.index, col)).or_insert_with(|| {
            let mut map = HashMap::new();
            for row in (1..=self.row_count()).rev() {
                map.insert(DatStore::index_key(&self.store.cell_at(self.index, row, col)), row);
            }
            map
        });
        let found = index.get(&DatStore::index_key(value)).copied();
        drop(indexes);
        found.and_then(|i| self.row(i))
    }

    pub fn get_row_str(&self, key: &str, value: &str) -> Option<Row<'a>> {
        self.get_row(key, &Value::Str(value.to_string()))
    }

    /// `GetRowList(key, value)`: every row whose cell (or any element of a list cell) equals `value`.
    pub fn get_row_list(&self, key: &str, value: &Value<'_>) -> Vec<Row<'a>> {
        self.filter_rows(key, |v| v.lua_eq(value))
    }

    /// `GetRowList(key, pattern, true)`: Lua pattern match on string cells.
    pub fn get_row_list_match(&self, key: &str, pattern: &str) -> Vec<Row<'a>> {
        self.filter_rows(key, |v| v.as_str().is_some_and(|s| pob_lua_pattern::find(s, pattern, 1, false).is_some()))
    }

    fn filter_rows(&self, key: &str, pred: impl Fn(&Value<'_>) -> bool) -> Vec<Row<'a>> {
        let col = self.col(key);
        let is_list = self.raw().spec[col].list;
        self.rows()
            .filter(|row| {
                let v = self.store.cell_at(self.index, row.index, col);
                // A list cell is scanned with `ipairs`, so it stops at the first nil.
                if is_list { v.as_list().iter().take_while(|e| !e.is_nil()).any(&pred) } else { pred(&v) }
            })
            .collect()
    }

    /// `ReadCellText(row, col)` for the first column, used to name referenced rows.
    pub fn cell_text(&self, row: usize, col: usize) -> String {
        super::text::cell_text(self.store, self.index, row, col)
    }
}

impl DatStore {
    pub(super) fn table_by_name(&self, name: &str) -> Option<usize> {
        self.by_name.get(name).copied()
    }
}
