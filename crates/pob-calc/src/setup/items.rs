//! The item part of `calcs.initEnv`: equipped items, radius jewels, item disablers and
//! merging item modifiers into the item database.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use pob_core::{Mod, ModType, TagType, Value};
use pob_tree::NodeId;

use super::nodes::node_mod_sum;
use crate::calc_tools;
use super::radius_jewels::resolve_jewel_func;
use crate::model::env::{ExplodeSource, JewelFunc, RadiusJewel, Requirement};
use crate::model::{CalcItem, Env, GrantedSkill, ItemRef, ItemSlot, TableExt};
use crate::mod_store::{ModRef, ModStore, StoreRef};

/// `weaponFlagState`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WeaponFlagState {
    pub giants_blood: bool,
    pub instruments_of_power: bool,
    pub lord_of_the_wilds: bool,
    pub arcane_archery: bool,
}

/// Inputs shared by the item passes.
pub struct ItemPass<'a> {
    pub nodes_mods_list: &'a StoreRef,
    pub can_use_bonded: bool,
    pub weapon_flags: WeaponFlagState,
}

/// Collects equipped items, merges their mods into `env.itemModDB`, and returns the
/// augment counts (rune name -> count).
pub fn merge_items(env: &Env, pass: &ItemPass<'_>) -> BTreeMap<String, f64> {
    let mut augment_counts: BTreeMap<String, f64> = BTreeMap::new();
    add_character_runes(env, pass, &mut augment_counts);
    let mut items = collect_slot_items(env, pass);
    apply_corrupted_jewel_scales(env);
    if !env.config_input().flag("ignoreItemDisablers") {
        apply_item_disablers(env, pass, &mut items);
    }
    let slots = env.build.items_tab.ordered_slots.clone();
    *env.item_slot_index.borrow_mut() = Vec::new();
    for slot in &slots {
        merge_slot_item(env, pass, slot, &items, &mut augment_counts);
    }
    let over = env.over.borrow();
    toggle(&env.flasks, over.toggle_flask.as_ref());
    toggle(&env.charms, over.toggle_charm.as_ref());
    augment_counts
}

/// Character rune slots (`SocketRunesOnCharacter`).
fn add_character_runes(env: &Env, pass: &ItemPass<'_>, counts: &mut BTreeMap<String, f64>) {
    if !env.mod_db.flag(None, &["SocketRunesOnCharacter"]) && !pass.nodes_mods_list.flag(None, &["SocketRunesOnCharacter"]) {
        return;
    }
    let over = env.over.borrow();
    for (slot_name, choice) in &env.build.items_tab.rune_slots {
        let rune = match (&over.rep_slot_name, &over.rep_rune) {
            (Some(rep), Some(rune)) if rep == slot_name => rune,
            _ => choice,
        };
        if rune.name != "None" {
            *counts.entry(rune.name.clone()).or_insert(0.0) += 1.0;
        }
        env.item_mod_db.add_list(&rune.mods);
    }
}

/// The first slot loop: picks the item for each slot, records granted skills, explode
/// sources and radius jewels. Returns slot name -> item for the active weapon set.
fn collect_slot_items(env: &Env, pass: &ItemPass<'_>) -> BTreeMap<String, ItemRef> {
    let mut items = BTreeMap::new();
    let mut jewel_limits: BTreeMap<String, f64> = BTreeMap::new();
    let over = env.over.borrow().clone();
    let items_tab = &env.build.items_tab;
    let weapon_set = env.weapon_set.get();
    for slot in &items_tab.ordered_slots {
        let mut slot_name = slot.slot_name.clone();
        if slot_name == "Ring 3" && !pass.nodes_mods_list.flag(None, &["AdditionalRingSlot"]) {
            continue;
        }
        let item = if over.rep_slot_name.as_deref() == Some(slot_name.as_str()) {
            over.rep_item.clone()
        } else if let (Some(node_id), Some(_)) = (slot.node_id, &over.spec) {
            env.spec.borrow().jewels.get(&node_id).and_then(|id| items_tab.item(*id as i64))
        } else {
            items_tab.item(slot.sel_item_id)
        };
        if is_wand_with_bow(env, &over, &slot_name, item.as_ref(), pass.weapon_flags) {
            continue;
        }
        if !allow_off_hand_with_replaced_weapon(&over, &slot_name, item.as_ref(), pass.weapon_flags) {
            continue;
        }
        if let Some(item) = &item {
            record_item_granted_skills(env, item, &slot_name);
            if item.base_mod_flag("CanExplode") {
                env.explode_sources.borrow_mut().push(ExplodeSource::Item(item.clone()));
            }
        }
        if slot.weapon_set.is_some_and(|s| s != weapon_set) {
            continue;
        }
        if slot.weapon_set == Some(2) && weapon_set == 2 {
            slot_name = slot_name.replace(" Swap", "");
        }
        if let Some(node_id) = slot.node_id {
            if !env.is_allocated(node_id) {
                continue;
            }
            if let Some(item) = &item {
                if !jewel_valid_for_socket(env, item, node_id) {
                    continue;
                }
                apply_adorned_multipliers(env, item);
                if !check_jewel_limit(env, item, &mut jewel_limits) {
                    continue;
                }
                add_radius_jewel(env, pass, item, node_id);
            }
        }
        if let Some(item) = item {
            items.insert(slot_name, item);
        }
    }
    items
}

