//! The row filter of `RowListControl:BuildRows`: a Lua expression evaluated once per row
//! with the row as its environment (`setfenv(filterFunc, row)`), so column names read
//! cells, key columns yield the referenced rows and list columns yield arrays.

use std::rc::Rc;

use anyhow::{Result, bail};

use crate::dat::{DatStore, Value as Cell};
use crate::luadata::value::{Host, Key, Table, Value};
use crate::luadata::{Chunk, Interp};

/// A compiled filter expression.
pub struct RowFilter {
    chunk: Rc<Chunk>,
}

/// What filtering a table produced: the rows that passed (1-based) and the message
/// `controls.filterError` shows, if any.
pub struct Filtered {
    pub rows: Vec<usize>,
    pub error: Option<String>,
}

impl RowFilter {
    /// `loadstring` of the expression; `Err` carries the syntax error.
    pub fn compile(expr: &str) -> Result<Self> {
        let src = format!("\t\t\treturn {expr}\n\t\t");
        let chunk = Chunk::new(&chunk_name(&src), src.as_bytes())?;
        Interp::check_syntax(&chunk)?;
        Ok(Self { chunk })
    }

    pub fn matches(&self, store: &Rc<DatStore>, table: usize, row: usize) -> Result<bool> {
        let interp = Interp::with_env(Value::Host(Rc::new(RowHost { store: store.clone(), table, row })));
        let result = interp.run_chunk(&self.chunk)?;
        Ok(result.first().is_some_and(Value::truthy))
    }
}

/// `BuildRows(filter)`: every row when the filter is blank; all rows plus the syntax
/// error when it doesn't compile; the passing rows up to the first runtime error otherwise.
pub fn build_rows(store: &Rc<DatStore>, table: usize, filter: &str) -> Filtered {
    let count = store.tables[table].row_count;
    if filter.trim().is_empty() {
        return Filtered { rows: (1..=count).collect(), error: None };
    }
    let compiled = match RowFilter::compile(filter) {
        Ok(f) => f,
        Err(e) => return Filtered { rows: (1..=count).collect(), error: Some(format!("{e:#}")) },
    };
    let mut rows = Vec::new();
    for row in 1..=count {
        match compiled.matches(store, table, row) {
            Ok(true) => rows.push(row),
            Ok(false) => {}
            Err(e) => return Filtered { rows, error: Some(format!("Row {row}: {e:#}")) },
        }
    }
    Filtered { rows, error: None }
}

/// A row of a table as Lua sees it in `rowCache`.
struct RowHost {
    store: Rc<DatStore>,
    table: usize,
    row: usize,
}

impl std::fmt::Debug for RowHost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<{}#{}>", self.store.tables[self.table].name, self.row)
    }
}

impl Host for RowHost {
    fn index(&self, key: &Value) -> Result<Value> {
        let t = &self.store.tables[self.table];
        let name = match key {
            Value::Str(s) => String::from_utf8_lossy(s).into_owned(),
            Value::Num(n) => pob_core::lua_fmt::num_to_string(*n),
            other => bail!("Unknown key {} for {}.datc64", other.type_name(), t.name),
        };
        if name == "_rowIndex" {
            return Ok(Value::Num(self.row as f64));
        }
        if !t.col_map.contains_key(&name) {
            bail!("Unknown key {name} for {}.datc64", t.name);
        }
        let cell = self.store.table(self.table).row(self.row).expect("row in range").get(&name);
        Ok(to_lua(&self.store, &cell))
    }

    fn id(&self) -> (usize, usize) {
        (self.table, self.row)
    }
}

fn to_lua(store: &Rc<DatStore>, cell: &Cell<'_>) -> Value {
    match cell {
        Cell::Nil => Value::Nil,
        Cell::Bool(b) => Value::Bool(*b),
        Cell::Num(n) => Value::Num(*n),
        Cell::Str(s) => Value::str(s),
        Cell::Row(r) => Value::Host(Rc::new(RowHost { store: store.clone(), table: r.table_index(), row: r.index })),
        Cell::List(items) => {
            let mut t = Table::default();
            for (i, item) in items.iter().enumerate() {
                t.set(Key::num((i + 1) as f64), to_lua(store, item));
            }
            Value::table(t)
        }
    }
}

/// LuaJIT's name for a `loadstring` chunk without one (`lj_debug_shortname`): the text
/// up to its first control character, cut to fit `LUA_IDSIZE` (60).
fn chunk_name(src: &str) -> String {
    let len = src.bytes().take(48).take_while(|&b| b >= b' ').count();
    if len == src.len() {
        return format!("[string \"{src}\"]");
    }
    let mut end = len.min(45);
    while !src.is_char_boundary(end) {
        end -= 1;
    }
    format!("[string \"{}...\"]", &src[..end])
}
