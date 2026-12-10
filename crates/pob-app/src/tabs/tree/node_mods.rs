//! The stat lines of a node tooltip as `AddNodeTooltip` writes them: lines added by Time-Lost
//! jewels in radius are merged in, and small passive (Hulking Form) and radius jewel effect
//! increases are applied to the shown numbers.

use std::collections::BTreeSet;
use std::sync::Arc;

use pob_calc::mod_store::ModStore;
use pob_calc::model::Env;
use pob_core::{ModType, TagType, Value};
use pob_lua_pattern::{Repl, gsub};
use pob_tree::{NodeContent, NodeId, NodeType, PassiveSpec, SpecNode};

/// Radius index probed for jewels whose radius reaches the node: Very Large.
const VERY_LARGE_RADIUS: usize = 4;

/// One stat line: its text and whether PoB doesn't support it.
#[derive(Clone, Debug, PartialEq)]
pub struct ModLine {
    pub text: String,
    pub unsupported: bool,
}

/// `incSmallPassiveSkillEffect` of `PassiveTreeView:Draw`: the increase summed over the
/// allocated nodes' own modifiers.
pub fn inc_small_passive_skill_effect(spec: &PassiveSpec) -> f64 {
    spec.alloc_nodes.iter().filter_map(|id| spec.node(*id)).map(|n| pob_calc::setup::nodes::node_mod_sum(n, ModType::Inc, "SmallPassiveSkillEffect")).sum()
}

/// The node's lines with the shown values, `addModInfoToTooltip` for each line of `sd`.
pub fn node_mod_lines(spec: &PassiveSpec, env: Option<&Env>, node: &SpecNode, inc_small_passive: f64) -> Vec<ModLine> {
    let mut content = node.content.clone();
    let mut local_inc = 0.0;
    let node_type = node.node_type();
    let attribute = node.base.is_attribute && node.conquered_by.is_none();
    if !attribute
        && matches!(node_type, NodeType::Normal | NodeType::Notable)
        && let Some(env) = env
        && in_jewel_radius(spec, env, node.id())
    {
        local_inc = merge_time_lost_lines(spec, env, node, &mut content);
    }
    let scalable = !node.base.is_attribute && node.ascendancy_name().is_none();
    let scale_percent = match node_type {
        NodeType::Normal if inc_small_passive + local_inc > 0.0 => Some(inc_small_passive + local_inc),
        NodeType::Notable if local_inc > 0.0 => Some(local_inc),
        _ => None,
    };
    let mut lines = Vec::new();
    for (i, line) in content.sd.iter().enumerate() {
        let Some(Some(stat)) = content.mods.get(i) else { continue };
        let mut text = line.clone();
        if let (Some(percent), Some(list), true) = (scale_percent, &stat.list, scalable) {
            text = scaled_line(&text, list, 1.0 + percent / 100.0);
        }
        let unsupported = text != " " && (stat.extra.is_some() || stat.list.is_none());
        lines.push(ModLine { text, unsupported });
    }
    lines
}

/// The line with its first number replaced by each scaled modifier value in turn (Lua
/// replaces the first number once per modifier, so the last modifier's value wins).
fn scaled_line(line: &str, mods: &[pob_core::Mod], scale: f64) -> String {
    let scaled = ModStore::new_list(None);
    let refs: Vec<_> = mods.iter().cloned().map(std::rc::Rc::new).collect();
    scaled.scale_add_list(&refs, scale, false);
    let mut text = line.to_string();
    for m in scaled.mods() {
        let value = match &m.value {
            Value::Num(n) => Some(*n),
            Value::Table(t) => match t.get("mod") {
                Some(Value::Mod(inner)) => inner.value.as_num(),
                _ => t.get("value").and_then(Value::as_num),
            },
            _ => None,
        };
        let Some(value) = value else { continue };
        let replacement = Value::Num(value.abs()).to_lua_string();
        text = gsub(&text, "%d*%.?%d+", Repl::Str(&replacement.replace('%', "%%")), Some(1)).0;
    }
    text
}

