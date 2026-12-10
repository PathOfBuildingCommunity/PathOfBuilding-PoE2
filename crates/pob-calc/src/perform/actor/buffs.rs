//! Buff merging, keystones, cached skill outputs and curse priority.

use std::collections::BTreeMap;
use std::rc::Rc;

use pob_core::modifier::compare_mod_params;
use pob_core::{ModType, SkillType};

use crate::calcs::{build_active_skill, cache_skill_uuid, cached_data};
use crate::model::{ActorRef, Env, Mode, SkillRef};
use crate::mod_store::ModRef;

/// A Mageblood legacy and the mods each stack grants (`legacies[name].effects`).
pub(crate) struct Legacy {
    pub name: &'static str,
    pub effects: &'static [(&'static str, ModType, f64)],
}

/// `legacies`, in name order (the Lua iterates the table with `pairs`).
pub(crate) const LEGACIES: &[Legacy] = &[
    Legacy { name: "LegacyOfAmethyst", effects: &[("ChaosResist", ModType::Base, 45.0)] },
    Legacy { name: "LegacyOfBasalt", effects: &[("Armour", ModType::Inc, 150.0)] },
    Legacy { name: "LegacyOfBismuth", effects: &[("ElementalResist", ModType::Base, 45.0)] },
    Legacy { name: "LegacyOfDiamond", effects: &[("CritChance", ModType::Inc, 75.0)] },
    Legacy { name: "LegacyOfGold", effects: &[("LootRarity", ModType::Inc, 45.0)] },
    Legacy { name: "LegacyOfGranite", effects: &[("Armour", ModType::Base, 2000.0)] },
    Legacy { name: "LegacyOfJade", effects: &[("Evasion", ModType::Base, 2000.0)] },
    Legacy { name: "LegacyOfQuicksilver", effects: &[("MovementSpeed", ModType::Inc, 30.0)] },
    Legacy { name: "LegacyOfRuby", effects: &[("FireResist", ModType::Base, 60.0), ("FireResistMax", ModType::Base, 5.0)] },
    Legacy { name: "LegacyOfSapphire", effects: &[("ColdResist", ModType::Base, 60.0), ("ColdResistMax", ModType::Base, 5.0)] },
    Legacy {
        name: "LegacyOfSilver",
        effects: &[("Speed", ModType::Inc, 30.0), ("WarcrySpeed", ModType::Inc, 30.0), ("TotemPlacementSpeed", ModType::Inc, 30.0)],
    },
    Legacy { name: "LegacyOfStibnite", effects: &[("Evasion", ModType::Inc, 150.0)] },
    Legacy { name: "LegacyOfSulphur", effects: &[("Damage", ModType::Inc, 60.0)] },
    Legacy {
        name: "LegacyOfTopaz",
        effects: &[("LightningResist", ModType::Base, 60.0), ("LightningResistMax", ModType::Base, 5.0)],
    },
];

/// `getCachedOutputValue(env, activeSkill, ...)`: output values of the skill's cached
/// pass, computing the pass when missing (always in CALCULATOR mode).
pub(crate) fn get_cached_output_value(env: &Env, skill: &SkillRef, keys: &[&str]) -> Vec<Option<f64>> {
    let uuid = cache_skill_uuid(skill, env);
    if cached_data(env.mode, &uuid).is_none() || env.mode == Mode::Calculator {
        build_active_skill(env, env.mode, skill, Some(uuid.clone()), std::slice::from_ref(&uuid));
    }
    let Some(cached) = cached_data(env.mode, &uuid) else { return vec![None; keys.len()] };
    let output = cached.env.player.output();
    let output = output.borrow();
    keys.iter().map(|k| output.get(k)).collect()
}

