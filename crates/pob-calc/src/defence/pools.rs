//! Life, mana, spirit and darkness pools and their reservations
//! (`calcs.doActorLifeManaSpirit`, `calcs.doActorDarkness`,
//! `calcs.doActorLifeManaSpiritReservation`).

use std::collections::BTreeMap;
use std::rc::Rc;

use pob_core::common::{floor_to, round, round_to};
use pob_core::lua_fmt::num_to_string;
use pob_core::{Mod, ModType, SkillType, Table, Value};

use super::{OutputAccess, get_active_skill_count};
use crate::breakdown::fmt;
use crate::model::{ActorRef, SkillRef, TableExt};

const POOLS: [&str; 3] = ["Life", "Mana", "Spirit"];

/// `calcs.doActorLifeManaSpirit(actor, skipBreakdown)`.
pub fn do_actor_life_mana_spirit(actor: &ActorRef, skip_breakdown: bool) {
    let db = actor.mod_db();
    let output = actor.output();
    let breakdown = if skip_breakdown { None } else { actor.breakdown() };
    let data = pob_data::global();

    let low_life_perc = db.sum(ModType::Base, None, &["LowLifePercentage"]);
    output.put("LowLifePercentage", 100.0 * if low_life_perc > 0.0 { low_life_perc } else { data.misc_num("LowPoolThreshold") });
    let full_life_perc = db.sum(ModType::Base, None, &["FullLifePercentage"]);
    output.put("FullLifePercentage", 100.0 * if full_life_perc > 0.0 { full_life_perc } else { 1.0 });

    output.borrow_mut().set_flag("ChaosInoculation", db.flag(None, &["ChaosInoculation"]));

    for res in POOLS {
        let base = db.sum(ModType::Base, None, &[res]);
        let extra = db.sum(ModType::Base, None, &[&format!("Extra{res}")]);
        let total = db.sum(ModType::Base, None, &[&format!("{res}Total")]);
        let inc = db.sum(ModType::Inc, None, &[res]);
        let more = db.more(None, &[res]);
        let conv_names = [format!("{res}ConvertToEnergyShield"), format!("{res}ConvertToArmour"), format!("{res}ConvertToEvasion")];
        let conv_names: Vec<&str> = conv_names.iter().map(String::as_str).collect();
        let conv = db.sum(ModType::Base, None, &conv_names).min(100.0);
        let over = db.override_value(None, &[res]);
        output.put(format!("{res}HasOverride"), !over.is_nil());
        let value = match over.as_num() {
            Some(v) => v,
            None => round((base * (1.0 - conv / 100.0) + extra) * (1.0 + inc / 100.0) * more + total).max(1.0),
        };
        output.put(res, value);
        let Some(breakdown) = &breakdown else { continue };
        if inc == 0.0 && more == 1.0 && conv == 0.0 && extra == 0.0 && total == 0.0 {
            continue;
        }
        let mut lines = Vec::new();
        if conv != 0.0 {
            lines.push(fmt("x %.2f ^8(converted from)", &[(1.0 - conv / 100.0).into()]));
        }
        if extra != 0.0 {
            lines.push(fmt("+ %g ^8(converted to)", &[extra.into()]));
        }
        if conv != 0.0 || extra != 0.0 {
            lines.push(fmt("= %g", &[round(base * (1.0 - conv / 100.0) + extra).into()]));
        }
        if inc != 0.0 {
            lines.push(fmt("x %.2f ^8(increased/reduced)", &[(1.0 + inc / 100.0).into()]));
        }
        if more != 1.0 {
            lines.push(fmt("x %.2f ^8(more/less)", &[more.into()]));
        }
        if total != 0.0 {
            lines.push(fmt("+ %g ^8(total)", &[total.into()]));
        }
        if inc != 0.0 || more != 1.0 || total != 0.0 {
            lines.push(fmt("= %g", &[output.num(res).into()]));
        }
        let mut bd = breakdown.borrow_mut();
        let entry = bd.entry(res);
        let first = Value::Str(fmt("%g ^8(base)", &[base.into()]));
        match entry.seq.first_mut() {
            Some(slot) => *slot = first,
            None => entry.seq.push(first),
        }
        entry.seq.extend(lines.into_iter().map(Value::Str));
    }
    if output.truthy("ChaosInoculation") {
        output.put("Life", 1.0);
        db.set_condition("FullLife", true);
    }
    output.put("LowestOfMaximumLifeAndMaximumMana", output.num("Life").min(output.num("Mana")));
}

