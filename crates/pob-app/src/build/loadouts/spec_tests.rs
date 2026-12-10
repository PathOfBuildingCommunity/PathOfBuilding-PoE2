//! `spec/System/TestLoadouts_spec.lua`: the loadout edits of `buildMode` and
//! `BuildSetService` (new, copy, rename, delete, custom, reorder) on a build with an
//! equipped body armour, and the Manage Loadouts list's F2 rename.

use std::collections::BTreeSet;

use pob_build::config::ConfigValue;
use pob_build::loadouts::{Loadout, Loadouts};
use pob_build::skills::{GemInstance, SocketGroup};
use pob_engine::LATEST_TREE_VERSION;
use pob_engine::import::doc_items::DocItems;

use super::manage::{ManagePopup, copy_loadout, custom_loadout, delete_loadout, delete_named_loadout, new_loadout, rename_loadout, spec_names};
use super::reorder::reorder_loadout;
use super::set_active_loadout;
use crate::build::state::BuildState;
use crate::tabs::items::sets as item_sets;

/// `before_each`: a new build wearing "New Item".
fn new_state() -> BuildState {
    let mut state = BuildState::new_build(None, 0.0).expect("new build");
    let calc = state.calc.clone();
    {
        let mut spec = calc.spec.borrow_mut();
        let mut items = DocItems { doc: &mut state.doc, tree_jewels: &mut spec.jewels };
        let id = items.add_or_replace("New Item\nElementalist Robe\nEnergy Shield: 116\n+95 to maximum Life".into(), None);
        items.equip("Body Armour", id);
    }
    state.reload();
    state.unsaved = false;
    state
}

fn loadouts(state: &BuildState) -> Loadouts {
    Loadouts::sync(&state.doc, LATEST_TREE_VERSION)
}

/// `build.loadoutsList` titles.
fn loadout_titles(state: &BuildState) -> Vec<String> {
    loadouts(state).specs.iter().map(|spec| spec_title(state, *spec)).collect()
}

fn spec_title(state: &BuildState, spec: usize) -> String {
    state.doc.tree.specs[spec - 1].title.clone().unwrap_or_else(|| "Default".into())
}

fn spec_order(state: &BuildState) -> Vec<String> {
    (1..=state.doc.tree.specs.len()).map(|spec| spec_title(state, spec)).collect()
}

fn get(state: &BuildState, name: &str) -> Option<Loadout> {
    loadouts(state).by_name(&state.doc, name, LATEST_TREE_VERSION)
}

/// `SetActiveLoadout(GetLoadoutByName(name))`.
fn activate(state: &mut BuildState, name: &str) {
    let loadout = get(state, name).expect("loadout");
    set_active_loadout(state, loadout);
}

/// The active tree, item set, skill set and config set.
fn active(state: &BuildState) -> (usize, u32, u32, u32) {
    let doc = &state.doc;
    (doc.tree.active_spec as usize, doc.items.active_item_set_id, doc.skills.active_skill_set_id, doc.config.active_config_set_id)
}

/// `getActiveLoadoutIndex`: the loadout titled like the active tree.
fn active_loadout_index(state: &BuildState) -> Option<usize> {
    let title = spec_title(state, state.doc.tree.active_spec as usize);
    loadout_titles(state).iter().position(|t| *t == title).map(|i| i + 1)
}

/// `assertActiveLoadoutByName`: the active tree and sets all carry the name.
fn assert_active_loadout(state: &BuildState, name: &str) {
    let doc = &state.doc;
    assert_eq!(spec_title(state, doc.tree.active_spec as usize), name);
    assert_eq!(doc.items.item_sets[&doc.items.active_item_set_id].title, name);
    assert_eq!(doc.skills.skill_sets[&doc.skills.active_skill_set_id].title.as_deref(), Some(name));
    assert_eq!(doc.config.config_sets[&doc.config.active_config_set_id].title.as_deref(), Some(name));
}

fn item_titles(state: &BuildState) -> Vec<(u32, String)> {
    state.doc.items.item_set_order.iter().map(|id| (*id, state.doc.items.item_sets[id].title.clone())).collect()
}