/// `isNodeInARadius`: inside the Very Large radius (or an upgraded Time-Lost radius the build
/// has) of an allocated jewel socket.
fn in_jewel_radius(spec: &PassiveSpec, env: &Env, id: NodeId) -> bool {
    let probes = radius_probes(spec, env);
    spec.tree.sockets.iter().filter(|s| spec.alloc_nodes.contains(*s)).filter_map(|s| spec.node(*s)).any(|socket| {
        probes.iter().any(|index| socket.base.nodes_in_radius(*index).is_some_and(|set| set.contains(&id)))
    })
}

/// The Very Large radius plus every upgraded index the build's Time-Lost radius increase reaches.
fn radius_probes(spec: &PassiveSpec, env: &Env) -> BTreeSet<usize> {
    let mut probes = BTreeSet::from([VERY_LARGE_RADIUS]);
    let upgrade = env.mod_db.sum(ModType::Inc, None, &["NonUniqueTimeLostJewelRadius"]);
    if upgrade <= 0.0 {
        return probes;
    }
    for (pct, map) in &spec.tree.jewel_radii.time_lost_upgrades {
        if f64::from(*pct) <= upgrade {
            probes.extend(map.values().copied());
        }
    }
    probes
}

/// `processTimeLostModsAndGetLocalEffect`: merges the lines radius jewels add to the node into
/// its stats, reparses them and returns the jewel's small or notable effect increase.
fn merge_time_lost_lines(spec: &PassiveSpec, env: &Env, node: &SpecNode, content: &mut NodeContent) -> f64 {
    let Some(final_mods) = env.node_final_mod_lists.borrow().get(&node.id()).map(|l| l.mods()) else { return 0.0 };
    let weapon_set = env.weapon_set.get();
    let mut local_inc = 0.0;
    let mut sd: Vec<String> = content.sd.as_ref().clone();
    // Never reset between modifiers, as in the Lua.
    let mut has_weapon_set_condition = false;
    let apply = |m: &pob_core::Mod, sd: &mut Vec<String>, local_inc: &mut f64| {
        if matches!(m.name.as_str(), "JewelSmallPassiveSkillEffect" | "JewelNotablePassiveSkillEffect") {
            *local_inc = m.value.num_or(0.0);
        } else if let Some(line) = &m.parsed_line {
            merge_stats(sd, line);
        }
    };
    for m in &final_mods {
        for tag in &m.tags {
            let Some(var) = tag.get("var").as_str().filter(|v| tag.ty == TagType::Condition && v.starts_with("WeaponSet")) else { continue };
            if var.chars().find(char::is_ascii_digit).and_then(|c| c.to_digit(10)) == Some(u32::from(weapon_set)) {
                apply(m, &mut sd, &mut local_inc);
            }
            has_weapon_set_condition = true;
        }
        if !has_weapon_set_condition {
            apply(m, &mut sd, &mut local_inc);
        }
    }
    content.sd = Arc::new(sd);
    pob_tree::stats::process_stats(content, node.node_type(), &node.id().to_string(), spec.ctx.parser.as_ref(), 1);
    local_inc
}

/// `mergeStats`: a jewel line whose text matches a node line apart from its numbers adds its
/// number to that line; any other line is appended.
fn merge_stats(sd: &mut Vec<String>, jewel_line: &str) {
    let (jewel_text, jewel_number) = strip_numbers(jewel_line);
    for i in 0..sd.len() {
        let (text, number) = strip_numbers(&sd[i]);
        if text == jewel_text {
            let sum = Value::Num(lua_tonumber(&number) + lua_tonumber(&jewel_number)).to_lua_string();
            sd[i] = gsub(&sd[i], "(%d+)", Repl::Str(&sum), None).0;
            return;
        }
    }
    sd.push(jewel_line.to_string());
}

/// The line without its digit runs, and the last run (Lua keeps overwriting the capture).
fn strip_numbers(line: &str) -> (String, String) {
    let mut last = "0".to_string();
    let text = pob_lua_pattern::replace_with(line, "(%d+)", |c| {
        last = c.str(0).into_owned();
        Some(String::new())
    });
    (text, last)
}

fn lua_tonumber(s: &str) -> f64 {
    s.parse().unwrap_or(0.0)
}

#[cfg(test)]
mod tests;
