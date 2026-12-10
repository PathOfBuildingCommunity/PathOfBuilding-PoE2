//! Official tree URL encoding/decoding and poeplanner link import.

use super::PassiveSpec;
use crate::base64;
use crate::node::NodeId;

const CLUSTER_ID_OFFSET: NodeId = 65536;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Endian {
    Big,
    Little,
}

impl PassiveSpec {
    /// `PassiveSpec:EncodeURL`: the official skill tree link format (version 6).
    pub fn encode_url(&self, prefix: &str) -> String {
        let secondary = self.cur_secondary_ascend_class_id.unwrap_or(0);
        let ascend = self.cur_ascend_class_id.unwrap_or(0);
        let mut nodes = Vec::new();
        let mut clusters = Vec::new();
        let mut masteries = Vec::new();
        let (mut node_count, mut cluster_count, mut mastery_count) = (0u32, 0u32, 0u32);
        for &id in &self.alloc_nodes {
            let node = &self.nodes[&id];
            if !node.node_type().is_start() && id < CLUSTER_ID_OFFSET && node_count < 255 {
                nodes.extend(u16_be(id));
                node_count += 1;
                if let Some(&effect) = self.mastery_selections.get(&id) {
                    masteries.extend(u16_be(effect));
                    masteries.extend(u16_be(id));
                    mastery_count += 1;
                }
            } else if id >= CLUSTER_ID_OFFSET {
                clusters.extend(u16_be(id - CLUSTER_ID_OFFSET));
                cluster_count += 1;
            }
        }
        let mut bytes = vec![0, 0, 0, 6, self.cur_class_id.unwrap_or(0) as u8, ((secondary << 2) | ascend) as u8, node_count as u8];
        bytes.extend(nodes);
        bytes.push(cluster_count as u8);
        bytes.extend(clusters);
        bytes.push(mastery_count as u8);
        bytes.extend(masteries);
        format!("{prefix}{}", base64::encode(&bytes).replace('+', "-").replace('/', "_"))
    }

    /// `PassiveSpec:DecodeURL`: replaces the allocation with an official tree link's.
    /// Like the Lua, does not rebuild paths after allocating the decoded nodes.
    pub fn decode_url(&mut self, url: &str) -> Result<(), String> {
        let b = decode_link(url);
        if b.len() < 6 {
            return Err("Invalid tree link (unrecognised format)".into());
        }
        let ver = u32::from_be_bytes([b[0], b[1], b[2], b[3]]);
        if ver > 6 {
            return Err(format!("Invalid tree link (unknown version number '{ver}')"));
        }
        let class_id = u32::from(b[4]);
        let ascendancy_ids = if ver >= 4 { b[5] } else { 0 };
        if self.tree.class(class_id).is_none() {
            return Err(format!("Invalid tree link (bad class ID '{class_id}')"));
        }
        self.reset_nodes();
        self.select_class(class_id);
        self.select_ascend_class(usize::from(ascendancy_ids & 3));
        self.select_secondary_ascend_class(Some(usize::from((ascendancy_ids & 12) >> 2)));

        let nodes_start = if ver >= 4 { 8 } else { 7 };
        let nodes_end = if ver >= 5 { 7 + i64::from(byte(&b, 7)) * 2 } else { -1 };
        self.allocate_decoded_nodes(&lua_sub(&b, nodes_start, nodes_end), false, Endian::Big);
        if ver < 5 {
            return Ok(());
        }
        let cluster_start = nodes_end + 1;
        let cluster_end = cluster_start + i64::from(byte(&b, cluster_start)) * 2;
        self.allocate_decoded_nodes(&lua_sub(&b, cluster_start + 1, cluster_end), true, Endian::Big);
        if ver < 6 {
            return Ok(());
        }
        let mastery_start = cluster_end + 1;
        let mastery_end = mastery_start + i64::from(byte(&b, mastery_start)) * 4;
        self.allocate_mastery_effects(&lua_sub(&b, mastery_start + 1, mastery_end), Endian::Big);
        Ok(())
    }