fn skill_titles(state: &BuildState) -> Vec<(u32, String)> {
    state.doc.skills.skill_set_order.iter().map(|id| (*id, state.doc.skills.skill_sets[id].title.clone().unwrap_or_default())).collect()
}

fn config_titles(state: &BuildState) -> Vec<(u32, String)> {
    state.doc.config.config_set_order.iter().map(|id| (*id, state.doc.config.config_sets[id].title.clone().unwrap_or_default())).collect()
}

/// `BuildSetService:DeleteLoadout(index, build.loadoutsList, spec)`.
fn service_delete(state: &mut BuildState, index: usize) {
    let mut list = loadouts(state);
    let active = list.active_index(&state.doc).max(1);
    delete_loadout(state, &mut list, index, active);
}

/// `configTab:DeleteConfigSet(configSetOrderList[order], order)`.
fn delete_config_set(state: &mut BuildState, order: usize) {
    let id = state.doc.config.config_set_order[order - 1];
    state.doc.config.delete_config_set(id, order - 1);
}

fn body_armour(state: &BuildState, set: u32) -> Option<f64> {
    state.doc.items.item_sets[&set].slot("Body Armour").and_then(|s| s.item_id)
}

fn one_gem_group(name: &str) -> Vec<SocketGroup> {
    vec![SocketGroup { gem_list: vec![GemInstance::new(name, 20.0, 20.0)], ..Default::default() }]
}

fn with_loadouts(names: &[&str]) -> BuildState {
    let mut state = new_state();
    for name in names {
        new_loadout(&mut state, name);
    }
    state
}

mod build {
    use super::*;

    #[test]
    fn new_loadout_is_named_and_active() {
        let state = with_loadouts(&["Loadout Name"]);
        assert_eq!(loadout_titles(&state), ["Default", "Loadout Name"]);
        assert_eq!(active(&state), (2, 2, 2, 2));
        assert!(state.unsaved);
    }

    #[test]
    fn new_loadout_with_a_link_identifier() {
        let state = with_loadouts(&["Loadout Name {1}"]);
        let list = loadouts(&state);
        assert_eq!(list.specs.len(), 1, "linked names are not in loadoutsList");
        assert_eq!(list.list.len(), 7);
        assert_eq!(list.list[2], "Loadout Name {1}");
        assert_eq!(active(&state), (2, 2, 2, 2));
        assert!(state.unsaved);
    }

    #[test]
    fn copy_loadout_copies_the_tree_and_every_set() {
        let mut state = new_state();
        copy_loadout(&mut state, "Default", "Loadout Name");
        assert_eq!(loadout_titles(&state), ["Default", "Loadout Name"]);
        assert_eq!(spec_title(&state, 2), "Loadout Name");
        assert_eq!(item_titles(&state)[1], (2, "Loadout Name".into()));
        assert_eq!(skill_titles(&state)[1], (2, "Loadout Name".into()));
        assert_eq!(config_titles(&state)[1], (2, "Loadout Name".into()));
        assert_eq!(body_armour(&state, 2), body_armour(&state, 1));
        assert!(state.unsaved);
    }

    #[test]
    fn copy_loadout_copies_the_only_item_set() {
        let mut state = with_loadouts(&["Loadout Name"]);
        item_sets::delete_set(&mut state.doc.items, 2);
        item_sets::set_active(&mut state.doc.items, 1);
        assert_eq!(state.doc.items.item_set_order.len(), 1);
        copy_loadout(&mut state, "Loadout Name", "Copied Loadout");
        assert_eq!(loadouts(&state).specs.len(), 2);
        let copy = *state.doc.items.item_set_order.last().unwrap();
        assert!(body_armour(&state, 1).is_some());
        assert_eq!(body_armour(&state, copy), body_armour(&state, 1));
    }

