//! The `PassiveTreeClass:PassiveTree` constructor, minus image and connector handling.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, Result};
use pob_core::Mod;

use super::{Ascendancy, AscendRef, KeystoneRef, PassiveTree, TreeClass, TreeConstants, TreeGroup};
use crate::legion::LegionData;
use crate::node::{
    Connection, ExpansionJewel, MasteryEffectRef, NodeContent, NodeId, NodeOption, NodeOptions, NodeType, TreeNode, UnlockConstraint,
};
use crate::radius::{JewelRadii, RadiusFilter, nodes_in_radius};
use crate::raw::{RawAscendancy, RawNode, RawOption, RawTree};
use crate::stats::{StatParser, process_stats};

pub(super) fn build(path: &Path, tree_version: &str, jewel_radii: JewelRadii, legion: LegionData, parser: &dyn StatParser) -> Result<PassiveTree> {
    let raw: RawTree = serde_json::from_value(PassiveTree::read_tree_data(path)?).with_context(|| format!("reading {}", path.display()))?;

    let mut tree = PassiveTree {
        tree_version: tree_version.to_string(),
        tree: raw.tree,
        classes: BTreeMap::new(),
        alternate_ascendancies: raw.alternate_ascendancies.map(|list| list.into_iter().map(ascendancy).collect()),
        groups: groups(raw.groups),
        nodes: BTreeMap::new(),
        jewel_slots: raw.jewel_slots,
        min_x: raw.min_x,
        min_y: raw.min_y,
        max_x: raw.max_x,
        max_y: raw.max_y,
        size: (raw.max_x - raw.min_x).min(raw.max_y - raw.min_y) * 1.1,
        constants: TreeConstants {
            skills_per_orbit: raw.constants.skills_per_orbit,
            orbit_radii: raw.constants.orbit_radii,
            orbit_angles_by_orbit: raw.constants.orbit_angles_by_orbit,
            classes: raw.constants.classes,
            character_attributes: raw.constants.character_attributes,
            pss_centre_inner_radius: raw.constants.pss_centre_inner_radius,
        },
        class_name_map: BTreeMap::new(),
        class_integer_id_map: BTreeMap::new(),
        ascend_name_map: BTreeMap::new(),
        internal_ascend_name_map: BTreeMap::new(),
        class_start_node_name_map: BTreeMap::new(),
        class_notables: BTreeMap::new(),
        ascendancy_map: BTreeMap::new(),
        keystone_map: BTreeMap::new(),
        notable_map: BTreeMap::new(),
        cluster_node_map: BTreeMap::new(),
        sockets: BTreeSet::new(),
        mastery_effects: BTreeMap::new(),
        legion,
        jewel_radii,
    };
    build_classes(&mut tree, raw.classes);

    let raw_nodes: BTreeMap<NodeId, RawNode> = raw.nodes.into_values().filter_map(|n| Some((n.skill?, n))).collect();
    let mut nodes = BTreeMap::new();
    for (id, raw_node) in raw_nodes {
        let node = build_node(&mut tree, id, raw_node, parser);
        nodes.insert(id, node);
    }
    link_nodes(&mut nodes);
    compute_radii(&tree, &mut nodes);
    add_class_start_conditions(&tree, &mut nodes);
    tree.nodes = nodes.into_iter().map(|(id, n)| (id, Arc::new(n))).collect();

    for (i, node) in tree.legion.nodes.iter().enumerate() {
        if node.node_type == NodeType::Keystone {
            tree.keystone_map.entry(node.content.dn.clone()).or_insert(KeystoneRef::Legion(i));
        }
    }
    Ok(tree)
}

fn ascendancy(raw: RawAscendancy) -> Ascendancy {
    Ascendancy { id: raw.id, name: raw.name, internal_id: raw.internal_id, start_node_id: None }
}

/// Groups indexed as in Lua, with `None` for the missing indices (always 0).
fn groups(raw: BTreeMap<u32, crate::raw::RawGroup>) -> Vec<Option<TreeGroup>> {
    let len = raw.last_key_value().map_or(0, |(&k, _)| k as usize + 1);
    let mut out: Vec<Option<TreeGroup>> = std::iter::repeat_with(|| None).take(len).collect();
    for (index, g) in raw {
        out[index as usize] = Some(group(g));
    }
    out
}