    /// `PassiveSpec:DecodePoePlannerURL`. With `version_only`, returns the link's tree version
    /// without touching the spec.
    pub fn decode_poeplanner_url(&mut self, url: &str, version_only: bool) -> Result<Option<String>, String> {
        let b = decode_link(url);
        if b.len() < 15 {
            return Err("Invalid tree link (unrecognised format).".into());
        }
        let major = u16_le_at(&b, 4);
        let Some(minor) = poeplanner_to_ggg_minor(u16_le_at(&b, 6)) else {
            return Err("Invalid tree version found in link.".into());
        };
        if version_only {
            return Ok(Some(format!("{major}_{minor}")));
        }
        self.reset_nodes();
        self.select_class(u32::from(byte(&b, 8)));
        self.select_ascend_class(usize::from(byte(&b, 9)));

        let mut idx = 11;
        // Main nodes, cluster nodes, then ascendancy nodes, each a little-endian count and id list.
        for is_cluster in [false, true, false] {
            let end = idx + 2 + i64::from(u16_le_at(&b, idx)) * 2;
            self.allocate_decoded_nodes(&lua_sub(&b, idx + 2, end - 1), is_cluster, Endian::Little);
            idx = end;
        }
        let mastery_end = idx + 2 + i64::from(u16_le_at(&b, idx)) * 4;
        self.allocate_mastery_effects(&lua_sub(&b, idx + 2, mastery_end - 1), Endian::Little);
        Ok(None)
    }

    fn allocate_decoded_nodes(&mut self, bytes: &[u8], is_cluster: bool, endian: Endian) {
        for pair in bytes.as_chunks::<2>().0 {
            let mut id = match endian {
                Endian::Big => u32::from(pair[0]) * 256 + u32::from(pair[1]),
                Endian::Little => u32::from(pair[0]) + u32::from(pair[1]) * 256,
            };
            if is_cluster {
                id += CLUSTER_ID_OFFSET;
            }
            if let Some(node) = self.nodes.get_mut(&id) {
                node.alloc = true;
                self.alloc_nodes.insert(id);
            }
        }
    }

    fn allocate_mastery_effects(&mut self, bytes: &[u8], endian: Endian) {
        for quad in bytes.chunks(4).filter(|c| c.len() >= 2) {
            let at = |i: usize| u32::from(quad.get(i).copied().unwrap_or(0));
            let (effect_id, id) = match endian {
                Endian::Big => (at(0) * 256 + at(1), at(2) * 256 + at(3)),
                // poeplanner swaps the effect and node ids, and needs the mastery node allocated explicitly.
                Endian::Little => (at(2) + at(3) * 256, at(0) + at(1) * 256),
            };
            if endian == Endian::Little
                && let Some(node) = self.nodes.get_mut(&id) {
                    node.alloc = true;
                    self.alloc_nodes.insert(id);
                }
            let effect = self.tree.mastery_effects.get(&effect_id).cloned();
            match effect {
                Some(effect) if self.alloc_nodes.contains(&id) => {
                    self.set_mastery_effect(id, effect.sd);
                    self.mastery_selections.insert(id, effect_id);
                    self.count_mastery_type(id);
                }
                _ => {
                    self.alloc_nodes.remove(&id);
                    if let Some(node) = self.nodes.get_mut(&id) {
                        node.alloc = false;
                    }
                }
            }
        }
    }
}

/// Strips everything up to the last `/` and undoes the URL-safe base64 substitutions.
fn decode_link(url: &str) -> Vec<u8> {
    let tail = pob_lua_pattern::replace(url, "^.+/", "");
    base64::decode(&tail.replace('-', "+").replace('_', "/"))
}

fn u16_be(v: u32) -> [u8; 2] {
    [(v / 256) as u8, (v % 256) as u8]
}

/// `b:byte(i)` with a 1-based index; missing bytes read as 0.
fn byte(b: &[u8], i: i64) -> u8 {
    usize::try_from(i - 1).ok().and_then(|i| b.get(i)).copied().unwrap_or(0)
}

fn u16_le_at(b: &[u8], i: i64) -> u32 {
    u32::from(byte(b, i)) + u32::from(byte(b, i + 1)) * 256
}

/// `string.sub(b, i, j)` with Lua's 1-based, end-inclusive, negative-from-end semantics.
fn lua_sub(b: &[u8], i: i64, j: i64) -> Vec<u8> {
    let len = b.len() as i64;
    let norm = |k: i64| if k < 0 { (len + k + 1).max(0) } else { k };
    let start = norm(i).max(1);
    let end = norm(j).min(len);
    if start > end {
        return Vec::new();
    }
    b[(start - 1) as usize..end as usize].to_vec()
}

/// Limited to the poeplanner tree versions PoB knows.
fn poeplanner_to_ggg_minor(minor: u32) -> Option<u32> {
    Some(match minor {
        31 => 24,
        29 => 23,
        27 => 22,
        26 => 21,
        25 => 20,
        24 => 19,
        23 => 18,
        _ => return None,
    })
}
