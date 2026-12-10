//! Item-driven sections of `calcs.perform`: ES-to-life conversion, slot bonus effects,
//! ward conversion, Mageblood legacies, attributes and attribute requirements.

use std::collections::BTreeMap;
use std::rc::Rc;

use pob_core::modifier::format_mod_params;
use pob_core::{Mod, ModType, TagType, Table, Value};

use super::actor::{LEGACIES, add_minion_modifiers, do_actor_attribs_conditions};
use super::{Ctx, src_mod};
use crate::breakdown::fmt;
use crate::calc_tools::mod_mult;

const NEGATIVE: &str = "^xDD0022";

/// ES to life conversion, slot bonus effects, ward conversion and Mageblood legacies.
pub(super) fn slot_effects(ctx: &Ctx) {
    let env = ctx.env;
    let mod_db = &ctx.mod_db;
    let level = env.player.level.get();
    if mod_db.flag(None, &["ConvertArmourESToLife"]) {
        for slot in ["Helmet", "Gloves", "Boots", "Body Armour", "Weapon 2", "Weapon 3"] {
            let Some(item) = env.player.item(slot) else { continue };
            if item.armour_data.is_none() {
                continue;
            }
            let energy_shield_base = item.armour_data_value("EnergyShield", level);
            if energy_shield_base > 0.0 {
                mod_db.add_mod(src_mod("Life", ModType::Base, energy_shield_base, &format!("{slot} ES to Life Conversion")));
            }
        }
    }

    // `pairs(env.player.itemList)`: slot name order.
    let items: Vec<(String, _)> = env.player.item_list.borrow().iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    for (slot, item) in items {
        let slot_effect_mod = mod_db.sum(ModType::Inc, None, &[&format!("EffectOfBonusesFrom{slot}")]) / 100.0;
        if slot_effect_mod <= 0.0 || slot == "Amulet" {
            continue;
        }
        let mut item = Some(item);
        if item.as_ref().is_some_and(|i| i.name.contains("Kalandra's Touch")) {
            if slot == "Ring 2" {
                item = env.player.item("Ring 1");
            } else if slot == "Ring 1" {
                item = env.player.item("Ring 2");
            }
        }
        let Some(item) = item else { continue };
        let source = format!("Many Sources:^x88FFFF{}% {slot} Bonus Effect", pob_core::lua_fmt::num_to_string(slot_effect_mod * 100.0));
        let mut grouped: BTreeMap<String, usize> = BTreeMap::new();
        let mut grouped_order: Vec<Mod> = Vec::new();
        for m in item.mod_list_for_slot(Some(2)) {
            if m.tags.iter().any(|t| t.ty == TagType::SocketedIn) {
                continue;
            }
            if matches!(m.value, Value::Num(_)) && matches!(m.ty, ModType::Base | ModType::Inc) {
                let key = format_mod_params(m);
                if let Some(&i) = grouped.get(&key) {
                    let copy = &mut grouped_order[i];
                    copy.value = Value::Num(copy.value.num_or(0.0) + m.num());
                } else {
                    let mut copy = (**m).clone();
                    copy.source = Some(source.clone());
                    grouped.insert(key, grouped_order.len());
                    grouped_order.push(copy);
                }
            } else {
                let mut copy = (**m).clone();
                copy.source = Some(source.clone());
                mod_db.scale_add_mod(&Rc::new(copy), slot_effect_mod, false);
            }
        }
        for m in grouped_order {
            mod_db.scale_add_mod(&Rc::new(m), slot_effect_mod, false);
        }
    }

    if mod_db.flag(None, &["ConvertBodyArmourArmourEvasionToWard"])
        && let Some(item) = env.player.item("Body Armour").filter(|i| i.armour_data.is_some())
    {
        let ward = item.armour_data_value("Evasion", level) + item.armour_data_value("Armour", level);
        if ward > 0.0 {
            let ward_mult = mod_db.sum(ModType::Base, None, &["BodyArmourArmourEvasionToWardPercent"]) / 100.0;
            mod_db.add_mod(src_mod("Ward", ModType::Base, ward * ward_mult, "Body Armour Armour And Evasion Rating to Ward Conversion"));
        }
    }

    if mod_db.flag(None, &["MagebloodEquipped"]) {
        let counts: Vec<(&super::actor::Legacy, f64)> = LEGACIES
            .iter()
            .map(|l| (l, mod_db.sum(ModType::Base, None, &[l.name])))
            .filter(|(_, stacks)| *stacks > 0.0)
            .collect();
        if !counts.is_empty() {
            let total_duplicates: f64 = counts.iter().filter(|(_, s)| *s > 1.0).map(|(_, s)| s - 1.0).sum();
            let effect_per_dupe = mod_db.sum(ModType::Inc, None, &["MagesLegacyEffect"]);
            let global_effect = 1.0 + total_duplicates * (effect_per_dupe / 100.0);
            for (legacy, _) in counts {
                for (stat, ty, value) in legacy.effects {
                    mod_db.add_mod(src_mod(*stat, *ty, (global_effect * value).floor(), "Mageblood"));
                }
            }
        }
    }
}

