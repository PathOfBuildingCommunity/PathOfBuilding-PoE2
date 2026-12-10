//! One open build: the document as loaded/saved, the calculation objects built from it and
//! the side bar data derived from the last calculation.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use anyhow::{Context, Result};
use pob_build::BuildDocument;
use pob_calc::calcs::{MiscCalculator, build_output, wipe_global_cache};
use pob_calc::model::{ActorRef, CalcBuild, Env, Mode, Output, Override};
use pob_core::{Table, Value};
use pob_engine::doc_sync::DocLink;
pub use pob_engine::guarded;
use pob_engine::party;
use pob_engine::weapon_sets::{Validate, WeaponSetValidity};
use pob_tree::spec::{ImportedJewelData, PassiveSpec, SpecUndoState};

use crate::stats::{ActorStats, SidebarStats, breakdown_keys};
use crate::tabs::tree::history::{History, ParkedHistories};

pub struct BuildState {
    pub doc: BuildDocument,
    pub calc: Rc<CalcBuild>,
    pub env: Option<Rc<Env>>,
    pub stats: SidebarStats,
    /// Set when the last calculation failed; the side bar shows it.
    pub calc_error: Option<String>,
    pub file_path: Option<PathBuf>,
    pub name: String,
    /// Folder of the build below the builds folder, with a trailing `/`.
    pub sub_path: String,
    pub unsaved: bool,
    /// Bumped after every calculation so views can drop cached comparisons.
    pub revision: u64,
    /// Saved skill values the live socket groups have no field for.
    pub skills_link: DocLink,
    pub weapon_sets: WeaponSetValidity,
    misc: RefCell<Option<MiscCalculator>>,
    undo: Vec<SpecUndoState>,
    redo: Vec<SpecUndoState>,
    /// The undo histories of the other trees.
    parked: ParkedHistories,
    /// `spec.jewel_data` from a character import and the spec (1-based) it belongs to. The
    /// file doesn't keep it, so each reload of that spec gets it back.
    imported_jewel_data: Option<(f64, ImportedJewelData)>,
    /// `itemsTab.lastWeaponFlagState`, kept across reloads.
    weapon_flags: Option<pob_calc::setup::WeaponFlagState>,
}

const MAX_UNDO: usize = 100;
impl BuildState {
    /// `buildMode:Init` for a new build: one empty tree at the default level.
    /// The options' defaults apply: a level other than 1 starts in manual level mode, and new
    /// gems take the default quality (`SkillsTab` reads `main.defaultGemQuality`).
    pub fn new_build(default_level: Option<f64>, default_gem_quality: f64) -> Result<Self> {
        let mut doc = BuildDocument::new();
        if let Some(level) = default_level.filter(|l| *l != 1.0) {
            doc.build.character_level = level.clamp(1.0, 100.0);
            doc.build.character_level_auto_mode = false;
        }
        doc.skills.default_gem_quality = default_gem_quality;
        doc.tree.specs[0].tree_version = Some(pob_engine::LATEST_TREE_VERSION.into());
        Self::from_doc(doc, None, "Unnamed build".into(), String::new())
    }

    pub fn load(path: &Path, name: String, sub_path: String) -> Result<Self> {
        let text = crate::cloud::read_to_string(path)?;
        let doc = BuildDocument::load(&text)?;
        Self::from_doc(doc, Some(path.to_path_buf()), name, sub_path)
    }

    pub fn from_doc(doc: BuildDocument, file_path: Option<PathBuf>, name: String, sub_path: String) -> Result<Self> {
        let calc = guarded(|| pob_engine::load_build(&doc.save()))??;
        party::install_from_doc(&calc, &doc.party);
        let mut state = Self {
            doc,
            calc,
            env: None,
            stats: SidebarStats::default(),
            calc_error: None,
            file_path,
            name,
            sub_path,
            unsaved: false,
            revision: 0,
            skills_link: DocLink::default(),
            weapon_sets: WeaponSetValidity::default(),
            misc: RefCell::new(None),
            undo: Vec::new(),
            redo: Vec::new(),
            parked: ParkedHistories::default(),
            imported_jewel_data: None,
            weapon_flags: None,
        };
        state.skills_link.relink(&state.calc, &state.doc);
        state.recalc();
        state.unsaved = false;
        Ok(state)
    }

    /// Recalculates the build from the current calculation objects.
    pub fn recalc(&mut self) {
        self.recalc_validating(&Validate::None);
    }

