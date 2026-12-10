//! The "Custom Modifiers" section (`CustomModBlockControl`): the "Add Mod Group" button and
//! one block per group, with its delete button, title, "Add Mod" browser, enable check box
//! and the resizable modifier text, coloured by whether each line parses while it is not
//! being edited.

use std::collections::HashMap;
use std::sync::Arc;

use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{self, Align2, Color32, CursorIcon, FontId, Galley, Pos2, Rect, Sense, Stroke, TextBuffer, TextEdit, Ui, vec2};
use pob_build::config::CustomModBlock;
use pob_lua_pattern::replace;

use super::compare::CompareCache;
use super::tooltip::{self, Line};
use crate::build::state::BuildState;
use crate::format::{ColorCode, append_hidden, append_keeping_escapes, leading_escapes_and_spaces};
use crate::settings::Settings;

const ADD_BUTTON_HEIGHT: f32 = 20.0;
const BLOCK_WIDTH: f32 = 344.0;
/// The text box's `ResizableEditControl` heights: initial, minimum and maximum.
const TEXT_HEIGHT: f32 = 80.0;
const TEXT_MIN_HEIGHT: f32 = 40.0;
const TEXT_MAX_HEIGHT: f32 = 600.0;
const DRAGGER_SIZE: f32 = 14.0;

pub enum BlockAction {
    AddGroup,
    Delete(usize),
    Title(usize, String),
    Enabled(usize, bool),
    Text(usize, String),
    OpenBrowser(usize),
}

/// Whether each stripped line parses (`modLib.parseMod` with no extra text).
#[derive(Default)]
pub struct LineSupport {
    cache: HashMap<String, bool>,
}

impl LineSupport {
    pub fn supported(&mut self, line: &str) -> bool {
        let stripped = strip_line(line);
        *self.cache.entry(stripped.clone()).or_insert_with(|| matches!(pob_modparser::parse_mod(&stripped, false), (Some(_), None)))
    }
}

/// Heights of the section's controls: the add button, then each block with its text box
/// at the height it was dragged to.
pub fn control_heights(blocks: &[CustomModBlock], text_heights: &HashMap<usize, f32>) -> Vec<f32> {
    let blocks = (0..blocks.len()).map(|index| 22.0 + text_height(text_heights, index) + 4.0);
    std::iter::once(ADD_BUTTON_HEIGHT).chain(blocks).collect()
}

fn text_height(text_heights: &HashMap<usize, f32>, index: usize) -> f32 {
    text_heights.get(&index).copied().unwrap_or(TEXT_HEIGHT)
}

pub struct BlocksCtx<'a> {
    pub build: &'a mut BuildState,
    pub settings: &'a Settings,
    pub compare: &'a mut CompareCache,
    pub support: &'a mut LineSupport,
    /// Title and text buffers by block index, kept while an edit box is focused.
    pub buffers: &'a mut HashMap<(usize, bool), String>,
    /// Text box heights by block index, once resized.
    pub text_heights: &'a mut HashMap<usize, f32>,
}

/// Draws the add button and the blocks at the given row origins (from `control_heights`).
pub fn draw(ui: &mut Ui, origins: &[Pos2], cx: &mut BlocksCtx) -> Option<BlockAction> {
    let mut action = None;
    let (add_origin, block_origins) = origins.split_first()?;
    let add = Rect::from_min_size(*add_origin + vec2(8.0, 0.0), vec2(120.0, ADD_BUTTON_HEIGHT));
    if ui.put(add, egui::Button::new("Add Mod Group")).clicked() {
        action = Some(BlockAction::AddGroup);
    }
    let blocks = cx.build.doc.config.active().custom_mods.clone();
    for (index, (block, origin)) in blocks.iter().zip(block_origins).enumerate() {
        if let Some(a) = draw_block(ui, *origin + vec2(8.0, 0.0), index, block, cx) {
            action = Some(a);
        }
    }
    action
}

