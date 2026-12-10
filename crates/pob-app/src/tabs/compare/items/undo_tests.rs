//! The Compare tab's item edits of the open build (Copy, Equip, the item set switch) are
//! undoable in its Items tab, as Lua's `itemsTab:AddUndoState()` after each.

use pob_build::sections::ItemSet;
use serde_json::json;

use super::{Action, ItemsView};
use crate::build::state::BuildState;
use crate::settings::Settings;
use crate::tabs::AppContext;
use crate::tabs::compare::ViewContext;
use crate::tabs::compare::entry::CompareEntry;
use crate::tabs::import::character::{ImportOptions, import_items_and_skills};
use crate::tabs::items::ItemsTab;

/// A compared build wearing a Wrapped Cap.
fn compared_build() -> CompareEntry {
    let mut build = BuildState::new_build(None, 0.0).expect("new build");
    let helmet = json!({ "id": "helmet", "frameType": 0, "name": "", "typeLine": "Wrapped Cap", "inventoryId": "Helm", "ilvl": 10, "properties": [] });
    import_items_and_skills(&mut build, &json!({ "level": 12, "equipment": [helmet], "skills": [] }), &ImportOptions::default());
    build.sync_spec_to_doc();
    CompareEntry::from_xml(&build.doc.save(), "compared").expect("compared build")
}

fn helmet(build: &BuildState) -> Option<String> {
    let set = build.doc.items.active_item_set()?;
    set.slot("Helmet").and_then(|s| s.item_id).filter(|id| *id != 0.0).map(|id| id.to_string())
}

#[test]
fn copy_equip_and_item_set_switch_are_undoable_in_the_items_tab() {
    let settings = Settings::default();
    let ctx = AppContext { settings: &settings };
    let mut primary = BuildState::new_build(None, 0.0).expect("new build");
    primary.doc.items.item_sets.insert(2, ItemSet::new(2, "Second"));
    primary.doc.items.item_set_order.push(2);
    let mut entry = compared_build();
    let mut view = ItemsView::default();
    let mut apply = |primary: &mut BuildState, action: Action| {
        let mut cx = ViewContext { ctx: &ctx, primary, primary_name: "primary", entry: &mut entry };
        view.apply(action, &mut cx);
        view.take_outside_undo()
    };

    let copied = apply(&mut primary, Action::Copy("Helmet".into()));
    assert_eq!((primary.doc.items.items.len(), helmet(&primary)), (1, None), "Copy adds the item only");
    let equipped = apply(&mut primary, Action::Equip("Helmet".into()));
    assert!(helmet(&primary).is_some(), "Equip wears it");
    let switched = apply(&mut primary, Action::PrimaryItemSet(2));
    assert_eq!(primary.doc.items.active_item_set_id, 2);
    assert_eq!((copied.items.len(), equipped.items.len(), switched.items.len()), (1, 1, 1));

    let mut items_tab = ItemsTab::new();
    for states in [copied, equipped, switched] {
        items_tab.record_outside_undo(states.items);
    }
    items_tab.step_history(&mut primary, true);
    assert_eq!(primary.doc.items.active_item_set_id, 1, "the set switch is undone");
    assert!(helmet(&primary).is_some());
    items_tab.step_history(&mut primary, true);
    assert_eq!(helmet(&primary), None, "the Equip is undone");
    items_tab.step_history(&mut primary, true);
    assert!(primary.doc.items.items.is_empty(), "the Copy is undone");
}
