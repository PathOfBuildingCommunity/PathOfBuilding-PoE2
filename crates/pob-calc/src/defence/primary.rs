//! Armour, evasion, energy shield and ward: the per-item outputs, the conversions into
//! other stats and the primary defence totals with evade and deflect chances.

use std::collections::BTreeMap;

use pob_core::common::round;
use pob_core::{Mod, ModType, Table, Value};

use super::{ARMOUR_SLOTS, OutputAccess, deflect_chance, monster_hit_chance};
use crate::breakdown::{BreakdownRef, fmt};
use crate::calc_tools;
use crate::model::{ActorRef, Env, TableExt};
use crate::mod_store::{ModCfg, StoreRef};

/// The "Armour defence types for conditionals" section of `calcs.defence`.
pub(super) fn armour_item_outputs(actor: &ActorRef) {
    let db = actor.mod_db();
    let output = actor.output();
    let level = actor.level.get();
    let double_body = || db.flag(None, &["DoubleBodyArmourDefence"]);
    for slot in ARMOUR_SLOTS {
        let Some(item) = actor.item(slot).filter(|i| i.armour_data.is_some()) else { continue };
        let is_body = slot == "Body Armour";
        let mut ward_base = item.armour_data_value("Ward", level);
        if ward_base > 0.0 {
            output.put("WardOnAllArmourItems", output.num("WardOnAllArmourItems") + ward_base);
            if is_body && double_body() {
                ward_base *= 2.0;
            }
            output.put(format!("WardOn{slot}"), ward_base);
        }

        let mut energy_shield_base = item.armour_data_value("EnergyShield", level);
        if energy_shield_base > 0.0 {
            output.put("EnergyShieldOnAllArmourItems", output.num("EnergyShieldOnAllArmourItems") + energy_shield_base);
            if is_body && double_body() {
                energy_shield_base *= 2.0;
            }
            output.put(format!("EnergyShieldOn{slot}"), energy_shield_base);
        }

        let mut armour_base = item.armour_data_value("Armour", level);
        if armour_base > 0.0 {
            output.put("ArmourOnAllArmourItems", output.num("ArmourOnAllArmourItems") + armour_base);
            if is_body {
                if double_body() {
                    armour_base *= 2.0;
                }
                if db.flag(None, &["Unbreakable"]) {
                    armour_base *= 2.0;
                }
            }
            output.put(format!("ArmourOn{slot}"), armour_base);
        }

        let mut evasion_base = item.armour_data_value("Evasion", level);
        if evasion_base > 0.0 {
            output.put("EvasionOnAllArmourItems", output.num("EvasionOnAllArmourItems") + evasion_base);
            if is_body {
                if double_body() {
                    evasion_base *= 2.0;
                }
                if db.flag(None, &["Unbreakable"]) && db.flag(None, &["IronReflexes"]) {
                    evasion_base *= 2.0;
                }
            }
            output.put(format!("EvasionOn{slot}"), evasion_base);
        }
        output.put(format!("LowestOfArmourAndEvasionOn{slot}"), armour_base.min(evasion_base));
    }
}

