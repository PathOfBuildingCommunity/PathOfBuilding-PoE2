//! Support gem processing of `calcs.initEnv`: group configurations, support lists,
//! gem/socket properties and best-support selection.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use pob_core::Value;

use crate::calc_tools::{effect_is_type, validate_effect_level};
use crate::model::{EffectRef, Env, GemRef, GroupRef, Mode, SkillEffect, SocketGroup};
use crate::mod_store::{ModCfg, Tabulated};

pub type GroupKey = *const RefCell<SocketGroup>;

/// `groupCfgList[slot][group]`: the group's mod configuration (which also counts the
/// gems socketed so far) and its `GemProperty` rows.
pub struct GroupCfg {
    pub cfg: ModCfg,
    pub property_mod_list: Vec<Tabulated>,
}

/// `supportLists`: support effects collected per group, and the groups of each slot
/// in socket group order.
#[derive(Default)]
pub struct SupportLists {
    pub by_group: HashMap<GroupKey, Vec<EffectRef>>,
    pub by_slot: Vec<(String, GroupRef)>,
}

impl SupportLists {
    fn ensure(&mut self, group: &GroupRef, slot: Option<&str>) {
        let key = Rc::as_ptr(group);
        if self.by_group.contains_key(&key) {
            return;
        }
        self.by_group.insert(key, Vec::new());
        if let Some(slot) = slot {
            self.by_slot.push((slot.to_string(), group.clone()));
        }
    }

    pub fn has_slot(&self, slot: &str) -> bool {
        self.by_slot.iter().any(|(s, _)| s == slot)
    }

    pub fn slot_groups<'a>(&'a self, slot: &'a str) -> impl Iterator<Item = &'a GroupRef> + 'a {
        self.by_slot.iter().filter(move |(s, _)| s == slot).map(|(_, g)| g)
    }

    pub fn list(&self, group: &GroupRef) -> Vec<EffectRef> {
        self.by_group.get(&Rc::as_ptr(group)).cloned().unwrap_or_default()
    }
}

/// `group.slot:gsub(" Swap", "")`.
pub fn group_slot_name(group: &SocketGroup) -> Option<String> {
    group.slot.as_ref().map(|s| s.replace(" Swap", ""))
}

/// `groupCfgList[slotName or "noSlot"][group]`, created on first use.
pub fn group_cfg<'a>(env: &Env, cfgs: &'a mut HashMap<GroupKey, GroupCfg>, group: &GroupRef) -> &'a mut GroupCfg {
    cfgs.entry(Rc::as_ptr(group)).or_insert_with(|| {
        let slot_name = group_slot_name(&group.borrow());
        let cfg = ModCfg::slot_name(slot_name);
        let property_mod_list = env.mod_db.tabulate(None, Some(&cfg), &["GemProperty"]);
        GroupCfg { cfg, property_mod_list }
    })
}

/// The first pass over enabled groups: collects support effects into the support lists.
pub fn collect_supports(env: &Env, cfgs: &mut HashMap<GroupKey, GroupCfg>, lists: &mut SupportLists) {
    let mut processed: Vec<GemRef> = Vec::new();
    let groups = env.build.socket_groups();
    for (i, group) in groups.iter().enumerate() {
        let using_set = env.build.socket_group_weapon_set(Some(&group.borrow()));
        group.borrow_mut().using_skill_set = Some(using_set);
        update_source_gem_level(env, group, using_set);
        if i + 1 != env.main_socket_group.get() && !group.borrow().enabled {
            continue;
        }
        let slot_name = group_slot_name(&group.borrow());
        group_cfg(env, cfgs, group);
        lists.ensure(group, slot_name.as_deref());
        if group.borrow().source.is_none() {
            add_extra_supports(env, cfgs, lists, group);
        }
        let gems: Vec<GemRef> = group.borrow().gem_list.clone();
        for (gem_index, gem) in gems.iter().enumerate() {
            if env.mode == Mode::Main {
                let mut g = gem.borrow_mut();
                g.display_effect = None;
                g.support_effect = None;
            }
            let (enabled, gem_data, granted) = {
                let g = gem.borrow();
                (g.enabled, g.gem_data, g.granted_effect)
            };
            if !enabled {
                continue;
            }
            let data = pob_data::global();
            let effects: Vec<&'static pob_data::GrantedEffect> = match gem_data {
                Some(g) => data.gem_effect(g).into_iter().chain(g.additional_granted_effects.iter().filter_map(|id| data.skills.get(id))).collect(),
                None => granted.into_iter().collect(),
            };
            for effect in effects {
                process_granted_effect(env, effect, gem, cfgs, group, gem_index + 1, &mut processed, lists);
            }
        }
    }
}

