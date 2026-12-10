//! The tree table both tree scripts build: its shape, the orbit constants and
//! ascendancy layout passes they share, and the `tree.lua` / `tree.json` output.

use std::collections::{BTreeMap, HashMap};

use anyhow::Result;

use crate::context::Ctx;
use crate::dkjson;
use crate::lua_lit::{Lit, LitTable};
use crate::lua_util::write_lua_table;

const ORBIT_RADII: [f64; 10] = [0.0, 82.0, 162.0, 335.0, 493.0, 662.0, 846.0, 251.0, 1080.0, 1322.0];
/// Arc (degrees) the ascendancies of one start node are spread over, by how many there are.
const ARC_ANGLE: [f64; 10] = [0.0, 0.0, 12.0, 24.0, 36.0, 48.0, 60.0, 72.0, 84.0, 96.0];

#[derive(Default)]
pub struct Tree {
    pub id: String,
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
    pub classes: Vec<Class>,
    pub groups: BTreeMap<i64, Group>,
    pub nodes: BTreeMap<i64, Node>,
    pub assets: LitTable,
    pub dds_coords: LitTable,
    pub sprite_coords: Option<LitTable>,
    pub jewel_slots: Vec<Lit>,
    pub skills_per_orbit: Vec<f64>,
    pub orbit_angles: Vec<Vec<f64>>,
}

pub struct Class {
    pub name: String,
    /// Every field but `ascendancies`.
    pub fields: LitTable,
    pub ascendancies: Vec<Ascendancy>,
}

pub struct Ascendancy {
    pub id: String,
    pub name: String,
    pub internal_id: String,
    pub replace: Option<String>,
    pub replace_by: Option<String>,
    /// `background` without `x`/`y`.
    pub background: LitTable,
    pub x: Lit,
    pub y: Lit,
}

pub struct Group {
    pub x: f64,
    pub y: f64,
    pub orbits: Lit,
    pub nodes: Vec<f64>,
}

pub struct Node {
    pub group: i64,
    pub orbit: f64,
    pub orbit_index: f64,
    pub classes_start: Option<Vec<String>>,
    /// The node table as written, including the fields above.
    pub fields: LitTable,
}

/// `ascendancyGroups[name]`: its start node and the groups holding its nodes.
#[derive(Default)]
pub struct AscendancyGroups {
    pub start_id: Option<i64>,
    pub groups: Vec<i64>,
}

impl AscendancyGroups {
    pub fn add_group(&mut self, group: i64) {
        if !self.groups.contains(&group) {
            self.groups.push(group);
        }
    }
}

/// `skillsPerOrbit` from the highest orbit index seen per orbit (rounded up to
/// a multiple of 12 past the first), then `orbitAnglesByOrbit`.
pub fn set_orbit_constants(tree: &mut Tree, max_index: &BTreeMap<i64, f64>) {
    tree.skills_per_orbit = (1..)
        .map_while(|i| max_index.get(&i).map(|&v| if i == 1 { v } else { (v / 12.0).ceil() * 12.0 }))
        .collect();
    tree.orbit_angles = tree.skills_per_orbit.iter().map(|&n| orbit_angles(n)).collect();
}

/// `CalcOrbitAngles`.
fn orbit_angles(nodes_in_orbit: f64) -> Vec<f64> {
    let degrees: Vec<f64> = if nodes_in_orbit == 16.0 {
        vec![0.0, 30.0, 45.0, 60.0, 90.0, 120.0, 135.0, 150.0, 180.0, 210.0, 225.0, 240.0, 270.0, 300.0, 315.0, 330.0]
    } else if nodes_in_orbit == 40.0 {
        vec![
            0.0, 10.0, 20.0, 30.0, 40.0, 45.0, 50.0, 60.0, 70.0, 80.0, 90.0, 100.0, 110.0, 120.0, 130.0, 135.0, 140.0, 150.0,
            160.0, 170.0, 180.0, 190.0, 200.0, 210.0, 220.0, 225.0, 230.0, 240.0, 250.0, 260.0, 270.0, 280.0, 290.0, 300.0,
            310.0, 315.0, 320.0, 330.0, 340.0, 350.0,
        ]
    } else {
        let n = nodes_in_orbit as i64;
        (0..=n).map(|i| 360.0 * i as f64 / nodes_in_orbit).collect()
    };
    degrees.into_iter().map(f64::to_radians).collect()
}

