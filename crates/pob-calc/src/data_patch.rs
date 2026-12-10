//! Writes the Lua makes to the shared game data tables.
//!
//! `initEnv` sets `grantedEffect.fromItem = true` on supports granted by `ExtraSupport`
//! mods. The flag lives on the global skill data, so it persists for every later
//! calculation in the process; this registry reproduces that.

use std::cell::RefCell;
use std::collections::HashSet;

use pob_data::GrantedEffect;

thread_local! {
    static FROM_ITEM: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
}

/// `grantedEffect.fromItem`, including flags set by the calculations.
pub fn from_item(effect: &GrantedEffect) -> bool {
    effect.from_item || FROM_ITEM.with(|s| s.borrow().contains(&effect.id))
}

/// `grantedEffect.fromItem = true`.
pub fn mark_from_item(effect: &GrantedEffect) {
    FROM_ITEM.with(|s| s.borrow_mut().insert(effect.id.clone()));
}
