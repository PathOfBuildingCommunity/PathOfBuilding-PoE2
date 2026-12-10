//! `Tooltip:Draw`: the shading, header, lines and borders of a laid-out tooltip, shown
//! beside a hovered control, at a fixed spot, or inline in a panel.

use std::sync::Arc;

use eframe::egui::{Color32, Context, FontId, Galley, Id, LayerId, Order, Painter, Pos2, Rect, Response, Sense, Ui, Vec2, pos2, vec2};

use super::columns::{self, AddLine, BORDER_WIDTH, Columns, Frame, Options, Placed, Sheet, font_of};
use super::{Doc, Entry, Font, LineBackground, art, header, placement};
use crate::format::colored_job;
use crate::widgets::{Prefs, bitmap_font};

/// Shows `doc` beside `response` while it is hovered: right of it, else left, kept inside
/// the window.
pub fn hover(response: &Response, doc: &Doc) {
    if !response.hovered() || doc.is_empty() {
        return;
    }
    let ctx = &response.ctx;
    let laid = Laid::new(ctx, doc);
    let viewport = ctx.content_rect();
    let pos = placement::beside(response.rect, vec2(laid.w, laid.h), viewport);
    let painter = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::NULL.with("pob_tooltip")));
    laid.draw(ctx, &painter, pos, viewport, true);
}

/// Shows `doc` inside `viewport` with its top left corner where `place` puts it, given the
/// tooltip's `GetDynamicSize`.
pub fn show_at(ctx: &Context, doc: &Doc, viewport: Rect, place: impl FnOnce(Vec2) -> Pos2) {
    if doc.is_empty() {
        return;
    }
    let laid = Laid::new(ctx, doc);
    let pos = place(laid.dynamic_size(ctx, viewport));
    let painter = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::NULL.with("pob_tooltip")));
    laid.draw(ctx, &painter, pos, viewport, false);
}

/// Draws `doc` at the cursor of `ui`, taking its space; clickable lines highlight under the
/// pointer. Returns the entry of the clickable line clicked with any mouse button (the
/// `*BUTTON` key events Lua's tooltip toggles take).
pub fn inline(ui: &mut Ui, doc: &Doc) -> Option<usize> {
    let ctx = ui.ctx().clone();
    let laid = Laid::new(&ctx, doc);
    let viewport = ctx.content_rect();
    let layout = laid.columns(&ctx, viewport);
    let (rect, _) = ui.allocate_exact_size(vec2(layout.total_width(laid.w), layout.max_column_height), Sense::hover());
    let drawn = laid.draw(&ctx, ui.painter(), rect.min, viewport, false);
    let mut clicked = None;
    for (i, (entry, bounds)) in drawn.bounds.into_iter().enumerate() {
        let response = ui.interact(bounds, ui.scope_id().with(("tooltip_line", i)), Sense::click());
        if response.hovered() {
            ui.painter().rect_filled(bounds, 0.0, Color32::from_white_alpha(20));
        }
        if response.clicked() || response.secondary_clicked() || response.middle_clicked() {
            clicked = Some(entry);
        }
    }
    clicked
}

/// A tooltip measured for drawing: its lines as `Tooltip.lines`, and `GetSize` with the
/// title widened for its header art.
struct Laid<'a> {
    doc: &'a Doc,
    sheet: Sheet,
    recipe: Vec<String>,
    flavour: bool,
    animate: bool,
    /// The header art drawn, when there is any (`headerConfigs` key or `GEM`).
    header: Option<String>,
    title_y_offset: f32,
    w: f32,
    h: f32,
}

struct Drawn {
    bounds: Vec<(usize, Rect)>,
}

impl<'a> Laid<'a> {
    fn new(ctx: &Context, doc: &'a Doc) -> Self {
        let prefs = Prefs::get(ctx);
        let flavour = prefs.show_flavour_text;
        let measure = measurer(ctx);
        let sheet = sheet(doc, flavour, &measure);
        let recipe: Vec<String> = doc.recipe.iter().map(|o| o.name.clone()).collect();
        let options = Options { recipe: &recipe, min_width: doc.min_width, show_flavour_text: flavour };
        let (mut w, h) = columns::get_size(&sheet, &options, &measure);
        let title = sheet.lines.first().and_then(|l| l.text.as_deref().map(|t| (l, t)));
        let header = doc.header_key().filter(|_| flavour && title.is_some());
        let mut title_y_offset = 0.0;
        if let (Some(key), Some((line, text))) = (&header, title) {
            w = w.max(measure(line.size, line.font, text) + 50.0);
            title_y_offset = header::config_for(key).text_y_offset;
        }
        Self { doc, sheet, recipe, flavour, animate: prefs.show_animations, header, title_y_offset, w, h }
    }

