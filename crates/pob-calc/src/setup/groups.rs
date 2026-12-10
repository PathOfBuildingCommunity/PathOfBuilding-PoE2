//! MAIN-mode upkeep of the generated socket groups (default attacks, item and tree
//! skills, explosions and thorns) in `calcs.initEnv`.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashSet};
use std::rc::Rc;

use pob_core::{ModFlag, ModType};

use super::process::{granted_skill_level, normalized_skill_level, process_socket_group};
use crate::model::env::ExplodeSource;
use crate::model::{Env, GemExplodeSource, GemInstance, GemRef, GrantedSkill, GroupRef, ItemRef, Override, SocketGroup, TableExt};
use crate::mod_store::StoreRef;

const DEFAULT_ATTACK_SLOTS: [(&str, &str); 2] = [("Weapon 1", "Weapon 2"), ("Weapon 1 Swap", "Weapon 2 Swap")];
const THORNS_STATS: [&str; 10] =
    ["PhysicalMin", "PhysicalMax", "FireMin", "FireMax", "ColdMin", "ColdMax", "LightningMin", "LightningMax", "ChaosMin", "ChaosMax"];

/// Group identity for the Lua tables keyed by group.
fn key(group: &GroupRef) -> *const RefCell<SocketGroup> {
    Rc::as_ptr(group)
}

/// Adds default attacks to `env.grantedSkills`, then creates, updates and removes the
/// generated socket groups. Returns the override to restart `initEnv` with when the
/// main group or its weapon set changed.
pub fn sync_granted_skill_groups(env: &Env, over: &Override) -> Option<Override> {
    add_default_attacks(env);
    let build = &env.build;
    let mut state = SyncState {
        marked: HashSet::new(),
        merged: HashSet::new(),
        main_group: build.socket_group(build.main_socket_group.get()),
        calcs_group: env.calcs_input().opt_num("skill_number").and_then(|i| build.socket_group(i as usize)),
        legacy_support_groups: legacy_support_groups(env),
        migrated: Vec::new(),
    };
    let granted: Vec<GrantedSkill> = env.granted_skills.borrow().clone();
    for mut skill in granted {
        sync_granted_skill(env, &mut state, &mut skill);
    }
    for group in &state.migrated {
        group.borrow_mut().slot = None;
    }
    if !env.explode_sources.borrow().is_empty() {
        sync_explode_group(env, &mut state);
    }
    sync_thorns_group(env, &mut state);
    remove_stale_groups(env, &state);

    if over.weapon_set.is_some() {
        return None;
    }
    let count = build.skills_tab.borrow().socket_group_list.len();
    let resolved = count.max(1).min(over.main_socket_group.unwrap_or(build.main_socket_group.get()));
    let resolved_group = build.socket_group(resolved);
    let resolved_set = build.socket_group_weapon_set(resolved_group.as_ref().map(|g| g.borrow()).as_deref());
    if resolved == env.main_socket_group.get() && resolved_set == env.weapon_set.get() {
        return None;
    }
    build.main_socket_group.set(resolved);
    let mut restart = over.clone();
    restart.main_socket_group = Some(resolved);
    restart.weapon_set = Some(resolved_set);
    Some(restart)
}

struct SyncState {
    marked: HashSet<*const RefCell<SocketGroup>>,
    merged: HashSet<*const RefCell<SocketGroup>>,
    main_group: Option<GroupRef>,
    calcs_group: Option<GroupRef>,
    legacy_support_groups: BTreeMap<String, Vec<GroupRef>>,
    migrated: Vec<GroupRef>,
}

fn add_default_attacks(env: &Env) {
    let data = pob_data::global();
    let items_tab = &env.build.items_tab;
    for (main_slot, off_slot) in DEFAULT_ATTACK_SLOTS {
        let main_class = melee_skill_class(items_tab.slot_item(main_slot).as_ref());
        let off_class = melee_skill_class(items_tab.slot_item(off_slot).as_ref());
        let game_ids = data.character_melee_skills.get(main_class).get(off_class);
        let Some(game_ids) = game_ids.as_table() else { continue };
        for game_id in &game_ids.seq {
            let gem = game_id
                .as_str()
                .and_then(|id| data.gems_by_game_id.get(id))
                .and_then(|variants| variants.values().next())
                .and_then(|gem_id| data.gems.get(gem_id));
            let Some(gem) = gem else { continue };
            env.granted_skills.borrow_mut().push(GrantedSkill {
                skill_id: gem.granted_effect_id.clone(),
                name_spec: Some(gem.name.clone()),
                slot_name: Some(main_slot.to_string()),
                source: Some("Default Attack".into()),
                level: granted_skill_level(gem, gem.natural_max_level, env.build.character_level, None),
                ..Default::default()
            });
        }
    }
}

