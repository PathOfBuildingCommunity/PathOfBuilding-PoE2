//! JSON in the exact form `crates/pob-oracle/lua/dump_data.lua` writes it:
//!
//! - a table whose keys are exactly `1..n` (n >= 1, with `n = #t`) is an array;
//! - any other table is an object with sorted keys (numbers first, numerically), with a
//!   contiguous `1..#t` part kept under `"[]"`; an empty table is `{}`;
//! - a function is `{"$fn":"<source>:<line>"}`;
//! - integral numbers below 2^53 are written as integers, others with `%.17g`.

use std::cmp::Ordering;

use super::value::{Func, Key, Table, Value};

pub fn to_json(v: &Value) -> Vec<u8> {
    let mut out = Vec::new();
    encode(v, &mut out);
    out
}

fn encode(v: &Value, out: &mut Vec<u8>) {
    match v {
        Value::Nil => out.extend_from_slice(b"null"),
        Value::Bool(b) => out.extend_from_slice(if *b { b"true" } else { b"false" }),
        Value::Num(n) => out.extend_from_slice(number(*n).as_bytes()),
        Value::Str(s) => string(s, out),
        Value::Table(t) => table(&t.borrow(), out),
        Value::Host(_) => out.extend_from_slice(b"null"),
        Value::Func(f) => {
            let source = match f.as_ref() {
                Func::Lua(c) => format!("{}:{}", c.chunk.name, c.line),
                Func::Native(_) => "[C]:-1".to_string(),
            };
            out.extend_from_slice(b"{\"$fn\":");
            string(source.as_bytes(), out);
            out.push(b'}');
        }
    }
}

fn table(t: &Table, out: &mut Vec<u8>) {
    let mut n = t.border();
    let is_seq = |k: &Key| k.as_num().is_some_and(|x| x >= 1.0 && x <= n as f64 && is_integer(x));
    let seq_count = t.entries.keys().filter(|k| is_seq(k)).count();
    let mut other: Vec<&Key> = if seq_count == n { t.entries.keys().filter(|k| !is_seq(k)).collect() } else { t.entries.keys().collect() };
    if seq_count != n {
        n = 0;
    }
    if n > 0 && other.is_empty() {
        out.push(b'[');
        sequence(t, n, out);
        out.push(b']');
        return;
    }
    other.sort_by(|a, b| key_order(a, b));
    out.push(b'{');
    let mut first = true;
    for key in other {
        if !first {
            out.push(b',');
        }
        first = false;
        string(key_string(key).as_bytes(), out);
        out.push(b':');
        encode(&t.entries[key], out);
    }
    if n > 0 {
        if !first {
            out.push(b',');
        }
        out.extend_from_slice(b"\"[]\":[");
        sequence(t, n, out);
        out.push(b']');
    }
    out.push(b'}');
}

fn sequence(t: &Table, n: usize, out: &mut Vec<u8>) {
    for i in 1..=n {
        if i > 1 {
            out.push(b',');
        }
        encode(&t.get_int(i), out);
    }
}

/// `sortKeys`: numbers before strings, each in natural order.
fn key_order(a: &Key, b: &Key) -> Ordering {
    match (a, b) {
        (Key::Num(_), Key::Num(_)) => a.as_num().unwrap().total_cmp(&b.as_num().unwrap()),
        (Key::Str(x), Key::Str(y)) => x.cmp(y),
        (Key::Num(_), _) => Ordering::Less,
        (_, Key::Num(_)) => Ordering::Greater,
        _ => key_string(a).cmp(&key_string(b)),
    }
}

fn key_string(k: &Key) -> String {
    match k {
        Key::Num(_) => number(k.as_num().unwrap()).replace('"', ""),
        Key::Str(s) => String::from_utf8_lossy(s).into_owned(),
        Key::Bool(b) => b.to_string(),
    }
}

fn is_integer(n: f64) -> bool {
    n == n.floor() && n.abs() < 9_007_199_254_740_992.0
}

fn number(n: f64) -> String {
    if n.is_nan() {
        return "\"NaN\"".into();
    }
    if n.is_infinite() {
        return if n > 0.0 { "\"Infinity\"" } else { "\"-Infinity\"" }.into();
    }
    if is_integer(n) {
        return format!("{}", n as i64);
    }
    pob_core::lua_fmt::format_g(n, 17)
}

/// `encodeString`: escapes quotes, backslashes and control characters; other bytes are
/// copied as they are.
fn string(s: &[u8], out: &mut Vec<u8>) {
    out.push(b'"');
    for &c in s {
        match c {
            b'"' => out.extend_from_slice(b"\\\""),
            b'\\' => out.extend_from_slice(b"\\\\"),
            b'\n' => out.extend_from_slice(b"\\n"),
            b'\r' => out.extend_from_slice(b"\\r"),
            b'\t' => out.extend_from_slice(b"\\t"),
            c if c < 0x20 || c == 0x7f => out.extend_from_slice(format!("\\u{c:04x}").as_bytes()),
            c => out.push(c),
        }
    }
    out.push(b'"');
}