/// `calcs.doActorDarkness(actor)`.
pub fn do_actor_darkness(actor: &ActorRef) {
    let db = actor.mod_db();
    let output = actor.output();
    let inc = db.sum(ModType::Inc, None, &["Darkness"]);
    let base = db.sum(ModType::Base, None, &["Darkness"]);
    output.put("Darkness", base * (1.0 + inc / 100.0));

    let reserved = db.sum(ModType::Base, None, &["ReservedDarkness"]);
    output.put("ReservedDarkness", reserved.min(output.num("Darkness")));
    output.put("UnreservedDarkness", output.num("Darkness") - output.num("ReservedDarkness"));
}

/// One pool of a skill's reservation (`pool.Mana`, `pool.Life`, `pool.Spirit`).
#[derive(Default)]
struct PoolValues {
    base_flat: f64,
    base_percent: f64,
    more: f64,
    inc: f64,
    efficiency: f64,
    efficiency_more: f64,
    reserved_flat: f64,
    reserved_percent: f64,
    count: Option<f64>,
}

/// `actor.reserved_<pool>Base`, `actor.reserved_<pool>Percent` and
/// `actor.uncancellable_<pool>Reservation`.
#[derive(Default)]
struct ActorReservation {
    base: BTreeMap<&'static str, f64>,
    percent: BTreeMap<&'static str, f64>,
    uncancellable: BTreeMap<&'static str, f64>,
}

/// `calcs.doActorLifeManaSpiritReservation(actor)`.
pub fn do_actor_life_mana_spirit_reservation(actor: &ActorRef) {
    let db = actor.mod_db();
    let output = actor.output();
    let breakdown = actor.breakdown();

    let mut reserved = ActorReservation::default();
    for pool in POOLS {
        reserved.base.insert(pool, 0.0);
        reserved.percent.insert(pool, 0.0);
    }
    reserved.percent.insert("Life", db.sum(ModType::Base, None, &["ExtraLifeReserved"]));
    reserved.uncancellable.insert("Life", db.sum(ModType::Base, None, &["ExtraLifeReserved"]));
    reserved.uncancellable.insert("Mana", db.sum(ModType::Base, None, &["ExtraManaReserved"]));
    reserved.uncancellable.insert("Spirit", db.sum(ModType::Base, None, &["ExtraSpiritReserved"]));
    if let Some(breakdown) = &breakdown {
        let mut bd = breakdown.borrow_mut();
        for pool in POOLS {
            bd.set(format!("{pool}Reserved"), Table::new().with("reservations", Table::new()));
        }
    }
    for skill in actor.active_skills() {
        reserve_skill(actor, &skill, &mut reserved);
    }

    let data = pob_data::global();
    for pool in POOLS {
        let max = output.num(pool);
        let low_perc = db.sum(ModType::Base, None, &[&format!("Low{pool}Percentage")]);
        let reserved_total = reserved.base[pool] + (max * reserved.percent[pool] / 100.0).ceil();
        let uncancellable = reserved.uncancellable.get(pool).copied().unwrap_or(0.0);
        output.put(format!("{pool}Reserved"), reserved_total.min(max));
        output.put(format!("{pool}Unreserved"), max - reserved_total);
        // The Lua takes the min with 0, so this is never positive.
        output.put(format!("{pool}UncancellableReservation"), uncancellable.min(0.0));
        output.put(format!("{pool}CancellableReservation"), 100.0 - uncancellable);
        if max > 0.0 {
            output.put(format!("{pool}ReservedPercent"), (reserved_total / max * 100.0).min(100.0));
            output.put(format!("{pool}UnreservedPercent"), (max - reserved_total) / max * 100.0);
            let threshold = if low_perc > 0.0 { low_perc } else { data.misc_num("LowPoolThreshold") };
            if (max - reserved_total) / max <= threshold {
                db.set_condition(format!("Low{pool}"), true);
            }
        }
        for value in db.list(None, &[&format!("GrantReserved{pool}AsAura")]) {
            let Some(m) = value.get("mod").as_mod() else { continue };
            let mut aura_mod = m.clone();
            aura_mod.value = Value::Num((aura_mod.num() * reserved_total.min(max)).floor());
            let payload = Table::new().with("mod", Value::Mod(Box::new(aura_mod)));
            db.add_mod(Mod::new("ExtraAura", ModType::List, payload));
        }
    }

    let mut extra = actor.extra.borrow_mut();
    for pool in POOLS {
        extra.set(format!("reserved_{pool}Base"), reserved.base[pool]);
        extra.set(format!("reserved_{pool}Percent"), reserved.percent[pool]);
        extra.set(format!("uncancellable_{pool}Reservation"), reserved.uncancellable.get(pool).copied().unwrap_or(0.0));
    }
}