    #[test]
    fn copy_loadout_copies_the_only_skill_set() {
        let mut state = with_loadouts(&["Loadout Name"]);
        let skills = &mut state.doc.skills;
        skills.delete_skill_set(2, 1);
        skills.set_active_skill_set(Some(1));
        assert_eq!(skills.skill_set_order.len(), 1);
        skills.skill_sets.get_mut(&1).unwrap().socket_groups = one_gem_group("TestGem");
        state.reload();
        copy_loadout(&mut state, "Loadout Name", "Copied Loadout");
        assert_eq!(loadouts(&state).specs.len(), 2);
        let copy = *state.doc.skills.skill_set_order.last().unwrap();
        assert_eq!(state.doc.skills.skill_sets[&copy].socket_groups[0].gem_list[0].name_spec, "TestGem");
    }

    #[test]
    fn copy_loadout_copies_the_only_config_set() {
        let mut state = with_loadouts(&["Loadout Name"]);
        delete_config_set(&mut state, 2);
        state.doc.config.set_active_config_set(Some(1));
        assert_eq!(state.doc.config.config_set_order.len(), 1);
        let input = ConfigValue::Num(123.0);
        state.doc.config.config_sets.get_mut(&1).unwrap().input.insert("testVar".into(), input.clone());
        copy_loadout(&mut state, "Loadout Name", "Copied Loadout");
        assert_eq!(loadouts(&state).specs.len(), 2);
        let copy = *state.doc.config.config_set_order.last().unwrap();
        assert_eq!(state.doc.config.config_sets[&copy].input.get("testVar"), Some(&input));
    }

    #[test]
    fn delete_loadout_activates_the_requested_loadout() {
        let mut state = with_loadouts(&["Delete Me"]);
        assert_eq!(loadouts(&state).specs.len(), 2);
        state.unsaved = false;
        delete_named_loadout(&mut state, "Delete Me", "Default");
        assert_eq!(state.doc.tree.specs.len(), 1);
        assert_eq!(item_titles(&state).len(), 1);
        assert!(!state.doc.skills.skill_sets.contains_key(&2) && !state.doc.config.config_sets.contains_key(&2));
        assert_eq!(active(&state), (1, 1, 1, 1));
        assert!(state.unsaved);
    }

    #[test]
    fn deleting_the_first_of_two_loadouts_keeps_the_other_sets_ids() {
        let mut state = with_loadouts(&["Do not delete"]);
        delete_named_loadout(&mut state, "Default", "Do not delete");
        assert_eq!(spec_order(&state), ["Do not delete"]);
        assert_eq!(active(&state), (1, 2, 2, 2));
        assert_eq!(item_titles(&state), [(2, "Do not delete".into())]);
        assert_eq!(skill_titles(&state), [(2, "Do not delete".into())]);
        assert_eq!(config_titles(&state), [(2, "Do not delete".into())]);
        assert!(state.unsaved);
    }

    #[test]
    fn deleting_the_first_of_several_loadouts_keeps_the_other_sets_ids() {
        let mut state = with_loadouts(&["Do not delete 1", "Do not delete 2"]);
        delete_named_loadout(&mut state, "Default", "Do not delete 1");
        assert_eq!(spec_order(&state), ["Do not delete 1", "Do not delete 2"]);
        let expected = [(2, "Do not delete 1".to_string()), (3, "Do not delete 2".to_string())];
        assert_eq!(item_titles(&state), expected);
        assert_eq!(skill_titles(&state), expected);
        assert_eq!(config_titles(&state), expected);
        assert_eq!(active(&state), (1, 2, 2, 2));
        assert!(state.unsaved);
    }

