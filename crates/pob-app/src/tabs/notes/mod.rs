//! The Notes tab (`Classes/NotesTab.lua`): the build's notes, an editable text whose `^`
//! colour codes render as colours, with buttons inserting the common codes.

mod codes;

use eframe::egui::{self, Button, FontId, Id, RichText, TextEdit, Ui};

use super::{AppContext, Tab};
use crate::build::state::BuildState;
use crate::format::{ColorCode, colored_job};
use crate::widgets::zoom::Zoom;

const DESCRIPTION: &str = "^7You can use Ctrl +/- (or Ctrl+Scroll) to zoom in and out and Ctrl+0 to reset.\n\
This field also supports different colors.  Using the caret symbol (^) followed by a Hex code or a number (0-9) will set the color.\n\
Below are some common color codes PoB uses:";

/// The colour buttons in the Lua's three rows.
const BUTTON_ROWS: [&[(&str, ColorCode)]; 3] = [
    &[("NORMAL", ColorCode::Normal), ("MAGIC", ColorCode::Magic), ("RARE", ColorCode::Rare), ("UNIQUE", ColorCode::Unique)],
    &[("FIRE", ColorCode::Fire), ("COLD", ColorCode::Cold), ("LIGHTNING", ColorCode::Lightning), ("CHAOS", ColorCode::Chaos)],
    &[("STRENGTH", ColorCode::Strength), ("DEXTERITY", ColorCode::Dexterity), ("INTELLIGENCE", ColorCode::Intelligence)],
];

pub struct NotesTab {
    show_codes: bool,
    zoom: Zoom,
    /// The constructor's `SelectControl(edit)`: the box takes focus the first time the tab
    /// is drawn.
    focus_pending: bool,
}

impl NotesTab {
    pub fn new() -> Self {
        Self { show_codes: false, zoom: Zoom::new(16.0), focus_pending: true }
    }

    fn edit_id() -> Id {
        Id::unique("notes_tab_edit")
    }

    /// Inserts a colour code at the cursor, or recolours the selection.
    fn set_color(&self, ui: &Ui, build: &mut BuildState, color: &str) {
        let id = Self::edit_id();
        let mut state = egui::text_edit::TextEditState::load(ui.ctx(), id).unwrap_or_default();
        let len = build.doc.notes.chars().count();
        let range = state.cursor.char_range().map_or(len..len, |r| {
            let (a, b) = (usize::from(r.primary.index).min(len), usize::from(r.secondary.index).min(len));
            a.min(b)..a.max(b)
        });
        let (text, cursor) = codes::apply_color(&build.doc.notes, range, color);
        build.doc.notes = text;
        build.unsaved = true;
        let ccursor = egui::text::CCursor::new(cursor);
        state.cursor.set_char_range(Some(egui::text::CCursorRange::one(ccursor)));
        state.store(ui.ctx(), id);
        ui.memory_mut(|m| m.request_focus(id));
    }

    fn buttons(&mut self, ui: &mut Ui, build: &mut BuildState) {
        let font = FontId::proportional(13.0);
        for row in BUTTON_ROWS {
            ui.horizontal(|ui| {
                for (label, code) in row {
                    let text = RichText::new(*label).color(code.color()).font(font.clone());
                    if ui.add_sized([100.0, 18.0], Button::new(text)).clicked() {
                        self.set_color(ui, build, code.escape());
                    }
                }
                if row.len() == 3 && ui.add_sized([100.0, 18.0], Button::new(RichText::new("DEFAULT").font(font.clone()))).clicked() {
                    self.set_color(ui, build, "^7");
                }
            });
        }
    }
}

impl Tab for NotesTab {
    fn ui(&mut self, ui: &mut Ui, _ctx: &AppContext, build: &mut BuildState) {
        egui::Frame::NONE.inner_margin(8.0).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(colored_job(DESCRIPTION, FontId::proportional(14.0), egui::Color32::WHITE));
                    ui.add_space(4.0);
                    self.buttons(ui, build);
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    let label = if self.show_codes { "Hide Color Codes" } else { "Show Color Codes" };
                    if ui.add_sized([160.0, 20.0], Button::new(label)).clicked() {
                        self.show_codes = !self.show_codes;
                    }
                });
            });
            ui.add_space(8.0);
            let show_codes = self.show_codes;
            let font = FontId::monospace(self.zoom.line_height() - 2.0);
            let mut layouter = |ui: &Ui, text: &dyn egui::TextBuffer, wrap_width: f32| {
                let mut job = codes::layout(text.as_str(), font.clone(), show_codes);
                job.wrap.max_width = wrap_width;
                ui.fonts_mut(|f| f.layout_job(job))
            };
            if crate::widgets::edit::undo_redo_unfocused(ui, Self::edit_id(), &mut build.doc.notes) {
                build.unsaved = true;
            }
            let output = egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
                TextEdit::multiline(&mut build.doc.notes)
                    .id(Self::edit_id())
                    .desired_width(f32::INFINITY)
                    .min_size(ui.available_size())
                    .layouter(&mut layouter)
                    .show(ui)
            });
            let response = output.inner.response;
            if response.changed() {
                build.unsaved = true;
            }
            if std::mem::take(&mut self.focus_pending) {
                response.request_focus();
            }
            self.zoom.update(ui, response.has_focus(), response.hovered() || response.has_focus());
        });
    }
}
