//! `Scripts/passivetree_ggg.lua`: builds `TreeData/<version>/tree.lua` from
//! GGG's published tree export (`TreeData/data.json` plus `TreeData/assets/`,
//! copied from grindinggear/poe2-skilltree-export) instead of the game files.

use std::collections::{BTreeMap, HashMap};

use anyhow::{Context, Result};
use pob_lua_pattern as pat;

use super::passivetree::lines;
use super::passivetree::tree::{self, Ascendancy, AscendancyGroups, Class, Group, Node, Tree, arr, obj, s, set};
use crate::context::Ctx;
use crate::dkjson;
use crate::lua_lit::{Lit, LitTable};
use crate::lua_util::{escape_ggg_string, num, round, sanitise_text, tonumber};

const VERSION: &str = "0_5";
const ATTRIBUTE_NODES: [f64; 3] = [26297.0, 14927.0, 57022.0];
const ASSET_FILES: [&str; 5] = ["frame.json", "background.json", "skills.json", "mastery-effect-active.json", "group-background.json"];
/// Replaced ascendancy -> the one replacing it.
const ASCENDANCY_REPLACEMENTS: [(&str, &str); 1] = [("Lich", "Abyssal Lich")];

pub fn run(ctx: &Ctx) -> Result<()> {
    let rel_dir = format!("TreeData/{VERSION}/");
    let data_path = ctx.ws.resolve("TreeData/data.json");
    let text = match ctx.ws.read_text("TreeData/data.json") {
        Ok(text) => text,
        Err(err) => {
            eprintln!("Error opening file {}", data_path.display());
            eprintln!("{}: {}", data_path.display(), err.root_cause());
            return Ok(());
        }
    };
    let data = dkjson::decode(&text).with_context(|| format!("decoding {}", data_path.display()))?;

    let mut g = Gen {
        data: &data,
        nodes: by_key(field(&data, "nodes")),
        overrides: by_key(field(&data, "skillOverrides")),
        edges: items(field(&data, "edges")),
        tree: Tree::default(),
        asc_names: HashMap::new(),
        asc_groups: HashMap::new(),
        orbit_max: BTreeMap::new(),
    };
    g.tree.id = field(&data, "tree").as_str().unwrap_or_default().to_string();
    g.tree.jewel_slots = items(field(&data, "jewelSlots")).into_iter().cloned().collect();
    let mut asset_files: Vec<String> = ASSET_FILES.iter().map(|f| f.to_string()).collect();
    g.build_classes(&mut asset_files);
    eprintln!("Building groups");
    g.build_groups();
    eprintln!("Building nodes");
    let Some(class_start_ids) = g.build_nodes() else {
        return Ok(());
    };
    g.apply_overrides();

    let Gen { mut tree, asc_groups, orbit_max, .. } = g;
    tree::set_orbit_constants(&mut tree, &orbit_max);
    tree::position_ascendancies(ctx, &mut tree, &class_start_ids, &asc_groups);
    let replacements: Vec<(String, String)> = ASCENDANCY_REPLACEMENTS.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    tree::fix_replacements(&mut tree, &replacements, true);

    let Some(sprites) = sprite_coords(ctx, &asset_files, &rel_dir)? else {
        return Ok(());
    };
    tree.sprite_coords = Some(sprites);
    lines::add_orbit_assets(&mut tree.assets);
    tree::write(ctx, &tree, &format!("{rel_dir}tree.lua"), false)
}

struct Gen<'a> {
    data: &'a Lit,
    /// `data.nodes` / `data.skillOverrides` by their (string) keys.
    nodes: HashMap<&'a str, &'a Lit>,
    overrides: HashMap<&'a str, &'a Lit>,
    edges: Vec<&'a Lit>,
    tree: Tree,
    /// `ascendancySearchNameById`.
    asc_names: HashMap<String, String>,
    asc_groups: HashMap<String, AscendancyGroups>,
    orbit_max: BTreeMap<i64, f64>,
}