/// `getCharacterMeleeSkillClass(item)`.
fn melee_skill_class(item: Option<&ItemRef>) -> &'static str {
    let Some(base) = item.and_then(|i| i.base) else { return "Unarmed" };
    if base.tags.contains("buckler") {
        return "Buckler";
    }
    if base.weapon.is_some() {
        return base.sub_type.as_deref().unwrap_or(&base.item_type);
    }
    "Unarmed"
}

fn legacy_support_groups(env: &Env) -> BTreeMap<String, Vec<GroupRef>> {
    let mut map: BTreeMap<String, Vec<GroupRef>> = BTreeMap::new();
    for group in env.build.socket_groups() {
        let g = group.borrow();
        if let (None, Some(slot)) = (&g.source, &g.slot) {
            map.entry(slot.clone()).or_default().push(group.clone());
        }
    }
    map
}

fn sync_granted_skill(env: &Env, state: &mut SyncState, skill: &mut GrantedSkill) {
    let data = pob_data::global();
    let build = &env.build;
    if skill.source_node.is_some() {
        let gem = data.gem_for_skill.get(&skill.skill_id).and_then(|id| data.gems.get(id));
        if let Some(gem) = gem {
            skill.level = granted_skill_level(gem, gem.natural_max_level, build.character_level, None);
        }
    }
    let (group, legacy_group) = find_matching_groups(env, state, skill);
    if let (Some(group), Some(legacy)) = (&group, &legacy_group) {
        let extra: Vec<GemRef> = group.borrow().gem_list.iter().skip(1).cloned().collect();
        for gem in extra {
            if !group_has_gem(&legacy.borrow(), &gem.borrow()) {
                let copy = Rc::new(RefCell::new(gem.borrow().clone()));
                legacy.borrow_mut().gem_list.push(copy);
            }
        }
        state.merged.insert(key(group));
        for slot in [&mut state.main_group, &mut state.calcs_group] {
            if slot.as_ref().is_some_and(|g| Rc::ptr_eq(g, group)) {
                *slot = Some(legacy.clone());
            }
        }
        let mut tab = build.skills_tab.borrow_mut();
        if tab.display_group.as_ref().is_some_and(|g| Rc::ptr_eq(g, group)) {
            tab.display_group = Some(legacy.clone());
        }
    }
    let mut group = legacy_group.or(group);
    if let Some(g) = &group {
        state.marked.insert(key(g));
    }
    if group.is_none() {
        group = restore_removed_group(env, state, skill);
    }
    let group = group.unwrap_or_else(|| {
        let group = SocketGroup::new_ref(SocketGroup {
            label: Some(String::new()),
            enabled: true,
            source: skill.source.clone(),
            slot: skill.slot_name.clone(),
            ..Default::default()
        });
        build.skills_tab.borrow_mut().socket_group_list.push(group.clone());
        state.marked.insert(key(&group));
        group
    });
    update_group(env, state, &group, skill);
}

fn find_matching_groups(env: &Env, state: &SyncState, skill: &GrantedSkill) -> (Option<GroupRef>, Option<GroupRef>) {
    let build = &env.build;
    let mut group = None;
    let mut legacy = None;
    let mut normalized: Option<f64> = None;
    for socket_group in build.socket_groups() {
        let g = socket_group.borrow();
        let Some(first) = g.gem_list.first() else { continue };
        let gem = first.borrow();
        if gem.skill_id.as_deref() != Some(skill.skill_id.as_str()) {
            continue;
        }
        if g.source == skill.source && g.slot == skill.slot_name {
            group = Some(socket_group.clone());
            continue;
        }
        if legacy.is_some() || state.marked.contains(&key(&socket_group)) || g.source.is_some() {
            continue;
        }
        let default_attack = skill.source.as_deref() == Some("Default Attack");
        let slot_set = skill.slot_name.as_deref().and_then(|s| build.items_tab.slot(s)).and_then(|s| s.weapon_set);
        let set_matches = !default_attack || (g.set1 && g.set2) || Some(build.socket_group_weapon_set(Some(&g))) == slot_set;
        if !set_matches {
            continue;
        }
        let effect = gem.effect();
        let mut matching_level = default_attack || gem.level == skill.level;
        if !matching_level {
            let level = *normalized.get_or_insert_with(|| {
                pob_data::global().skills.get(&skill.skill_id).map_or(skill.level, |e| normalized_skill_level(e, skill.level))
            });
            matching_level = gem.level == level;
        }
        let from_item = effect.is_some_and(crate::data_patch::from_item);
        let from_tree = effect.is_some_and(|e| e.from_tree);
        let source_matches = (skill.source_item.is_some() && from_item) || (skill.source_node.is_some() && from_tree) || (default_attack && from_item);
        if matching_level && effect.is_some() && source_matches {
            legacy = Some(socket_group.clone());
        }
    }
    (group, legacy)
}

