//! Jewel sockets in `PassiveTreeViewClass:Draw`: the socketed jewel's art, the radius preview
//! on the hovered socket, the rings of socketed radius jewels (both specs' when comparing)
//! and the rings of intuitive-leap-like keystones.

use std::sync::Arc;

use eframe::egui::{Color32, Pos2, pos2, vec2};
use pob_tree::spec::JewelItem;
use pob_tree::{JewelRadius, NodeId, NodeType, SpecNode};

use super::Painter;
use crate::format::parse_hex_color;
use crate::tabs::tree::assets::{RING, SHADED_INNER_RING, SHADED_INNER_RING_FLIPPED, SHADED_OUTER_RING, SHADED_OUTER_RING_FLIPPED};
use crate::tabs::tree::draw::layer;

const TINT_NEUTRAL: Color32 = Color32::from_rgba_unmultiplied_const(255, 255, 255, 178);
const TINT_PRIMARY_ONLY: Color32 = Color32::from_rgba_unmultiplied_const(255, 0, 0, 178);
const TINT_COMPARE_ONLY: Color32 = Color32::from_rgba_unmultiplied_const(0, 255, 0, 178);
/// `innerSize` of From Nothing's ring around its keystone, in tree units.
const FROM_NOTHING_INNER: f32 = 150.0;

/// A socketed jewel and its radius index in the spec it belongs to.
struct Socketed {
    item: Arc<JewelItem>,
    radius_index: Option<usize>,
}

