//! Busted spec ports: `spec/System/TestTradeQueryCurrency_spec.lua` and
//! `spec/System/TestTradeQuery_spec.lua`.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use eframe::egui::{self, Pos2, RawInput, Rect, pos2};
use pob_items::Item;
use pob_trade::currency::{REFRESH_SECONDS, STATIC_URL};
use pob_trade::results::{Evaluation, SortMode};
use pob_trade::transport::{HttpRequest, HttpResponse, SystemClock, Transport};
use pob_trade::{TradeItem, TradeRequests};

use super::rows::{Listing, RowState, SlotRow};
use super::worker::{self, Reply};
use super::{Job, TraderHost, TraderWindow, now, oauth_login_status};
use crate::build::state::BuildState;
use crate::settings::Settings;
use crate::tabs::items::tooltip::Tooltip;

const SCREEN: Rect = Rect { min: Pos2::ZERO, max: pos2(1920.0, 1080.0) };
const LOGIN_BUTTON_WIDTH: f32 = 188.0;

#[test]
fn applies_the_stat_value_fallback_when_currency_rates_are_missing() {
    let mut window = TraderWindow::new();
    window.sort = SortMode::Price;
    window.states.push(RowState { results: Some(vec![listing(2.0, 5.0), listing(1.0, 1.0)]), selected: 1, ..Default::default() });

    window.resort_all();

    assert_eq!(window.states[0].order, [0, 1], "sorted by stat value, not by price");
    assert_eq!(window.states[0].selected, 0);
    assert!(window.notice.contains("Falling back to Stat Value sort"), "{}", window.notice);
}

#[test]
fn pull_cx_data_fetches_currency_exchange_data_without_authentication() {
    let sent = Arc::new(Mutex::new(Vec::new()));
    let mut requests = TradeRequests::new(Box::new(Recorder(sent.clone())), Box::new(SystemClock));
    requests.token = Some("access-token".into());

    let reply = worker::run(&mut requests, Job::Rates { realm: "poe2".into() });

    assert!(matches!(reply, Reply::Rates { ref realm, .. } if realm == "poe2"));
    let sent = sent.lock().unwrap();
    assert_eq!(sent.len(), 2, "{sent:?}");
    assert_eq!(sent[0].url, STATIC_URL);
    assert!(pob_lua_pattern::matches(&sent[1].url, "^https://web%.poecdn%.com/api/currency%-exchange/poe2/%d+$").is_some(), "{}", sent[1].url);
    assert!(sent.iter().all(|r| r.headers.is_empty() && r.body.is_none()), "{sent:?}");
}

#[test]
fn pull_cx_data_waits_until_a_realm_is_selected() {
    let mut window = TraderWindow::new();

    window.pull_rates("");

    assert!(window.pending_jobs.is_empty());
}

#[test]
fn pull_cx_data_does_not_refetch_within_the_rate_limit_window() {
    let mut window = TraderWindow::new();
    window.rates_fetched.insert("poe2".into(), now());

    window.pull_rates("poe2");
    assert!(window.pending_jobs.is_empty());

    window.rates_fetched.insert("poe2".into(), now() - REFRESH_SECONDS);
    window.pull_rates("poe2");
    assert!(matches!(window.pending_jobs.as_slice(), [Job::Rates { realm }] if realm == "poe2"));
}

#[test]
fn fits_the_oauth_clipboard_status_inside_the_login_button() {
    assert_eq!(oauth_login_status(60), "URL copied - Login (60)");

    let mut window = TraderWindow::new();
    window.login_clicked = Some(now());
    let ctx = egui::Context::default();
    let mut width = 0.0;
    let input = RawInput { screen_rect: Some(SCREEN), ..Default::default() };
    ctx.run_ui(input, |ui| width = ui.scope(|ui| window.login_button(ui, &None)).response.rect.width()).drop_without_applying_deltas();

    assert!(window.login_clicked.is_some(), "the button shows the countdown");
    assert_eq!(width, LOGIN_BUTTON_WIDTH, "the status does not widen the button");
}

/// `result dropdown tooltipFunc > returns early when sortedResultTbl[row_idx] is missing`:
/// a row without results has no result dropdown, so no listing tooltip is built.
#[test]
fn result_tooltips_skip_a_row_without_results() {
    let build = BuildState::new_build(None, 0.0).expect("new build");
    let mut window = ring_row_window(RowState::default());
    let host = CountingHost::default();
    draw_rows(&mut window, &build, &host);
    assert_eq!(host.tooltips.get(), 0);
}

/// `result dropdown tooltipFunc > returns early when the backing result entry has been
/// cleared`: emptied results reset the row, so no stale entry is left to describe.
#[test]
fn result_tooltips_skip_a_cleared_result_entry() {
    let build = BuildState::new_build(None, 0.0).expect("new build");
    let mut window = ring_row_window(RowState { results: Some(vec![listing(1.0, 1.0)]), order: vec![0], ..Default::default() });
    let host = CountingHost::default();
    window.results_arrived(&build, &host, 0, Ok(Vec::new()), None, false);
    assert!(window.states[0].results.is_none());
    assert!(window.states[0].order.is_empty());
    draw_rows(&mut window, &build, &host);
    assert_eq!(host.tooltips.get(), 0);
}

fn ring_row_window(state: RowState) -> TraderWindow {
    let mut window = TraderWindow::new();
    window.rows = vec![SlotRow { label: "Ring 1".into(), slot_name: Some("Ring 1".into()), special: None, jewel_node: None }];
    window.states = vec![state];
    window
}

fn draw_rows(window: &mut TraderWindow, build: &BuildState, host: &dyn TraderHost) {
    let ctx = egui::Context::default();
    let settings = Settings::default();
    let input = RawInput { screen_rect: Some(SCREEN), ..Default::default() };
    ctx.run_ui(input, |ui| window.row_list(ui, build, &settings, host, &None)).drop_without_applying_deltas();
}

/// Accepts every item and counts the listing tooltips asked for.
#[derive(Default)]
struct CountingHost {
    tooltips: Cell<usize>,
}

impl TraderHost for CountingHost {
    fn is_item_valid_for_slot(&self, _: &BuildState, _: &Item, _: &str) -> bool {
        true
    }

    fn copy_anoints_and_augments(&self, _: &BuildState, _: &mut Item, _: &str) {}

    fn remove_augments(&self, _: &BuildState, _: &mut Item) {}

    fn item_tooltip(&self, _: &BuildState, _: &str, _: Option<&str>, _: bool) -> Option<Rc<Tooltip>> {
        self.tooltips.set(self.tooltips.get() + 1);
        None
    }
}

fn listing(weight: f64, chaos: f64) -> Listing {
    let trade = TradeItem { currency: Some("chaos".into()), amount: Some(chaos), ..Default::default() };
    Listing { trade, name: String::new(), rarity: String::new(), evaluation: Some(Evaluation { weight, details: Vec::new() }) }
}

/// Answers every request with an empty market and keeps what was sent.
struct Recorder(Arc<Mutex<Vec<HttpRequest>>>);

impl Transport for Recorder {
    fn send(&mut self, request: &HttpRequest) -> HttpResponse {
        self.0.lock().unwrap().push(request.clone());
        let body = if request.url == STATIC_URL { r#"{"result":[]}"# } else { r#"{"markets":[]}"# };
        HttpResponse { header: "HTTP/1.1 200 OK".into(), body: body.into(), error: None }
    }
}