/// Granted-skill groups follow the attributes the character has (`getGrantedSkillLevel`
/// with the mod database).
fn update_source_gem_level(env: &Env, group: &GroupRef, using_set: u8) {
    let Some(source_gem) = group.borrow().gem_list.first().cloned() else { return };
    let mut gem = source_gem.borrow_mut();
    let (true, Some(source_level), Some(gem_data)) = (gem.from_item, gem.source_level, gem.gem_data) else { return };
    if using_set != env.weapon_set.get() {
        return;
    }
    let level = super::process::granted_skill_level(gem_data, source_level, env.build.character_level, Some(&env.mod_db));
    if gem.level == level {
        return;
    }
    gem.level = level;
    let Some(effect) = pob_data::global().gem_effect(gem_data) else { return };
    let req_level = effect.levels.get(&(level as u32)).map(|l| l.level_requirement);
    gem.req_level = req_level;
    let req = |multi: f64| req_level.map(|r| crate::calc_tools::gem_stat_requirement(r, multi, false));
    gem.req_str = req(gem_data.req_str);
    gem.req_dex = req(gem_data.req_dex);
    gem.req_int = req(gem_data.req_int);
}

/// `ExtraSupport` mods from the item a group is socketed in.
fn add_extra_supports(env: &Env, cfgs: &mut HashMap<GroupKey, GroupCfg>, lists: &mut SupportLists, group: &GroupRef) {
    let data = pob_data::global();
    let cfg = group_cfg(env, cfgs, group).cfg.clone();
    for value in env.mod_db.list(Some(&cfg), &["ExtraSupport"]) {
        let Some(skill_id) = value.get("skillId").as_str() else { continue };
        let mut effect = data.skills.get(skill_id);
        if effect.is_some_and(|e| !e.support) {
            effect = data.skills.get(&format!("Support{skill_id}"));
        }
        // The Lua sets `fromItem` before checking the lookup, so a missing support errors there.
        let Some(effect) = effect else { continue };
        crate::data_patch::mark_from_item(effect);
        let base_name = |name: String| data.gem_for_base_name.get(&name.to_lowercase()).cloned();
        let gem_data = base_name(effect.name.clone())
            .or_else(|| base_name(format!("{} Support", effect.name)))
            .and_then(|id| data.gems.get(&id));
        let support = SkillEffect {
            gem_data,
            is_supporting: Some(RefCell::new(Vec::new())),
            ..SkillEffect::new(effect, value.get("level").as_num().unwrap_or(0.0), 0.0)
        };
        let support = Rc::new(support);
        env.support_effects.borrow_mut().push(support.clone());
        lists.by_group.entry(Rc::as_ptr(group)).or_default().push(support);
    }
}

#[allow(clippy::too_many_arguments)]
fn process_granted_effect(
    env: &Env,
    effect: &'static pob_data::GrantedEffect,
    gem: &GemRef,
    cfgs: &mut HashMap<GroupKey, GroupCfg>,
    group: &GroupRef,
    gem_index: usize,
    processed: &mut Vec<GemRef>,
    lists: &mut SupportLists,
) {
    if !effect.support {
        return;
    }
    let (level, quality, gem_data) = {
        let g = gem.borrow();
        (g.level, g.quality, g.gem_data)
    };
    let support = Rc::new(SkillEffect {
        src_instance: Some(gem.clone()),
        gem_data,
        is_supporting: Some(RefCell::new(Vec::new())),
        ..SkillEffect::new(effect, level, quality)
    });
    env.support_effects.borrow_mut().push(support.clone());
    if env.mode == Mode::Main {
        let mut g = gem.borrow_mut();
        g.display_effect = Some(Rc::downgrade(&support));
        g.support_effect = Some(Rc::downgrade(&support));
    }
    if gem_data.is_some() {
        apply_gem_and_socket_mods(env, &support, gem, cfgs, group, gem_index, processed);
    }
    validate_effect_level(&support);
    let list = lists.by_group.entry(Rc::as_ptr(group)).or_default();
    add_best_support(&support, list, env.mode);
}