/// Ignores a bow's incompatible wand in transient calculations and stale saved sets.
fn is_wand_with_bow(
    env: &Env,
    over: &crate::model::Override,
    slot_name: &str,
    item: Option<&ItemRef>,
    flags: WeaponFlagState,
) -> bool {
    if !item.is_some_and(|i| i.item_type == "Wand") || !slot_name.starts_with("Weapon 2") || flags.arcane_archery {
        return false;
    }
    let main_slot_name = slot_name.replacen("Weapon 2", "Weapon 1", 1);
    let main_item = if over.rep_slot_name.as_deref() == Some(main_slot_name.as_str()) {
        over.rep_item.clone()
    } else {
        env.build.items_tab.slot_item(&main_slot_name)
    };
    main_item.is_some_and(|i| i.item_type == "Bow")
}

/// Replacing the main hand with a two-handed weapon unequips the off hand unless a
/// keystone or quiver allows it.
fn allow_off_hand_with_replaced_weapon(
    over: &crate::model::Override,
    slot_name: &str,
    item: Option<&ItemRef>,
    flags: WeaponFlagState,
) -> bool {
    let (Some(rep_item), Some(rep_slot)) = (&over.rep_item, &over.rep_slot_name) else { return true };
    let Some(rep_type) = rep_item.base_type() else { return true };
    let two_hand = !crate::active_skill::weapon_type_info(rep_type).is_some_and(|i| i.one_hand);
    if !two_hand || !rep_slot.starts_with("Weapon 1") || !slot_name.starts_with("Weapon 2") {
        return true;
    }
    let base_type = item.and_then(|i| i.base_type());
    let lord = flags.lord_of_the_wilds && rep_type == "Talisman" && base_type == Some("Sceptre") && item.is_some_and(|i| !i.is_unique_or_relic());
    let instruments = flags.instruments_of_power && rep_type == "Staff" && base_type == Some("Focus");
    let giants = flags.giants_blood
        && item.is_some_and(|i| i.item_type != "Quiver")
        && matches!(rep_type, "Two Hand Sword" | "Two Hand Axe" | "Two Hand Mace");
    let arcane_archery = flags.arcane_archery && rep_type == "Bow" && base_type == Some("Wand");
    let quiver = rep_type == "Bow" && base_type == Some("Quiver");
    lord || instruments || giants || quiver || arcane_archery
}

fn record_item_granted_skills(env: &Env, item: &ItemRef, slot_name: &str) {
    let data = pob_data::global();
    let mut granted = env.granted_skills_items.borrow_mut();
    for skill in &item.granted_skills {
        granted.push(GrantedSkill {
            skill_id: skill.skill_id.clone(),
            level: skill.level,
            no_supports: skill.no_supports,
            no_reservation: skill.no_reservation,
            triggered: skill.triggered,
            trigger_chance: skill.trigger_chance,
            source: skill.source.clone(),
            slot_name: Some(slot_name.to_string()),
            name_spec: data.skills.get(&skill.skill_id).map(|s| s.name.clone()),
            source_item: Some(item.clone()),
            source_node: None,
        });
    }
}

