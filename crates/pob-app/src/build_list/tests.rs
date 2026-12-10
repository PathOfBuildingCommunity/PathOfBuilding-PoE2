//! The build list's folder history against `PathControl` (`UndoHandler`), and the Save As
//! folder order against `FolderListClass:SortList`.

use pob_oracle::Oracle;
use serde_json::Value as Json;

use super::folders::{Folder, sort_folders};
use super::history::PathHistory;

/// A step on the history: visit a folder, go back or go forward.
#[derive(Clone, Copy)]
enum Step {
    Visit(&'static str),
    Back,
    Forward,
}

const STEPS: &[Step] = &[
    Step::Visit("a/"),
    Step::Visit("a/b/"),
    Step::Visit("a/b/"),
    Step::Back,
    Step::Back,
    Step::Back,
    Step::Forward,
    Step::Visit("c/"),
    Step::Forward,
    Step::Back,
    Step::Visit(""),
    Step::Back,
    Step::Forward,
    Step::Forward,
];

/// Runs the steps on a Lua `PathControl` and returns the sub path, undo and redo states after
/// each step.
fn lua_history(oracle: &Oracle) -> Json {
    let ops: Vec<String> = STEPS
        .iter()
        .map(|step| match step {
            Step::Visit(path) => format!("p:SetSubPath('{path}')"),
            Step::Back => "p:Undo()".into(),
            Step::Forward => "p:Redo()".into(),
        })
        .collect();
    let code = format!(
        r#"
local p = new("PathControl"):PathControl(nil, {{ 0, 0, 400, 24 }}, main.buildPath, "", nil)
local out = {{ }}
local function snap()
    local undo, redo = {{ }}, {{ }}
    for i, s in ipairs(p.undo) do undo[i] = s end
    for i, s in ipairs(p.redo) do redo[i] = s end
    out[#out + 1] = {{ sub = p.subPath, undo = undo, redo = redo }}
end
{}
return out
"#,
        ops.iter().map(|op| format!("{op}; snap()")).collect::<Vec<_>>().join("\n")
    );
    oracle.eval_json(&code).expect("drive PathControl")
}

#[test]
fn folder_history_matches_path_control() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let lua = lua_history(&oracle);
    let lua = lua.as_array().expect("snapshots");
    let mut history = PathHistory::new("");
    let mut current = String::new();
    for (i, (step, want)) in STEPS.iter().zip(lua).enumerate() {
        match step {
            Step::Visit(path) => {
                history.visit(path);
                current = path.to_string();
            }
            Step::Back => current = history.undo().unwrap_or(current),
            Step::Forward => current = history.redo().unwrap_or(current),
        }
        let strings = |v: &Json| v.as_array().map(|a| a.iter().filter_map(|s| s.as_str().map(String::from)).collect::<Vec<_>>()).unwrap_or_default();
        let (undo, redo) = history.states();
        assert_eq!(current, want["sub"].as_str().unwrap_or_default(), "step {i}: sub path");
        assert_eq!(undo, strings(&want["undo"]).as_slice(), "step {i}: undo states");
        assert_eq!(redo, strings(&want["redo"]).as_slice(), "step {i}: redo states");
    }
}

#[test]
fn folder_order_matches_folder_list_sort() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let folders = [("Folder 10", 5.0), ("folder 2", 9.0), ("Alpha", 5.0), ("beta", 1.0), ("Folder 2", 9.0), ("zeta", 0.0)];
    for mode in ["NAME", "EDITED", "CLASS"] {
        let entries: Vec<String> = folders.iter().map(|(name, modified)| format!("{{ name = '{name}', modified = {modified} }}")).collect();
        let code = format!(
            r#"
main.buildSortMode = '{mode}'
local fake = {{ list = {{ {} }} }}
new("FolderListControl").SortList(fake)
local names = {{ }}
for i, f in ipairs(fake.list) do names[i] = f.name end
return names
"#,
            entries.join(", ")
        );
        let lua: Vec<String> = serde_json::from_value(oracle.eval_json(&code).expect("sort folders")).unwrap();
        let mut rust: Vec<Folder> = folders.iter().map(|(name, modified)| Folder { name: name.to_string(), modified: Some(*modified) }).collect();
        sort_folders(&mut rust, mode);
        let rust: Vec<String> = rust.into_iter().map(|f| f.name).collect();
        assert_eq!(rust, lua, "{mode}");
    }
}

