//! Minion modifier databases (`initMinionModDB`, `addMinionModifiers`).

use std::rc::Rc;

use pob_core::common::round;
use pob_core::lua_fmt::num_to_string;
use pob_core::{Mod, ModFlag, ModType, SkillType, Value};

use super::src_mod;
use crate::calc_tools::val;
use crate::model::{ActorRef, Env, SkillRef, TableExt};
use crate::mod_store::{ModCfg, StoreRef};
use crate::setup::mod_db::init_mod_db;

/// `initMinionModDB(env, activeSkill)`: the minion's base stats (life, defences,
/// resistances), monster mods, item mods and the player-granted mods of the owning skill.
pub(crate) fn init_minion_mod_db(env: &Env, skill: &SkillRef) {
    let Some(minion) = skill.minion() else { return };
    let Some(info) = minion.minion.as_ref() else { return };
    let Some(minion_data) = info.minion_data else { return };
    let data = pob_data::global();
    let skill_flags = skill.skill_flags(env.is_calcs());
    let mod_db = &env.mod_db;
    let minion_db = minion.mod_db();
    let level = minion.level.get();
    let add = |m: Mod| minion_db.add_mod(Rc::new(m));
    let base = |name: &str, value: f64| add(src_mod(name, ModType::Base, value, "Base"));

    minion_db.set_multiplier("Level", level);
    init_mod_db(env, &minion_db);
    let mut base_life = misc_level_value(info.life_table, level) * minion_data.life;
    if info.hostile {
        base_life *= map_level_life_mult(env.enemy_level).unwrap_or(1.0);
    }
    base("Life", base_life.floor());
    if let Some(energy_shield) = minion_data.energy_shield {
        base("LifeConvertToEnergyShield", energy_shield * 100.0);
    }
    base("Armour", round(misc_level_value("monsterArmourTable", level) * minion_data.armour.unwrap_or(1.0)));
    base("Evasion", round(misc_level_value("monsterEvasionTable", level) * minion_data.evasion.unwrap_or(1.0)));
    if mod_db.flag(None, &["MinionAccuracyEqualsAccuracy"]) {
        let per_dex = mod_db.override_num(None, &["DexAccBonusOverride"]).unwrap_or_else(|| data.misc_num("AccuracyPerDexBase"));
        let accuracy = val(mod_db, "Accuracy", None) + val(mod_db, "Dex", None) * per_dex;
        add(src_mod("Accuracy", ModType::Base, accuracy, "Player"));
    } else {
        // Minions don't need Accuracy since patch 0.3.0.
        add(src_mod("CannotBeEvaded", ModType::Flag, 1.0, "Minion Attacks always hit"));
    }
    let crit_bonus = misc_entry("monsterConstants", "base_critical_hit_damage_bonus")
        + misc_entry("playerMinionIntrinsicStats", "base_critical_hit_damage_bonus");
    base("CritMultiplier", crit_bonus);
    if skill_flags.has("summonBeast") {
        base("FireResist", minion_data.companion_fire_resist);
        base("ColdResist", minion_data.companion_cold_resist);
        base("LightningResist", minion_data.companion_lightning_resist);
        base("ChaosResist", minion_data.companion_chaos_resist);
    } else {
        base("FireResist", minion_data.fire_resist);
        base("ColdResist", minion_data.cold_resist);
        base("LightningResist", minion_data.lightning_resist);
        base("ChaosResist", minion_data.chaos_resist);
    }
    base("ProjectileCount", 1.0);
    add(src_mod(
        "PhysicalHeavyStunBuildup",
        ModType::More,
        misc_entry("monsterConstants", "physical_hit_damage_stun_multiplier_+%_final_from_ot"),
        "Physical Damage",
    ));
    add(src_mod("EnemyHeavyStunBuildup", ModType::More, misc_entry("monsterConstants", "melee_hit_damage_stun_multiplier_+%_final_from_ot"), "Melee Damage")
        .with_flags(ModFlag::Melee));
    add(src_mod("Damage", ModType::More, info.hidden_damage_fixup * 100.0, "Hidden Level Scaling"));
    for m in &minion_data.mod_list {
        add(m.clone());
    }
    minion_db.add_list(skill.extra_skill_mod_list.borrow().iter());
    if let Some(talisman) = env.talisman_mod_list.borrow().as_ref() {
        minion_db.add_list(&talisman.mods());
    }
    if let Some(iron_mass) = env.the_iron_mass.borrow().as_ref().filter(|_| info.minion_type == "RaisedSkeleton") {
        minion_db.add_list(&iron_mass.mods());
    }
    if skill.data_flag("minionUseBowAndQuiver") {
        add_bow_and_quiver_mods(env, &minion_db);
    }
    if info.item_set.is_some() || info.uses.is_some() {
        add_item_mods(env, &minion, &minion_db);
    }
    let player_stat = |stat: &str| val(mod_db, stat, None);
    if mod_db.flag(None, &["StrengthAddedToMinions"]) {
        add(src_mod("Str", ModType::Base, round(player_stat("Str")), "Player"));
    }
    let companion = skill.has_type(SkillType::Companion);
    if mod_db.flag(None, &["StrengthAddedToCompanions"]) && companion {
        add(src_mod("Str", ModType::Base, round(player_stat("Str")), "Sturdy Ally"));
    }
    if mod_db.flag(None, &["HalfStrengthAddedToMinions"]) {
        add(src_mod("Str", ModType::Base, round(player_stat("Str") * 0.5), "Player"));
    }
    if mod_db.flag(None, &["DexterityAddedToMinions"]) {
        add(src_mod("Dex", ModType::Base, round(player_stat("Dex")), "Dead can Dance"));
    }
    if mod_db.flag(None, &["DexterityAddedToCompanions"]) && companion {
        add(src_mod("Dex", ModType::Base, round(player_stat("Dex")), "Tandem Assault"));
    }
}

