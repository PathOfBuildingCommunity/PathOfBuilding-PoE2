//! `Modules/CalcOffence.lua`: `calcs.offence(env, actor, activeSkill)`, split into one
//! module per section of the Lua function. Each section runs in the Lua statement
//! order against a shared [`Ctx`] that holds the Lua function's locals.

mod accuracy;
mod ailments;
mod boost;
mod combine;
mod conversion;
mod costs;
mod crit;
mod deployables;
mod dot;
mod dps;
mod duration;
mod helpers;
mod hit;
mod hit_average;
mod hit_damage;
mod hit_leech;
mod leech_combined;
mod leech_roll;
mod hit_pvp;
mod hit_resist;
mod passes;
mod pre_damage;
mod self_hit;
mod setup;
mod setup_conversions;
mod setup_repeats;
mod skill_stats;
mod speed;
mod speed_combine;
#[cfg(test)]
mod tests;
mod trauma;
mod warcry;

use std::cell::RefCell;
use std::rc::Rc;

use pob_core::{Table, Value};

use crate::breakdown::BreakdownRef;
use crate::mod_store::{ModCfg, StoreRef};
use crate::model::{ActiveSkill, ActorRef, Env, OutputRef, SkillFlagsRef, SkillRef};

pub use helpers::{SkillCooldown, calc_skill_cooldown, calc_skill_duration};
pub(crate) use hit_leech::LeechPassData;
pub(crate) use leech_combined::LeechBreakdownData;
pub(crate) use leech_roll::RollData;

/// `calcs.offence(env, actor, activeSkill)`: the damage, speed and ailment outputs of a skill.
pub fn offence(env: &Env, actor: &ActorRef, active_skill: &SkillRef) {
    let mut ctx = Ctx::new(env, actor, active_skill);
    {
        let mut flags = ctx.skill_flags.borrow_mut();
        if active_skill.data_flag("showAverage") {
            flags.set("showAverage", true);
        } else {
            flags.set("notAverage", true);
        }
    }
    if ctx.skill_flags.borrow().has("disable") {
        ctx.output.borrow_mut().set("CombinedDPS", 0.0);
        return;
    }
    setup::run(&mut ctx);
    skill_stats::run(&mut ctx);
    duration::run(&mut ctx);
    costs::run(&mut ctx);
    pre_damage::run(&mut ctx);
    conversion::run(&mut ctx);
    passes::build(&mut ctx);
    speed::run(&mut ctx);
    for pass in ctx.passes.clone().iter() {
        warcry::run_pass(&mut ctx, pass);
        crit::run_pass(&mut ctx, pass);
        hit::run_pass(&mut ctx, pass);
    }
    combine::run(&mut ctx);
    ailments::run(&mut ctx);
    dot::run(&mut ctx);
    dps::run(&mut ctx);
}

/// The locals of `calcs.offence` shared between its sections.
pub(crate) struct Ctx<'a> {
    pub env: &'a Env,
    pub actor: &'a ActorRef,
    pub skill: &'a SkillRef,
    pub mod_db: StoreRef,
    pub enemy_db: StoreRef,
    /// `actor.output`; inside a pass loop the Lua calls this `globalOutput`.
    pub output: OutputRef,
    /// `actor.breakdown`; inside a pass loop the Lua calls this `globalBreakdown`.
    pub breakdown: Option<BreakdownRef>,
    pub skill_mod_list: StoreRef,
    pub skill_flags: SkillFlagsRef,
    /// `activeSkill.skillCfg` (shallow copy: `skill_cond` and `skill_types` stay shared).
    pub skill_cfg: ModCfg,
    /// `env.mode == "CALCS"`.
    pub calcs: bool,
    /// `isAttack`, set by the skill type stats section.
    pub is_attack: bool,
    pub debuff_duration_mult: f64,
    /// `costs`, in `costs.order`.
    pub costs: Vec<Cost>,
    pub monster_life: f64,
    /// `canDeal[damageType]`, in [`DMG_TYPES`] order.
    pub can_deal: [bool; 5],
    /// `activeSkill.conversionTable`, indexed by source damage type.
    pub conversion_table: [ConversionRow; 5],
    /// `activeSkill.gainTable[from][to]`; `None` is a missing (nil) entry.
    pub gain_table: [[Option<f64>; 5]; 5],
    /// `passList`.
    pub passes: Rc<[Pass]>,
    pub quantity_multiplier: f64,
}

