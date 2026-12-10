//! Differential test: every operation is run through PoB's LuaJIT and this crate,
//! and results (including errors) must be identical.

use pob_lua_pattern::{Capture, Repl, try_find, try_gsub, try_match};
use pob_oracle::mlua::{self, Lua, Value};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.below(items.len())]
    }
}

const ATOMS: &[&str] = &[
    "a", "b", "c", " ", "1", "-", ".", "%d", "%a", "%s", "%w", "%l", "%u", "%p", "%x", "%g", "%D", "%A", "%S", "%%",
    "[ab]", "[^a]", "[a-c]", "[%d%-]", "[]]", "[^]a]", "%b()", "%f[%a]", "%f[%A]", "%1", "%2", "%z", "%.",
];
const QUANT: &[&str] = &["", "", "", "*", "+", "-", "?"];
const SUBJECT_CHARS: &[&str] = &["a", "b", "c", " ", "1", "2", "(", ")", "-", "A", ".", "%", "]", "ä"];

fn random_pattern(rng: &mut Rng) -> String {
    let mut p = String::new();
    if rng.below(4) == 0 {
        p.push('^');
    }
    let mut open = 0;
    for _ in 0..rng.below(6) + 1 {
        match rng.below(10) {
            0 => {
                p.push('(');
                open += 1;
            }
            1 if open > 0 => {
                p.push(')');
                open -= 1;
            }
            2 => p.push_str("()"),
            _ => {
                p.push_str(rng.pick(ATOMS));
                p.push_str(rng.pick(QUANT));
            }
        }
    }
    // Leave captures unbalanced occasionally to exercise error paths.
    if rng.below(5) != 0 {
        for _ in 0..open {
            p.push(')');
        }
    }
    if rng.below(5) == 0 {
        p.push('$');
    }
    p
}

fn random_subject(rng: &mut Rng) -> String {
    (0..rng.below(10)).map(|_| rng.pick(SUBJECT_CHARS)).collect()
}

fn lua_results(lua: &Lua, code: &str, s: &str, p: &str, extra: i64) -> String {
    let f: mlua::Function = lua.load(code).eval().unwrap();
    match f.call::<mlua::MultiValue>((lua.create_string(s).unwrap(), lua.create_string(p).unwrap(), extra)) {
        Ok(vals) => vals.iter().map(fmt_lua).collect::<Vec<_>>().join("|"),
        Err(_) => "ERR".into(),
    }
}

fn fmt_lua(v: &Value) -> String {
    match v {
        Value::Nil => "nil".into(),
        Value::Integer(i) => i.to_string(),
        Value::Number(n) => format!("{}", *n as i64),
        Value::String(s) => format!("s:{}", String::from_utf8_lossy(&s.as_bytes())),
        Value::Boolean(b) => b.to_string(),
        other => format!("{other:?}"),
    }
}

fn fmt_cap(c: &Capture) -> String {
    match c {
        Capture::Str(b) => format!("s:{}", String::from_utf8_lossy(b)),
        Capture::Position(p) => p.to_string(),
    }
}

