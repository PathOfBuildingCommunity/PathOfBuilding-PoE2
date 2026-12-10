//! A small, non-interactive view of a build's tree centred on one node: the node viewer of
//! `CalcBreakdownControl:DrawBreakdownTable` and `ItemSlotHelper.DrawViewer`.

use eframe::egui::{self, Color32, Id, Order, Pos2, Rect, Sense, Ui, Vec2, pos2, vec2};
use pob_tree::NodeId;

use super::artwork::Artwork;
use super::assets::SMALL_RING;
use super::paint::{Overlays, paint_tree};
use super::view::{Hover, Transform, TreeView};
use crate::build::state::BuildState;
use crate::settings::Settings;

/// `viewer.zoom` of the breakdown's node viewer.
pub const BREAKDOWN_ZOOM: f32 = 20.0;
/// `viewer.zoom` of `ItemSlotHelper.DrawViewer`.
const SOCKET_ZOOM: f32 = 17.0;

/// What is drawn over the centre of the preview.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// A red ring around the node (the breakdown's source node).
    HighlightRing,
    /// Faint cross hairs through the centre (a jewel socket).
    Crosshair,
}

/// Draws `build`'s tree into `rect` centred on node `id` at `zoom` (Lua's `viewer.zoom`
/// factor). Nothing is drawn for nodes without artwork, such as cluster jewel nodes.
pub fn show(ui: &mut Ui, rect: Rect, build: &BuildState, settings: &Settings, id: NodeId, zoom: f32, mark: Mark) {
    let ctx = ui.ctx().clone();
    let tree = build.spec().tree.clone();
    Artwork::of(&ctx).with(&ctx, &tree, |res| {
        let Some((x, y)) = res.art.nodes.get(&id).map(|a| (a.x, a.y)) else { return };
        let scale = rect.width().min(rect.height()) / tree.size as f32 * zoom;
        let t = Transform { scale, offset: rect.center().to_vec2() - vec2(x, y) * scale };
        let mut view = TreeView::default();
        view.zoom_level = f64::from(zoom.ln() / 1.2f32.ln());
        let hover = Hover { node: None, path: None, dep: None, trace_mode: false, trace_end: None, trace: Vec::new() };
        let painter = paint_tree(ui, rect, t, &hover, &view, build, res, settings, &Overlays::default());
        match mark {
            Mark::HighlightRing => {
                let Some(sprite) = res.catalog.get(SMALL_RING).copied() else { return };
                let Some(texture) = res.textures.texture(&res.catalog, &sprite) else { return };
                let ring = Rect::from_center_size(rect.center(), Vec2::splat(30.0 * rect.width().min(rect.height()) / 300.0));
                painter.image(texture, ring, sprite.uv, Color32::RED);
            }
            Mark::Crosshair => {
                let faint = Color32::from_white_alpha(51);
                let c = rect.center();
                painter.rect_filled(Rect::from_min_max(pos2(c.x.floor() - 1.0, rect.min.y), pos2(c.x.floor() + 1.0, rect.max.y)), 0.0, faint);
                painter.rect_filled(Rect::from_min_max(pos2(rect.min.x, c.y.floor() - 1.0), pos2(rect.max.x, c.y.floor() + 1.0)), 0.0, faint);
            }
        }
    });
}

/// `ItemSlotHelper.DrawViewer`: the tree around a jewel socket in a `size` square with a
/// 1px white border, its top-left corner at `pos`, drawn over everything else.
pub fn socket_viewer(ctx: &egui::Context, pos: Pos2, size: f32, build: &BuildState, settings: &Settings, socket: NodeId) {
    if build.spec().node(socket).is_none() {
        return;
    }
    egui::Area::new(Id::unique("tree_socket_viewer")).order(Order::Tooltip).fixed_pos(pos).interactable(false).show(ctx, |ui| {
        let (frame, _) = ui.allocate_exact_size(Vec2::splat(size + 2.0), Sense::hover());
        ui.painter().rect_filled(frame, 0.0, Color32::WHITE);
        let inner = frame.shrink(1.0);
        ui.painter().rect_filled(inner, 0.0, Color32::from_rgb(8, 12, 17));
        show(ui, inner, build, settings, socket, socket_zoom(build, socket), Mark::Crosshair);
    });
}

/// `ItemSlotHelper.DrawViewer`'s zoom: zoomed out so the socketed jewel's radius ring fits.
fn socket_zoom(build: &BuildState, socket: NodeId) -> f32 {
    let spec = build.spec();
    let jewel = spec.jewels.get(&socket).and_then(|item| spec.get_jewel(*item));
    let Some(index) = jewel.as_ref().filter(|j| j.jewel_radius_index.is_some()).and_then(|j| spec.get_jewel_radius_index(j)) else { return SOCKET_ZOOM };
    let Some(radius) = index.checked_sub(1).and_then(|i| spec.tree.jewel_radii.radii.get(i)) else { return SOCKET_ZOOM };
    let ring = radius.outer as f32 * super::paint::jewel_distance_multiplier();
    SOCKET_ZOOM.min(spec.tree.size as f32 / (2.0 * ring) / 1.05)
}
