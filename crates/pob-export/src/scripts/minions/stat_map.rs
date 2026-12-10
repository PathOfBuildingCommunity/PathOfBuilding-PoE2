//! `Data/SkillStatMap.lua`, evaluated by the pure-Rust `luadata` evaluator. The map is
//! Lua code (mod/flag/skill constructor calls, `ModFlag`/`KeywordFlag`/`SkillType`
//! lookups, `OR64`, `bit.bor`), so running the source keeps it authoritative instead of
//! mirroring it.

use anyhow::{Result, anyhow};

use super::super::lua_error;
use crate::context::Ctx;
use crate::lua_util::num;
use crate::luadata::value::{Key, Table, TableRef, Value};
use crate::luadata::{SKILL_MAKERS, Shape, evaluate};

pub struct SkillStatMap {
    map: TableRef,
}

impl SkillStatMap {
    /// `LoadModule("../Data/SkillStatMap.lua")(makeSkillMod, makeFlagMod, makeSkillDataMod)`.
    pub fn load(ctx: &Ctx) -> Result<Self> {
        let src = ctx.ws.read_text("Data/SkillStatMap.lua")?;
        match evaluate("Data/SkillStatMap.lua", src.as_bytes(), Shape::Called(SKILL_MAKERS))? {
            Value::Table(map) => Ok(Self { map }),
            other => lua_error(format!("Data/SkillStatMap.lua returned a {}", other.type_name())),
        }
    }

    /// The `mod("Name", "TYPE", value, flags, keywordFlags[, tag...]` text for
    /// `stat` at `stat_value`, without the closing parenthesis; `None` when unmapped.
    pub fn mod_call(&self, stat: &str, stat_value: f64) -> Result<Option<String>> {
        let entry = self.map.borrow().get_str(stat);
        if !entry.truthy() {
            return Ok(None);
        }
        let Value::Table(entry) = entry else { return lua_error("attempt to index a non-table stat map entry") };
        let entry = entry.borrow();
        let Value::Table(new_mod) = entry.get_int(1) else {
            return lua_error("attempt to index local 'newMod' (a nil value)");
        };
        let new_mod = new_mod.borrow();

        let value = match new_mod.get_str("value") {
            Value::Nil | Value::Bool(_) => scaled_value(&entry, stat_value)?,
            Value::Table(t) => table_to_string(&t.borrow(), "")?,
            _ => return lua_error("bad argument #1 to 'pairs' (table expected)"),
        };
        let mut call = format!(
            "mod(\"{}\", \"{}\", {value}, {}, {}",
            write_arg(&new_mod.get_str("name"))?,
            write_arg(&new_mod.get_str("type"))?,
            write_arg(&or_zero(new_mod.get_str("flags")))?,
            write_arg(&or_zero(new_mod.get_str("keywordFlags")))?,
        );
        for i in 1.. {
            match new_mod.get_int(i) {
                Value::Nil => break,
                Value::Table(extra) => {
                    call.push_str(", ");
                    call.push_str(&table_to_string(&extra.borrow(), "")?);
                }
                _ => return lua_error("bad argument #1 to 'pairs' (table expected)"),
            }
        }
        Ok(Some(call))
    }
}

/// `skillStatMap[id].value or statValue * (mult or 1) / (div or 1)`.
fn scaled_value(entry: &Table, stat_value: f64) -> Result<String> {
    let fixed = entry.get_str("value");
    if fixed.truthy() {
        return write_arg(&fixed);
    }
    let factor = |k: &str| -> Result<f64> {
        match entry.get_str(k) {
            Value::Nil | Value::Bool(false) => Ok(1.0),
            Value::Num(n) => Ok(n),
            _ => Err(anyhow!("attempt to perform arithmetic on field '{k}'")),
        }
    };
    Ok(num(stat_value * factor("mult")? / factor("div")?))
}

/// `tableToString(tbl, pre)`: keys sorted, nested tables flattened with a dotted
/// prefix. A nested table emits no separator before it, as in the Lua original.
fn table_to_string(t: &Table, pre: &str) -> Result<String> {
    let mut names: Vec<&Key> = t.entries.keys().collect();
    sort_keys(&mut names)?;
    let mut s = String::from("{ ");
    for (i, name) in names.iter().enumerate() {
        let key = format!("{pre}{}", key_arg(name)?);
        match &t.entries[*name] {
            Value::Table(inner) => s.push_str(&table_to_string(&inner.borrow(), &format!("{key}."))?),
            v => {
                if i > 0 {
                    s.push_str(", ");
                }
                let quote = if matches!(v, Value::Str(_)) { "\"" } else { "" };
                s.push_str(&format!("{key} = {quote}{}{quote}", tostring(v)?));
            }
        }
    }
    s.push_str(" }");
    Ok(s)
}

fn sort_keys(names: &mut [&Key]) -> Result<()> {
    if names.iter().all(|n| matches!(n, Key::Str(_))) {
        names.sort_by(|a, b| match (a, b) {
            (Key::Str(a), Key::Str(b)) => a.cmp(b),
            _ => unreachable!(),
        });
        return Ok(());
    }
    if !names.iter().all(|n| n.as_num().is_some()) {
        return Err(anyhow!("attempt to compare mixed table keys"));
    }
    names.sort_by(|a, b| a.as_num().unwrap().total_cmp(&b.as_num().unwrap()));
    Ok(())
}

fn key_arg(k: &Key) -> Result<String> {
    match k {
        Key::Str(s) => Ok(String::from_utf8_lossy(s).into_owned()),
        Key::Num(_) => Ok(num(k.as_num().unwrap())),
        Key::Bool(_) => Err(anyhow!("bad argument to 'write' (string expected, got boolean)")),
    }
}

/// What `file:write` and `..` accept: strings and numbers.
fn write_arg(v: &Value) -> Result<String> {
    match v {
        Value::Str(s) => Ok(String::from_utf8_lossy(s).into_owned()),
        Value::Num(n) => Ok(num(*n)),
        _ => Err(anyhow!("bad argument to 'write' (string expected, got {})", v.type_name())),
    }
}

fn tostring(v: &Value) -> Result<String> {
    match v {
        Value::Bool(b) => Ok(b.to_string()),
        _ => write_arg(v),
    }
}

fn or_zero(v: Value) -> Value {
    if v.truthy() { v } else { Value::Num(0.0) }
}