const LUA_FIND: &str = "return function(s, p, i) return string.find(s, p, i) end";
const LUA_MATCH: &str = "return function(s, p, i) return string.match(s, p, i) end";
const LUA_GMATCH: &str = r#"return function(s, p)
    local out, n = {}, 0
    for a, b, c in string.gmatch(s, p) do
        n = n + 1
        if n > 50 then break end
        out[#out + 1] = tostring(type(a) == "string" and "s:" .. a or a)
        if b ~= nil then out[#out + 1] = tostring(type(b) == "string" and "s:" .. b or b) end
        if c ~= nil then out[#out + 1] = tostring(type(c) == "string" and "s:" .. c or c) end
        out[#out + 1] = ";"
    end
    return table.concat(out, "|")
end"#;
const LUA_GSUB_STR: &str = r#"return function(s, p) local r, n = string.gsub(s, p, "<%0:%1>") return r, n end"#;
const LUA_GSUB_FN: &str = r#"return function(s, p)
    local r, n = string.gsub(s, p, function(a) if a == "a" then return nil end return "[" .. tostring(a) .. "]" end)
    return r, n
end"#;

fn rust_find(s: &str, p: &str, init: i64) -> String {
    match try_find(s.as_bytes(), p.as_bytes(), init, false) {
        Err(_) => "ERR".into(),
        Ok(None) => "nil".into(),
        Ok(Some(f)) => {
            let mut parts = vec![f.start.to_string(), f.end.to_string()];
            parts.extend(f.captures.iter().map(fmt_cap));
            parts.join("|")
        }
    }
}

fn rust_match(s: &str, p: &str, init: i64) -> String {
    match try_match(s.as_bytes(), p.as_bytes(), init) {
        Err(_) => "ERR".into(),
        Ok(None) => "nil".into(),
        Ok(Some(c)) => c.iter().map(|c| fmt_cap(&c)).collect::<Vec<_>>().join("|"),
    }
}

fn rust_gmatch(s: &str, p: &str) -> String {
    let r = std::panic::catch_unwind(|| {
        let mut out = Vec::new();
        for (n, caps) in pob_lua_pattern::gmatch(s, p).enumerate() {
            if n >= 50 {
                break;
            }
            for c in caps.iter().take(3) {
                out.push(fmt_cap(&c));
            }
            out.push(";".to_string());
        }
        out.join("|")
    });
    r.unwrap_or_else(|_| "ERR".into())
}

fn rust_gsub_str(s: &str, p: &str) -> String {
    match try_gsub(s.as_bytes(), p.as_bytes(), Repl::Str("<%0:%1>"), None) {
        Err(_) => "ERR".into(),
        Ok((r, n)) => format!("s:{}|{n}", String::from_utf8_lossy(&r)),
    }
}

fn rust_gsub_fn(s: &str, p: &str) -> String {
    let mut f = |c: &pob_lua_pattern::Captures| {
        let a = c.str(0);
        if a == "a" { None } else { Some(format!("[{a}]")) }
    };
    match try_gsub(s.as_bytes(), p.as_bytes(), Repl::Func(&mut f), None) {
        Err(_) => "ERR".into(),
        Ok((r, n)) => format!("s:{}|{n}", String::from_utf8_lossy(&r)),
    }
}

#[test]
fn matches_luajit_on_random_inputs() {
    std::panic::set_hook(Box::new(|_| {}));
    let lua = unsafe { Lua::unsafe_new() };
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut failures = Vec::new();
    for _ in 0..20_000 {
        let s = random_subject(&mut rng);
        let p = random_pattern(&mut rng);
        let init = [1i64, 1, 1, 2, -2, 0, 20][rng.below(7)];
        let checks = [
            ("find", lua_results(&lua, LUA_FIND, &s, &p, init), rust_find(&s, &p, init)),
            ("match", lua_results(&lua, LUA_MATCH, &s, &p, init), rust_match(&s, &p, init)),
            ("gmatch", lua_results(&lua, LUA_GMATCH, &s, &p, 0).strip_prefix("s:").map(str::to_string).unwrap_or_else(|| "ERR".into()), rust_gmatch(&s, &p)),
            ("gsub", lua_results(&lua, LUA_GSUB_STR, &s, &p, 0), rust_gsub_str(&s, &p)),
            ("gsubfn", lua_results(&lua, LUA_GSUB_FN, &s, &p, 0), rust_gsub_fn(&s, &p)),
        ];
        for (op, want, got) in checks {
            if want != got {
                failures.push(format!("{op}({s:?}, {p:?}, {init}): lua={want} rust={got}"));
            }
        }
    }
    let _ = std::panic::take_hook();
    assert!(failures.is_empty(), "{} mismatches, first 20:\n{}", failures.len(), failures[..failures.len().min(20)].join("\n"));
}

#[test]
fn plain_find_and_escape() {
    let f = pob_lua_pattern::find("a.b.c", ".", 1, true).unwrap();
    assert_eq!((f.start, f.end), (2, 2));
    let esc = pob_lua_pattern::escape("+1% (x)");
    assert!(pob_lua_pattern::matches("gain +1% (x) now", &esc).is_some());
}
