//! Items: `Classes/Item.lua` (parsing item text, building it back, local modifiers)
//! and `Modules/ItemTools.lua` (`itemLib`).
//!
//! Mod lines are parsed by a caller-supplied function (`modLib.parseMod`), see
//! [`ItemContext`].

pub mod color;
pub mod context;
pub mod item;
mod lua;
pub mod tools;
pub mod unique_db;

pub use context::{ItemContext, ItemSettings, ParsedMod};
pub use item::{
    Affix, AffixList, BondedState, GrantedSkill, IdSet, Item, ItemRequirements, ModLine, Section,
    SocketableFilter, calc_local,
};
pub use tools::Range;
pub use unique_db::UniqueDb;
