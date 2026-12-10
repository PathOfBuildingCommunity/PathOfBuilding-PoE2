//! `refreshJewelStatCache` and the first-pass use of the cache: Time-Lost and Timeless
//! jewels add the same mods to every small, attribute or notable passive in radius, so
//! what they add is computed once per mode on stand-in nodes and copied.

use std::collections::BTreeMap;
use std::rc::Rc;

use pob_tree::{NodeType, SpecNode};

use super::{JewelNode, run_radius_jewel_func};
use crate::calcs::{RadiusJewelCache, radius_jewel_data, set_radius_jewel_data};
use crate::model::Env;
use crate::mod_store::{ModStore, StoreRef};

/// `refreshJewelStatCache(env)`: runs every radius jewel's function on the stand-in nodes.
/// Jewels sharing a socket share one entry, so its lists collect all their functions.
/// The runs also write into each jewel's `data`, as in the Lua.
pub fn refresh_jewel_stat_cache(env: &Env) {
    let normal = JewelNode::stand_in(NodeType::Normal, false);
    let attribute = JewelNode::stand_in(NodeType::Normal, true);
    let notable = JewelNode::stand_in(NodeType::Notable, false);
    let mut cache: BTreeMap<_, Rc<RadiusJewelCache>> = BTreeMap::new();
    for rad in env.radius_jewel_list.borrow().iter() {
        let entry = cache.entry(rad.node_id).or_insert_with(|| {
            Rc::new(RadiusJewelCache {
                hash: rad.jewel_hash.clone(),
                small_mod_list: ModStore::new_list(None),
                attribute_mod_list: ModStore::new_list(None),
                notable_mod_list: ModStore::new_list(None),
            })
        });
        run_radius_jewel_func(rad, Some(normal), &entry.small_mod_list);
        run_radius_jewel_func(rad, Some(attribute), &entry.attribute_mod_list);
        run_radius_jewel_func(rad, Some(notable), &entry.notable_mod_list);
    }
    set_radius_jewel_data(env.mode, cache);
}

/// The Time-Lost/Timeless branch of the first radius jewel pass for the jewel in
/// `socket`: refreshes a missing or stale cache, then copies the cached mods for the
/// node's kind.
///
/// The entry is looked up before refreshing and that lookup is what gets copied, as in
/// the Lua: a missing entry copies nothing and a stale one copies its old mods.
pub fn copy_cached_stats(env: &Env, socket: pob_tree::NodeId, jewel_hash: Option<&String>, node: &SpecNode, out: &StoreRef) {
    let cache = radius_jewel_data(env.mode).and_then(|data| data.get(&socket).cloned());
    if cache.as_ref().is_none_or(|c| c.hash.as_ref() != jewel_hash) {
        refresh_jewel_stat_cache(env);
    }
    let Some(cache) = cache else { return };
    let list = match (node.node_type(), node.base.is_attribute) {
        (NodeType::Normal, true) => &cache.attribute_mod_list,
        (NodeType::Normal, false) => &cache.small_mod_list,
        (NodeType::Notable, _) => &cache.notable_mod_list,
        _ => return,
    };
    out.copy_list(&list.mods());
}
