//! Running a search: the generator stepped each frame (`TradeQueryGenerator:OnFrame`), its
//! query handed to the worker or turned into a URL (`requestQueryHandler`), and the worker's
//! replies.

use std::time::Duration;

use eframe::egui;
use pob_items::ItemContext;
use pob_trade::GeneratorJob;
use pob_trade::generator::{BuildCalc, GeneratedQuery, QuerySlot};
use pob_trade::requests::url::{HOST, b64_gzip_encode, build_url};
use serde_json::json;

use super::options::{Behaviour, QueryRequest};
use super::worker::{Job, Reply};
use super::{TraderEvent, TraderHost, TraderWindow};
use crate::build::state::{BuildState, guarded};
use crate::format::ColorCode;

/// Time the generator may take per frame.
const FRAME_BUDGET: Duration = Duration::from_millis(30);

/// A generator job and what its results need.
pub struct Generating {
    pub row: usize,
    job: GeneratorJob,
    pub behaviours: Behaviours,
}

/// The augment and anoint choices of the search a row's results came from.
#[derive(Clone, Copy, Debug, Default)]
pub struct Behaviours {
    pub augment: Option<Behaviour>,
    pub anoint: Option<Behaviour>,
}

impl TraderWindow {
    /// Starts the generator, after rebuilding the mod table (`InitMods`) when there is none.
    pub(super) fn request_query(&mut self, build: &BuildState, request: QueryRequest) {
        if pob_trade::data::query_mods_available() {
            self.start_generator(build, request);
            return;
        }
        self.awaiting_mods = Some(request);
        self.pending_jobs.push(Job::InitMods);
        self.set_notice("Downloading the trade site stats...");
    }

    /// `StartQuery`.
    fn start_generator(&mut self, build: &BuildState, request: QueryRequest) {
        let Some(row) = self.rows.get_mut(request.row) else { return };
        if row.special.is_some() {
            row.jewel_node = request.jewel_node;
        }
        let slot_name = row.target_slot();
        let calc = BuildCalc::new(&build.calc, ItemContext::new(&pob_engine::parse_item_line));
        let slot = slot_name.map(|name| QuerySlot { item: calc.slot_item(&name), slot_name: name });
        match GeneratorJob::start(Box::new(calc), slot, request.options) {
            Ok(job) => {
                self.states[request.row].generating = true;
                self.generating = Some(Generating { row: request.row, job, behaviours: Behaviours { augment: request.augment, anoint: request.anoint } });
            }
            Err(e) => self.set_notice(format!("{}{e}", ColorCode::Negative.escape())),
        }
    }

    pub(super) fn step_generator(&mut self, ctx: &egui::Context, token: &Option<String>) {
        let Some(generating) = &mut self.generating else { return };
        let done = match guarded(|| generating.job.step(FRAME_BUDGET)) {
            Ok(None) => {
                ctx.request_repaint();
                return;
            }
            Ok(Some(done)) => Ok(done),
            Err(e) => Err(e.to_string()),
        };
        let generating = self.generating.take().expect("checked above");
        self.states[generating.row].generating = false;
        match done {
            Ok(done) => self.query_ready(generating.row, generating.behaviours, done, token),
            Err(e) => self.set_notice(format!("Error: {e}")),
        }
    }

    /// The generator's progress, for the row's button.
    pub(super) fn generator_progress(&self, row: usize) -> Option<(usize, usize)> {
        self.generating.as_ref().filter(|g| g.row == row).map(|g| g.job.progress())
    }

    /// `requestQueryHandler`: without a login the search becomes a trade site link,
    /// otherwise it runs with the weighted sum sorted first.
    fn query_ready(&mut self, row: usize, behaviours: Behaviours, done: GeneratedQuery, token: &Option<String>) {
        if let Some(e) = done.error {
            self.set_notice(format!("{}{e}", ColorCode::Negative.escape()));
            return;
        }
        self.notice.clear();
        let realm = self.realm_id().to_string();
        let league = self.league.clone().unwrap_or_default();
        let state = &mut self.states[row];
        if token.is_none() {
            let encoded = b64_gzip_encode(&done.query.to_string()).unwrap_or_default();
            state.url = format!("{}/{encoded}", build_url(&format!("{HOST}trade2/search"), Some(&realm), &league, None));
            return;
        }
        state.searching = true;
        state.behaviours = behaviours;
        let query = json!({ "query": done.query, "sort": { "statgroup.0": "desc" } }).to_string();
        state.last_query = Some(query.clone());
        self.pending_jobs.push(Job::Search { row, realm, league, query, fetch: self.max_fetch() });
    }

    /// "Price Item": runs the row's pasted URL.
    pub(super) fn search_url(&mut self, row: usize) {
        let state = &mut self.states[row];
        state.searching = true;
        state.behaviours = Behaviours::default();
        let url = state.url.clone();
        self.pending_jobs.push(Job::SearchUrl { row, url, fetch: self.max_fetch() });
    }

    pub(super) fn handle_replies(&mut self, build: &BuildState, host: &dyn TraderHost) {
        let Some(worker) = &self.worker else { return };
        for reply in worker.poll() {
            match reply {
                Reply::Leagues { realm, leagues, error } => {
                    if let Some(e) = error {
                        self.set_notice(format!("Using Fallback Error while fetching league list: {e}"));
                    }
                    let mut sorted: Vec<String> = leagues.iter().filter(|l| *l != "Standard" && *l != "Hardcore").cloned().collect();
                    sorted.extend(["Standard".to_string(), "Hardcore".to_string()]);
                    if realm == self.realm_id() && !self.league.as_ref().is_some_and(|l| sorted.contains(l)) {
                        self.league = sorted.first().cloned();
                    }
                    self.leagues.insert(realm, sorted);
                }
                Reply::Rates { realm, result, fetched_at } => match result {
                    Ok(rates) => {
                        self.rates_fetched.insert(realm.clone(), fetched_at);
                        self.rates.insert(realm, rates);
                    }
                    Err(e) => self.set_notice(format!("Error: {e}")),
                },
                Reply::AuthChecked { error: Some(e) } => {
                    // A 403 is a token with outdated scopes.
                    if e == "Response code: 403" {
                        self.events.push(TraderEvent::Logout);
                        self.set_notice(format!("Error: {e}\nPlease re-authenticate"));
                    } else {
                        self.set_notice(format!("Error: {e}"));
                    }
                }
                Reply::AuthChecked { error: None } => {}
                Reply::QueryId { row, id } => {
                    let league = self.league.clone().unwrap_or_default();
                    let url = build_url(&format!("{HOST}trade2/search"), Some(self.realm_id()), &league, Some(&id));
                    if let Some(state) = self.states.get_mut(row) {
                        state.url = url;
                    }
                }
                Reply::ModsReady(Ok(())) => {
                    self.set_notice("");
                    if let Some(request) = self.awaiting_mods.take() {
                        self.start_generator(build, request);
                    }
                }
                Reply::ModsReady(Err(e)) => {
                    self.awaiting_mods = None;
                    self.set_notice(format!("Error: {e}"));
                }
                Reply::RateLimited { until } => self.rate_limited_until = Some(until),
                Reply::AuthInvalid => {
                    self.events.push(TraderEvent::Logout);
                    self.set_notice("Error: the login has expired. Please log in again.");
                }
                Reply::Results { row, result, query, from_url } => self.results_arrived(build, host, row, result, query, from_url),
            }
        }
    }
}