fn group(raw: crate::raw::RawGroup) -> TreeGroup {
    TreeGroup {
        x: raw.x,
        y: raw.y,
        orbits: raw.orbits,
        nodes: raw.nodes,
        is_proxy: raw.is_proxy,
        ascendancy_name: None,
        is_ascendancy_start: false,
    }
}

fn build_classes(tree: &mut PassiveTree, raw: Vec<crate::raw::RawClass>) {
    for class in raw {
        let none = Ascendancy { id: None, name: "None".into(), internal_id: None, start_node_id: None };
        let ascendancies = std::iter::once(none).chain(class.ascendancies.into_iter().map(ascendancy)).collect();
        tree.classes.insert(
            class.integer_id,
            TreeClass {
                integer_id: class.integer_id,
                name: class.name,
                base_str: class.base_str,
                base_dex: class.base_dex,
                base_int: class.base_int,
                ascendancies,
                start_node_id: None,
            },
        );
    }
    for (&class_id, class) in &tree.classes {
        tree.class_name_map.insert(class.name.clone(), class_id);
        tree.class_integer_id_map.insert(class.integer_id, class_id);
        for (ascend_class_id, asc) in class.ascendancies.iter().enumerate() {
            let entry = AscendRef { class_id, ascend_class_id };
            tree.ascend_name_map.insert(asc.id.clone().unwrap_or_else(|| asc.name.clone()), entry);
            if let Some(internal) = &asc.internal_id {
                tree.internal_ascend_name_map.insert(internal.clone(), entry);
            }
        }
    }
}

fn build_node(tree: &mut PassiveTree, id: NodeId, raw: RawNode, parser: &dyn StatParser) -> TreeNode {
    let name = raw.name.clone().unwrap_or_default();
    let mut content = NodeContent::new(name.clone(), raw.stats.clone());
    content.icon = raw.icon.clone();
    content.active_effect_image = raw.active_effect_image.clone();
    content.reminder_text = raw.reminder_text.clone();
    let mut node = TreeNode {
        id,
        string_id: raw.string_id.clone(),
        name,
        group: raw.group.filter(|&g| tree.group(g).is_some()),
        orbit: raw.orbit,
        orbit_index: raw.orbit_index,
        connections: raw.connections.iter().map(|c| Connection { id: c.id, orbit: c.orbit }).collect(),
        ascendancy_name: raw.ascendancy_name.clone(),
        classes_start: raw.classes_start.clone(),
        alias_passive_socket: raw.alias_passive_socket.clone(),
        unlock_constraint: raw.unlock_constraint.as_ref().map(|u| UnlockConstraint { ascendancy: u.ascendancy.clone(), nodes: u.nodes.clone() }),
        expansion_jewel: raw.expansion_jewel.as_ref().map(|e| ExpansionJewel {
            size: e.size,
            index: e.index,
            proxy: e.proxy.as_ref().and_then(json_node_id),
            parent: e.parent.as_ref().and_then(json_node_id),
        }),
        mastery_effects: raw.mastery_effects.iter().map(|m| MasteryEffectRef { effect: m.effect, stats: m.stats.clone() }).collect(),
        recipe: raw.recipe.clone(),
        flavour_text: raw.flavour_text.as_ref().map(|t| t.replace("\\n", "\n")),
        connection_art: raw.connection_art.clone(),
        content,
        is_notable: raw.is_notable,
        is_keystone: raw.is_keystone,
        is_jewel_socket: raw.is_jewel_socket,
        is_mastery: raw.is_mastery,
        is_only_image: raw.is_only_image,
        is_ascendancy_start: raw.is_ascendancy_start,
        is_multiple_choice: raw.is_multiple_choice,
        is_multiple_choice_option: raw.is_multiple_choice_option,
        is_attribute: raw.is_attribute,
        is_switchable: raw.is_switchable,
        is_free_allocate: raw.is_free_allocate,
        is_proxy: raw.is_proxy,
        is_blighted: raw.is_blighted,
        apply_to_armour: raw.apply_to_armour,
        no_radius: raw.no_radius,
        sinister: raw.sinister,
        contain_jewel_socket: raw.contain_jewel_socket,
        ..Default::default()
    };
    node.node_type = classify(tree, &node, raw.options.as_ref());
    register_group(tree, &node);

    if let Some(g) = node.group.and_then(|g| tree.group(g)) {
        let (x, y) = (g.x, g.y);
        tree.position_node(&mut node, x, y);
    }
    process_stats(&mut node.content, node.node_type, &id.to_string(), parser, 1);
    if node.is_switchable || node.is_attribute {
        node.options = build_options(&node, raw.options, parser);
    }
    node
}

