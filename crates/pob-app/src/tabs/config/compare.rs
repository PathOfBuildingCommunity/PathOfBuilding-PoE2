//! The stat differences a tooltip shows for toggling a check, picking a list entry or
//! switching a custom modifier group: the build is recalculated with the changed config
//! and compared with the current output (`AddStatComparesToTooltip`).

use std::collections::HashMap;

use pob_build::BuildDocument;
use pob_build::config::ConfigTab;
use pob_calc::calcs::{MiscCalculator, wipe_global_cache};
use pob_core::Table;

use crate::build::state::{BuildState, guarded, snapshot};
use crate::settings::Settings;
use crate::stats::{CompareContext, compare_lines};

/// Outputs of changed configs, keyed by the change, dropped after each calculation.
#[derive(Default)]
pub struct CompareCache {
    revision: u64,
    base: Option<Option<Table>>,
    outputs: HashMap<String, Option<Table>>,
}

impl CompareCache {
    /// Tooltip lines for the change `edit`, identified by `key`, headed by `header`.
    pub fn lines(
        &mut self,
        build: &mut BuildState,
        settings: &Settings,
        key: &str,
        header: &str,
        edit: impl FnOnce(&mut ConfigTab),
    ) -> Vec<String> {
        if self.revision != build.revision {
            self.revision = build.revision;
            self.base = None;
            self.outputs.clear();
        }
        if !self.outputs.contains_key(key) {
            let output = changed_output(build, edit);
            self.outputs.insert(key.to_string(), output);
        }
        let base = self.base.get_or_insert_with(|| build.compare_base());
        let (Some(Some(output)), Some(base)) = (self.outputs.get(key), base.as_ref()) else { return Vec::new() };
        let ctx = CompareContext {
            player_flags: &build.stats.player.skill_flags,
            minion_flags: build.stats.minion.as_ref().map(|m| &m.skill_flags),
            fmt: &settings.number_format,
        };
        compare_lines(&ctx, base, output, header, None)
    }
}

/// The calculator output of the build with `edit` applied to a copy of its config.
fn changed_output(build: &mut BuildState, edit: impl FnOnce(&mut ConfigTab)) -> Option<Table> {
    build.sync_spec_to_doc();
    let mut doc = BuildDocument::load(&build.doc.save()).ok()?;
    edit(&mut doc.config);
    doc.build_config_mod_list(None);
    let text = doc.save();
    wipe_global_cache();
    let output = guarded(|| {
        let calc = pob_engine::load_build(&text).ok()?;
        let misc = MiscCalculator::new(&calc);
        Some(snapshot(&misc.base_output.borrow()))
    });
    wipe_global_cache();
    output.ok().flatten()
}
