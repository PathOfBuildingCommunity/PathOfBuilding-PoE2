//! The trader window (`Classes/TradeQuery.lua`), opened by the items tab's "Trade for these
//! items" button: per slot, generate a weighted search from the build, run it or a pasted
//! trade URL, compare the listings and import one.
//!
//! The items tab owns a [`TraderWindow`], calls [`TraderWindow::open`] from the button and
//! [`TraderWindow::show`] every frame, and applies the returned [`TraderEvent`]s.

mod host;
mod options;
mod replies;
mod results;
mod row_ui;
mod rows;
#[cfg(test)]
mod spec_queue;
#[cfg(test)]
mod spec_tests;
mod weights;
mod worker;

use std::collections::BTreeMap;

use eframe::egui::{self, Color32, FontId, Ui};
use pob_trade::StatWeight;
use pob_trade::currency::{REFRESH_SECONDS, Rates};
use pob_trade::results::SortMode;

pub use host::TraderHost;
use options::{OptionsOutcome, OptionsPopup, QueryRequest, Remembered};
use rows::{RowState, SlotRow, slot_rows};
use weights::{WeightsOutcome, WeightsPopup};
use worker::{Job, Worker, now};

use super::AppContext;
use crate::build::state::BuildState;
use crate::format::{ColorCode, colored_job};
use crate::settings::Settings;
use crate::widgets::dropdown::Dropdown;

/// `realmIds`: display name and API id.
const REALMS: [(&str, &str); 1] = [("PoE 2", "poe2")];
const TRADE_TYPES: [&str; 5] = ["Instant buyout", "Instant buyout and in person", "In person (online in league)", "In person (online)", "Any (includes offline)"];
const DEFAULT_FETCH_PAGES: usize = 2;
/// `pane_width` with the scroll bar; the height follows the rows up to the screen's.
const PANE_WIDTH: f32 = 910.0;
const LOGIN_TIMEOUT_SECONDS: i64 = 60;
const LOGIN_TIP: &str = "The Trader feature supports two modes of operation depending on the authorization availability.\nYou can click this button to authorize PoB by logging in.\n\nSession Mode\n- Requires authorization on pathofexile.com.\n- You can search, compare, and quickly import items without leaving Path of Building.\n- You can select an item and search it directly.\n- You can generate and perform searches for the private leagues you are participating.\n\nNo Session Mode\n- Doesn't require authorization.\n- You cannot search and compare items in Path of Building.\n- You can generate weighted search URLs but have to visit the trade site and manually import items.\n- You can only generate weighted searches for public leagues. (Generated searches can be modified\non trade site to work on other leagues and realms)";
const SORT_TIP: &str = "Weighted Sum searches will always sort using descending weighted sum\nAdditional post filtering options can be done these include:\nHighest Stat Value - Sort from highest to lowest Stat Value change of equipping item\nHighest Stat Value / Price - Sorts from highest to lowest by estimated Stat Value per currency\nLowest Price - Sorts from lowest to highest price of retrieved items\nHighest Weight - Displays the order retrieved from trade";

/// What the host applies after a frame.
#[derive(Clone, Debug, PartialEq)]
pub enum TraderEvent {
    /// `SetActiveItemSet` from the set dropdown.
    SetActiveItemSet(u32),
    /// "Import Item": add the item, and equip it in `slot_name` when it is shown and valid
    /// there (`"Ring 1"`, `"Jewel 26725"`).
    Import { raw: String, slot_name: Option<String> },
    /// The login button: start the OAuth login the import tab uses.
    Login,
    /// The logout button, or the token was rejected: forget the saved token.
    Logout,
    /// `ValidateAuth` on open: the saved token has expired, so get new ones with its refresh
    /// token, or forget it when that fails.
    RefreshLogin(crate::settings::ApiTokens),
}

pub struct TraderWindow {
    open: bool,
    worker: Option<Worker>,
    pending_jobs: Vec<Job>,
    rows: Vec<SlotRow>,
    states: Vec<RowState>,
    weights: Vec<StatWeight>,
    trade_type: usize,
    fetch_pages: String,
    sort: SortMode,
    realm: usize,
    leagues: BTreeMap<String, Vec<String>>,
    league: Option<String>,
    rates: BTreeMap<String, BTreeMap<String, Rates>>,
    rates_fetched: BTreeMap<String, i64>,
    notice: String,
    rate_limited_until: Option<i64>,
    login_clicked: Option<i64>,
    remembered: Remembered,
    options_popup: Option<OptionsPopup>,
    weights_popup: Option<WeightsPopup>,
    generating: Option<replies::Generating>,
    /// The search waiting for the mod table to be rebuilt.
    awaiting_mods: Option<QueryRequest>,
    /// The build revision and weights the listings were evaluated with.
    evaluated: Option<(u64, Vec<StatWeight>)>,
    calc: Option<(u64, pob_trade::generator::BuildCalc)>,
    events: Vec<TraderEvent>,
}