/// `itemsTab:IsItemValidForSlot(item, "Jewel <nodeId>")`.
pub fn jewel_valid_for_socket(env: &Env, item: &CalcItem, node_id: NodeId) -> bool {
    let spec = env.build.spec.borrow();
    let Some(node) = spec.tree.nodes.get(&node_id).cloned().or_else(|| spec.nodes.get(&node_id).map(|n| n.base.clone())) else {
        return false;
    };
    if item.item_type != "Jewel" {
        return false;
    }
    let sub_type = item.base_sub_type();
    if node.sinister && item.is_unique_or_relic() {
        return false;
    }
    if node.contain_jewel_socket {
        return !(item.is_unique_or_relic() || sub_type.is_some());
    }
    if node.charm_socket || sub_type == Some("Charm") {
        return node.charm_socket && sub_type == Some("Charm");
    }
    match (&item.cluster_jewel_size_index, &node.expansion_jewel) {
        (Some(_), None) => false,
        (_, None) => true,
        (_, Some(exp)) if exp.size == 2 => true,
        (size, Some(exp)) => size.is_none_or(|s| s <= exp.size),
    }
}

/// Jewel limits (`item.limit`); records a warning when a jewel is over its limit.
fn apply_adorned_multipliers(env: &Env, item: &CalcItem) {
    if item.item_type != "Jewel" || !item.name.contains("The Adorned, Diamond") {
        return;
    }
    let Some(data) = &item.jewel_data else { return };
    for (key, multiplier) in [("corruptedMagicJewelIncEffect", "CorruptedMagicJewelEffect"), ("corruptedRareJewelIncEffect", "CorruptedRareJewelEffect")] {
        if let Some(inc) = data.get(key).and_then(Value::as_num) {
            env.mod_db.multipliers.borrow_mut().insert(multiplier.into(), inc / 100.0);
        }
    }
}

fn check_jewel_limit(env: &Env, item: &CalcItem, limits: &mut BTreeMap<String, f64>) -> bool {
    let (Some(limit), false) = (item.limit, env.config_input().flag("ignoreJewelLimits")) else { return true };
    let key = if item.base_sub_type() == Some("Timeless") { "Historic".to_string() } else { item.title_or_name().to_string() };
    let used = limits.entry(key.clone()).or_insert(0.0);
    if *used >= limit {
        env.item_warnings.borrow_mut().entry("jewelLimitWarning".into()).or_default().push(key);
        return false;
    }
    *used += 1.0;
    true
}

fn add_radius_jewel(env: &Env, pass: &ItemPass<'_>, item: &ItemRef, node_id: NodeId) {
    let spec = env.spec.borrow();
    let Some(node) = spec.nodes.get(&node_id) else { return };
    if node.base.sinister {
        return;
    }
    let extra_funcs = env.over.borrow().extra_jewel_funcs.clone().filter(|f| !f.is_empty());
    if item.jewel_radius_index.is_none() && extra_funcs.is_none() {
        return;
    }
    let mut radius_index = item.jewel_radius_index;
    if radius_index.is_some() && item.base_sub_type() == Some("Radius") && !item.is_unique_or_relic() {
        let upgrade = pass.nodes_mods_list.sum(ModType::Inc, None, &["NonUniqueTimeLostJewelRadius"]);
        if upgrade > 0.0 {
            radius_index = spec.tree.jewel_radii.resolve_time_lost_radius_index(radius_index, upgrade);
        }
    }
    let in_radius = |index: Option<usize>| index.and_then(|i| node.base.nodes_in_radius(i)).cloned().unwrap_or_default();
    let funcs: Vec<(String, JewelFunc)> = match item.jewel_data.as_ref().map(|d| d.value("funcList").clone()) {
        Some(Value::Table(list)) => list.seq.iter().map(|f| (f.get("type").as_str().unwrap_or("Self").to_string(), resolve_jewel_func(f.get("func")))).collect(),
        _ => vec![("Self".to_string(), JewelFunc::DefaultTally)],
    };
    let mut radius_list = env.radius_jewel_list.borrow_mut();
    let mut extra = env.extra_radius_node_list.borrow_mut();
    let alloc = env.alloc_nodes.borrow();
    let mut add = |ty: String, func: JewelFunc, nodes: BTreeSet<NodeId>, jewel_hash: Option<String>| {
        if ty != "Self" {
            for id in &nodes {
                if !alloc.contains_key(id) {
                    if let Some(n) = spec.nodes.get(id) {
                        extra.insert(*id, Rc::new(n.clone()));
                    }
                }
            }
        }
        radius_list.push(RadiusJewel {
            nodes,
            func,
            ty,
            item: item.clone(),
            node_id,
            data: Rc::default(),
            effect_scale: None,
            jewel_hash,
        });
    };
    for (ty, func) in funcs {
        add(ty, func, in_radius(radius_index), Some(jewel_hash_text(item)));
    }
    let Some(extra_funcs) = extra_funcs else { return };
    let cfg = crate::mod_store::ModCfg { item: Some(item.clone()), ..Default::default() };
    for func in extra_funcs.list(Some(&cfg), &["ExtraJewelFunc"]) {
        let label = func.get("radius").as_str().unwrap_or("");
        let radius = spec.tree.jewel_radii.radii.iter().position(|r| r.label == label).map(|i| i + 1);
        let ty = func.get("type").as_str().unwrap_or("Self").to_string();
        add(ty, resolve_jewel_func(func.get("func")), in_radius(radius), None);
    }
}

