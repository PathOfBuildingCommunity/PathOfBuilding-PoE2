//! Jewel radii (`data.jewelRadius` via `data.setJewelRadiiGlobally`) and the per-socket
//! node sets computed by `PassiveTree`.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, bail};
use pob_core::Table;
use pob_data::GameData;

use crate::node::{NodeId, TreeNode};

#[derive(Clone, Debug, PartialEq)]
pub struct JewelRadius {
    pub inner: f64,
    pub outer: f64,
    pub inner_squared: f64,
    pub outer_squared: f64,
    pub label: String,
    pub col: String,
    /// Only reachable through Time-Lost radius upgrades.
    pub increased: bool,
}

/// The radius table active for one tree version.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct JewelRadii {
    /// Lua index `i` is `radii[i - 1]`.
    pub radii: Vec<JewelRadius>,
    pub max_radius: f64,
    /// `data.nonUniqueTimeLostJewelRadiusUpgrades`: upgrade percentage -> base index -> upgraded index.
    pub time_lost_upgrades: BTreeMap<u32, BTreeMap<usize, usize>>,
}

impl JewelRadii {
    /// `data.setJewelRadiiGlobally(treeVersion)` using the game data constants.
    pub fn for_version(data: &GameData, tree_version: &str) -> Result<Self> {
        let radii = data.constant("jewelRadii").as_table().context("constants.jewelRadii missing")?;
        let multiplier = data
            .misc
            .get("gameConstants")
            .and_then(|g| g.get("PassiveTreeJewelDistanceMultiplier").as_num())
            .context("gameConstants.PassiveTreeJewelDistanceMultiplier missing")?;
        let upgrades = data.constant("nonUniqueTimeLostJewelRadiusUpgrades").as_table().cloned().unwrap_or_default();
        Self::from_tables(radii, multiplier, &upgrades, tree_version)
    }

    pub fn from_tables(jewel_radii: &Table, multiplier: f64, upgrades: &Table, tree_version: &str) -> Result<Self> {
        let Some(target) = parse_version(tree_version) else { bail!("bad tree version {tree_version}") };
        let best = jewel_radii
            .map
            .keys()
            .filter_map(|k| parse_version(k).map(|v| (v, k)))
            .filter(|(v, _)| *v <= target)
            .max_by_key(|(v, _)| *v)
            .map(|(_, k)| k)
            .with_context(|| format!("no jewel radii for tree version {tree_version}"))?;
        let list = jewel_radii.map[best].as_table().context("jewel radius list")?;

        let mut radii = Vec::new();
        let mut max_radius = 0.0;
        for entry in &list.seq {
            let inner = entry.get("inner").num_or(0.0);
            let outer = entry.get("outer").num_or(0.0);
            radii.push(JewelRadius {
                inner,
                outer,
                outer_squared: outer * outer * multiplier * multiplier,
                inner_squared: inner * inner * multiplier * multiplier,
                label: entry.get("label").as_str().unwrap_or_default().to_string(),
                col: entry.get("col").as_str().unwrap_or_default().to_string(),
                increased: entry.get("increased").truthy(),
            });
            // Lua compares the unscaled outer radius against the scaled maximum.
            if outer > max_radius {
                max_radius = outer * multiplier;
            }
        }
        Ok(Self { radii, max_radius, time_lost_upgrades: parse_upgrades(upgrades) })
    }

    /// `data.resolveTimeLostRadiusIndex(baseIndex, upgradePct)`.
    pub fn resolve_time_lost_radius_index(&self, base_index: Option<usize>, upgrade_pct: f64) -> Option<usize> {
        let base = base_index?;
        if upgrade_pct <= 0.0 {
            return Some(base);
        }
        let best = self
            .time_lost_upgrades
            .iter()
            .filter(|(pct, map)| f64::from(**pct) <= upgrade_pct && map.contains_key(&base))
            .map(|(pct, _)| *pct)
            .max();
        Some(best.map_or(base, |pct| self.time_lost_upgrades[&pct][&base]))
    }
}

fn parse_version(v: &str) -> Option<(u32, u32)> {
    let (major, minor) = v.split_once('_')?;
    Some((major.parse().ok()?, minor.parse().ok()?))
}

fn parse_upgrades(t: &Table) -> BTreeMap<u32, BTreeMap<usize, usize>> {
    let mut out = BTreeMap::new();
    for (pct, map) in &t.map {
        let Ok(pct) = pct.parse::<u32>() else { continue };
        let Some(map) = map.as_table() else { continue };
        let mut entry = BTreeMap::new();
        for (i, v) in map.seq.iter().enumerate() {
            if let Some(n) = v.as_num() {
                entry.insert(i + 1, n as usize);
            }
        }
        for (k, v) in &map.map {
            if let (Ok(k), Some(n)) = (k.parse::<usize>(), v.as_num()) {
                entry.insert(k, n as usize);
            }
        }
        out.insert(pct, entry);
    }
    out
}

/// Which candidate nodes count towards a radius around a centre node.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum RadiusFilter {
    /// Jewel sockets skip masteries.
    Socket,
    /// Keystones (Lua tests misspelled `OnlyImage`/`isSocket` fields, so nothing extra is skipped).
    Keystone,
}

/// Nodes within each radius of `centre`, as computed for sockets and keystones in `PassiveTree`.
pub(crate) fn nodes_in_radius<'a>(
    centre: &TreeNode,
    nodes: impl Iterator<Item = &'a TreeNode>,
    group_is_proxy: impl Fn(usize) -> bool,
    radii: &JewelRadii,
    filter: RadiusFilter,
) -> Vec<BTreeSet<NodeId>> {
    let mut out = vec![BTreeSet::new(); radii.radii.len()];
    let (Some(cx), Some(cy)) = (centre.x, centre.y) else { return out };
    let (min_x, max_x) = (cx - radii.max_radius, cx + radii.max_radius);
    let (min_y, max_y) = (cy - radii.max_radius, cy + radii.max_radius);
    for node in nodes {
        let (Some(x), Some(y)) = (node.x, node.y) else { continue };
        if x < min_x || x > max_x || y < min_y || y > max_y {
            continue;
        }
        let Some(group) = node.group else { continue };
        if node.id == centre.id || node.is_blighted || node.is_proxy || group_is_proxy(group) {
            continue;
        }
        if filter == RadiusFilter::Socket && node.is_mastery {
            continue;
        }
        let (vx, vy) = (x - cx, y - cy);
        let dist_squared = vx * vx + vy * vy;
        for (i, r) in radii.radii.iter().enumerate() {
            if dist_squared <= r.outer_squared && r.inner_squared <= dist_squared {
                out[i].insert(node.id);
            }
        }
    }
    out
}
