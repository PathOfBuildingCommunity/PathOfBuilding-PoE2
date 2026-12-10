//! Checks the `pairs` order of the LuaJIT table model against PoB's LuaJIT.

use pob_export::lj_table::LjTable;
use pob_oracle::mlua::Lua;

/// Deterministic xorshift so failures reproduce.
fn rng(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

#[test]
fn pairs_order_matches_luajit() {
    let lua = unsafe { Lua::unsafe_new() };
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    for case in 0..400 {
        let count = (rng(&mut seed) % 60) as usize;
        let mut ops: Vec<(f64, bool)> = Vec::new();
        for _ in 0..count {
            let r = rng(&mut seed);
            let key = match r % 5 {
                0 => (r >> 8) as u32 as f64,
                1 => ((r >> 8) % 40) as f64,
                2 => -(((r >> 8) % 10) as f64),
                3 => ((r >> 8) % 1000) as f64 + 0.5,
                _ => ((r >> 8) % 16) as f64 + 1.0,
            };
            ops.push((key, (r >> 40).is_multiple_of(9)));
        }
        let mut model: LjTable<usize> = LjTable::new();
        let mut code = String::from("local t = {}\n");
        for (i, (k, erase)) in ops.iter().enumerate() {
            if *erase {
                model.set(*k, None);
                code.push_str(&format!("t[{k:?}] = nil\n"));
            } else {
                model.set(*k, Some(i));
                code.push_str(&format!("t[{k:?}] = {i}\n"));
            }
        }
        code.push_str("local out = {} for k in pairs(t) do out[#out + 1] = k end return out, #t");
        let (expected, len): (Vec<f64>, usize) = lua.load(&code).eval().unwrap();
        let actual: Vec<f64> = model.iter().map(|(k, _)| k).collect();
        assert_eq!(actual, expected, "case {case}:\n{code}");
        assert_eq!(model.len(), len, "length, case {case}:\n{code}");
    }
}

#[test]
fn push_matches_table_insert() {
    let lua = unsafe { Lua::unsafe_new() };
    let mut model: LjTable<usize> = LjTable::new();
    let mut code = String::from("local t = {}\n");
    for i in 0..300 {
        model.push(i);
        code.push_str(&format!("table.insert(t, {i})\n"));
        if i % 7 == 0 {
            let k = 1_000_000 + i;
            model.set(k as f64, Some(i));
            code.push_str(&format!("t[{k}] = {i}\n"));
        }
    }
    code.push_str("local out = {} for k in pairs(t) do out[#out + 1] = k end return out");
    let expected: Vec<f64> = lua.load(&code).eval().unwrap();
    let actual: Vec<f64> = model.iter().map(|(k, _)| k).collect();
    assert_eq!(actual, expected);
}