/// Moves every ascendancy onto an arc beyond the tree's edge, facing the start
/// node of its class, and shifts its groups along with it.
pub fn position_ascendancies(ctx: &Ctx, tree: &mut Tree, start_ids: &[i64], groups_of: &HashMap<String, AscendancyGroups>) {
    let radius_tree = ((tree.max_x - tree.min_x).max(tree.max_y - tree.min_y) + 700.0) / 2.0;
    let hard_coded = radius_tree + 2800.0;
    for start_id in start_ids {
        let node_start = &tree.nodes[start_id];
        let classes_start = node_start.classes_start.clone().unwrap_or_default();
        let group = &tree.groups[&node_start.group];
        let angle_to_center = group.y.atan2(group.x);

        let mut chosen = Vec::new();
        let mut total = 0usize;
        for (ci, class) in tree.classes.iter().enumerate() {
            for name in &classes_start {
                if *name == class.name {
                    total += class.ascendancies.len();
                    chosen.push(ci);
                }
            }
        }
        let arc = ARC_ANGLE[total];
        let start_angle = angle_to_center - (arc / 2.0).to_radians();
        let angle_step = (arc / (total as f64 - 1.0)).to_radians();
        let mut j = 1.0;
        for ci in chosen {
            for ai in 0..tree.classes[ci].ascendancies.len() {
                let angle = start_angle + (j - 1.0) * angle_step;
                let (cx, cy) = (hard_coded * angle.cos(), hard_coded * angle.sin());
                let asc_id = tree.classes[ci].ascendancies[ai].id.clone();
                let Some(info) = groups_of.get(&asc_id) else {
                    eprintln!("Ascendancy group {asc_id} not found");
                    continue;
                };
                let Some(asc_node) = info.start_id.and_then(|id| tree.nodes.get(&id)) else {
                    eprintln!("Ascendancy node {asc_id} not found");
                    continue;
                };
                let asc = &mut tree.classes[ci].ascendancies[ai];
                asc.x = Lit::Num(cx);
                asc.y = Lit::Num(cy);
                let internal_id = asc.internal_id.clone();

                let group_asc = &tree.groups[&asc_node.group];
                let inner_radius = ctx.dat("ascendancy").get_row_str("Id", &internal_id).expect("ascendancy row").num("distanceTree");
                let new_inner_x = cx + angle_to_center.cos() * inner_radius;
                let new_inner_y = cy + angle_to_center.sin() * inner_radius;
                let node_angle = tree.orbit_angles[asc_node.orbit as usize][asc_node.orbit_index as usize];
                let orbit_radius = ORBIT_RADII[asc_node.orbit as usize];
                let offset_x = new_inner_x - node_angle.sin() * orbit_radius - group_asc.x;
                let offset_y = new_inner_y + node_angle.cos() * orbit_radius - group_asc.y;

                for gid in &info.groups {
                    let g = tree.groups.get_mut(gid).expect("ascendancy group");
                    g.x += offset_x;
                    g.y += offset_y;
                    tree.min_x = tree.min_x.min(g.x - hard_coded / 2.0);
                    tree.min_y = tree.min_y.min(g.y - hard_coded / 2.0);
                    tree.max_x = tree.max_x.max(g.x + hard_coded / 2.0);
                    tree.max_y = tree.max_y.max(g.y + hard_coded / 2.0);
                }
                j += 1.0;
            }
        }
    }
}

