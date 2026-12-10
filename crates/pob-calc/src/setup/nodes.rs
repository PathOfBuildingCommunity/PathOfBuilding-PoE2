//! `calcs.buildModListForNode` and `calcs.buildModListForNodeList`.

use std::collections::BTreeMap;
use std::rc::Rc;

use pob_core::{Mod, ModTag, ModType, TagType, Table, tag};
use pob_tree::{NodeId, NodeType, SpecNode};

use super::radius_jewels::{JewelNode, copy_cached_stats, refresh_jewel_stat_cache, run_radius_jewel_func};
use crate::calc_tools;
use crate::calcs::radius_jewel_data;
use crate::model::env::ExplodeSource;
use crate::model::{Env, GrantedSkill, Mode};
use crate::mod_store::{ModRef, ModStore, StoreRef};

/// `calcs.buildModListForNodeList(env, nodeList, finishJewels, includeKeystoneMods)`.
pub fn build_mod_list_for_node_list(
    env: &Env,
    nodes: &BTreeMap<NodeId, Rc<SpecNode>>,
    finish_jewels: bool,
    include_keystone_mods: bool,
) -> StoreRef {
    for rad in env.radius_jewel_list.borrow().iter() {
        let mut data = rad.data.borrow_mut();
        *data = Table::new();
        data.set("modSource", format!("Tree:{}", rad.node_id));
    }
    let inc: f64 = nodes.values().map(|n| node_mod_sum(n, ModType::Inc, "SmallPassiveSkillEffect")).sum();
    let mod_list = ModStore::new_list(None);
    for node in nodes.values() {
        let node_mods = build_mod_list_for_node(env, node, inc, include_keystone_mods);
        mod_list.add_list(&node_mods.mods());
        if env.mode == Mode::Main {
            env.node_final_mod_lists.borrow_mut().insert(node.id(), node_mods);
        }
    }
    if !finish_jewels {
        return mod_list;
    }
    let extra_nodes: Vec<Rc<SpecNode>> = env.extra_radius_node_list.borrow().values().cloned().collect();
    for node in extra_nodes {
        let node_mods = build_mod_list_for_node(env, &node, inc, false);
        if env.mode == Mode::Main {
            env.node_final_mod_lists.borrow_mut().insert(node.id(), node_mods);
        }
    }
    for rad in env.radius_jewel_list.borrow().iter() {
        run_radius_jewel_func(rad, None, &mod_list);
        if env.mode == Mode::Main {
            env.jewel_radius_data.borrow_mut().insert(rad.node_id, rad.data.borrow().clone());
        }
    }
    mod_list
}

