//! The Lua value semantics ModParser relies on (coercion, truthiness, table indexing,
//! string library), expressed over [`Value`] so the table entries can be ported
//! expression for expression.
//!
//! Errors Lua would raise (arithmetic on `nil`, comparing a number with a string, ...)
//! panic with the same wording.

use pob_core::lua_fmt::num_to_string;
use pob_core::{SkillType, Table, Value};
use pob_lua_pattern::{self as lp, Captures, Repl};

pub fn v(x: impl Into<Value>) -> Value {
    x.into()
}

/// `select(i + 1, ...)` of a call's arguments.
pub fn arg(args: &[Value], i: usize) -> Value {
    args.get(i).cloned().unwrap_or_default()
}

pub fn st(t: SkillType) -> Value {
    Value::Num(f64::from(t.0))
}

pub fn truthy(x: &Value) -> bool {
    x.truthy()
}

pub fn tonumber(x: impl Into<Value>) -> Value {
    match x.into() {
        Value::Num(n) => Value::Num(n),
        Value::Str(s) => str_to_number(&s).map(Value::Num).unwrap_or_default(),
        _ => Value::Nil,
    }
}

/// LuaJIT's string-to-number conversion: optional surrounding whitespace, decimal
/// with optional fraction and exponent, or `0x` hexadecimal.
pub fn str_to_number(s: &str) -> Option<f64> {
    let t = s.trim_matches(|c: char| c.is_ascii_whitespace());
    let (neg, body) = match t.as_bytes().first() {
        Some(b'-') => (true, &t[1..]),
        Some(b'+') => (false, &t[1..]),
        _ => (false, t),
    };
    let n = if let Some(hex) = body.strip_prefix("0x").or_else(|| body.strip_prefix("0X")) {
        if hex.is_empty() || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        hex.bytes().fold(0f64, |acc, b| {
            acc * 16.0 + f64::from((b as char).to_digit(16).unwrap_or(0))
        })
    } else {
        if !is_decimal_literal(body) {
            return None;
        }
        body.parse::<f64>().ok()?
    };
    Some(if neg { -n } else { n })
}

fn is_decimal_literal(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = 0;
    let int_digits = b.iter().take_while(|c| c.is_ascii_digit()).count();
    i += int_digits;
    let mut frac_digits = 0;
    if b.get(i) == Some(&b'.') {
        i += 1;
        frac_digits = b[i..].iter().take_while(|c| c.is_ascii_digit()).count();
        i += frac_digits;
    }
    if int_digits + frac_digits == 0 {
        return false;
    }
    if matches!(b.get(i), Some(b'e' | b'E')) {
        i += 1;
        if matches!(b.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        let exp_digits = b[i..].iter().take_while(|c| c.is_ascii_digit()).count();
        if exp_digits == 0 {
            return false;
        }
        i += exp_digits;
    }
    i == b.len()
}

fn arith_operand(x: &Value) -> f64 {
    match x {
        Value::Num(n) => *n,
        Value::Str(s) => str_to_number(s)
            .unwrap_or_else(|| panic!("attempt to perform arithmetic on a string value")),
        other => panic!(
            "attempt to perform arithmetic on a {} value",
            type_name(other)
        ),
    }
}

fn arith(a: Value, b: Value, f: impl Fn(f64, f64) -> f64) -> Value {
    Value::Num(f(arith_operand(&a), arith_operand(&b)))
}

pub fn add(a: impl Into<Value>, b: impl Into<Value>) -> Value {
    arith(a.into(), b.into(), |x, y| x + y)
}

pub fn sub(a: impl Into<Value>, b: impl Into<Value>) -> Value {
    arith(a.into(), b.into(), |x, y| x - y)
}

pub fn mul(a: impl Into<Value>, b: impl Into<Value>) -> Value {
    arith(a.into(), b.into(), |x, y| x * y)
}

pub fn div(a: impl Into<Value>, b: impl Into<Value>) -> Value {
    arith(a.into(), b.into(), |x, y| x / y)
}

pub fn neg(a: impl Into<Value>) -> Value {
    Value::Num(-arith_operand(&a.into()))
}

pub fn type_name(x: &Value) -> &'static str {
    match x {
        Value::Nil => "nil",
        Value::Bool(_) => "boolean",
        Value::Num(_) => "number",
        Value::Str(_) => "string",
        Value::Table(_) | Value::Mod(_) => "table",
    }
}

