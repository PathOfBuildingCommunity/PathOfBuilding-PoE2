//! `assemble` and `publish` over a small fake repository.

use std::fs;
use std::path::Path;

use super::{assemble, publish};

fn write(root: &Path, name: &str, text: &str) {
    let path = root.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

#[test]
fn the_release_folder_is_listed_zipped_and_checksummed() {
    let root = std::env::temp_dir().join(format!("xtask-dist-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let exe = std::env::consts::EXE_SUFFIX;
    for (name, text) in [
        (format!("release/pob{exe}"), "pob"),
        (format!("release/pob-cli{exe}"), "cli"),
        ("data/skills.json".into(), "{}"),
        ("data/tree/0_1.json".into(), "{}"),
        ("src/TreeData/0_1/skills.png".into(), "png"),
        ("src/TreeData/0_1/tree.lua".into(), "lua stays behind"),
        ("src/Assets/ring.png".into(), "png"),
        ("runtime/SimpleGraphic/Fonts/Liberation Sans Bold.tgf".into(), "tgf"),
        ("help.txt".into(), "help"),
        ("changelog.txt".into(), "VERSION[1][2026/01/01]"),
    ] {
        write(&root, &name, text);
    }
    let out = root.join("dist").join(super::FOLDER_NAME);
    assemble(&root, &root.join("release"), &out).unwrap();
    let published = publish(&out).unwrap();

    let manifest = pob_update::Manifest::load(&published.manifest).unwrap();
    let mut expected = vec![
        format!("pob{exe}"),
        format!("pob-cli{exe}"),
        "assets/Assets/ring.png".into(),
        "assets/Fonts/Liberation Sans Bold.tgf".into(),
        "assets/TreeData/0_1/skills.png".into(),
        "assets/changelog.txt".into(),
        "assets/help.txt".into(),
        "data/skills.json".into(),
        "data/tree/0_1.json".into(),
    ];
    expected.sort();
    assert_eq!(manifest.files.keys().cloned().collect::<Vec<_>>(), expected);
    assert_eq!((manifest.version.as_str(), manifest.platform), (env!("CARGO_PKG_VERSION"), pob_update::platform()));

    let package = manifest.package.as_ref().expect("the published manifest names the zip");
    let sha256 = pob_update::sha256_file(&published.zip).unwrap();
    assert_eq!((package.name.as_str(), package.root.as_str()), (pob_update::package_name(&pob_update::platform()).as_str(), super::FOLDER_NAME));
    assert_eq!((package.sha256.as_str(), package.size), (sha256.as_str(), fs::metadata(&published.zip).unwrap().len()));
    assert_eq!(fs::read_to_string(&published.checksum).unwrap(), format!("{sha256}  {}\n", package.name));

    let local = pob_update::Manifest::load(&out.join(pob_update::LOCAL_MANIFEST)).unwrap();
    assert_eq!((local.package, local.files), (None, manifest.files));
    let _ = fs::remove_dir_all(&root);
}
