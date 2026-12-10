//! `lua_format` must produce the same text as LuaJIT's `string.format`.

use pob_core::Value;
use pob_core::lua_format::lua_format;
use pob_oracle::Oracle;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn random_number(r: &mut Rng) -> f64 {
    match r.below(8) {
        0 => r.below(2000) as f64 - 1000.0,
        1 => (r.below(2_000_000) as f64 - 1_000_000.0) / 1000.0,
        2 => (r.below(1000) as f64) / 8.0,
        3 => f64::from_bits(r.next() >> 2) * if r.below(2) == 0 { 1.0 } else { -1.0 },
        4 => (r.below(100) as f64 + 0.5) / 100.0,
        5 => 10f64.powi(r.below(40) as i32 - 20) * (r.below(1000) as f64 / 7.0),
        6 => [0.0, -0.0, 0.5, 1.5, 2.5, -2.5, 0.125, 1e15, 123456789.0][r.below(9) as usize],
        _ => r.below(100) as f64,
    }
}

fn random_spec(r: &mut Rng) -> String {
    let mut s = String::from("%");
    for flag in ["-", "+", " ", "#", "0"] {
        if r.below(6) == 0 {
            s.push_str(flag);
        }
    }
    if r.below(3) == 0 {
        s.push_str(&r.below(15).to_string());
    }
    if r.below(2) == 0 {
        s.push('.');
        s.push_str(&r.below(12).to_string());
    }
    s.push(['d', 'i', 'f', 'g', 'G', 'e', 'E', 'x', 'X', 'o', 's'][r.below(11) as usize]);
    s
}

#[test]
fn format_matches_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).unwrap();
    let lua = oracle.lua();
    let format: pob_oracle::mlua::Function = lua
        .load("return function(f, v) local ok, r = pcall(string.format, f, v) return ok and r or nil end")
        .eval()
        .unwrap();
    let mut r = Rng(0xDEAD_BEEF_1234_5678);
    let mut failures = Vec::new();
    let mut checked = 0;
    for _ in 0..60_000 {
        let spec = random_spec(&mut r);
        let mut v = random_number(&mut r);
        if spec.ends_with(['x', 'X', 'o']) {
            v = v.abs().trunc().min(1e15);
        }
        if spec.ends_with(['d', 'i']) {
            v = v.trunc().clamp(-1e15, 1e15);
        }
        // LuaJIT's own %f formatter prints garbage for magnitudes this small.
        if v != 0.0 && v.abs() < 1e-100 {
            continue;
        }
        let fmt = format!("<{spec}>");
        let want: Option<String> = format.call((fmt.clone(), v)).unwrap();
        let Some(want) = want else { continue };
        checked += 1;
        let got = lua_format(&fmt, &[Value::Num(v)]).unwrap_or_else(|e| format!("ERR {e}"));
        if want != got {
            failures.push(format!("{fmt} {v:?}: lua={want:?} rust={got:?}"));
        }
    }
    assert!(checked > 35_000, "only {checked} cases checked");
    assert!(failures.is_empty(), "{} of {checked} differ:\n{}", failures.len(), failures[..failures.len().min(15)].join("\n"));
}

#[test]
fn quote_matches_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).unwrap();
    let quote: pob_oracle::mlua::Function = oracle.lua().load(r#"return function(s) return string.format("%q", s) end"#).eval().unwrap();
    let mut failures = Vec::new();
    for b in 0u8..=127 {
        for s in [format!("a{}b", b as char), format!("{}7", b as char), (b as char).to_string()] {
            let want: String = quote.call(s.clone()).unwrap();
            let got = lua_format("%q", &[Value::Str(s.clone())]).unwrap();
            if want != got {
                failures.push(format!("{s:?}: lua={want:?} rust={got:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{} differ:\n{}", failures.len(), failures[..failures.len().min(15)].join("\n"));
}