fn draw_block(ui: &mut Ui, origin: Pos2, index: usize, block: &CustomModBlock, cx: &mut BlocksCtx) -> Option<BlockAction> {
    let mut action = None;
    let delete = Rect::from_min_size(origin, vec2(20.0, 18.0));
    let delete_text = egui::RichText::new("X").color(ColorCode::Negative.color());
    if ui.put(delete, egui::Button::new(delete_text)).clicked() {
        action = Some(BlockAction::Delete(index));
    }
    let title_rect = Rect::from_min_size(origin + vec2(26.0, 0.0), vec2(232.0, 18.0));
    let title_id = egui::Id::unique(("custom_title", index));
    let title = buffer(ui, cx.buffers, (index, false), title_id, &block.title);
    if ui.put(title_rect, crate::widgets::edit::Edit::singleline(title).id(title_id).margin(vec2(3.0, 1.0))).changed() {
        action = Some(BlockAction::Title(index, title.clone()));
    }
    let browse = Rect::from_min_size(origin + vec2(264.0, 0.0), vec2(58.0, 18.0));
    if ui.put(browse, egui::Button::new(egui::RichText::new("Add Mod").size(11.0))).clicked() {
        action = Some(BlockAction::OpenBrowser(index));
    }
    let enable = Rect::from_min_size(origin + vec2(BLOCK_WIDTH - 18.0, 0.0), vec2(18.0, 18.0));
    let mut enabled = block.enabled;
    let response = ui.put(enable, egui::Checkbox::without_text(&mut enabled));
    if response.changed() {
        action = Some(BlockAction::Enabled(index, enabled));
    }
    if response.hovered() {
        let lines = enable_tooltip(index, block.enabled, cx);
        if !lines.is_empty() {
            response.show_tooltip_ui(|ui| tooltip::show(ui, &lines));
        }
    }
    let text_rect = Rect::from_min_size(origin + vec2(0.0, 22.0), vec2(BLOCK_WIDTH, text_height(cx.text_heights, index)));
    let text_id = egui::Id::unique(("custom_text", index));
    let text = buffer(ui, cx.buffers, (index, true), text_id, &block.text);
    let focused = ui.memory(|m| m.has_focus(text_id));
    let alt = ui.input(|i| i.modifiers.alt);
    let support = &mut *cx.support;
    let mut layouter = |ui: &Ui, buf: &dyn TextBuffer, wrap_width: f32| -> Arc<Galley> {
        let mut job = if focused { plain_job(buf.as_str()) } else { colored_lines(buf.as_str(), support, alt) };
        job.wrap.max_width = wrap_width;
        ui.fonts_mut(|f| f.layout_job(job))
    };
    let edit = TextEdit::multiline(text).id(text_id).layouter(&mut layouter).desired_width(BLOCK_WIDTH - 16.0).min_size(vec2(BLOCK_WIDTH - 16.0, text_rect.height()));
    let changed = ui
        .scope_builder(egui::UiBuilder::new().max_rect(text_rect), |ui| {
            egui::ScrollArea::vertical().id_salt(("custom_text_scroll", index)).max_height(text_rect.height()).auto_shrink(false).show(ui, |ui| ui.add(edit).changed()).inner
        })
        .inner;
    if changed {
        text.retain(|c| c != '\t');
        action = Some(BlockAction::Text(index, text.clone()));
    }
    if let Some(height) = dragger(ui, text_rect, index) {
        cx.text_heights.insert(index, height);
    }
    action
}

