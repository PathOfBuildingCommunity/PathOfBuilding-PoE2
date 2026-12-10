//! Per-tree drawing data precomputed from `tree.lua` (`PassiveTree.lua`): node overlays and
//! target sizes, connector quads and the class/ascendancy backgrounds.

use std::collections::HashMap;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use eframe::egui::{Pos2, pos2};
use pob_tree::node::{NodeId, NodeType, TreeNode};
use pob_tree::PassiveTree;
use serde_json::Value as Json;

use super::assets::Catalog;

/// `nodeOverlay` frame names by allocation state.
#[derive(Clone, Debug, Default)]
pub struct Overlay {
    pub alloc: String,
    pub path: String,
    pub unalloc: String,
}

impl Overlay {
    pub fn for_state(&self, state: NodeState) -> &str {
        match state {
            NodeState::Alloc => &self.alloc,
            NodeState::Path => &self.path,
            NodeState::Unalloc => &self.unalloc,
        }
    }

    fn from_json(v: &Json) -> Option<Self> {
        let s = |k: &str| v.get(k).and_then(Json::as_str).map(str::to_string);
        Some(Self { alloc: s("alloc")?, path: s("path")?, unalloc: s("unalloc")? })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeState {
    Alloc,
    Path,
    Unalloc,
}

/// `GetNodeTargetSize`: art sizes in tree units.
#[derive(Clone, Copy, Debug, Default)]
pub struct TargetSize {
    pub base: Option<f32>,
    pub overlay: Option<f32>,
    pub effect: Option<f32>,
}

#[derive(Clone, Debug)]
pub struct NodeArt {
    pub x: f32,
    pub y: f32,
    pub target: TargetSize,
    pub overlay: Option<Overlay>,
    /// Hover radius squared (`node.rsq`), set for nodes with an overlay.
    pub rsq: Option<f32>,
    /// `node.size`, used to place the tooltip.
    pub size: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConnectorState {
    Normal,
    Intermediate,
    Active,
}

impl ConnectorState {
    pub const ALL: [ConnectorState; 3] = [ConnectorState::Normal, ConnectorState::Intermediate, ConnectorState::Active];

    fn name(self) -> &'static str {
        match self {
            ConnectorState::Normal => "Normal",
            ConnectorState::Intermediate => "Intermediate",
            ConnectorState::Active => "Active",
        }
    }

    fn index(self) -> usize {
        self as usize
    }
}

/// A connector quad between two nodes; vertices are in tree space per state.
#[derive(Clone, Debug)]
pub struct Connector {
    pub node1: NodeId,
    pub node2: NodeId,
    pub ascendancy: Option<String>,
    verts: [[Pos2; 4]; 3],
    pub uv: [Pos2; 4],
    asset_names: [String; 3],
    pub min: Pos2,
    pub max: Pos2,
}

impl Connector {
    pub fn verts(&self, state: ConnectorState) -> &[Pos2; 4] {
        &self.verts[state.index()]
    }

    pub fn asset(&self, state: ConnectorState) -> &str {
        &self.asset_names[state.index()]
    }
}

#[derive(Clone, Debug)]
pub struct Background {
    pub image: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Debug)]
pub struct ClassBackground {
    pub bg: Background,
    pub active_size: (f32, f32),
    pub center_size: (f32, f32),
}

#[derive(Clone, Debug)]
pub struct AscendancyBackground {
    /// `ascendClass.id or ascendClass.name`, the key of `ascendNameMap`.
    pub key: String,
    pub bg: Background,
    pub replace: bool,
    pub replace_by: Option<String>,
}

pub struct TreeArt {
    pub nodes: HashMap<NodeId, NodeArt>,
    pub connectors: Vec<Connector>,
    pub class_backgrounds: HashMap<u32, ClassBackground>,
    /// Keyed by class id then ascendancy index (1-based, as `curAscendClassId`).
    pub class_ascend_backgrounds: HashMap<(u32, usize), Background>,
    pub ascendancy_backgrounds: Vec<AscendancyBackground>,
}

impl TreeArt {
    pub fn build(tree: &PassiveTree, json: &Json, catalog: &Catalog) -> Self {
        let type_overlays: HashMap<String, Overlay> = json
            .get("nodeOverlay")
            .and_then(Json::as_object)
            .map(|m| m.iter().filter_map(|(k, v)| Some((k.clone(), Overlay::from_json(v)?))).collect())
            .unwrap_or_default();
        let json_nodes = json.get("nodes").and_then(Json::as_object);
        let mut nodes = HashMap::new();
        for node in tree.nodes.values() {
            let Some((x, y)) = node.x.zip(node.y) else { continue };
            let own = json_nodes.and_then(|m| m.get(&node.id.to_string())).and_then(|n| n.get("nodeOverlay")).and_then(Overlay::from_json);
            let overlay = own.or_else(|| type_overlays.get(node.node_type.as_str()).cloned());
            let target = target_size(node);
            let size = target.overlay.or(target.base).unwrap_or(0.0);
            let rsq = overlay.as_ref().map(|_| size * size);
            nodes.insert(node.id, NodeArt { x: x as f32, y: y as f32, target, overlay, rsq, size });
        }
        let connection_art = |key: &str| json.get("connectionArt").and_then(|c| c.get(key)).and_then(Json::as_str).unwrap_or("Character").to_string();
        let default_art = (connection_art("default"), connection_art("ascendancy"));
        let connectors = build_connectors(tree, catalog, &default_art);
        let (class_backgrounds, class_ascend_backgrounds, ascendancy_backgrounds) = backgrounds(json);
        Self { nodes, connectors, class_backgrounds, class_ascend_backgrounds, ascendancy_backgrounds }
    }
}

/// `PassiveTreeClass:GetNodeTargetSize` (with `scaleImage` 1).
fn target_size(node: &TreeNode) -> TargetSize {
    let t = |base: Option<f32>, overlay: Option<f32>, effect: Option<f32>| TargetSize { base, overlay, effect };
    let asc = node.ascendancy_name.is_some();
    match node.node_type {
        _ if node.is_ascendancy_start => t(None, Some(50.0), None),
        NodeType::Normal if asc => t(Some(37.0), Some(80.0), None),
        _ if node.contain_jewel_socket => t(Some(80.0), Some(80.0), None),
        _ if asc => t(Some(54.0), Some(100.0), None),
        NodeType::Notable => t(Some(54.0), Some(80.0), Some(380.0)),
        NodeType::AscendClassStart => t(Some(16.0), Some(24.0), Some(380.0)),
        NodeType::OnlyImage => t(Some(380.0), None, None),
        NodeType::Keystone => t(Some(82.0), Some(120.0), Some(380.0)),
        NodeType::Normal => t(Some(37.0), Some(54.0), None),
        NodeType::Socket => t(Some(76.0), Some(76.0), None),
        NodeType::ClassStart => t(Some(37.0), Some(1.0), None),
        NodeType::Mastery => t(Some(0.0), None, None),
    }
}

fn build_connectors(tree: &PassiveTree, catalog: &Catalog, default_art: &(String, String)) -> Vec<Connector> {
    let mut out = Vec::new();
    for node in tree.nodes.values() {
        for connection in &node.connections {
            let Some(other) = tree.nodes.get(&connection.id) else { continue };
            if node.node_type == NodeType::OnlyImage || other.node_type == NodeType::OnlyImage || node.id == other.id {
                continue;
            }
            if node.ascendancy_name != other.ascendancy_name || !node.classes_start.is_empty() || !other.classes_start.is_empty() {
                continue;
            }
            let art = node.connection_art.clone().or_else(|| other.connection_art.clone()).unwrap_or_else(|| {
                if node.ascendancy_name.is_some() { default_art.1.clone() } else { default_art.0.clone() }
            });
            out.extend(build_connector(tree, catalog, node, other, connection.orbit, &art));
        }
    }
    out
}

struct Ends {
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
}

/// `PassiveTreeClass:BuildConnector`.
fn build_connector(tree: &PassiveTree, catalog: &Catalog, n1: &TreeNode, n2: &TreeNode, orbit: i32, art: &str) -> Vec<Connector> {
    let (Some(x1), Some(y1), Some(x2), Some(y2)) = (n1.x, n1.y, n2.x, n2.y) else { return Vec::new() };
    let radii = &tree.constants.orbit_radii;
    let base = |kind: String| ConnectorBase { node1: n1.id, node2: n2.id, ascendancy: n1.ascendancy_name.clone(), art: art.to_string(), kind };
    let abs_orbit = orbit.unsigned_abs() as usize;
    if orbit != 0 && abs_orbit < radii.len() {
        let r = radii[abs_orbit];
        let (dx, dy) = (x2 - x1, y2 - y1);
        let dist = (dx * dx + dy * dy).sqrt();
        if dist < r * 2.0 {
            let perp = (r * r - dist * dist / 4.0).sqrt() * if orbit > 0 { 1.0 } else { -1.0 };
            let cx = x1 + dx / 2.0 + perp * (dy / dist);
            let cy = y1 + dy / 2.0 - perp * (dx / dist);
            let mut a1 = (y1 - cy).atan2(x1 - cx);
            let mut a2 = (y2 - cy).atan2(x2 - cx);
            if a1 > a2 {
                std::mem::swap(&mut a1, &mut a2);
            }
            let mut arc = a2 - a1;
            if arc >= PI {
                std::mem::swap(&mut a1, &mut a2);
                arc = PI * 2.0 - arc;
            }
            a1 += FRAC_PI_2;
            if arc <= PI {
                return arcs(catalog, base(format!("Orbit{abs_orbit}")), arc, cx, cy, a1);
            }
        }
    } else if n1.group == n2.group && n1.orbit == n2.orbit && orbit == 0 {
        let (mut a, mut b) = (n1, n2);
        let (mut angle_a, mut angle_b) = (a.angle.unwrap_or(0.0), b.angle.unwrap_or(0.0));
        if angle_a > angle_b {
            std::mem::swap(&mut a, &mut b);
            std::mem::swap(&mut angle_a, &mut angle_b);
        }
        let mut arc = angle_b - angle_a;
        if arc >= PI {
            std::mem::swap(&mut a, &mut b);
            std::mem::swap(&mut angle_a, &mut angle_b);
            arc = PI * 2.0 - arc;
        }
        if arc <= PI
            && let Some(group) = a.group.and_then(|g| tree.group(g))
        {
            return arcs(catalog, base(format!("Orbit{}", a.orbit)), arc, group.x, group.y, angle_a);
        }
    }
    line(catalog, base("LineConnector".into()), Ends { x1, y1, x2, y2 }).into_iter().collect()
}

struct ConnectorBase {
    node1: NodeId,
    node2: NodeId,
    ascendancy: Option<String>,
    art: String,
    kind: String,
}

impl ConnectorBase {
    fn asset_names(&self) -> [String; 3] {
        ConnectorState::ALL.map(|s| format!("{}{}{}", self.art, self.kind, s.name()))
    }

