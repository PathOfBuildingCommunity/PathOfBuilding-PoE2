//! Raw `.datc64` layout: a row count, fixed-size rows, then a variable data
//! section (strings, lists) that starts at an 8-byte `0xBB` marker.
//! Out-of-range reads return the same sentinels as `Classes/Dat64File.lua`.

use std::collections::HashMap;

use super::spec::{ColSpec, DataType};

const MARKER: [u8; 8] = [0xBB; 8];

/// Value of one cell before reference resolution.
#[derive(Clone, Debug)]
pub enum RawValue {
    Bool(bool),
    Num(f64),
    Str(String),
    Interval(f64, f64),
    /// Row index (0-based) of a `Key`/`ShortKey`/`Enum`, as read.
    Ref(f64),
}

pub struct DatTable {
    pub name: String,
    pub raw: Vec<u8>,
    pub row_count: usize,
    pub row_size: usize,
    /// Offset of the `0xBB` marker; string and list offsets are relative to it.
    pub data_offset: usize,
    pub spec: Vec<ColSpec>,
    pub col_offsets: Vec<usize>,
    pub col_map: HashMap<String, usize>,
    pub spec_size: usize,
}

impl DatTable {
    pub fn new(name: &str, raw: Vec<u8>, spec: Vec<ColSpec>) -> Self {
        let row_count = read_uint(&raw, 0).unwrap_or(0) as usize;
        let data_offset = find_marker(&raw).unwrap_or(raw.len());
        let row_size = data_offset.saturating_sub(4).checked_div(row_count).unwrap_or(0);
        let mut table = Self { name: name.to_lowercase(), raw, row_count, row_size, data_offset, spec: Vec::new(), col_offsets: Vec::new(), col_map: HashMap::new(), spec_size: 0 };
        table.set_spec(spec);
        table
    }

    /// `OnSpecChanged`: lays the columns out again for a new spec.
    pub fn set_spec(&mut self, spec: Vec<ColSpec>) {
        self.col_offsets.clear();
        self.col_map.clear();
        let mut offset = 0;
        for (i, col) in spec.iter().enumerate() {
            self.col_offsets.push(offset);
            offset += col_size(col);
            if !col.name.is_empty() {
                self.col_map.insert(col.name.clone(), i);
            }
        }
        self.spec = spec;
        self.spec_size = offset;
    }

    /// `ReadCellRaw`: the bytes of a cell (0-based row). Column `spec.len()` is the
    /// rest of the row past the spec.
    pub fn cell_raw(&self, row: usize, col: usize) -> &[u8] {
        let (offset, size) = match self.spec.get(col) {
            Some(spec) => (self.col_offsets[col], col_size(spec)),
            None => (self.spec_size, self.row_size.saturating_sub(self.spec_size)),
        };
        let start = (self.row_start(row) + offset).min(self.raw.len());
        &self.raw[start..(start + size).min(self.raw.len())]
    }

    /// Byte offset of a row (0-based row index).
    pub fn row_start(&self, row: usize) -> usize {
        4 + row * self.row_size
    }

    /// Reads a non-list cell, or every element of a list cell (capped at 1000 like the original).
    pub fn read_cell(&self, row: usize, col: usize) -> CellRaw {
        let spec = &self.spec[col];
        let base = self.row_start(row) + self.col_offsets[col];
        if !spec.list {
            return CellRaw::One(self.read_value(spec.ty, base));
        }
        let count = read_ulong(&self.raw, base);
        let mut offset = read_ulong(&self.raw, base + 8) as usize + self.data_offset;
        let count = (count as usize).min(1000);
        let mut out = Vec::with_capacity(count);
        for _ in 0..count {
            out.push(self.read_value(spec.ty, offset));
            offset += spec.ty.size();
        }
        CellRaw::List(out)
    }

