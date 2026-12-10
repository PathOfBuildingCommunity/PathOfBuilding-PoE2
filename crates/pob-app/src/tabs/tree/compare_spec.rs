//! The Tree tab's "Compare:" checkbox and tree dropdown: another spec of the same build drawn
//! as `PassiveTreeView.compareSpec`.

use eframe::egui::Ui;
use pob_build::BuildDocument;

use super::overlay::{CompareSpec, item_raw};
use super::popups::MANAGE_TREES;
use crate::build::state::{BuildState, guarded};

#[derive(Default)]
pub struct SpecCompare {
    pub enabled: bool,
    /// 1-based index into the build's specs (`activeCompareSpec`).
    index: usize,
    cache: Option<(String, Option<CompareSpec>)>,
}

impl SpecCompare {
    /// Returns whether the shared "Manage trees..." entry was picked.
    pub fn controls(&mut self, ui: &mut Ui, build: &BuildState, title: impl Fn(usize) -> String) -> bool {
        let count = build.doc.tree.specs.len();
        self.index = self.index.clamp(1, count.max(1));
        ui.checkbox(&mut self.enabled, "Compare:");
        if !self.enabled {
            return false;
        }
        let titles: Vec<String> = (0..count).map(title).chain([MANAGE_TREES.to_string()]).collect();
        match crate::widgets::dropdown::Dropdown::new("tree_compare_select").width(190.0).fit_entries_up_to(1000.0).show(ui, Some(self.index - 1), &titles).chosen {
            Some(i) if i == count => return true,
            Some(i) => self.index = i + 1,
            None => {}
        }
        false
    }

    /// The compared spec, loaded from the document when the selection or its text changed.
    pub fn spec(&mut self, build: &BuildState) -> Option<&CompareSpec> {
        if !self.enabled {
            return None;
        }
        let active = build.doc.tree.active_spec.max(1.0) as usize;
        let saved = build.doc.tree.specs.get(self.index.checked_sub(1)?)?;
        let key = if self.index == active { format!("active {}", build.revision) } else { format!("{}:{saved:?}:{}", self.index, build.doc.items.items.len()) };
        if self.cache.as_ref().is_none_or(|(k, _)| *k != key) {
            let spec = if self.index == active { Some(live(build)) } else { load(build, self.index) };
            self.cache = Some((key, spec));
        }
        self.cache.as_ref()?.1.as_ref()
    }
}

fn live(build: &BuildState) -> CompareSpec {
    CompareSpec::new(&build.spec(), |id| item_raw(&build.doc, id))
}

fn load(build: &BuildState, index: usize) -> Option<CompareSpec> {
    let mut doc = BuildDocument::load(&build.doc.save()).ok()?;
    doc.tree.active_spec = index as f64;
    let text = doc.save();
    let calc = guarded(|| pob_engine::load_build(&text).ok()).ok().flatten()?;
    let spec = calc.spec.borrow();
    Some(CompareSpec::new(&spec, |id| item_raw(&doc, id)))
}