    #[test]
    fn deleting_a_loadout_keeps_singleton_sets_it_shares() {
        let mut state = with_loadouts(&["Second"]);
        item_sets::delete_set(&mut state.doc.items, 2);
        state.doc.skills.delete_skill_set(2, 1);
        delete_config_set(&mut state, 2);
        item_sets::set_active(&mut state.doc.items, 1);
        state.doc.skills.set_active_skill_set(Some(1));
        state.doc.config.set_active_config_set(Some(1));
        state.doc.skills.skill_sets.get_mut(&1).unwrap().socket_groups = one_gem_group("TestGem");
        state.reload();
        let input = ConfigValue::Num(123.0);
        state.doc.config.config_sets.get_mut(&1).unwrap().input.insert("testVar".into(), input.clone());
        let armour = body_armour(&state, 1);
        assert!(armour.is_some());

        delete_named_loadout(&mut state, "Second", "Default");
        assert_eq!(body_armour(&state, 1), armour);
        assert_eq!(state.doc.skills.skill_sets[&1].socket_groups[0].gem_list[0].name_spec, "TestGem");
        assert_eq!(state.doc.config.config_sets[&1].input.get("testVar"), Some(&input));
    }

    #[test]
    fn rename_loadout_retitles_the_tree_and_every_set() {
        let mut state = with_loadouts(&["Old Loadout"]);
        state.unsaved = false;
        rename_loadout(&mut state, "Old Loadout", "New Loadout");
        assert_eq!(loadout_titles(&state)[1], "New Loadout");
        let loadout = get(&state, "New Loadout").expect("renamed loadout");
        assert_eq!(spec_title(&state, loadout.spec.unwrap()), "New Loadout");
        assert_eq!(state.doc.items.item_sets[&loadout.item_set.unwrap()].title, "New Loadout");
        assert_eq!(state.doc.skills.skill_sets[&loadout.skill_set.unwrap()].title.as_deref(), Some("New Loadout"));
        assert_eq!(state.doc.config.config_sets[&loadout.config_set.unwrap()].title.as_deref(), Some("New Loadout"));
        assert!(get(&state, "Old Loadout").is_none());
        assert!(state.unsaved);
    }
}

mod reorder {
    use super::*;

    const ABC: [&str; 3] = ["Loadout A", "Loadout B", "Loadout C"];

    fn reorder(state: &mut BuildState, old: usize, new: usize) {
        let list = loadouts(state);
        reorder_loadout(state, &list, old, new);
    }

    /// `names` as new loadouts, then `filtered` config sets from the third on deleted, so
    /// those trees are no loadouts.
    fn filtered_state(names: &[&str], filtered: usize) -> BuildState {
        let mut state = with_loadouts(names);
        for _ in 0..filtered {
            delete_config_set(&mut state, 3);
        }
        state
    }

    /// Moves `old` to `new` with `active_name` active: the loadout and tree order after.
    fn check(state: &mut BuildState, active_name: &str, (old, new): (usize, usize), loadouts_after: &[&str], specs_after: &[&str]) {
        activate(state, active_name);
        state.unsaved = false;
        reorder(state, old, new);
        assert_eq!(loadout_titles(state), loadouts_after);
        assert_eq!(spec_order(state), specs_after);
        assert_active_loadout(state, active_name);
        assert!(state.unsaved);
    }

    fn check_abc(active_name: &str, moved: (usize, usize), order: [&str; 4]) {
        check(&mut with_loadouts(&ABC), active_name, moved, &order, &order);
    }

    #[test]
    fn the_same_index_changes_nothing() {
        let mut state = with_loadouts(&ABC);
        activate(&mut state, "Loadout A");
        state.unsaved = false;
        reorder(&mut state, 2, 2);
        assert_eq!(loadout_titles(&state), ["Default", "Loadout A", "Loadout B", "Loadout C"]);
        assert_eq!(spec_order(&state), ["Default", "Loadout A", "Loadout B", "Loadout C"]);
        assert_active_loadout(&state, "Loadout A");
        assert!(!state.unsaved);
    }

    #[test]
    fn forward_with_the_active_loadout_moving() {
        check_abc("Loadout A", (2, 4), ["Default", "Loadout B", "Loadout C", "Loadout A"]);
    }

    #[test]
    fn forward_with_the_active_loadout_after_the_move() {
        check_abc("Loadout C", (2, 3), ["Default", "Loadout B", "Loadout A", "Loadout C"]);
    }