/// `socketGroupHasGem(socketGroup, gemInstance)`.
fn group_has_gem(group: &SocketGroup, gem: &GemInstance) -> bool {
    group.gem_list.iter().any(|existing| {
        let existing = existing.borrow();
        (gem.gem_id.is_some() && existing.gem_id == gem.gem_id)
            || (gem.skill_id.is_some() && existing.skill_id == gem.skill_id)
            || (gem.gem_id.is_none() && gem.skill_id.is_none() && existing.name_spec == gem.name_spec)
    })
}

/// `getGrantedSkillGroupKey(source, slot, skillId)`: the `removedSocketGroupList` key.
pub fn removed_group_key(source: Option<&str>, slot: Option<&str>, skill_id: Option<&str>) -> String {
    format!("{}\0{}\0{}", source.unwrap_or(""), slot.unwrap_or(""), skill_id.unwrap_or(""))
}

fn restore_removed_group(env: &Env, state: &mut SyncState, skill: &GrantedSkill) -> Option<GroupRef> {
    let removed_key = removed_group_key(skill.source.as_deref(), skill.slot_name.as_deref(), Some(&skill.skill_id));
    let mut tab = env.build.skills_tab.borrow_mut();
    let group = tab.removed_socket_group_list.remove(&removed_key)?;
    let gem = GemInstance {
        skill_id: Some(skill.skill_id.clone()),
        name_spec: skill.name_spec.clone().unwrap_or_default(),
        ..Default::default()
    };
    group.borrow_mut().gem_list.insert(0, Rc::new(RefCell::new(gem)));
    tab.socket_group_list.push(group.clone());
    state.marked.insert(key(&group));
    Some(group)
}

fn update_group(env: &Env, state: &mut SyncState, group: &GroupRef, skill: &GrantedSkill) {
    let mut g = group.borrow_mut();
    g.source = skill.source.clone();
    g.slot = skill.slot_name.clone();
    g.source_item = skill.source_item.clone();
    g.source_node = skill.source_node;
    let gem = g.gem_list.first().cloned().unwrap_or_else(|| {
        Rc::new(RefCell::new(GemInstance {
            skill_id: Some(skill.skill_id.clone()),
            name_spec: skill.name_spec.clone().unwrap_or_default(),
            ..Default::default()
        }))
    });
    {
        let mut gem = gem.borrow_mut();
        gem.from_item = skill.source_item.is_some() || skill.source.as_deref() == Some("Default Attack");
        gem.from_tree = skill.source_node.is_some();
        gem.source_level = skill.source_item.as_ref().map(|_| skill.level);
        gem.skill_id = Some(skill.skill_id.clone());
        gem.gem_id = None;
        gem.level = skill.level;
        gem.quality = 0.0;
        gem.enabled = true;
        gem.count = 1.0;
        gem.corrupted = false;
        gem.corrupt_level = 0.0;
        gem.enable_global1 = true;
        gem.enable_global2 = true;
        gem.no_supports = skill.no_supports;
        gem.no_reservation = skill.no_reservation;
        gem.triggered = skill.triggered;
        gem.trigger_chance = skill.trigger_chance;
    }
    g.no_supports = skill.no_supports;
    if g.gem_list.is_empty() {
        g.gem_list.push(gem);
    } else {
        g.gem_list[0] = gem;
    }
    let legacy = skill.source_item.as_ref().and(skill.slot_name.as_ref()).and_then(|slot| state.legacy_support_groups.get(slot));
    if let Some(legacy_groups) = legacy {
        migrate_legacy_slot_supports(&mut g, legacy_groups, &mut state.migrated);
    }
    process_socket_group(&env.build, &mut g);
}

