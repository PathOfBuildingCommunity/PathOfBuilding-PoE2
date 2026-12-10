//! Drawing the tree (`PassiveTreeViewClass:Draw` from the backgrounds onwards).

mod jewels;

use std::f32::consts::FRAC_PI_2;

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Ui, pos2, vec2};
use pob_tree::{NodeId, NodeType, PassiveSpec, SpecNode};

use super::TreeResources;
use super::assets::SMALL_RING;
use super::draw::{DrawList, layer};
use super::overlay::{CompareSpec, HeatMap, compare_connector_active, compare_node_color};
use super::render_data::{ConnectorState, NodeState};
use super::tooltip::{TooltipLine, node_doc};
use super::view::{Hover, Transform, TreeView, UNSEEN_PATH, unlocked};
use crate::build::state::BuildState;
use crate::format::ColorCode;
use crate::settings::Settings;
use crate::widgets;
use crate::widgets::tooltip::Image;

const HALF_GRAY: Color32 = Color32::from_rgb(0x80, 0x80, 0x80);
const INACTIVE_GRAY: Color32 = Color32::from_rgb(0xBF, 0xBF, 0xBF);
const BRIGHT_RED: Color32 = Color32::from_rgb(0xFF, 0, 0);
const BRIGHT_GREEN: Color32 = Color32::from_rgb(0, 0xFF, 0);

/// What is drawn over the allocation state: a compared spec and the heat map.
#[derive(Default)]
pub struct Overlays<'a> {
    pub compare: Option<&'a CompareSpec>,
    pub heat: Option<HeatMap<'a>>,
    /// Raw text of the jewel in each socket of the viewed spec, for the comparison.
    pub jewels: std::collections::HashMap<NodeId, String>,
    /// The build `compare` belongs to (`compareSpec.build`), when it is not the viewed one.
    pub compare_build: Option<&'a BuildState>,
}

fn alloc_mode_color(mode: u8) -> Color32 {
    if mode == 1 { ColorCode::Negative.color() } else { ColorCode::Positive.color() }
}

/// Shared state of one paint pass.
struct Painter<'a> {
    list: DrawList,
    res: &'a mut TreeResources,
    t: Transform,
    hover: &'a Hover,
    spec: &'a PassiveSpec,
    items: &'a pob_calc::model::ItemsTab,
    overlays: &'a Overlays<'a>,
    time: f32,
    animate: bool,
    /// Set once a spinning ring was drawn, which needs further frames.
    spun: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn paint(
    ui: &mut Ui,
    rect: Rect,
    t: Transform,
    hover: &Hover,
    view: &TreeView,
    build: &BuildState,
    res: &mut TreeResources,
    settings: &Settings,
    tooltip: Option<(NodeId, Vec<TooltipLine>)>,
    overlays: &Overlays,
) {
    let painter = paint_tree(ui, rect, t, hover, view, build, res, settings, overlays);
    alloc_mode_bar(&painter, rect, build.spec().alloc_mode);
    if let Some((id, lines)) = tooltip {
        let art = res.art.nodes.get(&id);
        let anchor = art.map_or(rect.center(), |a| {
            let size = (a.size * t.scale).floor();
            t.to_screen(a.x, a.y) + vec2(size, -size)
        });
        let doc = node_doc(&lines, |name| {
            let sprite = *res.catalog.get(name)?;
            Some(Image { texture: res.textures.texture(&res.catalog, &sprite)?, uv: sprite.uv })
        });
        widgets::tooltip::show_at(ui.ctx(), &doc, rect, |size| widgets::tooltip::node_anchor(anchor, size, rect));
    }
}

/// The tree's layers, from the backgrounds to the jewel rings; returns the painter clipped
/// to `rect`.
#[allow(clippy::too_many_arguments)]
pub fn paint_tree(
    ui: &mut Ui,
    rect: Rect,
    t: Transform,
    hover: &Hover,
    view: &TreeView,
    build: &BuildState,
    res: &mut TreeResources,
    settings: &Settings,
    overlays: &Overlays,
) -> egui::Painter {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, Color32::BLACK);
    let spec = build.spec();
    let granted = build.env.as_ref().map(|e| e.granted_passives.borrow().clone()).unwrap_or_default();
    let mut p = Painter { list: DrawList::default(), res, t, hover, spec: &spec, items: &build.calc.items_tab, overlays, time: ui.input(|i| i.time) as f32, animate: settings.show_animations, spun: false };
    p.backgrounds();
    p.connectors(rect);
    for node in spec.nodes.values() {
        p.node(node, granted.contains(&node.id()));
    }
    p.search_rings(view, rect, settings.edge_search_highlight);
    p.jewel_rings();
    let still_loading = p.res.textures.poll(ui.ctx(), &p.res.catalog);
    p.list.paint(&painter);
    if still_loading {
        ui.ctx().request_repaint();
    }
    if p.spun {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
    }
    painter
}

