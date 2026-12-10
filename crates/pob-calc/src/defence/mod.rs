//! `Modules/CalcDefence.lua`.

mod basics;
mod ehp;

pub use basics::{armour_reduction, armour_reduction_f, deflect_chance, hit_chance, monster_hit_chance};
pub use ehp::{DamageParts, Pools, apply_dmg_taken_conversion, build_defence_estimations, reduce_pools_by_damage, taken_hit_from_damage};

mod block;
mod misc;
mod pools;
mod primary;
mod recovery;
mod resists;

pub use pools::{do_actor_darkness, do_actor_life_mana_spirit, do_actor_life_mana_spirit_reservation};

use std::rc::Rc;

use pob_core::{Table, Value};

use crate::model::{ActorRef, Env, OutputRef, SkillRef};

/// Damage types in conversion order (`dmgTypeList`).
pub(crate) const DMG_TYPE_LIST: [&str; 5] = ["Physical", "Lightning", "Cold", "Fire", "Chaos"];
/// `resistTypeList`.
pub(crate) const RESIST_TYPE_LIST: [&str; 4] = ["Fire", "Cold", "Lightning", "Chaos"];
/// The armour item slots the defence passes read, in the Lua's order.
pub(crate) const ARMOUR_SLOTS: [&str; 6] = ["Helmet", "Gloves", "Boots", "Body Armour", "Weapon 2", "Weapon 3"];

/// `isElemental[damageType]`.
pub(crate) fn is_elemental(damage_type: &str) -> bool {
    matches!(damage_type, "Fire" | "Cold" | "Lightning")
}

/// Reads and writes of `actor.output` through the shared reference. Each call borrows
/// only for its own duration, so mod queries that read the output can run in between.
pub(crate) trait OutputAccess {
    /// `output[key] or 0`.
    fn num(&self, key: &str) -> f64;
    /// `output[key]` when it is a number.
    fn opt(&self, key: &str) -> Option<f64>;
    /// Lua truthiness of `output[key]`.
    fn truthy(&self, key: &str) -> bool;
    /// `output[key] = value`.
    fn put(&self, key: impl Into<String>, value: impl Into<Value>);
}

impl OutputAccess for OutputRef {
    fn num(&self, key: &str) -> f64 {
        self.borrow().num(key)
    }

    fn opt(&self, key: &str) -> Option<f64> {
        self.borrow().get(key)
    }

    fn truthy(&self, key: &str) -> bool {
        self.borrow().flag(key)
    }

    fn put(&self, key: impl Into<String>, value: impl Into<Value>) {
        self.borrow_mut().set(key, value);
    }
}

/// `data[key]` as a list of strings (`data.ailmentTypeList`, ...).
pub(crate) fn data_string_list(key: &str) -> Vec<String> {
    let list = pob_data::global().constant(key);
    list.as_table().map(|t| t.seq.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default()
}

/// `calcs.defence(env, actor)`: life, mana, defences and damage taken outputs.
pub fn defence(env: &Env, actor: &ActorRef) {
    let output = actor.output();
    output.put("ActionSpeedMod", crate::perform::action_speed_mod(actor));

    primary::armour_item_outputs(actor);
    resists::resistances(actor);

    if let Some(breakdown) = actor.breakdown() {
        let mut bd = breakdown.borrow_mut();
        for stat in ["Ward", "EnergyShield", "Armour", "Evasion", "Life", "Mana", "Spirit"] {
            bd.set(stat, Table::new().with("slots", Table::new()));
        }
    }
    let is_minion = env.minion().is_some_and(|m| Rc::ptr_eq(&m, actor));
    if is_minion || Rc::ptr_eq(&env.player, actor) {
        do_actor_life_mana_spirit(actor, true);
        do_actor_life_mana_spirit_reservation(actor);
    }

    block::block(env, actor);
    primary::defence_conversions(actor);
    primary::primary_defences(env, actor);
    let spell_suppression_chance = block::suppression_and_dodge(env, actor);

    do_actor_life_mana_spirit(actor, false);
    do_actor_life_mana_spirit_reservation(actor);
    do_actor_darkness(actor);

    recovery::recovery(actor);
    misc::misc(actor, spell_suppression_chance);
}

/// `calcs.getActiveSkillCount(activeSkill)`: `(count, enabled)` of the skill's gem.
pub fn get_active_skill_count(skill: &SkillRef) -> (f64, bool) {
    let Some(group) = skill.socket_group.as_ref() else { return (1.0, true) };
    let group = group.borrow();
    if let Some(count) = group.group_count {
        return (count, true);
    }
    let data = pob_data::global();
    let active = skill.active_effect.granted_effect;
    for gem in &group.gem_list {
        let gem = gem.borrow();
        let Some(gem_data) = gem.gem_data else { continue };
        // PoE2 gem data has no Vaal gems, so the Lua `vaalGem` branch never runs.
        let is = |id: &String| data.skills.get(id).is_some_and(|e| std::ptr::eq(e, active));
        let primary = data.gem_effect(gem_data).filter(|e| std::ptr::eq(*e, active) && !e.support).is_some();
        if primary || gem_data.additional_granted_effects.iter().any(is) {
            return (gem.count, true);
        }
    }
    (1.0, true)
}