    /// `CalcsTab:BuildOutput(validateWeaponSets)`: the calculation, redone when moving
    /// socket groups to the weapon sets their skills work in changed any.
    pub fn recalc_validating(&mut self, validate: &Validate) {
        wipe_global_cache();
        let calc = self.calc.clone();
        let revision = self.revision + 1;
        let result = guarded(|| build_output(&calc, Mode::Main)).and_then(|env| {
            if !self.weapon_sets.reconcile(&calc, &env, revision, validate) {
                return Ok(env);
            }
            self.unsaved = true;
            wipe_global_cache();
            let env = guarded(|| build_output(&calc, Mode::Main))?;
            self.weapon_sets.cache_env(&calc, Some(&env), revision);
            Ok(env)
        });
        match result {
            Ok(env) => {
                self.stats = sidebar_stats(&env);
                self.env = Some(env);
                self.calc_error = None;
                self.doc.party.exported_buffs = exported_party_buffs(&calc);
            }
            Err(e) => {
                self.env = None;
                self.stats = SidebarStats::default();
                self.calc_error = Some(e.to_string());
            }
        }
        self.misc.replace(None);
        self.revision += 1;
        self.validate_weapon_slots();
    }

    /// `ItemsTab:ValidateWeaponSlots` when the calculation lost Giant's Blood, Instruments of
    /// Power, Lord of the Wilds or Arcane Archery: an off-hand that no longer fits is unequipped.
    fn validate_weapon_slots(&mut self) {
        let flags = *self.calc.items_tab.last_weapon_flag_state.borrow();
        let previous = std::mem::replace(&mut self.weapon_flags, flags);
        let (Some(old), Some(new)) = (previous, flags) else { return };
        let losing = (old.giants_blood && !new.giants_blood)
            || (old.instruments_of_power && !new.instruments_of_power)
            || (old.lord_of_the_wilds && !new.lord_of_the_wilds)
            || (old.arcane_archery && !new.arcane_archery);
        if losing && crate::tabs::items::validate_weapon_slots(&mut self.doc.items, new) {
            self.unsaved = true;
            self.rebuild();
        }
    }

    /// Rebuilds the calculation objects from the document (after level, class, spec list or
    /// other document edits), then recalculates.
    pub fn rebuild(&mut self) {
        self.sync_spec_to_doc();
        self.reload();
    }

    /// Makes another tree spec (1-based) the active one.
    pub fn switch_spec(&mut self, index: usize) {
        self.sync_spec_to_doc();
        self.select_spec(index);
        self.reload();
    }

    /// Makes another tree spec (1-based) the active one in the document only; the caller
    /// reloads after writing the live spec back.
    pub fn select_spec(&mut self, index: usize) {
        self.park_history();
        self.doc.tree.active_spec = index as f64;
        let history = self.parked.take(self.doc.tree.specs.get(index.wrapping_sub(1)));
        (self.undo, self.redo) = (history.undo, history.redo);
        self.unsaved = true;
    }

    /// Keeps the live spec's undo history for when its tree is active again.
    fn park_history(&mut self) {
        let saved = pob_engine::saved_spec(&self.spec());
        let history = History { undo: std::mem::take(&mut self.undo), redo: std::mem::take(&mut self.redo) };
        self.parked.park(saved, history);
    }

    /// Appends a spec and makes it active.
    pub fn add_spec(&mut self, spec: &PassiveSpec) {
        let end = self.doc.tree.specs.len() + 1;
        self.insert_spec(end, spec);
    }

    /// Appends a spec to the document without making it active or reloading.
    pub fn append_spec(&mut self, spec: &PassiveSpec) {
        self.doc.tree.specs.push(pob_engine::saved_spec(spec));
        self.unsaved = true;
    }

    /// Inserts a spec at `index` (1-based) and makes it active.
    pub fn insert_spec(&mut self, index: usize, spec: &PassiveSpec) {
        self.sync_spec_to_doc();
        let index = index.clamp(1, self.doc.tree.specs.len() + 1);
        self.doc.tree.specs.insert(index - 1, pob_engine::saved_spec(spec));
        self.doc.tree.active_spec = index as f64;
        self.park_history();
        self.unsaved = true;
        self.reload();
    }