/// `calcs.buildModListForNode(env, node, reuse, incSmallPassiveSkill, includeKeystoneMods)`.
pub fn build_mod_list_for_node(env: &Env, node: &Rc<SpecNode>, inc_small_passive_skill: f64, include_keystone_mods: bool) -> StoreRef {
    let node_type = node.node_type();
    let mut mod_list = ModStore::new_list(None);
    if node_type == NodeType::Keystone {
        if include_keystone_mods {
            mod_list.add_mods(node.content.mod_list.iter().cloned());
        }
        if let Some(m) = &node.content.keystone_mod {
            mod_list.add_mod(m.clone());
        }
    } else {
        mod_list.add_mods(node.content.mod_list.iter().cloned());
    }

    if !env.radius_jewel_list.borrow().is_empty() && radius_jewel_data(env.mode).is_none() {
        refresh_jewel_stat_cache(env);
    }
    run_other_radius_jewels(env, node, &mod_list);

    let allocated = env.is_allocated(node.id());
    let names: Vec<String> = mod_list.mods().iter().map(|m| m.name.clone()).collect();
    let has = |name: &str| names.iter().any(|n| n == name);
    let mut has_scale = has("PassiveSkillEffect");
    if (has("PassiveSkillHasNoEffect") && mod_list.flag(None, &["PassiveSkillHasNoEffect"]))
        || (allocated && has("AllocatedPassiveSkillHasNoEffect") && mod_list.flag(None, &["AllocatedPassiveSkillHasNoEffect"]))
    {
        mod_list.clear();
        has_scale = false;
    }
    if has_scale {
        let scale = calc_tools::mod_mult(&mod_list, None, &["PassiveSkillEffect"]);
        if scale != 1.0 {
            let scaled = ModStore::new_list(None);
            scaled.scale_add_list(&mod_list.mods(), scale, false);
            mod_list = scaled;
        }
    }

    for rad in env.radius_jewel_list.borrow().iter() {
        if !rad.nodes.contains(&node.id()) || is_mastery(env, node.id()) {
            continue;
        }
        let applies = rad.ty == "Threshold" || (rad.ty == "Self" && allocated) || (rad.ty == "SelfUnalloc" && !allocated);
        if applies {
            run_radius_jewel_func(rad, Some(JewelNode::of(node)), &mod_list);
        }
    }

    if mod_list.flag(None, &["PassiveSkillHasOtherEffect"]) {
        let new_mods = mod_list.list(None, &["NodeModifier"]);
        if !new_mods.is_empty() {
            mod_list.clear();
            for value in new_mods {
                if let Some(m) = value.get("mod").as_mod() {
                    mod_list.add_mod(m.clone());
                }
            }
        }
    }

    let granted: Vec<GrantedSkill> = mod_list
        .list(None, &["ExtraSkill"])
        .iter()
        .filter(|skill| skill.get("name").as_str() != Some("Unknown"))
        .map(|skill| GrantedSkill {
            skill_id: skill.get("skillId").as_str().unwrap_or("").to_string(),
            level: skill.get("level").as_num().unwrap_or(0.0),
            no_supports: skill.get("noSupports").truthy(),
            source: Some(format!("Tree:{}", node.id())),
            ..Default::default()
        })
        .collect();
    env.node_granted_skills.borrow_mut().insert(node.id(), granted);

    if mod_list.flag(None, &["CanExplode"]) {
        env.explode_sources.borrow_mut().push(ExplodeSource::Node(node.clone()));
    }

    let (mod_list, small_inc, notable_inc) = apply_weapon_set_conditions(env, node, &mod_list);

    let scale_by = |inc: f64, list: StoreRef| {
        let scaled = ModStore::new_list(None);
        scaled.scale_add_list(&list.mods(), 1.0 + inc / 100.0, false);
        scaled
    };
    let plain = !node.base.is_attribute && node.ascendancy_name().is_none();
    let mut mod_list = mod_list;
    if inc_small_passive_skill + small_inc > 0.0 && node_type == NodeType::Normal && plain {
        mod_list = scale_by(inc_small_passive_skill + small_inc, mod_list);
    }
    if notable_inc > 0.0 && node_type == NodeType::Notable && plain {
        mod_list = scale_by(notable_inc, mod_list);
    }
    mod_list
}

/// The first radius jewel pass: `Other` functions of the jewels with the node in radius.
/// Time-Lost and Timeless jewels copy their cached stats onto small passives and notables,
/// and the first such jewel ends the pass.
fn run_other_radius_jewels(env: &Env, node: &Rc<SpecNode>, mod_list: &StoreRef) {
    for rad in env.radius_jewel_list.borrow().iter() {
        if rad.ty != "Other" || !rad.nodes.contains(&node.id()) || is_mastery(env, node.id()) {
            continue;
        }
        let base_name = rad.item.base_name.as_deref().unwrap_or("");
        if !base_name.contains("Time-Lost") && !base_name.contains("Timeless Jewel") {
            run_radius_jewel_func(rad, Some(JewelNode::of(node)), mod_list);
            continue;
        }
        if matches!(node.node_type(), NodeType::Normal | NodeType::Notable) {
            copy_cached_stats(env, rad.node_id, rad.jewel_hash.as_ref(), node, mod_list);
            break;
        }
    }
}