impl Default for TraderWindow {
    fn default() -> Self {
        Self::new()
    }
}

impl TraderWindow {
    pub fn new() -> Self {
        Self {
            open: false,
            worker: None,
            pending_jobs: Vec::new(),
            rows: Vec::new(),
            states: Vec::new(),
            weights: Vec::new(),
            trade_type: 0,
            fetch_pages: DEFAULT_FETCH_PAGES.to_string(),
            sort: SortMode::StatValue,
            realm: 0,
            leagues: BTreeMap::new(),
            league: None,
            rates: BTreeMap::new(),
            rates_fetched: BTreeMap::new(),
            notice: String::new(),
            rate_limited_until: None,
            login_clicked: None,
            remembered: Remembered::default(),
            options_popup: None,
            weights_popup: None,
            generating: None,
            awaiting_mods: None,
            evaluated: None,
            calc: None,
            events: Vec::new(),
        }
    }

    /// `TradeQuery:PriceItem`: lists the build's slots and refreshes leagues, currency
    /// rates and the login check.
    pub fn open(&mut self, build: &BuildState, settings: &Settings) {
        self.open = true;
        self.rows = slot_rows(build);
        self.states.resize_with(self.rows.len(), RowState::default);
        self.prefill_urls(build);
        self.weights = weights::from_doc(&build.doc.items.trade_search_weights);
        let realm = self.realm_id().to_string();
        if !self.leagues.contains_key(&realm) {
            self.pending_jobs.push(Job::Leagues { realm: realm.clone() });
        }
        match settings.api_tokens() {
            Some(tokens) if tokens.expiry < now() => self.events.push(TraderEvent::RefreshLogin(tokens)),
            Some(_) => self.pending_jobs.push(Job::CheckAuth),
            None => {}
        }
        self.pull_rates(&realm);
    }

    pub fn close(&mut self) {
        self.open = false;
        self.options_popup = None;
        self.weights_popup = None;
    }

    /// Draws the window and its popups; returns what the host must apply.
    pub fn show(&mut self, ctx: &egui::Context, app: &AppContext, build: &mut BuildState, host: &dyn TraderHost) -> Vec<TraderEvent> {
        if !self.open {
            return Vec::new();
        }
        if self.worker.is_none() {
            match Worker::spawn(ctx) {
                Ok(w) => self.worker = Some(w),
                Err(e) => self.notice = format!("Error: {e}"),
            }
        }
        let token = token(app.settings);
        self.flush_jobs(&token);
        self.handle_replies(build, host);
        self.step_generator(ctx, &token);
        self.refresh_evaluations(build);

        let max_height = ctx.content_rect().height() - 60.0;
        crate::widgets::popup::modal(ctx, "Trader", |ui| {
            ui.set_width(PANE_WIDTH - 20.0);
            ui.set_max_height(max_height);
            self.header(ui, build, &token);
            ui.separator();
            self.row_list(ui, build, app.settings, host, &token);
            ui.separator();
            self.footer(ui);
            if crate::widgets::popup::escape(ui) {
                self.close();
            }
        });
        self.popups(ctx, build, app.settings.default_item_affix_quality);
        if self.rate_limited_until.is_some() || self.login_clicked.is_some() || self.generating.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
        std::mem::take(&mut self.events)
    }