    /// Puts a spec in the active spec's place.
    pub fn replace_active_spec(&mut self, spec: &PassiveSpec) {
        self.sync_spec_to_doc();
        let index = (self.doc.tree.active_spec.max(1.0) as usize).saturating_sub(1);
        let saved = pob_engine::saved_spec(spec);
        match self.doc.tree.specs.get_mut(index) {
            Some(slot) => *slot = saved,
            None => self.doc.tree.specs.push(saved),
        }
        self.undo.clear();
        self.redo.clear();
        self.unsaved = true;
        self.reload();
    }

    /// Removes a spec (1-based) from the document only, keeping at least one; the caller
    /// reloads.
    pub fn remove_saved_spec(&mut self, index: usize) {
        if self.doc.tree.specs.len() <= 1 || index == 0 || index > self.doc.tree.specs.len() {
            return;
        }
        self.doc.tree.specs.remove(index - 1);
        let active = self.doc.tree.active_spec as usize;
        if active > index || active > self.doc.tree.specs.len() {
            self.doc.tree.active_spec = (active - 1).max(1) as f64;
        }
        self.unsaved = true;
    }

    /// Rebuilds the calculation objects from the document as it is, without first writing
    /// the live spec and socket groups back into it.
    pub fn reload(&mut self) {
        self.reload_validating(&Validate::None);
    }

    pub fn reload_validating(&mut self, validate: &Validate) {
        let text = self.doc.save();
        match guarded(|| pob_engine::load_build(&text)) {
            Ok(Ok(calc)) => {
                party::carry_over(&self.calc, &calc);
                self.calc = calc;
                self.restore_jewel_data();
                self.skills_link.relink(&self.calc, &self.doc);
                self.recalc_validating(validate);
            }
            Ok(Err(e)) | Err(e) => self.calc_error = Some(e.to_string()),
        }
    }

    /// Gives the active spec the cluster jewel layouts of a character import (`None` clears
    /// them, as an import without any does).
    pub fn set_imported_jewel_data(&mut self, data: Option<ImportedJewelData>) {
        self.imported_jewel_data = data.map(|d| (self.doc.tree.active_spec, d));
        self.restore_jewel_data();
    }

    fn restore_jewel_data(&mut self) {
        let active = self.doc.tree.active_spec;
        let data = self.imported_jewel_data.as_ref().filter(|(spec, _)| *spec == active).map(|(_, d)| d.clone());
        self.calc.spec.borrow_mut().jewel_data = data;
    }

    /// Marks the build changed and recalculates.
    pub fn modified(&mut self) {
        self.unsaved = true;
        self.recalc();
    }

