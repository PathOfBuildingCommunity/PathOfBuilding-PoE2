//! A `ListControl`-style table: labelled columns, clickable headers on the sortable ones,
//! striped rows whose cells carry colour escapes.

use eframe::egui::{self, Color32, FontId, Rect, Sense, Ui, pos2, vec2};

use crate::format::colored_job;
use crate::widgets::list::List;

pub struct Column<'a> {
    pub label: &'a str,
    pub width: f32,
    pub sortable: bool,
}

#[derive(Default)]
pub struct TableResponse {
    pub header_clicked: Option<usize>,
    pub row_clicked: Option<usize>,
    /// The row Up/Down/Home/End moved the selection to (selection only, no `OnSelClick`).
    pub row_selected: Option<usize>,
    /// The hovered row and its response, for a hover tooltip.
    pub row_hovered: Option<(usize, egui::Response)>,
}

const ROW_HEIGHT: f32 = 16.0;
const FONT: f32 = 13.0;

/// Draws `rows` rows in `rect`; `cell(row, column)` gives the text of each cell.
pub fn table(ui: &mut Ui, id: &str, rect: Rect, columns: &[Column], rows: usize, selected: Option<usize>, cell: impl Fn(usize, usize) -> String) -> TableResponse {
    let list = List::new(ui, id);
    let mut out = TableResponse { row_selected: list.keys(ui, selected, rows).select, ..TableResponse::default() };
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, Color32::BLACK);
    let border = if list.has_focus(ui.ctx()) { Color32::WHITE } else { Color32::from_gray(128) };
    painter.rect_stroke(rect, 0.0, (1.0, border), egui::StrokeKind::Inside);
    let font = FontId::proportional(FONT);
    let mut x = rect.min.x + 2.0;
    for (i, col) in columns.iter().enumerate() {
        let head = Rect::from_min_size(pos2(x, rect.min.y + 1.0), vec2(col.width, ROW_HEIGHT + 2.0));
        let response = ui.interact(head, ui.scope_id().with((id, "head", i)), if col.sortable { Sense::click() } else { Sense::hover() });
        let fill = if col.sortable && response.hovered() { Color32::from_gray(70) } else { Color32::from_gray(40) };
        painter.rect_filled(head.shrink(1.0), 0.0, fill);
        painter.text(head.left_center() + vec2(3.0, 0.0), egui::Align2::LEFT_CENTER, col.label, font.clone(), Color32::WHITE);
        if response.clicked() {
            out.header_clicked = Some(i);
        }
        x += col.width;
    }
    let body = Rect::from_min_max(pos2(rect.min.x, rect.min.y + ROW_HEIGHT + 4.0), rect.max);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body.shrink(1.0)));
    let area = egui::ScrollArea::vertical().id_salt((id, "scroll")).auto_shrink([false, false]);
    let row_step = ROW_HEIGHT + child.spacing().item_spacing.y;
    let area = list.scroll_rows(&child, area, (id, "scroll"), row_step, body.height() - 2.0);
    let shown = out.row_selected.or(selected);
    area.show_rows(&mut child, ROW_HEIGHT, rows, |ui, range| {
        for row in range {
            let (row_rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::click());
            list.row(&response, row);
            let fill = if shown == Some(row) {
                Color32::from_gray(80)
            } else if response.hovered() {
                Color32::from_gray(50)
            } else if row % 2 == 1 {
                Color32::from_gray(18)
            } else {
                Color32::BLACK
            };
            ui.painter().rect_filled(row_rect, 0.0, fill);
            let mut x = row_rect.min.x + 2.0;
            for (c, col) in columns.iter().enumerate() {
                let job = colored_job(&cell(row, c), font.clone(), Color32::WHITE);
                let galley = ui.painter().layout_job(job);
                let clip = Rect::from_min_size(pos2(x, row_rect.min.y), vec2(col.width - 4.0, ROW_HEIGHT));
                ui.painter().with_clip_rect(clip.intersect(ui.clip_rect())).galley(pos2(x + 2.0, row_rect.center().y - galley.size().y / 2.0), galley, Color32::WHITE);
                x += col.width;
            }
            if response.clicked() {
                out.row_clicked = Some(row);
            }
            if response.hovered() {
                out.row_hovered = Some((row, response));
            }
        }
    });
    ui.allocate_rect(rect, Sense::hover());
    list.finish(ui, rect);
    out
}