/// `migrateLegacySlotSupports(socketGroup, legacyGroups, migratedGroups)`.
fn migrate_legacy_slot_supports(group: &mut SocketGroup, legacy_groups: &[GroupRef], migrated: &mut Vec<GroupRef>) {
    for legacy in legacy_groups {
        let gems: Vec<GemRef> = legacy.borrow().gem_list.clone();
        for gem in gems {
            let is_support = gem.borrow().effect().is_some_and(|e| e.support);
            if !is_support {
                continue;
            }
            if !migrated.iter().any(|g| Rc::ptr_eq(g, legacy)) {
                migrated.push(legacy.clone());
            }
            if !group_has_gem(group, &gem.borrow()) {
                group.gem_list.push(Rc::new(RefCell::new(gem.borrow().clone())));
            }
        }
    }
}

/// The "On Kill Monster Explosion" group: one `EnemyExplode` gem per explode source,
/// in source key order (the Lua iterates a hash table here).
fn sync_explode_group(env: &Env, state: &mut SyncState) {
    let group = find_group_by_source(env, "Explode").unwrap_or_else(|| {
        let group = SocketGroup::new_ref(SocketGroup {
            label: Some("On Kill Monster Explosion".into()),
            enabled: true,
            source: Some("Explode".into()),
            no_supports: true,
            ..Default::default()
        });
        env.build.skills_tab.borrow_mut().socket_group_list.push(group.clone());
        group
    });
    let by_source: BTreeMap<String, ExplodeSource> =
        env.explode_sources.borrow().iter().map(|s| (s.key(), s.clone())).collect();
    let mut g = group.borrow_mut();
    g.explode_sources = by_source.keys().cloned().collect();
    let existing: BTreeMap<String, GemRef> = g
        .gem_list
        .iter()
        .filter_map(|gem| gem.borrow().explode_source.as_ref().map(|s| (s.key.clone(), gem.clone())))
        .collect();
    g.gem_list = by_source
        .iter()
        .map(|(key, source)| {
            existing.get(key).cloned().unwrap_or_else(|| {
                Rc::new(RefCell::new(GemInstance {
                    skill_id: Some("EnemyExplode".into()),
                    quality: 0.0,
                    enabled: true,
                    level: 1.0,
                    count: 1.0,
                    triggered: true,
                    explode_source: Some(gem_explode_source(key, source)),
                    ..Default::default()
                }))
            })
        })
        .collect();
    state.marked.insert(key(&group));
    process_socket_group(&env.build, &mut g);
}

fn gem_explode_source(key: &str, source: &ExplodeSource) -> GemExplodeSource {
    let (name, rarity) = match source {
        ExplodeSource::Item(item) => (item.name.clone(), Some(item.rarity.clone())),
        ExplodeSource::Node(node) => (node.dn().to_string(), None),
    };
    GemExplodeSource { key: key.to_string(), name, rarity }
}

fn sync_thorns_group(env: &Env, state: &mut SyncState) {
    let data = pob_data::global();
    let has_thorns = store_has_thorns_damage(&env.mod_db)
        || env.build.socket_groups().iter().any(|group| {
            let g = group.borrow();
            g.source.as_deref() != Some("Thorns")
                && g.enabled
                && g.gem_list.iter().any(|gem| {
                    let gem = gem.borrow();
                    gem.enabled && gem.skill_id.as_ref().and_then(|id| data.skills.get(id)).is_some_and(|e| e.grants_thorns_damage)
                })
        });
    let group = find_group_by_source(env, "Thorns");
    if !has_thorns {
        if let Some(group) = group {
            group.borrow_mut().gem_list.clear();
        }
        return;
    }
    let group = group.unwrap_or_else(|| {
        let group = SocketGroup::new_ref(SocketGroup {
            label: Some("Thorns".into()),
            enabled: true,
            source: Some("Thorns".into()),
            no_supports: true,
            ..Default::default()
        });
        env.build.skills_tab.borrow_mut().socket_group_list.push(group.clone());
        group
    });
    let mut g = group.borrow_mut();
    g.gem_list = vec![Rc::new(RefCell::new(GemInstance {
        skill_id: Some("ThornsPlayer".into()),
        quality: 0.0,
        enabled: true,
        level: 1.0,
        count: 1.0,
        triggered: true,
        ..Default::default()
    }))];
    state.marked.insert(key(&group));
    process_socket_group(&env.build, &mut g);
}