/// The player's bow mods and scaled quiver mods for minions that use them.
fn add_bow_and_quiver_mods(env: &Env, minion_db: &StoreRef) {
    let player = &env.player;
    if player.weapon_data1().borrow().opt_str("type") == Some("Bow") {
        if let Some(bow) = player.item("Weapon 1") {
            let slot_one = bow.mod_lists[0].slot_mod_list.as_ref().and_then(|lists| lists.first());
            minion_db.add_list(slot_one.into_iter().flatten());
        }
    }
    let Some(quiver) = player.item("Weapon 2").filter(|i| i.item_type == "Quiver") else { return };
    let quiver_effect_mod = player.mod_db().sum(ModType::Inc, None, &["EffectOfBonusesFromQuiver"]) / 100.0;
    if quiver_effect_mod <= 0.0 {
        return;
    }
    let source = format!("Many Sources:{}% Quiver Bonus Effect", num_to_string(quiver_effect_mod * 100.0));
    for m in quiver.mod_lists[0].mod_list.iter().flatten() {
        let mut copy = (**m).clone();
        copy.source = Some(source.clone());
        minion_db.scale_add_mod(&Rc::new(copy), quiver_effect_mod, false);
    }
}

/// The items in the slots the minion uses, from its own item set or the player's gear.
/// Slots are visited in `orderedSlots` order (the Lua iterates `itemsTab.slots` with `pairs`).
fn add_item_mods(env: &Env, minion: &ActorRef, minion_db: &StoreRef) {
    let Some(info) = minion.minion.as_ref() else { return };
    let items_tab = &env.build.items_tab;
    for slot in &items_tab.ordered_slots {
        // The Lua indexes `minion.uses` without a nil check; a missing table uses nothing.
        if !info.uses.as_ref().is_some_and(|uses| uses.contains(&slot.slot_name)) {
            continue;
        }
        let mut slot_name = slot.slot_name.clone();
        let item = match &info.item_set {
            Some(item_set) => {
                if slot.weapon_set == Some(1) && item_set.use_second_weapon_set {
                    slot_name.push_str(" Swap");
                }
                item_set.slots.get(&slot_name).and_then(|id| items_tab.item(*id))
            }
            None => env.player.item(&slot_name),
        };
        let Some(item) = item else { continue };
        minion.item_list.borrow_mut().insert(slot_name, item.clone());
        minion_db.add_list(item.mod_list_for_slot(slot.slot_num));
    }
}

/// `addMinionModifiers(modList, skillCfg, minion)`: the `MinionModifier` mods for the
/// minion's type.
pub(crate) fn add_minion_modifiers(mod_list: &StoreRef, cfg: &ModCfg, minion: &ActorRef) {
    let minion_type = minion.minion.as_ref().map(|m| m.minion_type.as_str());
    for value in mod_list.list(Some(cfg), &["MinionModifier"]) {
        let ty = value.get("type").as_str();
        if ty.is_some() && ty != minion_type {
            continue;
        }
        if let Some(m) = value.get("mod").as_mod() {
            minion.mod_db().add_mod(Rc::new(m.clone()));
        }
    }
}

/// `data[table][level]` for the level-indexed `Data/Misc.lua` tables.
fn misc_level_value(table: &str, level: f64) -> f64 {
    pob_data::global().misc.get(table).map_or(Value::Nil, |t| t.idx(level as usize).clone()).num_or(f64::NAN)
}

/// `data[table][key]` for the keyed `Data/Misc.lua` tables.
fn misc_entry(table: &str, key: &str) -> f64 {
    pob_data::global().misc.get(table).map_or(0.0, |t| t.get(key).num_or(0.0))
}

/// `data.mapLevelLifeMult[level]`.
fn map_level_life_mult(level: f64) -> Option<f64> {
    let table = pob_data::global().misc.get("mapLevelLifeMult")?;
    table.get(&num_to_string(level)).as_num().or_else(|| table.idx(level as usize).as_num())
}
