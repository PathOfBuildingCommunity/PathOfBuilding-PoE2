//! Port of `Modules/CalcSetup.lua`: `calcs.initEnv` and its helpers.

mod groups;
mod items;
pub mod mod_db;
pub mod nodes;
mod process;
pub mod radius_jewels;
mod skills;
mod supports;

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

use pob_core::{Mod, ModType, Value};
use pob_tree::spec::{GrantedPassive, GrantedSlotOverride, JewelData, JewelItem, PassiveSpec};
use pob_tree::{NodeId, NodeType, SpecNode};

pub use groups::removed_group_key;
pub use items::{WeaponFlagState, corrupted_jewel_effect, jewel_valid_for_socket};
pub use nodes::{build_mod_list_for_node, build_mod_list_for_node_list};
pub use process::{granted_skill_level, process_socket_group};
pub use skills::unarmed_weapon_data;

use crate::model::env::{MoteCount, PerformState};
use crate::model::{Actor, ActorKind, CalcBuild, CalcItem, Env, InitEnv, Mode, Override, SkillRef, SpecEnv, TableExt};
use crate::mod_store::{ModStore, StoreRef};
use items::ItemPass;

/// `calcs.initEnv(build, mode, override, specEnv)`.
///
/// `specEnv` contributes only its cached base databases: the environment is always built
/// from scratch. `reinit_env` is the path that reuses one.
pub fn init_env(build: &Rc<CalcBuild>, mode: Mode, over: Override, spec_env: Option<&SpecEnv>) -> InitEnv {
    let env = new_env(build, mode, over);
    let (cached_player_db, cached_enemy_db, cached_minion_db) = init_base_mod_dbs(&env, spec_env);
    let over = env.over.borrow().clone();
    match populate(&env, &over, false) {
        Some(restart) => init_env(build, mode, restart, spec_env),
        None => InitEnv { env, cached_player_db, cached_enemy_db, cached_minion_db },
    }
}

/// `calcs.initEnv(build, mode, override, specEnv)` with `specEnv.env` and every `accelerate`
/// flag, as `calcs.calcFullDPS` calls it between skills: `env` is repopulated in place and
/// keeps its node allocation, items, requirements, skills and weapon set environments.
pub fn reinit_env(env: &Env, over: &Override, spec_env: &SpecEnv) {
    wipe_env(env);
    init_base_mod_dbs(env, Some(spec_env));
    if let Some(restart) = populate(env, over, true) {
        reinit_env(env, &restart, spec_env);
    }
}

/// `wipeEnv(env, accelerate)` with `accelerate.everything`: only the databases are emptied.
fn wipe_env(env: &Env) {
    let minion_db = env.minion().map(|m| m.mod_db());
    for db in [Some(&env.mod_db), Some(&env.enemy_db), minion_db.as_ref()].into_iter().flatten() {
        db.clear();
        db.conditions.borrow_mut().clear();
        db.multipliers.borrow_mut().clear();
    }
}

