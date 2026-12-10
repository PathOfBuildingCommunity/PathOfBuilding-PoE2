//! Ctrl+PrintScreen (`launch:OnKeyDown`, SimpleGraphic `TakeScreenshot`): the window saved
//! as a PNG in the user folder's `Screenshots/`.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use eframe::egui::{Context, Event, Key};

#[derive(Default)]
pub struct Screenshots {
    /// PrintScreen is down; Windows often reports only its release, which then counts.
    held: bool,
    /// The notices of finished screenshots, for the main box's toasts.
    done: Arc<Mutex<Vec<String>>>,
}

impl Screenshots {
    /// Requests a screenshot on Ctrl+PrintScreen and returns the notices of finished ones.
    pub fn poll(&mut self, ctx: &Context, dir: PathBuf) -> Vec<String> {
        if self.ctrl_print_screen(ctx) {
            let done = self.done.clone();
            ctx.request_screenshot(move |image| {
                let notice = save(&image, &dir);
                done.lock().unwrap_or_else(|e| e.into_inner()).push(notice);
            });
        }
        std::mem::take(&mut *self.done.lock().unwrap_or_else(|e| e.into_inner()))
    }

    fn ctrl_print_screen(&mut self, ctx: &Context) -> bool {
        let mut take = false;
        ctx.input(|i| {
            for event in &i.events {
                let Event::Key { key: Key::PrintScreen, pressed, modifiers, .. } = event else { continue };
                if modifiers.command && (*pressed || !self.held) {
                    take = true;
                }
                self.held = *pressed;
            }
        });
        take
    }
}

fn save(image: &eframe::egui::ColorImage, dir: &std::path::Path) -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let path = dir.join(format!("Screenshot-{secs}.png"));
    let result = std::fs::create_dir_all(dir).map_err(|e| e.to_string()).and_then(|()| crate::smoke::save_png(image, &path).map_err(|e| e.to_string()));
    match result {
        Ok(()) => format!("Screenshot saved\n{}", path.display()),
        Err(e) => format!("Screenshot failed\n{e}"),
    }
}
