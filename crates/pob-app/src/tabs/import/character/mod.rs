//! Character import: the character list, and the open build as the target of the engine's
//! import (`pob_engine::import`, `ImportPassiveTreeAndJewels` and `ImportItemsAndSkills`).

pub mod list;
#[cfg(test)]
mod reimport_tests;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use pob_build::BuildDocument;
use pob_calc::model::CalcBuild;
pub use pob_engine::import::{ImportOptions, doc_items, import_items_and_skills, import_passive_tree_and_jewels, item_context};
use pob_engine::import::ImportTarget;
use pob_engine::weapon_sets::Validate;
use pob_tree::spec::ImportedJewelData;

use crate::build::state::BuildState;

impl ImportTarget for BuildState {
    fn doc_mut(&mut self) -> &mut BuildDocument {
        &mut self.doc
    }

    fn calc(&self) -> &Rc<CalcBuild> {
        &self.calc
    }

    fn sync_spec_to_doc(&mut self) {
        BuildState::sync_spec_to_doc(self);
    }

    fn reload(&mut self) {
        BuildState::reload(self);
    }

    fn reload_validating_weapon_sets(&mut self) {
        self.reload_validating(&Validate::All);
    }

    fn recalc(&mut self) {
        BuildState::recalc(self);
    }

    fn set_imported_jewel_data(&mut self, data: Option<ImportedJewelData>) {
        BuildState::set_imported_jewel_data(self, data);
    }

    fn mark_unsaved(&mut self) {
        self.unsaved = true;
    }
}