/// Node type detection plus the name lookups that depend on it.
fn classify(tree: &mut PassiveTree, node: &TreeNode, options: Option<&serde_json::Value>) -> NodeType {
    let dn = node.content.dn.clone();
    if !node.classes_start.is_empty() {
        for class_name in &node.classes_start {
            tree.class_start_node_name_map.insert(class_name.clone(), node.id);
            if let Some(class) = tree.class_name_map.get(class_name).and_then(|id| tree.classes.get_mut(id)) {
                class.start_node_id = Some(node.id);
            }
        }
        return NodeType::ClassStart;
    }
    if node.is_ascendancy_start {
        let mut names: Vec<String> = node.ascendancy_name.iter().cloned().collect();
        if node.is_switchable
            && let Some(serde_json::Value::Object(map)) = options {
                names.extend(map.keys().cloned());
            }
        for name in names {
            if let Some(asc) = ascendancy_mut(tree, &name) {
                asc.start_node_id = Some(node.id);
            }
        }
        return NodeType::AscendClassStart;
    }
    if node.is_only_image {
        return NodeType::OnlyImage;
    }
    if node.is_jewel_socket {
        tree.sockets.insert(node.id);
        return NodeType::Socket;
    }
    if node.is_keystone {
        tree.keystone_map.insert(dn.clone(), KeystoneRef::Tree(node.id));
        tree.keystone_map.insert(dn.to_ascii_lowercase(), KeystoneRef::Tree(node.id));
        return NodeType::Keystone;
    }
    if node.is_notable {
        let Some(asc_name) = &node.ascendancy_name else {
            // Lua keeps the first entry for groupless (cluster) notables and the latest otherwise.
            let lower = dn.to_ascii_lowercase();
            if !tree.notable_map.contains_key(&lower) || node.group.is_some() {
                tree.notable_map.insert(lower, node.id);
            }
            return NodeType::Notable;
        };
        if node.contain_jewel_socket {
            tree.sockets.insert(node.id);
        }
        tree.ascendancy_map.insert(dn.to_ascii_lowercase(), node.id);
        if let Some(class_name) = ascendancy_class_name(tree, asc_name) {
            let list = tree.class_notables.entry(class_name.clone()).or_default();
            if class_name != "Scion" {
                list.push(dn);
            }
        }
        return NodeType::Notable;
    }
    if node.ascendancy_name.as_deref() == Some("Ascendant")
        && !["Dexterity", "Intelligence", "Strength", "Passive"].iter().any(|w| dn.contains(w))
    {
        tree.ascendancy_map.insert(dn.to_ascii_lowercase(), node.id);
        if let Some(class_name) = ascendancy_class_name(tree, "Ascendant") {
            tree.class_notables.entry(class_name).or_default().push(dn);
        }
    }
    NodeType::Normal
}

fn ascendancy_mut<'a>(tree: &'a mut PassiveTree, name: &str) -> Option<&'a mut Ascendancy> {
    let r = *tree.ascend_name_map.get(name)?;
    tree.classes.get_mut(&r.class_id)?.ascendancies.get_mut(r.ascend_class_id)
}

fn ascendancy_class_name(tree: &PassiveTree, ascendancy_name: &str) -> Option<String> {
    let r = tree.ascend_name_map.get(ascendancy_name)?;
    tree.classes.get(&r.class_id).map(|c| c.name.clone())
}

fn register_group(tree: &mut PassiveTree, node: &TreeNode) {
    let Some(group) = node.group.and_then(|g| tree.groups.get_mut(g)).and_then(Option::as_mut) else {
        if matches!(node.node_type, NodeType::Notable | NodeType::Keystone) {
            tree.cluster_node_map.insert(node.content.dn.clone(), node.id);
        }
        return;
    };
    group.ascendancy_name = node.ascendancy_name.clone();
    if node.is_ascendancy_start {
        group.is_ascendancy_start = true;
    }
}

