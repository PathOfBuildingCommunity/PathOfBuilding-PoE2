//! "Export All Loadouts" (`BuildExportPoE2.GetLoadouts` and `WriteAllLoadouts`): one
//! `.build` file per loadout, named after it.

use std::collections::HashMap;
use std::sync::Arc;

use pob_build::BuildDocument;
use pob_build::loadouts::Loadouts;
use pob_tree::PassiveTree;

use super::paths::{file_name, loadout_path};
use super::{Metadata, Selection, spec_tree_version, write_file};

/// A loadout to export: its name without the `{link}`, the dropdown entry its file is
/// named after, and its sets.
#[derive(Clone, Debug, PartialEq)]
pub struct LoadoutExport {
    pub name: String,
    pub file_name: String,
    pub selection: Selection,
}

/// `GetLoadouts`: every loadout of the build.
pub fn loadouts(doc: &BuildDocument, latest_tree_version: &str) -> Vec<LoadoutExport> {
    let list = Loadouts::sync(doc, latest_tree_version);
    list.names()
        .map(|display| {
            let loadout = list.by_name(doc, display, latest_tree_version).unwrap_or_default();
            LoadoutExport {
                name: pob_lua_pattern::replace(display, " {.-}$", ""),
                file_name: display.to_string(),
                selection: Selection { spec_index: loadout.spec.unwrap_or(0), skill_set_id: loadout.skill_set.unwrap_or(0), item_set_id: loadout.item_set.unwrap_or(0) },
            }
        })
        .collect()
}

/// The file a loadout is written to, next to `base_path`.
pub fn export_path(doc: &BuildDocument, base_path: &str, loadout: &LoadoutExport) -> String {
    loadout_path(base_path, &loadout.file_name, spec_tree_version(doc, loadout.selection.spec_index))
}

/// `WriteAllLoadouts`: the paths written and the errors. Nothing is written when two
/// loadouts would share a file.
pub fn write_all(doc: &BuildDocument, live_tree: &Arc<PassiveTree>, base_path: &str, metadata: &Metadata, loadouts: &[LoadoutExport]) -> (Vec<String>, Vec<String>) {
    if loadouts.is_empty() {
        return (Vec::new(), vec!["This build has no passive trees to export.".into()]);
    }
    let mut pending = Vec::new();
    let mut names: HashMap<String, &str> = HashMap::new();
    for loadout in loadouts {
        let path = export_path(doc, base_path, loadout);
        if let Some(other) = names.get(&path.to_lowercase()) {
            return (Vec::new(), vec![format!("Loadouts '{other}' and '{}' export to the same file: {}", loadout.name, file_name(&path))]);
        }
        names.insert(path.to_lowercase(), &loadout.name);
        pending.push((path, loadout));
    }
    let mut written = Vec::new();
    let mut errors = Vec::new();
    for (path, loadout) in pending {
        let meta = Metadata { name: format!("{} - {}", metadata.name, loadout.name), ..metadata.clone() };
        match write_file(doc, live_tree, &path, &meta, loadout.selection) {
            Ok(()) => written.push(path),
            Err(e) => errors.push(format!("{}: {e}", file_name(&path))),
        }
    }
    (written, errors)
}

#[cfg(test)]
mod tests {
    use pob_oracle::Oracle;
    use serde_json::Value as Json;

    use super::*;
    use crate::build::state::BuildState;

    /// Trees, item sets and skill sets named alike, a `{b}` linked group, a tree without
    /// matching sets and a single config set; then every loadout exported.
    const LUA_LOADOUTS: &str = r#"
newBuild()
build.spec:SelectClass(1)
build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
local tt, items, skills = build.treeTab, build.itemsTab, build.skillsTab
tt.specList[1].title = "Leveling"
for _, title in ipairs({ "Endgame", "Boss {b}", "Unmatched" }) do
    local spec = new("PassiveSpec"):PassiveSpec(build, latestTreeVersion)
    spec.title = title
    table.insert(tt.specList, spec)
end
items.itemSets[items.itemSetOrderList[1]].title = "Leveling"
items:NewItemSet(nil, "Endgame")
items:NewItemSet(nil, "Gear {b,c}")
skills.skillSets[skills.skillSetOrderList[1]].title = "Leveling"
skills:NewSkillSet(nil, "Endgame")
skills:NewSkillSet(nil, "{b}")
build.buildFlag = true
runCallback("OnFrame")
local export = require("Modules.BuildExportPoE2")
local loadouts = export.GetLoadouts(build)
local metadata = { name = "Test", author = "Author", description = "", useGeneratedItemText = true }
local written, errors = export.WriteAllLoadouts(build, __dir .. "/Test [0.5].build", metadata, loadouts)
local files = { }
for _, path in ipairs(written) do
    local file = io.open(path, "r")
    files[path:match("([^/\\]+)$")] = file:read("*a")
    file:close()
end
return { xml = build:SaveDB("x"), loadouts = loadouts, files = files, errors = errors }
"#;

    #[test]
    fn exports_every_loadout_like_lua() {
        let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
        let root = std::env::temp_dir().join(format!("pob-loadouts-{}", std::process::id()));
        let (lua_dir, rust_dir) = (root.join("lua"), root.join("rust"));
        std::fs::create_dir_all(&lua_dir).unwrap();
        oracle.lua().globals().set("__dir", lua_dir.to_string_lossy().replace('\\', "/")).unwrap();
        let lua = oracle.eval_json(LUA_LOADOUTS).expect("Lua export");

        let doc = BuildDocument::load(lua["xml"].as_str().unwrap()).unwrap();
        let build = BuildState::from_doc(doc, None, "loadouts".into(), String::new()).unwrap();
        let list = loadouts(&build.doc, pob_engine::LATEST_TREE_VERSION);
        let got: Vec<Json> = list
            .iter()
            .map(|l| {
                let mut entry = serde_json::json!({ "name": l.name, "fileName": l.file_name });
                let ids = [("specIndex", l.selection.spec_index), ("skillSetId", l.selection.skill_set_id as usize), ("itemSetId", l.selection.item_set_id as usize)];
                for (key, id) in ids.into_iter().filter(|(_, id)| *id != 0) {
                    entry[key] = Json::from(id);
                }
                entry
            })
            .collect();
        assert_eq!(Json::Array(got), lua["loadouts"]);

        let metadata = Metadata { name: "Test".into(), author: "Author".into(), description: String::new(), use_generated_item_text: true };
        let base = rust_dir.join("Test [0.5].build").to_string_lossy().replace('\\', "/");
        let tree = build.spec().tree.clone();
        let (written, errors) = write_all(&build.doc, &tree, &base, &metadata, &list);
        assert!(errors.is_empty() && lua["errors"].as_array().is_none_or(Vec::is_empty), "{errors:?} / {}", lua["errors"]);
        let lua_files = lua["files"].as_object().expect("Lua files");
        assert_eq!(written.len(), lua_files.len());
        for path in &written {
            let name = file_name(path);
            let rust: Json = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
            let lua: Json = serde_json::from_str(lua_files[name].as_str().unwrap()).unwrap();
            assert_eq!(rust, lua, "{name}");
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}
