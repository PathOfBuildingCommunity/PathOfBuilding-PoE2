//! `PassiveTree` must reproduce the Lua tree of every tree version: nodes, maps, classes,
//! radii and parsed stats.

mod common;

use std::collections::{BTreeMap, BTreeSet};

use common::{Fixture, TREE_VERSIONS, ids, list, strings};
use pob_core::modifier::{format_mod, format_source_mod};
use pob_tree::{KeystoneRef, NodeType, PassiveTree, TreeNode};
use serde_json::Value as Json;

const NODE_DUMP: &str = r#"
local function sortedKeys(set)
    local l = {}
    for k in pairs(set) do l[#l + 1] = k end
    table.sort(l)
    return l
end
local function fmtMods(list)
    local l = {}
    for i, m in ipairs(list or {}) do l[i] = modLib.formatSourceMod(m) end
    table.sort(l)
    return l
end
local out = {}
for id, n in pairs(build.spec.tree.nodes) do
    local linked = {}
    for i, l in ipairs(n.linkedId) do linked[i] = l end
    local radius
    if n.nodesInRadius then
        radius = {}
        for r, set in ipairs(n.nodesInRadius) do radius[r] = sortedKeys(set) end
    end
    local options
    if n.options then
        options = {}
        for k, o in pairs(n.options) do
            options[#options + 1] = { key = tostring(k), id = o.id, dn = o.dn, sd = o.sd, modKey = o.modKey, mods = fmtMods(o.modList) }
        end
    end
    local lines = {}
    for i, m in ipairs(n.mods) do
        local l = {}
        for j, mod in ipairs(m.list or {}) do l[j] = modLib.formatMod(mod) end
        lines[i] = { list = m.list and l or false, extra = m.extra or false, combined = m.combined or false }
    end
    out[tostring(id)] = {
        id = n.id, name = n.name, dn = n.dn, type = n.type, group = n.g, orbit = n.o, orbitIndex = n.oidx,
        x = n.x, y = n.y, angle = n.angle, linked = linked, sd = n.sd, asc = n.ascendancyName,
        flags = {
            isKeystone = n.isKeystone or false, isNotable = n.isNotable or false, isJewelSocket = n.isJewelSocket or false,
            isMastery = n.isMastery or false, isAttribute = n.isAttribute or false, isSwitchable = n.isSwitchable or false,
            isMultipleChoice = n.isMultipleChoice or false, isMultipleChoiceOption = n.isMultipleChoiceOption or false,
            isAscendancyStart = n.isAscendancyStart or false, isOnlyImage = n.isOnlyImage or false,
            isFreeAllocate = n.isFreeAllocate or false, containJewelSocket = n.containJewelSocket or false,
            charmSocket = n.charmSocket or false,
        },
        modKey = n.modKey, unknown = n.unknown or false, extra = n.extra or false,
        mods = fmtMods(n.modList), lines = lines,
        keystoneMod = n.keystoneMod and modLib.formatSourceMod(n.keystoneMod) or false,
        radius = radius, options = options,
    }
end
return out
"#;

#[test]
fn tree_versions_match_lua() {
    let fx = Fixture::new();
    assert_eq!(fx.lua("return treeVersionList"), serde_json::json!(TREE_VERSIONS), "treeVersionList");
}

#[test]
fn tree_matches_lua() {
    let mut failures = Vec::new();
    for version in TREE_VERSIONS {
        let fx = Fixture::for_version(version);
        let lua = fx.lua(NODE_DUMP);
        let lua = lua.as_object().unwrap();
        assert_eq!(lua.len(), fx.tree.nodes.len(), "{version}: node count");
        let mut version_failures = Vec::new();
        for (key, want) in lua {
            let id: u32 = key.parse().unwrap();
            let Some(node) = fx.tree.nodes.get(&id) else {
                version_failures.push(format!("{id}: missing in Rust"));
                continue;
            };
            compare_node(node, want, &mut version_failures);
        }
        failures.extend(version_failures.into_iter().map(|f| format!("{version} {f}")));
        eprintln!("{version}: compared {} nodes", lua.len());
    }
    report(&failures, "nodes");
}

fn compare_node(node: &TreeNode, want: &Json, failures: &mut Vec<String>) {
    let id = node.id;
    let mut check = |what: &str, ok: bool, detail: String| {
        if !ok {
            failures.push(format!("{id} {what}: {detail}"));
        }
    };
    check("id", want["id"] == id, format!("{}", want["id"]));
    check("name", want["name"] == node.name.as_str(), format!("{} vs {}", want["name"], node.name));
    check("dn", want["dn"] == node.content.dn.as_str(), format!("{} vs {}", want["dn"], node.content.dn));
    check("type", want["type"] == node.node_type.as_str(), format!("{} vs {:?}", want["type"], node.node_type));
    check("group", want["group"].as_u64().map(|g| g as usize) == node.group, format!("{} vs {:?}", want["group"], node.group));
    check("orbit", want["orbit"] == node.orbit, format!("{} vs {}", want["orbit"], node.orbit));
    check("orbitIndex", want["orbitIndex"] == node.orbit_index, format!("{} vs {}", want["orbitIndex"], node.orbit_index));
    for (field, got) in [("x", node.x), ("y", node.y), ("angle", node.angle)] {
        let ok = match (want[field].as_f64(), got) {
            (Some(a), Some(b)) => (a - b).abs() < 1e-6,
            (None, None) => true,
            _ => false,
        };
        check(field, ok, format!("{} vs {got:?}", want[field]));
    }
    let mut linked = node.linked_ids.clone();
    linked.sort_unstable();
    check("linked", ids(&want["linked"]) == linked, format!("{:?} vs {linked:?}", ids(&want["linked"])));
    check("sd", strings(&want["sd"]) == *node.content.sd, format!("{:?} vs {:?}", want["sd"], node.content.sd));
    check(
        "ascendancyName",
        want["asc"].as_str() == node.ascendancy_name.as_deref(),
        format!("{} vs {:?}", want["asc"], node.ascendancy_name),
    );
    let flags = &want["flags"];
    for (name, got) in [
        ("isKeystone", node.is_keystone),
        ("isNotable", node.is_notable),
        ("isJewelSocket", node.is_jewel_socket),
        ("isMastery", node.is_mastery),
        ("isAttribute", node.is_attribute),
        ("isSwitchable", node.is_switchable),
        ("isMultipleChoice", node.is_multiple_choice),
        ("isMultipleChoiceOption", node.is_multiple_choice_option),
        ("isAscendancyStart", node.is_ascendancy_start),
        ("isOnlyImage", node.is_only_image),
        ("isFreeAllocate", node.is_free_allocate),
        ("containJewelSocket", node.contain_jewel_socket),
        ("charmSocket", node.charm_socket),
    ] {
        check(name, flags[name] == got, format!("{} vs {got}", flags[name]));
    }
    check("modKey", want["modKey"] == node.content.mod_key.as_str(), format!("{} vs {}", want["modKey"], node.content.mod_key));
    check("unknown", want["unknown"] == node.content.unknown, format!("{}", want["unknown"]));
    check("extra", want["extra"] == node.content.extra, format!("{}", want["extra"]));
    let mods = sorted_mods(&node.content.mod_list);
    check("modList", strings(&want["mods"]) == mods, format!("{:?} vs {mods:?}", want["mods"]));
    let lines: Vec<Json> = node
        .content
        .mods
        .iter()
        .map(|l| {
            let l = l.as_ref().unwrap();
            serde_json::json!({
                "list": l.list.as_ref().map_or(Json::Bool(false), |m| Json::Array(m.iter().map(|m| Json::String(format_mod(m))).collect())),
                "extra": l.extra.as_ref().map_or(Json::Bool(false), |e| Json::String(e.clone())),
                "combined": l.combined,
            })
        })
        .collect();
    let want_lines: Vec<Json> = list(&want["lines"])
        .into_iter()
        .map(|mut l| {
            if l["list"].is_object() {
                l["list"] = Json::Array(Vec::new());
            }
            l
        })
        .collect();
    check("mods", want_lines == lines, format!("{want_lines:?} vs {lines:?}"));
    let keystone_mod = node.content.keystone_mod.as_ref().map(format_source_mod);
    check("keystoneMod", want["keystoneMod"].as_str() == keystone_mod.as_deref(), format!("{} vs {keystone_mod:?}", want["keystoneMod"]));

    let want_radius: Option<Vec<Vec<u32>>> = want.get("radius").map(|r| list(r).iter().map(ids).collect());
    let got_radius: Option<Vec<Vec<u32>>> = node.nodes_in_radius.as_ref().map(|r| r.iter().map(|s| s.iter().copied().collect()).collect());
    check("nodesInRadius", want_radius == got_radius, format!("{:?} radius sets differ", want_radius.as_ref().map(|r| r.iter().map(Vec::len).collect::<Vec<_>>())));

    let want_options: BTreeMap<String, Json> =
        want.get("options").map(|o| list(o).into_iter().map(|o| (o["key"].as_str().unwrap().to_string(), o)).collect()).unwrap_or_default();
    let got_options: BTreeMap<String, &pob_tree::NodeOption> = match &node.options {
        pob_tree::NodeOptions::None => BTreeMap::new(),
        pob_tree::NodeOptions::Switch(m) => m.iter().map(|(k, v)| (k.clone(), v)).collect(),
        pob_tree::NodeOptions::Attribute(l) => l.iter().enumerate().map(|(i, v)| ((i + 1).to_string(), v)).collect(),
    };
    check("options", want_options.keys().eq(got_options.keys()), format!("{:?} vs {:?}", want_options.keys(), got_options.keys()));
    for (key, want) in &want_options {
        let Some(got) = got_options.get(key) else { continue };
        check("option.id", want["id"] == got.id, format!("{key}: {} vs {}", want["id"], got.id));
        check("option.dn", want["dn"] == got.content.dn.as_str(), format!("{key}: {} vs {}", want["dn"], got.content.dn));
        check("option.sd", strings(&want["sd"]) == *got.content.sd, key.to_string());
        check("option.modKey", want["modKey"] == got.content.mod_key.as_str(), format!("{key}: {} vs {}", want["modKey"], got.content.mod_key));
        check("option.mods", strings(&want["mods"]) == sorted_mods(&got.content.mod_list), key.to_string());
    }
}

fn sorted_mods(mods: &[pob_core::Mod]) -> Vec<String> {
    let mut out: Vec<String> = mods.iter().map(format_source_mod).collect();
    out.sort();
    out
}

#[test]
fn classes_maps_and_radii_match_lua() {
    for version in TREE_VERSIONS {
        compare_classes_maps_and_radii(&Fixture::for_version(version));
    }
}

fn compare_classes_maps_and_radii(fx: &Fixture) {
    let tree = fx.tree.clone();
    let version = tree.tree_version.as_str();

    let lua = fx.lua(
        r#"
        local tree = build.spec.tree
        local classes = {}
        for id, c in pairs(tree.classes) do
            local asc = {}
            for i = 0, #c.classes do
                local a = c.classes[i]
                asc[#asc + 1] = { name = a.name, id = a.id or false, internalId = a.internalId or false, startNodeId = a.startNodeId or false }
            end
            classes[#classes + 1] = { classId = id, name = c.name, integerId = c.integerId, startNodeId = c.startNodeId, ascendancies = asc }
        end
        local function idMap(m)
            local o = {}
            for k, v in pairs(m) do o[k] = type(v) == "table" and (v.id or false) or v end
            return o
        end
        local ascend = {}
        for k, v in pairs(tree.ascendNameMap) do ascend[k] = { v.classId, v.ascendClassId } end
        local internal = {}
        for k, v in pairs(tree.internalAscendNameMap) do internal[k] = { v.classId, v.ascendClassId } end
        local notables = {}
        for k, v in pairs(tree.classNotables) do
            local l = {}
            for i, n in ipairs(v) do l[i] = n end
            table.sort(l)
            notables[k] = l
        end
        local sockets = {}
        for id in pairs(tree.sockets) do sockets[#sockets + 1] = id end
        local radii = {}
        for i, r in ipairs(data.jewelRadius) do radii[i] = { r.inner, r.outer, r.innerSquared, r.outerSquared } end
        local legion = {}
        for i, n in ipairs(tree.legion.nodes) do legion[i] = { id = n.id, type = n.type, modKey = n.modKey, unknown = n.unknown or false } end
        return {
            classes = classes, classNameMap = tree.classNameMap, ascendNameMap = ascend, internalAscendNameMap = internal,
            classStartNodeNameMap = tree.classStartNodeNameMap, classNotables = notables,
            keystoneMap = idMap(tree.keystoneMap), notableMap = idMap(tree.notableMap), ascendancyMap = idMap(tree.ascendancyMap),
            clusterNodeMap = idMap(tree.clusterNodeMap), sockets = sockets, radii = radii, maxJewelRadius = data.maxJewelRadius,
            legion = legion, size = tree.size, jewelSlots = tree.jewelSlots,
        }
        "#,
    );

    for c in list(&lua["classes"]) {
        let class = &tree.classes[&(c["classId"].as_u64().unwrap() as u32)];
        assert_eq!(c["name"], class.name.as_str());
        assert_eq!(c["integerId"], class.integer_id);
        assert_eq!(c["startNodeId"].as_u64().map(|v| v as u32), class.start_node_id, "start node of {}", class.name);
        let asc = list(&c["ascendancies"]);
        assert_eq!(asc.len(), class.ascendancies.len(), "ascendancies of {}", class.name);
        for (want, got) in asc.iter().zip(&class.ascendancies) {
            assert_eq!(want["name"], got.name.as_str());
            assert_eq!(want["id"].as_str(), got.id.as_deref());
            assert_eq!(want["internalId"].as_str(), got.internal_id.as_deref());
            assert_eq!(want["startNodeId"].as_u64().map(|v| v as u32), got.start_node_id, "ascendancy start of {}", got.name);
        }
    }
    assert_eq!(list(&lua["classes"]).len(), tree.classes.len(), "{version}: class count");

    let pairs = |v: &Json| -> BTreeMap<String, (u64, u64)> {
        v.as_object().unwrap().iter().map(|(k, v)| (k.clone(), (v[0].as_u64().unwrap(), v[1].as_u64().unwrap()))).collect()
    };
    let rust_pairs = |m: &BTreeMap<String, pob_tree::tree::AscendRef>| -> BTreeMap<String, (u64, u64)> {
        m.iter().map(|(k, v)| (k.clone(), (u64::from(v.class_id), v.ascend_class_id as u64))).collect()
    };
    let mut want_ascend = pairs(&lua["ascendNameMap"]);
    let mut got_ascend = rust_pairs(&tree.ascend_name_map);
    // "None" maps to whichever class Lua iterated last.
    want_ascend.remove("None");
    got_ascend.remove("None");
    assert_eq!(want_ascend, got_ascend, "{version}: ascendNameMap");
    assert_eq!(pairs(&lua["internalAscendNameMap"]), rust_pairs(&tree.internal_ascend_name_map), "internalAscendNameMap");

    let num_map = |v: &Json| -> BTreeMap<String, u32> { v.as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_u64().unwrap() as u32)).collect() };
    assert_eq!(num_map(&lua["classNameMap"]), tree.class_name_map, "{version}: classNameMap");
    assert_eq!(num_map(&lua["classStartNodeNameMap"]), tree.class_start_node_name_map, "classStartNodeNameMap");
    let notables: BTreeMap<String, Vec<String>> = lua["classNotables"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), strings(v))).collect();
    let mut got_notables = tree.class_notables.clone();
    got_notables.values_mut().for_each(|l| l.sort());
    assert_eq!(notables, got_notables, "classNotables");

    compare_name_map(&tree, &lua["notableMap"], &tree.notable_map, "notableMap");
    compare_name_map(&tree, &lua["ascendancyMap"], &tree.ascendancy_map, "ascendancyMap");
    compare_name_map(&tree, &lua["clusterNodeMap"], &tree.cluster_node_map, "clusterNodeMap");
    let keystones = lua["keystoneMap"].as_object().unwrap();
    assert_eq!(keystones.keys().collect::<Vec<_>>(), tree.keystone_map.keys().collect::<Vec<_>>(), "keystoneMap keys");
    for (name, want) in keystones {
        match tree.keystone_map[name] {
            KeystoneRef::Tree(id) => assert_eq!(want.as_u64(), Some(u64::from(id)), "keystone {name}"),
            KeystoneRef::Legion(i) => assert_eq!(want.as_str(), Some(tree.legion.nodes[i].id.as_str()), "legion keystone {name}"),
        }
    }

    assert_eq!(ids(&lua["sockets"]), tree.sockets.iter().copied().collect::<Vec<_>>(), "sockets");
    assert_eq!(ids(&lua["jewelSlots"]), { let mut s = tree.jewel_slots.clone(); s.sort_unstable(); s }, "jewelSlots");
    assert!((lua["size"].as_f64().unwrap() - tree.size).abs() < 1e-6, "size");

    let radii = list(&lua["radii"]);
    assert_eq!(radii.len(), tree.jewel_radii.radii.len(), "{version}: jewel radius count");
    for (want, got) in radii.iter().zip(&tree.jewel_radii.radii) {
        let want: Vec<f64> = list(want).iter().map(|v| v.as_f64().unwrap()).collect();
        assert_eq!(want, vec![got.inner, got.outer, got.inner_squared, got.outer_squared]);
    }
    assert_eq!(lua["maxJewelRadius"].as_f64(), Some(tree.jewel_radii.max_radius));

    let legion = list(&lua["legion"]);
    assert_eq!(legion.len(), tree.legion.nodes.len(), "legion node count");
    for (want, got) in legion.iter().zip(&tree.legion.nodes) {
        assert_eq!(want["id"], got.id.as_str());
        assert_eq!(want["type"], got.node_type.as_str(), "legion {}", got.id);
        assert_eq!(want["modKey"], got.content.mod_key.as_str(), "legion {}", got.id);
        assert_eq!(want["unknown"], got.content.unknown, "legion {}", got.id);
    }

    let sockets_with_radius = tree.sockets.iter().filter(|id| tree.nodes[*id].nodes_in_radius.is_some()).count();
    eprintln!("{version}: {} sockets ({} with radius sets), {} keystone map entries", tree.sockets.len(), sockets_with_radius, tree.keystone_map.len());
}

/// Lua picks among same-named nodes by hash order, so only unambiguous names must agree exactly.
fn compare_name_map(tree: &PassiveTree, want: &Json, got: &BTreeMap<String, u32>, what: &str) {
    let want: BTreeMap<String, u32> = want.as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_u64().unwrap() as u32)).collect();
    assert_eq!(want.keys().collect::<Vec<_>>(), got.keys().collect::<Vec<_>>(), "{what} keys");
    for (name, id) in &want {
        let candidates: BTreeSet<u32> =
            tree.nodes.values().filter(|n| n.content.dn.to_ascii_lowercase() == *name || n.content.dn == *name).map(|n| n.id).collect();
        if candidates.len() == 1 {
            assert_eq!(got[name], *id, "{what}[{name}]");
        } else {
            assert!(candidates.contains(&got[name]), "{what}[{name}] = {} not among {candidates:?}", got[name]);
        }
    }
}

#[test]
fn every_tree_version_loads() {
    let data = pob_data::GameData::load_default().unwrap();
    for version in TREE_VERSIONS {
        let tree = PassiveTree::load(version, &data, &pob_tree::NoParser).unwrap();
        assert!(tree.nodes.len() > 1000, "{version}");
        for class in tree.classes.values() {
            assert!(class.start_node_id.is_some(), "{version} {} has no start node", class.name);
        }
        let starts = tree.nodes.values().filter(|n| n.node_type == NodeType::ClassStart).count();
        assert!(starts > 0, "{version}");
    }
}

fn report(failures: &[String], what: &str) {
    if failures.is_empty() {
        return;
    }
    let shown: Vec<&String> = failures.iter().take(40).collect();
    panic!("{} {what} mismatches:\n{}", failures.len(), shown.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
}
