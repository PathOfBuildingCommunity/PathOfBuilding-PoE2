//! `string.format` with LuaJIT semantics, for numeric and string arguments.

use crate::Value;
use crate::lua_fmt::num_to_string;

#[derive(Default)]
struct Spec {
    left: bool,
    plus: bool,
    space: bool,
    alt: bool,
    zero: bool,
    width: usize,
    precision: Option<usize>,
}

/// Formats `args` with a Lua format string. Errors mirror the conditions where Lua
/// raises (bad conversion, missing or non-numeric argument).
pub fn lua_format(fmt: &str, args: &[Value]) -> Result<String, String> {
    let bytes = fmt.as_bytes();
    let mut out = String::new();
    let mut arg = 0;
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if c != b'%' {
            let start = i;
            while i < bytes.len() && bytes[i] != b'%' {
                i += 1;
            }
            out.push_str(&fmt[start..i]);
            continue;
        }
        i += 1;
        if bytes.get(i) == Some(&b'%') {
            out.push('%');
            i += 1;
            continue;
        }
        let mut spec = Spec::default();
        while let Some(&f) = bytes.get(i) {
            match f {
                b'-' => spec.left = true,
                b'+' => spec.plus = true,
                b' ' => spec.space = true,
                b'#' => spec.alt = true,
                b'0' => spec.zero = true,
                _ => break,
            }
            i += 1;
        }
        while let Some(d) = bytes.get(i).filter(|b| b.is_ascii_digit()) {
            spec.width = spec.width * 10 + (d - b'0') as usize;
            i += 1;
        }
        if bytes.get(i) == Some(&b'.') {
            i += 1;
            let mut p = 0;
            while let Some(d) = bytes.get(i).filter(|b| b.is_ascii_digit()) {
                p = p * 10 + (d - b'0') as usize;
                i += 1;
            }
            spec.precision = Some(p);
        }
        let Some(&conv) = bytes.get(i) else {
            return Err("invalid conversion to format".into());
        };
        i += 1;
        let value = args.get(arg).ok_or_else(|| format!("bad argument #{} to 'format' (no value)", arg + 2))?;
        arg += 1;
        let body = match conv {
            b'd' | b'i' => format_int(number(value, arg)?, &spec),
            b'u' => format_int(number(value, arg)?.trunc().abs(), &spec),
            b'c' => (number(value, arg)? as u8 as char).to_string(),
            b'x' | b'X' | b'o' => format_radix(number(value, arg)?, conv, &spec),
            b'e' | b'E' | b'f' | b'F' | b'g' | b'G' => format_float(number(value, arg)?, conv, &spec),
            b's' => {
                let s = to_lua_string(value);
                match spec.precision {
                    Some(p) => s.chars().take(p).collect(),
                    None => s,
                }
            }
            b'q' => quote(&to_lua_string(value)),
            other => return Err(format!("invalid option '%{}' to 'format'", other as char)),
        };
        let is_int = matches!(conv, b'd' | b'i' | b'u' | b'x' | b'X' | b'o');
        let is_float = matches!(conv, b'e' | b'E' | b'f' | b'F' | b'g' | b'G');
        let finite = !body.contains(|c: char| c == 'n' || c == 'N' || c == 'i' || c == 'I');
        let zero_allowed = spec.zero && ((is_int && spec.precision.is_none()) || (is_float && finite));
        out.push_str(&pad(body, &spec, zero_allowed));
    }
    Ok(out)
}

fn number(v: &Value, arg: usize) -> Result<f64, String> {
    match v {
        Value::Num(n) => Ok(*n),
        Value::Str(s) => s.trim().parse().map_err(|_| format!("bad argument #{} to 'format' (number expected, got string)", arg + 1)),
        _ => Err(format!("bad argument #{} to 'format' (number expected)", arg + 1)),
    }
}

fn to_lua_string(v: &Value) -> String {
    match v {
        Value::Num(n) => num_to_string(*n),
        Value::Str(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Nil => "nil".into(),
        _ => "table".into(),
    }
}

fn sign_prefix(negative: bool, spec: &Spec) -> &'static str {
    if negative {
        "-"
    } else if spec.plus {
        "+"
    } else if spec.space {
        " "
    } else {
        ""
    }
}

/// `%d`: LuaJIT converts the number to a 64-bit integer by truncation.
fn format_int(n: f64, spec: &Spec) -> String {
    let i = n as i64;
    let mut digits = i.unsigned_abs().to_string();
    if let Some(p) = spec.precision {
        if p == 0 && i == 0 {
            digits.clear();
        }
        while digits.len() < p {
            digits.insert(0, '0');
        }
    }
    format!("{}{digits}", sign_prefix(i < 0, spec))
}

