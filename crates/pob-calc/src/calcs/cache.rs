//! `GlobalCache.cachedData`, `cacheSkillUUID` and `cacheData` from `Modules/Common.lua`.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use pob_tree::NodeId;

use crate::model::{Env, Mode, SkillRef};
use crate::mod_store::StoreRef;

/// `GlobalCache.cachedData[mode][uuid]`.
#[derive(Clone)]
pub struct CachedSkillData {
    pub name: String,
    pub speed: Option<f64>,
    pub hit_speed: Option<f64>,
    pub mana_cost: Option<f64>,
    pub life_cost: Option<f64>,
    pub es_cost: Option<f64>,
    pub rage_cost: Option<f64>,
    pub hit_chance: Option<f64>,
    pub accuracy_hit_chance: Option<f64>,
    pub pre_effective_crit_chance: Option<f64>,
    pub crit_chance: Option<f64>,
    pub total_dps: Option<f64>,
    pub active_skill: SkillRef,
    pub env: Rc<Env>,
}

/// `GlobalCache.cachedData[mode].radiusJewelData[nodeId]`: what a jewel's functions add
/// to a small, attribute and notable passive, shared by every Time-Lost/Timeless node.
pub struct RadiusJewelCache {
    pub hash: Option<String>,
    pub small_mod_list: StoreRef,
    pub attribute_mod_list: StoreRef,
    pub notable_mod_list: StoreRef,
}

pub type RadiusJewelData = BTreeMap<NodeId, Rc<RadiusJewelCache>>;

thread_local! {
    static CACHED_DATA: RefCell<HashMap<(Mode, String), CachedSkillData>> = RefCell::new(HashMap::new());
    static RADIUS_JEWEL_DATA: RefCell<HashMap<Mode, Rc<RadiusJewelData>>> = RefCell::new(HashMap::new());
}

pub fn radius_jewel_data(mode: Mode) -> Option<Rc<RadiusJewelData>> {
    RADIUS_JEWEL_DATA.with(|c| c.borrow().get(&mode).cloned())
}

pub fn set_radius_jewel_data(mode: Mode, data: RadiusJewelData) {
    RADIUS_JEWEL_DATA.with(|c| c.borrow_mut().insert(mode, Rc::new(data)));
}

pub fn cached_data(mode: Mode, uuid: &str) -> Option<CachedSkillData> {
    CACHED_DATA.with(|c| c.borrow().get(&(mode, uuid.to_string())).cloned())
}

/// `cacheData(uuid, env)`: records the main skill's results after `calcs.perform`.
pub fn cache_data(uuid: &str, env: &Rc<Env>) {
    let Some(skill) = env.player.main_skill() else { return };
    let output = env.player.output();
    let output = output.borrow();
    let data = CachedSkillData {
        name: skill.active_effect.granted_effect.name.clone(),
        speed: output.get("Speed"),
        hit_speed: output.get("HitSpeed"),
        mana_cost: output.get("ManaCost"),
        life_cost: output.get("LifeCost"),
        es_cost: output.get("ESCost"),
        rage_cost: output.get("RageCost"),
        hit_chance: output.get("HitChance"),
        accuracy_hit_chance: output.get("AccuracyHitChance"),
        pre_effective_crit_chance: output.get("PreEffectiveCritChance"),
        crit_chance: output.get("CritChance"),
        total_dps: output.get("TotalDPS"),
        active_skill: skill,
        env: env.clone(),
    };
    CACHED_DATA.with(|c| c.borrow_mut().insert((env.mode, uuid.to_string()), data));
}

/// `wipeGlobalCache()`.
pub fn wipe_global_cache() {
    CACHED_DATA.with(|c| c.borrow_mut().clear());
    RADIUS_JEWEL_DATA.with(|c| c.borrow_mut().clear());
}

/// `cacheSkillUUID(skill, env)`: `<name>_<SLOT>_<gem index>_<group index>_WS<set>`.
pub fn cache_skill_uuid(skill: &SkillRef, env: &Env) -> String {
    let name: String = skill.active_effect.granted_effect.name.split_whitespace().collect();
    let group = skill.socket_group.as_ref();
    let slot: String = group
        .and_then(|g| g.borrow().slot.as_ref().map(|s| s.to_uppercase()))
        .unwrap_or_else(|| "NO_SLOT".into())
        .split_whitespace()
        .collect();
    let gem_index = match (group, skill.active_effect.src_instance.as_ref()) {
        (Some(group), Some(src)) => group.borrow().gem_list.iter().position(|g| Rc::ptr_eq(g, src)).map_or(1, |i| i + 1),
        _ => 1,
    };
    let group_index = group.and_then(|g| env.build.skills_tab.borrow().index_of(g)).unwrap_or(1);
    let weapon_set = group.and_then(|g| g.borrow().using_skill_set).unwrap_or(env.weapon_set.get());
    format!("{name}_{slot}_{gem_index}_{group_index}_WS{weapon_set}")
}
