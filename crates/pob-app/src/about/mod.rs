//! The About popup (`main:OpenAboutPopup`): version, the project link, and a text list that
//! switches between the version history (`changelog.txt`) and the help file (`help.txt`).

pub mod text;

#[cfg(test)]
mod tests;

use eframe::egui::{self, Color32, FontId, Ui};

use crate::format::colored_job;
use crate::main_bar::{APP_VERSION, PROJECT_URL};
use crate::widgets::scroll::Scroll;
use text::{SectionKey, TextDoc, TextLine};

const WIDTH: f32 = 810.0;
const HEIGHT: f32 = 628.0;
const SECOND_COLUMN_X: f32 = 135.0;

/// Asks the app to open the About popup on a help section, as a build screen's
/// `main:OpenAboutPopup(n)` does.
pub fn request(ctx: &egui::Context, section: SectionKey) {
    ctx.data_mut(|d| d.insert_temp(request_id(), Some(section)));
}

pub fn take_request(ctx: &egui::Context) -> Option<SectionKey> {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Option<SectionKey>>(request_id()).take())
}

fn request_id() -> egui::Id {
    egui::Id::unique("about_popup_request")
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Changelog,
    Help,
}

pub struct AboutPopup {
    view: View,
    changelog: TextDoc,
    help: TextDoc,
    /// The row to bring to the top on the next frame.
    scroll_to: Option<usize>,
    /// A Shift+wheel section step, applied on the next frame.
    jump_offset: Option<f32>,
}

impl AboutPopup {
    /// Opens on the changelog, or on a help section when `section` is given.
    pub fn open(section: Option<SectionKey>) -> Self {
        let read = |name: &str| std::fs::read_to_string(pob_data::paths::app_text_file(name)).unwrap_or_default();
        let help = TextDoc::help(&read("help.txt"), false);
        let changelog = TextDoc::changelog(&read("changelog.txt"));
        let Some(key) = section else { return Self { view: View::Changelog, changelog, help, scroll_to: None, jump_offset: None } };
        let index = help.section_index(&key);
        let scroll_to = help.sections.get(index - 1).map(|s| s.line);
        Self { view: View::Help, changelog, help, scroll_to, jump_offset: None }
    }

    /// Draws the popup; false once it is closed.
    pub fn show(&mut self, ctx: &egui::Context) -> bool {
        let mut open = true;
        crate::widgets::popup::modal(ctx, "About", |ui| {
            ui.set_width(WIDTH - 20.0);
            ui.set_height(HEIGHT - 20.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| open = !ui.add_sized([50.0, 20.0], egui::Button::new("Close")).clicked() && !crate::widgets::popup::escape(ui));
            self.header(ui);
            self.view_buttons(ui);
            self.list(ui);
        });
        open
    }

    fn header(&self, ui: &mut Ui) {
        ui.vertical_centered(|ui| {
            ui.label(colored_job(&format!("^7Path of Building Community Fork v{APP_VERSION}"), FontId::proportional(16.0), Color32::WHITE));
            ui.label(colored_job("^7Based on Openarl's Path of Building", FontId::proportional(16.0), Color32::WHITE));
            let link = colored_job(&format!("^7GitHub page: ^x4040FF{PROJECT_URL}"), FontId::proportional(14.0), Color32::WHITE);
            if ui.add(egui::Button::new(link).wrap_mode(egui::TextWrapMode::Extend).min_size(egui::vec2(480.0, 18.0))).clicked() {
                crate::links::open_url(PROJECT_URL);
            }
        });
    }

    /// "Version history:" and "Help:", plus a jump to any help section.
    fn view_buttons(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if ui.selectable_label(self.view == View::Changelog, "Version history:").clicked() {
                self.view = View::Changelog;
                self.scroll_to = Some(0);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.selectable_label(self.view == View::Help, "Help:").clicked() {
                    self.view = View::Help;
                    self.scroll_to = Some(0);
                }
                let doc = self.doc();
                let mut jump = None;
                let titles: Vec<&str> = doc.sections.iter().map(|s| s.title.as_str()).collect();
                let output = crate::widgets::dropdown::Dropdown::new("about_sections").width(260.0).selected_text("Jump to section").show(ui, None, &titles);
                if let Some(index) = output.chosen {
                    jump = doc.sections.get(index).map(|s| s.line);
                }
                if jump.is_some() {
                    self.scroll_to = jump;
                }
            });
        });
    }

    fn doc(&self) -> &TextDoc {
        match self.view {
            View::Changelog => &self.changelog,
            View::Help => &self.help,
        }
    }

    /// The text list; Shift+wheel steps between sections, as `TextListControl` does.
    fn list(&mut self, ui: &mut Ui) {
        let scroll_to = self.scroll_to.take();
        let jump_offset = self.jump_offset.take();
        let doc = match self.view {
            View::Changelog => &self.changelog,
            View::Help => &self.help,
        };
        let mut section_tops = Vec::with_capacity(doc.sections.len());
        let output = egui::Frame::new().fill(Color32::from_gray(13)).stroke(egui::Stroke::new(1.0, Color32::from_gray(168))).inner_margin(2.0).show(ui, |ui| {
            Scroll::new("about_list").offset(jump_offset).show(ui, |ui| {
                ui.set_width(ui.available_width());
                let top = ui.min_rect().top();
                let mut next_section = doc.sections.iter().peekable();
                for (index, line) in doc.lines.iter().enumerate() {
                    let rect = draw_line(ui, line);
                    if next_section.peek().is_some_and(|s| s.line == index) {
                        next_section.next();
                        section_tops.push(rect.top() - top);
                    }
                    if scroll_to == Some(index) {
                        ui.scroll_to_rect(rect, Some(egui::Align::TOP));
                    }
                }
            })
        });
        let scroll = output.inner;
        let hovered = output.response.contains_pointer();
        let offset = scroll.offset;
        let (shift, wheel) = ui.input(|i| {
            let wheel = i.raw.events.iter().map(|e| if let egui::Event::MouseWheel { delta, .. } = e { delta.x + delta.y } else { 0.0 }).sum::<f32>();
            (i.modifiers.shift, wheel)
        });
        if !hovered || !shift || wheel == 0.0 || section_tops.is_empty() {
            return;
        }
        let current = section_tops.iter().rposition(|top| *top <= offset + 1.0).unwrap_or(0);
        let target = if wheel < 0.0 { (current + 1).min(section_tops.len() - 1) } else { current.saturating_sub(1) };
        self.jump_offset = Some(section_tops[target]);
    }
}

fn draw_line(ui: &mut Ui, line: &TextLine) -> egui::Rect {
    let font = FontId::proportional(line.height.min(24.0) * 0.875);
    match line.cols.as_slice() {
        [] => ui.allocate_exact_size(egui::vec2(ui.available_width(), line.height), egui::Sense::hover()).0,
        [single] => ui.add(egui::Label::new(colored_job(single, font, Color32::WHITE)).wrap()).rect,
        [first, second, ..] => {
            ui.horizontal_top(|ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(SECOND_COLUMN_X, line.height), egui::Sense::hover());
                ui.put(rect, egui::Label::new(colored_job(first, font.clone(), Color32::WHITE)).truncate());
                ui.add(egui::Label::new(colored_job(second, font, Color32::WHITE)).wrap());
            })
            .response
            .rect
        }
    }
}
