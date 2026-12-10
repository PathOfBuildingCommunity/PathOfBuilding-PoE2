//! `utils.stringify` (`Modules/Utils.lua`): writes a value as a Lua literal, which
//! [`crate::lua_literal::parse_return`] reads back after a `return `.

use crate::Value;
use crate::lua_fmt::num_to_string;
use crate::lua_format::lua_format;

/// A Lua value as `utils.stringify` receives it.
#[derive(Clone, Debug, PartialEq)]
pub enum SVal {
    Nil,
    Bool(bool),
    Num(f64),
    Str(String),
    Table(STable),
    /// A value of a type with no literal form (`function`, `userdata`, `thread`), named as by `type()`.
    Opaque(&'static str),
}

/// A Lua table split as `stringify` walks it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct STable {
    /// The `ipairs` run: the values at keys `1..n`, none of them `Nil`.
    pub array: Vec<SVal>,
    /// Every other key; none of them is `n + 1`.
    pub map: Vec<(SVal, SVal)>,
}

/// `utils.stringify(value, allowNewlines, tabs)`: array entries first, then the other keys
/// sorted by `tostring`. Unless `allow_newlines`, every `\r\n`, `\r` and `\n` in a string
/// becomes a space. Fails on an [`SVal::Opaque`] value or key.
pub fn stringify(value: &SVal, allow_newlines: bool, tabs: usize) -> Result<String, String> {
    let mut out = String::new();
    write_value(&mut out, value, allow_newlines, tabs)?;
    Ok(out)
}

fn write_value(out: &mut String, value: &SVal, allow_newlines: bool, tabs: usize) -> Result<(), String> {
    match value {
        SVal::Nil => out.push_str("nil"),
        SVal::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        SVal::Num(n) => out.push_str(&num_to_string(*n)),
        SVal::Str(s) => out.push_str(&quote(s, allow_newlines)),
        SVal::Table(t) => write_table(out, t, allow_newlines, tabs)?,
        SVal::Opaque(ty) => return Err(format!("Disallowed stringify type {ty}")),
    }
    Ok(())
}

fn write_table(out: &mut String, t: &STable, allow_newlines: bool, tabs: usize) -> Result<(), String> {
    let indent = "\t".repeat(tabs);
    out.push_str("{\n");
    for v in &t.array {
        out.push_str(&indent);
        write_value(out, v, allow_newlines, tabs + 1)?;
        out.push_str(",\n");
    }
    let mut keyed: Vec<(String, &SVal, &SVal)> = t.map.iter().map(|(k, v)| (tostring(k), k, v)).collect();
    keyed.sort_by(|a, b| a.0.cmp(&b.0));
    for (_, k, v) in keyed {
        out.push_str(&indent);
        out.push('[');
        write_value(out, k, allow_newlines, 0)?;
        out.push_str("] = ");
        write_value(out, v, allow_newlines, tabs + 1)?;
        out.push_str(",\n");
    }
    out.push_str(&"\t".repeat(tabs.saturating_sub(1)));
    out.push('}');
    Ok(())
}

fn quote(s: &str, allow_newlines: bool) -> String {
    let s = if allow_newlines { s.to_string() } else { s.replace("\r\n", " ").replace(['\r', '\n'], " ") };
    lua_format("%q", &[Value::Str(s)]).expect("%q accepts any string")
}

fn tostring(v: &SVal) -> String {
    match v {
        SVal::Nil => "nil".into(),
        SVal::Bool(b) => b.to_string(),
        SVal::Num(n) => num_to_string(*n),
        SVal::Str(s) => s.clone(),
        SVal::Table(_) => "table".into(),
        SVal::Opaque(ty) => (*ty).into(),
    }
}
