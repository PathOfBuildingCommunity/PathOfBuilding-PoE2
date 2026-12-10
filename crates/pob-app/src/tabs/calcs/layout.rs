//! Section sizes (`CalcSectionControl:UpdateSize`) and their arrangement into columns
//! (`CalcsTab:Draw`). Coordinates are relative to the tab's top left corner.

use super::sections::{Cond, Section};

pub const COL_WIDTH: f32 = 230.0;
const GAP: f32 = 8.0;
pub const BASE_X: f32 = 4.0;
pub const BASE_Y: f32 = 30.0;
/// Height of a collapsed or disabled section.
pub const HEADER_HEIGHT: f32 = 22.0;
pub const ROW_HEIGHT: f32 = 18.0;
/// Width of the row label column, including the border.
pub const LABEL_WIDTH: f32 = 134.0;

/// `width * colWidth + 8 * (width - 1)`.
pub fn section_width(section: &Section) -> f32 {
    let cols = section.width as f32;
    cols * COL_WIDTH + GAP * (cols - 1.0)
}

/// The size of a section and which of its rows are shown.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SectionSize {
    pub enabled: bool,
    pub height: f32,
    /// Per subsection, per row: passes its conditions and its subsection is expanded.
    pub rows: Vec<Vec<bool>>,
}

/// `UpdateSize`. `collapsed(i)` is the collapse state of subsection `i`.
pub fn section_size(section: &Section, collapsed: impl Fn(usize) -> bool, check: impl Fn(&Cond) -> bool) -> SectionSize {
    if !check(section.cond()) {
        return SectionSize { enabled: false, height: HEADER_HEIGHT, rows: Vec::new() };
    }
    let mut enabled = false;
    let mut height = 2.0;
    let mut rows = Vec::with_capacity(section.subs.len());
    for (i, sub) in section.subs.iter().enumerate() {
        let mut shown = Vec::with_capacity(sub.rows.len());
        let mut sub_height = 0.0;
        for row in sub.rows {
            let row_enabled = check(&row.cond);
            if row_enabled {
                enabled = true;
                height += ROW_HEIGHT;
                sub_height += ROW_HEIGHT;
            }
            shown.push(row_enabled && !collapsed(i));
        }
        if enabled && !collapsed(i) {
            height += HEADER_HEIGHT;
        } else {
            height += 20.0 - sub_height;
        }
        rows.push(shown);
    }
    if !enabled || collapsed(0) {
        height = HEADER_HEIGHT;
    }
    SectionSize { enabled, height, rows }
}

/// What the arrangement needs to know about a section.
#[derive(Clone, Copy, Debug)]
pub struct Placement {
    pub group: u8,
    pub width_cols: u8,
    pub width: f32,
    pub height: f32,
    /// Enabled and not popped out.
    pub shown: bool,
}

