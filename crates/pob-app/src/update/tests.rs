//! The update check over a fake fetch: no request leaves the process.

use std::collections::BTreeMap;
use std::io::Write;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui;
use pob_update::Fetch;

use super::release::{newest_update, version_key};
use super::{Outcome, RELEASES_URL, UpdateButton, UpdateChecker, check};

const RELEASES: &str = r#"[
  {"tag_name": "rust-v9.1.0-beta", "name": "Beta", "body": "beta notes", "html_url": "https://example.invalid/r/rust-v9.1.0-beta", "draft": false, "prerelease": true, "published_at": "2026-12-01T10:00:00Z"},
  {"tag_name": "rust-v9.2.0", "name": "Draft", "body": "", "html_url": "https://example.invalid/r/draft", "draft": true, "prerelease": false},
  {"tag_name": "v99.0.0", "name": "Lua release", "body": "", "html_url": "https://example.invalid/r/v99.0.0", "draft": false, "prerelease": false},
  {"tag_name": "rust-v9.0.1", "name": "Fixes", "body": "--- Fixed ---\n* Something", "html_url": "https://example.invalid/r/rust-v9.0.1", "draft": false, "prerelease": false, "published_at": "2026-11-20T08:30:00Z",
   "assets": [{"name": "notes.txt", "browser_download_url": "https://example.invalid/d/notes.txt"}]},
  {"tag_name": "rust-v0.0.1", "name": null, "body": null, "html_url": "https://example.invalid/r/rust-v0.0.1", "draft": false, "prerelease": false}
]"#;

/// Serves fixed bodies by URL and records the URLs asked for. A gated URL waits for a
/// message first, so a test can look at the state mid-download.
#[derive(Default)]
pub(super) struct FakeGitHub {
    pub bodies: BTreeMap<String, Vec<u8>>,
    pub asked: Arc<Mutex<Vec<String>>>,
    pub gate: Option<(String, Receiver<()>)>,
}

impl FakeGitHub {
    pub fn serving(url: &str, body: &str) -> Self {
        Self { bodies: [(url.to_string(), body.as_bytes().to_vec())].into(), ..Default::default() }
    }
}

impl Fetch for FakeGitHub {
    fn get(&mut self, url: &str, sink: &mut dyn Write) -> Result<(), String> {
        self.asked.lock().unwrap().push(url.to_string());
        if let Some((gated, gate)) = &self.gate
            && gated == url
        {
            let _ = gate.recv();
        }
        let body = self.bodies.get(url).ok_or_else(|| "Response code: 403".to_string())?;
        sink.write_all(body).map_err(|e| e.to_string())
    }
}

#[test]
fn picks_the_newest_stable_release_unless_beta() {
    let stable = newest_update(RELEASES, "0.1.0", false).unwrap().expect("an update");
    assert_eq!((stable.version.as_str(), stable.name.as_str(), stable.date.as_str()), ("9.0.1", "Fixes", "2026/11/20"));
    assert_eq!(stable.url, "https://example.invalid/r/rust-v9.0.1", "releases not tagged rust-v are not updates");
    assert_eq!(stable.notes, "--- Fixed ---\n* Something");
    assert_eq!(stable.asset_url("notes.txt").as_deref(), Some("https://example.invalid/d/notes.txt"));
    assert_eq!(stable.asset_url("missing.zip"), None);

    let beta = newest_update(RELEASES, "0.1.0", true).unwrap().expect("an update");
    assert_eq!(beta.version, "9.1.0-beta");

    assert_eq!(newest_update(RELEASES, "9.0.1", false).unwrap(), None);
    assert_eq!(newest_update(RELEASES, "v10", true).unwrap(), None);
    assert_eq!(newest_update("[]", "0.1.0", true).unwrap(), None);
    assert!(newest_update("<html>", "0.1.0", false).is_err());
    assert_eq!(newest_update(RELEASES, "9.0.1-rc.1", false).unwrap().map(|r| r.version).as_deref(), Some("9.0.1"), "a release follows its pre-releases");
}

#[test]
fn versions_order_by_semantic_precedence() {
    let ascending = ["0.9.9", "0.10.0-1", "0.10.0-alpha", "0.10.0-alpha.1", "0.10.0-beta.2", "0.10.0-beta.10", "0.10.0-rc.1", "0.10.0", "0.10.1", "1"];
    for pair in ascending.windows(2) {
        assert!(version_key(pair[0]) < version_key(pair[1]), "{} < {}", pair[0], pair[1]);
    }
    assert_eq!(version_key("v1.2"), version_key("1.2.0"));
    assert_eq!(version_key("1.2.0+build.5"), version_key("1.2"));
}

