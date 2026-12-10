//! The skills tab: socket groups of the active skill set as calculation groups.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use pob_build::skills::{GemInstance as DocGem, SkillsTab, SocketGroup as DocGroup};
use pob_calc::model::{CalcBuild, GemInstance, GroupRef, SkillsTabState, SocketGroup};
use pob_calc::setup::{process_socket_group, removed_group_key};

pub fn skills_tab(tab: &SkillsTab) -> SkillsTabState {
    let Some(set) = tab.skill_sets.get(&tab.active_skill_set_id) else { return SkillsTabState::default() };
    SkillsTabState {
        socket_group_list: set.socket_groups.iter().map(group).collect(),
        removed_socket_group_list: set
            .removed_socket_groups
            .iter()
            .map(|(key, g)| (removed_group_key(Some(&key.source), Some(&key.slot), Some(&key.skill_id)), group(g)))
            .collect(),
        display_group: None,
    }
}

/// Runs `ProcessSocketGroup` on every group, as `SkillsTab:Load` does.
pub fn process_groups(build: &CalcBuild) {
    for group in build.socket_groups() {
        process_socket_group(build, &mut group.borrow_mut());
    }
}

fn group(g: &DocGroup) -> GroupRef {
    SocketGroup::new_ref(SocketGroup {
        label: g.label.clone(),
        enabled: g.enabled,
        include_in_full_dps: g.include_in_full_dps.unwrap_or(false),
        group_count: g.group_count,
        source: g.source.clone(),
        slot: g.slot.clone(),
        set1: g.set1,
        set2: g.set2,
        main_active_skill: g.main_active_skill,
        main_active_skill_calcs: g.main_active_skill_calcs,
        gem_list: g.gem_list.iter().map(gem).collect(),
        forced_both: g.forced_both,
        ..Default::default()
    })
}

fn gem(g: &DocGem) -> Rc<RefCell<GemInstance>> {
    let data = pob_data::global();
    let lookup = |l: &Option<BTreeMap<String, Vec<(f64, f64)>>>| {
        l.as_ref().map(|m| m.iter().map(|(k, v)| (k.clone(), v.iter().map(|(i, s)| (*i as usize, *s)).collect())).collect())
    };
    Rc::new(RefCell::new(GemInstance {
        name_spec: g.name_spec.clone(),
        gem_id: g.gem_id.clone(),
        skill_id: g.skill_id.clone(),
        gem_data: g.gem_data.as_ref().and_then(|id| data.gems.get(id)),
        granted_effect: g.granted_effect.as_ref().and_then(|id| data.skills.get(id)),
        level: g.level.unwrap_or(1.0),
        quality: g.quality.unwrap_or(0.0),
        enabled: g.enabled,
        enable_global1: g.enable_global1,
        enable_global2: g.enable_global2,
        count: g.count,
        corrupted: g.corrupted,
        corrupt_level: g.corrupt_level,
        stat_set: g.stat_set.clone(),
        stat_set_calcs: g.stat_set_calcs.clone(),
        skill_part: g.skill_part,
        skill_part_calcs: g.skill_part_calcs,
        skill_stage_count: g.skill_stage_count,
        skill_stage_count_calcs: g.skill_stage_count_calcs,
        skill_mine_count: g.skill_mine_count,
        skill_mine_count_calcs: g.skill_mine_count_calcs,
        skill_minion: g.skill_minion.clone(),
        skill_minion_calcs: g.skill_minion_calcs.clone(),
        skill_minion_item_set: g.skill_minion_item_set,
        skill_minion_item_set_calcs: g.skill_minion_item_set_calcs,
        skill_minion_skill: g.skill_minion_skill,
        skill_minion_skill_calcs: g.skill_minion_skill_calcs,
        skill_minion_skill_stat_set_index_lookup: lookup(&g.skill_minion_skill_stat_set_index_lookup),
        skill_minion_skill_stat_set_index_lookup_calcs: lookup(&g.skill_minion_skill_stat_set_index_lookup_calcs),
        req_level: g.req_level,
        req_str: g.req_str,
        req_dex: g.req_dex,
        req_int: g.req_int,
        natural_max_level: g.natural_max_level,
        color: g.color.clone(),
        err_msg: g.err_msg.clone(),
        ..Default::default()
    }))
}