impl Gen<'_> {
    fn build_classes(&mut self, asset_files: &mut Vec<String>) {
        for (i, class) in items(field(self.data, "classes")).into_iter().enumerate() {
            let name = field(class, "name").as_str().unwrap_or_default().to_string();
            let ascendancies = items(field(class, "ascendancies"));
            if ascendancies.is_empty() {
                eprintln!("Skipping class {name} because it has no ascendancy classes");
                continue;
            }
            let size = obj([("height", Lit::Num(2000.0)), ("width", Lit::Num(2000.0))]);
            let background = obj([
                ("active", size.clone()),
                ("bg", size),
                ("height", Lit::Num(1500.0)),
                ("image", s(format!("class{name}:Class0"))),
                ("section", s("AscendancyBackground")),
                ("width", Lit::Num(1500.0)),
                ("x", Lit::Num(0.0)),
                ("y", Lit::Num(0.0)),
            ]);
            let Lit::Table(fields) = obj([
                ("base_dex", field(class, "base_dex").clone()),
                ("base_int", field(class, "base_int").clone()),
                ("base_str", field(class, "base_str").clone()),
                ("name", s(&name)),
                ("integerId", Lit::Num(i as f64)),
                ("background", background),
            ]) else {
                unreachable!()
            };
            let mut out = Vec::new();
            for (index, asc) in ascendancies.into_iter().enumerate() {
                let id = lua_string(field(asc, "id"));
                let Some(asc_name) = field(asc, "name").as_str() else {
                    eprintln!("Skipping ascendancy with id {id} because it has no name");
                    continue;
                };
                let Lit::Table(background) = obj([
                    ("height", Lit::Num(1500.0)),
                    ("image", s(format!("class{name}:Class{}", index + 1))),
                    ("section", s("AscendancyBackground")),
                    ("width", Lit::Num(1500.0)),
                ]) else {
                    unreachable!()
                };
                self.asc_names.insert(id.clone(), asc_name.to_string());
                out.push(Ascendancy {
                    id: asc_name.to_string(),
                    name: asc_name.to_string(),
                    internal_id: id,
                    replace: None,
                    replace_by: None,
                    background,
                    x: field(asc, "offsetX").clone(),
                    y: field(asc, "offsetY").clone(),
                });
            }
            self.tree.classes.push(Class { name: name.clone(), fields, ascendancies: out });
            asset_files.push(format!("background-{}.json", name.to_ascii_lowercase()));
        }
    }

    /// `data.nodes[key]`: object keys are strings, so a number finds nothing.
    fn node(&self, key: &Lit) -> Option<&'_ Lit> {
        key.as_str().and_then(|k| self.nodes.get(k).copied())
    }

    fn build_groups(&mut self) {
        for (group_id, group) in sorted(table(field(self.data, "groups"))) {
            let mut ids = Vec::new();
            for node in items(field(group, "nodes")) {
                let exists = self.node(node).is_some_and(|n| *field(n, "id") != Lit::Nil);
                if !exists {
                    eprintln!("Skipping node {} not id found", lua_string(node));
                    continue;
                }
                ids.push(to_number(node));
            }
            let x = round(field(group, "x").as_num().unwrap_or_default(), Some(2));
            let y = round(field(group, "y").as_num().unwrap_or_default(), Some(2));
            self.tree.groups.insert(to_number(group_id) as i64, Group { x, y, orbits: field(group, "orbits").clone(), nodes: ids });
        }
    }

    /// Returns the class start node ids (once per class starting there), or
    /// `None` when the script gives up on inconsistent data.
    fn build_nodes(&mut self) -> Option<Vec<i64>> {
        let data = self.data;
        let nodes = table(field(data, "nodes"));
        let mut class_start_ids = Vec::new();
        for (id, node) in sorted(nodes) {
            if *field(node, "id") == Lit::Nil {
                eprintln!("Node with id {} has no id, skipping", lua_string(id));
                continue;
            }
            let node_id = if id.as_str() == Some("root") { 0.0 } else { to_number(id) };
            let mut f = self.node_fields(node, node_id);
            if let Some(start) = items_opt(field(node, "classStartIndex")).filter(|c| !c.is_empty()) {
                let classes = items(field(data, "classes"));
                let mut names = Vec::new();
                for idx in start {
                    let class = classes[idx.as_num().expect("class index") as usize];
                    names.push(field(class, "name").as_str().unwrap_or_default().to_string());
                    class_start_ids.push(node_id as i64);
                }
                set(&mut f, "classesStart", arr(names.iter().map(s)));
                self.finish_node(f, node, node_id, Some(names))?;
                continue;
            }
            self.finish_node(f, node, node_id, None)?;
        }
        Some(class_start_ids)
    }

    fn node_fields(&mut self, node: &Lit, node_id: f64) -> LitTable {
        let get = |k: &str| field(node, k).clone();
        let asc_id = field(node, "ascendancyId");
        let asc_name = truthy(asc_id).then(|| self.asc_names.get(&lua_string(asc_id)).cloned()).flatten();
        let mut f = LitTable::default();
        for (key, v) in [
            ("group", get("group")),
            ("orbit", get("orbit")),
            ("skill", Lit::Num(node_id)),
            ("orbitIndex", get("orbitIndex")),
            ("icon", get("icon")),
            ("name", s(escape_ggg_string(field(node, "name").as_str().unwrap_or_default()))),
            ("isNotable", get("isNotable")),
            ("isKeystone", get("isKeystone")),
            ("isOnlyImage", get("isMastery")),
            ("activeEffectImage", get("activeEffectImage")),
            ("isAscendancyStart", get("isAscendancyStart")),
            ("isMultipleChoice", get("isMultipleChoice")),
            ("isMultipleChoiceOption", get("isMultipleChoiceOption")),
            ("isFreeAllocate", get("isFree")),
            ("ascendancyName", tree::opt_s(asc_name.as_deref())),
        ] {
            set(&mut f, key, v);
        }
        let notable = truthy(field(node, "isNotable"));
        let jewel = truthy(field(node, "isJewelSocket"));
        let blighted = truthy(field(node, "isBlighted"));
        let group = field(node, "group").as_num().unwrap_or_default() as i64;
        if truthy(asc_id) {
            let overlay = if jewel {
                set(&mut f, "containJewelSocket", Lit::Bool(true));
                overlay("JewelSocketAltActive", "JewelSocketAltCanAllocate", "JewelSocketAltNormal")
            } else {
                let kind = if notable { "Notable" } else { "Normal" };
                overlay(
                    &format!("AscendancyFrame{kind}Allocated"),
                    &format!("AscendancyFrame{kind}CanAllocate"),
                    &format!("AscendancyFrame{kind}Unallocated"),
                )
            };
            set(&mut f, "nodeOverlay", overlay);
            let groups = self.asc_groups.entry(asc_name.unwrap_or_default()).or_default();
            if truthy(field(node, "isAscendancyStart")) {
                groups.start_id = Some(node_id as i64);
            }
            groups.add_group(group);
        } else {
            set(&mut f, "isJewelSocket", get("isJewelSocket"));
            if jewel && blighted {
                set(&mut f, "aliasPassiveSocket", if truthy(field(node, "id")) { get("id") } else { Lit::Nil });
                set(&mut f, "noRadius", Lit::Bool(true));
            }
            if blighted {
                let o = overlay("BlightedNotableFrameAllocated", "BlightedNotableFrameCanAllocate", "BlightedNotableFrameUnallocated");
                set(&mut f, "nodeOverlay", o);
            }
            let g = &self.tree.groups[&group];
            self.tree.min_x = self.tree.min_x.min(g.x);
            self.tree.min_y = self.tree.min_y.min(g.y);
            self.tree.max_x = self.tree.max_x.max(g.x);
            self.tree.max_y = self.tree.max_y.max(g.y);
        }
        if let Some(flavour) = items_opt(field(node, "flavourText")).filter(|t| !t.is_empty()) {
            let text: Vec<String> = flavour.into_iter().map(lua_string).collect();
            set(&mut f, "flavourText", s(text.join("\\n")));
        }
        if let Some(stats) = items_opt(field(node, "stats")).filter(|t| !t.is_empty()) {
            set(&mut f, "stats", described(stats));
        }
        f
    }

    /// Attribute options, connections and unlock constraints; `None` aborts the script.
    fn finish_node(&mut self, mut f: LitTable, node: &Lit, node_id: f64, classes_start: Option<Vec<String>>) -> Option<()> {
        if *field(node, "isGenericAttribute") == Lit::Bool(true) {
            set(&mut f, "isAttribute", Lit::Bool(true));
            let mut options = Vec::new();
            for id in ATTRIBUTE_NODES {
                let Some(&o) = self.overrides.get(num(id).as_str()) else {
                    eprintln!("Override node {} not found", num(id));
                    return None;
                };
                options.push(obj([
                    ("id", Lit::Num(id)),
                    ("name", field(o, "name").clone()),
                    ("icon", field(o, "icon").clone()),
                    ("stats", described(items(field(o, "stats")))),
                ]));
            }
            set(&mut f, "options", arr(options));
        }
        let connections = self.connections(node, node_id)?;
        set(&mut f, "connections", arr(connections));
        let constraint = field(node, "unlockConstraint");
        if *constraint != Lit::Nil {
            set(&mut f, "connectionArt", s("CharacterPlanned"));
            let asc = self.asc_names.get(&lua_string(field(constraint, "ascendancy"))).cloned();
            let unlock = obj([("ascendancy", tree::opt_s(asc.as_deref())), ("nodes", field(constraint, "nodes").clone())]);
            set(&mut f, "unlockConstraint", unlock);
            if !truthy(field(node, "isMastery")) {
                set(&mut f, "nodeOverlay", overlay("OracleFrameAllocated", "OracleFrameCanAllocate", "OracleFrameUnallocated"));
            }
        }
        let orbit = field(node, "orbit").as_num().expect("node orbit");
        let orbit_index = field(node, "orbitIndex").as_num().expect("node orbitIndex");
        let key = (orbit + 1.0) as i64;
        let seen = self.orbit_max.get(&key).copied().unwrap_or(1.0);
        self.orbit_max.insert(key, seen.max(orbit_index));
        let group = field(node, "group").as_num().unwrap_or_default() as i64;
        self.tree.nodes.insert(node_id as i64, Node { group, orbit, orbit_index, classes_start, fields: f });
        Some(())
    }

    /// Outgoing connections; an arc's orbit is signed by which way it curves.
    fn connections(&self, node: &Lit, node_id: f64) -> Option<Vec<Lit>> {
        let outs = items(field(node, "out"));
        let edge_ids = items(field(node, "edges"));
        let ins = items(field(node, "in")).len() as i64;
        let in_count = edge_ids.len() as i64 - (ins + outs.len() as i64) + ins;
        let mut out = Vec::new();
        for (index, out_id) in outs.into_iter().enumerate() {
            let slot = usize::try_from(in_count + index as i64).ok();
            let edge_index = slot.and_then(|i| edge_ids.get(i)).and_then(|e| e.as_num()).map(|e| e as usize + 1);
            let Some(&edge) = edge_index.and_then(|i| self.edges.get(i - 1)) else {
                eprintln!("Edge index {} for {} from {} not found", index + 1, lua_string(out_id), num(node_id));
                continue;
            };
            let from = field(edge, "from");
            let from_id = if from.as_str() == Some("root") { 0.0 } else { to_number(from) };
            if from_id != node_id || field(edge, "to").as_num() != Some(to_number(out_id)) {
                eprintln!("Incorrect edge for {} {}", num(node_id), lua_string(out_id));
                return None;
            }
            let target = self.node(out_id);
            if target.is_some_and(|t| *field(t, "id") == Lit::Nil) {
                eprintln!("Ignoring Out NodeId {}", lua_string(out_id));
                continue;
            }
            let mut orbit = 0.0;
            if let Some(o) = field(edge, "orbit").as_num() {
                orbit = if o == 0.0 && !truthy(field(edge, "orbitX")) && !truthy(field(edge, "orbitY")) {
                    f64::from(0x7FFF_FFFF)
                } else {
                    (o + 1.0) * arc_direction(node, target.expect("connected node"), edge)
                };
            }
            out.push(obj([("id", Lit::Num(to_number(out_id))), ("orbit", Lit::Num(orbit))]));
        }
        Some(out)
    }

    /// Class and ascendancy `overridePairs`: nodes that become another passive.
    fn apply_overrides(&mut self) {
        let data = self.data;
        for class in items(field(data, "classes")) {
            let class_name = field(class, "name").as_str().unwrap_or_default().to_string();
            self.override_pairs(field(class, "overridePairs"), &class_name, None);
            for asc in items(field(class, "ascendancies")) {
                let asc_name = field(asc, "name").as_str().map(str::to_string);
                self.override_pairs(field(asc, "overridePairs"), asc_name.as_deref().unwrap_or_default(), asc_name.as_deref());
            }
        }
    }

    fn override_pairs(&mut self, pairs: &Lit, option_key: &str, ascendancy: Option<&str>) {
        let Lit::Table(pairs) = pairs else {
            return;
        };
        for (node_id, replace_id) in sorted(pairs) {
            let Some(source) = self.tree.nodes.get_mut(&(to_number(node_id) as i64)) else {
                eprintln!("Not Node for override found for {}", lua_string(node_id));
                continue;
            };
            let Some(&(mut replace)) = self.overrides.get(lua_string(replace_id).as_str()) else {
                eprintln!("Not skillOverrides for override found for {}", lua_string(replace_id));
                continue;
            };
            if let Some(first) = table(replace).index(1) {
                replace = first;
            }
            set(&mut source.fields, "isSwitchable", Lit::Bool(true));
            let mut info = LitTable::default();
            set(&mut info, "icon", field(replace, "icon").clone());
            set(&mut info, "id", replace_id.clone());
            set(&mut info, "name", s(escape_ggg_string(field(replace, "name").as_str().unwrap_or_default())));
            if let Some(asc) = ascendancy {
                set(&mut info, "ascendancyName", s(asc));
            }
            set(&mut info, "stats", described(items(field(replace, "stats"))));
            let mut options = match source.fields.get("options") {
                Some(Lit::Table(t)) => t.clone(),
                _ => LitTable::default(),
            };
            options.entries.retain(|(k, _)| k.as_str() != Some(option_key));
            options.entries.push((s(option_key), Lit::Table(info)));
            set(&mut source.fields, "options", Lit::Table(options));
        }
    }
}

