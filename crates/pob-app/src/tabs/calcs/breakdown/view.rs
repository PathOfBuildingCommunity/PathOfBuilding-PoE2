//! Drawing the breakdown popup (`CalcBreakdownControl:Draw`): measured like the Lua control,
//! placed beside its cell and scrolled with the mouse wheel when taller than the view.

use std::sync::OnceLock;

use eframe::egui::{self, Color32, Context, Id, Order, Pos2, Rect, Sense, TextureHandle, Ui, pos2, vec2};
use pob_lua_pattern::try_find;

use super::{CellTip, PopupSection, PopupTable};
use crate::format::{NumberFormat, colored_job, format_num_sep};
use crate::tabs::calcs::view::{Align, font, text, text_width};
use crate::widgets::scroll::{BAR_WIDTH, ScrollBar};

/// `pinnedColour` and `borderColour` of the Calcs tab's popup.
pub const PINNED: Color32 = Color32::from_rgb(64, 255, 64);
pub const BORDER: Color32 = Color32::from_rgb(84, 168, 84);
const SEPARATOR: Color32 = Color32::from_gray(128);
const BORDER_THICKNESS: f32 = 2.0;
/// The scroll bar's step per arrow click.
const SCROLL_STEP: f32 = 80.0;
const RADIUS_SIZE: (f32, f32) = (8.0 + 1920.0 / 4.0, 4.0 + 1080.0 / 4.0);
/// The side of the node viewer, its 2px white border included.
pub const NODE_VIEWER: f32 = 304.0;

/// Draws the tooltips of item and node cells.
pub type RichTip<'a> = dyn Fn(&mut Ui, &CellTip) + 'a;

/// The measured popup: each section's offset and height, table column widths and the
/// content size.
pub struct PopupLayout {
    offsets: Vec<(f32, f32)>,
    column_widths: Vec<Vec<Option<f32>>>,
    table_widths: Vec<f32>,
    pub content_width: f32,
    pub content_height: f32,
}

/// The size calculation of `SetBreakdownData`.
pub fn measure(ui: &Ui, sections: &[PopupSection], num: &NumberFormat) -> PopupLayout {
    let mut content_width: f32 = 0.0;
    let mut offset = 2.0;
    let mut offsets = Vec::new();
    let mut column_widths = Vec::new();
    let mut table_widths = Vec::new();
    for section in sections {
        let (width, height) = match section {
            PopupSection::Text(lines) => {
                let width = lines.iter().map(|l| text_width(ui, 16.0, &format_num_sep(l, num)) + 8.0).fold(0.0, f32::max);
                column_widths.push(Vec::new());
                table_widths.push(0.0);
                (width, lines.len() as f32 * 16.0 + 4.0)
            }
            PopupSection::Table(table) => {
                let widths: Vec<Option<f32>> = table
                    .columns
                    .iter()
                    .map(|col| {
                        let values = table.rows.iter().filter_map(|r| r.get(&col.key));
                        values.map(|v| (text_width(ui, 16.0, &col.label) + 6.0).max(text_width(ui, 12.0, &cell_text(v, num)) + 6.0)).reduce(f32::max)
                    })
                    .collect();
                let width = 4.0 + widths.iter().flatten().sum::<f32>();
                let mut height = table.rows.len() as f32 * 14.0 + 20.0;
                if let Some(label) = &table.label {
                    content_width = content_width.max(6.0 + text_width(ui, 16.0, &format!("{label}:")));
                    height += 16.0;
                }
                if let Some(footer) = &table.footer {
                    content_width = content_width.max(6.0 + text_width(ui, 12.0, footer));
                    height += 12.0 * (footer.matches('\n').count() as f32 + 1.0);
                }
                column_widths.push(widths);
                table_widths.push(width);
                (width, height)
            }
            PopupSection::Radius(_) => {
                column_widths.push(Vec::new());
                table_widths.push(RADIUS_SIZE.0);
                RADIUS_SIZE
            }
        };
        content_width = content_width.max(width);
        offsets.push((offset, height));
        offset += height + 8.0;
    }
    PopupLayout { offsets, column_widths, table_widths, content_width, content_height: offset - 6.0 }
}