/// `applyGemMods` with the socket's (or group's) `GemProperty` rows, then `applySocketMods`
/// and the group's gem colour counts once per gem.
pub fn apply_gem_and_socket_mods(
    env: &Env,
    effect: &SkillEffect,
    gem: &GemRef,
    cfgs: &mut HashMap<GroupKey, GroupCfg>,
    group: &GroupRef,
    gem_index: usize,
    processed: &mut Vec<GemRef>,
) {
    let Some(gem_data) = gem.borrow().gem_data else { return };
    let group_cfg = group_cfg(env, cfgs, group);
    let slot_item = group_cfg.cfg.slot_name.as_ref().and_then(|s| env.player.item(s));
    let socketed = slot_item.as_ref().is_some_and(|item| gem_index <= item.item_socket_count);
    let rows = if socketed {
        let mut gem_cfg = group_cfg.cfg.deep_copy();
        gem_cfg.socket_color = None;
        gem_cfg.socket_num = Some(gem_index as f64);
        env.mod_db.tabulate(None, Some(&gem_cfg), &["GemProperty"])
    } else {
        group_cfg.property_mod_list.clone()
    };
    apply_gem_mods(effect, &rows);
    if processed.iter().any(|g| Rc::ptr_eq(g, gem)) {
        return;
    }
    processed.push(gem.clone());
    let mut socket_cfg = group_cfg.cfg.deep_copy();
    socket_cfg.skill_gem = Some(gem_data);
    socket_cfg.socket_num = Some(gem_index as f64);
    let source = slot_item.map(|i| i.name.clone()).or_else(|| group_cfg.cfg.slot_name.clone()).unwrap_or_default();
    for value in env.mod_db.list(Some(&socket_cfg), &["SocketProperty"]) {
        if let Some(m) = value.get("value").as_mod() {
            let mut m = m.clone();
            m.set_source(&source);
            env.player.mod_db().add_mod(m);
        }
    }
    let count = |current: Option<f64>, tag: &str| Some(current.unwrap_or(0.0) + if gem_data.tags.contains(tag) { 1.0 } else { 0.0 });
    let cfg = &mut group_cfg.cfg;
    cfg.intelligence_gems = count(cfg.intelligence_gems, "intelligence");
    cfg.dexterity_gems = count(cfg.dexterity_gems, "dexterity");
    cfg.strength_gems = count(cfg.strength_gems, "strength");
}

/// `applyGemMods(effect, modList)`.
fn apply_gem_mods(effect: &SkillEffect, rows: &[Tabulated]) {
    for row in rows {
        let value = &row.value;
        let mut matched = match value.get("keywordList").as_table() {
            Some(list) => list.seq.iter().all(|k| k.as_str().is_some_and(|k| effect_is_type(effect, k, true))),
            None => value.get("keyword").as_str().is_some_and(|k| effect_is_type(effect, k, true)),
        };
        if let Some(reqs) = value.get("gemRequirements").as_table() {
            for (req, min) in &reqs.map {
                let have = effect.gem_data.map_or(0.0, |g| match req.as_str() {
                    "reqStr" => g.req_str,
                    "reqDex" => g.req_dex,
                    "reqInt" => g.req_int,
                    _ => 0.0,
                });
                matched = matched && have > min.as_num().unwrap_or(0.0);
            }
        }
        if !matched {
            continue;
        }
        if let (Some(key), Some(amount)) = (value.get("key").as_str(), value.get("value").as_num()) {
            effect.add_property(key, amount);
        }
        effect.gem_property_info.borrow_mut().get_or_insert_with(Vec::new).push(row.clone());
    }
}

/// `addBestSupport(supportEffect, appliedSupportList, mode)`. A support sharing a gem
/// family replaces every entry of that family, and the scan continues past it.
pub fn add_best_support(support: &EffectRef, applied: &mut Vec<EffectRef>, mode: Mode) {
    let main = mode == Mode::Main;
    let families = family_list(support);
    let mut add = true;
    for slot in applied.iter_mut() {
        let other = slot.clone();
        if std::ptr::eq(support.granted_effect, other.granted_effect) {
            add = false;
            let better = support.level() > other.level() || (support.level() == other.level() && support.quality() > other.quality());
            if better {
                if main {
                    other.superseded.set(true);
                }
                *slot = support.clone();
            } else {
                support.superseded.set(true);
            }
            break;
        }
        let (Some(families), Some(other_families)) = (&families, family_list(&other)) else { continue };
        if families.iter().any(|f| other_families.contains(f)) {
            add = false;
            if main {
                other.superseded.set(true);
            }
            *slot = support.clone();
        }
    }
    if add {
        applied.push(support.clone());
    }
}

fn family_list(effect: &SkillEffect) -> Option<Vec<String>> {
    match &effect.granted_effect.gem_family {
        Value::Table(t) => Some(t.seq.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()),
        _ => None,
    }
}