    #[test]
    fn forward_with_the_active_loadout_inside_the_move() {
        check_abc("Loadout B", (2, 4), ["Default", "Loadout B", "Loadout C", "Loadout A"]);
    }

    #[test]
    fn backward_with_the_active_loadout_moving() {
        check_abc("Loadout C", (4, 2), ["Default", "Loadout C", "Loadout A", "Loadout B"]);
    }

    #[test]
    fn backward_with_the_active_loadout_inside_the_move() {
        check_abc("Loadout B", (4, 2), ["Default", "Loadout C", "Loadout A", "Loadout B"]);
    }

    #[test]
    fn backward_with_the_active_loadout_before_the_move() {
        check_abc("Loadout A", (4, 3), ["Default", "Loadout A", "Loadout C", "Loadout B"]);
    }

    #[test]
    fn filtered_list_indices_differ_from_the_tree_list() {
        let mut state = filtered_state(&["Loadout A", "Filtered", "Loadout C", "Loadout D"], 1);
        assert_eq!(loadout_titles(&state), ["Default", "Loadout A", "Loadout C", "Loadout D"]);
        check(&mut state, "Loadout A", (2, 4), &["Default", "Loadout C", "Loadout D", "Loadout A"], &["Default", "Loadout C", "Filtered", "Loadout D", "Loadout A"]);
    }

    #[test]
    fn filtered_list_moving_backward() {
        let mut state = filtered_state(&["Loadout A", "Filtered", "Loadout C", "Loadout D"], 1);
        check(&mut state, "Loadout A", (4, 2), &["Default", "Loadout D", "Loadout A", "Loadout C"], &["Default", "Loadout D", "Filtered", "Loadout A", "Loadout C"]);
    }

    #[test]
    fn filtered_tree_first_in_the_list() {
        let mut state = with_loadouts(&["Filtered", "Loadout B", "Loadout C", "Loadout D"]);
        delete_named_loadout(&mut state, "Default", "Loadout D");
        delete_config_set(&mut state, 1);
        assert_eq!(loadout_titles(&state), ["Loadout B", "Loadout C", "Loadout D"]);
        check(&mut state, "Loadout D", (3, 2), &["Loadout B", "Loadout D", "Loadout C"], &["Filtered", "Loadout B", "Loadout D", "Loadout C"]);
    }

    #[test]
    fn several_filtered_trees() {
        let mut state = filtered_state(&["Loadout A", "Filtered", "Filtered 2", "Loadout C", "Loadout D"], 2);
        assert_eq!(loadout_titles(&state), ["Default", "Loadout A", "Loadout C", "Loadout D"]);
        let specs = ["Default", "Loadout C", "Filtered", "Filtered 2", "Loadout D", "Loadout A"];
        check(&mut state, "Loadout A", (2, 4), &["Default", "Loadout C", "Loadout D", "Loadout A"], &specs);
    }

    #[test]
    fn several_filtered_trees_moving_backward() {
        let mut state = filtered_state(&["Loadout A", "Filtered", "Filtered 2", "Loadout C", "Loadout D"], 2);
        let specs = ["Default", "Loadout D", "Filtered", "Filtered 2", "Loadout A", "Loadout C"];
        check(&mut state, "Loadout A", (4, 2), &["Default", "Loadout D", "Loadout A", "Loadout C"], &specs);
    }

    #[test]
    fn the_active_loadout_stays_active_with_a_filtered_list() {
        let mut state = filtered_state(&["Loadout A", "Filtered", "Active", "Loadout D"], 1);
        activate(&mut state, "Active");
        state.unsaved = false;
        reorder(&mut state, 2, 4);
        assert_active_loadout(&state, "Active");
        assert!(state.unsaved);
    }

    #[test]
    fn out_of_bounds_indices_change_nothing() {
        let mut state = with_loadouts(&["Valid Loadout"]);
        state.unsaved = false;
        let before = loadouts(&state).specs;
        reorder(&mut state, 10, 20);
        assert_eq!(loadouts(&state).specs, before);
        assert!(!state.unsaved);
    }

