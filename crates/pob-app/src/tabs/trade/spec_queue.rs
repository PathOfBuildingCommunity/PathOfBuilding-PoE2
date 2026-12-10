//! `spec/System/TestTradeQueryRequests_spec.lua` `ProcessQueue`: the trade worker's job queue,
//! run against a scripted transport.

use std::collections::VecDeque;
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};

use pob_trade::TradeRequests;
use pob_trade::transport::{HttpRequest, HttpResponse, SystemClock, Transport};

use super::worker::{Job, Reply, process_queue};

#[test]
fn skips_empty_queue() {
    let (replies, sent) = run_queue(Vec::new(), Vec::new());
    assert!(replies.is_empty());
    assert!(sent.is_empty());
}

#[test]
fn processes_search_queue_item() {
    let ok = HttpResponse { header: "HTTP/1.1 200 OK".into(), body: "{}".into(), error: None };
    let (replies, sent) = run_queue(vec![Job::CheckAuth], vec![ok]);
    assert!(matches!(replies.as_slice(), [Reply::AuthChecked { .. }]));
    assert_eq!(sent.len(), 1);
    assert!(sent[0].url.contains("/api/trade2/search/"), "{}", sent[0].url);
}

/// Queues `jobs` and runs the queue until it is empty, returning the replies and the
/// requests sent.
fn run_queue(jobs: Vec<Job>, responses: Vec<HttpResponse>) -> (Vec<Reply>, Vec<HttpRequest>) {
    let script = Script { responses: responses.into(), sent: Arc::default() };
    let sent = script.sent.clone();
    let mut requests = TradeRequests::new(Box::new(script), Box::new(SystemClock));
    let (job_tx, job_rx) = channel();
    for job in jobs {
        job_tx.send((None, job)).unwrap();
    }
    drop(job_tx);
    let (reply_tx, reply_rx) = channel();
    process_queue(&mut requests, &job_rx, &reply_tx, &AtomicUsize::new(0), || {});
    assert!(job_rx.try_recv().is_err(), "the queue is empty");
    let sent = sent.lock().unwrap().clone();
    (reply_rx.try_iter().collect(), sent)
}

struct Script {
    responses: VecDeque<HttpResponse>,
    sent: Arc<Mutex<Vec<HttpRequest>>>,
}

impl Transport for Script {
    fn send(&mut self, request: &HttpRequest) -> HttpResponse {
        self.sent.lock().unwrap().push(request.clone());
        self.responses.pop_front().expect("an unexpected request")
    }
}
