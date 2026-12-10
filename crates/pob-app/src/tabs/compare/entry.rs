//! `CompareEntry`: a second build loaded next to the open one, with its own calculation,
//! tree view and set selection.

use std::rc::Weak;

use anyhow::Result;
use pob_build::BuildDocument;
use pob_build::config::ConfigValue;

use crate::build::state::BuildState;
use crate::tabs::tree::TreeView;

pub struct CompareEntry {
    pub label: String,
    pub state: BuildState,
    /// The side-by-side tree view of this build.
    pub tree_view: TreeView,
}

impl CompareEntry {
    pub fn from_xml(xml: &str, label: &str) -> Result<Self> {
        let doc = BuildDocument::load(xml)?;
        let state = BuildState::from_doc(doc, None, label.to_string(), String::new())?;
        let mut entry = Self { label: label.to_string(), state, tree_view: TreeView::default() };
        entry.sync_calcs_skill_selection();
        Ok(entry)
    }

    /// `SyncCalcsSkillSelection`: the Calcs view starts on the main skill, with its part,
    /// stage, mine and minion choices. Written to the document too, so set switches (which
    /// reload it) keep the selection as Lua's persistent tables do.
    fn sync_calcs_skill_selection(&mut self) {
        let calc = &self.state.calc;
        let main = calc.main_socket_group.get();
        calc.calcs_input.borrow_mut().set("skill_number", main as f64);
        self.state.doc.calcs.input.insert("skill_number".into(), ConfigValue::Num(main as f64));
        let Some(group) = calc.socket_group(main) else { return };
        let mut group = group.borrow_mut();
        group.main_active_skill_calcs = group.main_active_skill;
        let index = group.main_active_skill.map_or(0, |i| (i as usize).saturating_sub(1));
        let skill = group.display_skill_list.as_ref().and_then(|list| list.get(index)).and_then(Weak::upgrade);
        let Some(src) = skill.and_then(|s| s.active_effect.src_instance.clone()) else { return };
        let mut src = src.borrow_mut();
        src.skill_part_calcs = src.skill_part;
        src.skill_stage_count_calcs = src.skill_stage_count;
        src.skill_mine_count_calcs = src.skill_mine_count;
        src.skill_minion_calcs = src.skill_minion.clone();
        src.skill_minion_item_set_calcs = src.skill_minion_item_set;
        src.skill_minion_skill_calcs = src.skill_minion_skill;
    }

    /// `SetActiveSpec` (1-based).
    pub fn set_active_spec(&mut self, index: usize) {
        self.state.switch_spec(index);
    }

    pub fn set_active_skill_set(&mut self, id: u32) {
        self.state.sync_spec_to_doc();
        self.state.doc.skills.set_active_skill_set(Some(id));
        self.state.reload();
    }

    pub fn set_active_item_set(&mut self, id: u32) {
        self.state.sync_spec_to_doc();
        self.state.doc.items.active_item_set_id = id;
        self.state.reload();
    }

    pub fn set_active_config_set(&mut self, id: u32) {
        self.state.sync_spec_to_doc();
        self.state.doc.config.set_active_config_set(Some(id));
        self.state.doc.build_config_mod_list(None);
        self.state.reload();
    }
}

/// `GetShortBuildName`: the build name without its folder prefix ("Folder - Name").
pub fn short_build_name(full: &str) -> &str {
    full.split_once(" - ").map_or(full, |(_, rest)| rest)
}
