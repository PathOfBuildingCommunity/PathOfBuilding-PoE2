//! `--smoke-test`: render frames for a while, play pointer and typing steps, optionally save
//! a screenshot, then close.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use eframe::egui::{self, ColorImage};

/// A pointer move (with an optional click) or typed text the smoke test plays. The steps
/// are spread evenly over the settle time, so the last one has as long to take effect as
/// the others.
#[derive(Clone, Debug)]
pub enum Step {
    /// `modifiers` are held while the button is pressed and released.
    Pointer { pos: egui::Pos2, click: Option<egui::PointerButton>, modifiers: egui::Modifiers },
    Type(String),
    /// A key press and release with modifiers.
    Key { key: egui::Key, modifiers: egui::Modifiers },
    /// Press at `from`, move to `to` over several frames, then release there when `drop`,
    /// else keep holding (for a screenshot of the drag).
    Drag { from: egui::Pos2, to: egui::Pos2, drop: bool },
}

/// Pointer moves between a drag's press and its end, one per frame.
const DRAG_STEPS: usize = 12;

pub struct SmokeTest {
    started: Instant,
    steps: Vec<Step>,
    /// Steps already started.
    played: usize,
    /// Events of the started steps not yet fed, one per frame: egui misses a click whose
    /// move, press and release arrive in the same frame.
    pending: VecDeque<egui::Event>,
    /// Time given to background texture loading before the screenshot.
    settle: Duration,
    screenshot: Option<PathBuf>,
    frames: u64,
    requested: bool,
    done: Arc<AtomicBool>,
}

impl SmokeTest {
    pub fn new(screenshot: Option<PathBuf>, settle: Duration, steps: Vec<Step>) -> Self {
        Self { started: Instant::now(), steps, played: 0, pending: VecDeque::new(), settle, screenshot, frames: 0, requested: false, done: Arc::new(AtomicBool::new(false)) }
    }

    /// Feeds the due steps into the frame's input. With steps, the real mouse is ignored so
    /// it can't move the pointer away between a step's press and release; egui keeps the
    /// last played position. Repeating it every frame would count as movement and keep
    /// tooltips from opening.
    pub fn input(&mut self, raw: &mut egui::RawInput) {
        if !self.steps.is_empty() {
            raw.events.retain(|e| !matches!(e, egui::Event::PointerMoved(_) | egui::Event::PointerButton { .. } | egui::Event::PointerGone | egui::Event::MouseWheel { .. }));
        }
        let due = self.settle.as_secs_f64() * (self.played + 1) as f64 / (self.steps.len() + 1) as f64;
        if self.played < self.steps.len() && self.started.elapsed().as_secs_f64() >= due {
            match self.steps[self.played].clone() {
                Step::Pointer { pos, click, modifiers } => {
                    self.pending.push_back(egui::Event::PointerMoved(pos));
                    for (button, pressed) in click.into_iter().flat_map(|button| [(button, true), (button, false)]) {
                        self.pending.push_back(egui::Event::PointerButton { pos, button, pressed, modifiers });
                    }
                }
                Step::Type(text) => self.pending.push_back(egui::Event::Text(text)),
                Step::Key { key, modifiers } => {
                    for pressed in [true, false] {
                        self.pending.push_back(egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers });
                    }
                }
                Step::Drag { from, to, drop } => self.pending.extend(drag_events(from, to, drop)),
            }
            self.played += 1;
        }
        if let Some(event) = self.pending.pop_front() {
            // The held modifiers come from the window each frame, so a button's are re-sent
            // with it.
            if let egui::Event::PointerButton { modifiers, .. } = &event
                && !modifiers.is_none()
            {
                raw.events.push(egui::Event::ModifiersChanged(*modifiers));
            }
            raw.events.push(event);
        }
    }

    pub fn frame(&mut self, ctx: &egui::Context) {
        self.frames += 1;
        ctx.request_repaint();
        if self.done.load(Ordering::SeqCst) {
            eprintln!("smoke test: {} frames rendered", self.frames);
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
                Ok(()) => eprintln!("smoke test: screenshot saved to {}", path.display()),
                Err(e) => eprintln!("smoke test: screenshot failed: {e}"),
            }
            done.store(true, Ordering::SeqCst);
        });
    }
}

fn drag_events(from: egui::Pos2, to: egui::Pos2, drop: bool) -> Vec<egui::Event> {
    let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    let mut events = vec![egui::Event::PointerMoved(from), button(from, true)];
    events.extend((1..=DRAG_STEPS).map(|i| egui::Event::PointerMoved(from.lerp(to, i as f32 / DRAG_STEPS as f32))));
    if drop {
        events.push(button(to, false));
    }
    events
}

pub(crate) fn save_png(image: &ColorImage, path: &PathBuf) -> image::ImageResult<()> {
    let [w, h] = image.size;
    let bytes: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
    image::save_buffer(path, &bytes, w as u32, h as u32, image::ColorType::Rgba8)
}
