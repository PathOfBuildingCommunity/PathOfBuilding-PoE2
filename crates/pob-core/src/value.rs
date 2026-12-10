//! A dynamic value mirroring a Lua value, used where the original code stores
//! open-ended tables (LIST mod payloads, tag parameters, skill data).
//!
//! A Lua table is represented by [`Table`], which keeps the positional (1..n) part
//! and the keyed part separately so mixed tables round-trip exactly.

use std::collections::BTreeMap;
use std::fmt;

use serde::de::{self, Deserializer, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Serialize, Serializer};

use crate::lua_fmt::num_to_string;
use crate::modifier::Mod;

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Value {
    #[default]
    Nil,
    Bool(bool),
    Num(f64),
    Str(String),
    Table(Box<Table>),
    Mod(Box<Mod>),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Table {
    /// Positional entries; `seq[0]` is Lua index 1.
    pub seq: Vec<Value>,
    /// Keyed entries. Numeric Lua keys outside the sequence are stored as strings.
    pub map: BTreeMap<String, Value>,
}

impl Table {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, key: &str) -> Option<&Value> {
        self.map.get(key)
    }

    pub fn set(&mut self, key: impl Into<String>, value: impl Into<Value>) {
        let value = value.into();
        let key = key.into();
        if value.is_nil() {
            self.map.remove(&key);
        } else {
            self.map.insert(key, value);
        }
    }

    pub fn with(mut self, key: impl Into<String>, value: impl Into<Value>) -> Self {
        self.set(key, value);
        self
    }

    pub fn push(&mut self, value: impl Into<Value>) {
        self.seq.push(value.into());
    }

    /// Lua's `#t` for tables built through this API.
    pub fn len(&self) -> usize {
        self.seq.len()
    }

    pub fn is_empty(&self) -> bool {
        self.seq.is_empty() && self.map.is_empty()
    }
}

impl Value {
    pub fn is_nil(&self) -> bool {
        matches!(self, Value::Nil)
    }

    /// Lua truthiness: everything except `nil` and `false`.
    pub fn truthy(&self) -> bool {
        !matches!(self, Value::Nil | Value::Bool(false))
    }

    pub fn as_num(&self) -> Option<f64> {
        match self {
            Value::Num(n) => Some(*n),
            _ => None,
        }
    }

