//! `GetRowList(key, row)` on reference columns, indexed once per column rather
//! than scanning the table on every call.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use crate::context::Ctx;
use crate::dat::{Row, Table, Value};

type Index<'a> = HashMap<Option<usize>, Vec<Row<'a>>>;

pub(super) struct RowLists<'a> {
    ctx: &'a Ctx,
    indexes: RefCell<HashMap<(&'static str, &'static str), Index<'a>>>,
}

impl<'a> RowLists<'a> {
    pub(super) fn new(ctx: &'a Ctx) -> Self {
        Self { ctx, indexes: RefCell::default() }
    }

    /// Rows of `table` whose `key` cell is `value` (`None` for nil), or whose
    /// list cell holds it before its first nil.
    pub(super) fn get(&self, table: &'static str, key: &'static str, value: Option<Row<'_>>) -> Vec<Row<'a>> {
        let mut indexes = self.indexes.borrow_mut();
        let index = indexes.entry((table, key)).or_insert_with(|| build(self.ctx.dat(table), key));
        index.get(&value.map(|r| r.index)).cloned().unwrap_or_default()
    }
}

fn build<'a>(table: Table<'a>, key: &str) -> Index<'a> {
    let mut index = Index::new();
    for row in table.rows() {
        match row.get(key) {
            Value::Nil => index.entry(None).or_default().push(row),
            Value::Row(target) => index.entry(Some(target.index)).or_default().push(row),
            Value::List(items) => {
                let mut seen = HashSet::new();
                for target in items.iter().map_while(Value::as_row) {
                    if seen.insert(target.index) {
                        index.entry(Some(target.index)).or_default().push(row);
                    }
                }
            }
            other => panic!("{}.{key} is not a reference column: {other:?}", table.name()),
        }
    }
    index
}
