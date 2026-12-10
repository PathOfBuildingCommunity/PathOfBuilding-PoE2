//! Display text of cells (`ReadCellText`/`ReadValueText`): references show the
//! first column of the referenced row instead of the row itself.

use pob_core::lua_fmt::num_to_string;

use super::spec::DataType;
use super::store::DatStore;
use super::table::RawValue;

pub fn cell_text(store: &DatStore, table: usize, row: usize, col: usize) -> String {
    let t = &store.tables[table];
    let spec = &t.spec[col];
    let base = t.row_start(row - 1) + t.col_offsets[col];
    if !spec.list {
        return value_text(store, table, col, base);
    }
    let count = (read_ulong(&t.raw, base) as usize).min(1000);
    let mut offset = read_ulong(&t.raw, base + 8) as usize + t.data_offset;
    let mut parts = Vec::with_capacity(count);
    for _ in 0..count {
        parts.push(value_text(store, table, col, offset));
        offset += spec.ty.size();
    }
    parts.join(", ")
}

fn value_text(store: &DatStore, table: usize, col: usize, offset: usize) -> String {
    let t = &store.tables[table];
    let spec = &t.spec[col];
    let raw = t.read_value(spec.ty, offset);
    if let RawValue::Ref(v) = raw {
        if v == 0xFEFE_FEFE_u32 as f64 || v == 0xFEFE_FEFE_FEFE_FEFE_u64 as f64 {
            return String::new();
        }
        let Some(other) = store.table_by_name(&spec.ref_to) else {
            return num_to_string(v);
        };
        let local_enum = spec.ty == DataType::Enum && spec.ref_to != t.name;
        let mut index = v + if local_enum { 0.0 } else { 1.0 };
        if spec.enum_base > 0 {
            index += spec.enum_base as f64;
        }
        let o = &store.tables[other];
        if index < 1.0 || index > o.row_count as f64 {
            return format!("<bad ref #{}>", num_to_string(index));
        }
        if o.spec.is_empty() {
            return num_to_string(v);
        }
        let first = o.row_start(index as usize - 1);
        return value_text(store, other, 0, first);
    }
    match raw {
        RawValue::Bool(b) => b.to_string(),
        RawValue::Num(n) => num_to_string(n),
        RawValue::Str(s) => s,
        RawValue::Interval(a, b) if a == b => num_to_string(a),
        RawValue::Interval(a, b) => format!("{} to {}", num_to_string(a), num_to_string(b)),
        RawValue::Ref(_) => unreachable!(),
    }
}

fn read_ulong(b: &[u8], o: usize) -> f64 {
    let u = |o: usize| (0..4).map(|i| (*b.get(o + i).unwrap_or(&0) as u32) << (8 * i)).sum::<u32>() as f64;
    u(o) + u(o + 4) * 4294967296.0
}