    #[test]
    fn moving_a_loadout_backward() {
        let mut state = with_loadouts(&["First", "Second", "Third"]);
        state.unsaved = false;
        reorder(&mut state, 4, 2);
        let titles = loadout_titles(&state);
        assert_eq!((titles[1].as_str(), titles[3].as_str()), ("Third", "Second"));
        assert!(state.unsaved);
    }

    #[test]
    fn the_default_loadout_moves_and_back() {
        let mut state = filtered_state(&["Loadout A", "Filtered", "Active", "Loadout D"], 1);
        assert_eq!(loadout_titles(&state), ["Default", "Loadout A", "Active", "Loadout D"]);
        check(&mut state, "Active", (1, 4), &["Loadout A", "Active", "Loadout D", "Default"], &["Loadout A", "Active", "Filtered", "Loadout D", "Default"]);
        check(&mut state, "Active", (4, 1), &["Default", "Loadout A", "Active", "Loadout D"], &["Default", "Loadout A", "Filtered", "Active", "Loadout D"]);
    }
}

mod service {
    use super::*;

    #[test]
    fn creates_a_loadout() {
        let state = with_loadouts(&["Loadout Name"]);
        assert_eq!(loadout_titles(&state), ["Default", "Loadout Name"]);
        assert!(state.unsaved);
    }

    #[test]
    fn copy_loadout_selects_the_copy() {
        let mut state = new_state();
        copy_loadout(&mut state, "Default", "Loadout Name");
        assert_eq!(loadout_titles(&state), ["Default", "Loadout Name"]);
        assert_eq!(active_loadout_index(&state), Some(2));
        assert!(state.unsaved);
    }

    #[test]
    fn renames_a_loadout() {
        let mut state = with_loadouts(&["New Loadout"]);
        rename_loadout(&mut state, "New Loadout", "Renamed Loadout");
        assert_eq!(loadout_titles(&state), ["Default", "Renamed Loadout"]);
        assert!(state.unsaved);
    }

    #[test]
    fn deleting_the_current_loadout_activates_the_one_before() {
        let mut state = with_loadouts(&["Delete Me"]);
        activate(&mut state, "Delete Me");
        service_delete(&mut state, 2);
        assert_eq!(loadout_titles(&state).len(), 1);
        assert_eq!(active(&state), (1, 1, 1, 1));
    }

    #[test]
    fn deleting_the_loadout_before_the_current() {
        let mut state = with_loadouts(&["Do not delete"]);
        activate(&mut state, "Do not delete");
        service_delete(&mut state, 1);
        assert_eq!(loadout_titles(&state), ["Do not delete"]);
        assert_eq!(active_loadout_index(&state), Some(1));
    }

    #[test]
    fn deleting_the_loadout_after_the_current() {
        let mut state = with_loadouts(&["Do not delete", "Delete Me"]);
        activate(&mut state, "Do not delete");
        service_delete(&mut state, 3);
        assert_eq!(loadout_titles(&state).len(), 2);
        assert_eq!(active(&state), (2, 2, 2, 2));
    }

    #[test]
    fn custom_loadout_of_new_sets() {
        let mut state = new_state();
        custom_loadout(&mut state, "Custom Loadout", None, None, None, None);
        assert_eq!(loadout_titles(&state), ["Default", "Custom Loadout"]);
        assert!(state.unsaved);
    }

    #[test]
    fn custom_loadout_copying_every_set() {
        let mut state = new_state();
        let default = get(&state, "Default").unwrap();
        custom_loadout(&mut state, "Custom Loadout from Existing", default.spec, default.item_set, default.skill_set, default.config_set);
        assert_eq!(loadout_titles(&state), ["Default", "Custom Loadout from Existing"]);
        assert!(state.unsaved);
    }

