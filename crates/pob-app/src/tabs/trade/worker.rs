//! The trade requests on a worker thread (`TradeQueryRequests:ProcessQueue`): jobs run one
//! at a time in the order they were sent, waiting for the rate limiter in between.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use eframe::egui::Context;
use pob_trade::currency::{Rates, STATIC_URL, cx_url, process_cx};
use pob_trade::data::currency_names;
use pob_trade::requests::Notice;
use pob_trade::transport::{HttpTransport, SystemClock};
use pob_trade::{TradeItem, TradeRequests};

/// Finds nothing, so it only checks that the token may search.
const AUTH_CHECK_QUERY: &str = r#"{"query":{"status":{"option":"online"},"stats":[{"type":"and","filters":[]}]},"sort":{"price":"asc"}}"#;

pub enum Job {
    Leagues { realm: String },
    Rates { realm: String },
    CheckAuth,
    /// A generated weighted search, widened until enough items match.
    Search { row: usize, realm: String, league: String, query: String, fetch: usize },
    /// A pasted trade site URL.
    SearchUrl { row: usize, url: String, fetch: usize },
    /// `InitMods`: downloads the trade stats and rebuilds the mod table when there is none.
    InitMods,
}

pub enum Reply {
    Leagues { realm: String, leagues: Vec<String>, error: Option<String> },
    /// `fetched_at` is when the request started (`result.timestamp = now`).
    Rates { realm: String, result: Result<BTreeMap<String, Rates>, String>, fetched_at: i64 },
    AuthChecked { error: Option<String> },
    Results { row: usize, result: Result<Vec<TradeItem>, String>, query: Option<String>, from_url: bool },
    QueryId { row: usize, id: String },
    ModsReady(Result<(), String>),
    RateLimited { until: i64 },
    AuthInvalid,
}

pub struct Worker {
    jobs: Sender<(Option<String>, Job)>,
    replies: Receiver<Reply>,
    cancel: Arc<AtomicBool>,
}

impl Worker {
    pub fn spawn(ctx: &Context) -> anyhow::Result<Self> {
        let (jobs, job_rx) = channel::<(Option<String>, Job)>();
        let (reply_tx, replies) = channel();
        let mut requests = TradeRequests::new(Box::new(HttpTransport::new()?), Box::new(SystemClock));
        let cancel = requests.cancel_flag();
        let current_row = Arc::new(AtomicUsize::new(0));
        let notices = reply_tx.clone();
        let row = current_row.clone();
        let repaint = ctx.clone();
        requests.on_notice(move |notice| {
            let reply = match notice {
                Notice::RateLimited(seconds) => Reply::RateLimited { until: now() + seconds },
                Notice::QueryId(id) => Reply::QueryId { row: row.load(Ordering::SeqCst), id },
                Notice::AuthInvalid => Reply::AuthInvalid,
            };
            let _ = notices.send(reply);
            repaint.request_repaint();
        });
        let ctx = ctx.clone();
        std::thread::spawn(move || process_queue(&mut requests, &job_rx, &reply_tx, &current_row, || ctx.request_repaint()));
        Ok(Self { jobs, replies, cancel })
    }

    pub fn send(&self, token: Option<String>, job: Job) {
        let _ = self.jobs.send((token, job));
    }

    pub fn poll(&self) -> Vec<Reply> {
        self.replies.try_iter().collect()
    }
}

impl Drop for Worker {
    /// Stops a request waiting on the rate limiter; the thread ends with the job queue.
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::SeqCst);
    }
}

/// `ProcessQueue`: runs each queued job in order until the queue closes or nobody reads the
/// replies.
pub(super) fn process_queue(requests: &mut TradeRequests, jobs: &Receiver<(Option<String>, Job)>, replies: &Sender<Reply>, current_row: &AtomicUsize, repaint: impl Fn()) {
    for (token, job) in jobs {
        requests.token = token;
        if let Job::Search { row, .. } | Job::SearchUrl { row, .. } = &job {
            current_row.store(*row, Ordering::SeqCst);
        }
        if replies.send(run(requests, job)).is_err() {
            return;
        }
        repaint();
    }
}

pub(super) fn run(requests: &mut TradeRequests, job: Job) -> Reply {
    match job {
        Job::Leagues { realm } => {
            let (leagues, error) = requests.fetch_leagues(&realm);
            Reply::Leagues { realm, leagues, error }
        }
        Job::Rates { realm } => {
            let fetched_at = now();
            let result = fetch_rates(requests, &realm);
            Reply::Rates { realm, result, fetched_at }
        }
        Job::CheckAuth => {
            let error = requests.perform_search(Some("poe2"), "Standard", AUTH_CHECK_QUERY).err().map(|(_, e)| e);
            Reply::AuthChecked { error }
        }
        Job::Search { row, realm, league, query, fetch } => {
            requests.max_fetch_per_search = fetch;
            let (result, query) = requests.search_with_query_weight_adjusted(Some(&realm), &league, &query);
            Reply::Results { row, result, query: Some(query), from_url: false }
        }
        Job::SearchUrl { row, url, fetch } => {
            requests.max_fetch_per_search = fetch;
            let (result, query) = requests.search_with_url(&url);
            Reply::Results { row, result, query, from_url: true }
        }
        Job::InitMods => Reply::ModsReady(init_mods(requests).map_err(|e| format!("{e:#}"))),
    }
}

fn init_mods(requests: &mut TradeRequests) -> anyhow::Result<()> {
    let dir = pob_trade::data::user_data_dir().ok_or_else(|| anyhow::anyhow!("no user data folder"))?;
    pob_trade::init_mods::init_mods(requests.transport(), dir, false)
}

/// `PullCXData`: the static trade data names the currencies the exchange prices.
fn fetch_rates(requests: &mut TradeRequests, realm: &str) -> Result<BTreeMap<String, Rates>, String> {
    let static_body = requests.get(STATIC_URL).map_err(|e| format!("CX error: {e}"))?;
    let cx_body = requests.get(&cx_url(realm, now())).map_err(|e| format!("CX error: {e}"))?;
    process_cx(&static_body, &cx_body, currency_names())
}

pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}