/// Places each replacing ascendancy (`to`) where the one it replaces (`from`) went.
pub fn fix_replacements(tree: &mut Tree, replacements: &[(String, String)], mark_replace: bool) {
    eprintln!("Fixing replace ascendancies position...");
    for (from, to) in replacements {
        let find = |name: &str| {
            let mut found = None;
            for (ci, class) in tree.classes.iter().enumerate() {
                for (ai, asc) in class.ascendancies.iter().enumerate() {
                    if asc.name == name {
                        found = Some((ci, ai));
                    }
                }
            }
            found
        };
        let Some((fc, fa)) = find(from) else {
            eprintln!("From ascendancy {from} not found");
            continue;
        };
        let Some((tc, ta)) = find(to) else {
            eprintln!("To ascendancy {to} not found");
            continue;
        };
        tree.classes[fc].ascendancies[fa].replace_by = Some(to.clone());
        let (x, y) = {
            let f = &tree.classes[fc].ascendancies[fa];
            (f.x.clone(), f.y.clone())
        };
        let t = &mut tree.classes[tc].ascendancies[ta];
        if mark_replace {
            t.replace = Some(from.clone());
        }
        t.x = x;
        t.y = y;
    }
}

/// Writes `tree.lua` (and `tree.json` beside it when asked) under `src/<rel_lua>`.
pub fn write(ctx: &Ctx, tree: &Tree, rel_lua: &str, json: bool) -> Result<()> {
    let lit = tree.to_lit();
    let Lit::Table(t) = &lit else { unreachable!() };
    eprintln!("Generating lua tree file");
    let mut out = String::from("return ");
    write_lua_table(&mut out, t, Some(1));
    ctx.ws.write_text(rel_lua, &out)?;
    if !json {
        return Ok(());
    }
    eprintln!("Generating JSON tree file");
    let rel_json = pob_lua_pattern::replace(rel_lua, ".lua", ".json");
    ctx.ws.write_text(&rel_json, &dkjson::encode(&lit))
}

impl Tree {
    fn to_lit(&self) -> Lit {
        let mut t = LitTable::default();
        set(&mut t, "tree", s(&self.id));
        set(&mut t, "min_x", Lit::Num(self.min_x));
        set(&mut t, "min_y", Lit::Num(self.min_y));
        set(&mut t, "max_x", Lit::Num(self.max_x));
        set(&mut t, "max_y", Lit::Num(self.max_y));
        set(&mut t, "classes", arr(self.classes.iter().map(Class::to_lit)));
        let groups = self.groups.iter().map(|(k, g)| (Lit::Num(*k as f64), g.to_lit()));
        set(&mut t, "groups", Lit::Table(LitTable { entries: groups.collect() }));
        let nodes = self.nodes.iter().map(|(k, n)| (Lit::Num(*k as f64), Lit::Table(n.fields.clone())));
        set(&mut t, "nodes", Lit::Table(LitTable { entries: nodes.collect() }));
        set(&mut t, "assets", Lit::Table(self.assets.clone()));
        set(&mut t, "ddsCoords", Lit::Table(self.dds_coords.clone()));
        if let Some(sprites) = &self.sprite_coords {
            set(&mut t, "spriteCoords", Lit::Table(sprites.clone()));
        }
        set(&mut t, "jewelSlots", arr(self.jewel_slots.iter().cloned()));
        set(&mut t, "constants", self.constants());
        set(&mut t, "nodeOverlay", node_overlays());
        set(&mut t, "connectionArt", obj([("default", s("Character")), ("ascendancy", s("CharacterAscendancy"))]));
        Lit::Table(t)
    }