fn new_env(build: &Rc<CalcBuild>, mode: Mode, over: Override) -> Env {
    let spec = over.spec.clone().unwrap_or_else(|| build.spec.clone());
    let class_id = spec.borrow().cur_class_id.unwrap_or(0);
    let mod_db = ModStore::new_db(None);
    let enemy_db = ModStore::new_db(None);
    let enemy_level = build
        .config
        .enemy_level
        .unwrap_or_else(|| pob_data::global().misc_num("MaxEnemyLevel").min(build.character_level));
    let player = Actor::new(ActorKind::Player, mod_db.clone(), build.character_level);
    let enemy = Actor::new(ActorKind::Enemy, enemy_db.clone(), enemy_level);
    player.set_enemy(&enemy);
    enemy.set_enemy(&player);
    enemy.set_player(&player);
    player.set_player(&player);
    let (buffs, combat, effective) = buff_mode(build, mode);
    Env {
        build: build.clone(),
        mode,
        build_breakdown: Cell::new(matches!(mode, Mode::Main | Mode::Calcs)),
        spec,
        over: RefCell::new(over),
        class_id,
        mod_db,
        enemy_db,
        item_mod_db: ModStore::new_db(None),
        enemy_level,
        player,
        enemy,
        minion: RefCell::default(),
        party_members: RefCell::default(),
        mode_buffs: Cell::new(buffs),
        mode_combat: Cell::new(combat),
        mode_effective: Cell::new(effective),
        main_socket_group: Cell::new(1),
        weapon_set: Cell::new(1),
        output_revision: build.output_revision,
        use_alt_gem_quality_stats: Cell::new(false),
        requirements_table_items: RefCell::default(),
        requirements_table_gems: RefCell::default(),
        requirements_table: RefCell::default(),
        radius_jewel_list: RefCell::default(),
        extra_radius_node_list: RefCell::default(),
        alloc_nodes: RefCell::default(),
        granted_passives: RefCell::default(),
        node_granted_skills: RefCell::default(),
        node_final_mod_lists: RefCell::default(),
        jewel_radius_data: RefCell::default(),
        granted_skills: RefCell::default(),
        granted_skills_nodes: RefCell::default(),
        granted_skills_items: RefCell::default(),
        explode_sources: RefCell::default(),
        item_warnings: RefCell::default(),
        item_string_conditions: RefCell::default(),
        flasks: RefCell::default(),
        charms: RefCell::default(),
        item_slot_index: RefCell::default(),
        talisman_mod_list: RefCell::default(),
        the_iron_mass: RefCell::default(),
        weapon_mod_list1: RefCell::default(),
        cross_linked_support_groups: RefCell::default(),
        aux_skill_list: RefCell::default(),
        source_gem_property_info: RefCell::default(),
        support_effects: RefCell::default(),
        virtuous_mote_skill_count: Cell::new(MoteCount::default()),
        weapon_set_envs: RefCell::default(),
        weapon_set_validation_skill_list: RefCell::default(),
        limited_skills: RefCell::default(),
        trigger_source_cache: RefCell::default(),
        perform: RefCell::new(PerformState::default()),
        used: RefCell::default(),
        extra: RefCell::default(),
    }
}

/// `(mode_buffs, mode_combat, mode_effective)` for the buff mode.
fn buff_mode(build: &CalcBuild, mode: Mode) -> (bool, bool, bool) {
    let input = build.calcs_input.borrow();
    let buff_mode = if mode == Mode::Calcs { input.opt_str("misc_buffMode").unwrap_or("") } else { "EFFECTIVE" };
    match buff_mode {
        "EFFECTIVE" => (true, true, true),
        "COMBAT" => (true, true, false),
        "BUFFED" => (true, false, false),
        _ => (false, false, false),
    }
}

type CachedDbs = (Option<StoreRef>, Option<StoreRef>, Option<StoreRef>);

/// The base player and enemy databases (or the cached copies from `specEnv`), as parents.
fn init_base_mod_dbs(env: &Env, spec_env: Option<&SpecEnv>) -> CachedDbs {
    if let Some(cached) = spec_env.and_then(|s| s.cached_player_db.clone()) {
        env.mod_db.set_parent(Some(cached.clone()));
        let enemy = spec_env.and_then(|s| s.cached_enemy_db.clone());
        env.enemy_db.set_parent(enemy.clone());
        let minion = spec_env.and_then(|s| s.cached_minion_db.clone());
        if let (Some(db), Some(actor)) = (&minion, env.minion()) {
            actor.mod_db().set_parent(Some(db.clone()));
        }
        return (Some(cached), enemy, minion);
    }
    let class = env.spec.borrow().tree.classes.get(&env.class_id).map(|c| (c.base_str, c.base_dex, c.base_int)).unwrap_or_default();
    mod_db::add_player_base_mods(env, &env.mod_db, class);
    mod_db::add_enemy_base_mods(env, &env.enemy_db);
    env.mod_db.add_list(&env.build.config.mod_list.mods());
    env.enemy_db.add_list(&env.build.config.enemy_mod_list.mods());
    env.enemy_db.add_list(&env.build.party_enemy_mod_list.mods());
    spec_copy(env)
}

/// `specCopy(env)`: copies of the player, enemy and minion databases.
pub fn spec_copy(env: &Env) -> CachedDbs {
    let copy = |db: &StoreRef| {
        let out = ModStore::new_db(None);
        out.add_db(db);
        *out.conditions.borrow_mut() = db.conditions.borrow().clone();
        *out.multipliers.borrow_mut() = db.multipliers.borrow().clone();
        out
    };
    let minion = env.minion().map(|m| copy(&m.mod_db()));
    (Some(copy(&env.mod_db)), Some(copy(&env.enemy_db)), minion)
}

