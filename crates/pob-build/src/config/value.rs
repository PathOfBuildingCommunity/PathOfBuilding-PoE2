//! Values stored in config inputs and placeholders: Lua numbers, strings or booleans.

use std::fmt;

use pob_core::Value;
use pob_core::lua_fmt::num_to_string;

use crate::lua::lua_tonumber;

#[derive(Clone, Debug, PartialEq)]
pub enum ConfigValue {
    Bool(bool),
    Num(f64),
    Str(String),
}

impl ConfigValue {
    /// Lua's `type(v)`.
    pub fn lua_type(&self) -> &'static str {
        match self {
            ConfigValue::Bool(_) => "boolean",
            ConfigValue::Num(_) => "number",
            ConfigValue::Str(_) => "string",
        }
    }

    /// The value as used in arithmetic: strings coerce like Lua's `tonumber`, and
    /// anything that does not convert counts as 0.
    pub fn num(&self) -> f64 {
        match self {
            ConfigValue::Num(n) => *n,
            ConfigValue::Str(s) => lua_tonumber(s).unwrap_or(0.0),
            ConfigValue::Bool(b) => f64::from(u8::from(*b)),
        }
    }

    /// The string payload, or `""` for other types.
    pub fn str(&self) -> &str {
        match self {
            ConfigValue::Str(s) => s,
            _ => "",
        }
    }

    pub fn as_num(&self) -> Option<f64> {
        match self {
            ConfigValue::Num(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            ConfigValue::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// Lua's `tostring(v)`.
    pub fn to_lua_string(&self) -> String {
        match self {
            ConfigValue::Bool(b) => b.to_string(),
            ConfigValue::Num(n) => num_to_string(*n),
            ConfigValue::Str(s) => s.clone(),
        }
    }

    pub fn to_value(&self) -> Value {
        match self {
            ConfigValue::Bool(b) => Value::Bool(*b),
            ConfigValue::Num(n) => Value::Num(*n),
            ConfigValue::Str(s) => Value::Str(s.clone()),
        }
    }

    pub fn from_json(v: &serde_json::Value) -> Option<ConfigValue> {
        match v {
            serde_json::Value::Bool(b) => Some(ConfigValue::Bool(*b)),
            serde_json::Value::Number(n) => n.as_f64().map(ConfigValue::Num),
            serde_json::Value::String(s) => Some(ConfigValue::Str(s.clone())),
            _ => None,
        }
    }

    pub fn to_json(&self) -> serde_json::Value {
        match self {
            ConfigValue::Bool(b) => serde_json::Value::Bool(*b),
            ConfigValue::Num(n) if n.fract() == 0.0 && n.abs() < 9.007_199_254_740_992e15 => {
                serde_json::json!(*n as i64)
            }
            ConfigValue::Num(n) => serde_json::json!(*n),
            ConfigValue::Str(s) => serde_json::Value::String(s.clone()),
        }
    }
}

impl fmt::Display for ConfigValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_lua_string())
    }
}

impl From<bool> for ConfigValue {
    fn from(v: bool) -> Self {
        ConfigValue::Bool(v)
    }
}
impl From<f64> for ConfigValue {
    fn from(v: f64) -> Self {
        ConfigValue::Num(v)
    }
}
impl From<i32> for ConfigValue {
    fn from(v: i32) -> Self {
        ConfigValue::Num(f64::from(v))
    }
}
impl From<&str> for ConfigValue {
    fn from(v: &str) -> Self {
        ConfigValue::Str(v.to_string())
    }
}
impl From<String> for ConfigValue {
    fn from(v: String) -> Self {
        ConfigValue::Str(v)
    }
}

impl PartialEq<&str> for ConfigValue {
    fn eq(&self, other: &&str) -> bool {
        matches!(self, ConfigValue::Str(s) if s == other)
    }
}

impl PartialEq<f64> for ConfigValue {
    fn eq(&self, other: &f64) -> bool {
        matches!(self, ConfigValue::Num(n) if n == other)
    }
}
