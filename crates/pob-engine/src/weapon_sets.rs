//! Which weapon sets each socket group works in (`CacheSocketGroupWeaponSetValidity`,
//! `ReconcileSocketGroupWeaponSets`, `IsSocketGroupWeaponSetValid`): after a calculation,
//! groups whose skill is disabled in one set are moved to the other, and skills that
//! reserve Spirit in every set are forced into both.

use std::collections::HashMap;
use std::rc::Rc;

use pob_calc::model::{CalcBuild, Env, GroupRef, Mode, Override, SocketGroup};
use pob_calc::setup::init_env;

use crate::guarded;

type GroupKey = *const std::cell::RefCell<SocketGroup>;

/// The groups to validate in both sets before reconciling (`validateSocketGroup`).
#[derive(Clone, Default)]
pub enum Validate {
    #[default]
    None,
    All,
    Group(GroupRef),
}

impl Validate {
    fn covers(&self, group: &GroupRef) -> bool {
        match self {
            Validate::None => false,
            Validate::All => true,
            Validate::Group(g) => Rc::ptr_eq(g, group),
        }
    }
}

/// `weaponSetValidityCache`: per group, whether its selected skill works in set 1 and 2.
#[derive(Default)]
pub struct WeaponSetValidity {
    revision: Option<u64>,
    cache: HashMap<GroupKey, [Option<bool>; 2]>,
}

impl WeaponSetValidity {
    /// `ReconcileSocketGroupWeaponSets(env, validateSocketGroup)` for the calculation of
    /// `revision`. True when a group's sets changed.
    pub fn reconcile(&mut self, calc: &Rc<CalcBuild>, env: &Env, revision: u64, validate: &Validate) -> bool {
        self.cache_env(calc, Some(env), revision);
        let mut changed = false;
        for group_ref in calc.socket_groups() {
            let (enabled, locked, forced_both) = {
                let group = group_ref.borrow();
                (group.enabled, is_locked(calc, &group), group.forced_both)
            };
            if !enabled || locked {
                continue;
            }
            if forced_both {
                let mut group = group_ref.borrow_mut();
                changed |= !group.set1 || !group.set2;
                group.set1 = true;
                group.set2 = true;
                continue;
            }
            let key = Rc::as_ptr(&group_ref);
            let current = env.weapon_set.get();
            if validate.covers(&group_ref) {
                self.is_valid(calc, env, revision, &group_ref, 1);
                self.is_valid(calc, env, revision, &group_ref, 2);
            } else if self.cache.get(&key).is_some_and(|v| v[usize::from(current) - 1] == Some(false)) {
                self.is_valid(calc, env, revision, &group_ref, if current == 1 { 2 } else { 1 });
            }
            if let Some([Some(set1), Some(set2)]) = self.cache.get(&key).copied() {
                changed |= apply_validity(&mut group_ref.borrow_mut(), set1, set2);
            }
        }
        changed
    }

    /// Whether the group (and so the display group of the Skills tab) still needs its sets
    /// validated for this calculation.
    pub fn needs_reconcile(&self, calc: &CalcBuild, group: &GroupRef, revision: u64) -> bool {
        if self.revision != Some(revision) {
            return true;
        }
        let g = group.borrow();
        if !g.enabled || is_locked(calc, &g) || g.forced_both {
            return false;
        }
        !matches!(self.cache.get(&Rc::as_ptr(group)), Some([Some(_), Some(_)]))
    }

    /// The cached validity of the group in sets 1 and 2.
    pub fn cached(&self, group: &GroupRef) -> [Option<bool>; 2] {
        self.cache.get(&Rc::as_ptr(group)).copied().unwrap_or_default()
    }

    /// Whether nothing has been cached since the last calculation started.
    pub fn is_empty(&self) -> bool {
        self.revision.is_none() && self.cache.is_empty()
    }

    /// `CacheSocketGroupWeaponSetValidity(env)`: a new calculation starts a new cache, then
    /// the environment's and its weapon set contexts' selected skills are recorded.
    pub fn cache_env(&mut self, calc: &CalcBuild, env: Option<&Env>, revision: u64) {
        if self.revision != Some(revision) {
            self.revision = Some(revision);
            self.cache.clear();
            for group in calc.socket_groups() {
                group.borrow_mut().forced_both = false;
            }
        }
        let Some(env) = env else { return };
        self.cache_context(env);
        let contexts: Vec<Rc<Env>> = env.weapon_set_envs.borrow().as_ref().map(|m| m.values().cloned().collect()).unwrap_or_default();
        for context in contexts {
            self.cache_context(&context);
        }
    }

