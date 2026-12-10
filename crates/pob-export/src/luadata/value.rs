//! Values of the evaluator: Lua's nil, booleans, numbers, byte strings, tables and
//! functions.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use super::interp::Closure;
use super::strlib::StrFn;

#[derive(Clone, Debug)]
pub enum Value {
    Nil,
    Bool(bool),
    Num(f64),
    Str(Rc<[u8]>),
    Table(TableRef),
    Func(Rc<Func>),
    /// A table the host computes lazily (a dat row in the browser's row filter).
    Host(Rc<dyn Host>),
}

/// A host object indexed like a Lua table.
pub trait Host: std::fmt::Debug {
    /// `t[key]`; an error is raised as a Lua error.
    fn index(&self, key: &Value) -> anyhow::Result<Value>;
    /// Identity, for `==`: equal ids are the same object.
    fn id(&self) -> (usize, usize);
}

pub type TableRef = Rc<RefCell<Table>>;

#[derive(Debug)]
pub enum Func {
    Lua(Closure),
    Native(Native),
}

/// The host functions the data modules call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Native {
    /// `makeSkillMod(name, type, value, flags, keywordFlags, ...)` of `dump_data.lua`.
    SkillMod,
    /// `makeFlagMod(name, ...)`.
    FlagMod,
    /// `makeSkillDataMod(key, value, ...)`.
    SkillDataMod,
    /// LuaJIT's 32-bit `bit.bor`.
    BitOr,
    /// `OR64` of `Data/Global.lua`: a bitwise or of 53-bit flag masks.
    Or64,
    /// A `string` library function.
    Str(StrFn),
}

/// A table key. Numbers are kept by bit pattern, with `-0` folded into `0`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Num(u64),
    Str(Rc<[u8]>),
    Bool(bool),
}

impl Key {
    pub fn num(n: f64) -> Self {
        Key::Num(if n == 0.0 { 0.0f64 } else { n }.to_bits())
    }

    pub fn as_num(&self) -> Option<f64> {
        match self {
            Key::Num(bits) => Some(f64::from_bits(*bits)),
            _ => None,
        }
    }
}

/// A table: its entries plus the size of the array part a constructor gave it, which
/// decides `#t` the way LuaJIT does.
#[derive(Debug, Default)]
pub struct Table {
    pub entries: HashMap<Key, Value>,
    pub array_size: usize,
}

impl Table {
    pub fn get(&self, key: &Key) -> Value {
        self.entries.get(key).cloned().unwrap_or(Value::Nil)
    }

    pub fn get_str(&self, key: &str) -> Value {
        self.get(&Key::Str(key.as_bytes().into()))
    }

    pub fn get_int(&self, i: usize) -> Value {
        self.get(&Key::num(i as f64))
    }

    pub fn set(&mut self, key: Key, value: Value) {
        if matches!(value, Value::Nil) {
            self.entries.remove(&key);
        } else {
            self.entries.insert(key, value);
        }
    }

    pub fn has_int(&self, i: usize) -> bool {
        self.entries.contains_key(&Key::num(i as f64))
    }

    /// `#t` (`lj_tab_len`): a binary search in the array part when its last slot is
    /// empty, else an unbounded search through the rest of the keys.
    pub fn border(&self) -> usize {
        let asize = self.array_size;
        if asize > 0 && !self.has_int(asize) {
            let (mut lo, mut hi) = (0, asize);
            while hi - lo > 1 {
                let mid = (lo + hi) / 2;
                if self.has_int(mid) { lo = mid } else { hi = mid }
            }
            return lo;
        }
        let in_array = |k: &Key| k.as_num().is_some_and(|n| n.fract() == 0.0 && n >= 1.0 && n <= asize as f64);
        if self.entries.keys().all(in_array) {
            return asize;
        }
        let (mut i, mut j) = (asize, asize + 1);
        while self.has_int(j) {
            i = j;
            j *= 2;
        }
        while j - i > 1 {
            let mid = (i + j) / 2;
            if self.has_int(mid) { i = mid } else { j = mid }
        }
        i
    }
}

impl Value {
    pub fn str(s: &str) -> Self {
        Value::Str(s.as_bytes().into())
    }

    pub fn table(t: Table) -> Self {
        Value::Table(Rc::new(RefCell::new(t)))
    }

    pub fn truthy(&self) -> bool {
        !matches!(self, Value::Nil | Value::Bool(false))
    }

    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Nil => "nil",
            Value::Bool(_) => "boolean",
            Value::Num(_) => "number",
            Value::Str(_) => "string",
            Value::Table(_) | Value::Host(_) => "table",
            Value::Func(_) => "function",
        }
    }

    /// The value as a table key; `None` for `nil` and NaN.
    pub fn to_key(&self) -> Option<Key> {
        match self {
            Value::Num(n) if n.is_nan() => None,
            Value::Num(n) => Some(Key::num(*n)),
            Value::Str(s) => Some(Key::Str(s.clone())),
            Value::Bool(b) => Some(Key::Bool(*b)),
            _ => None,
        }
    }
}