/// The body of the skill loop of `calcs.doActorLifeManaSpiritReservation`.
fn reserve_skill(actor: &ActorRef, skill: &SkillRef, reserved: &mut ActorReservation) {
    let db = actor.mod_db();
    let output = actor.output();
    let breakdown = actor.breakdown();

    let active_in_weapon_set = skill.actor.upgrade().is_some_and(|a| Rc::ptr_eq(&a, actor)) || skill.data_flag("reservesInAllWeaponSets");
    let is_totem_and_ancestral_bond = skill.has_type(SkillType::SummonsTotem) && db.flag(None, &["AncestralBond"]);
    let has_reservation = (skill.has_type(SkillType::HasReservation) || skill.data_flag("SupportedByAutoexertion"))
        && !skill.has_type(SkillType::ReservationBecomesCost);
    if !active_in_weapon_set || !(has_reservation || is_totem_and_ancestral_bond) {
        return;
    }
    let skill_mod_list = skill.skill_mod_list();
    let skill_cfg = skill.skill_cfg().clone();
    let cfg = Some(&skill_cfg);
    let mult = floor_to(skill_mod_list.more(cfg, &["ReservationMultiplier"]), 4);
    let skill_name = skill_cfg.skill_name.clone().unwrap_or_default();
    let mut display_name = skill.granted_effect().name.clone();

    for (prefix, data_key) in [("Companion:", "spiritReservationPercent"), ("Spectre:", "spiritReservationFlat")] {
        if !skill_name.starts_with(prefix) {
            continue;
        }
        let Some(src) = skill.active_effect.src_instance.clone() else { continue };
        let display_effect = src.borrow().display_effect.as_ref().and_then(std::rc::Weak::upgrade);
        let (Some(display_effect), Some(minion)) = (display_effect, skill.minion()) else { continue };
        let Some(minion_data) = minion.minion_data() else { continue };
        let reservation = if prefix == "Companion:" { minion_data.companion_reservation } else { minion_data.spectre_reservation };
        skill.set_data(data_key, reservation);
        let renamed = format!("{prefix} {}", minion_data.name);
        // The Lua also renames the shared `grantedEffect` data table and the display
        // effect's `nameSpec`; only the breakdown label and the gem's `nameSpec` are kept here.
        if std::ptr::eq(display_effect.granted_effect, skill.granted_effect()) {
            display_name = renamed.clone();
        }
        src.borrow_mut().name_spec = renamed;
    }

    let level = skill.active_effect.granted_effect_level.borrow().clone().unwrap_or_default();
    let level_cost = level.value("cost").clone();
    let data_or_level = |key: &str| skill.data_num(key).or_else(|| level.opt_num(key)).unwrap_or(0.0);
    let mut mana = PoolValues { base_flat: data_or_level("manaReservationFlat"), ..Default::default() };
    let mut spirit = PoolValues { base_flat: data_or_level("spiritReservationFlat"), ..Default::default() };
    let mut life = PoolValues::default();
    spirit.base_flat += skill_mod_list.sum(ModType::Base, cfg, &["ExtraSpirit"]);
    if skill_mod_list.flag(cfg, &["ManaCostGainAsReservation"]) && level_cost.truthy() {
        spirit.base_flat = skill_mod_list.sum(ModType::Base, cfg, &["ManaCostBase"]) + level_cost.get("Mana").num_or(0.0);
    }
    spirit.base_percent = data_or_level("spiritReservationPercent");
    mana.base_percent = data_or_level("manaReservationPercent");
    life.base_flat = data_or_level("lifeReservationFlat");
    if skill_mod_list.flag(cfg, &["LifeCostGainAsReservation"]) && level_cost.truthy() {
        life.base_flat = skill_mod_list.sum(ModType::Base, cfg, &["LifeCostBase"]) + level_cost.get("Life").num_or(0.0);
    }
    life.base_percent = data_or_level("lifeReservationPercent");
    if skill.has_type(SkillType::IsBlasphemy) {
        let support = skill.active_effect.src_instance.as_ref().and_then(|src| src.borrow().support_effect.as_ref().and_then(std::rc::Weak::upgrade));
        let instances = support.as_ref().and_then(|s| s.is_supporting.as_ref().map(|list| list.borrow().len() as f64));
        if let Some(instances) = instances {
            for (name, values) in [("Mana", &mut mana), ("Life", &mut life), ("Spirit", &mut spirit)] {
                values.base_flat += skill.data_num(&format!("blasphemyReservationFlat{name}")).unwrap_or(0.0) * instances;
            }
        }
    }
    if skill_mod_list.flag(cfg, &["BloodMagicReserved"]) {
        life.base_flat += mana.base_flat;
        mana.base_flat = 0.0;
        move_data(skill, "ManaReservationFlatForced", "LifeReservationFlatForced");
        life.base_percent += mana.base_percent;
        mana.base_percent = 0.0;
        move_data(skill, "ManaReservationPercentForced", "LifeReservationPercentForced");
    }
    let spirit_to_life_reservation = skill_mod_list.sum(ModType::Base, cfg, &["LifeReservePercentPerSpirit"]);
    if spirit_to_life_reservation > 0.0 {
        life.base_percent += spirit.base_flat * spirit_to_life_reservation;
        spirit.base_flat = 0.0;
        life.base_percent += spirit.base_percent * spirit_to_life_reservation;
        spirit.base_percent = 0.0;
    }

    // `pairs(pool)` order; each pool only touches its own entries.
    for (name, values) in [("Mana", &mut mana), ("Life", &mut life), ("Spirit", &mut spirit)] {
        let reserved_names = [format!("{name}Reserved"), "Reserved".to_string()];
        let reserved_names: Vec<&str> = reserved_names.iter().map(String::as_str).collect();
        let efficiency_names = [format!("{name}ReservationEfficiency"), "ReservationEfficiency".to_string()];
        let efficiency_names: Vec<&str> = efficiency_names.iter().map(String::as_str).collect();
        values.more = skill_mod_list.more(cfg, &reserved_names);
        values.inc = skill_mod_list.sum(ModType::Inc, cfg, &reserved_names);
        values.efficiency = skill_mod_list.sum(ModType::Inc, cfg, &efficiency_names).max(-100.0);
        values.efficiency_more = skill_mod_list.more(cfg, &efficiency_names);
        actor.extra.borrow_mut().set(format!("{name}Efficiency"), values.efficiency);
        let scale = |base: f64| base * (100.0 + values.inc) / 100.0 * values.more / (1.0 + values.efficiency / 100.0) / values.efficiency_more;
        let reservable = values.more > 0.0 && values.inc > -100.0;
        if let Some(forced) = skill.data_num(&format!("{name}ReservationFlatForced")) {
            values.reserved_flat = forced;
        } else {
            let base_flat_val = values.base_flat * mult;
            values.reserved_flat = 0.0;
            if reservable && base_flat_val != 0.0 {
                values.reserved_flat = round_to(scale(base_flat_val), 0).max(0.0);
            }
        }
        if let Some(forced) = skill.data_num(&format!("{name}ReservationPercentForced")) {
            values.reserved_percent = forced;
        } else {
            let base_percent_val = values.base_percent * mult;
            values.reserved_percent = 0.0;
            if reservable && base_percent_val != 0.0 {
                values.reserved_percent = round_to(scale(base_percent_val), 2).max(0.0);
            }
        }
        if let Some(mines) = skill.active_mine_count.get() {
            values.reserved_flat *= mines;
            values.reserved_percent *= mines;
        }
        if skill.has_type(SkillType::MultipleReservation) || is_totem_and_ancestral_bond {
            let (active_skill_count, _) = get_active_skill_count(skill);
            values.count = Some(active_skill_count);
            let minion_free_spirit_count = skill_mod_list.sum(ModType::Base, cfg, &["MinionFreeSpiritCount"]);
            values.reserved_flat *= (active_skill_count - minion_free_spirit_count).max(0.0);
        }
        if skill_name == "Blood Sacrament"
            && let Some(stages) = skill.active_stage_count.get()
        {
            values.reserved_flat *= stages + 1.0;
            values.reserved_percent *= stages + 1.0;
        }
        if values.reserved_flat != 0.0 {
            skill.set_data(&format!("{name}ReservedBase"), values.reserved_flat);
            *reserved.base.get_mut(name).expect("pool") += values.reserved_flat;
            if let Some(breakdown) = &breakdown {
                let mut row = reservation_row(&display_name, Value::Num(values.base_flat), mult, values);
                row.set("count", values.count.map(|c| format!("x {}", num_to_string(c))));
                row.set("total", values.reserved_flat);
                push_reservation(breakdown, name, row);
            }
        }
        if values.reserved_percent != 0.0 {
            skill.set_data(&format!("{name}ReservedPercent"), values.reserved_percent);
            skill.set_data(&format!("{name}ReservedBase"), values.reserved_flat + (output.num(name) * values.reserved_percent / 100.0).ceil());
            *reserved.percent.get_mut(name).expect("pool") += values.reserved_percent;
            if let Some(breakdown) = &breakdown {
                let base = Value::Str(format!("{}%", num_to_string(values.base_percent)));
                let mut row = reservation_row(&display_name, base, mult, values);
                row.set("total", format!("{}%", num_to_string(values.reserved_percent)));
                push_reservation(breakdown, name, row);
            }
        }
        if skill_mod_list.flag(cfg, &["HasUncancellableReservation"]) {
            *reserved.uncancellable.entry(name).or_insert(0.0) += values.reserved_percent;
        }
    }
}

