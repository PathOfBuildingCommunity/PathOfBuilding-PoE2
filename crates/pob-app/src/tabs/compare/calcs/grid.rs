//! The section cards of the Calcs view (`CompareTab:DrawCalcs`): which sections, subsections
//! and rows are shown, how the cards stack into columns, and painting both builds' values.

use eframe::egui::{Color32, Painter, Rect, Ui, pos2, vec2};

use super::diff::{Side, extra_matches, row_matches};
use crate::build::state::guarded;
use crate::format::{ColorCode, NumberFormat};
use crate::tabs::calcs::format::format_calc_str;
use crate::tabs::calcs::query::check_flag;
use crate::tabs::calcs::sections::{Row, SECTIONS, Section};
use crate::tabs::calcs::view::{Align, CellId, SELECTED, escape_colour, text, text_width};

const MAX_CARD_WIDTH: f32 = 400.0;
const LABEL_WIDTH: f32 = 132.0;
const SEP_WIDTH: f32 = 2.0;
const HEADER_HEIGHT: f32 = 22.0;
const ROW_HEIGHT: f32 = 18.0;
const CARD_GAP: f32 = 8.0;
const BASE_X: f32 = 4.0;
const BASE_Y: f32 = 4.0;

/// A section card: the index into `SECTIONS` and its shown subsections.
pub struct Card {
    pub section: usize,
    pub subs: Vec<CardSub>,
}

/// A shown subsection and the indices of its shown rows.
pub struct CardSub {
    pub sub: usize,
    pub rows: Vec<usize>,
}

impl Card {
    fn def(&self) -> &'static Section {
        &SECTIONS[self.section]
    }

    fn height(&self) -> f32 {
        2.0 + self.subs.iter().map(|s| HEADER_HEIGHT + s.rows.len() as f32 * ROW_HEIGHT + if s.rows.is_empty() { 0.0 } else { 2.0 }).sum::<f32>()
    }
}

/// What the grid drew: the hovered row and where the hovered and pinned rows are.
#[derive(Default)]
pub struct Drawn {
    pub hovered: Option<(CellId, Rect)>,
    pub pinned: Option<Rect>,
}

/// The cards to show. A section shows when its conditions hold for the primary build; a row
/// when either build shows it and, with `only_differences`, when the builds differ in it.
pub fn cards(primary: &Side, compare: &Side, only_differences: bool, num: &NumberFormat) -> Vec<Card> {
    SECTIONS
        .iter()
        .enumerate()
        .skip(1) // "View Skill Details" is the skill header above the grid.
        .filter(|(_, section)| check_flag(section.cond(), &primary.actor, &primary.env.player))
        .filter_map(|(index, section)| {
            let subs: Vec<CardSub> = section
                .subs
                .iter()
                .enumerate()
                .filter_map(|(sub_index, sub)| {
                    let rows: Vec<usize> = sub.rows.iter().enumerate().filter(|(_, row)| row_shown(row, primary, compare, only_differences, num)).map(|(i, _)| i).collect();
                    let differs = || only_differences && !guarded(|| extra_matches(sub, primary, compare, num)).unwrap_or(false);
                    (!rows.is_empty() || differs()).then_some(CardSub { sub: sub_index, rows })
                })
                .collect();
            (!subs.is_empty()).then_some(Card { section: index, subs })
        })
        .collect()
}

/// The card width for a grid `width` wide.
pub fn card_width(width: f32) -> f32 {
    MAX_CARD_WIDTH.min(width - 16.0)
}

/// Places each card at the top of the shortest of `columns` columns; returns the card
/// positions (column, y) and the bottom of the tallest column.
pub fn stack(heights: &[f32], columns: usize, base_y: f32) -> (Vec<(usize, f32)>, f32) {
    let mut bottoms = vec![base_y; columns.max(1)];
    let mut max_y = base_y;
    let positions = heights
        .iter()
        .map(|height| {
            let (col, y) = bottoms.iter().copied().enumerate().fold((0, f32::MAX), |best, (c, y)| if y < best.1 { (c, y) } else { best });
            bottoms[col] = y + height + CARD_GAP;
            max_y = max_y.max(bottoms[col]);
            (col, y)
        })
        .collect();
    (positions, max_y)
}