/// Switch and attribute options inherit every field they don't set from the node itself.
fn build_options(node: &TreeNode, raw: Option<serde_json::Value>, parser: &dyn StatParser) -> NodeOptions {
    let make = |raw: RawOption, forced_id: Option<NodeId>| {
        let name = raw.name.unwrap_or_else(|| node.name.clone());
        let id = forced_id.or(raw.id).unwrap_or(node.id);
        let mut content = node.content.clone();
        content.dn = name.clone();
        if let Some(stats) = raw.stats {
            content.sd = Arc::new(stats);
        }
        if raw.icon.is_some() {
            content.icon = raw.icon;
        }
        process_stats(&mut content, node.node_type, &id.to_string(), parser, 1);
        NodeOption { id, name, ascendancy_name: raw.ascendancy_name.or_else(|| node.ascendancy_name.clone()), content }
    };
    match raw {
        Some(serde_json::Value::Object(map)) if !node.is_attribute => NodeOptions::Switch(
            map.into_iter()
                .map(|(k, v)| (k, make(serde_json::from_value(v).unwrap_or_default(), None)))
                .collect(),
        ),
        Some(serde_json::Value::Array(list)) => NodeOptions::Attribute(
            list.into_iter().map(|v| make(serde_json::from_value(v).unwrap_or_default(), Some(node.id))).collect(),
        ),
        _ => NodeOptions::None,
    }
}

fn json_node_id(v: &serde_json::Value) -> Option<NodeId> {
    match v {
        serde_json::Value::Number(n) => n.as_u64().map(|n| n as NodeId),
        serde_json::Value::String(s) => s.parse().ok(),
        _ => None,
    }
}

fn link_nodes(nodes: &mut BTreeMap<NodeId, TreeNode>) {
    let mut links: Vec<(NodeId, NodeId)> = Vec::new();
    for node in nodes.values() {
        for conn in &node.connections {
            let Some(other) = nodes.get(&conn.id) else { continue };
            if node.node_type == NodeType::OnlyImage || other.node_type == NodeType::OnlyImage || node.id == conn.id {
                continue;
            }
            links.push((node.id, conn.id));
        }
    }
    for (a, b) in links {
        nodes.get_mut(&b).unwrap().linked_ids.push(a);
        nodes.get_mut(&a).unwrap().linked_ids.push(b);
    }
}

fn compute_radii(tree: &PassiveTree, nodes: &mut BTreeMap<NodeId, TreeNode>) {
    let mut results: Vec<(NodeId, Option<Vec<BTreeSet<NodeId>>>, bool)> = Vec::new();
    for &socket_id in &tree.sockets {
        let Some(socket) = nodes.get(&socket_id) else { continue };
        if socket.name == "Charm Socket" {
            results.push((socket_id, None, true));
        } else if !socket.contain_jewel_socket && !socket.no_radius {
            let sets = nodes_in_radius(socket, nodes.values(), |g| tree.group_is_proxy(g), &tree.jewel_radii, RadiusFilter::Socket);
            results.push((socket_id, Some(sets), false));
        }
    }
    let keystones: BTreeSet<NodeId> = tree.keystone_map.values().filter_map(|k| tree.keystone_id(*k)).collect();
    for id in keystones {
        let Some(keystone) = nodes.get(&id) else { continue };
        let sets = nodes_in_radius(keystone, nodes.values(), |g| tree.group_is_proxy(g), &tree.jewel_radii, RadiusFilter::Keystone);
        results.push((id, Some(sets), false));
    }
    for (id, sets, charm) in results {
        let node = nodes.get_mut(&id).unwrap();
        node.charm_socket |= charm;
        if sets.is_some() {
            node.nodes_in_radius = sets;
        }
    }
}

fn add_class_start_conditions(tree: &PassiveTree, nodes: &mut BTreeMap<NodeId, TreeNode>) {
    for class in tree.classes.values() {
        let Some(start) = class.start_node_id.and_then(|id| nodes.get(&id)) else { continue };
        let linked = start.linked_ids.clone();
        for node_id in linked {
            let Some(node) = nodes.get_mut(&node_id) else { continue };
            if node.node_type != NodeType::Normal {
                continue;
            }
            let m = Mod::flag(format!("Condition:ConnectedTo{}Start", class.name)).with_source(format!("Tree:{node_id}"));
            node.content.mod_list.push(m);
        }
    }
}
