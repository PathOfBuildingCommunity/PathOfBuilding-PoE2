//! Manifests, diffs, staging and applying against temporary release folders, with a fake
//! fetch serving the published files.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use super::*;

const VERSION_1: &[(&str, &str)] = &[
    ("pob.exe", "old exe"),
    ("data/skills.json", "{\"same\": true}"),
    ("data/stale.json", "dropped in 2"),
    ("assets/help.txt", "help 1"),
];

const VERSION_2: &[(&str, &str)] = &[
    ("pob.exe", "new exe"),
    ("data/skills.json", "{\"same\": true}"),
    ("data/added/new.json", "added in 2"),
    ("assets/help.txt", "help 2"),
];

/// Serves fixed bodies by URL and records what was asked.
struct FakeFetch {
    bodies: BTreeMap<String, Vec<u8>>,
    asked: Vec<String>,
}

impl Fetch for FakeFetch {
    fn get(&mut self, url: &str, sink: &mut dyn Write) -> Result<(), String> {
        self.asked.push(url.to_string());
        let body = self.bodies.get(url).ok_or_else(|| "Response code: 404".to_string())?;
        sink.write_all(body).map_err(|e| e.to_string())
    }
}

/// A scratch folder per test, emptied first.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("pob-update-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_files(dir: &Path, files: &[(&str, &str)]) {
    for (name, text) in files {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
}

/// An installed version 1 (with the user's settings and a build beside it, as a standalone
/// copy keeps them) and a published version 2 served by the fake.
struct Fixture {
    root: PathBuf,
    install: PathBuf,
    fetch: FakeFetch,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let root = scratch(name);
        let install = root.join("installed/PathOfBuilding-PoE2");
        write_files(&install, VERSION_1);
        publish(&install, "1.0.0", "test-os", &root.join("installed")).unwrap();
        write_files(&install, &[("Settings.xml", "<PathOfBuilding/>"), ("Builds/My build.xml", "<PathOfBuilding2/>")]);
        let dist = root.join("release/PathOfBuilding-PoE2");
        write_files(&dist, VERSION_2);
        let published = publish(&dist, "2.0.0", "test-os", &root.join("release")).unwrap();
        let mut bodies = BTreeMap::new();
        bodies.insert("https://example.invalid/manifest".to_string(), fs::read(&published.manifest).unwrap());
        bodies.insert("https://example.invalid/zip".to_string(), fs::read(&published.zip).unwrap());
        Self { root, install, fetch: FakeFetch { bodies, asked: Vec::new() } }
    }

    fn staging(&self) -> PathBuf {
        self.root.join("user").join(STAGING_DIR)
    }

    fn stage(&mut self) -> (Result<Option<Staged>, String>, Vec<String>) {
        let local = Manifest::load(&self.install.join(LOCAL_MANIFEST)).unwrap();
        let asset_url = |name: &str| (name == package_name("test-os")).then(|| "https://example.invalid/zip".to_string());
        let release = ReleaseFiles { manifest_url: "https://example.invalid/manifest", asset_url: &asset_url };
        let staging = self.staging();
        let target = Target { install_dir: &self.install, local: &local, staging_dir: &staging, relaunch: "pob.exe" };
        let mut progress = Vec::new();
        let result = stage(&mut self.fetch, &release, &target, &mut |p| progress.push(p));
        (result, progress)
    }

    fn read(&self, name: &str) -> Option<String> {
        fs::read_to_string(self.install.join(name)).ok()
    }
}

#[test]
fn manifest_round_trips_and_rejects_bad_entries() {
    let mut manifest = Manifest { version: "1.2.3".into(), platform: "windows-x86_64".into(), ..Default::default() };
    manifest.files.insert("assets/Fonts/Liberation Sans Bold.tgf".into(), "a".repeat(40));
    manifest.files.insert("data/a&b.json".into(), "b".repeat(40));
    manifest.package = Some(Package { name: "pob.zip".into(), root: "PathOfBuilding-PoE2".into(), sha256: "c".repeat(64), size: 42 });
    assert_eq!(Manifest::parse(&manifest.to_xml()).unwrap(), manifest);

    let file = |name: &str, sha1: &str| format!("<PoBVersion><Version number=\"1\" /><File name=\"{name}\" sha1=\"{sha1}\" /></PoBVersion>");
    let sha1 = "d".repeat(40);
    assert!(Manifest::parse(&file("data/x.json", &sha1)).is_ok());
    for bad in ["../outside.txt", "/etc/passwd", "C:/Windows/x.dll", "data\\x.json", "data/x.json:stream", ""] {
        assert!(Manifest::parse(&file(bad, &sha1)).is_err(), "{bad}");
    }
    assert!(Manifest::parse(&file("x", "not-hex")).is_err());
    assert!(Manifest::parse("<PoBVersion><Version number=\"1\" /></PoBVersion>").is_err(), "no files");
    assert!(Manifest::parse(&file("x", &sha1).replace("PoBVersion", "Other")).is_err());
}

#[test]
fn diff_lists_changed_missing_and_dropped_files() {
    let dir = scratch("diff");
    write_files(&dir, &[("same.txt", "same"), ("edited-on-disk.txt", "edited"), ("changed.txt", "old")]);
    let sha = |text: &str| {
        fs::write(dir.join("probe"), text).unwrap();
        sha1_file(&dir.join("probe")).unwrap()
    };
    let local = Manifest {
        version: "1".into(),
        files: [("same.txt", sha("same")), ("edited-on-disk.txt", sha("original")), ("changed.txt", sha("old")), ("missing.txt", sha("m")), ("dropped.txt", sha("d"))]
            .into_iter()
            .map(|(n, s)| (n.to_string(), s))
            .collect(),
        ..Default::default()
    };
    let mut remote = local.clone();
    remote.files.remove("dropped.txt");
    remote.files.insert("changed.txt".into(), sha("new"));
    remote.files.insert("added.txt".into(), sha("added"));

    let changes = diff(&local, &remote, &dir);
    assert_eq!(changes.update, ["added.txt", "changed.txt", "edited-on-disk.txt", "missing.txt"]);
    assert_eq!(changes.delete, ["dropped.txt"]);
    assert!(diff(&local, &local, &dir).delete.is_empty());
}

