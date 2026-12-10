//! Where `Tooltip:Draw` puts a tooltip: beside the hovered control, beside a tree node, and
//! its child tooltips.

use eframe::egui::{Pos2, Rect, Vec2, pos2};

/// `Tooltip:Draw` with the hovered control's `x, y, w, h`: right of the control, else left
/// of it (dropping below it when that still overlaps), and moved up to fit the viewport.
pub fn beside(target: Rect, size: Vec2, viewport: Rect) -> Pos2 {
    let (x, y) = (target.min.x, target.min.y);
    let mut tt_x = x + target.width() + 5.0;
    let mut tt_y = y;
    if tt_x + size.x > viewport.max.x {
        tt_x = viewport.min.x.max(x - 5.0 - size.x);
        if tt_x + size.x > x {
            tt_y += target.height();
        }
    }
    if tt_y + size.y > viewport.max.y {
        tt_y = viewport.min.y.max(y + target.height() - size.y);
    }
    pos2(tt_x, tt_y)
}

/// A hovered tooltip whose extra columns run off the right edge moves left, as hover
/// tooltips can't scroll. Returns the new x.
pub fn fit_columns(tt_x: f32, total_width: f32, columns: usize, viewport: Rect) -> f32 {
    if columns > 1 && total_width + tt_x >= viewport.max.x {
        return viewport.min.x.max(viewport.max.x - total_width);
    }
    tt_x
}

/// `PassiveTreeView`'s node tooltip: anchored at the node's top right corner, pushed left
/// and up to stay inside the viewport.
pub fn node_anchor(node_top_right: Pos2, size: Vec2, viewport: Rect) -> Pos2 {
    let (node_x, node_y) = (node_top_right.x.floor(), node_top_right.y.floor());
    let over = node_x + size.x - viewport.max.x;
    let tt_x = if over > 0.0 { node_x - over } else { node_x };
    pos2(tt_x.max(viewport.min.x), node_y.min(viewport.max.y - size.y))
}

/// `childTooltips`: right of the parent's first column, stacked downwards, the stack moved
/// up as a group to fit the viewport and each pulled left to keep half of it on screen.
/// The group is measured with each child's `GetDynamicSize` height, the stacking uses its
/// `GetSize` (`sizes`).
pub fn children(parent: Pos2, parent_width: f32, sizes: &[Vec2], dynamic_heights: &[f32], viewport: Rect) -> Vec<Pos2> {
    let total: f32 = dynamic_heights.iter().sum();
    let offset = (viewport.max.y - total - parent.y).min(0.0);
    let mut y = (parent.y + offset).max(viewport.min.y);
    sizes
        .iter()
        .map(|size| {
            let pos = pos2((parent.x + parent_width).min(viewport.max.x - size.x / 2.0), y);
            y += size.y;
            pos
        })
        .collect()
}