/// Draws the popup beside `anchor` within `view`; returns its rectangle.
#[allow(clippy::too_many_arguments)]
pub fn show(
    ctx: &Context,
    id: Id,
    sections: &[PopupSection],
    layout: &PopupLayout,
    anchor: Rect,
    view: Rect,
    border: Color32,
    scroll: &mut f32,
    num: &NumberFormat,
    rich_tip: &RichTip,
) -> Rect {
    let overflow = layout.content_height > view.height();
    let width = layout.content_width + if overflow { BAR_WIDTH } else { 0.0 };
    let height = if overflow { view.height() } else { layout.content_height };
    let mut x = anchor.max.x + 5.0;
    let y = anchor.min.y.min(view.max.y - height);
    if x + width > view.max.x {
        x = view.min.x.max(anchor.min.x - 5.0 - width);
    }
    let rect = Rect::from_min_size(pos2(x, y), vec2(width, height));
    let max_scroll = (layout.content_height - height).max(0.0);
    egui::Area::new(id).order(Order::Foreground).fixed_pos(rect.min).interactable(true).show(ctx, |ui| {
        let (rect, response) = ui.allocate_exact_size(rect.size(), Sense::hover());
        if response.hovered() {
            *scroll = (*scroll - ui.input(|i| i.smooth_scroll_delta.y)).clamp(0.0, max_scroll);
        }
        *scroll = scroll.clamp(0.0, max_scroll);
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect.shrink(BORDER_THICKNESS), 0.0, Color32::BLACK);
        let top = rect.min.y - *scroll;
        for (i, section) in sections.iter().enumerate() {
            let (offset, section_height) = layout.offsets[i];
            let y = top + offset;
            if y > rect.max.y || y + section_height < rect.min.y {
                continue;
            }
            match section {
                PopupSection::Text(lines) => {
                    for (n, line) in lines.iter().enumerate() {
                        text(&painter, pos2(rect.min.x + 4.0, y + 2.0 + n as f32 * 16.0), Align::Left, 16.0, &format_num_sep(line, num));
                    }
                }
                PopupSection::Table(table) => {
                    let widths = &layout.column_widths[i];
                    draw_table(ui, &painter, pos2(rect.min.x, y), section_height, layout.table_widths[i], table, widths, num, view, rich_tip);
                }
                PopupSection::Radius(radius) => draw_radius(ui, &painter, pos2(rect.min.x, y), *radius),
            }
        }
        if overflow {
            let inner = 2.0 * BORDER_THICKNESS;
            let bar = Rect::from_min_size(pos2(rect.max.x - BORDER_THICKNESS - BAR_WIDTH, rect.min.y + BORDER_THICKNESS), vec2(BAR_WIDTH, rect.height() - inner));
            ScrollBar::new(id.with("scroll_bar"), SCROLL_STEP).show(ui, bar, layout.content_height - inner, height - inner, scroll);
        }
        painter.rect_stroke(rect.shrink(BORDER_THICKNESS / 2.0), 0.0, egui::Stroke::new(BORDER_THICKNESS, border), egui::StrokeKind::Middle);
    });
    rect
}

/// `DrawBreakdownTable`.
#[allow(clippy::too_many_arguments)]
fn draw_table(
    ui: &Ui,
    painter: &egui::Painter,
    origin: Pos2,
    height: f32,
    width: f32,
    table: &PopupTable,
    widths: &[Option<f32>],
    num: &NumberFormat,
    view: Rect,
    rich_tip: &RichTip,
) {
    let mut y = origin.y;
    if let Some(label) = &table.label {
        text(painter, pos2(origin.x + 2.0, y), Align::Left, 16.0, &format!("^7{label}:"));
        y += 16.0;
    }
    let separator_height = height - if table.label.is_some() { 16.0 } else { 0.0 } - if table.footer.is_some() { 12.0 } else { 0.0 };
    let mut col_x = origin.x + 4.0;
    let mut columns = Vec::new();
    for (index, (col, width)) in table.columns.iter().zip(widths).enumerate() {
        let Some(width) = width else { continue };
        if index > 0 {
            painter.rect_filled(Rect::from_min_size(pos2(col_x - 2.0, y), vec2(1.0, separator_height)), 0.0, SEPARATOR);
        }
        text(painter, pos2(col_x, y + 2.0), Align::Left, 16.0, &col.label);
        columns.push((col, col_x, *width));
        col_x += width;
    }
    let mut row_y = y + 20.0;
    for (row_index, row) in table.rows.iter().enumerate() {
        painter.rect_filled(Rect::from_min_size(pos2(origin.x + 2.0, row_y - 1.0), vec2(width - 4.0, 1.0)), 0.0, SEPARATOR);
        for (col, x, col_width) in &columns {
            let Some(value) = row.get(&col.key) else { continue };
            let numeric = is_numeric(value);
            let shown = if numeric { format_num_sep(value, num) } else { value.to_string() };
            if numeric && col.right {
                text(painter, pos2(x + col_width - 4.0, row_y + 1.0), Align::Right, 12.0, &format!("^7{shown}"));
            } else {
                text(painter, pos2(*x, row_y + 1.0), Align::Left, 12.0, &format!("^7{shown}"));
            }
            let Some(tip) = row.tips.get(&col.key) else { continue };
            let cell = Rect::from_min_size(pos2(*x, row_y), vec2(*col_width, 14.0));
            let response = ui.interact(cell, ui.scope_id().with(("breakdown_cell", row_index, &col.key)), Sense::hover());
            if response.hovered() {
                painter.rect_filled(Rect::from_min_size(pos2(x - 2.0, row_y - 1.0), vec2(*col_width, 1.0)), 0.0, Color32::GREEN);
                painter.rect_filled(Rect::from_min_size(pos2(x - 2.0, row_y + 13.0), vec2(*col_width, 1.0)), 0.0, Color32::GREEN);
            }
            match tip {
                CellTip::Node(_) if response.hovered() => node_viewer(ui.ctx(), tip, *x, *col_width, row_y, view, rich_tip),
                CellTip::Node(_) => {}
                _ => {
                    response.on_hover_ui(|ui| tip_ui(ui, tip, rich_tip));
                }
            }
        }
        row_y += 14.0;
    }
    if let Some(footer) = &table.footer {
        text(painter, pos2(origin.x + 2.0, row_y), Align::Left, 12.0, &format!("^7{footer}"));
    }
}