/// `spriteCoords` from each asset sheet's frame list, copying its image next
/// to the tree; `None` when a file is missing (the script stops there).
fn sprite_coords(ctx: &Ctx, files: &[String], rel_dir: &str) -> Result<Option<LitTable>> {
    let mut sprites = LitTable::default();
    for file in files {
        let rel = format!("TreeData/assets/{file}");
        let Ok(text) = ctx.ws.read_text(&rel) else {
            eprintln!("Error opening file {}", ctx.ws.resolve(&rel).display());
            return Ok(None);
        };
        let sheet = dkjson::decode(&text)?;
        let image = field(field(&sheet, "meta"), "image").as_str().unwrap_or_default().to_string();
        let image_src = ctx.ws.resolve(&format!("TreeData/assets/{image}"));
        let image_dst = ctx.ws.out.join(format!("{rel_dir}{image}"));
        std::fs::create_dir_all(image_dst.parent().unwrap())?;
        if let Err(e) = std::fs::copy(&image_src, &image_dst) {
            eprintln!("Error copying asset {image}: {e}");
            return Ok(None);
        }
        let mut frames = LitTable::default();
        for (name, frame) in sorted(table(field(&sheet, "frames"))) {
            let name = lua_string(name);
            let Some(parts) = pat::matches(&name, "([^:]+):([^:]+)") else {
                panic!("attempt to index local 'a' (a nil value) for frame {name:?}");
            };
            let (a, b) = (parts.str(0), parts.str(1));
            let internal = match (a.as_ref(), b.as_ref()) {
                ("startNode", "MainCircle") => "BGTree".to_string(),
                ("startNode", "MainCircleActive") => "BGTreeActive".to_string(),
                ("frame", "AscendancyStartNode") => "AscendancyMiddle".to_string(),
                (a, b) if a.starts_with("class") => format!("{a}:{b}"),
                (_, b) => b.to_string(),
            };
            let rect = field(frame, "frame");
            let coords = obj(["x", "y", "w", "h"].map(|k| (k, field(rect, k).clone())));
            set(&mut frames, &internal, coords);
        }
        set(&mut sprites, &image, Lit::Table(frames));
    }
    Ok(Some(sprites))
}