/// The string a value contributes to `..` or a string library call.
pub fn coerce_str(x: &Value) -> String {
    match x {
        Value::Str(s) => s.clone(),
        Value::Num(n) => num_to_string(*n),
        other => panic!("attempt to concatenate a {} value", type_name(other)),
    }
}

pub fn concat(parts: Vec<Value>) -> Value {
    Value::Str(parts.iter().map(coerce_str).collect())
}

/// Raw equality. Distinct tables are never equal, as in Lua.
pub fn eq(a: impl Into<Value>, b: impl Into<Value>) -> bool {
    match (a.into(), b.into()) {
        (Value::Nil, Value::Nil) => true,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Num(x), Value::Num(y)) => x == y,
        (Value::Str(x), Value::Str(y)) => x == y,
        _ => false,
    }
}

/// The `#` operator.
pub fn len(x: &Value) -> Value {
    match x {
        Value::Str(s) => Value::Num(s.len() as f64),
        Value::Table(t) => Value::Num(t.seq.len() as f64),
        other => panic!("attempt to get length of a {} value", type_name(other)),
    }
}

/// A table constructor with only positional entries. Trailing `nil`s do not count
/// towards the length.
pub fn seq(mut items: Vec<Value>) -> Value {
    while items.last().is_some_and(Value::is_nil) {
        items.pop();
    }
    Value::table(Table {
        seq: items,
        ..Table::new()
    })
}

/// A table constructor with only named entries; `nil` fields are absent.
pub fn kv(fields: Vec<(&str, Value)>) -> Value {
    let mut t = Table::new();
    for (k, x) in fields {
        t.set(k, x);
    }
    Value::table(t)
}

/// A table constructor mixing positional and keyed entries.
pub fn mixed(items: Vec<Value>, fields: Vec<(Value, Value)>) -> Value {
    let mut t = seq(items);
    for (k, x) in fields {
        set(&mut t, k, x);
    }
    t
}

/// `t[k]` for reads. Indexing a string yields `nil` (its metatable only has methods).
pub fn index(t: &Value, k: impl Into<Value>) -> Value {
    let k = k.into();
    match t {
        Value::Table(tbl) => table_get(tbl, &k),
        Value::Mod(m) => table_get(&m.to_table(), &k),
        Value::Str(_) => Value::Nil,
        other => panic!("attempt to index a {} value", type_name(other)),
    }
}

fn table_get(t: &Table, k: &Value) -> Value {
    match k {
        Value::Str(s) => t.map.get(s).cloned().unwrap_or_default(),
        Value::Num(n) => match seq_index(*n, t.seq.len()) {
            Some(i) => t.seq[i].clone(),
            None => t.map.get(&num_to_string(*n)).cloned().unwrap_or_default(),
        },
        _ => Value::Nil,
    }
}

fn seq_index(n: f64, len: usize) -> Option<usize> {
    (n.fract() == 0.0 && n >= 1.0 && (n as usize) <= len).then(|| n as usize - 1)
}

/// `t[k] = x`.
pub fn set(t: &mut Value, k: impl Into<Value>, x: impl Into<Value>) {
    let Value::Table(tbl) = t else {
        panic!("attempt to index a {} value", type_name(t));
    };
    let (k, x) = (k.into(), x.into());
    match k {
        Value::Str(s) => tbl.set(s, x),
        Value::Num(n) if n.fract() == 0.0 && n >= 1.0 && n as usize <= tbl.seq.len() + 1 => {
            let i = n as usize - 1;
            if i == tbl.seq.len() {
                if x.is_nil() {
                    return;
                }
                tbl.seq.push(x);
                absorb_numeric_keys(tbl);
                return;
            }
            tbl.seq[i] = x;
            while tbl.seq.last().is_some_and(Value::is_nil) {
                tbl.seq.pop();
            }
        }
        Value::Num(n) => tbl.set(num_to_string(n), x),
        other => panic!("unsupported table key type {}", type_name(&other)),
    }
}