/// Attributes and conditions of the player and minion, then the attribute requirements.
pub(super) fn attributes_and_requirements(ctx: &Ctx) {
    let env = ctx.env;
    do_actor_attribs_conditions(env, &env.player);
    if let Some(minion) = ctx.minion() {
        let hostile = minion.minion.as_ref().is_some_and(|m| m.hostile);
        if hostile {
            for value in env.mod_db.tabulate(None, None, &["EnemyModifier"]) {
                let Some(m) = value.value.get("mod").as_mod() else { continue };
                let mut copy = m.clone();
                let source = m.source.clone().or_else(|| value.m.source.clone()).unwrap_or_default();
                copy.set_source(&source);
                minion.mod_db().add_mod(copy);
            }
        } else {
            add_minion_modifiers(&ctx.main_skill.skill_mod_list(), &ctx.main_cfg(), &minion);
            add_keystones(env, &minion.mod_db());
        }
        do_actor_attribs_conditions(env, &minion);
    }
    requirements(ctx);
}

/// `for _, name in ipairs(db:List(nil, "Keystone")) do db:AddList(keystoneMap[name].modList)`.
pub(super) fn add_keystones(env: &crate::model::Env, db: &crate::mod_store::StoreRef) {
    for name in db.list(None, &["Keystone"]) {
        let Some(name) = name.as_str() else { continue };
        let spec = env.spec.borrow();
        let Some(&keystone) = spec.tree.keystone_map.get(name) else { continue };
        let Some(content) = spec.tree.keystone_content(keystone) else { continue };
        db.add_mods(content.mod_list.iter().cloned());
    }
}

