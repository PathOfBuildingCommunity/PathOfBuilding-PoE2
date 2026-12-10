//! Painting a section (`CalcSectionControl:Draw` / `DrawContent`): subsection headers, row
//! labels and the formatted cells.

use eframe::egui::{Color32, FontId, Painter, Pos2, Rect, Ui, pos2, vec2};
use pob_calc::model::ActorRef;

use super::format::format_calc_str;
use super::layout::{HEADER_HEIGHT, LABEL_WIDTH, ROW_HEIGHT};
use super::query::check_flag;
use super::sections::{Control, Section};
use crate::format::{NumberFormat, colored_job, parse_hex_color};

/// `colorCodes.HIGHLIGHT`, used for search matches.
const HIGHLIGHT: &str = "^xFF0000";
/// The pinned/selected cell outline.
pub const SELECTED: Color32 = Color32::from_rgb(64, 255, 64);

/// A cell: section, subsection, row and column indices.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CellId {
    pub section: usize,
    pub sub: usize,
    pub row: usize,
    pub col: usize,
}

impl CellId {
    pub fn cell(&self) -> Option<&'static super::sections::Cell> {
        let section = super::sections::SECTIONS.get(self.section)?;
        section.subs.get(self.sub)?.rows.get(self.row)?.cells.get(self.col)
    }
}

/// What a section is drawn with.
pub struct DrawCtx<'a> {
    pub actor: &'a ActorRef,
    pub player: &'a ActorRef,
    pub num: &'a NumberFormat,
    pub search: &'a str,
    /// The cell whose breakdown is shown.
    pub selected: Option<CellId>,
    /// Overlay panes check every row live rather than using the laid out rows.
    pub overlay: bool,
    /// The dynamic label of the socket group row.
    pub socket_group_label: &'a str,
}

/// Where the interactive parts of a section ended up.
#[derive(Default)]
pub struct Drawn {
    /// Formatted cells and their rectangles.
    pub cells: Vec<(CellId, Rect)>,
    /// Cells holding a control.
    pub controls: Vec<(Control, Rect)>,
    /// Subsection collapse toggles.
    pub toggles: Vec<(usize, Rect)>,
}

/// `DrawContent`: the subsections of `section` from `top`. `enabled` is the section's state
/// and `rows` the shown rows per subsection (`rowData.enabled`).
#[allow(clippy::too_many_arguments)]
pub fn draw_content(
    painter: &Painter,
    index: usize,
    section: &Section,
    x: f32,
    top: f32,
    width: f32,
    enabled: bool,
    rows: &[Vec<bool>],
    collapsed: &[bool],
    ctx: &DrawCtx,
    out: &mut Drawn,
) {
    let colour = escape_colour(section.colour);
    let mut line_y = top;
    let mut primary = true;
    for (sub_index, sub) in section.subs.iter().enumerate() {
        let is_collapsed = collapsed.get(sub_index).copied().unwrap_or(false);
        painter.rect_filled(Rect::from_min_size(pos2(x + 2.0, line_y), vec2(width - 4.0, 2.0)), 0.0, colour);
        let label_x = x + if ctx.overlay { 4.0 } else { 3.0 };
        if enabled {
            let colour_code = if !ctx.overlay && search_match(ctx.search, sub.label) { HIGHLIGHT } else { "^7" };
            let label_width = text(painter, pos2(label_x, line_y + 3.0), Align::Left, 16.0, &format!("{colour_code}{}:", sub.label));
            if let Some(extra) = sub.extra {
                let extra_x = label_x + label_width + if ctx.overlay { 12.0 } else { 10.0 };
                text(painter, pos2(extra_x, line_y + 3.0), Align::Left, 16.0, &format!("^7{}", format_calc_str(extra, ctx.actor, None, ctx.num)));
            }
        } else {
            text(painter, pos2(label_x, line_y + 3.0), Align::Left, 16.0, &format!("^8{}", sub.label));
        }
        painter.rect_filled(Rect::from_min_size(pos2(x + 2.0, line_y + 20.0), vec2(width - 4.0, 2.0)), 0.0, colour);
        if enabled && (sub_index == 0 || !collapsed.first().copied().unwrap_or(false)) {
            out.toggles.push((sub_index, Rect::from_min_size(pos2(x + width - 19.0, line_y + 3.0), vec2(16.0, 16.0))));
        }
        if is_collapsed || !enabled {
            if primary {
                return;
            }
            line_y += 20.0;
            continue;
        }
        line_y += 20.0;
        primary = false;
        let mut shown_rows = 0;
        for (row_index, row) in sub.rows.iter().enumerate() {
            let shown = if ctx.overlay { check_flag(&row.cond, ctx.actor, ctx.player) } else { rows.get(sub_index).and_then(|r| r.get(row_index)).copied().unwrap_or(false) };
            if !shown {
                continue;
            }
            shown_rows += 1;
            let bg = escape_colour(row.bg_col.unwrap_or("^0"));
            if let Some(label) = row_label(row, ctx) {
                let mut colour_code = if ctx.overlay { "^7" } else { row.color.unwrap_or("^7") };
                if !ctx.overlay {
                    painter.rect_filled(Rect::from_min_size(pos2(x + 2.0, line_y + 2.0), vec2(130.0, ROW_HEIGHT)), 0.0, bg);
                    if search_match(ctx.search, &label) {
                        colour_code = HIGHLIGHT;
                    }
                }
                text(painter, pos2(x + 132.0, line_y + 2.0), Align::Right, 16.0, &format!("{colour_code}{label}^7:"));
            }
            let cell_width = sub.col_width.unwrap_or(width - 136.0);
            for (col, cell) in row.cells.iter().enumerate() {
                let cell_x = x + LABEL_WIDTH + cell_width * col as f32;
                let cell_rect = Rect::from_min_size(pos2(cell_x, line_y + 2.0), vec2(cell_width, ROW_HEIGHT));
                painter.rect_filled(Rect::from_min_size(cell_rect.min, vec2(2.0, ROW_HEIGHT)), 0.0, colour);
                if let Some(control) = cell.control {
                    out.controls.push((control, cell_rect));
                    continue;
                }
                let Some(format) = cell.format else { continue };
                let id = CellId { section: index, sub: sub_index, row: row_index, col };
                out.cells.push((id, cell_rect));
                if !ctx.overlay && ctx.selected == Some(id) {
                    painter.rect_filled(Rect::from_min_size(pos2(cell_x + 2.0, cell_rect.min.y), vec2(cell_width - 2.0, ROW_HEIGHT)), 0.0, SELECTED);
                    painter.rect_filled(Rect::from_min_size(pos2(cell_x + 3.0, cell_rect.min.y + 1.0), vec2(cell_width - 4.0, ROW_HEIGHT - 2.0)), 0.0, bg);
                } else {
                    painter.rect_filled(Rect::from_min_size(pos2(cell_x + 2.0, line_y + 2.0), vec2(cell_width - 2.0, ROW_HEIGHT)), 0.0, bg);
                }
                let size = row.text_size.unwrap_or(14.0);
                let clip = Rect::from_min_size(pos2(cell_x + 3.0, cell_rect.min.y), vec2(cell_width - 4.0, ROW_HEIGHT));
                let value = format_calc_str(format, ctx.actor, Some(cell), ctx.num);
                text(&painter.with_clip_rect(clip.intersect(painter.clip_rect())), pos2(clip.min.x + 1.0, clip.min.y + 9.0 - size / 2.0), Align::Left, size, &format!("^7{value}"));
            }
            line_y += ROW_HEIGHT;
        }
        if shown_rows > 0 {
            line_y += 2.0;
        }
    }
}