/// `mergeBuff(src, destTable, destKey)`: merges a buff instance, keeping the highest value
/// of each modifier.
pub(crate) fn merge_buff(src: &[ModRef], dest: &mut BTreeMap<String, Vec<ModRef>>, key: &str) {
    let dest = dest.entry(key.to_string()).or_default();
    for m in src {
        let mut matched = false;
        if m.ty != ModType::List {
            if let Some(index) = dest.iter().position(|d| compare_mod_params(m, d)) {
                let higher = matches!((m.value.as_num(), dest[index].value.as_num()), (Some(v), Some(d)) if v > d);
                if higher {
                    dest[index] = m.clone();
                }
                matched = true;
            }
        }
        if !matched {
            dest.push(m.clone());
        }
    }
}

/// `mergeKeystones(env)`: adds the mods of keystones granted by `Keystone` list mods.
pub(crate) fn merge_keystones(env: &Env) {
    let spec = env.spec.borrow();
    for row in env.mod_db.tabulate(Some(ModType::List), None, &["Keystone"]) {
        let Some(name) = row.value.as_str() else { continue };
        if env.perform.borrow().keystones_added.contains(name) {
            continue;
        }
        let Some(&keystone) = spec.tree.keystone_map.get(name) else { continue };
        env.perform.borrow_mut().keystones_added.insert(name.to_string());
        let source = row.m.source.as_deref().filter(|s| !s.to_lowercase().contains("tree"));
        let Some(content) = spec.tree.keystone_content(keystone) else { continue };
        for m in &content.mod_list {
            let mut m = m.clone();
            // The Lua re-sources the tree's own mod table in place (`modLib.setSource`).
            if let Some(source) = source {
                m.set_source(source);
            }
            env.mod_db.add_mod(Rc::new(m));
        }
    }
}

/// `determineCursePriority(curseName, activeSkill)`: the priority of a curse when more
/// curses apply than the curse limit allows.
pub(crate) fn determine_curse_priority(curse_name: Option<&str>, skill: Option<&SkillRef>) -> f64 {
    let curse_name = curse_name.unwrap_or("");
    let priority = pob_data::global().constant("cursePriority");
    let prio = |key: &str| priority.get(key).as_num();
    let mut source = String::new();
    let mut slot = String::new();
    let mut socket = 1.0;
    if let Some(group) = skill.and_then(|s| s.socket_group.as_ref()) {
        let group = group.borrow();
        source = group.source.clone().unwrap_or_default();
        slot = group.slot.clone().unwrap_or_default();
        for (k, gem) in group.gem_list.iter().enumerate() {
            if gem.borrow().gem_data.is_some_and(|g| g.name == curse_name) {
                // Capped at 8 so the socket priority never reaches CurseFromEquipment.
                socket = ((k + 1) as f64).min(8.0);
                break;
            }
        }
    }
    let base_priority = prio(curse_name).unwrap_or(0.0);
    let socket_priority = socket * prio("SocketPriorityBase").unwrap_or(0.0);
    // `slot:gsub(" (Swap)", "")`: the parentheses are a capture, so " Swap" is removed.
    let mut slot_priority = prio(&slot.replace(" Swap", "")).unwrap_or(0.0);
    let source_priority = if skill.is_some_and(|s| s.has_type(SkillType::Aura)) {
        prio("CurseFromAura").unwrap_or(0.0)
    } else if !source.is_empty() {
        prio("CurseFromEquipment").unwrap_or(0.0)
    } else {
        0.0
    };
    if !source.is_empty() && (Some(slot_priority) == prio("Ring 2") || Some(slot_priority) == prio("Ring 3")) {
        slot_priority = prio("Ring 1").unwrap_or(0.0);
    }
    base_priority + socket_priority + slot_priority + source_priority
}

/// `setSpectreSource(modList, sourceSkill, activeSkill, castingMinion)`.
///
/// The Lua tests `activeSkill.skillFlags.spectre`, but active skills have no `skillFlags`
/// field (the flags live on the stat set), so the Lua raises an error whenever it runs.
/// The missing table is treated as having no `spectre` flag, which leaves the mods as they
/// are; with the flag the Lua would set `"Spectre:<skill> - <minion name>"` as the source
/// of every mod in place.
pub(crate) fn set_spectre_source(_mods: &mut [ModRef], _source_skill: Option<&str>, _skill: &SkillRef, _casting_minion: &ActorRef) {}