fn absorb_numeric_keys(t: &mut Table) {
    while let Some(x) = t.map.remove(&(t.seq.len() + 1).to_string()) {
        t.seq.push(x);
    }
}

/// `table.insert(t, x)`.
pub fn push(t: &mut Value, x: impl Into<Value>) {
    let n = match t {
        Value::Table(tbl) => tbl.seq.len() + 1,
        other => panic!(
            "bad argument #1 to 'insert' (table expected, got {})",
            type_name(other)
        ),
    };
    set(t, Value::Num(n as f64), x);
}

/// `ipairs(t)`: `(index, value)` pairs up to the first `nil`.
pub fn ipairs(t: &Value) -> Vec<(Value, Value)> {
    let Value::Table(tbl) = t else {
        panic!(
            "bad argument #1 to 'ipairs' (table expected, got {})",
            type_name(t)
        );
    };
    tbl.seq
        .iter()
        .take_while(|x| !x.is_nil())
        .enumerate()
        .map(|(i, x)| (Value::Num((i + 1) as f64), x.clone()))
        .collect()
}

pub fn math_min(items: Vec<Value>) -> Value {
    Value::Num(
        items
            .iter()
            .map(arith_operand)
            .fold(f64::INFINITY, f64::min),
    )
}

pub fn math_floor(x: impl Into<Value>) -> Value {
    Value::Num(arith_operand(&x.into()).floor())
}

/// The replacement argument of `string.gsub`.
pub enum GRepl {
    Str(Value),
    Upper,
}

pub fn lower(s: impl Into<Value>) -> Value {
    Value::Str(coerce_str(&s.into()).to_ascii_lowercase())
}

pub fn upper(s: impl Into<Value>) -> Value {
    Value::Str(coerce_str(&s.into()).to_ascii_uppercase())
}

/// First result of `s:gsub(pat, repl)`.
pub fn gsub(s: impl Into<Value>, pat: impl Into<Value>, repl: GRepl) -> Value {
    let s = coerce_str(&s.into());
    let pat = coerce_str(&pat.into());
    let out = match repl {
        GRepl::Str(r) => lp::gsub(&s, &pat, Repl::Str(&coerce_str(&r)), None).0,
        GRepl::Upper => lp::replace_with(&s, &pat, |c| Some(first_capture(c).to_ascii_uppercase())),
    };
    Value::Str(out)
}

fn first_capture(c: &Captures<'_>) -> String {
    c.str(0).into_owned()
}

/// `s:sub(i, j)` with Lua's negative-index rules.
pub fn sub_str(s: impl Into<Value>, i: impl Into<Value>, j: impl Into<Value>) -> Value {
    let s = coerce_str(&s.into());
    let len = s.len() as i64;
    let norm = |p: i64| if p < 0 { len + p + 1 } else { p };
    let i = norm(arith_operand(&i.into()) as i64).max(1);
    let j = match j.into() {
        Value::Nil => len,
        x => norm(arith_operand(&x) as i64).min(len),
    };
    if i > j {
        return Value::Str(String::new());
    }
    Value::Str(String::from_utf8_lossy(&s.as_bytes()[(i - 1) as usize..j as usize]).into_owned())
}

/// The first capture of every `s:gmatch(pat)` iteration.
pub fn gmatch(s: impl Into<Value>, pat: impl Into<Value>) -> Vec<Value> {
    let s = coerce_str(&s.into());
    let pat = coerce_str(&pat.into());
    lp::gmatch(&s, &pat).map(|c| capture_value(&c, 0)).collect()
}

pub fn capture_value(c: &Captures<'_>, i: usize) -> Value {
    match c.get(i) {
        Some(lp::Capture::Position(p)) => Value::Num(p as f64),
        Some(cap) => Value::Str(cap.text().into_owned()),
        None => Value::Nil,
    }
}