    /// The number Lua arithmetic sees: numbers, and strings `tonumber` accepts.
    pub fn arith_num(&self) -> Option<f64> {
        match self {
            Value::Num(n) => Some(*n),
            Value::Str(s) => crate::lua_fmt::lua_tonumber(s),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_table(&self) -> Option<&Table> {
        match self {
            Value::Table(t) => Some(t),
            _ => None,
        }
    }

    pub fn as_table_mut(&mut self) -> Option<&mut Table> {
        match self {
            Value::Table(t) => Some(t),
            _ => None,
        }
    }

    pub fn as_mod(&self) -> Option<&Mod> {
        match self {
            Value::Mod(m) => Some(m),
            _ => None,
        }
    }

    pub fn as_mod_mut(&mut self) -> Option<&mut Mod> {
        match self {
            Value::Mod(m) => Some(m),
            _ => None,
        }
    }

    /// `t[key]` for table values; `Nil` otherwise.
    pub fn get(&self, key: &str) -> &Value {
        static NIL: Value = Value::Nil;
        match self {
            Value::Table(t) => t.map.get(key).unwrap_or(&NIL),
            _ => &NIL,
        }
    }

    /// `t[i]` (1-based) for table values; `Nil` otherwise.
    pub fn idx(&self, i: usize) -> &Value {
        static NIL: Value = Value::Nil;
        match self {
            Value::Table(t) if i >= 1 => t.seq.get(i - 1).unwrap_or(&NIL),
            _ => &NIL,
        }
    }

    pub fn num_or(&self, default: f64) -> f64 {
        self.as_num().unwrap_or(default)
    }

    /// Lua `tostring` for scalar values.
    pub fn to_lua_string(&self) -> String {
        match self {
            Value::Nil => "nil".into(),
            Value::Bool(b) => b.to_string(),
            Value::Num(n) => num_to_string(*n),
            Value::Str(s) => s.clone(),
            Value::Table(_) => "table".into(),
            Value::Mod(_) => "table".into(),
        }
    }

    pub fn table(t: Table) -> Value {
        Value::Table(Box::new(t))
    }

    pub fn list<I: IntoIterator<Item = V>, V: Into<Value>>(items: I) -> Value {
        Value::table(Table { seq: items.into_iter().map(Into::into).collect(), map: BTreeMap::new() })
    }
}

impl From<bool> for Value {
    fn from(v: bool) -> Self {
        Value::Bool(v)
    }
}
impl From<f64> for Value {
    fn from(v: f64) -> Self {
        Value::Num(v)
    }
}
impl From<i32> for Value {
    fn from(v: i32) -> Self {
        Value::Num(v as f64)
    }
}
impl From<i64> for Value {
    fn from(v: i64) -> Self {
        Value::Num(v as f64)
    }
}
impl From<u32> for Value {
    fn from(v: u32) -> Self {
        Value::Num(v as f64)
    }
}
impl From<usize> for Value {
    fn from(v: usize) -> Self {
        Value::Num(v as f64)
    }
}
impl From<u64> for Value {
    fn from(v: u64) -> Self {
        Value::Num(v as f64)
    }
}
impl From<&str> for Value {
    fn from(v: &str) -> Self {
        Value::Str(v.to_string())
    }
}
impl From<String> for Value {
    fn from(v: String) -> Self {
        Value::Str(v)
    }
}
impl From<&String> for Value {
    fn from(v: &String) -> Self {
        Value::Str(v.clone())
    }
}
impl From<Table> for Value {
    fn from(v: Table) -> Self {
        Value::table(v)
    }
}
impl From<Mod> for Value {
    fn from(v: Mod) -> Self {
        Value::Mod(Box::new(v))
    }
}
impl<T: Into<Value>> From<Option<T>> for Value {
    fn from(v: Option<T>) -> Self {
        v.map(Into::into).unwrap_or(Value::Nil)
    }
}
impl<T: Into<Value>> From<Vec<T>> for Value {
    fn from(v: Vec<T>) -> Self {
        Value::list(v)
    }
}

// ---------------------------------------------------------------------------
// JSON (see crates/pob-oracle/lua/dump_data.lua for the encoding)

impl<'de> Deserialize<'de> for Value {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(ValueVisitor)
    }
}

struct ValueVisitor;

impl<'de> Visitor<'de> for ValueVisitor {
    type Value = Value;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a Lua value")
    }
    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Nil)
    }
    fn visit_none<E>(self) -> Result<Value, E> {
        Ok(Value::Nil)
    }
    fn visit_bool<E>(self, v: bool) -> Result<Value, E> {
        Ok(Value::Bool(v))
    }
    fn visit_i64<E>(self, v: i64) -> Result<Value, E> {
        Ok(Value::Num(v as f64))
    }
    fn visit_u64<E>(self, v: u64) -> Result<Value, E> {
        Ok(Value::Num(v as f64))
    }
    fn visit_f64<E>(self, v: f64) -> Result<Value, E> {
        Ok(Value::Num(v))
    }
    fn visit_str<E: de::Error>(self, v: &str) -> Result<Value, E> {
        Ok(match v {
            "NaN" => Value::Num(f64::NAN),
            "Infinity" => Value::Num(f64::INFINITY),
            "-Infinity" => Value::Num(f64::NEG_INFINITY),
            _ => Value::Str(v.to_string()),
        })
    }
    fn visit_string<E: de::Error>(self, v: String) -> Result<Value, E> {
        match v.as_str() {
            "NaN" | "Infinity" | "-Infinity" => self.visit_str(&v),
            _ => Ok(Value::Str(v)),
        }
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let mut t = Table::new();
        while let Some(v) = seq.next_element::<Value>()? {
            t.seq.push(v);
        }
        Ok(Value::table(t))
    }
    fn visit_map<A: MapAccess<'de>>(self, mut access: A) -> Result<Value, A::Error> {
        let mut t = Table::new();
        while let Some(k) = access.next_key::<String>()? {
            let v: Value = access.next_value()?;
            if k == "[]" {
                if let Value::Table(inner) = v {
                    t.seq = inner.seq;
                }
            } else {
                t.map.insert(k, v);
            }
        }
        if Mod::looks_like_mod(&t) {
            return Mod::from_table(t).map(|m| Value::Mod(Box::new(m))).map_err(de::Error::custom);
        }
        Ok(Value::table(t))
    }
}

impl Serialize for Value {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Value::Nil => s.serialize_unit(),
            Value::Bool(b) => s.serialize_bool(*b),
            Value::Num(n) if n.fract() == 0.0 && n.abs() < 9.007_199_254_740_992e15 => s.serialize_i64(*n as i64),
            Value::Num(n) => s.serialize_f64(*n),
            Value::Str(v) => s.serialize_str(v),
            Value::Mod(m) => m.to_table().serialize(s),
            Value::Table(t) => t.serialize(s),
        }
    }
}

impl Serialize for Table {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::{SerializeMap, SerializeSeq};
        if self.map.is_empty() && !self.seq.is_empty() {
            let mut seq = s.serialize_seq(Some(self.seq.len()))?;
            for v in &self.seq {
                seq.serialize_element(v)?;
            }
            return seq.end();
        }
        let mut m = s.serialize_map(None)?;
        for (k, v) in &self.map {
            m.serialize_entry(k, v)?;
        }
        if !self.seq.is_empty() {
            m.serialize_entry("[]", &self.seq)?;
        }
        m.end()
    }
}

impl<'de> Deserialize<'de> for Table {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        match Value::deserialize(d)? {
            Value::Table(t) => Ok(*t),
            Value::Mod(m) => Ok(m.to_table()),
            other => Err(de::Error::custom(format!("expected table, got {other:?}"))),
        }
    }
}
