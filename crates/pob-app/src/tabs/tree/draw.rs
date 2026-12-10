//! Layered textured quads, batched into one mesh per run of the same layer and texture
//! (the `SetDrawLayer` / `DrawImageQuad` model of SimpleGraphic).

use eframe::egui::{Color32, Mesh, Painter, Pos2, Rect, Shape, TextureId, epaint::Vertex, pos2};

/// SimpleGraphic draw layers used by the tree view.
pub mod layer {
    pub const BACKGROUND: u8 = 0;
    pub const EFFECT: u8 = 15;
    pub const CONNECTOR: u8 = 20;
    pub const NODE: u8 = 25;
    pub const SEARCH: u8 = 30;
}

struct Quad {
    layer: u8,
    texture: TextureId,
    pos: [Pos2; 4],
    uv: [Pos2; 4],
    color: Color32,
}

#[derive(Default)]
pub struct DrawList {
    quads: Vec<Quad>,
}

impl DrawList {
    /// A quad with corners in drawing order (top-left, top-right, bottom-right, bottom-left
    /// for upright images).
    pub fn quad(&mut self, layer: u8, texture: TextureId, pos: [Pos2; 4], uv: [Pos2; 4], color: Color32) {
        self.quads.push(Quad { layer, texture, pos, uv, color });
    }

    pub fn rect(&mut self, layer: u8, texture: TextureId, rect: Rect, uv: Rect, color: Color32) {
        self.quad(layer, texture, corners(rect), corners(uv), color);
    }

    pub fn paint(mut self, painter: &Painter) {
        self.quads.sort_by_key(|q| q.layer);
        let mut mesh: Option<Mesh> = None;
        for quad in &self.quads {
            if mesh.as_ref().is_some_and(|m| m.texture_id != quad.texture) {
                painter.add(Shape::mesh(mesh.take().expect("checked")));
            }
            let m = mesh.get_or_insert_with(|| Mesh::with_texture(quad.texture));
            let base = m.vertices.len() as u32;
            for (pos, uv) in quad.pos.iter().zip(quad.uv) {
                m.vertices.push(Vertex { pos: *pos, uv, color: quad.color });
            }
            m.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
        if let Some(m) = mesh {
            painter.add(Shape::mesh(m));
        }
    }
}

pub fn corners(r: Rect) -> [Pos2; 4] {
    [r.min, pos2(r.max.x, r.min.y), r.max, pos2(r.min.x, r.max.y)]
}