impl<'a> Ctx<'a> {
    fn new(env: &'a Env, actor: &'a ActorRef, skill: &'a SkillRef) -> Self {
        let calcs = env.is_calcs();
        Ctx {
            env,
            actor,
            skill,
            mod_db: actor.mod_db(),
            enemy_db: actor.enemy().expect("actor has an enemy").mod_db(),
            output: actor.output(),
            breakdown: actor.breakdown(),
            skill_mod_list: skill.skill_mod_list(),
            skill_flags: skill.skill_flags_ref(calcs),
            skill_cfg: skill.skill_cfg().clone(),
            calcs,
            is_attack: false,
            debuff_duration_mult: 1.0,
            costs: Vec::new(),
            monster_life: 0.0,
            can_deal: [true; 5],
            conversion_table: Default::default(),
            gain_table: [[None; 5]; 5],
            passes: Rc::from(Vec::new()),
            quantity_multiplier: 1.0,
        }
    }

    pub fn flag(&self, name: &str) -> bool {
        self.skill_flags.borrow().has(name)
    }

    pub fn set_flag(&self, name: &str, value: bool) {
        self.skill_flags.borrow_mut().set(name, value);
    }

    /// `canDeal[damageType]`.
    pub fn can_deal(&self, damage_type: &str) -> bool {
        self.can_deal[dmg_index(damage_type)]
    }

    /// `combineStat(stat, mode, ...)`: combines the main and off hand values into the
    /// skill output.
    pub fn combine_stat(&self, stat: &str, mode: Combine) {
        passes::combine_stat(self, stat, mode);
    }
}

/// `dmgTypeList`: damage types in conversion order.
/// The `colorCodes` entries used by the offence breakdowns.
pub(crate) mod color {
    pub const CUSTOM: &str = "^x5CF0BB";
    pub const NEGATIVE: &str = "^xDD0022";
}

pub(crate) const DMG_TYPES: [&str; 5] = ["Physical", "Lightning", "Cold", "Fire", "Chaos"];

/// Index of a damage type in [`DMG_TYPES`].
pub(crate) fn dmg_index(damage_type: &str) -> usize {
    DMG_TYPES.iter().position(|t| *t == damage_type).expect("damage type")
}

/// A row of `activeSkill.conversionTable`: the share converted to each damage type and
/// the unconverted share (`mult`).
#[derive(Clone, Copy, Default)]
pub(crate) struct ConversionRow {
    pub to: [f64; 5],
    pub mult: f64,
}

/// `isElemental[damageType]`.
pub(crate) fn is_elemental(damage_type: &str) -> bool {
    matches!(damage_type, "Fire" | "Cold" | "Lightning")
}

/// A damage pass (`passList` entry): the main hand, the off hand, or the skill itself.
pub(crate) struct Pass {
    pub label: &'static str,
    source: PassSource,
    pub cfg: ModCfg,
    pub output: OutputRef,
    pub breakdown: Option<BreakdownRef>,
}

enum PassSource {
    /// Spells and other non-attacks use the skill's own `skillData` table.
    SkillData,
    /// Attacks use a copy of the weapon data.
    Weapon(RefCell<Table>),
}

impl Pass {
    /// `pass.source`. For non-attacks this is `activeSkill.skillData` itself, so writes
    /// reach the skill.
    pub fn source<'s>(&'s self, skill: &'s ActiveSkill) -> &'s RefCell<Table> {
        match &self.source {
            PassSource::SkillData => &skill.skill_data,
            PassSource::Weapon(t) => t,
        }
    }
}

/// The modes of `combineStat` that the Lua calls (its `"ADD"` branch is never used).
/// `Chance` and `ChanceAilment` carry the stat named by the Lua's extra argument.
#[derive(Clone, Copy)]
pub(crate) enum Combine {
    Or,
    Average,
    Crit,
    HarmonicMean,
    Chance(&'static str),
    ChanceAilment(&'static str),
    Dps,
}

/// An entry of the `costs` table.
#[derive(Clone)]
pub(crate) struct Cost {
    /// The `costs` key (`"Mana"`, `"ManaPercent"`, `"ManaPerMinute"`, ...).
    pub resource: &'static str,
    /// `type`: the pool paid from.
    pub ty: &'static str,
    pub upfront: bool,
    pub percent: bool,
    pub unaffected_by_generic_cost_mults: bool,
    pub text: &'static str,
    pub base_cost: f64,
    /// `baseCostRaw`; only the Mana entry starts with it set.
    pub base_cost_raw: Option<f64>,
    pub total_cost: f64,
    pub base_cost_no_mult: f64,
    pub final_base_cost: f64,
}

/// `t_insert(breakdown[stat], line)` for a breakdown entry made of lines.
pub(crate) fn push_line(breakdown: &BreakdownRef, stat: &str, line: impl Into<String>) {
    breakdown.borrow_mut().entry(stat).push(Value::Str(line.into()));
}