    fn realm_id(&self) -> &'static str {
        REALMS[self.realm].1
    }

    fn rates_for_league(&self) -> Option<&Rates> {
        self.rates.get(self.realm_id())?.get(self.league.as_deref()?)
    }

    fn max_fetch(&self) -> usize {
        10 * self.fetch_pages.parse::<usize>().unwrap_or(DEFAULT_FETCH_PAGES).clamp(1, 10)
    }

    /// `PullCXData`, at most once an hour per realm after a successful fetch; a failed one
    /// is retried the next time the window opens.
    fn pull_rates(&mut self, realm: &str) {
        if realm.is_empty() || self.rates_fetched.get(realm).is_some_and(|t| now() - t < REFRESH_SECONDS) {
            return;
        }
        self.pending_jobs.push(Job::Rates { realm: realm.to_string() });
    }

    fn flush_jobs(&mut self, token: &Option<String>) {
        let Some(worker) = &self.worker else { return };
        for job in self.pending_jobs.drain(..) {
            worker.send(token.clone(), job);
        }
    }

    /// The saved trade URLs of the active item set's slots and sockets.
    fn prefill_urls(&mut self, build: &BuildState) {
        let Some(set) = build.doc.items.active_item_set() else { return };
        for (row, state) in self.rows.iter().zip(&mut self.states) {
            if !state.url.is_empty() {
                continue;
            }
            let saved = set.entries.iter().find_map(|e| match e {
                pob_build::sections::ItemSetEntry::Slot(s) if Some(&s.name) == row.slot_name.as_ref() => Some(s.pb_url.clone()),
                pob_build::sections::ItemSetEntry::SocketUrl(s) if row.special.is_none() && s.node_id.map(|n| n as u32) == row.jewel_node => Some(s.pb_url.clone()),
                _ => None,
            });
            state.url = saved.unwrap_or_default();
        }
    }

    /// `SetNotice`: errors in red, empty searches in orange.
    fn set_notice(&mut self, message: impl Into<String>) {
        let message = message.into();
        self.notice = if message.contains("No Matching Results") {
            format!("{}{message}", ColorCode::Warning.escape())
        } else if message.contains("Error") {
            format!("{}{message}", ColorCode::Negative.escape())
        } else {
            message
        };
    }

    fn header(&mut self, ui: &mut Ui, build: &BuildState, token: &Option<String>) {
        egui::Grid::new("trader_header").num_columns(4).spacing([8.0, 4.0]).show(ui, |ui| {
            self.item_set_select(ui, build);
            ui.horizontal(|ui| {
                ui.label("Realm:");
                ui.add_enabled_ui(REALMS.len() > 1, |ui| {
                    let labels: Vec<&str> = REALMS.iter().map(|(name, _)| *name).collect();
                    Dropdown::new("trader_realm").width(150.0).show_index(ui, &mut self.realm, &labels);
                });
            });
            ui.label("");
            ui.horizontal(|ui| {
                let edit = ui.add(crate::widgets::edit::Edit::number(&mut self.fetch_pages, crate::widgets::edit::Filter::Digits).width(150.0).limit(3).prompt("Fetch Pages"));
                if edit.lost_focus() {
                    self.fetch_pages = (self.max_fetch() / 10).to_string();
                }
                edit.on_hover_text("Specify maximum number of item pages to retrieve per search from PoE Trade.\nEach page fetches up to 10 items.\nAcceptable Range is: 1 to 10");
            });
            ui.end_row();

            self.login_button(ui, token);
            self.league_select(ui);
            ui.horizontal(|ui| {
                ui.label("Sort By:");
                let labels = SortMode::ALL.map(SortMode::label);
                let selected = SortMode::ALL.iter().position(|m| *m == self.sort);
                let chosen = Dropdown::new("trader_sort").width(170.0).show(ui, selected, &labels).chosen.map(|i| SortMode::ALL[i]);
                if let Some(mode) = chosen.filter(|m| *m != self.sort) {
                    self.sort = mode;
                    self.resort_all();
                }
            })
            .response
            .on_hover_text(SORT_TIP);
            let lines: Vec<String> = self.weights.iter().map(|w| format!("{}: {:.2}", w.label, w.weight_mult)).collect();
            let adjust = ui.button("Adjust search weights").on_hover_text(format!(
                "Sorts the weights by the stats selected multiplied by a value\nCurrently sorting by:\n{}",
                lines.join("\n")
            ));
            if adjust.clicked() {
                self.weights_popup = Some(WeightsPopup::new(&self.weights, Vec::new()));
            }
            ui.end_row();

            Dropdown::new("trader_trade_type").width(188.0).show_index(ui, &mut self.trade_type, &TRADE_TYPES);
            ui.end_row();
        });
    }

    fn item_set_select(&mut self, ui: &mut Ui, build: &BuildState) {
        let items = &build.doc.items;
        let title = |id: &u32| items.item_sets.get(id).map_or("Default".to_string(), |s| if s.title.is_empty() { "Default".into() } else { s.title.clone() });
        let titles: Vec<String> = items.item_set_order.iter().map(title).collect();
        let selected = items.item_set_order.iter().position(|id| *id == items.active_item_set_id);
        ui.add_enabled_ui(items.item_set_order.len() > 1, |ui| {
            let chosen = Dropdown::new("trader_item_set").width(188.0).fit_entries().show(ui, selected, &titles).chosen.map(|i| items.item_set_order[i]);
            if let Some(id) = chosen.filter(|id| *id != items.active_item_set_id) {
                self.events.push(TraderEvent::SetActiveItemSet(id));
            }
        });
    }

    fn login_button(&mut self, ui: &mut Ui, token: &Option<String>) {
        let label = if token.is_some() {
            self.login_clicked = None;
            "Authenticated".to_string()
        } else {
            match self.login_clicked.map(|t| (t + LOGIN_TIMEOUT_SECONDS - now()).max(0)) {
                Some(left) if left > 0 => oauth_login_status(left),
                _ => {
                    self.login_clicked = None;
                    format!("{}Not authenticated", ColorCode::Warning.escape())
                }
            }
        };
        let button = egui::Button::new(colored_job(&label, FontId::proportional(14.0), Color32::WHITE)).min_size(egui::vec2(188.0, 20.0));
        if !ui.add(button).on_hover_text(LOGIN_TIP).clicked() {
            return;
        }
        if token.is_some() {
            self.events.push(TraderEvent::Logout);
        } else {
            self.login_clicked = Some(now());
            self.events.push(TraderEvent::Login);
        }
    }

    fn league_select(&mut self, ui: &mut Ui) {
        let leagues = self.leagues.get(self.realm_id()).cloned().unwrap_or_default();
        ui.horizontal(|ui| {
            ui.label("League:");
            ui.add_enabled_ui(leagues.len() > 1, |ui| {
                let selected = leagues.iter().position(|l| self.league.as_ref() == Some(l));
                let output = Dropdown::new("trader_league").width(150.0).selected_text(self.league.clone().unwrap_or_default()).show(ui, selected, &leagues);
                if let Some(i) = output.chosen {
                    self.league = Some(leagues[i].clone());
                }
            });
        });
    }

    fn footer(&mut self, ui: &mut Ui) {
        let prices: Vec<(String, f64)> = self
            .states
            .iter()
            .filter_map(|s| s.selected_listing())
            .filter_map(|l| Some((l.trade.currency.clone()?, l.trade.amount?)))
            .collect();
        let total = pob_trade::currency::total_price_string(&prices, self.rates_for_league());
        ui.vertical_centered(|ui| ui.label(format!("Total Price: {total}")));
        if let Some(until) = self.rate_limited_until {
            let left = until - now();
            if left <= 0 {
                self.rate_limited_until = None;
                self.notice.clear();
            } else {
                self.notice = format!("{}Rate limited. Retrying after {left} seconds...", ColorCode::Warning.escape());
            }
        }
        ui.horizontal(|ui| {
            if ui.button("Done").clicked() {
                self.close();
            }
            ui.label(colored_job(&self.notice, FontId::proportional(14.0), Color32::WHITE));
        });
    }

    fn popups(&mut self, ctx: &egui::Context, build: &mut BuildState, affix_quality: f64) {
        if let Some(popup) = &mut self.options_popup {
            let (outcome, remembered) = popup.show(ctx, &self.weights, self.trade_type + 1, affix_quality);
            match outcome {
                OptionsOutcome::Open => {}
                OptionsOutcome::Cancel => self.options_popup = None,
                OptionsOutcome::Execute(request) => {
                    self.remembered = remembered;
                    self.options_popup = None;
                    self.request_query(build, request);
                }
            }
        }
        let Some(popup) = &mut self.weights_popup else { return };
        match popup.show(ctx, &self.weights) {
            WeightsOutcome::Open => {}
            WeightsOutcome::Save(list) => {
                self.weights_popup = None;
                self.weights = list;
                build.doc.items.trade_search_weights = weights::to_doc(&self.weights);
                build.unsaved = true;
                self.evaluated = None;
            }
            WeightsOutcome::Cancel(list) => {
                self.weights_popup = None;
                self.weights = list;
            }
            WeightsOutcome::Reset(previous) => {
                self.weights = pob_trade::stats::default_weights();
                self.weights_popup = Some(WeightsPopup::new(&self.weights, previous));
            }
        }
    }
}

/// The saved OAuth token (`main.api.authToken`), unless it has expired.
fn token(settings: &Settings) -> Option<String> {
    settings.api_tokens().filter(|t| t.expiry >= now()).map(|t| t.access)
}

/// `FormatOAuthLoginStatus`: the login button while the copied URL waits for the browser.
fn oauth_login_status(seconds_left: i64) -> String {
    format!("URL copied - Login ({seconds_left})")
}