    pub fn spec(&self) -> std::cell::Ref<'_, PassiveSpec> {
        self.calc.spec.borrow()
    }

    pub fn spec_mut(&self) -> std::cell::RefMut<'_, PassiveSpec> {
        self.calc.spec.borrow_mut()
    }

    /// Records the spec before a change, for Ctrl+Z.
    pub fn push_undo(&mut self) {
        let state = self.spec().create_undo_state();
        self.undo.push(state);
        if self.undo.len() > MAX_UNDO {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    pub fn undo(&mut self) -> bool {
        let Some(state) = self.undo.pop() else { return false };
        let current = self.spec().create_undo_state();
        self.redo.push(current);
        self.restore(&state);
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(state) = self.redo.pop() else { return false };
        let current = self.spec().create_undo_state();
        self.undo.push(current);
        self.restore(&state);
        true
    }

    fn restore(&mut self, state: &SpecUndoState) {
        let version = self.spec().tree_version.clone();
        self.spec_mut().restore_undo_state(state, Some(&version));
        self.modified();
    }

    /// Writes the live spec back into the document's active tree spec and the class names
    /// into the build section, and the live socket groups into the active skill set.
    pub fn sync_spec_to_doc(&mut self) {
        self.skills_link.write_to_doc(&self.calc, &mut self.doc);
        pob_engine::write_spec_to_doc(&self.calc.spec.borrow(), &mut self.doc);
    }

    /// The build XML with the live tree and skills, written to a copy of the document so this
    /// state's document and saved flag are untouched.
    pub fn current_xml(&self) -> Result<String> {
        let mut doc = BuildDocument::load(&self.doc.save())?;
        self.skills_link.write_groups(&self.calc, &mut doc);
        pob_engine::write_spec_to_doc(&self.calc.spec.borrow(), &mut doc);
        Ok(doc.save())
    }

    /// The main socket group (1-based) the side bar shows.
    pub fn main_socket_group(&self) -> usize {
        self.calc.main_socket_group.get()
    }

    pub fn set_main_socket_group(&mut self, index: usize) {
        self.calc.main_socket_group.set(index);
        self.doc.build.main_socket_group = index as f64;
        self.modified();
    }

    /// Selects the main active skill of a socket group (both 1-based).
    pub fn set_main_active_skill(&mut self, group: usize, skill: usize) {
        if let Some(g) = self.calc.socket_group(group) {
            g.borrow_mut().main_active_skill = Some(skill as f64);
        }
        if let Some(g) = self.doc.skills.active_mut().socket_groups.get_mut(group - 1) {
            g.main_active_skill = Some(skill as f64);
        }
        self.modified();
    }

    /// Saves to `path` in the Lua build file format, including the side bar stats third-party
    /// tools read.
    pub fn save_to(&mut self, path: &Path) -> Result<()> {
        self.sync_spec_to_doc();
        let calcs_output = guarded(|| build_output(&self.calc, Mode::Calcs)).ok().map(|env| env.player.output());
        let calcs_output = calcs_output.as_ref().map(|o| o.borrow());
        self.doc.build.calc_outputs = super::save::calc_output_nodes(&self.stats, calcs_output.as_deref());
        let text = self.doc.save();
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, text).with_context(|| format!("writing {}", path.display()))?;
        self.file_path = Some(path.to_path_buf());
        self.unsaved = false;
        Ok(())
    }

    /// The calculator used for tooltip comparisons, created on first use after each recalc.
    pub fn compare(&self, over: &Override) -> Option<Table> {
        self.compare_with(over, None)
    }

    /// `calcFunc(override, useFullDPS)`.
    pub fn compare_with(&self, over: &Override, use_full_dps: Option<bool>) -> Option<Table> {
        let misc = self.misc_calculator()?;
        let output = guarded(|| misc.calc(over, use_full_dps)).ok()?;
        Some(snapshot(&output.borrow()))
    }

    /// `calcBase`: the output the comparisons are made against, from the calculator's base pass.
    pub fn compare_base(&self) -> Option<Table> {
        let misc = self.misc_calculator()?;
        Some(snapshot(&misc.base_output.borrow()))
    }

    /// Builds the calculator the comparisons use, so the first tooltip after a change does
    /// not wait for it.
    pub fn prepare_compare(&self) {
        self.misc_calculator();
    }

    fn misc_calculator(&self) -> Option<std::cell::Ref<'_, MiscCalculator>> {
        if self.misc.borrow().is_none() {
            let calc = self.calc.clone();
            self.misc.replace(guarded(|| MiscCalculator::new(&calc)).ok());
        }
        std::cell::Ref::filter_map(self.misc.borrow(), Option::as_ref).ok()
    }
}

fn sidebar_stats(env: &Env) -> SidebarStats {
    let minion = env.minion.borrow().as_ref().map(actor_stats);
    SidebarStats { player: actor_stats(&env.player), minion, item_warnings: env.item_warnings.borrow().clone() }
}

/// `partyTab:exportBuffs` for each `ExportedBuffs` element: nothing without "Export Support".
fn exported_party_buffs(calc: &CalcBuild) -> Vec<(String, String)> {
    if !calc.party_export_buffs.get() {
        return Vec::new();
    }
    calc.buff_exports.borrow().as_ref().map(party::export::exported_buffs).unwrap_or_default()
}

fn actor_stats(actor: &ActorRef) -> ActorStats {
    let output = snapshot(&actor.output().borrow());
    let breakdowns = actor.breakdown().map(|b| breakdown_keys(&b.borrow()));
    let Some(skill) = actor.main_skill() else { return ActorStats { output, breakdowns, ..Default::default() } };
    let skill_flags: BTreeSet<String> = skill.skill_flags(false).iter().cloned().collect();
    ActorStats {
        output,
        skill_flags,
        info_message: skill.info_message.borrow().clone(),
        info_message2: skill.info_message2.borrow().clone(),
        disable_reason: skill.disable_reason.borrow().clone(),
        breakdowns,
    }
}

/// `actor.output` as a plain table, nested outputs (`MainHand`, `Minion`) as sub-tables.
pub fn snapshot(output: &Output) -> Table {
    let mut table = Table::new();
    for (key, value) in output.values() {
        table.set(key.as_str(), value.clone());
    }
    for (key, child) in output.children() {
        table.set(key.as_str(), Value::table(snapshot(&child.borrow())));
    }
    table
}
