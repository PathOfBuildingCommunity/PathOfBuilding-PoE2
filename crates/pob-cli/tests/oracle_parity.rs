//! `pob-cli calc --json` against the Lua `build.calcsTab.mainOutput` for builds generated
//! through the Lua UI. Also checks that a build code, standard input and `--skill` give the
//! same results as the Lua build with that main socket group.

#[path = "../../pob-engine/tests/common/mod.rs"]
mod common;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use pob_oracle::Oracle;
use serde_json::{Map, Value as Json};

const BIN: &str = env!("CARGO_BIN_EXE_pob-cli");

#[test]
fn calc_json_matches_lua_main_output() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("booting the Lua oracle");
    common::prepare(&oracle);
    let mut failures = Vec::new();
    for case in common::cases(&oracle) {
        let xml = common::lua_build_xml(&oracle, &case);
        let lua = oracle.main_output().expect("Lua main output");
        let path = write_temp(&case.name, &xml);
        let rust = cli_json(&["calc", path.to_str().unwrap(), "--json"], None);
        let diffs = compare(&lua, &rust);
        if !diffs.is_empty() {
            failures.push(format!("{}: {} differences (lua vs rust)\n  {}", case.name, diffs.len(), diffs.join("\n  ")));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

#[test]
fn code_stdin_and_skill_selection() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("booting the Lua oracle");
    common::prepare(&oracle);
    let case = common::cases(&oracle).into_iter().find(|c| c.name == "spell caster").expect("spell caster case");
    let xml = common::lua_build_xml(&oracle, &case);
    let path = write_temp("skill selection", &xml);
    let path = path.to_str().unwrap();

    let from_xml = cli_json(&["calc", path, "--json"], None);
    let code = cli_text(&["to-code", path], None);
    assert_eq!(cli_json(&["calc", code.trim(), "--json"], None), from_xml, "build code input");
    assert_eq!(cli_json(&["calc", "--json"], Some(&xml)), from_xml, "XML on standard input");
    let round_trip = cli_text(&["to-xml", code.trim()], None);
    assert_eq!(cli_json(&["calc", "-", "--json"], Some(&round_trip)), from_xml, "to-xml output");

    oracle.exec("build.mainSocketGroup = 2; build.buildFlag = true; runCallback('OnFrame')").expect("select group 2");
    let lua = oracle.main_output().expect("Lua main output");
    for selector in ["2", "Spark"] {
        let rust = cli_json(&["calc", path, "--json", "--skill", selector], None);
        let diffs = compare(&lua, &rust);
        assert!(diffs.is_empty(), "--skill {selector}: {}", diffs.join("\n  "));
    }

    let table = cli_text(&["calc", path, "--stat", "Life,Mana"], None);
    let rows: Vec<&str> = table.lines().map(|l| l.split_whitespace().next().unwrap_or_default()).collect();
    assert_eq!(rows, ["Life", "Mana"]);
}

/// A socket group with no active skill leaves the main skill unset instead of failing.
#[test]
fn group_without_active_skill_matches_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("booting the Lua oracle");
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/support_only_group.xml");
    let xml = std::fs::read_to_string(&path).expect("reading fixture");
    oracle.load_build_xml(&xml).expect("loading fixture in Lua");
    let lua = oracle.main_output().expect("Lua main output");
    let rust = cli_json(&["calc", path.to_str().unwrap(), "--json"], None);
    let diffs = compare(&lua, &rust);
    assert!(diffs.is_empty(), "{}", diffs.join("\n  "));
}

/// `pob-cli calc` on a PoE API character JSON against `loadBuildFromJSON`: equipment,
/// skills, a Split Personality tree jewel and passives through it, level and quest rewards.
#[test]
fn character_json_matches_lua_load_build_from_json() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("booting the Lua oracle");
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/character.json");
    let mut character: Json = serde_json::from_str(&std::fs::read_to_string(&path).expect("reading fixture")).expect("fixture JSON");
    // The socket, the path to it from the Witch start, and a Templar node only Split
    // Personality connects.
    oracle.new_build().expect("new build");
    let hashes = oracle
        .eval_json(
            "build.spec:SelectClass(build.spec.tree.classNameMap.Witch) build.spec:BuildAllDependsAndPaths() \
             local h = { 60735, 13855 } for _, n in ipairs(build.spec.nodes[60735].path) do table.insert(h, n.id) end return h",
        )
        .expect("socket path");
    character["passives"]["hashes"] = hashes;
    let json = character.to_string();
    oracle.lua().globals().set("__character_json", json.as_str()).expect("JSON global");
    oracle.exec("loadBuildFromJSON(__character_json); runCallback('OnFrame')").expect("loadBuildFromJSON");
    let lua = oracle.main_output().expect("Lua main output");
    let lua_counts = oracle.eval_json("return { items = #build.itemsTab.itemOrderList, groups = #build.skillsTab.socketGroupList, level = build.characterLevel }").expect("Lua counts");

    let rust = cli_json(&["calc", "--json"], Some(&json));
    let diffs = compare(&lua, &rust);
    assert!(diffs.is_empty(), "{} differences (lua vs rust)\n  {}", diffs.len(), diffs.join("\n  "));
    let xml = cli_text(&["to-xml", "-"], Some(&json));
    let doc = pob_build::BuildDocument::load(&xml).expect("imported build XML");
    assert_eq!(doc.items.items.len() as f64, lua_counts["items"].as_f64().unwrap(), "imported items");
    assert_eq!(doc.build.character_level, lua_counts["level"].as_f64().unwrap());
    assert!(doc.skills.active().socket_groups.len() >= 2, "both skills imported");
}

fn compare(lua: &Map<String, Json>, rust: &Map<String, Json>) -> Vec<String> {
    let mut diffs = Vec::new();
    for (key, lua_value) in lua {
        match rust.get(key) {
            None => diffs.push(format!("{key}: {lua_value} vs <missing>")),
            Some(rust_value) if !same(lua_value, rust_value) => diffs.push(format!("{key}: {lua_value} vs {rust_value}")),
            Some(_) => {}
        }
    }
    for (key, rust_value) in rust {
        if !lua.contains_key(key) {
            diffs.push(format!("{key}: <missing> vs {rust_value}"));
        }
    }
    diffs
}

fn same(a: &Json, b: &Json) -> bool {
    match (a.as_f64(), b.as_f64()) {
        (Some(x), Some(y)) => x == y || (x - y).abs() <= 1e-9 * x.abs().max(y.abs()),
        _ => a == b,
    }
}

fn cli_json(args: &[&str], stdin: Option<&str>) -> Map<String, Json> {
    let text = cli_text(args, stdin);
    match serde_json::from_str(&text) {
        Ok(Json::Object(map)) => map,
        _ => panic!("pob-cli {args:?} did not print a JSON object:\n{text}"),
    }
}

fn cli_text(args: &[&str], stdin: Option<&str>) -> String {
    let mut child = Command::new(BIN)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("starting pob-cli");
    let mut pipe = child.stdin.take().expect("stdin");
    pipe.write_all(stdin.unwrap_or_default().as_bytes()).expect("writing stdin");
    drop(pipe);
    let out = child.wait_with_output().expect("running pob-cli");
    assert!(out.status.success(), "pob-cli {args:?} failed: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).expect("UTF-8 output")
}

fn write_temp(name: &str, xml: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("pob-cli");
    std::fs::create_dir_all(&dir).expect("temp dir");
    let path = dir.join(format!("{}.xml", name.replace(' ', "_")));
    std::fs::write(&path, xml).expect("writing build");
    path
}
