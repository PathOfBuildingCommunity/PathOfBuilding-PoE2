//! `charPassiveData.jewel_data`: the cluster jewel layouts the API returns with the passives,
//! kept on the spec for `BuildClusterJewelGraphs`.

use pob_tree::NodeId;
use pob_tree::spec::{ImportedJewelData, ImportedSubgraph, ImportedSubgraphGroup, ImportedSubgraphNode};
use serde_json::Value as Json;

use super::json::JsonExt;

/// The subgraphs of every jewel that has one; `None` without `jewel_data`.
pub fn jewel_data(passives: &Json) -> Option<ImportedJewelData> {
    let jewels = passives.get("jewel_data")?.as_object()?;
    let subgraphs = jewels.values().filter_map(|jewel| jewel.get("subgraph")).map(subgraph).collect();
    Some(ImportedJewelData { subgraphs })
}

fn subgraph(value: &Json) -> ImportedSubgraph {
    let groups = entries(value, "groups")
        .map(|(id, group)| {
            let nodes = group.array("nodes").iter().filter_map(node_id).collect();
            (id.clone(), ImportedSubgraphGroup { proxy: group.get("proxy").and_then(node_id), nodes })
        })
        .collect();
    let nodes = entries(value, "nodes")
        .filter_map(|(id, node)| {
            let id = id.parse::<NodeId>().ok()?;
            let group = match node.get("group")? {
                Json::String(s) => s.clone(),
                other => other.to_string(),
            };
            let orbit_index = node.num("orbitIndex").unwrap_or(0.0) as usize;
            Some((id, ImportedSubgraphNode { group, orbit_index, is_mastery: node.flag("isMastery") }))
        })
        .collect();
    ImportedSubgraph { groups, nodes }
}

fn entries<'a>(value: &'a Json, key: &str) -> impl Iterator<Item = (&'a String, &'a Json)> {
    value.get(key).and_then(Json::as_object).into_iter().flatten()
}

/// A node hash, given as a number or a string.
fn node_id(value: &Json) -> Option<NodeId> {
    match value {
        Json::Number(n) => n.as_u64().and_then(|n| NodeId::try_from(n).ok()),
        Json::String(s) => s.parse().ok(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn reads_subgraphs() {
        let passives = json!({ "jewel_data": {
            "5": { "type": "JewelPassiveTreeExpansionLarge", "subgraph": {
                "groups": { "expansion_7": { "proxy": "28650", "nodes": ["100", 101] } },
                "nodes": { "100": { "group": "expansion_7", "orbitIndex": 3 }, "101": { "group": "expansion_7", "orbitIndex": 0, "isMastery": true } },
            } },
            "6": { "type": "JewelInt" },
        } });
        let data = jewel_data(&passives).expect("jewel data");
        assert_eq!(data.subgraphs.len(), 1);
        let sub = &data.subgraphs[0];
        let group = &sub.groups["expansion_7"];
        assert_eq!((group.proxy, group.nodes.clone()), (Some(28650), vec![100, 101]));
        assert_eq!((sub.nodes[&100].orbit_index, sub.nodes[&101].is_mastery), (3, true));
        assert!(jewel_data(&json!({})).is_none());
    }
}
