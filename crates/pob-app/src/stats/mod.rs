//! The side bar stat list and the stat comparisons shown in tooltips (`BuildDisplayStats.lua`
//! and the stat functions of `Modules/Build.lua`). Pure functions over output snapshots, so
//! they can be checked against the Lua without a UI.

mod breakdown;
mod compare;
mod format;
mod lua_ops;
mod rows;
mod table;

pub use breakdown::{LineBreakdown, StatActor, breakdown_keys};
pub use compare::{CompareContext, compare_lines};
pub use rows::{ActorStats, SidebarStats, StatRow, stat_rows};
pub use table::{DISPLAY_STATS, DisplayStat, EXTRA_SAVE_STATS, MINION_DISPLAY_STATS};

#[cfg(test)]
mod tests;
