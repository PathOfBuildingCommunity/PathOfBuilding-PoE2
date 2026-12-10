//! `HeadlessWrapper.lua` `loadBuildFromJSON`: a new build with a character's items, skills
//! and passive tree imported, without the UI.

use std::rc::Rc;

use anyhow::{Context, Result, bail};
use pob_build::BuildDocument;
use pob_calc::calcs::{build_output, wipe_global_cache};
use pob_calc::model::{CalcBuild, Mode};
use pob_tree::spec::ImportedJewelData;
use serde_json::Value as Json;

use super::{ImportOptions, ImportTarget, import_items_and_skills, import_passive_tree_and_jewels};
use crate::doc_sync::DocLink;
use crate::weapon_sets::{Validate, WeaponSetValidity};
use crate::{guarded, party};

/// `loadBuildFromJSON(characterJSON)`: a new build, then `ImportItemsAndSkills` and
/// `ImportPassiveTreeAndJewels` with the import tab's default options. The JSON is a
/// character object; the character endpoint's `{ "character": ... }` wrapper is also taken.
pub fn load_build_from_json(text: &str) -> Result<BuildDocument> {
    let json: Json = serde_json::from_str(text.trim_start_matches('\u{feff}')).context("parsing character JSON")?;
    let character = json.get("character").filter(|c| c.is_object()).unwrap_or(&json);
    if !character.is_object() {
        bail!("character JSON must be an object");
    }
    let mut build = HeadlessBuild::new(BuildDocument::new())?;
    let options = ImportOptions::default();
    import_items_and_skills(&mut build, character, &options);
    import_passive_tree_and_jewels(&mut build, character, &options);
    build.into_document()
}

/// A build document with its calculation model, kept in step the way the app's open build
/// is: the live spec and socket groups are written back before every reload.
pub struct HeadlessBuild {
    doc: BuildDocument,
    calc: Rc<CalcBuild>,
    link: DocLink,
    weapon_sets: WeaponSetValidity,
    /// The imported `jewel_data` and the spec (1-based) it belongs to.
    jewel_data: Option<(f64, ImportedJewelData)>,
    revision: u64,
    error: Option<String>,
}

impl HeadlessBuild {
    pub fn new(doc: BuildDocument) -> Result<Self> {
        let calc = crate::load_build(&doc.save())?;
        party::install_from_doc(&calc, &doc.party);
        let mut build = Self { doc, calc, link: DocLink::default(), weapon_sets: WeaponSetValidity::default(), jewel_data: None, revision: 0, error: None };
        build.link.relink(&build.calc, &build.doc);
        build.recalc();
        Ok(build)
    }

    /// The document with the live spec and socket groups written back; fails when a reload
    /// or calculation along the way did.
    pub fn into_document(mut self) -> Result<BuildDocument> {
        if let Some(error) = self.error.take() {
            bail!(error);
        }
        self.sync_spec_to_doc();
        Ok(self.doc)
    }

    fn reload_with(&mut self, validate: &Validate) {
        let text = self.doc.save();
        match guarded(|| crate::load_build(&text)) {
            Ok(Ok(calc)) => {
                party::carry_over(&self.calc, &calc);
                self.calc = calc;
                self.restore_jewel_data();
                self.link.relink(&self.calc, &self.doc);
                self.recalc_with(validate);
            }
            Ok(Err(e)) | Err(e) => self.error = Some(format!("{e:#}")),
        }
    }

    /// `CalcsTab:BuildOutput(validateWeaponSets)`: recalculated when moving socket groups to
    /// the weapon sets their skills work in changed any.
    fn recalc_with(&mut self, validate: &Validate) {
        wipe_global_cache();
        let calc = self.calc.clone();
        self.revision += 1;
        let result = guarded(|| build_output(&calc, Mode::Main)).and_then(|env| {
            if !self.weapon_sets.reconcile(&calc, &env, self.revision, validate) {
                return Ok(());
            }
            wipe_global_cache();
            let env = guarded(|| build_output(&calc, Mode::Main))?;
            self.weapon_sets.cache_env(&calc, Some(&env), self.revision);
            Ok(())
        });
        if let Err(e) = result {
            self.error = Some(format!("{e:#}"));
        }
    }

    fn restore_jewel_data(&mut self) {
        let active = self.doc.tree.active_spec;
        let data = self.jewel_data.as_ref().filter(|(spec, _)| *spec == active).map(|(_, d)| d.clone());
        self.calc.spec.borrow_mut().jewel_data = data;
    }
}

impl ImportTarget for HeadlessBuild {
    fn doc_mut(&mut self) -> &mut BuildDocument {
        &mut self.doc
    }

    fn calc(&self) -> &Rc<CalcBuild> {
        &self.calc
    }

    fn sync_spec_to_doc(&mut self) {
        self.link.write_to_doc(&self.calc, &mut self.doc);
        crate::write_spec_to_doc(&self.calc.spec.borrow(), &mut self.doc);
    }

    fn reload(&mut self) {
        self.reload_with(&Validate::None);
    }

    fn reload_validating_weapon_sets(&mut self) {
        self.reload_with(&Validate::All);
    }

    fn recalc(&mut self) {
        self.recalc_with(&Validate::None);
    }

    fn set_imported_jewel_data(&mut self, data: Option<ImportedJewelData>) {
        self.jewel_data = data.map(|d| (self.doc.tree.active_spec, d));
        self.restore_jewel_data();
    }

    fn mark_unsaved(&mut self) {}
}