    fn options(&self) -> Options<'_> {
        Options { recipe: &self.recipe, min_width: self.doc.min_width, show_flavour_text: self.flavour }
    }

    fn columns(&self, ctx: &Context, viewport: Rect) -> Columns {
        let frame = Frame { x: 0.0, y: 0.0, w: self.w, h: self.h, viewport_height: viewport.height() };
        columns::calculate_columns(&self.sheet, &self.options(), self.title_y_offset, frame, &measurer(ctx))
    }

    /// `GetDynamicSize`.
    fn dynamic_size(&self, ctx: &Context, viewport: Rect) -> Vec2 {
        let offset = self.header.as_deref().map(|key| header::config_for(key).text_y_offset);
        let (w, h) = columns::get_dynamic_size(&self.sheet, &self.options(), offset, viewport.height(), &measurer(ctx));
        vec2(w, h)
    }

    fn draw(&self, ctx: &Context, painter: &Painter, pos: Pos2, viewport: Rect, hovering: bool) -> Drawn {
        let layout = self.columns(ctx, viewport);
        let total_width = layout.total_width(self.w);
        let tt_x = if hovering { placement::fit_columns(pos.x, total_width, layout.columns, viewport) } else { pos.x };
        let origin = pos2(tt_x, pos.y);
        let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(origin + vec2(x, y), vec2(w, h));
        painter.rect_filled(at(0.0, BORDER_WIDTH, total_width - BORDER_WIDTH, layout.max_column_height - 2.0 * BORDER_WIDTH), 0.0, Color32::from_black_alpha(217));
        if let Some(key) = &self.header {
            header::paint(painter, self.doc, key, origin.x, origin.y, self.w, self.animate);
        }
        let mut bounds = Vec::new();
        let mut first_separator_skipped = false;
        for placed in &layout.stack {
            match placed {
                Placed::Text { line, x, y, centered, bounds: line_bounds } => {
                    let line = &self.sheet.lines[*line];
                    if let Some(background) = line.background.and_then(|b| art::asset(ctx, background_file(b))) {
                        art::paint(painter, background, at(4.0, y - 1.0, self.w - 8.0, line.size + 3.0), Color32::WHITE);
                    }
                    let text_rect = draw_text(painter, origin + vec2(*x, *y), line.size, font_of(line, self.flavour), line.text.as_deref().unwrap_or_default(), *centered);
                    if line.strike {
                        painter.rect_filled(Rect::from_min_size(pos2(text_rect.min.x, origin.y + y + line.size / 2.0), vec2(text_rect.width(), 1.0)), 0.0, Color32::from_rgba_unmultiplied(191, 191, 191, 89));
                    }
                    if let Some(b) = line_bounds {
                        bounds.push((line.entry, at(b.x, b.y, b.w, b.h)));
                    }
                }
                Placed::Title { line, x, y } => {
                    let line = &self.sheet.lines[*line];
                    draw_text(painter, origin + vec2(*x, *y), line.size, font_of(line, self.flavour), line.text.as_deref().unwrap_or_default(), false);
                }
                Placed::OilName { text, x, y, size } => {
                    let font = if self.flavour { Font::Fontin } else { Font::Var };
                    draw_text(painter, origin + vec2(*x, *y), *size, font, text, false);
                }
                Placed::OilIcon { oil, x, y, size } => {
                    if let Some(image) = self.doc.recipe.get(*oil).and_then(|o| o.image) {
                        art::paint(painter, image, at(*x, *y, *size, *size), Color32::WHITE);
                    }
                }
                Placed::SeparatorImage { x, y, w, h } => {
                    let key = self.doc.header_key().unwrap_or_default();
                    if !first_separator_skipped && header::skips_first_separator(&key) {
                        first_separator_skipped = true;
                        continue;
                    }
                    if let Some(image) = art::asset(ctx, header::separator_file(&key)) {
                        art::paint(painter, image, at(*x, *y, *w, *h), Color32::WHITE);
                    }
                }
                Placed::Divider { x, y, w, h } => {
                    painter.rect_filled(at(*x, *y, *w, *h), 0.0, self.doc.color);
                }
            }
        }
        self.borders(painter, origin, &layout);
        self.children(ctx, painter, origin, viewport);
        Drawn { bounds }
    }

    fn borders(&self, painter: &Painter, origin: Pos2, layout: &Columns) {
        let extra = layout.extra_width(self.w);
        let height = layout.max_column_height;
        let bar = |x: f32, y: f32, w: f32, h: f32| painter.rect_filled(Rect::from_min_size(origin + vec2(x, y), vec2(w, h)), 0.0, self.doc.color);
        for i in 0..=layout.columns {
            let x = if i > 0 { self.w + (i - 1) as f32 * extra - BORDER_WIDTH } else { 0.0 };
            bar(x, 0.0, BORDER_WIDTH, height);
        }
        let total = layout.total_width(self.w);
        bar(0.0, 0.0, total, BORDER_WIDTH);
        bar(0.0, height - BORDER_WIDTH, total, BORDER_WIDTH);
    }

    fn children(&self, ctx: &Context, painter: &Painter, origin: Pos2, viewport: Rect) {
        if self.doc.children.is_empty() {
            return;
        }
        let children: Vec<Laid> = self.doc.children.iter().filter(|c| !c.is_empty()).map(|c| Laid::new(ctx, c)).collect();
        let sizes: Vec<Vec2> = children.iter().map(|c| vec2(c.w, c.h)).collect();
        let heights: Vec<f32> = children.iter().map(|c| c.dynamic_size(ctx, viewport).y).collect();
        let spots = placement::children(origin, self.w, &sizes, &heights, viewport);
        for (child, pos) in children.iter().zip(spots) {
            child.draw(ctx, painter, pos, viewport, false);
        }
    }
}