/// The stat conversions between the block and primary defence sections of `calcs.defence`
/// (armour to ES recharge, regen conversions, resistances scaling defences).
pub(super) fn defence_conversions(actor: &ActorRef) {
    let db = actor.mod_db();
    let output = actor.output();

    if db.flag(None, &["ArmourAppliesToEnergyShieldRecharge"]) {
        let multiplier = db.max(None, &["ImprovedArmourAppliesToEnergyShieldRecharge"]).unwrap_or(100.0) / 100.0;
        for row in db.tabulate(Some(ModType::Inc), None, &["Armour", "ArmourAndEvasion", "Defences"]) {
            let m = &row.m;
            let tags = calc_tools::converted_mod_tags(&m.tags, multiplier, false);
            add_converted(&db, "EnergyShieldRecharge", (m.num() * multiplier).floor(), m, tags);
        }
    }
    let empty_cfg = ModCfg::default();
    for (flag, from, to) in [
        ("MovementSpeedAppliesToEnergyShieldRecharge", "MovementSpeed", "EnergyShieldRecharge"),
        ("ManaRegenAppliesToEnergyShieldRecharge", "ManaRegen", "EnergyShieldRecharge"),
        ("LifeRegenAppliesToManaRegen", "LifeRegen", "ManaRegen"),
    ] {
        if !db.flag(None, &[flag]) {
            continue;
        }
        for row in db.tabulate(Some(ModType::Inc), Some(&empty_cfg), &[from]) {
            add_converted(&db, to, row.m.num(), &row.m, row.m.tags.clone());
        }
    }
    for (flag, stat, source_output) in [
        ("EnergyShieldIncreasedByOvercappedColdRes", "EnergyShield", "ColdResistOverCap"),
        ("EnergyShieldIncreasedByUncappedColdRes", "EnergyShield", "ColdResistTotal"),
        ("ArmourIncreasedByUncappedFireRes", "Armour", "FireResistTotal"),
        ("ArmourIncreasedByOvercappedFireRes", "Armour", "FireResistOverCap"),
        ("EvasionRatingIncreasedByUncappedColdRes", "Evasion", "ColdResistTotal"),
        ("EvasionRatingIncreasedByUncappedLightningRes", "Evasion", "LightningResistTotal"),
        ("EvasionRatingIncreasedByOvercappedColdRes", "Evasion", "ColdResistOverCap"),
        ("EvasionRatingIncreasedByOvercappedLightningRes", "Evasion", "LightningResistOverCap"),
        ("AilmentThresholdIncreasedByUncappedChaosRes", "AilmentThreshold", "ChaosResistTotal"),
    ] {
        if !db.flag(None, &[flag]) {
            continue;
        }
        let Some(row) = db.tabulate(Some(ModType::Flag), None, &[flag]).into_iter().next() else { continue };
        let mut m = Mod::new(stat, ModType::Inc, output.num(source_output));
        m.source = row.m.source.clone();
        db.add_mod(m);
    }
}

/// `modDB:NewMod(name, "INC", value, mod.source, mod.flags, mod.keywordFlags, unpack(tags))`.
fn add_converted(db: &StoreRef, name: &str, value: f64, from: &Mod, tags: Vec<pob_core::ModTag>) {
    let mut m = Mod::new(name, ModType::Inc, value).with_flags(from.flags).with_keyword_flags(from.keyword_flags).with_tags(tags);
    m.source = from.source.clone();
    db.add_mod(m);
}

/// An entry of the `resourceList` of the primary defences section.
struct Resource {
    name: &'static str,
    /// By index into [`ARMOUR_SLOTS`].
    base_per_slot: [f64; 6],
    global_base: f64,
    conversion_rate: BTreeMap<&'static str, f64>,
    mods: &'static [&'static str],
    mods_inc: Option<&'static [&'static str]>,
    mods_total: &'static str,
    defence: bool,
    total_conversion: f64,
    total_base: f64,
}