/// `modDBHasThornsDamage(modDB)`.
fn store_has_thorns_damage(db: &StoreRef) -> bool {
    let own = THORNS_STATS
        .iter()
        .any(|stat| db.mods_named(stat).iter().any(|m| m.ty == ModType::Base && m.flags & ModFlag::Thorns != 0));
    own || db.parent().is_some_and(|p| store_has_thorns_damage(&p))
}

fn find_group_by_source(env: &Env, source: &str) -> Option<GroupRef> {
    env.build.socket_groups().into_iter().find(|g| g.borrow().source.as_deref() == Some(source))
}

/// Removes generated groups that no longer have a source (caching customised ones), and
/// re-points the main and calcs group indices.
fn remove_stale_groups(env: &Env, state: &SyncState) {
    let build = &env.build;
    let mut tab = build.skills_tab.borrow_mut();
    let mut i = 0;
    while i < tab.socket_group_list.len() {
        let group = tab.socket_group_list[i].clone();
        let merged = state.merged.contains(&key(&group));
        let stale = merged || (group.borrow().source.is_some() && !state.marked.contains(&key(&group)));
        if !stale {
            if state.main_group.as_ref().is_some_and(|g| Rc::ptr_eq(g, &group)) {
                build.main_socket_group.set(i + 1);
            }
            if state.calcs_group.as_ref().is_some_and(|g| Rc::ptr_eq(g, &group)) {
                build.calcs_input.borrow_mut().set("skill_number", (i + 1) as f64);
            }
            i += 1;
            continue;
        }
        tab.socket_group_list.remove(i);
        let g = group.borrow();
        let source_skill = g.gem_list.first().and_then(|gem| gem.borrow().skill_id.clone());
        let cacheable = !merged && !g.gem_list.is_empty() && !matches!(g.source.as_deref(), Some("Explode" | "Thorns"));
        if cacheable {
            if let Some(cached) = cache_group_state(env, &g) {
                let removed_key = removed_group_key(g.source.as_deref(), g.slot.as_deref(), source_skill.as_deref());
                tab.removed_socket_group_list.insert(removed_key, cached);
            }
        }
        if tab.display_group.as_ref().is_some_and(|d| Rc::ptr_eq(d, &group)) {
            tab.display_group = None;
        }
    }
}

/// `cacheGrantedSkillGroupState(build, group)`: the user's customisations of a generated
/// group, or `None` when it has none.
fn cache_group_state(env: &Env, group: &SocketGroup) -> Option<GroupRef> {
    let source_slot = (group.source_item.is_some() || group.source.as_deref() == Some("Default Attack"))
        .then(|| group.slot.as_deref().and_then(|s| env.build.items_tab.slot(s)))
        .flatten();
    let has_label = group.label.as_deref().is_some_and(|l| l.chars().any(|c| !c.is_whitespace()));
    let customized = group.gem_list.len() > 1
        || has_label
        || !group.enabled
        || group.include_in_full_dps
        || group.group_count.is_some_and(|c| c != 1.0)
        || (source_slot.is_none_or(|s| s.weapon_set.is_none()) && (!group.set1 || !group.set2))
        || group.main_active_skill.is_some_and(|m| m != 1.0)
        || group.main_active_skill_calcs.is_some_and(|m| m != 1.0);
    if !customized {
        return None;
    }
    let gem_list = group
        .gem_list
        .iter()
        .skip(1)
        .map(|gem| {
            let mut support = gem.borrow().clone();
            support.display_effect = None;
            support.support_effect = None;
            Rc::new(RefCell::new(support))
        })
        .collect();
    Some(SocketGroup::new_ref(SocketGroup {
        label: group.label.clone(),
        enabled: group.enabled,
        include_in_full_dps: group.include_in_full_dps,
        group_count: group.group_count,
        set1: group.set1,
        set2: group.set2,
        main_active_skill: group.main_active_skill,
        main_active_skill_calcs: group.main_active_skill_calcs,
        gem_list,
        ..Default::default()
    }))
}