/// `DrawString` left-aligned at `pos`, or centred on it; returns the text's extent.
fn draw_text(painter: &Painter, pos: Pos2, size: f32, font: Font, text: &str, centered: bool) -> Rect {
    if let Some(face) = font.bitmap()
        && let Some(width) = bitmap_font::width(face, size, text)
        && let Some(rect) = bitmap_font::draw(painter, face, pos2(if centered { pos.x - width / 2.0 } else { pos.x }, pos.y), size, text)
    {
        return rect;
    }
    let galley = galley(painter.ctx(), size, font, text);
    let gs = galley.size();
    let x = if centered { pos.x - gs.x / 2.0 } else { pos.x };
    let rect = Rect::from_min_size(pos2(x, pos.y + (size - gs.y) / 2.0), gs);
    painter.galley(rect.min, galley, Color32::WHITE);
    rect
}

/// `AddLine` / `AddSeparator` for each entry: separators are images when the tooltip has a
/// header, and lines wrap at `max_width`.
fn sheet(doc: &Doc, flavour: bool, measure: &columns::Measure) -> Sheet {
    let mut sheet = Sheet::default();
    for (entry, item) in doc.entries.iter().enumerate() {
        match item {
            Entry::Text(line) => {
                let font = if flavour { line.font } else { Font::Var };
                let add = AddLine { size: line.size, text: &line.text, font, centered: line.centered, background: line.background, clickable: line.clickable, strike: line.strike, entry };
                sheet.add_line(add, doc.max_width, measure);
            }
            Entry::Separator(size) => sheet.add_separator(*size, doc.header.is_some(), entry),
        }
    }
    sheet
}

fn measurer(ctx: &Context) -> impl Fn(f32, Font, &str) -> f32 + '_ {
    move |size, font, text| font.bitmap().and_then(|face| bitmap_font::width(face, size, text)).unwrap_or_else(|| galley(ctx, size, font, text).size().x)
}

fn galley(ctx: &Context, size: f32, font: Font, text: &str) -> Arc<Galley> {
    let mut job = colored_job(text, FontId::proportional((size - 2.0).max(6.0)), Color32::WHITE);
    if font.italic() {
        for section in &mut job.sections {
            section.format.italics = true;
        }
    }
    ctx.fonts_mut(|f| f.layout_job(job))
}

fn background_file(background: LineBackground) -> &'static str {
    match background {
        LineBackground::GemMod => "gemhovermodbg.png",
        LineBackground::Desecrated => "hovermodbgabyss.png",
    }
}
