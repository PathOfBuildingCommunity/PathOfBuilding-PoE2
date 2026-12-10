//! The tab's own state: the export site choice, the build planner set pickers and option
//! ("ImportTab BuildPlanner export option" in TestImportTab_spec), and the title subtext.

use eframe::egui::Context;
use pob_build::BuildDocument;
use pob_build::skills::SkillSet;
use serde_json::json;

use super::planner_ui::{PlannerExport, set_generated_item_text};
use super::sites::{SITES, export_sites};
use super::{initial_export_site, title};
use crate::build::state::BuildState;

fn new_build() -> BuildState {
    BuildState::new_build(None, 0.0).expect("new build")
}

#[test]
fn export_site_follows_the_last_one_picked() {
    let first = export_sites().next().unwrap().0;
    let (last, site) = export_sites().last().unwrap();
    assert_ne!(first, last);
    assert_eq!(initial_export_site(Some(site.id)), last);
    assert_eq!(initial_export_site(None), first);
    assert_eq!(initial_export_site(Some("Pastebin")), first, "an unknown or import-only site falls back to the first");
    let import_only = SITES.iter().find(|s| !s.can_export()).map(|s| s.id);
    assert_eq!(initial_export_site(import_only), first);
}

/// "defaults to true and persists false and true XML values".
#[test]
fn generated_item_text_option_round_trips() {
    let doc = BuildDocument::new();
    assert!(doc.import.use_generated_item_text);
    let saved = doc.save();
    assert!(saved.contains(r#"useGeneratedItemText="true""#), "{saved}");
    let reload = |text: &str| BuildDocument::load(text).expect("load").import.use_generated_item_text;
    assert!(!reload(&saved.replace(r#"useGeneratedItemText="true""#, r#"useGeneratedItemText="false""#)));
    assert!(reload(&saved));
    assert!(reload(&saved.replace(r#" useGeneratedItemText="true""#, "")));

    let mut doc = BuildDocument::load(&saved).unwrap();
    doc.import.use_generated_item_text = false;
    assert!(doc.save().contains(r#"useGeneratedItemText="false""#));
}

/// "marks the build modified when toggled".
#[test]
fn toggling_generated_item_text_marks_the_build_modified() {
    let mut build = new_build();
    assert!(!build.unsaved);
    set_generated_item_text(&mut build, false);
    assert!(!build.doc.import.use_generated_item_text);
    assert!(build.unsaved);
}

/// `RefreshBuildPlannerSets`: the pickers start on the first sets, not the active ones, and
/// go back to them when the build's sets change.
#[test]
fn planner_pickers_reset_to_the_first_sets() {
    let mut build = new_build();
    let first = build.doc.skills.skill_set_order[0];
    build.doc.skills.skill_sets.insert(7, SkillSet { id: 7, title: Some("Boss".into()), ..Default::default() });
    build.doc.skills.skill_set_order.push(7);
    build.doc.skills.active_skill_set_id = 7;
    let mut export = PlannerExport::new(&build);
    assert_eq!(export.picked_sets(), (1, Some(first), build.doc.items.item_set_order.first().copied()));

    export.pick_skill_set(7);
    export.refresh_sets(&build);
    assert_eq!(export.picked_sets().1, Some(7), "unchanged sets keep the choice");

    export.pick_skill_set(first);
    build.doc.skills.skill_set_order.reverse();
    export.refresh_sets(&build);
    assert_eq!(export.picked_sets().1, Some(7), "a reorder starts again from the new first set");
    build.doc.skills.skill_sets.get_mut(&7).unwrap().title = Some("Mapping".into());
    export.pick_skill_set(first);
    export.refresh_sets(&build);
    assert_eq!(export.picked_sets().1, Some(7), "a rename resets too");
}

#[test]
fn title_subtext_lasts_until_the_build_name_or_class_changes() {
    let ctx = Context::default();
    let mut build = new_build();
    assert_eq!(title::subtext(&ctx, &build), None);
    title::set(&ctx, &build, &json!({ "name": "Hero", "class": "Witch", "league": "Standard" }));
    assert_eq!(title::subtext(&ctx, &build).as_deref(), Some("Unnamed build (Hero, Witch, Standard)"));
    build.name = "Renamed".into();
    assert_eq!(title::subtext(&ctx, &build), None);
    build.name = "Unnamed build".into();
    assert_eq!(title::subtext(&ctx, &build), None, "a stale subtext is forgotten");
}