/// `mergeDB(srcDB, modDB)`.
pub fn merge_db(target: &StoreRef, source: &StoreRef) {
    target.add_db(source);
    target.conditions.borrow_mut().extend(source.conditions.borrow().iter().map(|(k, v)| (k.clone(), *v)));
    target.multipliers.borrow_mut().extend(source.multipliers.borrow().iter().map(|(k, v)| (k.clone(), *v)));
}

/// Everything after the base databases. A `reused` environment keeps its node allocation,
/// items and skills. Returns the override to restart with when `initEnv` would call itself
/// again.
fn populate(env: &Env, over: &Override, reused: bool) -> Option<Override> {
    for flag in &over.conditions {
        env.mod_db.set_condition(flag.clone(), true);
    }
    select_main_socket_group(env, over);
    // An override's added and removed nodes only adjust the counts when the allocation is rebuilt.
    let counts = if reused { AllocCounts::of_spec(&env.spec.borrow()) } else { set_alloc_nodes(env, over) };

    let nodes_mods_list = build_mod_list_for_node_list(env, &env.alloc_nodes.borrow().clone(), true, true);
    env.use_alt_gem_quality_stats.set(nodes_mods_list.flag(None, &["GemlingQuality"]));
    let can_use_bonded = nodes_mods_list.flag(None, &["CanUseBonded"]);
    counts.add_multipliers(&env.mod_db);
    env.mod_db.add_mod(Mod::new(format!("Condition:WeaponSet{}", env.weapon_set.get()), ModType::Flag, true).with_source("Weapon Set"));
    let flag = |name: &str| nodes_mods_list.flag(None, &[name]) || env.mod_db.flag(None, &[name]);
    let weapon_flags = WeaponFlagState {
        giants_blood: flag("GiantsBlood"),
        instruments_of_power: flag("InstrumentsOfPower"),
        lord_of_the_wilds: flag("LordOfTheWilds"),
        arcane_archery: flag("ArcaneArchery"),
    };
    if env.mode == Mode::Main {
        *env.build.items_tab.last_weapon_flag_state.borrow_mut() = Some(weapon_flags);
    }

    if !reused {
        add_item_granted_passives(env, over, &nodes_mods_list);
        let pass = ItemPass { nodes_mods_list: &nodes_mods_list, can_use_bonded, weapon_flags };
        let augment_counts = items::merge_items(env, &pass);
        items::warn_augment_limits(env, &augment_counts);
    }
    merge_db(&env.mod_db, &env.item_mod_db);
    if !reused {
        add_mod_granted_passives(env, over);
    }
    add_granted_ascendancy_nodes(env, over);
    let tree_mods = build_mod_list_for_node_list(env, &env.alloc_nodes.borrow().clone(), true, false);
    env.mod_db.add_list(&tree_mods.mods());

    if over.extra_jewel_funcs.is_none() {
        let funcs = ModStore::new_list(None);
        for row in env.mod_db.tabulate(Some(ModType::List), None, &["ExtraJewelFunc"]) {
            funcs.add_mod(row.m.clone());
        }
        let restart = !funcs.is_empty();
        env.over.borrow_mut().extra_jewel_funcs = Some(funcs.clone());
        if restart {
            let mut next = over.clone();
            next.extra_jewel_funcs = Some(funcs);
            return Some(next);
        }
    }
    add_bonus_effect_mods(env, "Weapon 2", "Quiver", "EffectOfBonusesFromQuiver", Some(2), can_use_bonded);
    add_bonus_effect_mods(env, "Amulet", "Amulet", "EffectOfBonusesFromAmulet", None, can_use_bonded);
    collect_granted_skills(env);

    let mut motes = MoteCount::default();
    if reused {
        motes = env.virtuous_mote_skill_count.get();
        skills::refresh_skill_data(env);
    } else if let Some(restart) = setup_skills(env, over, &mut motes) {
        return Some(restart);
    }
    env.virtuous_mote_skill_count.set(motes);
    env.mod_db.set_multiplier("StrengthMoteSkillCount", motes.str_count);
    env.mod_db.set_multiplier("DexterityMoteSkillCount", motes.dex_count);
    env.mod_db.set_multiplier("IntelligenceMoteSkillCount", motes.int_count);
    count_support_gem_colours(env);
    None
}

