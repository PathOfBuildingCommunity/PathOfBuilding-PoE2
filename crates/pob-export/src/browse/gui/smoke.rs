//! `--smoke-test` / `--screenshot`: render for a while, optionally save the last frame
//! as a PNG, then close. Nothing is saved on exit in this mode.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use eframe::egui::{self, ColorImage};

pub struct Smoke {
    started: Instant,
    settle: Duration,
    screenshot: Option<PathBuf>,
    requested: bool,
    done: Arc<AtomicBool>,
}

impl Smoke {
    pub fn new(screenshot: Option<PathBuf>, settle: Duration) -> Self {
        Self { started: Instant::now(), settle, screenshot, requested: false, done: Arc::new(AtomicBool::new(false)) }
    }

    pub fn frame(&mut self, ctx: &egui::Context) {
        ctx.request_repaint();
        if self.done.load(Ordering::SeqCst) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if self.requested || self.started.elapsed() < self.settle {
            return;
        }
        self.requested = true;
        let done = self.done.clone();
        let Some(path) = self.screenshot.clone() else {
            done.store(true, Ordering::SeqCst);
            return;
        };
        ctx.request_screenshot(move |image| {
            match save_png(&image, &path) {
                Ok(()) => eprintln!("screenshot saved to {}", path.display()),
                Err(e) => eprintln!("screenshot failed: {e}"),
            }
            done.store(true, Ordering::SeqCst);
        });
    }
}

fn save_png(image: &ColorImage, path: &PathBuf) -> image::ImageResult<()> {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let [w, h] = image.size;
    let bytes: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
    image::save_buffer(path, &bytes, w as u32, h as u32, image::ColorType::Rgba8)
}
