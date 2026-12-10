//! The row grid (`RowListControl`): only the visible cells are laid out and the header
//! stays at the top while scrolling. A header click sorts; a middle click or the mouse
//! wheel over a spec column's header sizes it.

use std::collections::HashSet;

use eframe::egui::{self, Align2, Color32, FontId, Key, Pos2, Rect, Sense, Stroke, Ui, Vec2, text::LayoutJob};

use super::{column_label, wheel_notches};
use crate::browse::model::Browser;
use crate::browse::rows::ColKind;

const ROW_H: f32 = 16.0;
const HEADER_H: f32 = 20.0;
const FONT_SIZE: f32 = 13.0;
const ROW_NUMBER_WIDTH: f32 = 50.0;
const WHEEL_STEP: f64 = 10.0;

/// What the grid asks of the browser after a frame.
pub enum Action {
    Sort(ColKind),
    /// A spec column's new width.
    Resize(usize, f64),
}

#[derive(Default)]
pub struct Grid {
    pub sel_row: Option<usize>,
    /// (table, spec column) pairs sized to their contents by a middle click
    /// (`_autoSizeToggleState`); the next middle click restores the default width.
    fitted: HashSet<(usize, usize)>,
}

impl Grid {
    /// Draws the current table's rows.
    pub fn show(&mut self, ui: &mut Ui, browser: &Browser, raw: bool) -> Option<Action> {
        let cols = browser.columns();
        let widths = column_widths(ui, browser, &cols);
        let lefts: Vec<f32> = widths.iter().scan(0.0, |x, w| Some(std::mem::replace(x, *x + w))).collect();
        let total = Vec2::new(widths.iter().sum(), HEADER_H + browser.view.as_ref().map_or(0, |v| v.rows.len()) as f32 * ROW_H);
        let header_strip = Rect::from_min_size(ui.cursor().min, Vec2::new(ui.available_width(), HEADER_H));
        let wheel_scrolls = !ui.rect_contains_pointer(header_strip);
        let scroll_source = egui::scroll_area::ScrollSource { mouse_wheel: wheel_scrolls, ..Default::default() };
        let mut action = None;
        egui::ScrollArea::both().auto_shrink(false).scroll_source(scroll_source).show_viewport(ui, |ui, viewport| {
            let (rect, response) = ui.allocate_exact_size(total, Sense::click());
            let painter = ui.painter().clone();
            let view = browser.view.as_ref().unwrap();
            let first = ((viewport.min.y - HEADER_H) / ROW_H).floor().max(0.0) as usize;
            let last = (((viewport.max.y - HEADER_H) / ROW_H).ceil().max(0.0) as usize + 1).min(view.rows.len());
            let visible: Vec<usize> = (0..cols.len()).filter(|&c| lefts[c] + widths[c] >= viewport.min.x && lefts[c] <= viewport.max.x).collect();
            for i in first..last {
                let row = view.rows[i];
                let y = rect.min.y + HEADER_H + i as f32 * ROW_H;
                let row_rect = Rect::from_min_size(Pos2::new(rect.min.x, y), Vec2::new(total.x, ROW_H));
                if Some(row) == self.sel_row {
                    painter.rect_filled(row_rect, 0.0, Color32::from_gray(50));
                } else if i % 2 == 1 {
                    painter.rect_filled(row_rect, 0.0, Color32::from_gray(18));
                }
                for &c in &visible {
                    let cell = Rect::from_min_size(Pos2::new(rect.min.x + lefts[c], y), Vec2::new(widths[c], ROW_H));
                    let text = browser.cell(row, cols[c], raw);
                    draw_text(&painter, cell, &text, cell_font(cols[c], raw), Color32::WHITE);
                }
            }
            let header = Rect::from_min_size(Pos2::new(rect.min.x, rect.min.y + viewport.min.y), Vec2::new(total.x.max(viewport.width()), HEADER_H));
            painter.rect_filled(header, 0.0, Color32::from_gray(10));
            let sel_col = view.sel_col;
            let sort = view.sort;
            for &c in &visible {
                let cell = Rect::from_min_size(Pos2::new(rect.min.x + lefts[c], header.min.y), Vec2::new(widths[c], HEADER_H));
                let resp = ui.interact(cell, ui.scope_id().with(("grid_header", c)), Sense::click());
                let selected = matches!(cols[c], ColKind::Spec(i) if Some(i) == sel_col);
                let (outer, inner) = match (resp.hovered(), selected) {
                    (true, _) => (Color32::WHITE, Color32::from_gray(84)),
                    (false, true) => (Color32::from_rgb(255, 77, 51), Color32::from_rgb(153, 64, 51)),
                    (false, false) => (Color32::from_gray(128), Color32::from_gray(38)),
                };
                painter.rect_filled(cell, 0.0, outer);
                painter.rect_filled(cell.shrink(1.0), 0.0, if selected { Color32::from_rgb(153, 64, 51) } else { inner });
                let mut text_rect = cell.shrink2(Vec2::new(2.0, 0.0));
                if sort.col == Some(cols[c]) {
                    text_rect.max.x -= 10.0;
                    sort_arrow(&painter, Pos2::new(cell.max.x - 8.0, cell.center().y), sort.asc);
                }
                draw_text(&painter, text_rect, &column_label(browser, cols[c]), FontId::proportional(12.0), Color32::WHITE);
                if resp.clicked() {
                    action = Some(Action::Sort(cols[c]));
                }
                if let Some(resize) = self.header_input(ui, browser, cols[c], &resp) {
                    action = Some(resize);
                }
            }
            painter.line_segment([Pos2::new(header.min.x, header.max.y), Pos2::new(header.max.x, header.max.y)], Stroke::new(1.0, Color32::from_gray(128)));
            if response.clicked()
                && let Some(pos) = response.interact_pointer_pos()
                && pos.y > header.max.y
            {
                let i = ((pos.y - rect.min.y - HEADER_H) / ROW_H) as usize;
                self.sel_row = view.rows.get(i).copied();
            }
            page_keys(ui, viewport);
        });
        action
    }

