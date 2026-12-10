//! The Rust loader must reproduce Modules/Data.lua's processed tables.

use std::collections::BTreeMap;

use pob_core::Value;
use pob_core::modifier::format_source_mod;
use pob_data::GameData;
use pob_oracle::Oracle;

fn lua_json(oracle: &Oracle, code: &str) -> serde_json::Value {
    oracle.eval_json(code).unwrap()
}

#[test]
fn loader_matches_lua() {
    let data = GameData::load_default().unwrap();
    let oracle = Oracle::boot(&Oracle::repo_root()).unwrap();

    // Gem lookup tables.
    // Base names shared by several gems resolve by Lua hash order, which varies per run.
    let mut lua: BTreeMap<String, String> = serde_json::from_value(lua_json(&oracle, "return data.gemForBaseName")).unwrap();
    let mut rust: BTreeMap<String, String> = data.gem_for_base_name.clone().into_iter().collect();
    let mut owners: BTreeMap<String, usize> = BTreeMap::new();
    for gem in data.gems.values() {
        let effect = &data.skills[&gem.granted_effect_id];
        let suffix = if effect.support && gem.granted_effect_id != "SupportBarrage" { " Support" } else { "" };
        *owners.entry(format!("{}{suffix}", gem.name).to_lowercase()).or_default() += 1;
    }
    lua.retain(|k, _| owners.get(k).copied().unwrap_or(1) == 1);
    rust.retain(|k, _| owners.get(k).copied().unwrap_or(1) == 1);
    assert_maps_eq(&lua, &rust, "gemForBaseName");

    let lua: BTreeMap<String, Vec<String>> = serde_json::from_value(lua_json(
        &oracle,
        r#"local out = {}
        for id, gem in pairs(data.gems) do
            local list = {}
            for i, e in ipairs(gem.grantedEffectList) do list[i] = e.id end
            out[id] = list
        end
        return out"#,
    ))
    .unwrap();
    for (id, list) in &lua {
        assert_eq!(list, &data.gems[id].granted_effect_list, "grantedEffectList of {id}");
    }

    // Item base lists: labels, order and type list.
    let lua: BTreeMap<String, Vec<String>> = serde_json::from_value(lua_json(
        &oracle,
        r#"local out = {}
        for t, list in pairs(data.itemBaseLists) do
            local labels = {}
            for i, e in ipairs(list) do labels[i] = e.label .. "|" .. e.base.id end
            out[t] = labels
        end
        return out"#,
    ))
    .unwrap();
    let rust: BTreeMap<String, Vec<String>> = data
        .item_base_lists
        .iter()
        .map(|(t, l)| (t.clone(), l.iter().map(|e| format!("{}|{}", e.label, e.id)).collect()))
        .collect();
    assert_maps_eq(&lua, &rust, "itemBaseLists");
    let lua: Vec<String> = serde_json::from_value(lua_json(&oracle, "return data.itemBaseTypeList")).unwrap();
    assert_eq!(lua, data.item_base_type_list, "itemBaseTypeList");

    // Processed skill mods (sources, notMinionStat tags) via formatSourceMod.
    let lua: BTreeMap<String, String> = serde_json::from_value(lua_json(
        &oracle,
        r#"local out = {}
        for id, skill in pairs(data.skills) do
            local lines = {}
            for si, set in ipairs(skill.statSets) do
                for _, mod in ipairs(set.baseMods or {}) do
                    lines[#lines + 1] = si .. ":base:" .. modLib.formatSourceMod(mod)
                end
                for stat, map in pairs(set.statMap) do
                    if type(stat) == "string" and stat ~= "_grantedEffect" and rawget(set.statMap, stat) then
                        for _, m in ipairs(map) do
                            if m.name then
                                lines[#lines + 1] = si .. ":" .. stat .. ":" .. modLib.formatSourceMod(m)
                            else
                                for _, g in ipairs(m) do
                                    lines[#lines + 1] = si .. ":" .. stat .. ":" .. modLib.formatSourceMod(g)
                                end
                            end
                        end
                    end
                end
            end
            table.sort(lines)
            out[id] = table.concat(lines, "\n")
        end
        return out"#,
    ))
    .unwrap();
    let lua: BTreeMap<String, Vec<String>> = lua
        .into_iter()
        .map(|(k, v): (String, String)| (k, if v.is_empty() { Vec::new() } else { v.split('\n').map(str::to_string).collect() }))
        .collect();
    let mut mismatches = Vec::new();
    for (id, want) in &lua {
        let skill = &data.skills[id];
        let mut got = Vec::new();
        for (si, set) in skill.stat_sets.iter().enumerate() {
            for m in &set.base_mods {
                got.push(format!("{}:base:{}", si + 1, format_source_mod(m)));
            }
            for (stat, map) in &set.stat_map {
                for item in &map.seq {
                    match item {
                        Value::Mod(m) => got.push(format!("{}:{stat}:{}", si + 1, format_source_mod(m))),
                        Value::Table(g) => {
                            for v in &g.seq {
                                if let Value::Mod(m) = v {
                                    got.push(format!("{}:{stat}:{}", si + 1, format_source_mod(m)));
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        got.sort();
        // Lua's statMap also holds global entries cached lazily by its metatable during
        // boot; only compare the skill's own entries.
        let local: std::collections::BTreeSet<String> = skill
            .stat_sets
            .iter()
            .enumerate()
            .flat_map(|(si, set)| set.stat_map.keys().map(move |k| format!("{}:{k}:", si + 1)))
            .collect();
        let want: Vec<String> = want
            .iter()
            .filter(|l| l.contains(":base:") || local.iter().any(|p| l.starts_with(p.as_str())))
            .cloned()
            .collect();
        if got != want {
            mismatches.push(format!("{id}:\n  lua:  {want:?}\n  rust: {got:?}"));
        }
    }
    assert!(mismatches.is_empty(), "{} skills differ:\n{}", mismatches.len(), mismatches[..mismatches.len().min(3)].join("\n"));
    assert_eq!(lua.len(), data.skills.len(), "skill count");
}

fn assert_maps_eq<V: PartialEq + std::fmt::Debug>(lua: &BTreeMap<String, V>, rust: &BTreeMap<String, V>, what: &str) {
    let mut diffs = Vec::new();
    for k in lua.keys().chain(rust.keys().filter(|k| !lua.contains_key(*k))) {
        if lua.get(k) != rust.get(k) {
            diffs.push(format!("{k}: lua={:?} rust={:?}", lua.get(k), rust.get(k)));
        }
    }
    assert!(diffs.is_empty(), "{what}: {} differ:\n{}", diffs.len(), diffs[..diffs.len().min(8)].join("\n"));
}