    pub fn read_value(&self, ty: DataType, o: usize) -> RawValue {
        let b = &self.raw;
        let fits = |n: usize| o + n <= b.len();
        match ty {
            DataType::Bool => RawValue::Bool(b.get(o) == Some(&1)),
            DataType::Int => RawValue::Num(if fits(4) { read_uint(b, o).unwrap() as i32 as f64 } else { -1337.0 }),
            DataType::UInt16 => RawValue::Num(if fits(2) { u16::from_le_bytes([b[o], b[o + 1]]) as f64 } else { 1337.0 }),
            DataType::UInt => RawValue::Num(if fits(4) { read_uint(b, o).unwrap() as f64 } else { 1337.0 }),
            DataType::Interval => match fits(8) {
                true => RawValue::Interval(read_uint(b, o).unwrap() as i32 as f64, read_uint(b, o + 4).unwrap() as i32 as f64),
                false => RawValue::Interval(1337.0, 1337.0),
            },
            DataType::Float => RawValue::Num(if fits(4) { float_from_bits(read_uint(b, o).unwrap()) } else { -1337.0 }),
            DataType::String => RawValue::Str(self.read_string(o)),
            DataType::Enum => RawValue::Ref(if fits(4) { read_uint(b, o).unwrap() as f64 } else { 1337.0 }),
            DataType::ShortKey => RawValue::Ref(if fits(8) { read_ulong(b, o) } else { 1337.0 }),
            DataType::Key => RawValue::Ref(if fits(16) { read_ulong(b, o) } else { 1337.0 }),
        }
    }

    fn read_string(&self, o: usize) -> String {
        let b = &self.raw;
        if o + 8 > b.len() {
            return "<no offset>".into();
        }
        let stro = read_ulong(b, o);
        // The original bounds-checks the relative offset against the whole file.
        if stro > (b.len() as f64) - 7.0 {
            return "<bad offset>".into();
        }
        utf16_to_utf8(b, self.data_offset + stro as usize)
    }
}

fn col_size(col: &ColSpec) -> usize {
    if col.list { 16 } else { col.ty.size() }
}

pub enum CellRaw {
    One(RawValue),
    List(Vec<RawValue>),
}

fn find_marker(raw: &[u8]) -> Option<usize> {
    raw.get(4..)?.windows(8).position(|w| w == MARKER).map(|p| p + 4)
}

fn read_uint(b: &[u8], o: usize) -> Option<u32> {
    // Missing bytes read as 0, like `bytesToUInt`.
    let byte = |i: usize| *b.get(o + i).unwrap_or(&0) as u32;
    (o < b.len()).then(|| byte(0) | byte(1) << 8 | byte(2) << 16 | byte(3) << 24)
}

/// `bytesToULong`: computed in doubles, so values above 2^53 lose precision as in Lua.
fn read_ulong(b: &[u8], o: usize) -> f64 {
    read_uint(b, o).unwrap_or(0) as f64 + read_uint(b, o + 4).unwrap_or(0) as f64 * 4294967296.0
}

/// `bytesToFloat`: denormals read as signed zero and the all-ones exponent as a
/// large finite value instead of inf/NaN.
pub fn float_from_bits(int: u32) -> f64 {
    let sign = if int >> 31 == 1 { -1.0 } else { 1.0 };
    let e = ((int >> 23) & 0xFF) as i32 - 127;
    if e == -127 {
        return 0.0 * sign;
    }
    let m = 1.0 + (int & 0x7F_FFFF) as f64 / 8388608.0;
    sign * m * 2f64.powi(e)
}

/// `convertUTF16to8`: stops at a NUL code unit, drops unpaired surrogates.
pub fn utf16_to_utf8(b: &[u8], start: usize) -> String {
    let mut out = String::new();
    let mut high: Option<u32> = None;
    let mut i = start;
    while i + 1 < b.len() {
        let unit = b[i] as u32 | (b[i + 1] as u32) << 8;
        i += 2;
        match unit {
            0 => break,
            0xD800..=0xDBFF => high = Some(unit - 0xD800),
            0xDC00..=0xDFFF => {
                if let Some(h) = high.take() {
                    out.push(char::from_u32(h * 1024 + unit - 0xDC00 + 0x10000).unwrap_or('?'));
                }
            }
            _ => out.push(char::from_u32(unit).unwrap_or('?')),
        }
    }
    out
}

/// `convertUTF8to16`.
pub fn utf8_to_utf16(s: &str) -> Vec<u8> {
    s.encode_utf16().flat_map(u16::to_le_bytes).collect()
}
