//! Active skills (`activeSkill` tables built by `calcs.createActiveSkill`).

use std::cell::{Cell, Ref, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::{Rc, Weak};

use pob_core::{SkillType, Table};
use pob_data::{Gem, GrantedEffect};

use super::actor::{Actor, ActorRef};
use super::build::GroupRef;
use super::effect::{EffectRef, SkillFlags, SkillFlagsRef};
use super::table::TableExt;
use crate::mod_store::{ModCfg, ModRef, SkillTypes, StoreRef};

pub type SkillRef = Rc<ActiveSkill>;

/// `skillData.totemBase`: the effect whose stats define the totem.
#[derive(Clone, Copy, Debug)]
pub struct TotemBase {
    pub granted_effect: &'static GrantedEffect,
    pub gem_data: &'static Gem,
    pub skill_level: Option<f64>,
}

/// An entry of `activeSkill.buffList`: mods with a `GlobalEffect` tag, grouped by effect.
#[derive(Clone, Debug, Default)]
pub struct Buff {
    /// `"Buff"`, `"Aura"`, `"Debuff"`, `"Curse"`, ...
    pub ty: String,
    pub name: String,
    pub allow_totem_buff: bool,
    pub cond: Option<String>,
    pub enemy_cond: Option<String>,
    pub stack_var: Option<String>,
    pub stack_limit: Option<f64>,
    pub stack_limit_var: Option<String>,
    pub apply_not_player: bool,
    pub apply_minions: bool,
    pub apply_allies: bool,
    pub active_skill_buff: bool,
    pub mod_list: Vec<ModRef>,
}

pub struct ActiveSkill {
    pub active_effect: EffectRef,
    pub support_list: Vec<EffectRef>,
    pub actor: Weak<Actor>,
    /// The skill that summoned this skill's actor (minion skills).
    pub summon_skill: Option<Weak<ActiveSkill>>,
    pub socket_group: Option<GroupRef>,
    pub skill_types: SkillTypes,
    pub minion_skill_types: Option<BTreeSet<SkillType>>,
    pub effect_list: RefCell<Vec<EffectRef>>,
    pub slot_name: RefCell<Option<String>>,
    /// `skillData`: open-ended per-skill values (`SkillData` mods, level data, ...).
    pub skill_data: RefCell<Table>,
    pub totem_base: RefCell<Option<TotemBase>>,
    pub buff_list: RefCell<Vec<Buff>>,
    pub skill_cfg: RefCell<ModCfg>,
    pub weapon1_cfg: RefCell<Option<ModCfg>>,
    pub weapon2_cfg: RefCell<Option<ModCfg>>,
    /// The other `<name>Cfg` fields offence stores on the skill (`dotCfg`, `decayCfg`,
    /// `dot<Type>Cfg`), keyed by `<name>`; the Calcs tab queries modifiers with them.
    pub named_cfgs: RefCell<BTreeMap<String, ModCfg>>,
    pub weapon1_flags: Cell<u64>,
    pub weapon2_flags: Cell<u64>,
    pub skill_mod_list: RefCell<Option<StoreRef>>,
    pub base_skill_mod_list: RefCell<Option<StoreRef>>,
    pub extra_skill_mod_list: RefCell<Vec<ModRef>>,
    pub skill_part: Cell<Option<f64>>,
    pub skill_part_name: RefCell<Option<String>>,
    pub disable_reason: RefCell<Option<String>>,
    /// The support effect that triggers this skill.
    pub triggered_by: RefCell<Option<EffectRef>>,
    pub skill_totem_id: Cell<Option<f64>>,
    pub active_mine_count: Cell<Option<f64>>,
    pub active_stage_count: Cell<Option<f64>>,
    pub minion_list: RefCell<Vec<String>>,
    pub minion: RefCell<Option<ActorRef>>,
    pub info_message: RefCell<Option<String>>,
    pub info_message2: RefCell<Option<String>>,
    pub info_trigger: RefCell<Option<String>>,
    /// Fields the later calculation stages add to the skill (`conversionTable`, `dotCfg`, ...)
    /// that have no typed home yet.
    pub extra: RefCell<Table>,
}

impl ActiveSkill {
    pub fn new(
        active_effect: EffectRef,
        support_list: Vec<EffectRef>,
        actor: &ActorRef,
        socket_group: Option<GroupRef>,
        summon_skill: Option<&SkillRef>,
        skill_types: SkillTypes,
    ) -> Self {
        Self {
            active_effect,
            support_list,
            actor: Rc::downgrade(actor),
            summon_skill: summon_skill.map(Rc::downgrade),
            socket_group,
            skill_types,
            minion_skill_types: None,
            effect_list: RefCell::default(),
            slot_name: RefCell::default(),
            skill_data: RefCell::default(),
            totem_base: RefCell::default(),
            buff_list: RefCell::default(),
            skill_cfg: RefCell::default(),
            weapon1_cfg: RefCell::default(),
            weapon2_cfg: RefCell::default(),
            named_cfgs: RefCell::default(),
            weapon1_flags: Cell::new(0),
            weapon2_flags: Cell::new(0),
            skill_mod_list: RefCell::default(),
            base_skill_mod_list: RefCell::default(),
            extra_skill_mod_list: RefCell::default(),
            skill_part: Cell::new(None),
            skill_part_name: RefCell::default(),
            disable_reason: RefCell::default(),
            triggered_by: RefCell::default(),
            skill_totem_id: Cell::new(None),
            active_mine_count: Cell::new(None),
            active_stage_count: Cell::new(None),
            minion_list: RefCell::default(),
            minion: RefCell::default(),
            info_message: RefCell::default(),
            info_message2: RefCell::default(),
            info_trigger: RefCell::default(),
            extra: RefCell::default(),
        }
    }

    pub fn actor(&self) -> ActorRef {
        self.actor.upgrade().expect("skill outlived its actor")
    }

    pub fn summon_skill(&self) -> Option<SkillRef> {
        self.summon_skill.as_ref().and_then(Weak::upgrade)
    }

    pub fn granted_effect(&self) -> &'static GrantedEffect {
        self.active_effect.granted_effect
    }

    pub fn has_type(&self, ty: SkillType) -> bool {
        self.skill_types.borrow().contains(&ty)
    }

    /// The skill flags of the mode's stat set (`activeEffect.statSet[Calcs].skillFlags`).
    pub fn skill_flags_ref(&self, calcs: bool) -> SkillFlagsRef {
        self.active_effect
            .stat_set_for(calcs)
            .as_ref()
            .map(|s| s.skill_flags.clone())
            .unwrap_or_default()
    }

    pub fn skill_flags(&self, calcs: bool) -> SkillFlags {
        self.skill_flags_ref(calcs).borrow().clone()
    }

    pub fn has_flag(&self, calcs: bool, flag: &str) -> bool {
        self.skill_flags_ref(calcs).borrow().has(flag)
    }

    /// `activeSkill.skillModList`, set by `buildActiveSkillModList`.
    pub fn skill_mod_list(&self) -> StoreRef {
        self.skill_mod_list.borrow().clone().expect("skill mod list not built")
    }

    pub fn base_skill_mod_list(&self) -> Option<StoreRef> {
        self.base_skill_mod_list.borrow().clone()
    }

    pub fn skill_cfg(&self) -> Ref<'_, ModCfg> {
        self.skill_cfg.borrow()
    }

    /// `skillData[key]` as a number.
    pub fn data_num(&self, key: &str) -> Option<f64> {
        self.skill_data.borrow().opt_num(key)
    }

    /// Lua truthiness of `skillData[key]`.
    pub fn data_flag(&self, key: &str) -> bool {
        self.skill_data.borrow().flag(key)
    }

    pub fn set_data(&self, key: &str, value: impl Into<pob_core::Value>) {
        self.skill_data.borrow_mut().set(key, value);
    }

    pub fn minion(&self) -> Option<ActorRef> {
        self.minion.borrow().clone()
    }

    pub fn same_group(&self, other: &ActiveSkill) -> bool {
        match (&self.socket_group, &other.socket_group) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        }
    }
}

impl std::fmt::Debug for ActiveSkill {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ActiveSkill").field("effect", &self.active_effect.granted_effect.id).finish()
    }
}