#[test]
fn check_asks_the_releases_url_and_reports_failures() {
    let mut fake = FakeGitHub::serving(RELEASES_URL, RELEASES);
    let asked = fake.asked.clone();
    let outcome = check(&mut fake, "0.1.0", false, None, &mut |_| {});
    assert!(matches!(&outcome, Outcome::Available(u) if u.release.version == "9.0.1" && u.staged.is_none()), "{outcome:?}");
    assert_eq!(*asked.lock().unwrap(), [RELEASES_URL]);

    assert_eq!(check(&mut FakeGitHub::serving(RELEASES_URL, RELEASES), "9.5", false, None, &mut |_| {}), Outcome::UpToDate);
    let mut failing = FakeGitHub::default();
    let asked = failing.asked.clone();
    assert_eq!(check(&mut failing, "0.1.0", false, None, &mut |_| {}), Outcome::Failed(pob_update::manifest_unavailable("Response code: 403")));
    assert_eq!(asked.lock().unwrap().len(), 5, "retried as downloadFileText is");
    assert_eq!(check(&mut FakeGitHub::serving(RELEASES_URL, ""), "0.1.0", false, None, &mut |_| {}), Outcome::Failed("No data returned".into()));
}

/// The worker thread and the toasts `main:OnFrame` shows for each result.
#[test]
fn checker_states_and_toasts() {
    let ctx = egui::Context::default();
    let mut checker = UpdateChecker::default();
    assert!(checker.due());

    checker.start(&ctx, || Box::new(FakeGitHub::serving(RELEASES_URL, "[]")), false, true, None);
    assert_eq!(wait(&mut checker), None, "a background check that finds nothing is silent");
    assert!(!checker.due());

    checker.start(&ctx, || Box::new(FakeGitHub::serving(RELEASES_URL, "[]")), false, false, None);
    assert_eq!(wait(&mut checker).as_deref(), Some("No update available\nYou are running the latest version."));

    checker.start(&ctx, || Box::new(FakeGitHub::default()), false, true, None);
    assert_eq!(wait(&mut checker), Some(format!("Update check failed!\n{}", pob_update::manifest_unavailable("Response code: 403"))));
    assert!(checker.available.is_none());

    checker.start(&ctx, || Box::new(FakeGitHub::serving(RELEASES_URL, RELEASES)), false, true, None);
    assert_eq!(wait(&mut checker).as_deref(), Some("Update Available\nVersion 9.0.1 is available\nto download."));
    assert_eq!(checker.available.as_ref().map(|u| u.release.version.as_str()), Some("9.0.1"));
    checker.start(&ctx, || Box::new(FakeGitHub::serving(RELEASES_URL, RELEASES)), false, false, None);
    assert_eq!(wait(&mut checker), None, "the same update is announced once");

    checker.start(&ctx, || Box::new(FakeGitHub::serving(RELEASES_URL, "[]")), false, true, None);
    wait(&mut checker);
    assert!(checker.available.is_none(), "an up-to-date answer clears the offer, as Lua's \"none\" does");
}

/// `controls.checkUpdate` / `controls.applyUpdate` through a check: dev mode hides the check
/// button but not "Update Ready".
#[test]
fn update_button_follows_the_check() {
    let ctx = egui::Context::default();
    let mut checker = UpdateChecker::default();
    let idle = UpdateButton::Check { label: "Check for Update".into(), enabled: true };
    assert_eq!(checker.button(false), idle);
    assert_eq!(checker.button(true), UpdateButton::Hidden);

    let (open, gate) = std::sync::mpsc::channel();
    let mut fake = FakeGitHub::serving(RELEASES_URL, RELEASES);
    fake.gate = Some((RELEASES_URL.to_string(), gate));
    checker.start(&ctx, move || Box::new(fake), false, false, None);
    assert_eq!(checker.button(false), UpdateButton::Check { label: "Checking...".into(), enabled: false });
    open.send(()).unwrap();
    assert!(wait(&mut checker).is_some());
    assert_eq!(checker.button(false), UpdateButton::Ready);
    assert_eq!(checker.button(true), UpdateButton::Ready);
}

pub(super) fn wait(checker: &mut UpdateChecker) -> Option<String> {
    assert!(checker.running());
    let deadline = Instant::now() + Duration::from_secs(20);
    while checker.running() {
        if let Some(toast) = checker.poll() {
            return Some(toast);
        }
        assert!(Instant::now() < deadline, "the check never finished");
        std::thread::sleep(Duration::from_millis(5));
    }
    None
}