/// What `rad.jewelHash` hashes: `item.modSource..item.raw`.
fn jewel_hash_text(item: &CalcItem) -> String {
    format!("{}{}", item.mod_source, item.raw)
}

/// `getCorruptedJewelEffect(env, item, node)`.
pub fn corrupted_jewel_effect(env: &Env, item: &CalcItem, node_id: Option<NodeId>) -> f64 {
    let spec = env.spec.borrow();
    let node = node_id.and_then(|id| spec.nodes.get(&id));
    let Some(node) = node else { return 0.0 };
    if item.item_type != "Jewel" || !item.corrupted || node.base.contain_jewel_socket || node.base.sinister || item.base_sub_type() == Some("Charm") {
        return 0.0;
    }
    let mut rarity = item.rarity.to_lowercase();
    if let Some(first) = rarity.get(..1) {
        rarity = first.to_uppercase() + &rarity[1..];
    }
    env.mod_db.multipliers.borrow().get(&format!("Corrupted{rarity}JewelEffect")).copied().unwrap_or(0.0)
}

fn apply_corrupted_jewel_scales(env: &Env) {
    let mut list = env.radius_jewel_list.borrow_mut();
    for rad in list.iter_mut() {
        let effect = corrupted_jewel_effect(env, &rad.item, Some(rad.node_id));
        if effect != 0.0 {
            let scale = 1.0 + effect;
            rad.effect_scale = Some(scale);
            let hash = rad.jewel_hash.clone().unwrap_or_else(|| jewel_hash_text(&rad.item));
            rad.jewel_hash = Some(format!("{hash}:{}", pob_core::lua_fmt::num_to_string(scale)));
        }
    }
}

/// Items that disable other slots (`DisablesItem` tags); every other item in a chain of
/// disablers is removed.
fn apply_item_disablers(env: &Env, pass: &ItemPass<'_>, items: &mut BTreeMap<String, ItemRef>) {
    let mut disabled_by: BTreeMap<String, String> = BTreeMap::new();
    let mut disablers: BTreeMap<String, String> = BTreeMap::new();
    if env.mod_db.flag(None, &["CanNotUseHelm"]) {
        // The Lua stores a table here; it only matters as a chain link.
        disabled_by.insert("Helmet".into(), String::new());
    }
    for slot in &env.build.items_tab.ordered_slots {
        let Some(item) = items.get(&slot.slot_name) else { continue };
        for m in item.active_mod_list(slot.slot_num, pass.can_use_bonded) {
            let Some(tag) = m.tags.iter().find(|t| t.ty == TagType::DisablesItem) else { continue };
            let target = tag.str("slotName").unwrap_or("").to_string();
            if let Some(exclude) = tag.str("excludeItemType") {
                if items.get(&target).is_some_and(|i| i.item_type == exclude) {
                    continue;
                }
            }
            disablers.insert(slot.slot_name.clone(), target.clone());
            disabled_by.insert(target, slot.slot_name.clone());
        }
    }
    let mut visited: BTreeSet<String> = BTreeSet::new();
    let mut truly_disabled: BTreeSet<String> = BTreeSet::new();
    for start in disablers.keys() {
        if visited.contains(start) {
            continue;
        }
        let mut slot = start.clone();
        let mut chain: BTreeSet<String> = BTreeSet::from(["slot".to_string()]);
        while let Some(prev) = disabled_by.get(&slot) {
            slot = prev.clone();
            if !chain.insert(slot.clone()) {
                break;
            }
        }
        loop {
            visited.insert(slot.clone());
            let Some(next) = disablers.get(&slot).cloned() else { break };
            visited.insert(next.clone());
            truly_disabled.insert(next.clone());
            let Some(after) = disablers.get(&next).cloned() else { break };
            slot = after;
            if visited.contains(&slot) {
                break;
            }
        }
    }
    for slot in truly_disabled {
        items.remove(&slot);
    }
}

