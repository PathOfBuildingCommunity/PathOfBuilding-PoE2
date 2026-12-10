//! `Modules/CalcPerform.lua`. `calcs.perform` is one long Lua function; its sections are
//! split into modules that run in the Lua order against a shared [`Ctx`] holding the Lua
//! function's locals. The per-actor helpers above it live in [`actor`].

mod actor;
mod buffs;
mod curses;
mod exports;
mod flasks;
mod items;
mod late;
mod minion_buffs;
mod party;
mod passes;
mod prologue;
mod skill_buffs;

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use pob_core::{Mod, ModTag, ModType, TagType, Value};

pub use actor::action_speed_mod;
pub use passes::gem_group_count;

use crate::breakdown::BreakdownRef;
use crate::mod_store::{ModCfg, ModRef, ModStore, StoreRef};
use crate::model::{BuffExports, Env, OutputRef, SkillRef};
use party::PartyBuffs;

/// `calcs.perform(env, skipEHP)`: buffs, auras, curses, minions and the offence and
/// defence passes for the main skill.
pub fn perform(env: &Rc<Env>, skip_ehp: bool) {
    let mut ctx = prologue::start(env, skip_ehp);
    prologue::skill_pass(&mut ctx);
    prologue::init_breakdown(&mut ctx);
    items::slot_effects(&ctx);
    flasks::merge_flasks_and_charms(&mut ctx);
    items::attributes_and_requirements(&ctx);
    buffs::heralds_and_ground(&ctx);
    buffs::combine(&mut ctx);
    minion_buffs::ally_buffs(&mut ctx);
    flasks::merge_recovery_flasks(&mut ctx);
    curses::process(&mut ctx);
    late::process(&mut ctx);
    passes::run(&mut ctx);
}

/// A curse waiting for a slot (`curses[i]` in the Lua).
#[derive(Clone, Debug, Default)]
struct Curse {
    name: String,
    priority: f64,
    is_mark: bool,
    ignore_curse_limit: bool,
    socketed_curses_hex_limit: bool,
    mod_list: Option<Vec<ModRef>>,
    buff_mod_list: Option<Vec<ModRef>>,
    minion_buff_mod_list: Option<Vec<ModRef>>,
}

/// Flask and charm effect sums shared by the flask passes.
#[derive(Default)]
struct FlaskEffects {
    effect_inc: f64,
    effect_inc_magic: f64,
    effect_inc_non_player: f64,
    effect_inc_magic_non_player: f64,
    flasks_apply_to_minion: bool,
    quick_silver_applies_to_allies: bool,
    total_rate_inc: f64,
    dur_inc: f64,
}

/// The locals of `calcs.perform`.
struct Ctx<'a> {
    env: &'a Rc<Env>,
    skip_ehp: bool,
    calcs: bool,
    mod_db: StoreRef,
    enemy_db: StoreRef,
    output: OutputRef,
    breakdown: Option<BreakdownRef>,
    main_skill: SkillRef,
    party: PartyBuffs,
    has_guaranteed_bonechill: bool,
    non_unique_flasks_apply_to_minion: bool,
    flask: FlaskEffects,
    buffs: BTreeMap<String, Vec<ModRef>>,
    /// Buff names whose mod list has `notBuff` set.
    not_buff: BTreeSet<String>,
    guards: BTreeMap<String, Vec<ModRef>>,
    minion_buffs: BTreeMap<String, Vec<ModRef>>,
    debuffs: BTreeMap<String, Vec<ModRef>>,
    curses: Vec<Curse>,
    minion_curses: Vec<Curse>,
    link_skills: Vec<String>,
    curse_slots: Vec<Curse>,
    /// `buffExports`, kept only when the party tab exports them.
    exports: Option<BuffExports>,
}

impl Ctx<'_> {
    fn skill_flag(&self, skill: &SkillRef, flag: &str) -> bool {
        skill.has_flag(self.calcs, flag)
    }

    fn main_flag(&self, flag: &str) -> bool {
        self.main_skill.has_flag(self.calcs, flag)
    }

    fn main_cfg(&self) -> ModCfg {
        self.main_skill.skill_cfg().clone()
    }

    fn minion(&self) -> Option<crate::model::ActorRef> {
        self.env.minion()
    }
}

/// `srcList:ScaleAddList(mods, scale)` into a fresh list.
fn scaled(mods: &[ModRef], scale: f64) -> Vec<ModRef> {
    scaled_with(mods, scale, false)
}

fn scaled_with(mods: &[ModRef], scale: f64, round_to_nearest: bool) -> Vec<ModRef> {
    let list = ModStore::new_list(None);
    list.scale_add_list(mods, scale, round_to_nearest);
    list.mods()
}

/// `name:gsub(" ", "")`.
fn compact(name: &str) -> String {
    name.replace(' ', "")
}

/// `name:gsub("%s+", "")`.
fn strip_whitespace(name: &str) -> String {
    name.split_whitespace().collect()
}

fn src_mod(name: impl Into<String>, ty: ModType, value: impl Into<Value>, source: &str) -> Mod {
    Mod::new(name, ty, value).with_source(source)
}

fn cond_tag(var: &str) -> ModTag {
    ModTag::new(TagType::Condition).with("var", var)
}

fn global_effect(effect_type: &str) -> ModTag {
    ModTag::new(TagType::GlobalEffect).with("effectType", effect_type)
}

fn list_mod(value: &Value) -> Option<Mod> {
    value.get("mod").as_mod().cloned()
}

/// The `ExtraAuraEffect`/`ExtraLinkEffect` pattern: the list's mods, with mods of equal
/// parameters summed into one copy.
fn summed_extra_mods(values: &[Value]) -> Vec<Mod> {
    let mut out: Vec<Mod> = Vec::new();
    for value in values {
        let Some(m) = list_mod(value) else { continue };
        if let Some(existing) = out.iter_mut().find(|e| pob_core::modifier::compare_mod_params(e, &m)) {
            existing.value = Value::Num(existing.value.num_or(0.0) + m.value.num_or(0.0));
            continue;
        }
        out.push(m);
    }
    out
}

fn to_refs(mods: Vec<Mod>) -> Vec<ModRef> {
    mods.into_iter().map(Rc::new).collect()
}