/// `arcDirection`: -1 when the arc from `from` to `to` turns counter-clockwise around its centre.
fn arc_direction(from: &Lit, to: &Lit, edge: &Lit) -> f64 {
    let n = |t: &Lit, k: &str| field(t, k).as_num().unwrap_or_default();
    let (cx, cy) = (n(edge, "orbitX"), n(edge, "orbitY"));
    let (v1x, v1y) = (n(from, "x") - cx, n(from, "y") - cy);
    let (v2x, v2y) = (n(to, "x") - cx, n(to, "y") - cy);
    if v1x * v2y - v1y * v2x > 0.0 { -1.0 } else { 1.0 }
}

fn overlay(alloc: &str, path: &str, unalloc: &str) -> Lit {
    obj([("alloc", s(alloc)), ("path", s(path)), ("unalloc", s(unalloc))])
}

/// Stat lines as the tree shows them.
fn described(stats: Vec<&Lit>) -> Lit {
    arr(stats.into_iter().map(|l| s(sanitise_text(&escape_ggg_string(&lua_string(l))))))
}

fn field<'a>(t: &'a Lit, key: &str) -> &'a Lit {
    t.as_table().and_then(|t| t.get(key)).unwrap_or(&Lit::Nil)
}

fn table(v: &Lit) -> &LitTable {
    v.as_table().unwrap_or_else(|| panic!("attempt to index a {v:?} value"))
}