/// `skillData[to] = skillData[from]; skillData[from] = nil`.
fn move_data(skill: &SkillRef, from: &str, to: &str) {
    let value = skill.skill_data.borrow().value(from).clone();
    skill.set_data(to, value);
    skill.set_data(from, Value::Nil);
}

/// The fields shared by the flat and percent rows of `breakdown.<pool>Reserved.reservations`.
fn reservation_row(skill_name: &str, base: Value, mult: f64, values: &PoolValues) -> Table {
    let factor = |show: bool, v: f64| if show { Value::Str(format!("x {}", num_to_string(v))) } else { Value::Bool(false) };
    let mut row = Table::new();
    row.set("skillName", skill_name);
    row.set("base", base);
    row.set("mult", factor(mult != 1.0, mult));
    row.set("more", factor(values.more != 1.0, values.more));
    row.set("inc", factor(values.inc != 0.0, 1.0 + values.inc / 100.0));
    row.set("efficiency", factor(values.efficiency != 0.0, round_to(100.0 / (100.0 + values.efficiency), 4)));
    row.set("efficiencyMore", factor(values.efficiency_more != 1.0, values.efficiency_more));
    row
}

fn push_reservation(breakdown: &crate::breakdown::BreakdownRef, pool: &str, row: Table) {
    let mut bd = breakdown.borrow_mut();
    let entry = bd.entry(&format!("{pool}Reserved"));
    let list = entry.map.entry("reservations".to_string()).or_insert_with(|| Value::table(Table::new()));
    if let Some(list) = list.as_table_mut() {
        list.push(row);
    }
}
