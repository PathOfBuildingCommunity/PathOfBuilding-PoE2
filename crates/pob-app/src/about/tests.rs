//! The About popup's lists against `main:OpenAboutPopup`: the help rows (with and without
//! dev lines), the changelog rows and version positions, and the section each key opens.

use pob_oracle::Oracle;
use serde_json::{Value as Json, json};

use super::text::{SectionKey, TextDoc, TextLine};

const LUA_ABOUT: &str = r#"
local open, lines = io.open, io.lines
local function redirect(name)
    if name == "help.txt" or name == "changelog.txt" then return "../" .. name end
    return name
end
io.open = function(name, ...) return open(redirect(name), ...) end
io.lines = function(name, ...) return lines(redirect(name), ...) end
local devMode = launch.devMode
launch.devMode = __dev
local function rows(list)
    local out = { }
    for i, line in ipairs(list) do out[i] = { h = line.height, a = line[1] or false, b = line[2] or false } end
    return out
end
local out = { offsets = { } }
for i, key in ipairs(__keys) do
    main.popups = { }
    main:OpenAboutPopup(key)
    local c = main.popups[1].controls
    out.offsets[i] = c.changelog.controls.scrollBar.offset
    out.help = rows(c.changelog.list)
    c.verLabel.onClick()
    out.changelog = rows(c.changelog.list)
    out.versions = c.changelog.sectionHeights
end
main.popups = { }
io.open, io.lines = open, lines
launch.devMode = devMode
return out
"#;

fn keys() -> Vec<(Json, SectionKey)> {
    let mut keys = vec![(json!(7), SectionKey::Index(7)), (json!(1), SectionKey::Index(1)), (json!(99), SectionKey::Index(99))];
    // The F1 keys: the open tab's lower-case view mode plus " tab"; the build list sends
    // "Build List tab", which no section matches.
    for title in ["skills tab", "items tab", "party tab", "tree tab", "loadouts", "Build List tab"] {
        keys.push((json!(title), SectionKey::Title(title.into())));
    }
    keys
}

/// The scroll offset Lua sets for a section: its row count times the text height.
fn section_offset(doc: &TextDoc, index: usize) -> f32 {
    doc.sections.get(index - 1).map_or(0.0, |s| s.line as f32 * 16.0)
}

fn rows(lines: &[TextLine]) -> Json {
    let col = |line: &TextLine, i: usize| line.cols.get(i).map_or(Json::Bool(false), |c| json!(c));
    Json::Array(lines.iter().map(|l| json!({ "h": l.height as u32, "a": col(l, 0), "b": col(l, 1) })).collect())
}

#[test]
fn help_and_changelog_match_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let root = Oracle::repo_root();
    let help_text = std::fs::read_to_string(root.join("help.txt")).expect("help.txt");
    let changelog_text = std::fs::read_to_string(root.join("changelog.txt")).expect("changelog.txt");
    let keys = keys();
    let globals = oracle.lua().globals();
    let lua_keys = oracle.lua().create_table().unwrap();
    for (i, (key, _)) in keys.iter().enumerate() {
        match key {
            Json::Number(n) => lua_keys.set(i + 1, n.as_f64().unwrap()).unwrap(),
            other => lua_keys.set(i + 1, other.as_str().unwrap()).unwrap(),
        }
    }
    globals.set("__keys", lua_keys).unwrap();

    let changelog = TextDoc::changelog(&changelog_text);
    for dev in [false, true] {
        globals.set("__dev", dev).unwrap();
        let lua = oracle.eval_json(LUA_ABOUT).expect("Lua about popup");
        let help = TextDoc::help(&help_text, dev);
        assert_eq!(rows(&help.lines), lua["help"], "help rows (dev {dev})");
        let offsets: Vec<f64> = keys.iter().map(|(_, key)| f64::from(section_offset(&help, help.section_index(key)))).collect();
        let lua_offsets: Vec<f64> = lua["offsets"].as_array().expect("offsets").iter().map(|v| v.as_f64().unwrap()).collect();
        assert_eq!(offsets, lua_offsets, "section offsets for {:?}", keys.iter().map(|(k, _)| k).collect::<Vec<_>>());
        assert_eq!(rows(&changelog.lines), lua["changelog"], "changelog rows");
        let versions: Vec<f64> = changelog.sections.iter().map(|s| s.line as f64 * 16.0).collect();
        let lua_versions: Vec<f64> = lua["versions"].as_array().expect("versions").iter().map(|v| v.as_f64().unwrap()).collect();
        assert_eq!(versions, lua_versions, "version positions");
    }
}

#[test]
fn section_lookup() {
    let help = TextDoc::help("---[Intro]\nhello\n---[Contents]\n\n---[Skills Tab]\nKey\t\tWhat it does\nDEV[F5\tRestart]\n", false);
    let titles: Vec<&str> = help.sections.iter().map(|s| s.title.as_str()).collect();
    assert_eq!(titles, ["Intro", "Contents", "Skills Tab"]);
    assert_eq!(help.section_index(&SectionKey::Title("skills tab".into())), 3);
    assert_eq!(help.section_index(&SectionKey::Title("tree tab".into())), 1);
    assert_eq!(help.section_index(&SectionKey::Index(2)), 2);
    assert_eq!(help.section_index(&SectionKey::Index(0)), 1);
    let skills = &help.lines[help.sections[2].line + 1];
    assert_eq!(skills.cols, ["^7Key\t", "^7What it does"]);
    assert!(help.lines.iter().all(|l| !l.cols.iter().any(|c| c.contains("Restart"))), "dev lines are hidden");
    let contents: Vec<&str> = help.lines[help.sections[1].line + 1..help.sections[1].line + 5].iter().map(|l| l.cols[0].as_str()).collect();
    assert_eq!(contents, ["^7 ", "^71. Intro", "^72. Contents", "^73. Skills Tab"]);
}