fn select_main_socket_group(env: &Env, over: &Override) {
    let build = &env.build;
    let count = build.skills_tab.borrow().socket_group_list.len().max(1);
    if env.mode == Mode::Calcs {
        let input = build.calcs_input.borrow().opt_num("skill_number").map_or(1, |n| n as usize);
        let index = count.min(over.main_socket_group.unwrap_or(input));
        env.main_socket_group.set(index);
        if over.main_socket_group.is_none() {
            build.calcs_input.borrow_mut().set("skill_number", index as f64);
        }
    } else {
        let index = count.min(over.main_socket_group.unwrap_or(build.main_socket_group.get()));
        env.main_socket_group.set(index);
        if over.main_socket_group.is_none() {
            build.main_socket_group.set(index);
        }
    }
    let main_group = build.socket_group(env.main_socket_group.get());
    let weapon_set = over.weapon_set.unwrap_or_else(|| build.socket_group_weapon_set(main_group.as_ref().map(|g| g.borrow()).as_deref()));
    env.weapon_set.set(weapon_set);
}

/// Allocation counts for the `Multiplier:Allocated*` mods.
struct AllocCounts {
    notable: i64,
    smith_body_armour: i64,
    mastery: i64,
    mastery_type: i64,
    mastery_types: BTreeMap<String, i64>,
}

impl AllocCounts {
    fn of_spec(spec: &PassiveSpec) -> Self {
        Self {
            notable: i64::from(spec.allocated_notable_count),
            smith_body_armour: i64::from(spec.allocated_smith_body_armour_node_count),
            mastery: i64::from(spec.allocated_mastery_count),
            mastery_type: i64::from(spec.allocated_mastery_type_count),
            mastery_types: spec.allocated_mastery_types.iter().map(|(k, v)| (k.clone(), i64::from(*v))).collect(),
        }
    }

    fn add_multipliers(&self, db: &StoreRef) {
        let life_mastery = self.mastery_types.get("Life Mastery").copied().unwrap_or(0);
        for (name, count) in [
            ("Multiplier:AllocatedNotable", self.notable),
            ("Multiplier:AllocatedConnectedNotable", self.smith_body_armour),
            ("Multiplier:AllocatedMastery", self.mastery),
            ("Multiplier:AllocatedMasteryType", self.mastery_type),
            ("Multiplier:AllocatedLifeMastery", life_mastery),
        ] {
            if count > 0 {
                db.add_mod(Mod::new(name, ModType::Base, count as f64));
            }
        }
    }
}

/// `env.allocNodes` from the spec and the override's added/removed nodes.
fn set_alloc_nodes(env: &Env, over: &Override) -> AllocCounts {
    let spec = env.spec.borrow();
    let mut counts = AllocCounts::of_spec(&spec);
    let mut nodes: BTreeMap<NodeId, Rc<SpecNode>> = BTreeMap::new();
    let changing = !over.add_nodes.is_empty() || !over.remove_nodes.is_empty();
    for node in &over.add_nodes {
        nodes.insert(node.id(), node.clone());
        match node.node_type() {
            NodeType::Mastery => {
                counts.mastery += 1;
                let entry = counts.mastery_types.entry(node.dn().to_string()).or_insert(0);
                if *entry == 0 {
                    counts.mastery_type += 1;
                }
                *entry += 1;
            }
            NodeType::Notable => {
                counts.notable += 1;
                if node.base.apply_to_armour {
                    counts.smith_body_armour += 1;
                }
            }
            _ => {}
        }
    }
    for id in &spec.alloc_nodes {
        let Some(node) = spec.nodes.get(id) else { continue };
        if !changing || !over.remove_nodes.contains(id) {
            nodes.insert(*id, Rc::new(node.clone()));
            continue;
        }
        match node.node_type() {
            NodeType::Mastery => {
                counts.mastery -= 1;
                let entry = counts.mastery_types.entry(node.dn().to_string()).or_insert(0);
                *entry -= 1;
                if *entry == 0 {
                    counts.mastery_type -= 1;
                }
            }
            NodeType::Notable => {
                counts.notable -= 1;
                if node.base.apply_to_armour {
                    counts.smith_body_armour -= 1;
                }
            }
            _ => {}
        }
    }
    nodes.retain(|_, node| !(node.is_granted_passive && node.is_free_allocate()));
    *env.alloc_nodes.borrow_mut() = nodes;
    counts
}