fn build_xml(level: u32, class: &str, ascend: &str) -> String {
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<PathOfBuilding2>\n\t<Build level=\"{level}\" targetVersion=\"0_1\" className=\"{class}\" ascendClassName=\"{ascend}\" viewMode=\"TREE\">\n\t</Build>\n</PathOfBuilding2>\n")
}

fn fixture(name: &str, files: &[(&str, String)]) -> std::path::PathBuf {
    let root = std::env::temp_dir().join(format!("pob-app-list-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for (path, text) in files {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    root
}

/// `BuildListHelpers > filters the startup build list without rescanning files`: the search
/// filters the scanned index, and a copy into a folder holding the name gets `Name[2].xml`.
#[test]
fn startup_list_filters_the_index_and_numbers_duplicate_names() {
    let root = fixture("startup", &[("Root.xml", build_xml(80, "Witch", "Infernalist")), ("League/Nested.xml", build_xml(90, "Monk", "Invoker"))]);
    let index = super::scan::scan_folder(&root, "");
    let found = super::scan::filter_list(&index, "", "class:invoker");
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].file_name.as_deref(), found[0].sub_path.as_str()), (Some("Nested.xml"), "League/"));
    assert_eq!(super::transfer::dest_name(&root, "League/", "Nested.xml"), root.join("League").join("Nested[2].xml"));
    std::fs::remove_dir_all(&root).unwrap();
}

/// `BuildListHelpers > reports cloud read failures`: a build file that opens but reads
/// nothing is left out of the index and reported to the cloud error popup.
#[test]
fn reports_cloud_read_failures() {
    let root = fixture("cloud", &[("Cloud.xml", String::new())]);
    let index = super::scan::scan_folder(&root, "");
    assert!(index.is_empty());
    assert_eq!(crate::cloud::take_reports_of(&root.join("Cloud.xml")), 1);
    std::fs::remove_dir_all(&root).unwrap();
}

/// `BuildListHelpers > blocks descendant folder targets and selects duplicate filenames by
/// path`.
#[test]
fn selects_duplicate_names_by_folder_and_blocks_descendant_targets() {
    let root = fixture("duplicates", &[("Alpha/Same.xml", build_xml(1, "Witch", "None")), ("Other/Same.xml", build_xml(2, "Monk", "None"))]);
    let list = super::BuildListScreen::new(&root, "Other/", Some("Same"), None);
    let selected = list.selected.as_ref().expect("selection");
    assert_eq!(selected.full_path(&root), root.join("Other").join("Same.xml"));
    assert!(super::BuildListScreen::new(&root, "", Some("Missing"), None).selected.is_none());

    let alpha = super::scan::BuildEntry { folder_name: Some("Alpha".into()), sub_path: String::new(), ..Default::default() };
    assert!(!super::transfer::can_move_to_sub_path(&alpha, "Alpha/Beta/"));
    assert!(super::transfer::can_move_to_sub_path(&alpha, "Other/"));
    std::fs::remove_dir_all(&root).unwrap();
}

/// Leaving for a build and coming back keeps the search text and the folder history.
#[test]
fn the_session_survives_a_build() {
    let root = fixture("session", &[("A/x.xml", build_xml(1, "Witch", "None"))]);
    let mut list = super::BuildListScreen::new(&root, "", None, None);
    list.session.filter = "witch".into();
    list.set_sub_path("A/".into());
    let session = list.take_session();
    let mut back = super::BuildListScreen::new(&root, "", None, Some(session));
    assert_eq!(back.session.filter, "witch");
    assert_eq!(back.session.history.undo().as_deref(), Some("A/"));
    std::fs::remove_dir_all(&root).unwrap();
}