    #[test]
    fn custom_loadout_mixing_new_and_copied_sets() {
        let mut state = new_state();
        let counts = |state: &BuildState| (state.doc.tree.specs.len(), state.doc.skills.skill_sets.len(), state.doc.items.item_sets.len(), state.doc.config.config_sets.len());
        custom_loadout(&mut state, "All New Sets", None, None, None, None);
        assert_eq!(counts(&state), (2, 2, 2, 2));
        custom_loadout(&mut state, "Mixed Sets", None, Some(1), Some(1), Some(1));
        assert_eq!(counts(&state), (3, 3, 3, 3));
        let mixed = get(&state, "Mixed Sets").unwrap();
        assert!(mixed.item_set != Some(1) && mixed.skill_set != Some(1) && mixed.config_set != Some(1));
        assert_active_loadout(&state, "Mixed Sets");
        assert!(state.unsaved);
    }

    #[test]
    fn custom_loadout_is_selected() {
        let mut state = new_state();
        custom_loadout(&mut state, "Should Be Selected", None, None, None, None);
        assert_eq!(active_loadout_index(&state), Some(2));
        assert_eq!(loadout_titles(&state)[1], "Should Be Selected");
        let loadout = get(&state, "Should Be Selected").unwrap();
        assert!(loadout.spec.is_some() && loadout.item_set.is_some() && loadout.skill_set.is_some() && loadout.config_set.is_some());
        assert!(state.unsaved);
    }

    #[test]
    fn custom_loadout_copying_some_sets() {
        let mut state = new_state();
        custom_loadout(&mut state, "Custom 1", None, None, None, None);
        let custom = get(&state, "Custom 1").unwrap();
        custom_loadout(&mut state, "Custom 1 Modified", custom.spec, Some(1), None, None);
        assert_eq!(loadout_titles(&state).len(), 3);
        assert!(get(&state, "Custom 1 Modified").is_some());
        assert!(state.unsaved);
    }

    #[test]
    fn custom_loadout_copying_a_tree_with_new_sets() {
        let mut state = new_state();
        let default = get(&state, "Default").unwrap();
        custom_loadout(&mut state, "Custom from Default", default.spec, None, None, None);
        assert_eq!(loadout_titles(&state).len(), 2);
        let custom = get(&state, "Custom from Default").unwrap();
        assert_ne!(custom.item_set, default.item_set);
        assert_ne!(custom.skill_set, default.skill_set);
        assert_ne!(custom.config_set, default.config_set);
        assert!(state.unsaved);
    }

    #[test]
    fn spec_name_lookup_has_every_tree_title_once() {
        let names = |state: &BuildState| spec_names(state).into_iter().collect::<BTreeSet<_>>();
        let state = new_state();
        assert_eq!(names(&state), BTreeSet::from(["Default".to_string()]));
        let state = with_loadouts(&["Custom Tree"]);
        assert_eq!(names(&state), BTreeSet::from(["Default".to_string(), "Custom Tree".to_string()]));
        let state = with_loadouts(&["Default"]);
        assert_eq!(state.doc.tree.specs.len(), 2);
        assert_eq!(names(&state).len(), 1);
    }

    #[test]
    fn loadout_lifecycle() {
        let mut state = with_loadouts(&["New Loadout 1", "New Loadout 2"]);
        assert_eq!(loadout_titles(&state), ["Default", "New Loadout 1", "New Loadout 2"]);
        activate(&mut state, "New Loadout 2");
        assert_eq!(active_loadout_index(&state), Some(3));
        copy_loadout(&mut state, "New Loadout 1", "Copy Loadout 1");
        assert_eq!((loadout_titles(&state).len(), active_loadout_index(&state)), (4, Some(4)));
        copy_loadout(&mut state, "New Loadout 2", "Copy Loadout 2");
        assert_eq!((loadout_titles(&state).len(), active_loadout_index(&state)), (5, Some(5)));
        assert_eq!(loadout_titles(&state)[4], "Copy Loadout 2");
        assert!(state.unsaved);
        activate(&mut state, "New Loadout 2");
        assert_eq!(active_loadout_index(&state), Some(3));
        service_delete(&mut state, 1);
        assert_eq!((loadout_titles(&state).len(), active_loadout_index(&state)), (4, Some(2)));
        assert_eq!(loadout_titles(&state)[1], "New Loadout 2");
        service_delete(&mut state, 4);
        assert_eq!((loadout_titles(&state).len(), active_loadout_index(&state)), (3, Some(2)));
        assert_eq!(loadout_titles(&state)[1], "New Loadout 2");
    }