impl Painter<'_> {
    fn sprite_quad(&mut self, name: &str, center: Pos2, half: egui::Vec2, layer: u8, color: Color32) {
        let Some(sprite) = self.res.catalog.get(name).copied() else { return };
        let Some(texture) = self.res.textures.texture(&self.res.catalog, &sprite) else { return };
        self.list.rect(layer, texture, Rect::from_center_size(center, half * 2.0), sprite.uv, color);
    }

    /// `DrawAsset`: the sprite centred on `center`, `w`/`h` tree units each side.
    fn asset(&mut self, name: &str, center: Pos2, w: f32, h: f32, layer: u8, color: Color32) {
        let s = self.t.scale;
        self.sprite_quad(name, center, vec2(w * s, h * s), layer, color);
    }

    /// The asset at its own size.
    fn asset_native(&mut self, name: &str, center: Pos2, layer: u8, color: Color32) {
        let Some(sprite) = self.res.catalog.get(name).copied() else { return };
        self.asset(name, center, sprite.width, sprite.height, layer, color);
    }

    fn backgrounds(&mut self) {
        let spec = self.spec;
        let class_id = spec.cur_class_id.unwrap_or(0);
        if let Some(class) = self.res.art.class_backgrounds.get(&class_id).cloned() {
            let ascend = spec.cur_ascend_class_id.unwrap_or(0);
            let image = self.res.art.class_ascend_backgrounds.get(&(class_id, ascend)).filter(|_| ascend != 0).map_or(class.bg.image.clone(), |b| b.image.clone());
            let center = self.t.to_screen(class.bg.x, class.bg.y);
            self.asset(&image, center, class.bg.width, class.bg.height, layer::BACKGROUND, Color32::WHITE);
            let start = spec.tree.class(class_id).and_then(|c| c.start_node_id).and_then(|id| self.res.art.nodes.get(&id)).map(|a| (a.x, a.y));
            if let Some((sx, sy)) = start {
                let angle = FRAC_PI_2 + (sy - class.bg.y).atan2(sx - class.bg.x);
                self.rotated_tree_quad("BGTreeActive", pos2(class.bg.x, class.bg.y), class.active_size, angle);
            }
            self.asset("BGTree", center, class.center_size.0, class.center_size.1, layer::BACKGROUND, Color32::WHITE);
        }
        let base_name = spec.cur_ascend_class_base_name.clone().unwrap_or_else(|| spec.cur_ascend_class_name.clone());
        for asc in self.res.art.ascendancy_backgrounds.clone() {
            if asc.replace_by.as_deref() == Some(base_name.as_str()) || (asc.replace && asc.key != base_name) {
                continue;
            }
            let color = if asc.key == base_name { Color32::WHITE } else { Color32::from_gray(127) };
            let center = self.t.to_screen(asc.bg.x, asc.bg.y);
            self.asset(&asc.bg.image, center, asc.bg.width, asc.bg.height, layer::BACKGROUND, color);
        }
    }

    /// `DrawQuadAndRotate`: a quad of half-size `size` around a tree point, rotated by `angle`.
    fn rotated_tree_quad(&mut self, name: &str, c: Pos2, size: (f32, f32), angle: f32) {
        let Some(sprite) = self.res.catalog.get(name).copied() else { return };
        let Some(texture) = self.res.textures.texture(&self.res.catalog, &sprite) else { return };
        let (w, h) = size;
        let (sin, cos) = angle.sin_cos();
        let rot = |x: f32, y: f32| {
            let (dx, dy) = (x - c.x, y - c.y);
            self.t.to_screen(dx * cos - dy * sin + c.x, dx * sin + dy * cos + c.y)
        };
        let pos = [rot(c.x - w, c.y - h), rot(c.x + w, c.y - h), rot(c.x + w, c.y + h), rot(c.x - w, c.y + h)];
        self.list.quad(layer::BACKGROUND, texture, pos, super::draw::corners(sprite.uv), Color32::WHITE);
    }

    fn connectors(&mut self, rect: Rect) {
        let min = self.t.to_tree(rect.min);
        let max = self.t.to_tree(rect.max);
        let connectors = std::mem::take(&mut self.res.art.connectors);
        for c in &connectors {
            if c.max.x < min.x || c.min.x > max.x || c.max.y < min.y || c.min.y > max.y {
                continue;
            }
            let (Some(n1), Some(n2)) = (self.spec.node(c.node1), self.spec.node(c.node2)) else { continue };
            if !self.visible(n1) || !self.visible(n2) {
                continue;
            }
            let mut state = self.connector_state(n1, n2);
            let base_active = self.overlays.compare.and_then(|cmp| compare_connector_active(cmp, c.node1, c.node2));
            let mut start = Color32::WHITE;
            match base_active {
                Some(true) if state != ConnectorState::Active => {
                    state = ConnectorState::Active;
                    start = BRIGHT_GREEN;
                }
                Some(false) if state == ConnectorState::Active => start = BRIGHT_RED,
                _ => {}
            }
            let base_state = match base_active {
                Some(true) => ConnectorState::Active,
                Some(false) => ConnectorState::Normal,
                None => state,
            };
            let color = self.connector_color(c.ascendancy.as_deref(), n1, n2, state, base_state, start);
            let Some(sprite) = self.res.catalog.get(c.asset(state)).copied() else { continue };
            let Some(texture) = self.res.textures.texture(&self.res.catalog, &sprite) else { continue };
            let pos = c.verts(state).map(|v| self.t.to_screen(v.x, v.y));
            self.list.quad(layer::CONNECTOR, texture, pos, c.uv, color);
        }
        self.res.art.connectors = connectors;
    }

    fn in_path(&self, id: NodeId) -> bool {
        self.hover.path.as_ref().is_some_and(|p| p.contains(&id))
    }

    fn in_dep(&self, id: NodeId) -> bool {
        self.hover.dep.as_ref().is_some_and(|d| d.contains(&id))
    }

    fn hover_node(&self) -> Option<&SpecNode> {
        self.hover.node.and_then(|id| self.spec.node(id))
    }

    fn is_path_endpoint(&self, n: &SpecNode) -> bool {
        if self.hover.node == Some(n.id()) || self.in_path(n.id()) {
            return true;
        }
        n.alloc && (n.alloc_mode == 0 || n.alloc_mode == self.spec.alloc_mode)
    }

    /// Hovering a normal allocation previews weapon set nodes being promoted to normal.
    fn will_change_alloc_mode(&self, n: &SpecNode) -> bool {
        self.hover_node().is_some_and(|h| !h.alloc) && self.in_path(n.id()) && self.spec.alloc_mode == 0 && n.alloc_mode > 0
    }

    fn will_allocate_with_alloc_mode(&self, n: &SpecNode) -> bool {
        let previewing = self.hover.trace_mode || self.hover_node().is_some_and(|h| !h.alloc);
        self.in_path(n.id())
            && previewing
            && !n.alloc
            && self.spec.alloc_mode > 0
            && n.ascendancy_name().is_none()
            && !matches!(n.node_type(), NodeType::Keystone | NodeType::Socket)
            && !n.base.contain_jewel_socket
    }

    fn connector_state(&self, n1: &SpecNode, n2: &SpecNode) -> ConnectorState {
        let has_path = self.hover.path.is_some();
        let endpoints = self.is_path_endpoint(n1) && self.is_path_endpoint(n2);
        if has_path && endpoints && self.in_path(n1.id()) && self.in_path(n2.id()) && (self.will_change_alloc_mode(n1) || self.will_change_alloc_mode(n2)) {
            return ConnectorState::Intermediate;
        }
        let (m1, m2) = (n1.alloc_mode, n2.alloc_mode);
        if n1.alloc && n2.alloc && (m1 == 0 || m2 == 0 || m1 == m2) {
            return ConnectorState::Active;
        }
        if has_path && endpoints && (!n1.alloc || !n2.alloc || (self.in_path(n1.id()) && self.in_path(n2.id()))) {
            return ConnectorState::Intermediate;
        }
        ConnectorState::Normal
    }

    /// `base_state` is the compared spec's state of the connector (the own state without one).
    fn connector_color(&self, ascendancy: Option<&str>, n1: &SpecNode, n2: &SpecNode, state: ConnectorState, base_state: ConnectorState, start: Color32) -> Color32 {
        let mut color = start;
        if base_state == ConnectorState::Intermediate && self.spec.alloc_mode > 0 && ascendancy.is_none() {
            color = alloc_mode_color(self.spec.alloc_mode);
        }
        if base_state == ConnectorState::Active && state == ConnectorState::Active && ascendancy.is_none() {
            let mode = if n1.alloc_mode != 0 { n1.alloc_mode } else { n2.alloc_mode };
            if mode != 0 {
                color = alloc_mode_color(mode);
            }
        }
        let hover = self.hover_node();
        let unseen = hover.is_some_and(|h| h.id() == UNSEEN_PATH);
        let dep_either = self.in_dep(n1.id()) || self.in_dep(n2.id());
        if unseen && dep_either && hover.is_some_and(|h| !h.alloc) && ascendancy.is_none() {
            return BRIGHT_GREEN;
        }
        if unseen && dep_either && ascendancy.is_none() {
            return BRIGHT_RED;
        }
        if self.in_dep(n1.id()) && self.in_dep(n2.id()) {
            return BRIGHT_RED;
        }
        let base_name = self.spec.cur_ascend_class_base_name.as_deref().unwrap_or(&self.spec.cur_ascend_class_name);
        if ascendancy.is_some_and(|a| a != base_name) {
            return INACTIVE_GRAY;
        }
        color
    }

    /// Nodes behind an unlock constraint stay hidden until it's met (or Unseen Path is hovered).
    fn visible(&self, n: &SpecNode) -> bool {
        let unseen_hover = self.hover_node().is_some_and(|h| h.id() == UNSEEN_PATH && !h.alloc);
        let unseen_unlock = n.base.unlock_constraint.as_ref().is_some_and(|c| c.nodes.first() == Some(&UNSEEN_PATH));
        (unseen_hover && unseen_unlock) || unlocked(self.spec, n)
    }

    fn node(&mut self, node: &SpecNode, granted: bool) {
        let Some(art) = self.res.art.nodes.get(&node.id()).cloned() else { return };
        let id = node.id();
        let compare_node = self.overlays.compare.and_then(|c| c.nodes.get(&id));
        let heat = self.overlays.heat.as_ref();
        let is_alloc = node.alloc || granted || compare_node.is_some_and(|c| c.alloc);
        let is_hover = self.hover.node == Some(id);
        let alloc_mode = if self.will_allocate_with_alloc_mode(node) { self.spec.alloc_mode } else { node.alloc_mode };
        let alloc_mode_tint = heat.is_none() && compare_node.is_none() && alloc_mode > 0 && !self.will_change_alloc_mode(node);
        let center = self.t.to_screen(art.x, art.y);
        let start_node = matches!(node.node_type(), NodeType::ClassStart | NodeType::AscendClassStart);
        // The Lua's current draw colour, which the base and overlay art inherit.
        let mut tint = match heat {
            Some(h) if !is_alloc && !start_node => h.color(id),
            _ => self.compare_color(node, compare_node),
        };
        let state = if heat.is_some() || is_alloc || is_hover || (self.hover.trace_mode && self.hover.trace_end == Some(id)) {
            NodeState::Alloc
        } else if self.in_path(id) {
            NodeState::Path
        } else {
            NodeState::Unalloc
        };
        let visible = self.visible(node);
        let mut base = None;
        let mut overlay = None;
        let mut effect = None;
        let mut base_layer = layer::NODE;
        match node.node_type() {
            NodeType::ClassStart => {}
            NodeType::AscendClassStart => overlay = Some("AscendancyMiddle".to_string()),
            _ if node.node_type() == NodeType::Socket || node.base.contain_jewel_socket => {
                base = art.overlay.as_ref().map(|o| o.for_state(state).to_string());
                if is_alloc {
                    overlay = self.jewel_art(id);
                }
            }
            NodeType::OnlyImage => {
                base = node.content.active_effect_image.clone().filter(|_| visible);
                base_layer = layer::EFFECT;
            }
            _ if visible => {
                effect = node.content.active_effect_image.clone();
                base = node.content.icon.clone();
                overlay = art.overlay.as_ref().map(|o| o.for_state(state).to_string());
            }
            _ => {}
        }
        if heat.is_some() {
            effect = None;
        }
        if effect.is_some() {
            tint = Color32::WHITE;
        }
        if let (Some(name), Some(size)) = (&effect, art.target.effect) {
            let lit = is_alloc || self.hover.trace.contains(&id) || self.hover_node().and_then(|h| h.path.as_ref()).is_some_and(|p| p.contains(&id));
            let color = if lit { Color32::WHITE } else { Color32::from_white_alpha(38) };
            self.asset(name, center, size, size, layer::EFFECT, color);
        }
        if let Some(name) = &base {
            let size = art.target.base.unwrap_or(0.0);
            let (color, resets) = match node.node_type() {
                NodeType::Socket if self.in_dep(id) => (BRIGHT_RED, true),
                NodeType::Socket => (tint, false),
                NodeType::OnlyImage => (Color32::from_white_alpha(38), false),
                _ if heat.is_none() && !node.alloc && !self.hover_node().is_some_and(|h| h.base.name == node.base.name) => (HALF_GRAY, true),
                _ => (tint, false),
            };
            if resets {
                tint = Color32::WHITE;
            }
            if size > 0.0 {
                self.asset(name, center, size, size, base_layer, color);
            } else {
                self.asset_native(name, center, base_layer, color);
            }
        }
        if let Some(name) = &overlay {
            let color = self.overlay_color(node, alloc_mode_tint.then_some(alloc_mode), tint);
            match art.target.overlay {
                Some(size) => self.asset(name, center, size, size, layer::NODE, color),
                None => self.asset_native(name, center, layer::NODE, color),
            }
        }
    }

    fn compare_color(&self, node: &SpecNode, other: Option<&super::overlay::CompareNode>) -> Color32 {
        let Some(compare) = self.overlays.compare else { return Color32::WHITE };
        let own = self.overlays.jewels.get(&node.id()).map(String::as_str);
        compare_node_color(node, other, own, compare.jewels.get(&node.id()).map(String::as_str))
    }

    fn overlay_color(&self, node: &SpecNode, alloc_mode: Option<u8>, tint: Color32) -> Color32 {
        let mut color = alloc_mode.map_or(tint, alloc_mode_color);
        let start = matches!(node.node_type(), NodeType::ClassStart | NodeType::AscendClassStart);
        if let Some(hover) = self.hover_node().filter(|h| h.id() != node.id() && !start) {
            if self.in_dep(node.id()) {
                color = if hover.id() == UNSEEN_PATH && !hover.alloc { BRIGHT_GREEN } else { BRIGHT_RED };
            } else if hover.node_type() == NodeType::Socket
                && let Some(c) = self.socket_radius_color(hover, node.id())
            {
                color = c;
            }
        }
        if start && !node.alloc && self.overlays.heat.is_none() {
            color = HALF_GRAY;
        }
        color
    }

    fn search_rings(&mut self, view: &TreeView, rect: Rect, edge: bool) {
        let size = 140.0 * self.t.scale / view.zoom().powf(0.2);
        for id in &view.search_hits {
            let Some(art) = self.res.art.nodes.get(id) else { continue };
            let p = self.t.to_screen(art.x, art.y);
            let mut size = size;
            let mut corner = p - vec2(size, size);
            if edge {
                let peek = 1.15;
                let snapped = pos2(
                    corner.x.clamp(rect.min.x - size / peek, (rect.max.x - size * peek).max(rect.min.x - size / peek)),
                    corner.y.clamp(rect.min.y - size / peek, (rect.max.y - size * peek).max(rect.min.y - size / peek)),
                );
                if snapped != corner {
                    size *= 0.6667;
                    corner = snapped + vec2(size / 2.0, size / 2.0);
                }
            }
            let Some(sprite) = self.res.catalog.get(SMALL_RING).copied() else { return };
            let Some(texture) = self.res.textures.texture(&self.res.catalog, &sprite) else { return };
            self.list.rect(layer::SEARCH, texture, Rect::from_min_size(corner, vec2(size * 2.0, size * 2.0)), sprite.uv, ColorCode::Highlight.color());
        }
    }
}

pub(super) fn jewel_distance_multiplier() -> f32 {
    pob_data::global().misc.get("gameConstants").map_or(1.0, |g| g.get("PassiveTreeJewelDistanceMultiplier").num_or(1.0) as f32)
}

/// `DrawAllocMode`: the weapon set allocation banner along the bottom of the view.
fn alloc_mode_bar(painter: &egui::Painter, rect: Rect, mode: u8) {
    if mode == 0 {
        return;
    }
    let bar = Rect::from_min_max(pos2(rect.min.x, rect.max.y - 20.0), rect.max);
    painter.rect_filled(bar, 0.0, alloc_mode_color(mode).gamma_multiply(0.4));
    painter.text(bar.min + vec2(2.0, 2.0), Align2::LEFT_TOP, format!("Allocating Weapon set {mode} Mode"), FontId::proportional(16.0), Color32::WHITE);
}