    /// `cacheWeaponSetContext`.
    fn cache_context(&mut self, env: &Env) {
        let skills = env.weapon_set_validation_skill_list.borrow().clone().unwrap_or_else(|| env.player.active_skills());
        let calcs = env.mode == Mode::Calcs;
        let mut seen: HashMap<GroupKey, f64> = HashMap::new();
        for skill in skills {
            let Some(group_ref) = &skill.socket_group else { continue };
            if skill.skill_data.borrow().get("reservesInAllWeaponSets").is_some_and(pob_core::Value::truthy) {
                group_ref.borrow_mut().forced_both = true;
            }
            let key = Rc::as_ptr(group_ref);
            let count = seen.entry(key).or_insert(0.0);
            *count += 1.0;
            let selected = {
                let group = group_ref.borrow();
                if calcs { group.main_active_skill_calcs } else { group.main_active_skill }
            };
            if *count != selected.unwrap_or(1.0) {
                continue;
            }
            let effect = &skill.active_effect;
            let stat_set = if calcs && effect.stat_set_calcs.borrow().is_some() { effect.stat_set_for(true) } else { effect.stat_set_for(false) };
            let disabled = stat_set.as_ref().is_some_and(|s| s.skill_flags.borrow().has("disable"));
            let set = usize::from(env.weapon_set.get()).clamp(1, 2) - 1;
            self.cache.entry(key).or_default()[set] = Some(!disabled);
        }
    }

    /// `IsSocketGroupWeaponSetValid`: calculates the group as the main skill in the set
    /// when the cache has no answer.
    pub fn is_valid(&mut self, calc: &Rc<CalcBuild>, main_env: &Env, revision: u64, group: &GroupRef, set: u8) -> bool {
        self.cache_env(calc, Some(main_env), revision);
        let key = Rc::as_ptr(group);
        let slot = usize::from(set) - 1;
        if let Some(valid) = self.cache.entry(key).or_default()[slot] {
            return valid;
        }
        let Some(index) = calc.skills_tab.borrow().index_of(group) else { return true };
        let over = Override { weapon_set: Some(set), main_socket_group: Some(index), skip_weapon_set_contexts: true, ..Default::default() };
        let mut valid = true;
        match guarded(|| init_env(calc, Mode::Calculator, over, None).env) {
            Ok(env) if env.player.main_skill().is_some() => {
                self.cache_env(calc, Some(&env), revision);
                valid = self.cache.get(&key).and_then(|v| v[slot]) != Some(false);
            }
            Ok(_) => {}
            Err(e) => eprintln!("Error validating weapon set {set} for socket group {index}: {e}"),
        }
        self.cache.entry(key).or_default()[slot] = Some(valid);
        valid
    }
}

/// `IsSocketGroupWeaponSetLocked`: skills granted by a weapon slot's item.
pub fn is_locked(calc: &CalcBuild, group: &SocketGroup) -> bool {
    (group.source_item.is_some() || group.source.as_deref() == Some("Default Attack"))
        && group.slot.as_deref().and_then(|s| calc.items_tab.slot(s)).is_some_and(|s| s.weapon_set.is_some())
}

/// `ApplySocketGroupWeaponSetValidity`: a group valid in only one set moves there; one
/// valid in neither, or enabled in neither, goes in both.
pub fn apply_validity(group: &mut SocketGroup, set1_valid: bool, set2_valid: bool) -> bool {
    let (set1, set2) = if set1_valid != set2_valid {
        (set1_valid, set2_valid)
    } else if !set1_valid || (!group.set1 && !group.set2) {
        (true, true)
    } else {
        return false;
    };
    let changed = group.set1 != set1 || group.set2 != set2;
    group.set1 = set1;
    group.set2 = set2;
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(set1: bool, set2: bool) -> SocketGroup {
        SocketGroup { set1, set2, enabled: true, ..Default::default() }
    }

    #[test]
    fn validity_moves_groups_between_sets() {
        let mut g = group(true, true);
        assert!(apply_validity(&mut g, false, true));
        assert_eq!((g.set1, g.set2), (false, true));
        assert!(!apply_validity(&mut g, true, true), "valid in both keeps the choice");
        assert!(apply_validity(&mut g, false, false));
        assert_eq!((g.set1, g.set2), (true, true), "valid in neither goes in both");
        let mut none = group(false, false);
        assert!(apply_validity(&mut none, true, true));
        assert_eq!((none.set1, none.set2), (true, true));
    }
}