impl Resource {
    fn new(name: &'static str, mods: &'static [&'static str], mods_total: &'static str, defence: bool) -> Self {
        Self {
            name,
            base_per_slot: [0.0; 6],
            global_base: 0.0,
            conversion_rate: BTreeMap::new(),
            mods,
            mods_inc: None,
            mods_total,
            defence,
            total_conversion: 0.0,
            total_base: 0.0,
        }
    }
}

/// The "Primary defences: Energy shield, evasion and armour" section of `calcs.defence`.
pub(super) fn primary_defences(env: &Env, actor: &ActorRef) {
    let db = actor.mod_db();
    let enemy_db = actor.enemy().expect("actor has an enemy").mod_db();
    let output = actor.output();
    let breakdown = actor.breakdown();
    let data = pob_data::global();
    let level = actor.level.get();

    super::do_actor_life_mana_spirit(actor, true);
    let (gear_ward, gear_energy_shield, gear_armour, gear_evasion) = gear_defences(actor, breakdown.as_ref());
    global_defence_breakdowns(actor, breakdown.as_ref());

    let es_to_ward = db.flag(None, &["EnergyShieldToWard"]);
    let mut resources = vec![
        Resource::new("Armour", &["Armour", "ArmourAndEvasion", "Defences"], "ArmourTotal", true),
        Resource::new("Evasion", &["Evasion", "ArmourAndEvasion", "Defences"], "EvasionTotal", true),
        Resource::new("EnergyShield", &["EnergyShield", "Defences"], "EnergyShieldTotal", true),
        Resource::new("Life", &["Life"], "LifeTotal", false),
        Resource::new("Mana", &["Mana"], "ManaTotal", false),
        Resource::new("Ward", &["Ward", "Defences"], "WardTotal", true),
    ];
    if es_to_ward {
        resources[5].mods_inc = Some(&["EnergyShield"]);
    }
    let names: Vec<&'static str> = resources.iter().map(|r| r.name).collect();
    for source in resources.iter_mut() {
        output.put(source.name, output.num(source.name));
        let mut total_conversion = 0.0;
        let cannot_convert = db.flag(None, &[&format!("{}CannotBeConverted", source.name)]);
        for target in &names {
            let conversion_rate =
                if cannot_convert { 0.0 } else { db.sum(ModType::Base, None, &[&format!("{}ConvertTo{target}", source.name)]) };
            source.conversion_rate.insert(target, conversion_rate.min(100.0));
            total_conversion += source.conversion_rate[target];
        }
        if total_conversion > 100.0 {
            // The Lua rescales the rates with `ipairs` over a name-keyed table, which
            // visits nothing, so only the total is capped.
            total_conversion = 100.0;
        }
        source.total_conversion = total_conversion;
        for (i, slot) in ARMOUR_SLOTS.iter().enumerate() {
            source.base_per_slot[i] = actor.item(slot).map_or(0.0, |item| item.armour_data_value(source.name, level));
            if source.name == "Ward" && *slot == "Body Armour" && db.flag(None, &["DoubleBodyArmourDefence"]) {
                source.base_per_slot[i] *= 2.0;
            }
        }
        source.total_base = db.sum(ModType::Base, None, &[source.mods_total]);
    }
    for si in 0..resources.len() {
        let mut global_base = db.sum(ModType::Base, None, resources[si].mods) + resources[si].global_base;
        if let Some(global_override) = db.override_num(None, resources[si].mods) {
            global_base = global_override;
        }
        let total_base = resources[si].total_base;
        let source_name = resources[si].name;
        for ti in 0..resources.len() {
            if si == ti {
                continue;
            }
            let target_name = resources[ti].name;
            let gain_rate = db.sum(ModType::Base, None, &[&format!("{source_name}GainAs{target_name}")]);
            let rate = resources[si].conversion_rate[target_name] + gain_rate;
            if rate <= 0.0 {
                continue;
            }
            let target_mods = resources[ti].mods;
            if resources[si].defence {
                for (i, slot) in ARMOUR_SLOTS.iter().enumerate() {
                    if resources[si].base_per_slot[i] <= 0.0 {
                        continue;
                    }
                    let target_base = resources[si].base_per_slot[i] * rate / 100.0;
                    if resources[ti].defence {
                        resources[ti].base_per_slot[i] += target_base;
                    } else {
                        resources[ti].global_base += target_base;
                    }
                    if let Some(breakdown) = &breakdown {
                        let label = format!("{source_name} to {target_name} conversion");
                        let cfg = ModCfg::slot_name(Some(slot.to_string()));
                        breakdown.borrow_mut().slot(slot, Some(&label), Some(&cfg), target_base, None, target_mods);
                    }
                    // The Lua shrinks the source slot once per converted target.
                    resources[si].base_per_slot[i] *= (100.0 - resources[si].total_conversion) / 100.0;
                }
                let target_base = global_base * rate / 100.0;
                let target_total_base = total_base * rate / 100.0;
                resources[ti].global_base += target_base;
                resources[ti].total_base += target_total_base;
                if let Some(breakdown) = &breakdown {
                    let label = format!("{source_name} to {target_name} conversion");
                    breakdown.borrow_mut().slot("Global", Some(&label), None, target_base, None, target_mods);
                }
            } else {
                let target_base = round(global_base * rate / 100.0);
                let target_total_base = round(total_base * rate / 100.0);
                resources[ti].global_base += target_base;
                resources[ti].total_base += target_total_base;
                if let Some(breakdown) = &breakdown {
                    let label = format!("{source_name} to {target_name}");
                    breakdown.borrow_mut().slot("Conversion", Some(&label), None, target_base, None, target_mods);
                }
            }
        }
        let source = &mut resources[si];
        if source.defence {
            source.global_base = global_base * (100.0 - source.total_conversion) / 100.0;
            source.total_base = total_base * (100.0 - source.total_conversion) / 100.0;
        }
    }
    for res in &resources {
        if !res.defence {
            db.add_mod(Mod::new(format!("Extra{}", res.name), ModType::Base, res.global_base).with_source("Conversion"));
            db.add_mod(Mod::new(format!("{}Total", res.name), ModType::Base, res.total_base).with_source("Conversion"));
            continue;
        }
        for (i, slot) in ARMOUR_SLOTS.iter().enumerate() {
            let cfg = ModCfg::slot_name(Some(slot.to_string()));
            let (mut inc, more) = calc_tools::mods(&db, Some(&cfg), res.mods);
            inc += res.mods_inc.map_or(0.0, |names| db.sum(ModType::Inc, Some(&cfg), names) / 100.0);
            output.put(res.name, output.num(res.name) + res.base_per_slot[i] * inc * more);
        }
        let (mut inc, more) = calc_tools::mods(&db, None, res.mods);
        inc += res.mods_inc.map_or(0.0, |names| db.sum(ModType::Inc, None, names) / 100.0);
        output.put(res.name, output.num(res.name) + res.global_base * inc * more + res.total_base);
    }

    let maximum_energy_shield = db.override_num(None, &["EnergyShield"]).unwrap_or_else(|| round(output.num("EnergyShield")).max(0.0));
    output.put("MaximumEnergyShield", maximum_energy_shield);
    output.put("EnergyShield", maximum_energy_shield);
    if db.flag(None, &["CannotHaveES"]) {
        output.put("EnergyShield", 0.0);
    }

    output.put("Armour", round(output.num("Armour")).max(0.0));
    let armour_defense = db.max(None, &["ArmourDefense"]).unwrap_or(0.0) / 100.0;
    output.put("ArmourDefense", armour_defense);
    output.put("RawArmourDefense", if armour_defense > 0.0 { Value::Num((1.0 + armour_defense) * 100.0) } else { Value::Nil });
    let evasion = round(output.num("Evasion")).max(0.0);
    output.put("Evasion", evasion);
    let scaled_evasion = |name: &str| round(evasion * calc_tools::mod_mult(&db, None, &[name])).max(0.0);
    output.put("MeleeEvasion", scaled_evasion("MeleeEvasion"));
    output.put("ProjectileEvasion", scaled_evasion("ProjectileEvasion"));
    output.put("SpellEvasion", scaled_evasion("SpellEvasion"));
    output.put("SpellProjectileEvasion", scaled_evasion("SpellProjectileEvasion"));
    output.put("LowestOfArmourAndEvasion", output.num("Armour").min(evasion));
    output.put("Ward", round(output.num("Ward")).max(0.0));
    output.put("Gear:Ward", gear_ward);
    output.put("Gear:EnergyShield", gear_energy_shield);
    output.put("Gear:Armour", gear_armour);
    output.put("Gear:Evasion", gear_evasion);
    energy_shield_recovery_cap(env, actor);

    let mut enemy_accuracy = round(calc_tools::val(&enemy_db, "Accuracy", None));
    if db.flag(None, &["EnemyAccuracyDistancePenalty"]) {
        let enemy_distance = db.sum(ModType::Base, None, &["Multiplier:enemyDistance"]).min(120.0).max(20.0);
        let accuracy_penalty = 1.0 - ((enemy_distance - 20.0) / 100.0) * (1.0 - 0.1);
        enemy_accuracy = (enemy_accuracy * accuracy_penalty).floor();
    }

    evade_chances(env, actor, enemy_accuracy);

    let deflection_rating = db.sum(ModType::Base, None, &["DeflectionRating"])
        + (evasion * db.sum(ModType::Base, None, &["EvasionGainAsDeflection"]) / 100.0
            + output.num("Armour") * db.sum(ModType::Base, None, &["ArmourGainAsDeflection"]) / 100.0)
            * calc_tools::mod_mult(&db, None, &["DeflectionRating"]);
    output.put("DeflectionRating", deflection_rating);
    output.put("DeflectChance", deflect_chance(deflection_rating, enemy_accuracy));
    if db.flag(None, &["DeflectIsLucky"]) {
        let not_deflect = 1.0 - output.num("DeflectChance") / 100.0;
        output.put("DeflectChance", (1.0 - not_deflect * not_deflect) * 100.0);
    }
    let deflect_effect = (data.misc_num("DeflectEffect") + db.sum(ModType::Base, None, &["DeflectEffect"])).max(0.0).min(100.0);
    output.put("DeflectEffect", deflect_effect);
    if let Some(breakdown) = &breakdown {
        let mut lines = enemy_accuracy_lines(env, enemy_accuracy);
        lines.push(fmt("Approximate deflect chance: %d%%", &[output.num("DeflectChance").into()]));
        breakdown.borrow_mut().set_lines("DeflectChance", lines);
    }
}

/// The per-slot base defences of the equipped armour items, with their breakdown rows.
fn gear_defences(actor: &ActorRef, breakdown: Option<&BreakdownRef>) -> (f64, f64, f64, f64) {
    let db = actor.mod_db();
    let level = actor.level.get();
    let es_to_ward = || db.flag(None, &["EnergyShieldToWard"]);
    let double_body = || db.flag(None, &["DoubleBodyArmourDefence"]);
    let (mut gear_ward, mut gear_energy_shield, mut gear_armour, mut gear_evasion) = (0.0, 0.0, 0.0, 0.0);
    for slot in ARMOUR_SLOTS {
        let Some(item) = actor.item(slot).filter(|i| i.armour_data.is_some()) else { continue };
        let is_body = slot == "Body Armour";
        let slot_cfg = ModCfg::slot_name(Some(slot.to_string()));
        let cfg = Some(&slot_cfg);
        let mut ward_base = item.armour_data_value("Ward", level);
        if ward_base > 0.0 {
            if is_body && double_body() {
                ward_base *= 2.0;
            }
            gear_ward += ward_base;
            if let Some(breakdown) = breakdown {
                if es_to_ward() {
                    let inc = db.sum(ModType::Inc, cfg, &["Ward", "Defences", "EnergyShield"]);
                    let more = db.more(cfg, &["Ward", "Defences"]);
                    push_slot_row(breakdown, "Ward", slot_row(ward_base, Some(inc), more, ward_base * (1.0 + inc / 100.0) * more, slot, actor));
                } else {
                    breakdown.borrow_mut().slot(slot, None, cfg, ward_base, None, &["Ward", "Defences"]);
                }
            }
        }
        let mut energy_shield_base = item.armour_data_value("EnergyShield", level);
        if energy_shield_base > 0.0 {
            if is_body && double_body() {
                energy_shield_base *= 2.0;
            }
            if es_to_ward() {
                let more = db.more(cfg, &["EnergyShield", "Defences"]);
                gear_energy_shield += energy_shield_base;
                if let Some(breakdown) = breakdown {
                    push_slot_row(breakdown, "EnergyShield", slot_row(energy_shield_base, None, more, energy_shield_base * more, slot, actor));
                }
            } else if !db.flag(None, &["ConvertArmourESToLife"]) {
                gear_energy_shield += energy_shield_base;
                if let Some(breakdown) = breakdown {
                    let es_and_armour = format!("{slot}ESAndArmour");
                    breakdown.borrow_mut().slot(slot, None, cfg, energy_shield_base, None, &["EnergyShield", "Defences", &es_and_armour]);
                }
            }
        }
        let mut armour_base = item.armour_data_value("Armour", level);
        if armour_base > 0.0 {
            if is_body {
                if double_body() {
                    armour_base *= 2.0;
                }
                if db.flag(None, &["Unbreakable"]) {
                    armour_base *= 2.0;
                }
                if db.flag(None, &["ConvertBodyArmourArmourEvasionToWard"]) {
                    armour_base *= 1.0 - db.sum(ModType::Base, None, &["BodyArmourArmourEvasionToWardPercent"]) / 100.0;
                }
            }
            gear_armour += armour_base;
            if let Some(breakdown) = breakdown {
                let es_and_armour = format!("{slot}ESAndArmour");
                breakdown.borrow_mut().slot(slot, None, cfg, armour_base, None, &["Armour", "ArmourAndEvasion", "Defences", &es_and_armour]);
            }
        }
        let mut evasion_base = item.armour_data_value("Evasion", level);
        if evasion_base > 0.0 {
            if is_body {
                if double_body() {
                    evasion_base *= 2.0;
                }
                if db.flag(None, &["Unbreakable"]) && db.flag(None, &["IronReflexes"]) {
                    evasion_base *= 2.0;
                }
                if db.flag(None, &["ConvertBodyArmourArmourEvasionToWard"]) {
                    evasion_base *= 1.0 - db.sum(ModType::Base, None, &["BodyArmourArmourEvasionToWardPercent"]) / 100.0;
                }
            }
            gear_evasion += evasion_base;
            if let Some(breakdown) = breakdown {
                breakdown.borrow_mut().slot(slot, None, cfg, evasion_base, None, &["Evasion", "ArmourAndEvasion", "Defences"]);
            }
        }
    }
    (gear_ward, gear_energy_shield, gear_armour, gear_evasion)
}

/// The "Global" breakdown rows of the defences that come from outside armour items.
fn global_defence_breakdowns(actor: &ActorRef, breakdown: Option<&BreakdownRef>) {
    let db = actor.mod_db();
    let es_to_ward = db.flag(None, &["EnergyShieldToWard"]);
    let ward_base = db.sum(ModType::Base, None, &["Ward"]);
    if ward_base > 0.0 {
        if es_to_ward {
            let inc = db.sum(ModType::Inc, None, &["Ward", "Defences", "EnergyShield"]);
            let more = db.more(None, &["Ward", "Defences"]);
            if let Some(breakdown) = breakdown {
                push_slot_row(breakdown, "Ward", slot_row(ward_base, Some(inc), more, ward_base * (1.0 + inc / 100.0) * more, "Global", actor));
            }
        } else if let Some(breakdown) = breakdown {
            breakdown.borrow_mut().slot("Global", None, None, ward_base, None, &["Ward", "Defences"]);
        }
    }
    let energy_shield_base = db.sum(ModType::Base, None, &["EnergyShield"]);
    if energy_shield_base > 0.0
        && let Some(breakdown) = breakdown
    {
        let inc = if es_to_ward { 0.0 } else { db.sum(ModType::Inc, None, &["Defences", "EnergyShield"]) };
        let more = db.more(None, &["EnergyShield", "Defences"]);
        let total = energy_shield_base * (1.0 + inc / 100.0) * more;
        push_slot_row(breakdown, "EnergyShield", slot_row(energy_shield_base, Some(inc), more, total, "Global", actor));
    }
    let armour_base = db.sum(ModType::Base, None, &["Armour", "ArmourAndEvasion"]);
    if armour_base > 0.0
        && let Some(breakdown) = breakdown
    {
        breakdown.borrow_mut().slot("Global", None, None, armour_base, None, &["Armour", "ArmourAndEvasion", "Defences"]);
    }
    let evasion_base = db.sum(ModType::Base, None, &["Evasion", "ArmourAndEvasion"]);
    if evasion_base > 0.0
        && let Some(breakdown) = breakdown
    {
        breakdown.borrow_mut().slot("Global", None, None, evasion_base, None, &["Evasion", "ArmourAndEvasion", "Defences"]);
    }
}

/// A hand-built `slots` row; `item` is the item's name, as `Breakdown::slot` stores it.
fn slot_row(base: f64, inc: Option<f64>, more: f64, total: f64, source: &str, actor: &ActorRef) -> Table {
    let mut row = Table::new();
    row.set("base", base);
    if let Some(inc) = inc {
        row.set("inc", if inc != 0.0 { Value::Str(fmt(" x %.2f", &[(1.0 + inc / 100.0).into()])) } else { Value::Bool(false) });
    }
    row.set("more", if more != 1.0 { Value::Str(fmt(" x %.2f", &[more.into()])) } else { Value::Bool(false) });
    row.set("total", fmt("%.2f", &[total.into()]));
    row.set("source", source);
    row.set("item", actor.item(source).map(|i| i.name.clone()));
    row
}

fn push_slot_row(breakdown: &BreakdownRef, stat: &str, row: Table) {
    let mut bd = breakdown.borrow_mut();
    let slots = bd.entry(stat).map.entry("slots".to_string()).or_insert_with(|| Value::table(Table::new()));
    if let Some(slots) = slots.as_table_mut() {
        slots.push(row);
    }
}

/// `output.CappingES` and `output.EnergyShieldRecoveryCap`.
fn energy_shield_recovery_cap(env: &Env, actor: &ActorRef) {
    let db = actor.mod_db();
    let output = actor.output();
    let armour = output.num("Armour");
    let evasion = output.num("Evasion");
    let energy_shield = output.num("EnergyShield");
    let armour_cap = db.flag(None, &["ArmourESRecoveryCap"]);
    let evasion_cap = db.flag(None, &["EvasionESRecoveryCap"]);
    let low_es_config = env.config_input().value("conditionLowEnergyShield").clone();
    // `A and x or B and y or configInput.conditionLowEnergyShield`: the config value itself
    // (possibly nil) when neither cap applies.
    let capping = if (armour_cap && armour < energy_shield) || (evasion_cap && evasion < energy_shield) { Value::Bool(true) } else { low_es_config.clone() };
    output.put("CappingES", capping.clone());
    if !capping.truthy() {
        output.put("EnergyShieldRecoveryCap", energy_shield);
        return;
    }
    let cap = if armour_cap && evasion_cap {
        armour.min(evasion)
    } else if armour_cap {
        armour
    } else if evasion_cap {
        evasion
    } else {
        energy_shield
    };
    let cap = if low_es_config.truthy() { (energy_shield * pob_data::global().misc_num("LowPoolThreshold")).min(cap) } else { cap };
    output.put("EnergyShieldRecoveryCap", cap);
}

/// The evade chance outputs and their breakdowns.
fn evade_chances(env: &Env, actor: &ActorRef, enemy_accuracy: f64) {
    let db = actor.mod_db();
    let enemy_db = actor.enemy().expect("actor has an enemy").mod_db();
    let output = actor.output();
    let keys = ["EvadeChance", "MeleeEvadeChance", "ProjectileEvadeChance", "SpellEvadeChance", "SpellProjectileEvadeChance"];
    if db.flag(None, &["CannotEvade"]) || enemy_db.flag(None, &["CannotBeEvaded"]) {
        keys.iter().for_each(|k| output.put(*k, 0.0));
        return;
    }
    if db.flag(None, &["AlwaysEvade"]) {
        keys.iter().for_each(|k| output.put(*k, 100.0));
        return;
    }
    let evade_chance = db.sum(ModType::Base, None, &["EvadeChance"]);
    let hit_chance = calc_tools::mod_mult(&enemy_db, None, &["HitChance"]);
    let evade_max = db.max(None, &["EvadeChanceMax"]).unwrap_or_else(|| pob_data::global().misc_num("EvadeChanceCap"));
    let chance = |evasion: f64, names: &[&str]| {
        let raw = 100.0 - (monster_hit_chance(evasion, enemy_accuracy) - evade_chance) * hit_chance;
        (raw * calc_tools::mod_mult(&db, None, names)).min(evade_max).max(0.0)
    };
    output.put("EvadeChance", 100.0 - (monster_hit_chance(output.num("Evasion"), enemy_accuracy) - evade_chance) * hit_chance);
    output.put("MeleeEvadeChance", chance(output.num("MeleeEvasion"), &["EvadeChance", "MeleeEvadeChance"]));
    output.put("ProjectileEvadeChance", chance(output.num("ProjectileEvasion"), &["EvadeChance", "ProjectileEvadeChance"]));
    output.put("SpellEvadeChance", chance(output.num("SpellEvasion"), &["EvadeChance", "SpellEvadeChance"]));
    output.put(
        "SpellProjectileEvadeChance",
        chance(output.num("SpellProjectileEvasion"), &["EvadeChance", "ProjectileEvadeChance", "SpellProjectileEvadeChance"]),
    );
    let melee = output.num("MeleeEvadeChance");
    if melee != output.num("ProjectileEvadeChance") && melee != output.num("SpellEvadeChance") && melee != output.num("SpellProjectileEvadeChance") {
        output.put("splitEvade", true);
    } else {
        output.put("EvadeChance", melee);
        output.put("noSplitEvade", true);
    }
    output.put("EvadeChance", output.num("EvadeChance").min(evade_max));
    if db.flag(None, &["UnluckyEvade"]) {
        for key in keys {
            let v = output.num(key);
            output.put(key, v * v / 100.0);
        }
    }
    let Some(breakdown) = actor.breakdown() else { return };
    let mut bd = breakdown.borrow_mut();
    let mut lines = enemy_accuracy_lines(env, enemy_accuracy);
    lines.push(fmt("Approximate evade chance: %d%%", &[output.num("EvadeChance").into()]));
    bd.set_lines("EvadeChance", lines);
    for (key, evasion_key, label) in [
        ("MeleeEvadeChance", "MeleeEvasion", "melee"),
        ("ProjectileEvadeChance", "ProjectileEvasion", "projectile"),
        ("SpellEvadeChance", "SpellEvasion", "spell"),
        ("SpellProjectileEvadeChance", "SpellProjectileEvasion", "spell projectile"),
    ] {
        let mut lines = enemy_accuracy_lines(env, enemy_accuracy);
        lines.push(fmt("Effective Evasion: %d", &[output.num(evasion_key).into()]));
        lines.push(fmt(&format!("Approximate {label} evade chance: %d%%"), &[output.num(key).into()]));
        bd.set_lines(key, lines);
    }
}

/// The enemy level and accuracy lines the evade and deflect breakdowns start with.
fn enemy_accuracy_lines(env: &Env, enemy_accuracy: f64) -> Vec<String> {
    let level_source = if env.config_input().flag("enemyLevel") { "overridden from" } else { "can be overridden in" };
    vec![
        fmt("Enemy level: %d ^8(%s the Configuration tab)", &[env.enemy_level.into(), level_source.into()]),
        fmt("Average enemy accuracy: %d", &[enemy_accuracy.into()]),
    ]
}
