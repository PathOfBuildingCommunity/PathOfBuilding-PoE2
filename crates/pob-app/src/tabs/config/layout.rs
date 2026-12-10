//! `ConfigTab:Draw` geometry: rows stacked inside 360-wide sections, and sections placed into
//! 370-wide columns, preferring each section's own column.

use pob_build::config::{ConfigOption, OptionKind};

pub const SECTION_WIDTH: f32 = 360.0;
pub const COLUMN_PITCH: f32 = 370.0;
/// Left edge of the option controls inside a section; labels end 4 pixels before it.
pub const CONTROL_X: f32 = 234.0;
/// Height of a collapsed section (its header only).
pub const COLLAPSED_HEIGHT: f32 = 16.0;

/// The control height of an option row (`varControl:GetSize()`).
pub fn row_height(row: &ConfigOption) -> f32 {
    match row.kind {
        Some(OptionKind::Check) => 18.0,
        Some(k) if k.is_numeric() => 18.0,
        Some(OptionKind::List) => 16.0,
        Some(OptionKind::Text) => 118.0,
        _ => 16.0,
    }
}

/// `y` offsets of the shown rows of an expanded section (relative to its top), and the
/// section's height (`section.height`).
pub fn stack_rows(heights: &[f32]) -> (Vec<f32>, f32) {
    let mut y = 14.0;
    let mut offsets = Vec::with_capacity(heights.len());
    let mut height = 20.0;
    for h in heights {
        let h = h.max(16.0);
        offsets.push(y + 2.0);
        y += h + 4.0;
        height += h + 4.0;
    }
    (offsets, f32::max(height, 32.0))
}

/// One section to place: its preferred column (1-based) and its height.
#[derive(Clone, Copy, Debug)]
pub struct SectionSize {
    pub col: Option<u8>,
    pub height: f32,
}

/// Section positions (`x`, `y`) relative to the top left of the section area, and the
/// content height used for scrolling.
pub fn place_sections(sections: &[SectionSize], width: f32, height: f32) -> (Vec<(f32, f32)>, f32) {
    let max_col = (((width - 10.0) / COLUMN_PITCH).floor() as usize).max(1);
    let mut col_y: Vec<f32> = vec![0.0; max_col.max(4) + 1];
    let mut max_col_y: f32 = 0.0;
    let mut out = Vec::with_capacity(sections.len());
    for s in sections {
        let preferred = s.col.map(usize::from).filter(|&c| {
            let y = col_y.get(c).copied().unwrap_or(0.0);
            y + s.height + 28.0 <= height && 10.0 + c as f32 * COLUMN_PITCH <= width
        });
        let col = preferred.unwrap_or_else(|| (2..=max_col).fold(1, |best, c| if col_y[c] < col_y[best] { c } else { best }));
        if col >= col_y.len() {
            col_y.resize(col + 1, 0.0);
        }
        out.push((10.0 + (col - 1) as f32 * COLUMN_PITCH, col_y[col] + 18.0));
        col_y[col] += s.height + 18.0;
        max_col_y = max_col_y.max(col_y[col]);
    }
    (out, max_col_y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_stack_like_lua() {
        let (offsets, height) = stack_rows(&[18.0, 16.0, 118.0]);
        assert_eq!(offsets, vec![16.0, 38.0, 58.0]);
        assert_eq!(height, 20.0 + 22.0 + 20.0 + 122.0);
        assert_eq!(stack_rows(&[]).1, 32.0);
    }

    #[test]
    fn sections_prefer_their_column_then_the_shortest() {
        let sizes = [
            SectionSize { col: Some(1), height: 300.0 },
            SectionSize { col: Some(2), height: 100.0 },
            SectionSize { col: Some(1), height: 600.0 },
            SectionSize { col: Some(3), height: 50.0 },
        ];
        let (pos, total) = place_sections(&sizes, 1200.0, 800.0);
        assert_eq!(pos[0], (10.0, 18.0));
        assert_eq!(pos[1], (380.0, 18.0));
        // Column 1 is too full for 600 more, so the section goes to the shortest column (3).
        assert_eq!(pos[2], (750.0, 18.0));
        assert_eq!(pos[3], (750.0, 636.0));
        assert_eq!(total, 686.0);
        let (pos, _) = place_sections(&[SectionSize { col: Some(3), height: 50.0 }], 800.0, 800.0);
        assert_eq!(pos[0], (10.0, 18.0), "a column past the window width falls back to the shortest");
    }
}