    /// `RowListClass:OnKeyUp` over a spec column's header: a middle click toggles between
    /// fitting the contents and the default width, the wheel widens or narrows by 10.
    fn header_input(&mut self, ui: &Ui, browser: &Browser, col: ColKind, resp: &egui::Response) -> Option<Action> {
        let ColKind::Spec(index) = col else { return None };
        let table = browser.view.as_ref()?.table;
        let width = browser.spec_cols().get(index)?.width;
        if resp.middle_clicked() {
            let key = (table, index);
            let fit = self.fitted.insert(key);
            if !fit {
                self.fitted.remove(&key);
            }
            return Some(Action::Resize(index, fit_width(ui, browser, col, fit)));
        }
        if !resp.hovered() {
            return None;
        }
        let notches = wheel_notches(ui) as f64;
        (notches != 0.0).then(|| Action::Resize(index, (width + notches * WHEEL_STEP).max(40.0)))
    }
}

/// `RowListClass:OnKeyDown`: PageUp / PageDown scroll by the rows in view.
fn page_keys(ui: &Ui, viewport: Rect) {
    if ui.ctx().memory(|m| m.focused().is_some()) {
        return;
    }
    let page = ((viewport.height() - HEADER_H) / ROW_H).floor().max(1.0) * ROW_H;
    let (up, down) = ui.input(|i| (i.key_pressed(Key::PageUp), i.key_pressed(Key::PageDown)));
    if up {
        ui.scroll_with_delta(Vec2::new(0.0, page));
    }
    if down {
        ui.scroll_with_delta(Vec2::new(0.0, -page));
    }
}

/// The middle-click width: the widest cell or the label (fixed-width text) plus 10, at
/// least 40; or, when `fit` is off, the label plus 10, at least 150.
fn fit_width(ui: &Ui, browser: &Browser, col: ColKind, fit: bool) -> f64 {
    let char_width = ui.fonts_mut(|f| f.layout_no_wrap("0".into(), FontId::monospace(ROW_H), Color32::WHITE).size().x) as f64;
    let text_width = |text: &str| text.chars().count() as f64 * char_width;
    let label = text_width(&column_label(browser, col));
    if !fit {
        return (label + 10.0).max(150.0);
    }
    let rows = browser.view.as_ref().map_or(&[][..], |v| &v.rows[..]);
    let widest = rows.iter().map(|&row| text_width(&browser.cell(row, col, false))).fold(0.0, f64::max);
    (widest.max(label) + 10.0).max(40.0)
}

/// A small triangle pointing up (ascending) or down.
fn sort_arrow(painter: &egui::Painter, center: Pos2, asc: bool) {
    let (tip, base) = if asc { (-3.0, 3.0) } else { (3.0, -3.0) };
    let points = vec![Pos2::new(center.x, center.y + tip), Pos2::new(center.x - 4.0, center.y + base), Pos2::new(center.x + 4.0, center.y + base)];
    painter.add(egui::Shape::convex_polygon(points, Color32::WHITE, Stroke::NONE));
}

/// `BuildColumns`' widths: 50 for `#`, the spec's width, and room for the trailing bytes in hex.
fn column_widths(ui: &Ui, browser: &Browser, cols: &[ColKind]) -> Vec<f32> {
    let spec = browser.spec_cols();
    let hex_width = ui.fonts_mut(|f| f.layout_no_wrap("00 ".into(), FontId::monospace(FONT_SIZE), Color32::WHITE).size().x);
    let (row_size, spec_size) = match (&browser.store, &browser.view) {
        (Some(store), Some(view)) => (store.tables[view.table].row_size, store.tables[view.table].spec_size),
        _ => (0, 0),
    };
    cols.iter()
        .map(|c| match c {
            ColKind::RowNumber => ROW_NUMBER_WIDTH,
            ColKind::Spec(i) => spec.get(*i).map_or(150.0, |s| s.width as f32),
            ColKind::Trailing => row_size.saturating_sub(spec_size) as f32 * hex_width,
        })
        .collect()
}

/// Hex and row numbers use the fixed-width font, as values do while ALT is held.
fn cell_font(col: ColKind, raw: bool) -> FontId {
    match col {
        ColKind::Spec(_) if !raw => FontId::proportional(FONT_SIZE),
        _ => FontId::monospace(FONT_SIZE),
    }
}

/// Text clipped to `rect`, ending in an ellipsis when it doesn't fit.
fn draw_text(painter: &egui::Painter, rect: Rect, text: &str, font: FontId, color: Color32) {
    let mut job = LayoutJob::simple_singleline(text.to_string(), font, color);
    job.wrap = egui::text::TextWrapping { max_width: (rect.width() - 4.0).max(1.0), max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
    let galley = painter.layout_job(job);
    let pos = Align2::LEFT_CENTER.align_size_within_rect(galley.size(), rect.shrink2(Vec2::new(2.0, 0.0))).min;
    painter.with_clip_rect(rect.intersect(painter.clip_rect())).galley(pos, galley, color);
}
