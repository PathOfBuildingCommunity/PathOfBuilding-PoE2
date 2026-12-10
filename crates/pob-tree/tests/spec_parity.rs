//! `PassiveSpec` must reproduce Lua allocation, pathing, dependencies, tree links, legacy
//! class ids and conversion to the latest tree, on every tree version.
//!
//! Lua breaks ties between equally short paths by table iteration order, so path lengths are
//! compared, the Rust path is checked for validity, and the Lua path is then allocated on both
//! sides to keep them in lockstep.

mod common;

use std::collections::BTreeMap;

use common::{Fixture, LATEST_TREE_VERSION, Rng, TREE_VERSIONS, ids, list};
use pob_tree::spec::{UNREACHABLE_DIST, XmlElement};
use pob_tree::{NodeId, PassiveSpec};
use serde_json::Value as Json;

const STATE_DUMP: &str = r#"
local spec = build.spec
local alloc, dist, depends, modes, dn, connected = {}, {}, {}, {}, {}, {}
for id, n in pairs(spec.allocNodes) do
    alloc[#alloc + 1] = id
    local d = {}
    for i, x in ipairs(n.depends or {}) do d[i] = x.id end
    table.sort(d)
    depends[tostring(id)] = d
    modes[tostring(id)] = n.allocMode or 0
    dn[tostring(id)] = n.dn
    connected[tostring(id)] = n.connectedToStart or false
end
for id, n in pairs(spec.nodes) do dist[tostring(id)] = n.pathDist end
local used, asc, sec, sockets, ws1, ws2 = spec:CountAllocNodes()
return {
    alloc = alloc, dist = dist, depends = depends, modes = modes, dn = dn, connected = connected,
    counts = { used, asc, sec, sockets, ws1, ws2 }, class = spec.curClassId, ascend = spec.curAscendClassId,
}
"#;

fn compare_state(fx: &Fixture, spec: &PassiveSpec, context: &str) {
    let lua = fx.lua(STATE_DUMP);
    let want_alloc = ids(&lua["alloc"]);
    let got_alloc: Vec<NodeId> = spec.alloc_nodes.iter().copied().collect();
    assert_eq!(want_alloc, got_alloc, "{context}: allocated nodes");
    assert_eq!(lua["class"], spec.cur_class_id.unwrap(), "{context}: class");
    assert_eq!(lua["ascend"], spec.cur_ascend_class_id.unwrap(), "{context}: ascendancy");

    let dist = lua["dist"].as_object().unwrap();
    assert_eq!(dist.len(), spec.nodes.len(), "{context}: spec node count");
    let mut bad = Vec::new();
    for (id, want) in dist {
        let node = &spec.nodes[&id.parse::<NodeId>().unwrap()];
        if want.as_u64() != Some(u64::from(node.path_dist)) {
            bad.push(format!("{id}: {want} vs {}", node.path_dist));
        }
    }
    assert!(bad.is_empty(), "{context}: pathDist mismatches ({}): {:?}", bad.len(), &bad[..bad.len().min(20)]);

    for &id in &got_alloc {
        let key = id.to_string();
        let node = &spec.nodes[&id];
        let mut depends = node.depends.clone();
        depends.sort_unstable();
        assert_eq!(ids(&lua["depends"][&key]), depends, "{context}: depends of {id}");
        assert_eq!(lua["modes"][&key], node.alloc_mode, "{context}: allocMode of {id}");
        assert_eq!(lua["dn"][&key], node.dn(), "{context}: dn of {id}");
        assert_eq!(lua["connected"][&key], node.connected_to_start, "{context}: connectedToStart of {id}");
    }
    let c = spec.count_alloc_nodes();
    let want: Vec<u64> = list(&lua["counts"]).iter().map(|v| v.as_u64().unwrap()).collect();
    assert_eq!(
        want,
        [c.used, c.ascendancy, c.secondary_ascendancy, c.sockets, c.weapon_set1, c.weapon_set2].map(u64::from),
        "{context}: CountAllocNodes"
    );
}

fn select(fx: &Fixture, spec: &mut PassiveSpec, class_id: u32, ascend_id: usize) {
    fx.exec(&format!(
        "build.spec.allocMode = 0; build.spec:ResetNodes(); build.spec:SelectClass({class_id}); build.spec:SelectAscendClass({ascend_id})"
    ));
    spec.alloc_mode = 0;
    spec.reset_nodes();
    spec.select_class(class_id);
    spec.select_ascend_class(ascend_id);
}

/// Allocates `target` through Lua's effective path on both sides, after checking that Rust's own
/// path is valid and as long as Lua's. When a tie gave the two sides different shortest paths or
/// path roots, the roots' weapon sets may differ, and so may the paths that depend on them.
fn allocate(fx: &Fixture, spec: &mut PassiveSpec, target: NodeId) {
    let lua = fx.lua(&format!(
        "local n = build.spec.nodes[{target}]
         local p = build.spec:GetEffectiveAllocationPath(n)
         local out, base = {{}}, {{}}
         for i, x in ipairs(p or {{}}) do out[i] = x.id end
         for i, x in ipairs(n.path or {{}}) do base[i] = x.id end
         local root = n.pathRoot and n.pathRoot.id or false
         build.spec:AllocNode(n, p)
         return {{ path = out, base = base, root = root }}"
    ));
    let lua_path = ids_in_order(&lua["path"]);
    let lua_base = ids_in_order(&lua["base"]);
    let node = &spec.nodes[&target];
    let base = node.path.clone().unwrap_or_default();
    assert_eq!(base.len(), lua_base.len(), "shortest path length to {target}: {base:?} vs {lua_base:?}");
    let own = spec.get_effective_allocation_path(target, None).map(|p| p.nodes).unwrap_or_default();
    if base == lua_base && lua["root"].as_u64().map(|r| r as NodeId) == node.path_root {
        assert_eq!(own.len(), lua_path.len(), "path length to {target}: {own:?} vs {lua_path:?}");
    }
    assert_valid_path(spec, target, &own);
    spec.alloc_node(target, Some(&lua_path));
}

fn assert_valid_path(spec: &PassiveSpec, target: NodeId, path: &[NodeId]) {
    if path.is_empty() {
        return;
    }
    assert_eq!(path[0], target, "path must start at the target");
    for pair in path.windows(2) {
        assert!(spec.nodes[&pair[0]].linked.contains(&pair[1]), "{} and {} are not linked", pair[0], pair[1]);
    }
    let last = &spec.nodes[path.last().unwrap()];
    assert!(last.linked.iter().any(|l| spec.nodes[l].alloc), "path to {target} does not reach the allocated tree");
}

fn ids_in_order(v: &Json) -> Vec<NodeId> {
    list(v).iter().map(|x| x.as_u64().unwrap() as NodeId).collect()
}

fn reachable_targets(spec: &PassiveSpec) -> Vec<NodeId> {
    spec.nodes.values().filter(|n| !n.alloc && n.path_dist > 0 && n.path_dist < UNREACHABLE_DIST).map(|n| n.id()).collect()
}

fn deallocatable(spec: &PassiveSpec) -> Vec<NodeId> {
    spec.alloc_nodes.iter().copied().filter(|id| !spec.nodes[id].node_type().is_start()).collect()
}

#[test]
fn allocation_and_paths_match_lua() {
    for version in TREE_VERSIONS {
        allocation_and_paths(&Fixture::for_version(version));
    }
}

fn allocation_and_paths(fx: &Fixture) {
    let version = fx.tree.tree_version.as_str();
    let mut spec = fx.spec();
    compare_state(fx, &spec, &format!("{version} new spec"));

    let classes: Vec<(u32, usize)> = fx
        .tree
        .classes
        .values()
        .map(|c| (c.integer_id, c.ascendancies.len().saturating_sub(1)))
        .collect();
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let mut steps = 0;
    for (round, &(class_id, ascendancies)) in classes.iter().enumerate() {
        let ascend_id = if ascendancies == 0 { 0 } else { 1 + round % ascendancies };
        select(fx, &mut spec, class_id, ascend_id);
        compare_state(fx, &spec, &format!("{version} class {class_id}/{ascend_id}"));

        for step in 0..24 {
            let context = format!("{version} class {class_id}/{ascend_id} step {step}");
            if step % 6 == 5 {
                let candidates = deallocatable(&spec);
                if !candidates.is_empty() {
                    let id = candidates[rng.below(candidates.len())];
                    fx.exec(&format!("build.spec:DeallocNode(build.spec.nodes[{id}])"));
                    spec.dealloc_node(id);
                    compare_state(fx, &spec, &format!("{context} dealloc {id}"));
                    continue;
                }
            }
            let mode = match step {
                12..=15 => 1,
                16..=17 => 2,
                _ => 0,
            };
            fx.exec(&format!("build.spec.allocMode = {mode}"));
            spec.alloc_mode = mode;
            let targets = reachable_targets(&spec);
            let target = targets[rng.below(targets.len())];
            allocate(fx, &mut spec, target);
            compare_state(fx, &spec, &format!("{context} alloc {target} (mode {mode})"));
            steps += 1;
        }
        fx.exec("build.spec.allocMode = 0");
        spec.alloc_mode = 0;
        compare_links(fx, &spec, &format!("{version} class {class_id}/{ascend_id}"));
        compare_save(fx, &spec, &format!("{version} class {class_id}/{ascend_id}"));
    }
    eprintln!("{version}: {steps} allocations over {} classes", classes.len());
}

/// Tree link export must match exactly, and both sides must decode it to the same allocation.
fn compare_links(fx: &Fixture, spec: &PassiveSpec, context: &str) {
    let lua_url = fx.lua(r#"return build.spec:EncodeURL("https://www.pathofexile.com/passive-skill-tree/")"#);
    let url = spec.encode_url("https://www.pathofexile.com/passive-skill-tree/");
    assert_eq!(lua_url, url.as_str(), "{context}: EncodeURL");

    let decoded = fx.lua(&format!(
        r#"local s = new("PassiveSpec"):PassiveSpec(build, build.spec.treeVersion)
           local err = s:DecodeURL("{url}")
           s:BuildAllDependsAndPaths()
           local alloc = {{}}
           for id in pairs(s.allocNodes) do alloc[#alloc + 1] = id end
           return {{ alloc = alloc, err = err or false, class = s.curClassId, ascend = s.curAscendClassId, url = s:EncodeURL("") }}"#
    ));
    let mut fresh = fx.spec();
    fresh.decode_url(&url).unwrap();
    fresh.build_all_depends_and_paths();
    assert_eq!(decoded["err"], false, "{context}: Lua decode error");
    assert_eq!(ids(&decoded["alloc"]), fresh.alloc_nodes.iter().copied().collect::<Vec<_>>(), "{context}: decoded allocation");
    assert_eq!(decoded["class"], fresh.cur_class_id.unwrap(), "{context}: decoded class");
    assert_eq!(decoded["ascend"], fresh.cur_ascend_class_id.unwrap(), "{context}: decoded ascendancy");
    assert_eq!(decoded["url"], fresh.encode_url("").as_str(), "{context}: re-encoded link");
    let original: Vec<NodeId> = spec.alloc_nodes.iter().copied().filter(|id| spec.nodes[id].alloc_mode == 0).collect();
    let round_trip: Vec<NodeId> = fresh.alloc_nodes.iter().copied().filter(|id| original.contains(id)).collect();
    assert_eq!(original, round_trip, "{context}: link round trip keeps the normal allocation");
}

/// `PassiveSpec:Save` attributes and children, then a Rust load of the Rust save.
fn compare_save(fx: &Fixture, spec: &PassiveSpec, context: &str) {
    let lua = fx.lua(
        r#"local xml = { elem = "Spec" }
           build.spec:Save(xml)
           local children = {}
           for _, c in ipairs(xml) do
               children[#children + 1] = {
                   elem = c.elem, attrib = c.attrib or {}, count = #c,
                   text = type(c[1]) == "string" and c[1] or false,
                   first = type(c[1]) == "table" and c[1].attrib or false,
               }
           end
           xml.attrib.title = nil
           return { attrib = xml.attrib, children = children }"#,
    );
    let saved = spec.save();
    let want_attrib: BTreeMap<String, String> =
        lua["attrib"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_str().unwrap().to_string())).collect();
    assert_eq!(want_attrib, saved.attrib, "{context}: Save attributes");
    let children: Vec<_> = saved.elements().collect();
    let want_children = list(&lua["children"]);
    assert_eq!(
        want_children.iter().map(|c| c["elem"].as_str().unwrap().to_string()).collect::<Vec<_>>(),
        children.iter().map(|c| c.elem.clone()).collect::<Vec<_>>(),
        "{context}: Save children"
    );
    for (want, got) in want_children.iter().zip(&children) {
        assert_eq!(want["elem"], got.elem.as_str(), "{context}: Save child");
        let attrib: BTreeMap<String, String> =
            want["attrib"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_str().unwrap().to_string())).collect();
        assert_eq!(attrib, got.attrib, "{context}: <{}> attributes", got.elem);
        assert_eq!(want["text"].as_str(), got.text(), "{context}: <{}> text", got.elem);
        assert_eq!(want["count"], got.children.len(), "{context}: <{}> children", got.elem);
        if let Some(first) = want["first"].as_object() {
            let first: BTreeMap<String, String> = first.iter().map(|(k, v)| (k.clone(), v.as_str().unwrap().to_string())).collect();
            assert_eq!(Some(&first), got.elements().next().map(|e| &e.attrib), "{context}: first child of <{}>", got.elem);
        }
    }

    let mut loaded = fx.spec();
    loaded.load(&saved, "test").unwrap();
    assert_eq!(loaded.alloc_nodes, spec.alloc_nodes, "{context}: load(save()) allocation");
    assert_eq!(loaded.cur_class_id, spec.cur_class_id, "{context}: load(save()) class");
    assert_eq!(loaded.cur_ascend_class_id, spec.cur_ascend_class_id, "{context}: load(save()) ascendancy");
    let modes = |s: &PassiveSpec| -> Vec<(NodeId, u8)> { s.alloc_nodes.iter().map(|id| (*id, s.nodes[id].alloc_mode)).collect() };
    let dns = |s: &PassiveSpec| -> Vec<(NodeId, String)> { s.alloc_nodes.iter().map(|id| (*id, s.nodes[id].dn().to_string())).collect() };
    assert_eq!(dns(&loaded), dns(spec), "{context}: load(save()) attribute choices");
    assert_eq!(modes(&loaded), modes(spec), "{context}: load(save()) weapon sets");
}

#[test]
fn class_connection_matches_lua() {
    for version in TREE_VERSIONS {
        class_connection(&Fixture::for_version(version));
    }
}

fn class_connection(fx: &Fixture) {
    let version = fx.tree.tree_version.as_str();
    let mut spec = fx.spec();
    let classes: Vec<u32> = fx.tree.classes.keys().copied().collect();
    let mut rng = Rng(42);
    let start = classes[0];
    select(fx, &mut spec, start, 0);
    for _ in 0..40 {
        let targets = reachable_targets(&spec);
        allocate(fx, &mut spec, targets[rng.below(targets.len())]);
    }
    for &other in &classes {
        let want = fx.lua(&format!("return build.spec:IsClassConnected({other})"));
        assert_eq!(want, spec.is_class_connected(other), "{version}: IsClassConnected({other})");
    }
    for &other in &classes[1..] {
        let want = fx.lua(&format!(
            "local ok = build.spec:ConnectToClass({other})
             local n = 0
             for _ in pairs(build.spec.allocNodes) do n = n + 1 end
             return {{ ok = ok, count = n }}"
        ));
        let ok = spec.connect_to_class(other);
        assert_eq!(want["ok"], ok, "{version}: ConnectToClass({other})");
        assert_eq!(want["count"], spec.alloc_nodes.len(), "{version}: allocated count after ConnectToClass({other})");
        resync(fx, &mut spec);
        compare_state(fx, &spec, &format!("{version} after ConnectToClass({other})"));
    }
}

/// Tie-breaks may pick different paths; adopt the Lua allocation and attribute choices.
fn resync(fx: &Fixture, spec: &mut PassiveSpec) {
    let lua = fx.lua(
        r#"local alloc, attributes = {}, {}
           for id, n in pairs(build.spec.allocNodes) do
               alloc[#alloc + 1] = id
               if n.isAttribute then attributes[#attributes + 1] = { id, n.dn } end
           end
           return { alloc = alloc, attributes = attributes }"#,
    );
    let state = spec.create_undo_state();
    spec.restore_undo_state(&pob_tree::spec::SpecUndoState { hash_list: ids(&lua["alloc"]), ..state }, None);
    for pair in list(&lua["attributes"]) {
        let id = pair[0].as_u64().unwrap() as NodeId;
        let index = ["Strength", "Dexterity", "Intelligence"].iter().position(|a| pair[1] == *a).map_or(1, |i| i + 1);
        spec.switch_attribute_node(id, index);
    }
    spec.build_all_depends_and_paths();
}

#[test]
fn attribute_switches_and_undo_match_lua() {
    for version in TREE_VERSIONS {
        attribute_switches_and_undo(&Fixture::for_version(version));
    }
}

fn attribute_switches_and_undo(fx: &Fixture) {
    let version = fx.tree.tree_version.as_str();
    let mut spec = fx.spec();
    let class_id = *fx.tree.classes.keys().nth(3).unwrap();
    select(fx, &mut spec, class_id, 1);
    let mut rng = Rng(7);
    for _ in 0..40 {
        let targets = reachable_targets(&spec);
        allocate(fx, &mut spec, targets[rng.below(targets.len())]);
    }
    let attributes: Vec<NodeId> = spec.alloc_nodes.iter().copied().filter(|id| spec.nodes[id].base.is_attribute).collect();
    assert!(!attributes.is_empty(), "{version}: the random allocation should include attribute nodes");
    for (i, &id) in attributes.iter().enumerate() {
        let index = 1 + i % 3;
        fx.exec(&format!("build.spec:SwitchAttributeNode({id}, {index})"));
        spec.switch_attribute_node(id, index);
    }
    fx.exec("build.spec:BuildAllDependsAndPaths()");
    spec.build_all_depends_and_paths();
    compare_state(fx, &spec, &format!("{version} after attribute switches"));

    let lua = fx.lua(&format!(
        "local out = {{}}
         for _, id in ipairs({{ {} }}) do
             local n = build.spec.nodes[id]
             local mods = {{}}
             for i, m in ipairs(n.modList) do mods[i] = modLib.formatSourceMod(m) end
             table.sort(mods)
             out[tostring(id)] = {{ dn = n.dn, modKey = n.modKey, mods = mods }}
         end
         return out",
        attributes.iter().map(NodeId::to_string).collect::<Vec<_>>().join(",")
    ));
    for &id in &attributes {
        let want = &lua[id.to_string()];
        let node = &spec.nodes[&id];
        assert_eq!(want["dn"], node.dn(), "{version}: dn of {id}");
        assert_eq!(want["modKey"], node.content.mod_key.as_str(), "{version}: modKey of {id}");
        let mut mods: Vec<String> = node.content.mod_list.iter().map(pob_core::modifier::format_source_mod).collect();
        mods.sort();
        assert_eq!(common::strings(&want["mods"]), mods, "{version}: modList of {id}");
    }

    let state = spec.create_undo_state();
    let before: Vec<(NodeId, String)> = spec.alloc_nodes.iter().map(|id| (*id, spec.nodes[id].dn().to_string())).collect();
    select(fx, &mut spec, class_id, 0);
    spec.restore_undo_state(&state, None);
    let after: Vec<(NodeId, String)> = spec.alloc_nodes.iter().map(|id| (*id, spec.nodes[id].dn().to_string())).collect();
    assert_eq!(before, after, "{version}: undo state round trip");
}

/// `PassiveSpec:Load` of a spec saved before `classInternalId`, with each legacy class id of
/// the versions `legacyClassIdMap` covers.
#[test]
fn legacy_class_ids_match_lua() {
    for version in ["0_1", "0_2", "0_3"] {
        let fx = Fixture::for_version(version);
        for legacy_id in 0..fx.tree.classes.len() {
            let want = fx.lua(&format!(
                r#"local s = new("PassiveSpec"):PassiveSpec(build, "{version}")
                   s:Load({{ elem = "Spec", attrib = {{ treeVersion = "{version}", classId = "{legacy_id}", ascendClassId = "0", nodes = "" }} }}, "test")
                   return {{ class = s.curClassId, ascend = s.curAscendClassId }}"#
            ));
            let mut spec = fx.spec();
            let xml = XmlElement::new("Spec")
                .with_attr("treeVersion", version)
                .with_attr("classId", legacy_id.to_string())
                .with_attr("ascendClassId", "0")
                .with_attr("nodes", "");
            spec.load(&xml, "test").unwrap();
            assert_eq!(want["class"], spec.cur_class_id.unwrap(), "{version}: class of legacy id {legacy_id}");
            assert_eq!(want["ascend"], spec.cur_ascend_class_id.unwrap(), "{version}: ascendancy of legacy id {legacy_id}");
        }
    }
}

/// `TreeTabClass:ConvertToVersion` to the latest tree: a new spec restores the old spec's undo
/// state, matching classes by internal id.
#[test]
fn conversion_to_latest_matches_lua() {
    for version in TREE_VERSIONS.iter().filter(|v| **v != LATEST_TREE_VERSION) {
        let fx = Fixture::for_version(version);
        let latest = fx.tree(LATEST_TREE_VERSION);
        let mut rng = Rng(11);
        for (round, class) in fx.tree.classes.values().enumerate() {
            let mut spec = fx.spec();
            let ascend_id = if class.ascendancies.len() > 1 { 1 + round % (class.ascendancies.len() - 1) } else { 0 };
            select(&fx, &mut spec, class.integer_id, ascend_id);
            for _ in 0..30 {
                let targets = reachable_targets(&spec);
                allocate(&fx, &mut spec, targets[rng.below(targets.len())]);
            }
            fx.exec(
                r#"__oldSpec = build.spec
                   local newSpec = new("PassiveSpec"):PassiveSpec(build, latestTreeVersion)
                   newSpec:RestoreUndoState(__oldSpec:CreateUndoState(), latestTreeVersion)
                   build.spec = newSpec"#,
            );
            let mut converted = PassiveSpec::new(latest.clone(), fx.ctx.clone());
            converted.restore_undo_state(&spec.create_undo_state(), Some(LATEST_TREE_VERSION));
            compare_state(&fx, &converted, &format!("{version} {} converted", class.name));
            fx.exec("build.spec = __oldSpec");
        }
    }
}
