//! The `<Buffs>` element against `buildMode:Save` on builds generated in the Lua UI.

use pob_build::xml::{XmlChild, XmlNode, parse};
use pob_oracle::Oracle;

use crate::tabs::tree::power::test_build::{TestBuild, load_state};

const AURAS: TestBuild = TestBuild {
    class_id: 7,
    spread: 20,
    groups: &["Label: Main\nSpark 20/0  1", "Herald of Ice 20/0  1", "Vulnerability 20/0  1", "Despair 20/0  1"],
    near_keystone: false,
};
const PLAIN: TestBuild = TestBuild { class_id: 6, spread: 25, groups: &["Label: Main\nShield Charge 15/0  1", "Raise Shield 15/0  1"], near_keystone: false };

#[test]
fn buffs_save_like_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let dir = std::env::temp_dir().join(format!("pob-buffs-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (name, case) in [("auras and curses", AURAS), ("plain", PLAIN)] {
        let xml = case.make(&oracle);
        let want = buffs(&xml).unwrap_or_else(|| panic!("{name}: Lua saved no Buffs"));
        let mut state = load_state(&xml);
        let path = dir.join(format!("{}.xml", name.replace(' ', "_")));
        state.save_to(&path).unwrap();
        let got = buffs(&std::fs::read_to_string(&path).unwrap()).unwrap_or_else(|| panic!("{name}: no Buffs saved"));
        assert_eq!(got.attrib, want.attrib, "{name}");
        eprintln!("{name}: {:?}", got.attrib);
    }
    std::fs::remove_dir_all(&dir).ok();
}

fn buffs(xml: &str) -> Option<XmlNode> {
    let root = parse(xml).ok()?.into_iter().find_map(|c| if let XmlChild::Node(n) = c { Some(n) } else { None })?;
    let build = root.nodes().find(|n| n.elem == "Build")?;
    build.nodes().find(|n| n.elem == "Buffs").cloned()
}
