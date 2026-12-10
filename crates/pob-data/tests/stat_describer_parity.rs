//! `describe_stats` must produce the same lines as Lua's `data.describeStats`.

use std::collections::BTreeMap;

use pob_core::Value;
use pob_data::stat_describer::{StatRange, describe_stats};
use pob_oracle::Oracle;

const SCOPES: &[&str] = &[
    "stat_descriptions",
    "gem_stat_descriptions",
    "active_skill_gem_stat_descriptions",
    "skill_stat_descriptions",
    "passive_skill_stat_descriptions",
    "meta_gem_stat_descriptions",
];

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
}

fn stat_ids(scope: &str) -> Vec<String> {
    let path = pob_data::GameData::default_dir().join(format!("stat_descriptions/{scope}.json"));
    let t: pob_core::Table = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    t.map.into_iter().filter(|(_, v)| matches!(v, Value::Num(_))).map(|(k, _)| k).collect()
}

#[test]
fn describe_matches_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).unwrap();
    let describe: pob_oracle::mlua::Function = oracle
        .lua()
        .load(
            r#"return function(json, scope, quality)
                local stats = {}
                for k, v in pairs(require("dkjson").decode(json)) do
                    stats[k] = v[1] == v[2] and v[1] or { min = v[1], max = v[2] }
                end
                local ok, out = pcall(data.describeStats, stats, scope, quality)
                return ok and table.concat(out, "\n") or nil
            end"#,
        )
        .eval()
        .unwrap();
    let mut r = Rng(0x1234_5678_9ABC_DEF1);
    let mut failures = Vec::new();
    let mut checked = 0;
    for scope in SCOPES {
        let ids = stat_ids(scope);
        for _ in 0..600 {
            let mut stats = BTreeMap::new();
            for _ in 0..r.below(3) + 1 {
                let id = ids[r.below(ids.len())].clone();
                let base = r.below(400) as f64 - 100.0;
                let range = if r.below(4) == 0 { StatRange { min: base, max: base + r.below(50) as f64 } } else { StatRange::fixed(base) };
                stats.insert(id, range);
            }
            let quality = r.below(3) == 0;
            let json = serde_json::to_string(&stats.iter().map(|(k, v)| (k.clone(), [v.min, v.max])).collect::<BTreeMap<_, _>>()).unwrap();
            let want: Option<String> = describe.call((json, *scope, quality)).unwrap();
            let Some(want) = want else { continue };
            checked += 1;
            let got = describe_stats(&stats, scope, quality).map(|(lines, _)| lines.join("\n")).unwrap_or_else(|e| format!("ERR {e}"));
            if want != got {
                failures.push(format!("{scope} {stats:?}\n  lua:  {want:?}\n  rust: {got:?}"));
            }
        }
    }
    assert!(checked > 3000, "only {checked} cases checked");
    assert!(failures.is_empty(), "{} of {checked} differ:\n{}", failures.len(), failures[..failures.len().min(8)].join("\n"));
}
