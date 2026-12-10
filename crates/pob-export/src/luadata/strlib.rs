//! The `string` library functions reachable as methods (`s:match(p)`), which every
//! string shares through its metatable even inside an environment without globals.

use anyhow::{Result, anyhow, bail};
use pob_lua_pattern::{self as pat, Capture, Repl};

use super::value::{Key, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrFn {
    Byte,
    Find,
    Format,
    Gsub,
    Len,
    Lower,
    Match,
    Rep,
    Reverse,
    Sub,
    Upper,
}

impl StrFn {
    pub fn by_name(name: &[u8]) -> Option<Self> {
        Some(match name {
            b"byte" => Self::Byte,
            b"find" => Self::Find,
            b"format" => Self::Format,
            b"gsub" => Self::Gsub,
            b"len" => Self::Len,
            b"lower" => Self::Lower,
            b"match" => Self::Match,
            b"rep" => Self::Rep,
            b"reverse" => Self::Reverse,
            b"sub" => Self::Sub,
            b"upper" => Self::Upper,
            _ => return None,
        })
    }

    fn name(self) -> &'static str {
        match self {
            Self::Byte => "byte",
            Self::Find => "find",
            Self::Format => "format",
            Self::Gsub => "gsub",
            Self::Len => "len",
            Self::Lower => "lower",
            Self::Match => "match",
            Self::Rep => "rep",
            Self::Reverse => "reverse",
            Self::Sub => "sub",
            Self::Upper => "upper",
        }
    }
}

pub fn call(f: StrFn, args: Vec<Value>) -> Result<Vec<Value>> {
    let arg = |i: usize| args.get(i).cloned().unwrap_or(Value::Nil);
    let s = string_arg(f, &arg(0), 1)?;
    let bytes = |v: Vec<u8>| Value::Str(v.into());
    Ok(match f {
        StrFn::Len => vec![Value::Num(s.len() as f64)],
        StrFn::Lower => vec![bytes(s.to_ascii_lowercase())],
        StrFn::Upper => vec![bytes(s.to_ascii_uppercase())],
        StrFn::Reverse => vec![bytes(s.iter().rev().copied().collect())],
        StrFn::Rep => {
            let n = int_arg(f, &arg(1), 2, None)?;
            vec![bytes(s.repeat(n.max(0) as usize))]
        }
        StrFn::Sub => {
            let (i, j) = (int_arg(f, &arg(1), 2, Some(1))?, int_arg(f, &arg(2), 3, Some(-1))?);
            let (start, end) = sub_range(s.len(), i, j);
            vec![bytes(s.get(start..end).unwrap_or_default().to_vec())]
        }
        StrFn::Byte => {
            let i = int_arg(f, &arg(1), 2, Some(1))?;
            let j = int_arg(f, &arg(2), 3, Some(i))?;
            let (start, end) = sub_range(s.len(), i, j);
            s.get(start..end).unwrap_or_default().iter().map(|b| Value::Num(*b as f64)).collect()
        }
        StrFn::Find => {
            let p = string_arg(f, &arg(1), 2)?;
            let init = int_arg(f, &arg(2), 3, Some(1))?;
            let plain = arg(3).truthy();
            match pat::try_find(&s, &p, init, plain).map_err(|e| anyhow!("{e}"))? {
                None => vec![Value::Nil],
                Some(found) => [Value::Num(found.start as f64), Value::Num(found.end as f64)].into_iter().chain(found.captures.iter().map(capture)).collect(),
            }
        }
        StrFn::Match => {
            let p = string_arg(f, &arg(1), 2)?;
            let init = int_arg(f, &arg(2), 3, Some(1))?;
            match pat::try_match(&s, &p, init).map_err(|e| anyhow!("{e}"))? {
                None => vec![Value::Nil],
                Some(caps) => caps.iter().map(|c| capture(&c)).collect(),
            }
        }
        StrFn::Gsub => {
            let p = string_arg(f, &arg(1), 2)?;
            let max = match arg(3) {
                Value::Nil => None,
                v => Some(int_arg(f, &v, 4, None)?.max(0) as usize),
            };
            let (out, n) = gsub(&s, &p, &arg(2), max)?;
            vec![bytes(out), Value::Num(n as f64)]
        }
        StrFn::Format => {
            let fmt = String::from_utf8_lossy(&s).into_owned();
            let values = args[1..].iter().map(to_core).collect::<Result<Vec<_>>>()?;
            vec![Value::str(&pob_core::lua_format::lua_format(&fmt, &values).map_err(|e| anyhow!("{e}"))?)]
        }
    })
}

