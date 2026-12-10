//! Skill effects: an active or support gem's granted effect at a level and quality
//! (`activeEffect`, `supportEffect` in the Lua).

use std::cell::{Cell, Ref, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;

use pob_core::Table;
use pob_data::{Gem, GrantedEffect, StatSet};

use super::build::GemRef;
use crate::mod_store::Tabulated;

/// Support effects are shared between every skill they support, and their
/// `superseded`/`isSupporting` state is updated in place, so effects are reference counted.
pub type EffectRef = Rc<SkillEffect>;

/// `skillFlags`: the set of flags whose Lua value is `true`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SkillFlags(BTreeSet<String>);

pub type SkillFlagsRef = Rc<RefCell<SkillFlags>>;

impl SkillFlags {
    pub fn has(&self, flag: &str) -> bool {
        self.0.contains(flag)
    }

    /// `skillFlags[flag] = value` (a falsy value clears the flag).
    pub fn set(&mut self, flag: impl Into<String>, value: bool) {
        let flag = flag.into();
        if value {
            self.0.insert(flag);
        } else {
            self.0.remove(&flag);
        }
    }

    pub fn insert(&mut self, flag: impl Into<String>) {
        self.0.insert(flag.into());
    }

    pub fn remove(&mut self, flag: &str) {
        self.0.remove(flag);
    }

    /// `wipeTable(skillFlags)`.
    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn iter(&self) -> impl Iterator<Item = &String> {
        self.0.iter()
    }
}

impl<S: Into<String>> FromIterator<S> for SkillFlags {
    fn from_iter<I: IntoIterator<Item = S>>(iter: I) -> Self {
        Self(iter.into_iter().map(Into::into).collect())
    }
}

/// `activeEffect.statSet` / `activeEffect.statSetCalcs`: the selected stat set and the
/// skill flags derived from it.
#[derive(Clone, Debug)]
pub struct StatSetSel {
    /// 1-based index into `grantedEffect.statSets`.
    pub index: usize,
    pub stat_set: Option<&'static StatSet>,
    pub skill_flags: SkillFlagsRef,
}

impl StatSetSel {
    pub fn new(index: usize) -> Self {
        Self { index, stat_set: None, skill_flags: Rc::default() }
    }
}

pub struct SkillEffect {
    pub granted_effect: &'static GrantedEffect,
    pub level: Cell<f64>,
    pub quality: Cell<f64>,
    pub quality_id: Option<String>,
    pub corrupted: bool,
    pub corrupt_level: Option<f64>,
    /// The gem instance this effect comes from (`srcInstance`).
    pub src_instance: Option<GemRef>,
    pub gem_data: Option<&'static Gem>,
    pub enabled: bool,
    pub superseded: Cell<bool>,
    /// `isSupporting`: the active gems this support applied to; `None` for active effects.
    pub is_supporting: Option<RefCell<Vec<GemRef>>>,
    pub active_skill_level: Cell<Option<f64>>,
    pub stat_set: RefCell<Option<StatSetSel>>,
    pub stat_set_calcs: RefCell<Option<StatSetSel>>,
    /// The level's data merged with the stat set level's (`grantedEffectLevel`).
    pub granted_effect_level: RefCell<Option<Table>>,
    /// `gemPropertyInfo`: the `GemProperty` rows applied to this effect.
    pub gem_property_info: RefCell<Option<Vec<Tabulated>>>,
    /// `actorLevel`: the minion level for minion skills.
    pub actor_level: Cell<Option<f64>>,
}

impl SkillEffect {
    pub fn new(granted_effect: &'static GrantedEffect, level: f64, quality: f64) -> Self {
        Self {
            granted_effect,
            level: Cell::new(level),
            quality: Cell::new(quality),
            quality_id: None,
            corrupted: false,
            corrupt_level: None,
            src_instance: None,
            gem_data: None,
            enabled: true,
            superseded: Cell::new(false),
            is_supporting: None,
            active_skill_level: Cell::new(None),
            stat_set: RefCell::new(None),
            stat_set_calcs: RefCell::new(None),
            granted_effect_level: RefCell::new(None),
            gem_property_info: RefCell::new(None),
            actor_level: Cell::new(None),
        }
    }

    pub fn level(&self) -> f64 {
        self.level.get()
    }

    pub fn quality(&self) -> f64 {
        self.quality.get()
    }

    /// The stat set selection for the mode (`statSetCalcs` in CALCS, else `statSet`).
    pub fn stat_set_for(&self, calcs: bool) -> Ref<'_, Option<StatSetSel>> {
        if calcs { self.stat_set_calcs.borrow() } else { self.stat_set.borrow() }
    }

    /// `effect[key] = (effect[key] or 0) + value` for `GemProperty` keys.
    pub fn add_property(&self, key: &str, value: f64) {
        match key {
            "level" => self.level.set(self.level.get() + value),
            "quality" => self.quality.set(self.quality.get() + value),
            _ => {}
        }
    }

    pub fn is_supporting(&self, gem: &GemRef) -> bool {
        self.is_supporting.as_ref().is_some_and(|s| s.borrow().iter().any(|g| Rc::ptr_eq(g, gem)))
    }

    pub fn grants_support(&self) -> bool {
        self.granted_effect.support
    }

    /// `effect.gemData and effect.gemData.grantedEffect.support`.
    pub fn gem_is_support(&self) -> bool {
        self.gem_data.and_then(|g| pob_data::global().gem_effect(g)).is_some_and(|e| e.support)
    }
}

impl std::fmt::Debug for SkillEffect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SkillEffect")
            .field("granted_effect", &self.granted_effect.id)
            .field("level", &self.level.get())
            .field("quality", &self.quality.get())
            .finish()
    }
}