/// `addGrantedPassiveNode(env, node)`.
fn add_granted_passive_node(env: &Env, id: NodeId) {
    let Some(node) = env.spec.borrow().nodes.get(&id).cloned() else { return };
    env.alloc_nodes.borrow_mut().insert(id, Rc::new(node));
    env.granted_passives.borrow_mut().insert(id);
    env.extra_radius_node_list.borrow_mut().remove(&id);
}

fn add_item_granted_passives(env: &Env, over: &Override, nodes_mods_list: &StoreRef) {
    let alloc: BTreeSet<NodeId> = env.alloc_nodes.borrow().keys().copied().collect();
    let slot_override = GrantedSlotOverride {
        rep_slot_name: over.rep_slot_name.clone(),
        rep_item: over.rep_item.as_deref().map(|item| std::sync::Arc::new(jewel_item(item))),
    };
    let granted = {
        let spec = env.spec.borrow();
        let items = spec.ctx.items.clone();
        spec.collect_granted_passive_nodes_from_items(
            items.as_ref(),
            Some(&alloc),
            env.config_input().flag("ignoreJewelLimits"),
            &slot_override,
            nodes_mods_list.flag(None, &["AdditionalRingSlot"]),
            Some(env.weapon_set.get()),
        )
    };
    if env.mode == Mode::Main {
        env.build.spec.borrow_mut().set_granted_passive_nodes(&granted);
    }
    for id in granted {
        add_granted_passive_node(env, id);
    }
}

/// The passive spec's view of a replacement item (`override.repItem`).
fn jewel_item(item: &CalcItem) -> JewelItem {
    let mods = item.mod_lists[0].mod_list.as_deref();
    JewelItem {
        title: item.title.clone().unwrap_or_else(|| item.name.clone()),
        is_jewel: item.item_type == "Jewel",
        rarity: item.rarity.clone(),
        base_sub_type: item.base.and_then(|b| b.sub_type.clone()),
        limit: item.limit.map(|l| l as u32),
        jewel_radius_index: item.jewel_radius_index,
        jewel_data: item.jewel_data.as_ref().map(JewelData::from_table),
        has_mod_list: mods.is_some(),
        granted_passives: mods
            .unwrap_or_default()
            .iter()
            .filter(|m| m.name == "GrantedPassive")
            .filter_map(|m| GrantedPassive::from_mod_value(&m.value))
            .collect(),
        cluster_jewel: None,
    }
}

/// `GrantedPassive` mods (anointments and similar).
fn add_mod_granted_passives(env: &Env, over: &Override) {
    for value in env.mod_db.list(None, &["GrantedPassive"]) {
        let passive = match &value {
            Value::Str(name) => GrantedPassive::Name(name.clone()),
            Value::Table(t) if t.opt_str("type") == Some("SinisterJewelSockets") => {
                GrantedPassive::SinisterJewelSockets { count: t.opt_num("count").unwrap_or(0.0) as u32 }
            }
            _ => continue,
        };
        let ids = env.spec.borrow().resolve_granted_passive_nodes(&passive);
        for id in ids {
            if !over.remove_nodes.contains(&id) {
                add_granted_passive_node(env, id);
            }
        }
    }
}