/// The second slot loop: flasks, charms, jewel scaling and merging one slot's item.
/// `augmentLimitWarning`: augments sharing a limit (`limitId`, or the augment's own name)
/// socketed more times than the limit allows, as the sorted names joined by ", ".
pub fn warn_augment_limits(env: &Env, augment_counts: &BTreeMap<String, f64>) {
    let Some(runes) = pob_data::global().item_mods.get("Runes") else { return };
    let mut limits: BTreeMap<String, (f64, f64, Vec<String>)> = BTreeMap::new();
    for (name, count) in augment_counts {
        let Some(entry) = first_rune_mod(runes.get(name)) else { continue };
        let Some(max) = entry.get("limit").as_num() else { continue };
        let key = entry.get("limitId").as_str().unwrap_or(name).to_string();
        let limit = limits.entry(key).or_insert_with(|| (0.0, max, Vec::new()));
        limit.0 += count;
        limit.2.push(name.clone());
    }
    let mut warnings = env.item_warnings.borrow_mut();
    for (count, max, mut names) in limits.into_values() {
        if count <= max {
            continue;
        }
        names.sort();
        warnings.entry("augmentLimitWarning".into()).or_default().push(names.join(", "));
    }
}

/// `next(data.itemMods.Runes[name])`: one slot-type entry of the augment; every entry of
/// an augment carries the same limit.
fn first_rune_mod(augment: &Value) -> Option<&Value> {
    let table = augment.as_table()?;
    table.map.values().chain(table.seq.iter()).next()
}

fn merge_slot_item(env: &Env, pass: &ItemPass<'_>, slot: &ItemSlot, items: &BTreeMap<String, ItemRef>, augments: &mut BTreeMap<String, f64>) {
    let slot_name = slot.slot_name.as_str();
    let Some(item) = items.get(slot_name).cloned() else { return };
    let slot_index = slot_digits(slot_name).unwrap_or(0.0);
    record_slot_index(env, &item, slot_index, slot.active);
    let item_db = &env.item_mod_db;
    if item.item_type == "Flask" {
        if slot.active && !env.has_flask(&item) {
            env.flasks.borrow_mut().push(item.clone());
        }
        let sub_type = item.base_sub_type().unwrap_or("");
        let flask = item.flask_data.clone().unwrap_or_default();
        if sub_type == "Life" {
            let highest = item_db.multipliers.borrow().get("LifeFlaskRecovery").copied().unwrap_or(0.0);
            if flask.num("lifeTotal") > highest {
                item_db.set_multiplier("LifeFlaskRecovery", flask.num("lifeTotal"));
            }
        }
        item_db.set_multiplier(format!("{sub_type}{}MaxCharges", slot_name.replace(' ', "")), flask.num("chargesMax"));
        return;
    }
    if item.item_type == "Charm" {
        if slot.active && !env.has_charm(&item) {
            env.charms.borrow_mut().push(item.clone());
        }
        return;
    }
    let mut scale = 1.0;
    let spec_node = slot.node_id.and_then(|id| env.spec.borrow().nodes.get(&id).cloned());
    if item.item_type == "Jewel" {
        if let Some(parent) = &slot.parent_slot {
            let parent_item = env.player.item(parent);
            let hidden = parent == "Ring 3" && !(env.mod_db.flag(None, &["AdditionalRingSlot"]) || pass.nodes_mods_list.flag(None, &["AdditionalRingSlot"]));
            match parent_item {
                Some(p) if !hidden && (p.jewel_socket_count as f64) >= slot.slot_num.unwrap_or(0) as f64 => scale = p.socketed_jewel_effect_modifier,
                _ => return,
            }
        }
    }
    let class_start_inc = item.jewel_data.as_ref().map(|d| d.num("jewelIncEffectFromClassStart")).filter(|v| *v != 0.0);
    if let (Some(node), true, Some(inc)) = (&spec_node, item.item_type == "Jewel", class_start_inc) {
        if !node.base.sinister {
            scale += f64::from(node.distance_to_class_start) * (inc / 100.0);
        }
    }
    let mut add_source_slot_num = false;
    if let (Some(node), true) = (&spec_node, item.item_type == "Jewel") {
        if node.base.contain_jewel_socket {
            add_source_slot_num = true;
            scale += node_mod_sum(node, ModType::Inc, "SocketedJewelEffect") / 100.0;
        }
    }

    env.player.item_list.borrow_mut().insert(slot_name.to_string(), item.clone());
    let mut src_list: Vec<ModRef> = item.active_mod_list(slot.slot_num, pass.can_use_bonded).to_vec();
    let corrupted_effect = if slot.node_id.is_some() { corrupted_jewel_effect(env, &item, slot.node_id) } else { 0.0 };
    let no_equipment_spirit = pass.nodes_mods_list.flag(None, &["CannotGainSpiritFromEquipment"]);
    if no_equipment_spirit {
        src_list.retain(|m| !(m.name == "Spirit" && m.ty == ModType::Base));
    }
    if add_source_slot_num {
        src_list = src_list.into_iter().map(|m| ModRef::new(Mod { source_slot_num: slot.slot_num, ..(*m).clone() })).collect();
    }
    if let Some(req) = &item.requirements {
        env.requirements_table_items.borrow_mut().push(Requirement {
            source: "Item".into(),
            source_item: Some(item.clone()),
            source_slot: Some(slot_name.to_string()),
            str_req: req.str_mod,
            dex_req: req.dex_mod,
            int_req: req.int_mod,
            ..Default::default()
        });
    }
    count_augments(env, &item, slot_name, augments);
    if item.item_type == "Jewel" && item.base_sub_type() == Some("Abyss") {
        track_abyss_jewel(env, &item, slot.parent_slot.as_deref());
    }
    merge_item_mods(env, pass, slot, &item, &src_list, scale, corrupted_effect, items);
    if let Some(restriction) = &item.class_restriction {
        let key = item.title_or_name().replace(' ', "");
        item_db.set_condition(key.clone(), true);
        env.item_string_conditions.borrow_mut().insert(key, restriction.clone());
    }
    if let Some(limit) = item.charm_limit {
        env.mod_db.add_mod(Mod::new("CharmLimit", ModType::Base, limit).with_source(item.title_or_name()));
    }
    if let (Some(spirit), false) = (item.spirit_value, no_equipment_spirit) {
        env.mod_db.add_mod(Mod::new("Spirit", ModType::Base, spirit).with_source(item.title_or_name()));
    }
    if !matches!(item.item_type.as_str(), "Jewel" | "Flask" | "Charm") {
        count_item(env, &item, slot_name);
    }
}

