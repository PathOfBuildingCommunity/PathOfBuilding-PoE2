//! The calculation model: environment, actors, skills and build input.
//! See `DESIGN.md` for how the Lua tables map onto these types.

pub mod actor;
pub mod build;
pub mod effect;
pub mod env;
pub mod item;
pub mod output;
pub mod party;
pub mod skill;
pub mod table;

pub use actor::{Actor, ActorKind, AllyLife, ActorRef, MinionInfo, TableRef, table_ref};
pub use build::{
    BuildHooks, CalcBuild, ConfigState, GemExplodeSource, GemInstance, GemRef, GrantedSkill, GroupRef, ItemSet, ItemSlot, ItemsTab, NoHooks,
    RuneChoice, SkillsTabState, SocketGroup,
};
pub use effect::{EffectRef, SkillEffect, SkillFlags, SkillFlagsRef, StatSetSel};
pub use env::{Accelerate, Env, InitEnv, Mode, Override, SpecEnv, TriggerSourceCache};
pub use item::{CalcItem, ItemGrantedSkill, ItemModLists, ItemRef, ItemRequirements};
pub use output::{Output, OutputRef};
pub use party::{AllyBuff, BuffExports, ExportedBuff, PartyBuffs, PartyMembers};
pub use skill::{ActiveSkill, Buff, SkillRef, TotemBase};
pub use table::TableExt;