/// `GrantedAscendancyNode` pairs (Forbidden Flame/Flesh): a node is allocated when both
/// sides name it and both items match the character's class.
fn add_granted_ascendancy_nodes(env: &Env, over: &Override) {
    let mut matched: HashMap<String, (Value, bool)> = HashMap::new();
    for value in env.mod_db.list(None, &["GrantedAscendancyNode"]) {
        let name = value.get("name").as_str().unwrap_or("").to_string();
        let side = value.get("side").clone();
        let pair = matched.get(&name).is_some_and(|(s, done)| *s != side && !done);
        if !pair {
            matched.insert(name, (side, false));
            continue;
        }
        if let Some(entry) = matched.get_mut(&name) {
            entry.1 = true;
        }
        let spec = env.spec.borrow();
        let Some(&id) = spec.tree.ascendancy_map.get(&name) else { continue };
        if over.remove_nodes.contains(&id) {
            continue;
        }
        let conditions = env.item_string_conditions.borrow();
        let class = spec.cur_class_name.as_str();
        let both = conditions.get("ForbiddenFlesh").map(String::as_str) == Some(class)
            && conditions.get("ForbiddenFlame").map(String::as_str) == Some(class);
        if let (true, Some(node)) = (both, spec.nodes.get(&id)) {
            env.alloc_nodes.borrow_mut().insert(id, Rc::new(node.clone()));
            env.granted_passives.borrow_mut().insert(id);
        }
    }
}

/// Quiver and amulet bonus effect: the item's mods again, scaled by the increase.
fn add_bonus_effect_mods(env: &Env, slot: &str, item_type: &str, stat: &str, slot_num: Option<usize>, can_use_bonded: bool) {
    let Some(item) = env.player.item(slot).filter(|i| i.item_type == item_type) else { return };
    let effect = env.mod_db.sum(ModType::Inc, None, &[stat]) / 100.0;
    let source = format!("Many Sources:^x88FFFF{}% {item_type} Bonus Effect", pob_core::lua_fmt::num_to_string(effect * 100.0));
    for m in item.active_mod_list(slot_num, can_use_bonded) {
        let mut copy = (**m).clone();
        copy.source = Some(source.clone());
        env.mod_db.scale_add_mod(&Rc::new(copy), effect, false);
    }
}

/// `env.grantedSkills`: tree node skills, then item skills.
fn collect_granted_skills(env: &Env) {
    let mut from_nodes = Vec::new();
    let node_skills = env.node_granted_skills.borrow();
    for id in env.alloc_nodes.borrow().keys() {
        for skill in node_skills.get(id).into_iter().flatten() {
            let mut skill = skill.clone();
            skill.source_node = Some(*id);
            from_nodes.push(skill);
        }
    }
    let mut all = from_nodes.clone();
    all.extend(env.granted_skills_items.borrow().iter().cloned());
    *env.granted_skills_nodes.borrow_mut() = from_nodes;
    *env.granted_skills.borrow_mut() = all;
}

/// Generated groups, weapon data, supports, active skills, the main skill and the skill
/// mod lists.
fn setup_skills(env: &Env, over: &Override, motes: &mut MoteCount) -> Option<Override> {
    if env.mode == Mode::Main {
        if let Some(restart) = groups::sync_granted_skill_groups(env, over) {
            return Some(restart);
        }
    }
    skills::set_weapon_data(env);
    skills::set_cross_linked_support_groups(env);
    let mut cfgs = HashMap::new();
    let mut lists = supports::SupportLists::default();
    supports::collect_supports(env, &mut cfgs, &mut lists);
    let skills_by_group = skills::create_group_skills(env, &mut cfgs, &lists, motes);
    if skills::finish_groups(env, &mut cfgs, &skills_by_group) {
        let mut next = over.clone();
        next.conditions.push("AffectedByEnergyBlade".into());
        return Some(next);
    }
    skills::ensure_main_skill(env);
    skills::build_skill_mod_lists(env);
    if !over.skip_weapon_set_contexts {
        build_weapon_set_context(env, over);
    }
    None
}

/// Rebuilds groups assigned only to the other weapon set in that set's context, and
/// swaps the two environments' skills for those groups.
fn build_weapon_set_context(env: &Env, over: &Override) {
    let other = env.build.socket_groups().iter().enumerate().find_map(|(i, group)| {
        let g = group.borrow();
        let other_set = g.enabled
            && g.using_skill_set != Some(env.weapon_set.get())
            && (g.source.as_deref() != Some("Default Attack") || g.gem_list.len() > 1 || g.include_in_full_dps);
        other_set.then(|| (g.using_skill_set.unwrap_or(1), i + 1))
    });
    let Some((other_set, main_group)) = other else { return };
    let mut context = over.clone();
    context.weapon_set = Some(other_set);
    context.main_socket_group = Some(main_group);
    context.skip_weapon_set_contexts = true;
    let mode = if env.mode == Mode::Calcs { Mode::Calcs } else { Mode::Calculator };
    let set_env = Rc::new(init_env(&env.build, mode, context, None).env);
    *env.weapon_set_validation_skill_list.borrow_mut() = Some(env.player.active_skills());
    *set_env.weapon_set_validation_skill_list.borrow_mut() = Some(set_env.player.active_skills());
    replace_weapon_set_active_skills(env, &set_env, other_set);
    replace_weapon_set_active_skills(&set_env, env, env.weapon_set.get());
    *env.weapon_set_envs.borrow_mut() = Some(BTreeMap::from([(other_set, set_env)]));
}