fn record_slot_index(env: &Env, item: &ItemRef, slot_index: f64, active: bool) {
    let mut index = env.item_slot_index.borrow_mut();
    let repeated = env.has_flask(item) || env.has_charm(item);
    let existing = index.iter_mut().find(|(i, _)| Rc::ptr_eq(i, item));
    match (repeated, existing) {
        (false, Some(entry)) => entry.1 = slot_index,
        (false, None) => index.push((item.clone(), slot_index)),
        (true, Some(entry)) if active => entry.1 = entry.1.min(slot_index),
        _ => {}
    }
}

fn count_augments(env: &Env, item: &CalcItem, slot_name: &str, augments: &mut BTreeMap<String, f64>) {
    let item_db = &env.item_mod_db;
    let runes_data = pob_data::global().item_mods.get("Runes");
    let mut socketed = 0.0;
    for i in 0..item.item_socket_count {
        let Some(rune) = item.runes.get(i).filter(|r| *r != "None") else { continue };
        *augments.entry(rune.clone()).or_insert(0.0) += 1.0;
        socketed += 1.0;
        let aug_type = runes_data
            .map(|r| r.get(rune))
            .and_then(|entries| entries.as_table())
            .and_then(|t| t.map.values().chain(t.seq.iter()).find_map(|e| e.get("type").as_str().map(str::to_string)));
        match aug_type.as_deref() {
            Some("Idol") => add_multiplier(item_db, "IdolsInEquipment", 1.0),
            Some(_) => add_multiplier(item_db, "NonIdolAugmentsInEquipment", 1.0),
            None => {}
        }
    }
    item_db.set_multiplier(format!("RunesSocketedIn{slot_name}"), socketed);
}