    fn constants(&self) -> Lit {
        let classes = ["StrDexIntClass", "StrClass", "DexClass", "IntClass", "StrDexClass", "StrIntClass", "DexIntClass"];
        let attributes = ["Strength", "Dexterity", "Intelligence"];
        let numbered = |names: &[&'static str]| obj(names.iter().enumerate().map(|(i, n)| (*n, Lit::Num(i as f64))));
        obj([
            ("classes", numbered(&classes)),
            ("characterAttributes", numbered(&attributes)),
            ("PSSCentreInnerRadius", Lit::Num(130.0)),
            ("skillsPerOrbit", arr(self.skills_per_orbit.iter().map(|&v| Lit::Num(v)))),
            ("orbitAnglesByOrbit", arr(self.orbit_angles.iter().map(|a| arr(a.iter().map(|&v| Lit::Num(v)))))),
            ("orbitRadii", arr(ORBIT_RADII.iter().map(|&v| Lit::Num(v)))),
        ])
    }
}

impl Class {
    fn to_lit(&self) -> Lit {
        let mut t = self.fields.clone();
        set(&mut t, "ascendancies", arr(self.ascendancies.iter().map(Ascendancy::to_lit)));
        Lit::Table(t)
    }
}

impl Ascendancy {
    fn to_lit(&self) -> Lit {
        let mut background = self.background.clone();
        set(&mut background, "x", self.x.clone());
        set(&mut background, "y", self.y.clone());
        let mut t = LitTable::default();
        set(&mut t, "id", s(&self.id));
        set(&mut t, "name", s(&self.name));
        set(&mut t, "internalId", s(&self.internal_id));
        set(&mut t, "replace", opt_s(self.replace.as_deref()));
        set(&mut t, "replaceBy", opt_s(self.replace_by.as_deref()));
        set(&mut t, "background", Lit::Table(background));
        Lit::Table(t)
    }
}

impl Group {
    fn to_lit(&self) -> Lit {
        obj([
            ("x", Lit::Num(self.x)),
            ("y", Lit::Num(self.y)),
            ("orbits", self.orbits.clone()),
            ("nodes", arr(self.nodes.iter().map(|&n| Lit::Num(n)))),
        ])
    }
}

fn node_overlays() -> Lit {
    let overlay = |alloc: &str, path: &str, unalloc: &str| obj([("alloc", s(alloc)), ("path", s(path)), ("unalloc", s(unalloc))]);
    obj([
        ("Normal", overlay("PSSkillFrameActive", "PSSkillFrameHighlighted", "PSSkillFrame")),
        ("Notable", overlay("NotableFrameAllocated", "NotableFrameCanAllocate", "NotableFrameUnallocated")),
        ("Keystone", overlay("KeystoneFrameAllocated", "KeystoneFrameCanAllocate", "KeystoneFrameUnallocated")),
        ("Socket", overlay("JewelFrameAllocated", "JewelFrameCanAllocate", "JewelFrameUnallocated")),
    ])
}

/// `t[key] = v`; assigning nil removes the key.
pub fn set(t: &mut LitTable, key: &str, v: Lit) {
    let pos = t.entries.iter().position(|(k, _)| matches!(k, Lit::Str(s) if s == key));
    match (pos, v) {
        (Some(i), Lit::Nil) => {
            t.entries.remove(i);
        }
        (Some(i), v) => t.entries[i].1 = v,
        (None, Lit::Nil) => {}
        (None, v) => t.entries.push((Lit::Str(key.to_string()), v)),
    }
}

pub fn s(v: impl Into<String>) -> Lit {
    Lit::Str(v.into())
}

pub fn opt_s(v: Option<&str>) -> Lit {
    v.map_or(Lit::Nil, s)
}

/// A sequence `{ v1, v2, ... }`.
pub fn arr(items: impl IntoIterator<Item = Lit>) -> Lit {
    let entries = items.into_iter().enumerate().map(|(i, v)| (Lit::Num((i + 1) as f64), v)).collect();
    Lit::Table(LitTable { entries })
}

/// A record `{ k1 = v1, ... }`; nil values are left out.
pub fn obj<'a>(fields: impl IntoIterator<Item = (&'a str, Lit)>) -> Lit {
    let mut t = LitTable::default();
    for (k, v) in fields {
        set(&mut t, k, v);
    }
    Lit::Table(t)
}