impl Painter<'_> {
    /// The art drawn over an allocated socket: a unique's own art when the tree has it, else
    /// the jewel's base.
    pub(super) fn jewel_art(&self, socket: NodeId) -> Option<String> {
        let item_id = *self.spec.jewels.get(&socket)?;
        let item = self.items.item(i64::from(item_id))?;
        if item.rarity == "UNIQUE"
            && let Some(title) = item.title.as_ref().filter(|t| self.res.catalog.get(t).is_some())
        {
            return Some(title.clone());
        }
        item.base_name.clone()
    }

    /// The colour a node in the hovered socket's radius takes: the first annulus holding it
    /// for Thread of Hope-like jewels, else the first full disc (of the upgraded radii when
    /// the jewel's radius is upgraded).
    pub(super) fn socket_radius_color(&self, socket: &SpecNode, id: NodeId) -> Option<Color32> {
        let in_radius = socket.base.nodes_in_radius.as_ref()?;
        let jewel = self.socketed(socket.id());
        let radii = &self.spec.tree.jewel_radii.radii;
        let found = if jewel.as_ref().is_some_and(|j| self.is_variable(&j.item)) {
            radii.iter().zip(in_radius).find(|(r, set)| set.contains(&id) && r.inner != 0.0)
        } else {
            let increased = jewel.as_ref().is_some_and(|j| j.radius_index != j.item.jewel_radius_index);
            radii.iter().zip(in_radius).find(|(r, set)| r.increased == increased && set.contains(&id) && r.inner == 0.0)
        };
        found.and_then(|(r, _)| radius_color(r))
    }

    pub(super) fn jewel_rings(&mut self) {
        let spec = self.spec;
        let sockets: Vec<NodeId> = spec.tree.sockets.iter().copied().collect();
        for socket_id in sockets {
            let Some(node) = spec.node(socket_id) else { continue };
            if node.base.name == "Charm Socket" || node.base.contain_jewel_socket || node.base.no_radius {
                continue;
            }
            if node.base.expansion_jewel.as_ref().is_some_and(|e| e.size != 2) {
                continue;
            }
            let Some(art) = self.res.art.nodes.get(&socket_id) else { continue };
            let center = self.t.to_screen(art.x, art.y);
            let jewel = self.socketed(socket_id);
            let compare = self.overlays.compare;
            let compared = compare.and_then(|c| c.jewel_items.get(&socket_id)).map(|c| Socketed { item: c.item.clone(), radius_index: c.radius_index });
            if self.hover.node == Some(socket_id) {
                self.radius_preview(center, jewel.as_ref().or(compared.as_ref()));
            }
            let compare_alloc = compare.and_then(|c| c.nodes.get(&socket_id)).is_some_and(|n| n.alloc);
            if !node.alloc && !compare_alloc {
                continue;
            }
            let p_has = jewel.as_ref().filter(|j| j.item.jewel_radius_index.is_some());
            let c_has = compared.as_ref().filter(|j| j.item.jewel_radius_index.is_some());
            let mut same = compare.is_none_or(|c| c.jewels.get(&socket_id) == self.overlays.jewels.get(&socket_id));
            if let (true, Some(p), Some(c)) = (same, p_has, c_has) {
                same = p.radius_index == c.radius_index;
            }
            if let Some(p) = p_has {
                let tint = if compare.is_none() || same { TINT_NEUTRAL } else { TINT_PRIMARY_ONLY };
                self.jewel_radius(p, center, tint);
            }
            if let Some(c) = c_has.filter(|_| !same) {
                self.jewel_radius(c, center, TINT_COMPARE_ONLY);
            }
        }
        self.intuitive_leap_rings();
    }

    /// `GetSocketAndJewelForNodeID`'s jewel in this spec.
    fn socketed(&self, socket: NodeId) -> Option<Socketed> {
        let item = self.spec.get_jewel(*self.spec.jewels.get(&socket)?)?;
        Some(Socketed { radius_index: self.spec.get_jewel_radius_index(&item), item })
    }

    /// `jewelRadiusLabel == "Variable"`: Thread of Hope-like jewels, whose radius is an annulus.
    fn is_variable(&self, item: &JewelItem) -> bool {
        item.jewel_radius_index.and_then(|i| self.radius(i)).is_some_and(|r| r.label == "Variable")
    }

    fn radius(&self, index: usize) -> Option<&JewelRadius> {
        index.checked_sub(1).and_then(|i| self.spec.tree.jewel_radii.radii.get(i))
    }

    /// The radii a jewel in the hovered socket could have, in their colours.
    fn radius_preview(&mut self, center: Pos2, jewel: Option<&Socketed>) {
        let multiplier = super::jewel_distance_multiplier() * self.t.scale;
        let variable = jewel.is_some_and(|j| self.is_variable(&j.item));
        let increased = jewel.is_some_and(|j| j.radius_index != j.item.jewel_radius_index);
        let radii = self.spec.tree.jewel_radii.radii.clone();
        for radius in &radii {
            let color = radius_color(radius).unwrap_or(Color32::WHITE);
            let (outer, inner) = (radius.outer as f32 * multiplier, radius.inner as f32 * multiplier);
            if variable {
                if inner != 0.0 {
                    self.sprite_quad(RING, center, vec2(outer, outer), layer::NODE, color);
                    self.sprite_quad(RING, center, vec2(inner, inner), layer::NODE, color);
                }
            } else if inner == 0.0 && radius.increased == increased {
                self.sprite_quad(RING, center, vec2(outer, outer), layer::NODE, color);
            }
        }
    }

    /// `drawJewelRadius`: From Nothing rings its keystones, conquered jewels their faction's
    /// circles, any other jewel the shaded rings.
    fn jewel_radius(&mut self, jewel: &Socketed, center: Pos2, tint: Color32) {
        let Some(radius) = jewel.radius_index.and_then(|i| self.radius(i)).cloned() else { return };
        let multiplier = super::jewel_distance_multiplier() * self.t.scale;
        let outer = radius.outer as f32 * multiplier;
        let inner = radius.inner as f32 * multiplier * 1.06;
        let data = jewel.item.jewel_data.as_ref();
        if jewel.item.title == "From Nothing" {
            let keystones = data.map(|d| d.from_nothing_keystones.clone()).unwrap_or_default();
            for name in &keystones {
                let Some(at) = self.keystone_position(name) else { continue };
                let inner = FROM_NOTHING_INNER * self.t.scale;
                self.shaded_rings(at, outer, Some(inner), tint);
            }
            return;
        }
        if let Some(kind) = data.and_then(|d| d.conquered_by.as_ref()).map(|c| c.conqueror.kind.as_str()).filter(|k| !k.is_empty()) {
            let (first, second) = conqueror_circles(kind);
            self.rotating(&first, center, outer, -0.7, tint);
            self.rotating(&second, center, outer, 0.7, tint);
            return;
        }
        self.shaded_rings(center, outer, Some(inner), tint);
    }

    /// The rings of allocated keystones that let nodes in their radius be allocated.
    fn intuitive_leap_rings(&mut self) {
        let multiplier = super::jewel_distance_multiplier() * self.t.scale;
        let leaps: Vec<usize> = self.spec.intuitive_leap_like_nodes.iter().filter(|m| m.from == "Keystone").map(|m| m.radius_index).collect();
        for index in leaps {
            let Some(outer) = self.radius(index).map(|r| r.outer as f32 * multiplier) else { continue };
            let keystones: Vec<NodeId> = self.spec.alloc_nodes.iter().copied().filter(|id| self.spec.node(*id).is_some_and(|n| n.node_type() == NodeType::Keystone)).collect();
            for id in keystones {
                let Some(art) = self.res.art.nodes.get(&id) else { continue };
                let at = self.t.to_screen(art.x, art.y);
                self.shaded_rings(at, outer, None, Color32::WHITE);
            }
        }
    }

    fn keystone_position(&self, name: &str) -> Option<Pos2> {
        let pob_tree::KeystoneRef::Tree(id) = *self.spec.tree.keystone_map.get(name)? else { return None };
        let art = self.res.art.nodes.get(&id)?;
        Some(self.t.to_screen(art.x, art.y))
    }

    fn shaded_rings(&mut self, center: Pos2, outer: f32, inner: Option<f32>, tint: Color32) {
        self.rotating(SHADED_OUTER_RING, center, outer, -0.7, tint);
        self.rotating(SHADED_OUTER_RING_FLIPPED, center, outer, 0.7, tint);
        if let Some(inner) = inner {
            self.rotating(SHADED_INNER_RING, center, inner, -0.7, tint);
            self.rotating(SHADED_INNER_RING_FLIPPED, center, inner, 0.7, tint);
        }
    }

    /// `DrawImageRotated`: slowly spinning rings unless animations are off.
    fn rotating(&mut self, name: &str, c: Pos2, half: f32, speed: f32, color: Color32) {
        let Some(sprite) = self.res.catalog.get(name).copied() else { return };
        let Some(texture) = self.res.textures.texture(&self.res.catalog, &sprite) else { return };
        self.spun |= self.animate;
        let rot = if self.animate { speed * self.time * 1000.0 * 0.00003 } else { 0.0 };
        let (sin, cos) = rot.sin_cos();
        let pos = [
            pos2(c.x - half * cos + half * sin, c.y - half * sin - half * cos),
            pos2(c.x + half * cos + half * sin, c.y + half * sin - half * cos),
            pos2(c.x + half * cos - half * sin, c.y + half * sin + half * cos),
            pos2(c.x - half * cos - half * sin, c.y - half * sin + half * cos),
        ];
        self.list.quad(layer::NODE, texture, pos, crate::tabs::tree::draw::corners(sprite.uv), color);
    }
}

/// The two circle sprites of a conqueror's faction.
fn conqueror_circles(kind: &str) -> (String, String) {
    const DIR: &str = "art/textures/interface/2d/2dart/uiimages/ingame/";
    if kind == "abyss" {
        let circle = format!("{DIR}abyss/abysspassiveskillscreenjewelcircle1.dds");
        return (circle.clone(), circle);
    }
    let kind = if kind == "kalguur" { "kalguuran" } else { kind };
    (format!("{DIR}passiveskillscreen{kind}jewelcircle1.dds"), format!("{DIR}passiveskillscreen{kind}jewelcircle2.dds"))
}

fn radius_color(radius: &JewelRadius) -> Option<Color32> {
    parse_hex_color(radius.col.trim_start_matches("^x"))
}