/// The table's display rule: values without letters, or with " to " or parentheses, get
/// thousands separators (and right alignment in right-aligned columns).
pub fn is_numeric(value: &str) -> bool {
    let has = |pat: &str| matches!(try_find(value.as_bytes(), pat.as_bytes(), 1, false), Ok(Some(_)));
    !has("%a") || value.contains(" to ") || has("%b()")
}

/// A cell as drawn.
pub fn cell_text(value: &str, num: &NumberFormat) -> String {
    if is_numeric(value) { format_num_sep(value, num) } else { value.to_string() }
}

fn tip_ui(ui: &mut Ui, tip: &CellTip, rich_tip: &RichTip) {
    let CellTip::Lines(lines) = tip else { return rich_tip(ui, tip) };
    for (size, line) in lines {
        ui.label(colored_job(line, font(*size), Color32::WHITE));
    }
}

/// The node viewer beside the hovered cell: 304 square, on the cell's right unless that
/// leaves `view`.
fn node_viewer(ctx: &Context, tip: &CellTip, col_x: f32, col_width: f32, row_y: f32, view: Rect, rich_tip: &RichTip) {
    let mut x = col_x + col_width + 5.0;
    if view.max.x < x + NODE_VIEWER {
        x = col_x - NODE_VIEWER - 5.0;
    }
    let y = row_y.min(view.max.y - NODE_VIEWER);
    egui::Area::new(Id::unique("calcs_breakdown_node_viewer")).order(Order::Tooltip).fixed_pos(pos2(x, y)).interactable(false).show(ctx, |ui| rich_tip(ui, tip));
}

/// `DrawRadiusVisual`: the range guide with the area drawn in the game's perspective.
fn draw_radius(ui: &Ui, painter: &egui::Painter, origin: Pos2, radius: f64) {
    let (width, height) = RADIUS_SIZE;
    let frame = Rect::from_min_size(pos2(origin.x + 2.0, origin.y), vec2(width - 4.0, height));
    painter.rect_filled(frame, 0.0, Color32::WHITE);
    let area = Rect::from_min_size(pos2(origin.x + 4.0, origin.y + 2.0), vec2(width - 8.0, height - 4.0));
    let textures = guide_textures(ui.ctx());
    let uv = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
    match &textures.0 {
        Some(guide) => painter.image(guide.id(), area, uv, Color32::from_gray(191)),
        None => painter.rect_filled(area, 0.0, Color32::from_gray(60)),
    };
    let points: Vec<Pos2> = (0..2400)
        .map(|i| {
            let r = (i as f64 * 0.15).to_radians();
            let (sx, sy) = world_to_screen(r.sin() * radius, r.cos() * radius, area.width() as f64, area.height() as f64);
            pos2(area.min.x + sx as f32, area.min.y + sy as f32)
        })
        .collect();
    painter.with_clip_rect(area).add(egui::Shape::convex_polygon(points, Color32::from_rgba_unmultiplied(128, 255, 128, 84), egui::Stroke::NONE));
    if let Some(overlay) = &textures.1 {
        painter.image(overlay.id(), area, uv, Color32::WHITE);
    }
}

/// `main:WorldToScreen` at ground level.
fn world_to_screen(x: f64, y: f64, width: f64, height: f64) -> (f64, f64) {
    let cos45 = (std::f64::consts::PI / 4.0).cos();
    let (sin35, cos35) = (std::f64::consts::PI * 0.195).sin_cos();
    let cx = (x - y) * cos45;
    let cy = -5.33 - (y + x) * cos45 * cos35;
    let cz = 122.0 + (y + x) * cos45 * sin35;
    ((width * 0.5 + cx / cz * 1.27 * height).round(), (height * 0.5 + cy / cz * 1.27 * height).round())
}

/// `Assets/range_guide.png` and `Assets/game_ui_small.png`, loaded once.
fn guide_textures(ctx: &Context) -> &'static (Option<TextureHandle>, Option<TextureHandle>) {
    static TEXTURES: OnceLock<(Option<TextureHandle>, Option<TextureHandle>)> = OnceLock::new();
    TEXTURES.get_or_init(|| {
        let load = |name: &str| {
            let image = image::open(pob_data::paths::ui_asset(name)).ok()?.to_rgba8();
            let size = [image.width() as usize, image.height() as usize];
            let color = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
            Some(ctx.load_texture(name, color, egui::TextureOptions::LINEAR))
        };
        (load("range_guide.png"), load("game_ui_small.png"))
    })
}
