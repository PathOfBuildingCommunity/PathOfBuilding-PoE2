//! Errors in the frame code (`launch:ShowErrMsg` and its prompt): a panic while drawing a
//! screen is caught and shown with its message, instead of closing the app.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;

use eframe::egui::{self, Color32, FontId, Key};

use crate::format::colored_job;
use crate::main_bar::APP_VERSION;

/// The last panic's message and location, recorded by the hook before unwinding starts.
static LAST_PANIC: Mutex<Option<String>> = Mutex::new(None);

/// Records each panic's message and location, then runs the default hook (stderr).
pub fn install_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let location = info.location().map(|l| format!("\n{}:{}", l.file(), l.line())).unwrap_or_default();
        if let Ok(mut last) = LAST_PANIC.lock() {
            *last = Some(format!("{}{location}", payload_text(info.payload())));
        }
        previous(info);
    }));
}

/// Runs `f`; a panic becomes its message (`PCall`).
pub fn run<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    catch_unwind(AssertUnwindSafe(f)).map_err(|payload| {
        let recorded = LAST_PANIC.lock().ok().and_then(|mut last| last.take());
        recorded.unwrap_or_else(|| payload_text(payload.as_ref()))
    })
}

fn payload_text(payload: &(dyn std::any::Any + Send)) -> String {
    payload.downcast_ref::<String>().cloned().or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_else(|| "unknown error".into())
}

/// The prompt's answers: Enter/Escape, F4 and F5.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromptAction {
    Dismiss,
    BuildList,
    Restart,
}

/// `ShowPrompt` with the error text.
pub struct ErrorPrompt {
    text: String,
}

impl ErrorPrompt {
    /// `ShowErrMsg("In 'OnFrame': %s", msg)`.
    pub fn new(context: &str, message: &str) -> Self {
        Self { text: format!("In '{context}': {message}") }
    }

    /// The text Ctrl+C copies.
    pub fn copy_text(&self) -> String {
        format!("Error:\n\n{}\nv{APP_VERSION}", self.text)
    }

    pub fn show(&self, ctx: &egui::Context) -> Option<PromptAction> {
        let mut action = None;
        let mut copy = ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::C));
        egui::Modal::new(egui::Id::unique("error_prompt")).frame(egui::Frame::popup(&ctx.global_style()).stroke(egui::Stroke::new(2.0, Color32::RED))).show(ctx, |ui| {
            ui.set_max_width(900.0);
            ui.label(colored_job("^1Error:", FontId::proportional(20.0), Color32::WHITE));
            ui.add_space(8.0);
            egui::ScrollArea::vertical().max_height(400.0).show(ui, |ui| {
                ui.add(egui::Label::new(egui::RichText::new(&self.text).size(16.0).color(Color32::WHITE)).wrap());
            });
            ui.label(colored_job(&format!("^8v{APP_VERSION}"), FontId::proportional(14.0), Color32::WHITE));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                copy |= ui.button("Copy error (Ctrl+C)").clicked();
                if ui.button("Dismiss (Enter)").clicked() {
                    action = Some(PromptAction::Dismiss);
                }
                if ui.button("Build list (F4)").clicked() {
                    action = Some(PromptAction::BuildList);
                }
                if ui.button("Restart (F5)").clicked() {
                    action = Some(PromptAction::Restart);
                }
            });
        });
        if copy {
            ctx.copy_text(self.copy_text());
        }
        let key = ctx.input(|i| {
            if i.key_pressed(Key::Enter) || i.key_pressed(Key::Escape) {
                Some(PromptAction::Dismiss)
            } else if i.key_pressed(Key::F4) {
                Some(PromptAction::BuildList)
            } else if i.key_pressed(Key::F5) {
                Some(PromptAction::Restart)
            } else {
                None
            }
        });
        action.or(key)
    }
}

/// F5: starts a new copy of the app with the same arguments; the caller closes this one.
pub fn restart() {
    let Ok(exe) = std::env::current_exe() else { return };
    if let Err(e) = std::process::Command::new(exe).args(std::env::args().skip(1)).spawn() {
        eprintln!("restarting: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_panic_becomes_the_prompt_text() {
        assert_eq!(run(|| 7), Ok(7));
        let message = run(|| -> u32 { panic!("drawing failed") }).unwrap_err();
        assert!(message.contains("drawing failed"), "{message}");
        let prompt = ErrorPrompt::new("OnFrame", &message);
        assert!(prompt.copy_text().starts_with("Error:\n\nIn 'OnFrame': drawing failed"), "{}", prompt.copy_text());
    }
}
