//! `pob-export dat`: a text dump of tables, for scripting and diffs.

use std::fmt::Write;

use crate::dat::DatStore;

/// Lists loaded tables with their row counts and row/spec sizes.
pub fn list_tables(store: &DatStore) -> String {
    let mut out = String::new();
    for t in &store.tables {
        let note = if t.spec_size == t.row_size { String::new() } else { format!("  (spec covers {} of {} bytes)", t.spec_size, t.row_size) };
        writeln!(out, "{:<40} {:>7} rows{note}", t.name, t.row_count).unwrap();
    }
    out
}

/// Dumps a table as tab-separated text: a header of `name:type` columns, then one
/// line per row with the same cell text the browser shows.
pub fn dump_table(store: &DatStore, name: &str, rows: Option<std::ops::RangeInclusive<usize>>, cols: &[String]) -> Option<String> {
    let table = store.try_dat(name)?;
    let raw = table.raw();
    let selected: Vec<usize> = (0..raw.spec.len())
        .filter(|&i| cols.is_empty() || cols.iter().any(|c| c.eq_ignore_ascii_case(&raw.spec[i].name)))
        .collect();
    let mut out = String::from("#");
    for &i in &selected {
        let c = &raw.spec[i];
        let ty = if c.list { format!("[{}]", c.ty.name()) } else { c.ty.name().to_string() };
        let name = if c.name.is_empty() { format!("<{i}>") } else { c.name.clone() };
        let refs = if c.ref_to.is_empty() { String::new() } else { format!("->{}", c.ref_to) };
        write!(out, "\t{name}:{ty}{refs}").unwrap();
    }
    out.push('\n');
    let range = rows.unwrap_or(1..=raw.row_count);
    for row in range.filter(|r| *r >= 1 && *r <= raw.row_count) {
        write!(out, "{row}").unwrap();
        for &i in &selected {
            write!(out, "\t{}", table.cell_text(row, i)).unwrap();
        }
        out.push('\n');
    }
    Some(out)
}
