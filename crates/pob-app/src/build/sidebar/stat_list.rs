//! The side bar stat list (`TextListControl` as `controls.statBox`): labels right-aligned to a
//! column, values after it, values with a breakdown underlined, and the hovered line tracked.

use std::sync::Arc;

use eframe::egui::{Color32, FontId, Galley, Painter, Pos2, Rect, Sense, Ui, pos2, vec2};

use crate::format::colored_job;
use crate::stats::StatRow;

/// `columns`: the label's right edge and the value's left edge, from the text's left.
const LABEL_RIGHT: f32 = 170.0;
const VALUE_LEFT: f32 = 174.0;
/// `x = 140, align = "CENTER_X"` of the info lines.
const CENTRE: f32 = 140.0;
const UNDERLINE: Color32 = Color32::from_gray(128);

/// `hoveredLine`: the row under the pointer and its rectangle across the list.
#[derive(Clone, Copy, Debug)]
pub struct HoveredLine {
    pub index: usize,
    pub rect: Rect,
}

/// Draws the rows from the current position; returns the hovered line.
pub fn show(ui: &mut Ui, rows: &[StatRow]) -> Option<HoveredLine> {
    let left = ui.cursor().min.x;
    let width = ui.available_width();
    let mut hovered = None;
    for (index, row) in rows.iter().enumerate() {
        let (rect, _) = ui.allocate_exact_size(vec2(width, row.height), Sense::hover());
        if ui.rect_contains_pointer(rect) {
            hovered = Some(HoveredLine { index, rect });
        }
        if !ui.is_rect_visible(rect) {
            continue;
        }
        draw_row(ui, row, left, rect.min.y);
    }
    hovered
}

fn draw_row(ui: &Ui, row: &StatRow, left: f32, top: f32) {
    let Some(label) = &row.left else { return };
    let painter = ui.painter();
    let font = FontId::proportional(row.height - 2.0);
    let label = layout(ui, label, &font);
    if row.centered {
        painter.galley(pos2(left + CENTRE - label.size().x / 2.0, top), label, Color32::WHITE);
        return;
    }
    painter.galley(pos2(left + LABEL_RIGHT - label.size().x, top), label, Color32::WHITE);
    let Some(value) = &row.right else { return };
    let value = layout(ui, value, &font);
    let at = pos2(left + VALUE_LEFT, top);
    if row.breakdown.as_ref().is_some_and(|b| b.key.is_some()) {
        underline(painter, at, &value, row.height);
    }
    painter.galley(at, value, Color32::WHITE);
}

fn layout(ui: &Ui, text: &str, font: &FontId) -> Arc<Galley> {
    ui.fonts_mut(|f| f.layout_job(colored_job(text, font.clone(), Color32::WHITE)))
}

/// The 1px grey line under a value that has a breakdown.
fn underline(painter: &Painter, at: Pos2, galley: &Galley, height: f32) {
    let line = Rect::from_min_size(at + vec2(0.0, height), vec2(galley.size().x, 1.0));
    painter.rect_filled(line, 0.0, UNDERLINE);
}
