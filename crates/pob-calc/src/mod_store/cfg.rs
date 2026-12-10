//! Query configuration (`cfg` tables passed to ModStore queries).

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

use pob_core::{KeywordFlags, ModFlags, SkillType};
use pob_data::Gem;

use super::env::ItemView;

/// A skill's type set. Shared by reference like the Lua table: `skillCfg.skillTypes`
/// is the skill's own `skillTypes`, so writes through a shallow cfg copy reach the skill.
pub type SkillTypes = Rc<RefCell<BTreeSet<SkillType>>>;

pub fn skill_types(types: impl IntoIterator<Item = SkillType>) -> SkillTypes {
    Rc::new(RefCell::new(types.into_iter().collect()))
}

/// `cfg.skillCond`: a shared condition table with optional fallbacks, mirroring the
/// Lua tables whose metatable `__index` defers to other tables.
#[derive(Clone, Default)]
pub struct SkillCond(Rc<SkillCondTable>);

#[derive(Default)]
struct SkillCondTable {
    own: RefCell<HashMap<String, bool>>,
    /// Consulted in order when `own` has no entry; the first truthy answer wins.
    fallbacks: Vec<SkillCond>,
}

impl SkillCond {
    pub fn new() -> Self {
        Self::default()
    }

    /// A table whose missing keys are looked up in `fallbacks`
    /// (`setmetatable(t, { __index = ... })`).
    pub fn with_fallbacks(own: HashMap<String, bool>, fallbacks: Vec<SkillCond>) -> Self {
        Self(Rc::new(SkillCondTable { own: RefCell::new(own), fallbacks }))
    }

    pub fn from_map(own: HashMap<String, bool>) -> Self {
        Self::with_fallbacks(own, Vec::new())
    }

    /// Lua truthiness of `skillCond[var]`.
    pub fn get(&self, var: &str) -> bool {
        if let Some(v) = self.0.own.borrow().get(var) {
            return *v;
        }
        self.0.fallbacks.iter().any(|f| f.get(var))
    }

    /// `skillCond[var] = value` (storing `false` shadows the fallbacks, as in Lua).
    pub fn set(&self, var: impl Into<String>, value: bool) {
        self.0.own.borrow_mut().insert(var.into(), value);
    }

    pub fn remove(&self, var: &str) {
        self.0.own.borrow_mut().remove(var);
    }

    /// The entries of this table itself (not its fallbacks).
    pub fn own_entries(&self) -> Vec<(String, bool)> {
        let mut v: Vec<_> = self.0.own.borrow().iter().map(|(k, v)| (k.clone(), *v)).collect();
        v.sort();
        v
    }

    pub fn ptr_eq(&self, other: &SkillCond) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl std::fmt::Debug for SkillCond {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_map().entries(self.own_entries()).finish()
    }
}

/// A Lua cfg table. `Clone` is the shallow `copyTable(cfg, true)`: `skill_cond` and
/// `skill_types` stay shared with the original.
#[derive(Clone, Default)]
pub struct ModCfg {
    pub flags: ModFlags,
    pub keyword_flags: KeywordFlags,
    /// Restricts queries to mods whose source category (the part before `:`) matches.
    pub source: Option<String>,
    pub override_cond: HashMap<String, bool>,
    pub ignore_source_in_check_conditions: bool,
    pub skill_dist: Option<f64>,
    pub skill_cond: SkillCond,
    /// Name of the actor the query is for (`"player"`, `"enemy"`, `"minion"`, ...).
    pub actor: Option<String>,
    pub item: Option<Rc<dyn ItemView>>,
    pub slot_name: Option<String>,
    pub skill_gem: Option<&'static Gem>,
    pub socket_color: Option<String>,
    pub socket_num: Option<f64>,
    pub strength_gems: Option<f64>,
    pub dexterity_gems: Option<f64>,
    pub intelligence_gems: Option<f64>,
    pub skill_name: Option<String>,
    pub summon_skill_name: Option<String>,
    pub skill_granted_effect_id: Option<String>,
    pub skill_part: Option<f64>,
    pub skill_types: Option<SkillTypes>,
    pub base_flags: Option<BTreeSet<String>>,
    /// `cfg.skillStats`: a live output table (`output.MainHand`) consulted by `GetStat`
    /// when the actor's output lacks the stat.
    pub skill_stats: Option<crate::model::OutputRef>,
}

impl ModCfg {
    pub fn flags(flags: ModFlags) -> Self {
        Self { flags, ..Default::default() }
    }

    pub fn keyword_flags(keyword_flags: KeywordFlags) -> Self {
        Self { keyword_flags, ..Default::default() }
    }

    pub fn source(source: impl Into<String>) -> Self {
        Self { source: Some(source.into()), ..Default::default() }
    }

    pub fn slot_name(slot_name: Option<String>) -> Self {
        Self { slot_name, ..Default::default() }
    }

    pub fn with_flags(mut self, flags: ModFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn with_keyword_flags(mut self, keyword_flags: KeywordFlags) -> Self {
        self.keyword_flags = keyword_flags;
        self
    }

    /// `copyTable(cfg)` (deep): independent `skill_cond` and `skill_types` tables. The
    /// copied condition table keeps the original's fallbacks.
    pub fn deep_copy(&self) -> Self {
        let mut copy = self.clone();
        copy.skill_cond = SkillCond::with_fallbacks(
            self.skill_cond.0.own.borrow().clone(),
            self.skill_cond.0.fallbacks.clone(),
        );
        copy.skill_types = self.skill_types.as_ref().map(|t| Rc::new(RefCell::new(t.borrow().clone())));
        copy
    }
}