/// The attribute requirements of items and gems (`env.requirementsTable`).
fn requirements(ctx: &Ctx) {
    let env = ctx.env;
    let mod_db = &ctx.mod_db;
    let output = &ctx.output;
    let req_mult_item = mod_mult(mod_db, None, &["GlobalAttributeRequirements", "GlobalItemAttributeRequirements"]);
    let req_mult_gem = mod_mult(mod_db, None, &["GlobalAttributeRequirements", "GlobalGemAttributeRequirements"]);
    let req_mult_weapon =
        mod_mult(mod_db, None, &["GlobalAttributeRequirements", "GlobalItemAttributeRequirements", "GlobalWeaponAttributeRequirements"]);
    {
        let mut out = output.borrow_mut();
        out.set("GlobalItemAttributeRequirements", req_mult_item);
        out.set("GlobalGemAttributeRequirements", req_mult_gem);
        out.set("GlobalWeaponAttributeRequirements", req_mult_weapon);
    }
    let by_highest = mod_db.flag(None, &["GemAttributeRequirementsSatisfiedByHighestAttribute"]);
    let attrs = ["Str", "Dex", "Int"];
    let mut highest = 0.0;
    if by_highest {
        for attr in attrs {
            let value = output.borrow().num(attr);
            if value > highest {
                highest = value;
            }
        }
    }
    let ignore_attr_req = mod_db.flag(None, &["IgnoreAttributeRequirements"]);
    let strength_satisfies_melee_flag = mod_db.flag(None, &["StrengthSatisfiesMeleeWeaponsAndSkills"]);
    let data = pob_data::global();
    let table = env.requirements_table.borrow();
    for attr in attrs {
        let mut rows: Vec<Value> = Vec::new();
        let mut best_val = 0.0;
        let mut best_source: Option<&crate::model::env::Requirement> = None;
        for req_source in table.iter() {
            let value = match attr {
                "Str" => req_source.str_req,
                "Dex" => req_source.dex_req,
                _ => req_source.int_req,
            };
            let Some(value) = value.filter(|v| *v > 0.0) else { continue };
            let item = req_source.source_item.as_ref();
            let item_is_weapon = item.and_then(|i| i.base).is_some_and(|b| b.weapon.is_some());
            let req = match req_source.source.as_str() {
                "Item" => {
                    let req = (value * if item_is_weapon { req_mult_weapon } else { req_mult_item }).floor();
                    let slot = req_source.source_slot.clone().unwrap_or_default();
                    output.borrow_mut().set(format!("{attr}RequirementsOn{slot}"), req);
                    req
                }
                "Gem" => (value * req_mult_gem).floor(),
                "Support Gems" => value.floor(),
                _ => 0.0,
            };
            let strength_satisfies_melee = strength_satisfies_melee_flag
                && ((req_source.source == "Item"
                    && item_is_weapon
                    && item
                        .and_then(|i| i.base)
                        .is_some_and(|b| data.constant("weaponTypeInfo").get(&b.item_type).get("melee").truthy()))
                    || (req_source.source == "Gem"
                        && req_source
                            .source_gem
                            .as_ref()
                            .and_then(|g| g.borrow().gem_data)
                            .is_some_and(|g| g.tags.contains("melee"))));
            let is_gem = req_source.source == "Gem";
            let satisfying = if by_highest && is_gem { highest } else { best_val };
            let str_value = output.borrow().num("Str");
            let threshold = if strength_satisfies_melee && attr != "Str" { satisfying.max(str_value) } else { satisfying };
            if req > threshold {
                best_val = req;
                best_source = Some(req_source);
            }
            if ctx.breakdown.is_some() {
                let attr_value = if by_highest && is_gem { highest } else { output.borrow().num(attr) };
                let req_threshold = if strength_satisfies_melee && attr != "Str" { attr_value.max(str_value) } else { attr_value };
                let mut row = Table::new();
                if req > req_threshold {
                    row.set("req", format!("{NEGATIVE}{}", pob_core::lua_fmt::num_to_string(req)));
                } else {
                    row.set("req", req);
                }
                row.set("reqNum", req);
                row.set("source", req_source.source.clone());
                match req_source.source.as_str() {
                    "Item" => {
                        if let Some(item) = item {
                            row.set("sourceName", format!("{}{}", rarity_color(&item.rarity), item.name));
                            // Stands for the Lua `sourceNameTooltip` (getSourceNameTooltipFunc): the
                            // UI shows the tooltip of the item equipped in this slot.
                            row.set("sourceSlot", req_source.source_slot.clone());
                        }
                    }
                    "Gem" => {
                        if let Some(gem) = &req_source.source_gem {
                            let gem = gem.borrow();
                            row.set(
                                "sourceName",
                                fmt("%s%s ^7%d/%d", &[gem.color.clone().into(), gem.name_spec.clone().into(), gem.level.into(), gem.quality.into()]),
                            );
                        }
                    }
                    "Support Gems" => {
                        let (attr_name, color) = match attr {
                            "Str" => ("Strength", "^xE05030"),
                            "Dex" => ("Dexterity", "^x70FF70"),
                            _ => ("Intelligence", "^x7070FF"),
                        };
                        row.set(
                            "sourceName",
                            format!("{} {color}{attr_name} Support Gems", pob_core::lua_fmt::num_to_string(value / 5.0)),
                        );
                    }
                    _ => {}
                }
                rows.push(Value::table(row));
            }
        }
        if let Some(breakdown) = &ctx.breakdown {
            let mut entry = Table::new();
            entry.set("source", "");
            entry.set("rowList", Value::list(rows));
            let col = |label: &str, key: &str| Value::table(Table::new().with("label", label).with("key", key));
            entry.set("colList", Value::list([col(attr, "req"), col("Source", "source"), col("Source Name", "sourceName")]));
            breakdown.borrow_mut().set(format!("Req{attr}"), Value::table(entry));
        }
        if ignore_attr_req {
            best_val = 0.0;
        }
        let key = format!("Req{attr}");
        let mut out = output.borrow_mut();
        out.set(format!("{key}String"), 0.0);
        let attr_value = out.num(attr);
        if best_val > out.num(&key) {
            out.set(format!("{key}String"), best_val);
            out.set(key.clone(), best_val);
            if let Some(source) = best_source {
                out.set(format!("{key}Item"), Value::table(requirement_source(source)));
            }
            // The Lua compares `out.source` (a requirement table) with "Gem", which is never
            // equal, so the highest attribute is never used here.
            if ctx.breakdown.is_some() && best_val > attr_value {
                {
                    out.set(format!("{key}String"), format!("{NEGATIVE}{}", pob_core::lua_fmt::num_to_string(best_val)));
                }
            }
        }
    }
}

/// The `output.Req<attr>Item` requirement table: its source, slot, and the fields of the
/// source item (`sourceItem`) or gem (`sourceGem`) the stat warnings name.
fn requirement_source(source: &crate::model::env::Requirement) -> Table {
    let mut table = Table::new();
    table.set("source", source.source.clone());
    table.set("sourceSlot", source.source_slot.clone());
    if let Some(item) = &source.source_item {
        let mut item_table = Table::new();
        item_table.set("id", item.id);
        item_table.set("name", item.name.clone());
        item_table.set("rarity", item.rarity.clone());
        table.set("sourceItem", Value::table(item_table));
    }
    if let Some(gem) = &source.source_gem {
        let gem = gem.borrow();
        let mut gem_table = Table::new();
        gem_table.set("nameSpec", gem.name_spec.clone());
        gem_table.set("color", gem.color.clone());
        gem_table.set("level", gem.level);
        gem_table.set("quality", gem.quality);
        table.set("sourceGem", Value::table(gem_table));
    }
    table
}

/// `colorCodes[rarity]`.
fn rarity_color(rarity: &str) -> &'static str {
    match rarity {
        "NORMAL" => "^xC8C8C8",
        "MAGIC" => "^x8888FF",
        "RARE" => "^xFFFF77",
        "UNIQUE" => "^xAF6025",
        "RELIC" => "^x60C060",
        _ => "",
    }
}