/// The total height of the grid's content for cards laid out `width` wide.
pub fn content_height(cards: &[Card], width: f32) -> f32 {
    let heights: Vec<f32> = cards.iter().map(Card::height).collect();
    stack(&heights, columns(width), BASE_Y).1 + 26.0
}

/// Paints the cards inside `rect` (the scrolled content) and reports row hover.
pub fn paint(ui: &Ui, rect: Rect, cards: &[Card], primary: &Side, compare: &Side, pinned: Option<CellId>, num: &NumberFormat) -> Drawn {
    let painter = ui.painter();
    let card_w = card_width(rect.width());
    let heights: Vec<f32> = cards.iter().map(Card::height).collect();
    let (positions, _) = stack(&heights, columns(rect.width()), BASE_Y);
    let mut drawn = Drawn::default();
    for ((card, &height), (col, y)) in cards.iter().zip(&heights).zip(positions) {
        let card_rect = Rect::from_min_size(rect.min + vec2(BASE_X + (card_w + CARD_GAP) * col as f32, y), vec2(card_w, height));
        if !ui.is_rect_visible(card_rect) {
            continue;
        }
        paint_card(ui, painter, card, card_rect, primary, compare, pinned, num, &mut drawn);
    }
    drawn
}

fn row_shown(row: &Row, primary: &Side, compare: &Side, only_differences: bool, num: &NumberFormat) -> bool {
    let Some(cell) = row.cells.first().filter(|c| row.label.is_some() && c.format.is_some()) else { return false };
    let primary_shown = check_flag(&row.cond, &primary.actor, &primary.env.player);
    let compare_shown = check_flag(&row.cond, &compare.actor, &compare.env.player);
    if !primary_shown && !compare_shown {
        return false;
    }
    if only_differences && primary_shown && compare_shown {
        return !guarded(|| row_matches(cell, primary, compare, num)).unwrap_or(false);
    }
    true
}

fn columns(width: f32) -> usize {
    ((width / (card_width(width) + CARD_GAP)).floor() as usize).max(1)
}

#[allow(clippy::too_many_arguments)]
fn paint_card(ui: &Ui, painter: &Painter, card: &Card, rect: Rect, primary: &Side, compare: &Side, pinned: Option<CellId>, num: &NumberFormat, drawn: &mut Drawn) {
    let section = card.def();
    let colour = escape_colour(section.colour);
    let (x, width) = (rect.min.x, rect.width());
    let value_width = ((width - 140.0) / 2.0).floor();
    let value_x = [LABEL_WIDTH + SEP_WIDTH * 2.0, LABEL_WIDTH + SEP_WIDTH * 3.0 + value_width];
    painter.rect_filled(rect, 0.0, colour);
    painter.rect_filled(rect.shrink(2.0), 0.0, Color32::from_gray(26));
    let mut line_y = rect.min.y;
    for card_sub in &card.subs {
        let sub = &section.subs[card_sub.sub];
        let band = |y: f32| Rect::from_min_size(pos2(x + 2.0, y), vec2(width - 4.0, 2.0));
        painter.rect_filled(band(line_y), 0.0, colour);
        let label = format!("{}:", sub.label);
        text(painter, pos2(x + 3.0, line_y + 3.0), Align::Left, 16.0, &format!("^7{label}"));
        if let Some(extra) = sub.extra {
            let extra_x = x + 3.0 + text_width(ui, 16.0, &label) + 8.0;
            let values = [primary, compare].map(|side| guarded(|| format_calc_str(extra, &side.actor, None, num)).ok());
            if let [Some(p), Some(c)] = values {
                let line = format!("{}{p}  ^8|  {}{c}", ColorCode::Positive.escape(), ColorCode::Warning.escape());
                text(painter, pos2(extra_x, line_y + 3.0), Align::Left, 16.0, &line);
            }
        }
        painter.rect_filled(band(line_y + 20.0), 0.0, colour);
        line_y += HEADER_HEIGHT;
        for &row_index in &card_sub.rows {
            let id = CellId { section: card.section, sub: card_sub.sub, row: row_index, col: 0 };
            let row_rect = Rect::from_min_size(pos2(x, line_y), vec2(width, ROW_HEIGHT));
            let hovered = ui.rect_contains_pointer(row_rect);
            if hovered {
                drawn.hovered = Some((id, row_rect));
            }
            if pinned == Some(id) {
                drawn.pinned = Some(row_rect);
            }
            let row = &sub.rows[row_index];
            let ctx = RowCtx { x, y: line_y, width, value_x, value_width, colour, highlighted: hovered || pinned == Some(id) };
            paint_row(painter, row, &ctx, [primary, compare], num);
            line_y += ROW_HEIGHT;
        }
        if !card_sub.rows.is_empty() {
            line_y += 2.0;
        }
    }
}

