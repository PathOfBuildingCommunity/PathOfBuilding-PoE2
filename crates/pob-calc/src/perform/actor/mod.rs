//! The per-actor helpers of `Modules/CalcPerform.lua` (everything above `calcs.perform`).

mod attribs;
mod buffs;
mod charges;
mod minion_db;
mod misc;

use pob_core::{Mod, ModType, Value};

pub(crate) use attribs::do_actor_attribs_conditions;
pub(crate) use buffs::{
    LEGACIES, Legacy, determine_curse_priority, get_cached_output_value, merge_buff, merge_keystones, set_spectre_source,
};
pub use charges::action_speed_mod;
pub(crate) use charges::do_actor_charges;
pub(crate) use minion_db::{add_minion_modifiers, init_minion_mod_db};
pub(crate) use misc::{apply_enemy_modifiers, do_actor_misc};

/// `modLib.createMod(name, type, value, source)`.
fn src_mod(name: &str, ty: ModType, value: impl Into<Value>, source: &str) -> Mod {
    Mod::new(name, ty, value).with_source(source)
}