/// The `//` handle on the text box's bottom right corner: dragging sets the height, a right
/// click switches between the minimum and maximum. Returns the new height.
fn dragger(ui: &mut Ui, text_rect: Rect, index: usize) -> Option<f32> {
    let rect = Rect::from_center_size(text_rect.right_bottom(), vec2(DRAGGER_SIZE, DRAGGER_SIZE));
    let response = ui.interact(rect, egui::Id::unique(("custom_text_dragger", index)), Sense::click_and_drag()).on_hover_cursor(CursorIcon::ResizeVertical);
    let painter = ui.painter();
    let border = if response.hovered() || response.dragged() { Color32::WHITE } else { Color32::GRAY };
    painter.rect_filled(rect, 0.0, Color32::BLACK);
    painter.rect_stroke(rect, 0.0, Stroke::new(1.0, border), egui::StrokeKind::Inside);
    painter.text(rect.center(), Align2::CENTER_CENTER, "//", FontId::monospace(9.0), Color32::WHITE);
    if response.secondary_clicked() {
        let at_min = text_rect.height() == TEXT_MIN_HEIGHT;
        return Some(if at_min { TEXT_MAX_HEIGHT } else { TEXT_MIN_HEIGHT });
    }
    let pointer = response.interact_pointer_pos().filter(|_| response.dragged())?;
    Some((pointer.y - text_rect.top()).clamp(TEXT_MIN_HEIGHT, TEXT_MAX_HEIGHT))
}

/// The edit buffer for a block field; while the box is not focused it follows the block.
fn buffer<'a>(ui: &Ui, buffers: &'a mut HashMap<(usize, bool), String>, key: (usize, bool), id: egui::Id, value: &str) -> &'a mut String {
    let buf = buffers.entry(key).or_default();
    if !ui.memory(|m| m.has_focus(id)) {
        value.clone_into(buf);
    }
    buf
}

/// The enable box tooltip: the stat differences of flipping the group.
fn enable_tooltip(index: usize, enabled: bool, cx: &mut BlocksCtx) -> Vec<Line> {
    let header = if enabled { "^7Disabling this group will give you:" } else { "^7Enabling this group will give you:" };
    let key = format!("customModBlock:{index}:{}", !enabled);
    let compare = cx.compare.lines(cx.build, cx.settings, &key, header, |config| {
        if let Some(block) = config.active_mut().custom_mods.get_mut(index) {
            block.enabled = !enabled;
        }
    });
    compare.into_iter().map(Line::Text).collect()
}

/// The text being edited: each line white under its own escapes, as `EditControl` draws its
/// buffer.
fn plain_job(text: &str) -> LayoutJob {
    lines_job(text, |job, line, font| append_keeping_escapes(job, line, font, Color32::WHITE, false))
}

/// `inactiveText`: each line in the magic colour when it parses, else in the unsupported
/// colour, under the line's own escapes. With Alt the stripped line shows, uncoloured by
/// its escapes.
fn colored_lines(text: &str, support: &mut LineSupport, alt: bool) -> LayoutJob {
    lines_job(text, |job, line, font| {
        let color = if support.supported(line) { ColorCode::Magic.color() } else { ColorCode::Unsupported.color() };
        let body = if alt { leading_escapes_and_spaces(line) } else { 0 };
        append_hidden(job, &line[..body], font);
        append_keeping_escapes(job, &line[body..], font, color, alt);
    })
}

/// A job of the text's lines, each drawn on its own so escapes don't carry to the next.
fn lines_job(text: &str, mut append_line: impl FnMut(&mut LayoutJob, &str, &FontId)) -> LayoutJob {
    let mut job = LayoutJob::default();
    let font = text_font();
    for (index, line) in text.split('\n').enumerate() {
        if index > 0 {
            job.append("\n", 0.0, TextFormat { font_id: font.clone(), ..Default::default() });
        }
        append_line(&mut job, line, &font);
    }
    job
}

fn text_font() -> FontId {
    FontId::proportional(13.0)
}

/// `StripEscapes(line):match("^%s*(.-)%s*$")`.
fn strip_line(line: &str) -> String {
    let stripped = replace(&replace(line, "%^%d", ""), "%^x%x%x%x%x%x%x", "");
    stripped.trim_matches(|c: char| c.is_ascii_whitespace()).to_string()
}