/// The row label; the socket group row names the group's weapon set.
fn row_label(row: &super::sections::Row, ctx: &DrawCtx) -> Option<String> {
    let label = row.label?;
    let is_group_row = row.cells.first().is_some_and(|c| c.control == Some(Control::MainSocketGroup));
    Some(if is_group_row { ctx.socket_group_label.to_string() } else { label.to_string() })
}

/// `CalcSectionControl:Draw`: border, background and content of a section at `rect`.
#[allow(clippy::too_many_arguments)]
pub fn draw_section(painter: &Painter, index: usize, section: &Section, rect: Rect, enabled: bool, rows: &[Vec<bool>], collapsed: &[bool], ctx: &DrawCtx, out: &mut Drawn) {
    painter.rect_filled(rect, 0.0, escape_colour(section.colour));
    painter.rect_filled(rect.shrink(2.0), 0.0, Color32::from_gray(26));
    draw_content(painter, index, section, rect.min.x, rect.min.y, rect.width(), enabled, rows, collapsed, ctx, out);
}

/// The height a section takes as an overlay pane (`GetOverlayHeight`).
pub fn overlay_height(section: &Section, enabled: bool, collapsed: &[bool], check: impl Fn(&super::sections::Cond) -> bool) -> f32 {
    let mut height = 28.0;
    for (i, sub) in section.subs.iter().enumerate() {
        height += HEADER_HEIGHT;
        if !collapsed.get(i).copied().unwrap_or(false) && enabled {
            height += sub.rows.iter().filter(|r| check(&r.cond)).count() as f32 * ROW_HEIGHT;
            height += 2.0;
        } else if i == 0 {
            break;
        }
    }
    height
}

/// `CalcsTab:SearchMatch`: a case-insensitive pattern search, empty searches match nothing.
pub fn search_match(search: &str, text: &str) -> bool {
    if search.is_empty() {
        return false;
    }
    let text = text.to_lowercase();
    let search = search.to_lowercase();
    matches!(pob_lua_pattern::try_find(text.as_bytes(), search.as_bytes(), 1, false), Ok(Some(_)))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Right,
}

/// `DrawString` with colour escapes; returns the text width. Lua sizes are line heights, so
/// the font is a little smaller.
pub fn text(painter: &Painter, pos: Pos2, align: Align, size: f32, text: &str) -> f32 {
    let galley = painter.layout_job(colored_job(text, font(size), Color32::WHITE));
    let width = galley.size().x;
    let x = if align == Align::Right { pos.x - width } else { pos.x };
    painter.galley(pos2(x, pos.y), galley, Color32::WHITE);
    width
}

pub fn text_width(ui: &Ui, size: f32, text: &str) -> f32 {
    ui.fonts_mut(|f| f.layout_job(colored_job(text, font(size), Color32::WHITE)).size().x)
}

pub fn font(size: f32) -> FontId {
    FontId::proportional(size - 2.0)
}

/// The colour of a `^xRRGGBB` or `^N` escape.
pub fn escape_colour(code: &str) -> Color32 {
    let digits = code.trim_start_matches('^');
    if let Some(hex) = digits.strip_prefix('x') {
        return parse_hex_color(hex).unwrap_or(Color32::WHITE);
    }
    match digits {
        "0" => Color32::BLACK,
        _ => Color32::WHITE,
    }
}