/// The column arrangement of `CalcsTab:Draw`: the position of every shown section and the
/// content height. Group 1 fills columns 1-3 (wide sections span them), group 2 takes column 4
/// and group 3 column 5; without room for a fifth column group 3 goes below the others.
pub fn arrange(sections: &[Placement], view_width: f32, view_height: f32) -> (Vec<Option<(f32, f32)>>, f32) {
    let max_col = (view_width / (COL_WIDTH + GAP)).floor() as usize;
    let mut col_y: [Option<f32>; 8] = [None; 8];
    let get = |col_y: &[Option<f32>; 8], c: usize| col_y[c].unwrap_or(BASE_Y);
    let mut pos: Vec<Option<(f32, f32)>> = vec![None; sections.len()];
    let mut max_y: f32 = 0.0;
    let col_x = |col: usize| BASE_X + (COL_WIDTH + GAP) * (col as f32 - 1.0);
    for (i, s) in sections.iter().enumerate() {
        if !s.shown {
            continue;
        }
        let col = match s.group {
            1 if s.width == COL_WIDTH => {
                let mut col = 1;
                let mut min_y = get(&col_y, 1);
                for c in 2..=3 {
                    if get(&col_y, c) < min_y {
                        col = c;
                        min_y = get(&col_y, c);
                    }
                }
                Some(col)
            }
            1 => {
                for c in 2..=3 {
                    col_y[1] = Some(get(&col_y, 1).max(get(&col_y, c)));
                }
                Some(1)
            }
            2 if max_col >= 4 => Some(4),
            3 if max_col >= 5 => Some(5),
            _ => None,
        };
        let Some(col) = col else { continue };
        let y = get(&col_y, col);
        pos[i] = Some((col_x(col), y));
        for c in col..col + s.width_cols as usize {
            if c < col_y.len() {
                col_y[c] = Some(y + s.height + GAP);
            }
        }
        max_y = max_y.max(get(&col_y, col));
    }
    if max_col < 5 {
        let top = get(&col_y, 1).max(get(&col_y, 2)).max(get(&col_y, 3));
        for c in 1..=3 {
            col_y[c] = Some(top);
        }
        for (i, s) in sections.iter().enumerate() {
            let unplaced_defence = s.group == 3 || (s.group == 2 && max_col < 4);
            if !s.shown || !unplaced_defence {
                continue;
            }
            let mut col = 3;
            if get(&col_y, col) + s.height + 4.0 >= view_height.max(max_y) {
                let mut min_y = get(&col_y, col);
                for c in (1..=3).rev() {
                    if get(&col_y, c) < min_y {
                        col = c;
                        min_y = get(&col_y, c);
                    }
                }
            }
            let y = get(&col_y, col);
            pos[i] = Some((col_x(col), y));
            col_y[col] = Some(y + s.height + GAP);
            max_y = max_y.max(get(&col_y, col));
        }
    }
    (pos, max_y - (BASE_Y - 26.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placement(group: u8, width_cols: u8, height: f32) -> Placement {
        let width = width_cols as f32 * COL_WIDTH + GAP * (width_cols as f32 - 1.0);
        Placement { group, width_cols, width, height, shown: true }
    }

    #[test]
    fn wide_sections_span_the_offence_columns_and_narrow_ones_fill_the_lowest() {
        let sections = [placement(1, 3, 100.0), placement(1, 1, 50.0), placement(1, 1, 30.0), placement(1, 1, 20.0), placement(1, 1, 10.0)];
        let (pos, _) = arrange(&sections, 1600.0, 900.0);
        assert_eq!(pos[0], Some((BASE_X, BASE_Y)));
        let row2 = BASE_Y + 108.0;
        assert_eq!(pos[1], Some((BASE_X, row2)));
        assert_eq!(pos[2], Some((BASE_X + 238.0, row2)));
        assert_eq!(pos[3], Some((BASE_X + 476.0, row2)));
        assert_eq!(pos[4], Some((BASE_X + 476.0, row2 + 28.0)));
    }

    #[test]
    fn defence_groups_take_columns_four_and_five_when_there_is_room() {
        let sections = [placement(1, 3, 100.0), placement(2, 1, 40.0), placement(3, 1, 40.0), placement(2, 1, 40.0)];
        let (pos, height) = arrange(&sections, 1300.0, 900.0);
        assert_eq!(pos[1], Some((BASE_X + 714.0, BASE_Y)));
        assert_eq!(pos[2], Some((BASE_X + 952.0, BASE_Y)));
        assert_eq!(pos[3], Some((BASE_X + 714.0, BASE_Y + 48.0)));
        assert_eq!(height, BASE_Y + 108.0 - 4.0);
        let (narrow, _) = arrange(&sections, 1000.0, 900.0);
        assert_eq!(narrow[2], Some((BASE_X + 476.0, BASE_Y + 108.0)));
    }

    #[test]
    fn collapsed_and_disabled_sections_are_header_high() {
        let section = &super::super::sections::SECTIONS[1];
        let all = section_size(section, |_| false, |_| true);
        assert!(all.enabled && all.height > HEADER_HEIGHT);
        assert_eq!(section_size(section, |i| i == 0, |_| true).height, HEADER_HEIGHT);
        assert!(!section_size(section, |_| false, |_| false).enabled);
    }
}
