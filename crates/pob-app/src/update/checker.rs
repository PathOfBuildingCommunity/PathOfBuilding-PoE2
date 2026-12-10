//! `launch.updateCheckRunning`, `updateProgress` and `updateAvailable`: the check on a
//! worker thread, its toasts (`main:OnFrame`) and the main box's update button.

use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui;
use pob_trade::transport::Connection;
use pob_update::{Fetch, Staged};

use super::http::{HttpFetch, Unusable};
use super::{Install, Outcome, Update, check};

/// `OnFrame` checks again after 12 hours open.
const RECHECK_AFTER: Duration = Duration::from_secs(12 * 60 * 60);

/// `launch.updateProgress` when a check starts.
const CHECKING: &str = "Checking...";

#[derive(Default)]
pub struct UpdateChecker {
    pending: Option<Pending>,
    progress: Arc<Mutex<String>>,
    pub available: Option<Update>,
    available_shown: bool,
    last_check: Option<Instant>,
}

struct Pending {
    reply: Receiver<Outcome>,
    background: bool,
}

/// `controls.applyUpdate` and `controls.checkUpdate`, which share one spot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateButton {
    /// "Update Ready": opens the update popup.
    Ready,
    /// "Check for Update", or the progress while a check runs, disabled.
    Check { label: String, enabled: bool },
    /// Dev mode has no check button.
    Hidden,
}

impl UpdateChecker {
    pub fn running(&self) -> bool {
        self.pending.is_some()
    }

    /// Whether the periodic background check is due.
    pub fn due(&self) -> bool {
        self.last_check.is_none_or(|t| t.elapsed() >= RECHECK_AFTER)
    }

    pub fn button(&self, dev: bool) -> UpdateButton {
        if self.available.is_some() {
            return UpdateButton::Ready;
        }
        if dev {
            return UpdateButton::Hidden;
        }
        match self.running() {
            true => UpdateButton::Check { label: self.progress.lock().map(|p| p.clone()).unwrap_or_default(), enabled: false },
            false => UpdateButton::Check { label: "Check for Update".into(), enabled: true },
        }
    }

    /// The downloaded update the popup's "Update" applies.
    pub fn staged(&self) -> Option<&Staged> {
        self.available.as_ref()?.staged.as_ref()
    }

    /// `CheckForUpdate` over HTTP with the options' connection settings.
    pub fn start_http(&mut self, ctx: &egui::Context, connection: Connection, include_prereleases: bool, background: bool, install: Option<Install>) {
        let fetch = move || -> Box<dyn Fetch> {
            match HttpFetch::new(&connection) {
                Ok(fetch) => Box::new(fetch),
                Err(e) => Box::new(Unusable(format!("{e:#}"))),
            }
        };
        self.start(ctx, fetch, include_prereleases, background, install);
    }

    /// Runs a check on a worker thread unless one is running or an update is staged, which
    /// stays until it is applied: checking again would rewrite the folder it is applied from.
    /// A background check that finds nothing stays silent.
    pub fn start<F>(&mut self, ctx: &egui::Context, fetch: F, include_prereleases: bool, background: bool, install: Option<Install>)
    where
        F: FnOnce() -> Box<dyn Fetch> + Send + 'static,
    {
        if self.running() || self.staged().is_some() {
            return;
        }
        self.last_check = Some(Instant::now());
        set_progress(&self.progress, CHECKING.into());
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        let progress = self.progress.clone();
        std::thread::spawn(move || {
            let mut fetch = fetch();
            let mut report = |text: String| {
                set_progress(&progress, text);
                ctx.request_repaint();
            };
            let outcome = check(fetch.as_mut(), crate::main_bar::APP_VERSION, include_prereleases, install.as_ref(), &mut report);
            let _ = tx.send(outcome);
            ctx.request_repaint();
        });
        self.pending = Some(Pending { reply: rx, background });
    }

    /// Takes a finished check's result; returns the toast it shows.
    pub fn poll(&mut self) -> Option<String> {
        let pending = self.pending.as_ref()?;
        let outcome = match pending.reply.try_recv() {
            Ok(outcome) => outcome,
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(mpsc::TryRecvError::Disconnected) => Outcome::Failed("The update check stopped unexpectedly".into()),
        };
        let background = self.pending.take().is_some_and(|p| p.background);
        self.finish(outcome, background)
    }

    fn finish(&mut self, outcome: Outcome, background: bool) -> Option<String> {
        match outcome {
            Outcome::Failed(error) => Some(format!("Update check failed!\n{error}")),
            Outcome::UpToDate => {
                self.available = None;
                (!background).then(|| "No update available\nYou are running the latest version.".to_string())
            }
            Outcome::Available(update) => {
                let first = !self.available_shown || self.available.as_ref().is_none_or(|u| u.release.version != update.release.version);
                let toast = match &update.staged {
                    Some(_) => "Update Available\nAn update has been downloaded and is ready\nto be applied.".to_string(),
                    None => format!("Update Available\nVersion {} is available\nto download.", update.release.version),
                };
                self.available = Some(update);
                self.available_shown = true;
                first.then_some(toast)
            }
        }
    }
}

fn set_progress(progress: &Mutex<String>, text: String) {
    if let Ok(mut current) = progress.lock() {
        *current = text;
    }
}