fn gsub(s: &[u8], p: &[u8], repl: &Value, max: Option<usize>) -> Result<(Vec<u8>, usize)> {
    let result = match repl {
        Value::Str(r) => {
            let r = String::from_utf8_lossy(r).into_owned();
            pat::try_gsub(s, p, Repl::Str(&r), max)
        }
        Value::Num(n) => {
            let r = pob_core::lua_fmt::num_to_string(*n);
            pat::try_gsub(s, p, Repl::Str(&r), max)
        }
        Value::Table(t) => {
            let t = t.borrow();
            let mut lookup = |caps: &pat::Captures<'_>| match caps.get(0).map(|c| t.get(&capture_key(&c))) {
                Some(Value::Str(v)) => Some(String::from_utf8_lossy(&v).into_owned()),
                Some(Value::Num(n)) => Some(pob_core::lua_fmt::num_to_string(n)),
                _ => None,
            };
            pat::try_gsub(s, p, Repl::Func(&mut lookup), max)
        }
        other => bail!("bad argument #3 to 'gsub' (string/table expected, got {})", other.type_name()),
    };
    result.map_err(|e| anyhow!("{e}"))
}

fn capture(c: &Capture<'_>) -> Value {
    match c {
        Capture::Str(b) => Value::Str((*b).into()),
        Capture::Position(p) => Value::Num(*p as f64),
    }
}

fn capture_key(c: &Capture<'_>) -> Key {
    match c {
        Capture::Str(b) => Key::Str((*b).into()),
        Capture::Position(p) => Key::num(*p as f64),
    }
}

/// `string.sub`'s index rules: negative counts from the end, then clamped.
fn sub_range(len: usize, i: i64, j: i64) -> (usize, usize) {
    let len = len as i64;
    let i = if i < 0 { (len + i + 1).max(1) } else { i.max(1) };
    let j = if j < 0 { len + j + 1 } else { j.min(len) };
    if i > j { (0, 0) } else { ((i - 1) as usize, j as usize) }
}

fn string_arg(f: StrFn, v: &Value, n: usize) -> Result<Vec<u8>> {
    match v {
        Value::Str(s) => Ok(s.to_vec()),
        Value::Num(x) => Ok(pob_core::lua_fmt::num_to_string(*x).into_bytes()),
        other => bail!("bad argument #{n} to '{}' (string expected, got {})", f.name(), arg_type(other)),
    }
}

fn int_arg(f: StrFn, v: &Value, n: usize, default: Option<i64>) -> Result<i64> {
    match (v, default) {
        (Value::Num(x), _) => Ok(x.floor() as i64),
        (Value::Str(s), _) if crate::lua_util::tonumber(&String::from_utf8_lossy(s)).is_some() => {
            Ok(crate::lua_util::tonumber(&String::from_utf8_lossy(s)).unwrap().floor() as i64)
        }
        (Value::Nil, Some(d)) => Ok(d),
        (other, _) => bail!("bad argument #{n} to '{}' (number expected, got {})", f.name(), arg_type(other)),
    }
}

fn arg_type(v: &Value) -> &'static str {
    if matches!(v, Value::Nil) { "no value" } else { v.type_name() }
}

fn to_core(v: &Value) -> Result<pob_core::Value> {
    Ok(match v {
        Value::Nil => pob_core::Value::Nil,
        Value::Bool(b) => pob_core::Value::Bool(*b),
        Value::Num(n) => pob_core::Value::Num(*n),
        Value::Str(s) => pob_core::Value::Str(String::from_utf8_lossy(s).into_owned()),
        other => bail!("bad argument to 'format' ({} not supported)", other.type_name()),
    })
}