/// `replaceWeaponSetActiveSkills(targetEnv, sourceEnv, sourceSet)`.
fn replace_weapon_set_active_skills(target: &Env, source: &Env, source_set: u8) {
    let replacements: Vec<SkillRef> = source
        .player
        .active_skills()
        .into_iter()
        .filter(|s| s.socket_group.as_ref().is_some_and(|g| g.borrow().using_skill_set == Some(source_set)))
        .collect();
    let mut replaced: Vec<*const RefCell<crate::model::SocketGroup>> = Vec::new();
    let mut list = Vec::new();
    for skill in target.player.active_skills() {
        let Some(group) = skill.socket_group.as_ref() else {
            list.push(skill);
            continue;
        };
        let group_replacements: Vec<SkillRef> =
            replacements.iter().filter(|r| r.socket_group.as_ref().is_some_and(|g| Rc::ptr_eq(g, group))).cloned().collect();
        if group_replacements.is_empty() {
            list.push(skill);
            continue;
        }
        if !replaced.contains(&Rc::as_ptr(group)) {
            replaced.push(Rc::as_ptr(group));
            list.extend(group_replacements);
        }
    }
    *target.player.active_skill_list.borrow_mut() = list;
}

/// Support gem colour counts, their multipliers and conditions, and the requirements.
fn count_support_gem_colours(env: &Env) {
    let (mut red, mut green, mut blue) = (0.0, 0.0, 0.0);
    for group in env.build.socket_groups() {
        let g = group.borrow();
        if !g.enabled {
            continue;
        }
        let mut socketed_supports = 0;
        for gem in &g.gem_list {
            let Some(support) = gem.borrow().support_effect() else { continue };
            if support.granted_effect.hidden {
                continue;
            }
            socketed_supports += 1;
            match support.granted_effect.color {
                Some(1) => red += 1.0,
                Some(2) => green += 1.0,
                Some(3) => blue += 1.0,
                _ => {}
            }
        }
        if socketed_supports > 5 {
            let label = g.display_label.clone().or_else(|| g.label.clone()).unwrap_or_default();
            env.item_warnings.borrow_mut().entry("socketLimitWarning".into()).or_default().push(label);
        }
    }
    let db = &env.mod_db;
    for (name, count) in [("RedSupportGems", red), ("GreenSupportGems", green), ("BlueSupportGems", blue)] {
        db.set_multiplier(name, db.multiplier(name) + count);
    }
    env.requirements_table_gems.borrow_mut().push(crate::model::env::Requirement {
        source: "Support Gems".into(),
        str_req: Some(red * 5.0),
        dex_req: Some(green * 5.0),
        int_req: Some(blue * 5.0),
        ..Default::default()
    });
    let mut all = env.requirements_table_items.borrow().clone();
    all.extend(env.requirements_table_gems.borrow().iter().cloned());
    *env.requirements_table.borrow_mut() = all;
    if red > green && red > blue {
        db.set_condition("MajorityRedSocketedSupports", true);
    } else if green > red && green > blue {
        db.set_condition("MajorityGreenSocketedSupports", true);
    } else if blue > red && blue > green {
        db.set_condition("MajorityBlueSocketedSupports", true);
    }
    if red >= green && red >= blue {
        db.set_condition("MostNumerousRedSocketedSupports", true);
    } else if green >= red && green >= blue {
        db.set_condition("MostNumerousGreenSocketedSupports", true);
    } else if blue >= red && blue >= green {
        db.set_condition("MostNumerousBlueSocketedSupports", true);
    }
}
