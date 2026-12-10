//! Check, download and apply against a temporary installed release folder made from a few of
//! the repository's files, with GitHub faked: the releases list, the published manifest and
//! the zip come from `pob_update::publish` of a newer folder.

use std::fs;
use std::path::{Path, PathBuf};

use eframe::egui;
use pob_update::{LOCAL_MANIFEST, Manifest, STAGING_DIR};

use super::tests::{FakeGitHub, wait};
use super::{Install, RELEASES_URL, UpdateButton, UpdateChecker};

const MANIFEST_URL: &str = "https://example.invalid/download/v99.0.0/manifest";
const ZIP_URL: &str = "https://example.invalid/download/v99.0.0/zip";

/// Repository files copied into the installed folder, under their release folder names.
const COPIED: &[(&str, &str)] = &[("help.txt", "assets/help.txt"), ("changelog.txt", "assets/changelog.txt"), ("data/bosses.json", "data/bosses.json"), ("data/assets.json", "data/assets.json")];

struct Release {
    root: PathBuf,
    installed: PathBuf,
}

/// Version 1 installed (a standalone copy, so its settings and builds sit beside it) and
/// version 2 published: a new executable and changelog, `data/assets.json` dropped,
/// `data/new.json` added, `help.txt` and `bosses.json` unchanged.
fn release(name: &str) -> (Release, FakeGitHub) {
    let root = std::env::temp_dir().join(format!("pob-app-update-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let installed = root.join("installed/PathOfBuilding-PoE2");
    for (from, to) in COPIED {
        copy(&repo.join(from), &installed.join(to));
    }
    write(&installed, "pob.exe", "version 1");
    pob_update::publish(&installed, "1.0.0", &pob_update::platform(), &root.join("installed")).unwrap();
    write(&installed, "Settings.xml", "<PathOfBuilding><Mode mode=\"LIST\"/></PathOfBuilding>");
    write(&installed, "Builds/Witch.xml", "<PathOfBuilding2/>");

    let dist = root.join("release/PathOfBuilding-PoE2");
    for (from, to) in COPIED.iter().filter(|(_, to)| *to != "data/assets.json") {
        copy(&repo.join(from), &dist.join(to));
    }
    write(&dist, "pob.exe", "version 2");
    write(&dist, "data/new.json", "{\"added\": 2}");
    let changelog = fs::read_to_string(dist.join("assets/changelog.txt")).unwrap();
    write(&dist, "assets/changelog.txt", &format!("VERSION[99.0.0][2026/12/10]\n* In-place updates\n\n{changelog}"));
    let published = pob_update::publish(&dist, "99.0.0", &pob_update::platform(), &root.join("release")).unwrap();

    let assets = serde_json::json!([
        {"name": pob_update::manifest_name(&pob_update::platform()), "browser_download_url": MANIFEST_URL},
        {"name": pob_update::package_name(&pob_update::platform()), "browser_download_url": ZIP_URL},
    ]);
    let releases = serde_json::json!([{"tag_name": "rust-v99.0.0", "name": "In-place updates", "body": "* In-place updates", "html_url": "https://example.invalid/r/rust-v99.0.0", "assets": assets}]);
    let mut fake = FakeGitHub::serving(RELEASES_URL, &releases.to_string());
    fake.bodies.insert(MANIFEST_URL.into(), fs::read(&published.manifest).unwrap());
    fake.bodies.insert(ZIP_URL.into(), fs::read(&published.zip).unwrap());
    (Release { root, installed }, fake)
}

impl Release {
    fn install(&self) -> Install {
        let manifest = Manifest::load(&self.installed.join(LOCAL_MANIFEST)).unwrap();
        Install { dir: self.installed.clone(), manifest, staging: self.installed.join(STAGING_DIR), exe_name: "pob.exe".into() }
    }

    fn read(&self, name: &str) -> Option<String> {
        fs::read_to_string(self.installed.join(name)).ok()
    }
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to.parent().unwrap()).unwrap();
    fs::copy(from, to).unwrap();
}

fn write(dir: &Path, name: &str, text: &str) {
    let path = dir.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

#[test]
fn check_download_and_apply_into_an_installed_release() {
    let (release, mut fake) = release("e2e");
    let help_before = release.read("assets/help.txt");
    let ctx = egui::Context::default();
    let mut checker = UpdateChecker::default();

    let (open, gate) = std::sync::mpsc::channel();
    fake.gate = Some((ZIP_URL.to_string(), gate));
    let asked = fake.asked.clone();
    let bodies = fake.bodies.clone();
    checker.start(&ctx, move || Box::new(fake), false, true, Some(release.install()));
    wait_for_label(&checker, "Downloading 1/3");
    open.send(()).unwrap();
    assert_eq!(wait(&mut checker).as_deref(), Some("Update Available\nAn update has been downloaded and is ready\nto be applied."));
    assert_eq!(*asked.lock().unwrap(), [RELEASES_URL, MANIFEST_URL, ZIP_URL]);
    assert_eq!(checker.button(false), UpdateButton::Ready);

    let staged = checker.staged().expect("the update is staged").clone();
    assert_eq!(staged.plan.changes.update, ["assets/changelog.txt", "data/new.json", "pob.exe"]);
    assert_eq!(staged.plan.changes.delete, ["data/assets.json"]);
    assert_eq!(release.read("pob.exe").as_deref(), Some("version 1"), "nothing changes before the app exits");

    pob_update::apply(&staged.dir).unwrap();
    assert_eq!(release.read("pob.exe").as_deref(), Some("version 2"));
    assert!(release.read("assets/changelog.txt").unwrap().starts_with("VERSION[99.0.0][2026/12/10]"));
    assert_eq!(release.read("data/new.json").as_deref(), Some("{\"added\": 2}"));
    assert_eq!(release.read("data/assets.json"), None, "the dropped file is deleted");
    assert_eq!(release.read("assets/help.txt"), help_before);
    assert_eq!(release.read("Settings.xml").as_deref(), Some("<PathOfBuilding><Mode mode=\"LIST\"/></PathOfBuilding>"));
    assert_eq!(release.read("Builds/Witch.xml").as_deref(), Some("<PathOfBuilding2/>"));
    assert_eq!(Manifest::load(&release.installed.join(LOCAL_MANIFEST)).unwrap().version, "99.0.0");

    let mut again = UpdateChecker::default();
    again.start(&ctx, move || Box::new(FakeGitHub { bodies, ..Default::default() }), false, false, Some(release.install()));
    assert_eq!(wait(&mut again).as_deref(), Some("No update available\nYou are running the latest version."), "the applied release matches the published one");
    let _ = fs::remove_dir_all(&release.root);
}

#[test]
fn a_corrupt_download_is_reported_and_nothing_is_staged() {
    let (release, mut fake) = release("corrupt");
    fake.bodies.get_mut(ZIP_URL).unwrap()[100] ^= 0xff;
    let install = release.install();
    let staging = install.staging.clone();
    let ctx = egui::Context::default();
    let mut checker = UpdateChecker::default();
    checker.start(&ctx, move || Box::new(fake), false, true, Some(install));
    assert_eq!(wait(&mut checker), Some(format!("Update check failed!\n{}", pob_update::DOWNLOAD_FAILED)));
    assert!(checker.available.is_none());
    assert!(!staging.exists());
    assert_eq!(release.read("pob.exe").as_deref(), Some("version 1"));
    let _ = fs::remove_dir_all(&release.root);
}

fn wait_for_label(checker: &UpdateChecker, label: &str) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    loop {
        let shown = checker.button(false);
        if shown == (UpdateButton::Check { label: label.into(), enabled: false }) {
            return;
        }
        assert!(std::time::Instant::now() < deadline, "the button never showed {label:?}; it shows {shown:?}");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}