    #[test]
    fn delete_all_but_the_last_loadout_then_copy_it() {
        let names = ["Loadout 1", "Loadout 2", "Loadout 3", "Loadout 4"];
        let mut state = with_loadouts(&names);
        assert_eq!(loadout_titles(&state).len(), 5);
        activate(&mut state, "Loadout 3");
        for i in 1..=4 {
            service_delete(&mut state, 1);
            assert_eq!(loadout_titles(&state).len(), 5 - i);
        }
        assert_eq!(loadout_titles(&state), ["Loadout 4"]);
        for (i, name) in names[..3].iter().enumerate() {
            let copy = format!("{name} Copy");
            copy_loadout(&mut state, "Loadout 4", &copy);
            assert_eq!(loadout_titles(&state).len(), i + 2);
            assert_eq!(loadout_titles(&state)[i + 1], copy);
        }
    }

    #[test]
    fn new_loadout_delete_config_rename_default_and_custom() {
        let mut state = with_loadouts(&["New Loadout"]);
        let config = get(&state, "New Loadout").unwrap().config_set.unwrap();
        state.doc.config.delete_config_set(config, 1);
        state.doc.config.config_sets.get_mut(&1).unwrap().title = Some("Config 1".into());
        custom_loadout(&mut state, "Custom Loadout", None, None, None, Some(1));
        assert_eq!(loadout_titles(&state), ["Custom Loadout"]);
        assert_eq!(active_loadout_index(&state), Some(1));
        let custom = get(&state, "Custom Loadout").unwrap();
        assert_eq!((custom.config_set, custom.item_set, custom.skill_set, custom.spec), (Some(2), Some(3), Some(3), Some(3)));
        assert!(state.unsaved);
    }

    /// Deleting a loadout while `delete_first` left one set of a kind keeps that set and
    /// leaves the "Default" loadout.
    fn delete_with_the_last_set(delete_first: impl FnOnce(&mut BuildState) -> usize) {
        let mut state = with_loadouts(&["Loadout To Delete"]);
        assert_eq!(delete_first(&mut state), 1);
        assert_eq!(loadout_titles(&state).len(), 2);
        service_delete(&mut state, 2);
        let list = loadouts(&state);
        assert_eq!(list.specs.len(), 1);
        assert_eq!(list.list[1], "Default");
        let doc = &state.doc;
        assert_eq!((doc.items.item_set_order.len(), doc.skills.skill_set_order.len(), doc.config.config_set_order.len()), (1, 1, 1));
    }

    #[test]
    fn deleting_with_the_last_config_set() {
        delete_with_the_last_set(|state| {
            delete_config_set(state, 1);
            state.doc.config.config_set_order.len()
        });
    }

    #[test]
    fn deleting_with_the_last_item_set() {
        delete_with_the_last_set(|state| {
            let id = state.doc.items.item_set_order[0];
            item_sets::delete_set(&mut state.doc.items, id);
            state.doc.items.item_set_order.len()
        });
    }

    #[test]
    fn deleting_with_the_last_skill_set() {
        delete_with_the_last_set(|state| {
            let id = state.doc.skills.skill_set_order[0];
            state.doc.skills.delete_skill_set(id, 0);
            state.doc.skills.skill_set_order.len()
        });
    }
}

/// `BuildSetListControl` "passes the loadout title through the F2 rename shortcut": the
/// list's F2 handler opens Rename for the selected loadout.
#[test]
fn f2_renames_the_selected_loadout() {
    let state = with_loadouts(&["Second"]);
    let list = loadouts(&state);
    let mut popup = ManagePopup::default();
    popup.select(1);
    assert_eq!(popup.renaming(), None);
    popup.rename_selected(&state, &list);
    assert_eq!(popup.renaming(), Some("Second"));
}
