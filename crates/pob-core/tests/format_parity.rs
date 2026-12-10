//! Every mod in the dumped skill data must format identically to `modLib.formatMod`.

use pob_core::Value;
use pob_core::modifier::{Mod, format_mod};
use pob_oracle::Oracle;

fn collect_mods(v: &Value, out: &mut Vec<Mod>) {
    match v {
        Value::Mod(m) => {
            out.push((**m).clone());
            collect_mods(&m.value, out);
        }
        Value::Table(t) => {
            t.seq.iter().for_each(|x| collect_mods(x, out));
            t.map.values().for_each(|x| collect_mods(x, out));
        }
        _ => {}
    }
}

#[test]
fn skill_mods_format_like_lua() {
    let root = Oracle::repo_root();
    let mut files = vec![root.join("data/skill_stat_map.json"), root.join("data/minions.json")];
    for e in std::fs::read_dir(root.join("data/skills")).unwrap() {
        files.push(e.unwrap().path());
    }
    let mut mods = Vec::new();
    for f in &files {
        let v: Value = serde_json::from_slice(&std::fs::read(f).unwrap()).unwrap();
        collect_mods(&v, &mut mods);
    }
    assert!(mods.len() > 1000, "only {} mods found", mods.len());

    let oracle = Oracle::boot(&root).unwrap();
    let lua = oracle.lua();
    // jsonToLua cannot express mixed tables, so rebuild each mod through a tiny converter.
    lua.load(
        r#"
        local dkjson = require("dkjson")
        function __toLua(v)
            if type(v) ~= "table" then return v end
            local t = {}
            for k, x in pairs(v) do
                if k == "[]" then
                    for i, y in ipairs(x) do t[i] = __toLua(y) end
                else
                    t[tonumber(k) or k] = __toLua(x)
                end
            end
            return t
        end
        function __formatJson(json)
            local ok, res = pcall(modLib.formatMod, __toLua(dkjson.decode(json)))
            return ok and res or nil
        end
        "#,
    )
    .exec()
    .unwrap();
    let format: pob_oracle::mlua::Function = lua.globals().get("__formatJson").unwrap();

    let mut mismatches = Vec::new();
    for m in &mods {
        let json = serde_json::to_string(m).unwrap();
        let want: Option<String> = format.call(json).unwrap();
        let Some(want) = want else { continue };
        let got = format_mod(m);
        if want != got {
            mismatches.push(format!("lua:  {want}\nrust: {got}"));
        }
    }
    assert!(mismatches.is_empty(), "{} of {} differ:\n{}", mismatches.len(), mods.len(), mismatches[..mismatches.len().min(10)].join("\n"));
}