/// `ipairs(t)`.
fn items(v: &Lit) -> Vec<&Lit> {
    items_opt(v).unwrap_or_default()
}

fn items_opt(v: &Lit) -> Option<Vec<&Lit>> {
    let t = v.as_table()?;
    let leading = t.entries.iter().enumerate().take_while(|(i, (k, _))| *k == Lit::Num((i + 1) as f64));
    Some(leading.map(|(_, (_, v))| v).collect())
}

/// The string-keyed entries of a JSON object.
fn by_key(v: &Lit) -> HashMap<&str, &Lit> {
    table(v).entries.iter().filter_map(|(k, v)| Some((k.as_str()?, v))).collect()
}

/// `pairsSortByKey(t)`: numbers ascending, strings bytewise.
fn sorted(t: &LitTable) -> Vec<(&Lit, &Lit)> {
    let mut entries: Vec<(&Lit, &Lit)> = t.entries.iter().map(|(k, v)| (k, v)).collect();
    entries.sort_by(|(a, _), (b, _)| match (a, b) {
        (Lit::Num(x), Lit::Num(y)) => x.total_cmp(y),
        (Lit::Str(x), Lit::Str(y)) => x.as_bytes().cmp(y.as_bytes()),
        _ => panic!("attempt to compare number with string"),
    });
    entries
}

fn truthy(v: &Lit) -> bool {
    !matches!(v, Lit::Nil | Lit::Bool(false))
}

fn to_number(v: &Lit) -> f64 {
    match v {
        Lit::Num(n) => *n,
        Lit::Str(s) => tonumber(s).unwrap_or(f64::NAN),
        _ => f64::NAN,
    }
}

/// `tostring(v)` for strings and numbers.
fn lua_string(v: &Lit) -> String {
    match v {
        Lit::Str(s) => s.clone(),
        Lit::Num(n) => num(*n),
        Lit::Bool(b) => b.to_string(),
        Lit::Nil => "nil".into(),
        Lit::Table(_) => "table".into(),
    }
}