fn track_abyss_jewel(env: &Env, item: &CalcItem, parent_slot: Option<&str>) {
    let item_db = &env.item_mod_db;
    let base_key = item.base_name.as_deref().unwrap_or("").replace(' ', "");
    let cond = format!("Have{base_key}");
    if !item_db.condition(&cond) {
        item_db.set_condition(cond.clone(), true);
        add_multiplier(item_db, "AbyssJewelType", 1.0);
    }
    if let Some(parent) = parent_slot {
        item_db.set_condition(format!("{cond}In{parent}"), true);
    }
    add_multiplier(item_db, "AbyssJewel", 1.0);
    match item.rarity.as_str() {
        "NORMAL" => add_multiplier(item_db, "NormalAbyssJewels", 1.0),
        "MAGIC" => add_multiplier(item_db, "MagicAbyssJewels", 1.0),
        "RARE" => add_multiplier(item_db, "RareAbyssJewels", 1.0),
        "UNIQUE" | "RELIC" => add_multiplier(item_db, "UniqueAbyssJewels", 1.0),
        _ => {}
    }
    add_multiplier(item_db, &base_key, 1.0);
}

/// Adds one item's mods to the item database, with the special cases for items that
/// keep their own mod lists or scale their bonuses.
#[allow(clippy::too_many_arguments)]
fn merge_item_mods(
    env: &Env,
    pass: &ItemPass<'_>,
    slot: &ItemSlot,
    item: &ItemRef,
    src_list: &[ModRef],
    scale: f64,
    corrupted_effect: f64,
    items: &BTreeMap<String, ItemRef>,
) {
    let slot_name = slot.slot_name.as_str();
    let item_db = &env.item_mod_db;
    let socketed_in = |m: &ModRef| m.tags.iter().any(|t| t.ty == TagType::SocketedIn);
    let talisman = item.item_type == "Amulet" && env.alloc_node(39935).is_some_and(|n| n.dn() == "Necromantic Talisman");
    let wand_effect_inc = pass.nodes_mods_list.sum(ModType::Inc, None, &["EffectOfBonusesFromWand"])
        + env.mod_db.sum(ModType::Inc, None, &["EffectOfBonusesFromWand"]);
    let focus_effect = calc_tools::mod_mult(pass.nodes_mods_list, None, &["EffectOfBonusesFromFocus"]);
    if talisman {
        let list = ModStore::new_list(None);
        for m in src_list {
            list.scale_add_mod(m, scale, false);
        }
        *env.talisman_mod_list.borrow_mut() = Some(list);
    } else if (slot_name == "Weapon 1" || slot_name == "Weapon 2") && env.mod_db.condition("AffectedByEnergyBlade") {
        let previous = env.player.item(slot_name);
        let ty = previous.as_ref().and_then(|p| p.weapon(1)).and_then(|w| w.borrow().opt_str("type").map(str::to_string));
        let info = ty.as_deref().and_then(crate::active_skill::weapon_type_info);
        match (info, ty.as_deref(), previous) {
            (Some(info), Some(t), Some(previous)) if t != "Bow" => {
                let name = if info.one_hand { "Energy Blade One Handed" } else { "Energy Blade Two Handed" };
                if let Some(blade) = env.build.hooks.energy_blade_item(name, &previous) {
                    env.player.item_list.borrow_mut().insert(slot_name.to_string(), blade);
                }
            }
            _ => item_db.scale_add_list(src_list, scale, false),
        }
    } else if slot_name == "Weapon 1" && item.name == "The Iron Mass, Gladius" {
        let list = ModStore::new_list(None);
        for m in src_list {
            if !socketed_in(m) {
                list.scale_add_mod(m, scale, false);
            }
            item_db.scale_add_mod(m, scale, false);
        }
        *env.the_iron_mass.borrow_mut() = Some(list);
    } else if slot_name == "Weapon 1" && item.granted_skills.first().is_some_and(|s| s.skill_id == "UniqueAnimateWeapon") {
        let list = ModStore::new_list(None);
        for m in src_list {
            if socketed_in(m) {
                item_db.scale_add_mod(m, scale, false);
            } else {
                list.scale_add_mod(m, scale, false);
            }
        }
        *env.weapon_mod_list1.borrow_mut() = Some(list);
    } else if item.item_type == "Wand" && wand_effect_inc != 0.0 {
        let combined = ModStore::new_list(None);
        for m in src_list {
            combined.merge_mod((**m).clone(), false);
        }
        item_db.scale_add_list(&combined.mods(), scale * (1.0 + wand_effect_inc / 100.0), false);
    } else if item.item_type == "Focus" && focus_effect != 1.0 {
        let combined = ModStore::new_list(None);
        for m in src_list {
            combined.merge_mod((**m).clone(), false);
        }
        let scaled = ModStore::new_list(None);
        scaled.scale_add_list(&combined.mods(), focus_effect - 1.0, false);
        for m in scaled.mods() {
            combined.merge_mod((*m).clone(), true);
        }
        item_db.add_list(&combined.mods());
    } else if item.name.contains("Kalandra's Touch") {
        merge_kalandras_touch(env, slot, item, src_list, scale, items);
    } else if corrupted_effect != 0.0 {
        let combined = ModStore::new_list(None);
        for m in src_list {
            combined.merge_mod((**m).clone(), false);
        }
        item_db.scale_add_list(&combined.mods(), scale + corrupted_effect, false);
    } else {
        item_db.scale_add_list(src_list, scale, false);
    }
}