fn format_radix(n: f64, conv: u8, spec: &Spec) -> String {
    let i = n as i64 as u64;
    let mut digits = match conv {
        b'x' => format!("{i:x}"),
        b'X' => format!("{i:X}"),
        _ => format!("{i:o}"),
    };
    if let Some(p) = spec.precision {
        if p == 0 && i == 0 {
            digits.clear();
        }
        while digits.len() < p {
            digits.insert(0, '0');
        }
    }
    if spec.alt {
        match conv {
            b'o' if !digits.starts_with('0') => digits.insert(0, '0'),
            b'x' if i != 0 => digits.insert_str(0, "0x"),
            b'X' if i != 0 => digits.insert_str(0, "0X"),
            _ => {}
        }
    }
    digits
}

fn format_float(v: f64, conv: u8, spec: &Spec) -> String {
    let upper = conv.is_ascii_uppercase();
    if !v.is_finite() {
        let s = if v.is_nan() { "nan" } else { "inf" };
        let s = if upper { s.to_uppercase() } else { s.to_string() };
        return format!("{}{s}", sign_prefix(v.is_sign_negative() && !v.is_nan(), spec));
    }
    let p = spec.precision.unwrap_or(6);
    let neg = v.is_sign_negative();
    let a = v.abs();
    let body = match conv.to_ascii_lowercase() {
        b'f' => {
            let s = format!("{a:.p$}");
            if spec.alt && p == 0 { s + "." } else { s }
        }
        b'e' => exp_form(a, p, spec.alt),
        _ => general_form(a, p.max(1), spec.alt),
    };
    let body = if upper { body.to_uppercase() } else { body };
    format!("{}{body}", sign_prefix(neg, spec))
}

fn exp_form(a: f64, p: usize, alt: bool) -> String {
    let s = format!("{a:.p$e}");
    let (mantissa, exp) = s.split_once('e').expect("exponent");
    let exp: i32 = exp.parse().expect("exponent digits");
    let mantissa = if alt && p == 0 { format!("{mantissa}.") } else { mantissa.to_string() };
    format!("{mantissa}e{}{:02}", if exp < 0 { '-' } else { '+' }, exp.abs())
}

fn general_form(a: f64, p: usize, alt: bool) -> String {
    let exp = if a == 0.0 {
        0
    } else {
        let s = format!("{a:.*e}", p - 1);
        s.split_once('e').expect("exponent").1.parse::<i32>().expect("exponent digits")
    };
    let s = if exp < -4 || exp >= p as i32 {
        exp_form(a, p - 1, alt)
    } else {
        let decimals = (p as i32 - 1 - exp) as usize;
        format!("{a:.decimals$}")
    };
    if alt {
        if s.contains('.') {
            return s;
        }
        return match s.find('e') {
            Some(i) => format!("{}.{}", &s[..i], &s[i..]),
            None => s + ".",
        };
    }
    let (mantissa, suffix) = match s.find('e') {
        Some(i) => (&s[..i], &s[i..]),
        None => (s.as_str(), ""),
    };
    let mantissa = if mantissa.contains('.') { mantissa.trim_end_matches('0').trim_end_matches('.') } else { mantissa };
    format!("{mantissa}{suffix}")
}

fn pad(body: String, spec: &Spec, zero_allowed: bool) -> String {
    let len = body.chars().count();
    if len >= spec.width {
        return body;
    }
    let fill = spec.width - len;
    if spec.left {
        return body + &" ".repeat(fill);
    }
    if zero_allowed {
        let sign_len = body.starts_with(['-', '+', ' ']) as usize;
        let prefix_len = sign_len + if body[sign_len..].starts_with("0x") || body[sign_len..].starts_with("0X") { 2 } else { 0 };
        let (head, tail) = body.split_at(prefix_len);
        return format!("{head}{}{tail}", "0".repeat(fill));
    }
    " ".repeat(fill) + &body
}

/// LuaJIT's `%q`: other control characters become decimal escapes, padded to three
/// digits only when a digit follows.
fn quote(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() + 2);
    out.push(b'"');
    for (i, &b) in bytes.iter().enumerate() {
        match b {
            b'"' | b'\\' | b'\n' => out.extend_from_slice(&[b'\\', b]),
            b if b.is_ascii_control() && bytes.get(i + 1).is_some_and(u8::is_ascii_digit) => out.extend_from_slice(format!("\\{b:03}").as_bytes()),
            b if b.is_ascii_control() => out.extend_from_slice(format!("\\{b}").as_bytes()),
            _ => out.push(b),
        }
    }
    out.push(b'"');
    String::from_utf8(out).expect("escaping only inserts ASCII")
}
