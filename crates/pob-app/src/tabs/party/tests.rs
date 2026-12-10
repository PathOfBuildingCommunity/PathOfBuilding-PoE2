//! "Export Support" against the Lua `buffExports` and `PartyTab:exportBuffs` on a generated
//! build with auras, curses, a banner and a warcry.

use pob_build::BuildDocument;
use pob_oracle::Oracle;

use crate::build::state::BuildState;

const LUA_EXPORTING_BUILD: &str = r#"
newBuild()
build.characterLevel = 90
build.characterLevelAutoMode = false
build.spec:SelectClass(1)
build.treeTab:SetActiveSpec(1)
for _, text in ipairs(__groups) do build.skillsTab:PasteSocketGroup(text) end
build.importTab.controls.enablePartyExportBuffs.state = true
build.partyTab.enableExportBuffs = true
build.buildFlag = true
runCallback("OnFrame")
return build:SaveDB("code")
"#;

const GROUPS: [&str; 8] = [
    "Purity of Fire 20/0  1",
    "Discipline 20/0  1",
    "Despair 20/0  1",
    "Temporal Chains 20/0  1",
    "Infernal Cry 20/0  1",
    "War Banner 20/0  1",
    "Malice 20/0  1",
    "Fireball 20/0  1",
];

#[test]
fn exported_buffs_match_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    oracle.lua().globals().set("__groups", GROUPS.to_vec()).unwrap();
    let xml = oracle.eval_json(LUA_EXPORTING_BUILD).expect("Lua build");
    let xml = xml.as_str().expect("xml text");
    let doc = BuildDocument::load(xml).expect("load the Lua build");
    let want = trimmed(&doc.party.exported_buffs);
    for name in ["PartyMemberStats", "Aura", "Curse", "Warcry Skills", "EnemyConditions"] {
        assert!(want.iter().any(|(n, _)| n == name), "the Lua build exported no {name}: {want:?}");
    }

    let build = BuildState::from_doc(doc, None, "export".into(), String::new()).expect("Rust build");
    assert_eq!(trimmed(&build.doc.party.exported_buffs), want);

    let mut doc = BuildDocument::load(xml).expect("load the Lua build");
    doc.import.export_party = false;
    let build = BuildState::from_doc(doc, None, "no export".into(), String::new()).expect("Rust build");
    assert!(build.doc.party.exported_buffs.is_empty(), "exported without Export Support");
}

/// The texts without the XML indentation, and with each buff's mods sorted: the Lua builds
/// a skill's buff mods from its stats in hash order.
fn trimmed(buffs: &[(String, String)]) -> Vec<(String, String)> {
    buffs.iter().map(|(name, text)| (name.clone(), sorted_mods(text.trim()))).collect()
}

fn sorted_mods(text: &str) -> String {
    let mut lines: Vec<&str> = Vec::new();
    let mut mods: Vec<&str> = Vec::new();
    for line in text.lines() {
        if line.contains('|') {
            mods.push(line);
            continue;
        }
        mods.sort_unstable();
        lines.append(&mut mods);
        lines.push(line);
    }
    mods.sort_unstable();
    lines.append(&mut mods);
    lines.join("\n")
}
