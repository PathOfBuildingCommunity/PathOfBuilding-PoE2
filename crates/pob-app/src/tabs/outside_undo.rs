//! Undo states of the Items and Skills tabs for edits other views make to their data (Lua's
//! `itemsTab:AddUndoState()` and `skillsTab:AddUndoState()` called by the Import and Compare
//! tabs). The editing view captures the state before its edit; after the frame the build
//! screen hands the states to the tabs, as it does the Compare tab's Calcs inputs.

use super::items::ItemsUndo;
use super::skills::SkillsUndo;
use crate::build::state::BuildState;

#[derive(Default)]
pub struct OutsideUndo {
    pub items: Vec<ItemsUndo>,
    pub skills: Vec<SkillsUndo>,
    /// The socket groups were replaced (a character import deleting the old skills): the
    /// Skills tab drops its displayed and selected group, as the Lua import does.
    pub skills_replaced: bool,
}

impl OutsideUndo {
    /// Call before editing the build's items.
    pub fn items_before(&mut self, build: &BuildState) {
        self.items.push(ItemsUndo::capture(build));
    }

    /// Call before editing the build's skills.
    pub fn skills_before(&mut self, build: &BuildState) {
        self.skills.push(SkillsUndo::capture(build));
    }

    pub fn append(&mut self, other: OutsideUndo) {
        self.items.extend(other.items);
        self.skills.extend(other.skills);
        self.skills_replaced |= other.skills_replaced;
    }
}