/// Tags each mod of a weapon-set node with `Condition:WeaponSet<n>` (and strips the
/// condition from normal nodes), and reads the node's jewel passive effect bonuses.
fn apply_weapon_set_conditions(env: &Env, node: &SpecNode, mod_list: &StoreRef) -> (StoreRef, f64, f64) {
    let alloc_mode = node.alloc_mode;
    let out = ModStore::new_list(None);
    let mut small_inc = 0.0;
    let mut notable_inc = 0.0;
    for m in mod_list.mods() {
        let mut tags: Vec<ModTag> = Vec::with_capacity(m.tags.len() + 1);
        let mut added = false;
        for tag in m.tags.iter().rev() {
            if tag.ty == TagType::Condition && tag.str("var").is_some_and(|v| v.starts_with("WeaponSet")) {
                added = true;
                if alloc_mode != 0 {
                    let mut tag = tag.clone();
                    tag.set("var", format!("WeaponSet{alloc_mode}"));
                    tags.push(tag);
                }
                continue;
            }
            tags.push(tag.clone());
        }
        tags.reverse();
        let mut jewel_set = 0;
        if !added && alloc_mode != 0 {
            tags.push(tag!(Condition, var = format!("WeaponSet{alloc_mode}")));
        } else if m.parsed_line.is_some() {
            jewel_set = jewel_socket_alloc_mode(env, &m);
            if jewel_set != 0 {
                tags.push(tag!(Condition, var = format!("WeaponSet{jewel_set}")));
            }
        }
        let changed = added || alloc_mode != 0 || jewel_set != 0;
        let m: ModRef = if changed { Rc::new(Mod { tags, ..(*m).clone() }) } else { m };
        let jewel_inc = |name: &str| -> Option<f64> {
            if m.name != name {
                return None;
            }
            let mut has_ws = false;
            let mut value = None;
            for tag in &m.tags {
                if tag.ty == TagType::Condition && tag.str("var").is_some_and(|v| v.starts_with("WeaponSet")) {
                    let set = tag.str("var").and_then(|v| v.chars().find(char::is_ascii_digit)).and_then(|c| c.to_digit(10));
                    if set == Some(u32::from(env.weapon_set.get())) {
                        value = m.value.as_num();
                    }
                    has_ws = true;
                }
            }
            if has_ws { value } else { m.value.as_num() }
        };
        if let Some(v) = jewel_inc("JewelSmallPassiveSkillEffect") {
            small_inc = v;
        }
        if let Some(v) = jewel_inc("JewelNotablePassiveSkillEffect") {
            notable_inc = v;
        }
        out.add_mod(m);
    }
    (out, small_inc, notable_inc)
}

/// The weapon set of the jewel socket a jewel-granted mod came from: the first number of
/// its source (`Tree:<socket>`).
fn jewel_socket_alloc_mode(env: &Env, m: &Mod) -> u8 {
    let source = m.source.as_deref().unwrap_or("");
    let socket = pob_lua_pattern::matches(source, "%d+").and_then(|c| c.str(0).parse::<NodeId>().ok());
    let spec = env.build.spec.borrow();
    socket.and_then(|id| spec.nodes.get(&id)).map_or(0, |n| n.alloc_mode)
}

/// `node.modList:Sum(type, nil, name)`.
pub fn node_mod_sum(node: &SpecNode, ty: ModType, name: &str) -> f64 {
    if !node.content.mod_list.iter().any(|m| m.name == name) {
        return 0.0;
    }
    let list = ModStore::new_list(None);
    list.add_mods(node.content.mod_list.iter().cloned());
    list.sum(ty, None, &[name])
}

/// `rad.nodes[node.id].type == "Mastery"`.
fn is_mastery(env: &Env, id: NodeId) -> bool {
    env.spec.borrow().tree.nodes.get(&id).is_some_and(|n| n.node_type == NodeType::Mastery)
}