/// Where a row goes and how it is coloured.
struct RowCtx {
    x: f32,
    y: f32,
    width: f32,
    /// The left edge of each value column, from the card's left edge.
    value_x: [f32; 2],
    value_width: f32,
    colour: Color32,
    highlighted: bool,
}

fn paint_row(painter: &Painter, row: &Row, ctx: &RowCtx, sides: [&Side; 2], num: &NumberFormat) {
    let bg = escape_colour(row.bg_col.unwrap_or("^0"));
    let (x, y) = (ctx.x, ctx.y);
    if ctx.highlighted {
        painter.rect_filled(Rect::from_min_size(pos2(x + 2.0, y), vec2(ctx.width - 4.0, ROW_HEIGHT)), 0.0, SELECTED);
        painter.rect_filled(Rect::from_min_size(pos2(x + 3.0, y + 1.0), vec2(ctx.width - 6.0, ROW_HEIGHT - 2.0)), 0.0, bg);
    } else {
        painter.rect_filled(Rect::from_min_size(pos2(x + 2.0, y), vec2(LABEL_WIDTH - 2.0, ROW_HEIGHT)), 0.0, bg);
    }
    let label = format!("{}{}^7:", row.color.unwrap_or("^7"), row.label.unwrap_or(""));
    text(painter, pos2(x + LABEL_WIDTH, y + 1.0), Align::Right, 16.0, &label);
    let cell = &row.cells[0];
    let Some(format) = cell.format else { return };
    let size = row.text_size.unwrap_or(14.0);
    for (side, offset) in sides.into_iter().zip(ctx.value_x) {
        let column = Rect::from_min_size(pos2(x + offset, y), vec2(ctx.value_width, ROW_HEIGHT));
        if !ctx.highlighted {
            painter.rect_filled(Rect::from_min_size(pos2(column.min.x - SEP_WIDTH, y), vec2(SEP_WIDTH, ROW_HEIGHT)), 0.0, ctx.colour);
            painter.rect_filled(column, 0.0, bg);
        }
        let Ok(value) = guarded(|| format_calc_str(format, &side.actor, Some(cell), num)) else { continue };
        let clipped = painter.with_clip_rect(column.intersect(painter.clip_rect()));
        text(&clipped, pos2(column.min.x + 2.0, y + 9.0 - size / 2.0), Align::Left, size, &format!("^7{value}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_fill_the_shortest_column() {
        let (positions, bottom) = stack(&[100.0, 50.0, 30.0, 10.0], 2, 4.0);
        assert_eq!(positions, vec![(0, 4.0), (1, 4.0), (1, 62.0), (1, 100.0)]);
        assert_eq!(bottom, 118.0);
    }

    #[test]
    fn identical_builds_have_no_differences() {
        use crate::build::state::BuildState;
        use pob_calc::model::Mode;
        let envs = [0, 1].map(|_| {
            let build = BuildState::new_build(None, 0.0).expect("new build");
            pob_calc::calcs::build_output(&build.calc, Mode::Calcs)
        });
        let [p, c] = [0, 1].map(|i| Side { env: &envs[i], actor: envs[i].player.clone() });
        let num = NumberFormat::default();
        assert!(cards(&p, &c, true, &num).is_empty());
        assert!(!cards(&p, &c, false, &num).is_empty());
    }

    #[test]
    fn narrow_grids_keep_one_column() {
        assert_eq!(columns(100.0), 1);
        assert_eq!(columns(1300.0), 3);
        assert_eq!(card_width(1300.0), MAX_CARD_WIDTH);
    }
}
