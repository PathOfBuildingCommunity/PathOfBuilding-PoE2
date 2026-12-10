//! The calculated stats `buildMode:Save` writes into the `<Build>` element for third-party
//! tools (`PlayerStat`, `FullDPSSkill`, `MinionStat`, `Buffs`).

use std::collections::BTreeSet;

use pob_build::xml::XmlNode;
use pob_calc::model::Output;
use pob_core::Value;
use pob_core::lua_format::lua_format;

use crate::stats::{DISPLAY_STATS, EXTRA_SAVE_STATS, MINION_DISPLAY_STATS, SidebarStats};

/// `calcs_output` is the CALCS-mode player output (`calcsTab.calcsOutput`), which holds the
/// buff, combat and curse lists.
pub fn calc_output_nodes(stats: &SidebarStats, calcs_output: Option<&Output>) -> Vec<XmlNode> {
    let output = &stats.player.output;
    let mut nodes = Vec::new();
    let mut added = BTreeSet::new();
    for stat in DISPLAY_STATS {
        let Some(name) = stat.stat else { continue };
        if stat.flag.is_some_and(|f| !stats.player.skill_flags.contains(f)) {
            continue;
        }
        let stat_name = format!("{name}{}", stat.child_stat.unwrap_or_default());
        if added.contains(&stat_name) {
            continue;
        }
        if name == "SkillDPS" {
            nodes.extend(full_dps_skill_nodes(output.get(name)));
            added.insert(stat_name);
            continue;
        }
        let mut value = output.get(name).cloned().unwrap_or_default();
        if let Some(child) = stat.child_stat
            && value.truthy()
        {
            value = value.get(child).clone();
        }
        if let Some(text) = scalar_string(&value) {
            nodes.push(stat_node("PlayerStat", &stat_name, text));
            added.insert(stat_name);
        }
    }
    for name in EXTRA_SAVE_STATS {
        if let Some(text) = output.get(name).and_then(scalar_string) {
            nodes.push(stat_node("PlayerStat", name, text));
        }
    }
    if stats.minion.is_some() {
        let minion = output.get("Minion").and_then(Value::as_table);
        for name in MINION_DISPLAY_STATS.iter().filter_map(|s| s.stat) {
            if let Some(text) = minion.and_then(|m| m.get(name)).and_then(scalar_string) {
                nodes.push(stat_node("MinionStat", name, text));
            }
        }
    }
    nodes.push(buffs_node(calcs_output));
    nodes
}

fn buffs_node(calcs_output: Option<&Output>) -> XmlNode {
    let mut node = XmlNode::new("Buffs");
    for (attr, key) in [("buffList", "BuffList"), ("combatList", "CombatList"), ("curseList", "CurseList")] {
        node.set_attr(attr, calcs_output.and_then(|o| scalar_string(o.value(key))));
    }
    node
}

fn full_dps_skill_nodes(value: Option<&Value>) -> Vec<XmlNode> {
    let Some(skills) = value.and_then(Value::as_table) else { return Vec::new() };
    skills
        .seq
        .iter()
        .map(|skill| {
            let name = skill.get("name").to_lua_string();
            let count = skill.get("count").as_num().unwrap_or(1.0);
            let label = if count == 1.0 { name } else { format!("{}x {name}", lua_format("%g", &[Value::Num(count)]).unwrap_or_default()) };
            let trigger = skill.get("trigger").as_str().unwrap_or_default();
            let source = skill.get("source").as_str().unwrap_or(trigger);
            XmlNode::new("FullDPSSkill")
                .with_attr("stat", label)
                .with_attr("value", Value::Num(skill.get("dps").num_or(0.0) * count).to_lua_string())
                .with_attr("skillPart", skill.get("skillPart").as_str().unwrap_or_default())
                .with_attr("source", source)
        })
        .collect()
}

/// `tostring(value)` for the values a stat can hold; tables are skipped.
fn scalar_string(value: &Value) -> Option<String> {
    match value {
        Value::Num(_) | Value::Bool(_) | Value::Str(_) => Some(value.to_lua_string()),
        _ => None,
    }
}

fn stat_node(elem: &str, stat: &str, value: String) -> XmlNode {
    XmlNode::new(elem).with_attr("stat", stat).with_attr("value", value)
}

#[cfg(test)]
mod tests;
