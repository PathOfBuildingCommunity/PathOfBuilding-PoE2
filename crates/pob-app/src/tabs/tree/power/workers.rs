//! Node power calculations on worker threads. The calculation objects are single-threaded, so
//! each worker loads its own copy of the build from its XML and runs the calculations it takes
//! from a shared queue; the outputs go back by task index, to be used in the Lua order.

use std::rc::Rc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use pob_build::BuildDocument;
use pob_calc::calcs::MiscCalculator;
use pob_calc::model::Override;
use pob_core::Table;
use pob_tree::{NodeId, PassiveSpec, SpecNode};

use super::builder::{add_nodes, calculator, remove_nodes};
use super::stats::PowerStat;
use crate::build::state::{BuildState, guarded, snapshot};

const MAX_WORKERS: usize = 8;
/// Below this many calculations the workers' build loading costs more than it saves.
const MIN_TASKS: usize = 24;

/// A calculation by node ids, rebuilt as an override on each worker's own build.
#[derive(Clone, Debug)]
pub(super) enum Task {
    Add(Vec<NodeId>),
    Remove(Vec<NodeId>),
    /// A cluster notable: a tree node outside the spec.
    Cluster(NodeId),
}

impl Task {
    pub(super) fn to_override(&self, spec: &PassiveSpec) -> Override {
        match self {
            Task::Add(ids) => add_nodes(spec, ids),
            Task::Remove(ids) => remove_nodes(ids),
            Task::Cluster(id) => {
                let add_nodes = spec.tree.nodes.get(id).map(|n| vec![Rc::new(SpecNode::new(n.clone()))]).unwrap_or_default();
                Override { add_nodes, ..Default::default() }
            }
        }
    }
}

/// `None` when a worker could not load the build or its calculation failed: the task is then
/// calculated on the calling thread.
pub(super) type TaskOutput = Option<Table>;

pub(super) struct Workers {
    tasks: Sender<(usize, Task)>,
    outputs: Receiver<(usize, TaskOutput)>,
}

impl Workers {
    /// Starts workers on the build `xml` for `task_count` calculations, or `None` when too few
    /// to be worth it. Dropping the result stops them.
    pub(super) fn start(xml: &str, stat: Option<&PowerStat>, task_count: usize) -> Option<Self> {
        let count = worker_count(task_count);
        if count == 0 {
            return None;
        }
        let (tasks, task_rx) = mpsc::channel::<(usize, Task)>();
        let (output_tx, outputs) = mpsc::channel();
        let task_rx = Arc::new(Mutex::new(task_rx));
        for _ in 0..count {
            let (xml, stat, task_rx, output_tx) = (xml.to_string(), stat.cloned(), task_rx.clone(), output_tx.clone());
            thread::Builder::new()
                .name("node power".into())
                .spawn(move || run_worker(&xml, stat.as_ref(), &task_rx, &output_tx))
                .ok()?;
        }
        Some(Self { tasks, outputs })
    }

    pub(super) fn submit(&self, index: usize, task: Task) {
        // A failed send means every worker is gone, which `receive` reports.
        let _ = self.tasks.send((index, task));
    }

    /// The outputs finished so far, waiting up to `wait` for the first one; `None` once every
    /// worker has stopped, so the remaining tasks will never finish.
    pub(super) fn receive(&self, wait: Duration) -> Option<Vec<(usize, TaskOutput)>> {
        let mut done = match self.outputs.recv_timeout(wait) {
            Ok(first) => vec![first],
            Err(RecvTimeoutError::Timeout) => return Some(Vec::new()),
            Err(RecvTimeoutError::Disconnected) => return None,
        };
        done.extend(self.outputs.try_iter());
        Some(done)
    }
}

fn worker_count(task_count: usize) -> usize {
    if task_count < MIN_TASKS {
        return 0;
    }
    let cores = thread::available_parallelism().map_or(1, |n| n.get());
    (cores.saturating_sub(1)).min(MAX_WORKERS).min(task_count / MIN_TASKS).max(usize::from(cores > 1))
}

fn run_worker(xml: &str, stat: Option<&PowerStat>, tasks: &Mutex<Receiver<(usize, Task)>>, outputs: &Sender<(usize, TaskOutput)>) {
    let mut state = BuildDocument::load(xml).ok().and_then(|doc| BuildState::from_doc(doc, None, String::new(), String::new()).ok());
    // Only the calculator below is used; the main pass environment would hold its memory.
    if let Some(state) = &mut state {
        state.env = None;
    }
    let calc = state.as_ref().and_then(|state| {
        let misc = guarded(|| MiscCalculator::new(&state.calc)).ok()?;
        let base = snapshot(&misc.base_output.borrow());
        Some(calculator(misc, stat, &base))
    });
    loop {
        let next = tasks.lock().map_err(|_| ()).and_then(|rx| rx.recv().map_err(|_| ()));
        let Ok((index, task)) = next else { return };
        let output = state.as_ref().zip(calc.as_ref()).map(|(state, calc)| {
            let over = task.to_override(&state.spec());
            calc(&over)
        });
        if outputs.send((index, output)).is_err() {
            return;
        }
    }
}