/// `string.format` for the `%s` and `%d` directives ModParser uses.
pub fn format(fmt: impl Into<Value>, items: Vec<Value>) -> Value {
    let fmt = coerce_str(&fmt.into());
    let mut out = String::new();
    let mut items = items.into_iter();
    let mut chars = fmt.chars();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('%') => out.push('%'),
            Some('s') => out.push_str(&coerce_str(&items.next().unwrap_or_default())),
            Some('d') => out.push_str(&format!(
                "{}",
                arith_operand(&items.next().unwrap_or_default()) as i64
            )),
            other => panic!("unsupported format directive %{other:?}"),
        }
    }
    Value::Str(out)
}

/// `firstToUpper`: upper-cases a leading lowercase letter.
pub fn first_to_upper(s: impl Into<Value>) -> Value {
    gsub(s, "^%l", GRepl::Upper)
}

/// `combineToUpper`: `firstToUpper` of every `sep_pattern` match, concatenated.
pub fn combine_to_upper(s: impl Into<Value>, sep_pattern: impl Into<Value>) -> Value {
    let sep = match sep_pattern.into() {
        Value::Nil => "%S+".to_string(),
        x => coerce_str(&x),
    };
    let words = gmatch(s, sep);
    concat(words.into_iter().map(first_to_upper).collect())
}

/// `{ a, b, ... }`.
macro_rules! list {
    ($($e:expr),* $(,)?) => {
        $crate::lua::seq(vec![$(::pob_core::Value::from($e)),*])
    };
}

/// `{ key = value, ... }`.
macro_rules! tbl {
    ($($k:ident = $e:expr),* $(,)?) => {
        $crate::lua::kv(vec![$((stringify!($k), ::pob_core::Value::from($e))),*])
    };
}

/// `a .. b .. c`.
macro_rules! cat {
    ($($e:expr),+ $(,)?) => {
        $crate::lua::concat(vec![$(::pob_core::Value::from($e)),+])
    };
}

/// `modLib.createMod(name, type, value, ...)`.
macro_rules! md {
    ($name:expr, $ty:expr, $val:expr $(, $a:expr)* $(,)?) => {
        $crate::create::create_mod(
            ::pob_core::Value::from($name),
            ::pob_core::Value::from($ty),
            ::pob_core::Value::from($val),
            vec![$(::pob_core::Value::from($a)),*],
        )
    };
}

/// `flag(name, ...)`: a `FLAG` mod with value `true`.
macro_rules! fl {
    ($name:expr $(, $a:expr)* $(,)?) => {
        $crate::create::create_mod(
            ::pob_core::Value::from($name),
            ::pob_core::Value::from("FLAG"),
            ::pob_core::Value::Bool(true),
            vec![$(::pob_core::Value::from($a)),*],
        )
    };
}

pub(crate) use {cat, fl, list, md, tbl};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number_coercion() {
        assert_eq!(str_to_number(" 12 "), Some(12.0));
        assert_eq!(str_to_number("0x1F"), Some(31.0));
        assert_eq!(str_to_number("1.5e2"), Some(150.0));
        assert_eq!(str_to_number(".5"), Some(0.5));
        assert_eq!(str_to_number("5."), Some(5.0));
        assert_eq!(str_to_number("inf"), None);
        assert_eq!(str_to_number(""), None);
        assert_eq!(str_to_number("+"), None);
    }

    #[test]
    fn table_semantics() {
        let mut t = list![1, Value::Nil, 3, Value::Nil];
        assert_eq!(len(&t), Value::Num(3.0));
        push(&mut t, 4);
        assert_eq!(index(&t, 4), Value::Num(4.0));
        assert_eq!(ipairs(&t).len(), 1);
        assert_eq!(index(&tbl! { type = "x" }, "type"), Value::from("x"));
    }

    #[test]
    fn strings() {
        assert_eq!(first_to_upper("fire damage"), Value::from("Fire damage"));
        assert_eq!(
            combine_to_upper("light stunned", Value::Nil),
            Value::from("LightStunned")
        );
        assert_eq!(sub_str("chaos", 2, Value::Nil), Value::from("haos"));
        assert_eq!(cat!("a", 1.5, 2), Value::from("a1.52"));
    }
}
