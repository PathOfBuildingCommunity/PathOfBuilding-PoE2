//! Network requests run on a worker thread; the UI polls for the result each frame (the Lua
//! `LaunchSubScript` / `DownloadPage` callbacks).

use std::sync::mpsc::{Receiver, TryRecvError, channel};

use anyhow::{Result, anyhow};
use eframe::egui::Context;

pub struct Task<T> {
    rx: Receiver<Result<T>>,
}

impl<T: Send + 'static> Task<T> {
    /// Runs `work` on a new thread and wakes the UI when it finishes.
    pub fn spawn(ctx: &Context, work: impl FnOnce() -> Result<T> + Send + 'static) -> Self {
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(work());
            ctx.request_repaint();
        });
        Self { rx }
    }

    /// The result once the work is done; a worker that died reports an error.
    pub fn poll(&self) -> Option<Result<T>> {
        match self.rx.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(anyhow!("the request was interrupted"))),
        }
    }
}