fn merge_kalandras_touch(env: &Env, slot: &ItemSlot, item: &ItemRef, src_list: &[ModRef], scale: f64, items: &BTreeMap<String, ItemRef>) {
    let item_db = &env.item_mod_db;
    let corrupted_key = if item.corrupted { ("CorruptedItem", -1.0) } else { ("NonCorruptedItem", 1.0) };
    add_multiplier(item_db, corrupted_key.0, corrupted_key.1);
    let other_slot = match slot.slot_name.as_str() {
        "Ring 1" => Some("Ring 2"),
        "Ring 2" => Some("Ring 1"),
        _ => None,
    };
    if let Some(other) = other_slot.and_then(|s| items.get(s)).filter(|o| !o.name.contains("Kalandra's Touch")) {
        for m in other.mod_list_for_slot(slot.slot_num) {
            if m.tags.iter().any(|t| t.ty == TagType::SocketedIn) {
                continue;
            }
            let mut copy = (**m).clone();
            copy.set_source(&item.mod_source);
            item_db.scale_add_mod(&Rc::new(copy), scale, false);
        }
        if item.corrupted {
            add_multiplier(item_db, "CorruptedItem", 1.0);
        } else {
            add_multiplier(item_db, "NonCorruptedItem", -1.0);
        }
    }
    for m in src_list.iter().filter(|m| m.name == "ExtraSkill") {
        item_db.scale_add_mod(m, scale, false);
    }
}

/// Rarity, corruption, type and resistance modifier counts of equipped items.
fn count_item(env: &Env, item: &CalcItem, slot_name: &str) {
    let item_db = &env.item_mod_db;
    let key = match item.rarity.as_str() {
        "UNIQUE" | "RELIC" => "UniqueItem",
        "RARE" => "RareItem",
        "MAGIC" => "MagicItem",
        _ => "NormalItem",
    };
    add_multiplier(item_db, key, 1.0);
    item_db.set_condition(format!("{key}In{slot_name}"), true);
    add_multiplier(item_db, if item.corrupted { "CorruptedItem" } else { "NonCorruptedItem" }, 1.0);
    add_multiplier(item_db, &format!("{}Item", item_type_key(&item.item_type)), 1.0);
    for resist in ["Fire", "Cold", "Lightning", "Chaos"] {
        if has_resist_modifier(item, resist) {
            add_multiplier(item_db, &format!("{resist}ResistModItem"), 1.0);
        }
    }
}

/// `item.type:gsub(" ", ""):gsub(".+Handed", "")`.
fn item_type_key(ty: &str) -> String {
    let compact = ty.replace(' ', "");
    match compact.rfind("Handed") {
        Some(pos) if pos > 0 => compact[pos + "Handed".len()..].to_string(),
        _ => compact,
    }
}

/// `itemHasResistModifier(item, resist)`.
fn has_resist_modifier(item: &CalcItem, resist: &str) -> bool {
    let name = format!("{resist}Resist");
    item.affix_line_mods
        .iter()
        .any(|m| m.ty == ModType::Base && (m.name == name || (resist != "Chaos" && m.name == "ElementalResist")))
}

/// `tonumber(slotName:match("%d+"))`.
fn slot_digits(name: &str) -> Option<f64> {
    let start = name.find(|c: char| c.is_ascii_digit())?;
    let digits: String = name[start..].chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

fn add_multiplier(db: &StoreRef, var: &str, delta: f64) {
    let current = db.multipliers.borrow().get(var).copied().unwrap_or(0.0);
    db.set_multiplier(var, current + delta);
}

fn toggle(list: &std::cell::RefCell<Vec<ItemRef>>, item: Option<&ItemRef>) {
    let Some(item) = item else { return };
    let mut list = list.borrow_mut();
    match list.iter().position(|i| Rc::ptr_eq(i, item)) {
        Some(pos) => {
            list.remove(pos);
        }
        None => list.push(item.clone()),
    }
}