    fn finish(&self, verts: [[Pos2; 4]; 3], uv: [Pos2; 4]) -> Connector {
        let all = verts.iter().flatten();
        let min = all.clone().fold(pos2(f32::INFINITY, f32::INFINITY), |m, p| pos2(m.x.min(p.x), m.y.min(p.y)));
        let max = all.fold(pos2(f32::NEG_INFINITY, f32::NEG_INFINITY), |m, p| pos2(m.x.max(p.x), m.y.max(p.y)));
        Connector {
            node1: self.node1,
            node2: self.node2,
            ascendancy: self.ascendancy.clone(),
            verts,
            uv,
            asset_names: self.asset_names(),
            min,
            max,
        }
    }
}

/// Arcs over 90 degrees are drawn as two mirrored halves.
fn arcs(catalog: &Catalog, base: ConnectorBase, arc: f64, cx: f64, cy: f64, angle: f64) -> Vec<Connector> {
    if arc > FRAC_PI_2 {
        let half = arc / 2.0;
        return vec![build_arc(catalog, &base, half, cx, cy, angle, false), build_arc(catalog, &base, half, cx, cy, angle, true)];
    }
    vec![build_arc(catalog, &base, arc, cx, cy, angle, false)]
}

/// `PassiveTreeClass:BuildArc`: the 90 degree arc texture on a kite-shaped quad, clipped to
/// the arc angle.
fn build_arc(catalog: &Catalog, base: &ConnectorBase, arc: f64, cx: f64, cy: f64, angle: f64, mirrored: bool) -> Connector {
    let clip = FRAC_PI_4 - arc / 2.0;
    let p = 1.0 - clip.tan().max(0.0);
    let mut angle = angle - clip;
    if mirrored {
        angle += arc;
    }
    let names = base.asset_names();
    let verts = ConnectorState::ALL.map(|state| {
        let size = catalog.get(&names[state.index()]).map_or(0.0, |s| s.width as f64);
        let sq2 = std::f64::consts::SQRT_2;
        let (ox, oy) = (size * sq2 * (angle + FRAC_PI_4).sin(), size * sq2 * -(angle + FRAC_PI_4).cos());
        let (kx, ky) = (cx + ox, cy + oy);
        let mut v = [
            pos2(cx as f32, cy as f32),
            pos2((kx + (size * angle.sin() - ox) * p) as f32, (ky + (size * -angle.cos() - oy) * p) as f32),
            pos2(kx as f32, ky as f32),
            pos2((kx + (size * angle.cos() - ox) * p) as f32, (ky + (size * angle.sin() - oy) * p) as f32),
        ];
        if mirrored {
            v.swap(1, 3);
        }
        v
    });
    let p = p as f32;
    base.finish(verts, [pos2(1.0, 1.0), pos2(0.0, p), pos2(0.0, 0.0), pos2(p, 0.0)])
}

/// A straight connector: the line art tiled along the line.
fn line(catalog: &Catalog, base: ConnectorBase, e: Ends) -> Option<Connector> {
    let art = catalog.get(&format!("{}LineConnectorNormal", base.art))?;
    let (vx, vy) = (e.x2 - e.x1, e.y2 - e.y1);
    let dist = (vx * vx + vy * vy).sqrt();
    let scale = art.height as f64 * 0.5 / dist;
    let (nx, ny) = (vx * scale, vy * scale);
    let end_s = (dist / art.width as f64) as f32;
    let quad = [
        pos2((e.x1 - ny) as f32, (e.y1 + nx) as f32),
        pos2((e.x1 + ny) as f32, (e.y1 - nx) as f32),
        pos2((e.x2 + ny) as f32, (e.y2 - nx) as f32),
        pos2((e.x2 - ny) as f32, (e.y2 + nx) as f32),
    ];
    Some(base.finish([quad; 3], [pos2(0.0, 1.0), pos2(0.0, 0.0), pos2(end_s, 0.0), pos2(end_s, 1.0)]))
}

type Backgrounds = (HashMap<u32, ClassBackground>, HashMap<(u32, usize), Background>, Vec<AscendancyBackground>);

fn backgrounds(json: &Json) -> Backgrounds {
    let mut classes = HashMap::new();
    let mut class_ascend = HashMap::new();
    let mut ascendancies = Vec::new();
    let list: Vec<&Json> = match json.get("classes") {
        Some(Json::Array(a)) => a.iter().collect(),
        Some(Json::Object(m)) => m.values().collect(),
        _ => Vec::new(),
    };
    for class in list {
        let Some(id) = class.get("integerId").and_then(Json::as_u64).map(|i| i as u32) else { continue };
        if let Some(bg) = class.get("background").and_then(background) {
            let size = |k: &str| {
                let v = class["background"].get(k);
                let n = |d: &str| v.and_then(|v| v.get(d)).and_then(Json::as_f64).unwrap_or(0.0) as f32;
                (n("width"), n("height"))
            };
            classes.insert(id, ClassBackground { bg, active_size: size("active"), center_size: size("bg") });
        }
        for (i, asc) in class.get("ascendancies").and_then(Json::as_array).into_iter().flatten().enumerate() {
            let Some(bg) = asc.get("background").and_then(background) else { continue };
            class_ascend.insert((id, i + 1), bg.clone());
            let key = asc.get("id").or_else(|| asc.get("name")).and_then(Json::as_str).unwrap_or_default().to_string();
            ascendancies.push(AscendancyBackground {
                key,
                bg,
                replace: asc.get("replace").is_some_and(|v| !v.is_null()),
                replace_by: asc.get("replaceBy").and_then(Json::as_str).map(str::to_string),
            });
        }
    }
    (classes, class_ascend, ascendancies)
}

fn background(v: &Json) -> Option<Background> {
    let n = |k: &str| v.get(k).and_then(Json::as_f64).unwrap_or(0.0) as f32;
    Some(Background { image: v.get("image")?.as_str()?.to_string(), x: n("x"), y: n("y"), width: n("width"), height: n("height") })
}
