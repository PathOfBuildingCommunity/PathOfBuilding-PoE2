//! Lua comparison semantics for output values: `nil` never orders against a number (the Lua
//! would raise, which the side bar treats as "condition not met") but compares unequal to it.

use pob_core::{Table, Value};

/// `o[key]` as a number.
pub fn num(o: &Table, key: &str) -> Option<f64> {
    o.get(key).and_then(Value::as_num)
}

/// `o[key] or 0`.
pub fn num0(o: &Table, key: &str) -> f64 {
    num(o, key).unwrap_or(0.0)
}

/// Lua truthiness of `o[key]`.
pub fn truthy(o: &Table, key: &str) -> bool {
    o.get(key).is_some_and(Value::truthy)
}

pub fn lt(a: Option<f64>, b: Option<f64>) -> bool {
    matches!((a, b), (Some(a), Some(b)) if a < b)
}

pub fn le(a: Option<f64>, b: Option<f64>) -> bool {
    matches!((a, b), (Some(a), Some(b)) if a <= b)
}

/// `a ~= b` where either side may be `nil`.
pub fn ne(a: Option<f64>, b: Option<f64>) -> bool {
    a != b
}