#[test]
fn stage_extracts_only_the_changed_files() {
    let mut fixture = Fixture::new("stage");
    let (result, progress) = fixture.stage();
    let staged = result.unwrap().expect("version 2 differs");
    assert_eq!(staged.plan.version, "2.0.0");
    assert_eq!(staged.plan.changes, Changes { update: vec!["assets/help.txt".into(), "data/added/new.json".into(), "pob.exe".into()], delete: vec!["data/stale.json".into()] });
    assert_eq!(progress, ["Downloading 1/3", "Downloading 1/3", "Downloading 2/3", "Downloading 3/3"]);
    let files = staged.dir.join("files");
    assert_eq!(fs::read_to_string(files.join("pob.exe")).unwrap(), "new exe");
    assert!(!files.join("data/skills.json").exists(), "unchanged files are not extracted");
    assert!(!staged.dir.join("package.zip").exists());
    assert_eq!(read_plan(&staged.dir).unwrap(), staged.plan);
}

#[test]
fn nothing_to_stage_when_the_files_match() {
    let mut fixture = Fixture::new("same");
    let installed = fs::read(fixture.install.join(LOCAL_MANIFEST)).unwrap();
    let mut published = Manifest::parse(std::str::from_utf8(&installed).unwrap()).unwrap();
    published.package = Some(Package { name: package_name("test-os"), root: String::new(), sha256: "0".repeat(64), size: 0 });
    fixture.fetch.bodies.insert("https://example.invalid/manifest".into(), published.to_xml().into_bytes());
    assert_eq!(fixture.stage().0, Ok(None));
    assert_eq!(fixture.fetch.asked, ["https://example.invalid/manifest"], "the zip isn't downloaded");
}

#[test]
fn a_hash_mismatch_aborts_the_update() {
    let mut fixture = Fixture::new("bad-zip");
    fixture.fetch.bodies.get_mut("https://example.invalid/zip").unwrap().push(0);
    assert_eq!(fixture.stage().0, Err(DOWNLOAD_FAILED.to_string()));
    assert!(!fixture.staging().exists(), "a failed download leaves nothing staged");

    let mut fixture = Fixture::new("bad-file");
    let manifest = String::from_utf8(fixture.fetch.bodies["https://example.invalid/manifest"].clone()).unwrap();
    let pob = Manifest::parse(&manifest).unwrap().files["pob.exe"].clone();
    let tampered = manifest.replace(&pob, &"0".repeat(40));
    fixture.fetch.bodies.insert("https://example.invalid/manifest".into(), tampered.into_bytes());
    assert_eq!(fixture.stage().0, Err(DOWNLOAD_FAILED.to_string()));
    assert!(!fixture.staging().exists());

    let mut fixture = Fixture::new("no-manifest");
    fixture.fetch.bodies.remove("https://example.invalid/manifest");
    let error = fixture.stage().0.unwrap_err();
    assert!(error.starts_with("Couldn't download version manifest.\nReason: Response code: 404\n"), "{error}");
    assert_eq!(fixture.fetch.asked.len(), 5, "Lua's 5 tries");
}

#[test]
fn apply_replaces_and_deletes_release_files_only() {
    let mut fixture = Fixture::new("apply");
    let staged = fixture.stage().0.unwrap().unwrap();
    apply(&staged.dir).unwrap();

    for (name, text) in VERSION_2 {
        assert_eq!(fixture.read(name).as_deref(), Some(*text), "{name}");
    }
    assert_eq!(fixture.read("data/stale.json"), None);
    assert_eq!(fixture.read("Settings.xml").as_deref(), Some("<PathOfBuilding/>"));
    assert_eq!(fixture.read("Builds/My build.xml").as_deref(), Some("<PathOfBuilding2/>"));
    let manifest = Manifest::load(&fixture.install.join(LOCAL_MANIFEST)).unwrap();
    assert_eq!(manifest.version, "2.0.0");
    assert!(fs::read_dir(&staged.dir).unwrap().next().is_none(), "the staging folder is emptied");

    let (again, _) = fixture.stage();
    assert_eq!(again, Ok(None), "the installed release now matches");
}

#[test]
fn a_failed_apply_restores_the_old_release() {
    let mut fixture = Fixture::new("rollback");
    let staged = fixture.stage().0.unwrap().unwrap();
    fs::remove_file(staged.dir.join("files/pob.exe")).unwrap();
    assert!(apply(&staged.dir).is_err());

    for (name, text) in VERSION_1 {
        assert_eq!(fixture.read(name).as_deref(), Some(*text), "{name}");
    }
    assert_eq!(fixture.read("data/added/new.json"), None);
    assert_eq!(Manifest::load(&fixture.install.join(LOCAL_MANIFEST)).unwrap().version, "1.0.0");
}

#[test]
fn finish_previous_reports_a_failed_apply_and_clears_staging() {
    let dir = scratch("finish");
    let staging = dir.join(STAGING_DIR);
    write_files(&staging, &[("error.txt", "updating 'pob.exe': denied"), ("files/pob.exe", "x")]);
    assert_eq!(finish_previous(&staging).as_deref(), Some("updating 'pob.exe': denied"));
    assert!(!staging.exists());
    assert_eq!(finish_previous(&staging), None);
}
