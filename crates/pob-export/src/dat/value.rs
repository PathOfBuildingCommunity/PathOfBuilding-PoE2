//! Cell values with references resolved to rows, mirroring what `Dat64File:ReadCell`
//! hands to the Lua scripts.

use std::fmt;

use pob_core::lua_fmt::num_to_string;

use super::store::DatStore;

#[derive(Clone)]
pub enum Value<'a> {
    Nil,
    Bool(bool),
    Num(f64),
    Str(String),
    Row(Row<'a>),
    /// Lists, and `Interval` cells as a two-element list.
    List(Vec<Value<'a>>),
}

impl<'a> Value<'a> {
    /// Lua truthiness: everything but `nil` and `false`.
    pub fn truthy(&self) -> bool {
        !matches!(self, Value::Nil | Value::Bool(false))
    }

    pub fn is_nil(&self) -> bool {
        matches!(self, Value::Nil)
    }

    pub fn as_row(&self) -> Option<Row<'a>> {
        match self {
            Value::Row(r) => Some(*r),
            _ => None,
        }
    }

    pub fn as_num(&self) -> Option<f64> {
        match self {
            Value::Num(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_list(&self) -> &[Value<'a>] {
        match self {
            Value::List(l) => l,
            _ => &[],
        }
    }

    /// Lua `#` of a list cell. Unresolved references leave holes, so this is the
    /// border LuaJIT finds in a table filled by `out[i] = value` for each element.
    pub fn lua_len(&self) -> usize {
        let mut t = crate::lj_table::LjTable::new();
        for (i, v) in self.as_list().iter().enumerate() {
            t.set((i + 1) as f64, (!v.is_nil()).then_some(()));
        }
        t.len()
    }

    /// Lua `==` between cell values (rows compare by identity).
    pub fn lua_eq(&self, other: &Value<'_>) -> bool {
        match (self, other) {
            (Value::Nil, Value::Nil) => true,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Num(a), Value::Num(b)) => a == b,
            (Value::Str(a), Value::Str(b)) => a == b,
            (Value::Row(a), Value::Row(b)) => a.table == b.table && a.index == b.index,
            _ => false,
        }
    }

    /// Lua `tostring`, with tables rendered as a placeholder.
    pub fn to_lua_string(&self) -> String {
        match self {
            Value::Nil => "nil".into(),
            Value::Bool(b) => b.to_string(),
            Value::Num(n) => num_to_string(*n),
            Value::Str(s) => s.clone(),
            Value::Row(_) | Value::List(_) => "table".into(),
        }
    }
}

impl fmt::Debug for Value<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Row(r) => write!(f, "<{}#{}>", r.table_name(), r.index),
            Value::List(l) => f.debug_list().entries(l).finish(),
            Value::Str(s) => write!(f, "{s:?}"),
            other => f.write_str(&other.to_lua_string()),
        }
    }
}

/// A row of a loaded table; `index` is 1-based like `_rowIndex`.
#[derive(Clone, Copy)]
pub struct Row<'a> {
    pub(super) store: &'a DatStore,
    pub(super) table: usize,
    pub index: usize,
}

impl<'a> Row<'a> {
    /// Index of the row's table in `DatStore::tables`.
    pub fn table_index(&self) -> usize {
        self.table
    }

    pub fn table_name(&self) -> &'a str {
        &self.store.tables[self.table].name
    }

    /// Cell by column name. Panics on an unknown column, as the Lua accessor errors.
    pub fn get(&self, col: &str) -> Value<'a> {
        self.store.cell(self.table, self.index, col)
    }

    pub fn has_col(&self, col: &str) -> bool {
        self.store.tables[self.table].col_map.contains_key(col)
    }

    pub fn str(&self, col: &str) -> String {
        match self.get(col) {
            Value::Str(s) => s,
            other => panic!("{}.{col} is not a string: {other:?}", self.table_name()),
        }
    }

    pub fn num(&self, col: &str) -> f64 {
        match self.get(col) {
            Value::Num(n) => n,
            other => panic!("{}.{col} is not a number: {other:?}", self.table_name()),
        }
    }

    pub fn bool(&self, col: &str) -> bool {
        self.get(col).truthy()
    }

    pub fn row(&self, col: &str) -> Option<Row<'a>> {
        self.get(col).as_row()
    }

    /// Elements of a list cell up to the first `nil` (what `ipairs` visits).
    pub fn list(&self, col: &str) -> Vec<Value<'a>> {
        match self.get(col) {
            Value::List(l) => l.into_iter().take_while(|v| !v.is_nil()).collect(),
            other => panic!("{}.{col} is not a list: {other:?}", self.table_name()),
        }
    }

    /// The full list cell, unresolved references included as `Nil`.
    pub fn raw_list(&self, col: &str) -> Vec<Value<'a>> {
        match self.get(col) {
            Value::List(l) => l,
            other => panic!("{}.{col} is not a list: {other:?}", self.table_name()),
        }
    }

    pub fn rows(&self, col: &str) -> Vec<Row<'a>> {
        self.list(col).into_iter().map_while(|v| v.as_row()).collect()
    }

    pub fn nums(&self, col: &str) -> Vec<f64> {
        self.list(col).into_iter().map_while(|v| v.as_num()).collect()
    }

    pub fn strs(&self, col: &str) -> Vec<String> {
        self.list(col).into_iter().map_while(|v| v.as_str().map(str::to_string)).collect()
    }

    pub fn same(&self, other: &Row<'_>) -> bool {
        self.table == other.table && self.index == other.index && std::ptr::eq(self.store, other.store)
    }
}

impl fmt::Debug for Row<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<{}#{}>", self.table_name(), self.index)
    }
}
