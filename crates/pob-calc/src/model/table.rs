//! Lua-style access to string-keyed [`Table`]s (skill data, config input, weapon data).

use pob_core::{Table, Value};

/// Reads of `t.key` with Lua semantics: a missing key is `nil`.
pub trait TableExt {
    fn value(&self, key: &str) -> &Value;

    /// `t.key` as a number, `None` for `nil` or a non-number.
    fn opt_num(&self, key: &str) -> Option<f64> {
        self.value(key).as_num()
    }

    /// `t.key or 0`.
    fn num(&self, key: &str) -> f64 {
        self.opt_num(key).unwrap_or(0.0)
    }

    /// Lua truthiness of `t.key`.
    fn flag(&self, key: &str) -> bool {
        self.value(key).truthy()
    }

    fn opt_str(&self, key: &str) -> Option<&str> {
        self.value(key).as_str()
    }

    fn has(&self, key: &str) -> bool {
        !self.value(key).is_nil()
    }
}

impl TableExt for Table {
    fn value(&self, key: &str) -> &Value {
        static NIL: Value = Value::Nil;
        self.get(key).unwrap_or(&NIL)
    }
}

impl TableExt for Value {
    fn value(&self, key: &str) -> &Value {
        self.get(key)
    }
}

/// `copyTable(t)` merged with `over` (the `for k, v in pairs(over) do t[k] = v end` idiom).
pub fn merged(base: &Table, over: &Table) -> Table {
    let mut out = base.clone();
    for (k, v) in &over.map {
        out.set(k.clone(), v.clone());
    }
    out
}
