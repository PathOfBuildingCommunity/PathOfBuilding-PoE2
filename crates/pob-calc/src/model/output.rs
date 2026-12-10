//! `actor.output`: the calculation results, keyed by stat name.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use pob_core::Value;

/// Output tables are shared by reference, as in Lua (`env.minion.output = output.Minion`).
pub type OutputRef = Rc<RefCell<Output>>;

/// A Lua output table: scalar values (numbers, booleans, strings, plain data tables)
/// plus nested output tables (`MainHand`, `OffHand`, `Minion`).
#[derive(Debug, Default)]
pub struct Output {
    values: BTreeMap<String, Value>,
    children: BTreeMap<String, OutputRef>,
}

impl Output {
    pub fn new_ref() -> OutputRef {
        Rc::new(RefCell::new(Output::default()))
    }

    /// `output[key]`, or `Nil`.
    pub fn value(&self, key: &str) -> &Value {
        static NIL: Value = Value::Nil;
        self.values.get(key).unwrap_or(&NIL)
    }

    /// `output[key]` when it is a number.
    pub fn get(&self, key: &str) -> Option<f64> {
        self.value(key).as_num()
    }

    /// `output[key] or 0`. Use [`Output::get`] where the Lua distinguishes `nil`.
    pub fn num(&self, key: &str) -> f64 {
        self.get(key).unwrap_or(0.0)
    }

    /// Lua truthiness of `output[key]`.
    pub fn flag(&self, key: &str) -> bool {
        self.value(key).truthy()
    }

    pub fn has(&self, key: &str) -> bool {
        self.values.contains_key(key) || self.children.contains_key(key)
    }

    /// `output[key] = value`; assigning `Nil` removes the key.
    pub fn set(&mut self, key: impl Into<String>, value: impl Into<Value>) {
        let key = key.into();
        let value = value.into();
        if value.is_nil() {
            self.values.remove(&key);
        } else {
            self.values.insert(key, value);
        }
    }

    /// `output[key] = modDB:Flag(...)`: `Flag` returns nil, not false, so a false flag
    /// removes the key.
    pub fn set_flag(&mut self, key: impl Into<String>, value: bool) {
        self.set(key, if value { Value::Bool(true) } else { Value::Nil });
    }

    /// `output[key] = (output[key] or 0) + delta`.
    pub fn add(&mut self, key: &str, delta: f64) {
        let v = self.num(key) + delta;
        self.set(key, v);
    }

    /// A nested output table (`output.MainHand`).
    pub fn child(&self, key: &str) -> Option<OutputRef> {
        self.children.get(key).cloned()
    }

    /// `output[key] = table` for a nested output table.
    pub fn set_child(&mut self, key: impl Into<String>, child: OutputRef) {
        self.children.insert(key.into(), child);
    }

    /// `output[key] = output[key] or { }`.
    pub fn ensure_child(&mut self, key: &str) -> OutputRef {
        self.children.entry(key.to_string()).or_insert_with(Output::new_ref).clone()
    }

    pub fn remove_child(&mut self, key: &str) -> Option<OutputRef> {
        self.children.remove(key)
    }

    pub fn values(&self) -> impl Iterator<Item = (&String, &Value)> {
        self.values.iter()
    }

    pub fn children(&self) -> impl Iterator<Item = (&String, &OutputRef)> {
        self.children.iter()
    }
}
