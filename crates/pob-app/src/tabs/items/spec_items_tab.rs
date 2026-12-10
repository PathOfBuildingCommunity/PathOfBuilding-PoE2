//! Busted spec ports: `spec/System/TestItemsTab_spec.lua` (rune colours, weapon set
//! comparisons, item set management through the tab's edits).

use std::rc::Rc;

use pob_build::BuildDocument;
use pob_build::sections::ItemsSection;
use pob_items::Item;
use pob_oracle::Oracle;

use super::ItemsTab;
use super::actions::Action;
use super::db::item_context;
use super::env_flags;
use super::model::Model;
use super::runes::rune_lines_supported;
use super::sets;
use super::tooltip::compare::compare_slot_names;
use super::tooltip::{ItemOrigin, TipContext};
use super::tooltip_ui::TooltipCache;
use crate::build::state::BuildState;
use crate::settings::Settings;

#[test]
fn colours_complete_multiline_rune_modifiers_without_joining_normal_and_bonded_lines() {
    let first = ("Increases and Reductions to Spell Damage also", false);
    let continuation = (" apply to Attacks", false);
    let supported = ("+10 to maximum Life", false);
    let bonded = |(line, _): (&'static str, bool)| (line, true);
    let cases: [(Vec<(&str, bool)>, Vec<bool>); 6] = [
        (vec![first, continuation, supported], vec![true, true, true]),
        (vec![first, continuation], vec![true, true]),
        (vec![bonded(first), bonded(continuation), supported], vec![true, true, true]),
        (vec![first, bonded(continuation)], vec![false, false]),
        (vec![bonded(first), continuation], vec![false, false]),
        (vec![first, supported, bonded(supported), continuation], vec![false, true, true, false]),
    ];
    for (lines, want) in cases {
        let mod_lines: Vec<(String, bool)> = lines.iter().map(|(line, bonded)| (line.to_string(), *bonded)).collect();
        assert_eq!(rune_lines_supported(&mod_lines), want, "{lines:?}");
    }
}

/// The two spec items, a Spark group as the main skill on weapon sets `__case[1]` and
/// `__case[2]`, and the Items tab on weapon set II when `__case[3]`.
const LUA_WEAPON_SETS: &str = r#"
newBuild()
local items = build.itemsTab
items:CreateDisplayItemFromRaw("New Item\nElementalist Robe\nEnergy Shield: 116\n+95 to maximum Life")
items:AddDisplayItem(true)
items:CreateDisplayItemFromRaw("New Item\nClasped Sceptre")
items:AddDisplayItem(true)
build.skillsTab:PasteSocketGroup("Spark 20/0  1")
local group = build.skillsTab.displayGroup
build.mainSocketGroup = isValueInArray(build.skillsTab.socketGroupList, group)
group.set1, group.set2 = __case[1], __case[2]
items.activeItemSet.useSecondWeaponSet = __case[3]
build.buildFlag = true
runCallback("OnFrame")
return build:SaveDB("x")
"#;

#[test]
fn compares_weapons_in_the_skills_assigned_set_with_both_following_the_items_tab() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let cases = [(true, true, false, "Weapon 1"), (true, true, true, "Weapon 1 Swap"), (true, false, true, "Weapon 1"), (false, true, false, "Weapon 1 Swap")];
    for (set1, set2, second, want) in cases {
        oracle.lua().globals().set("__case", vec![set1, set2, second]).unwrap();
        let xml = oracle.eval_json(LUA_WEAPON_SETS).expect("Lua build");
        let build = BuildState::from_doc(BuildDocument::load(xml.as_str().unwrap()).unwrap(), None, "weapons".into(), String::new()).unwrap();
        let mut settings = Settings::default();
        let ctx = item_context(&settings);
        let model = Model::load(&ctx, &build.doc.items);
        let flags = env_flags(&build);
        let views = model.slot_views(&build.doc.items, &flags, Some(&build.spec()));
        let staff = Item::new(&ctx, "New Item\nWrapped Quarterstaff", None, false);
        let ruby = Item::new(&ctx, "New Item\nRuby", None, false);
        let shown = if second { "Weapon 1 Swap" } else { "Weapon 1" };
        let view = |name: &str| views.iter().find(|v| v.def.name == name).expect("slot view");
        for slot_only in [false, true] {
            settings.slot_only_tooltips = slot_only;
            let cx = TipContext {
                build: &build,
                settings: &settings,
                item_ctx: &ctx,
                model: &model,
                views: &views,
                flags,
                show_stat_differences: true,
                in_items_tab: true,
                shift: false,
            };
            let case = (set1, set2, second, slot_only);
            let slot = slot_only.then(|| view(shown));
            assert_eq!(compare_slot_names(&cx, &staff, slot), Some(vec![want.to_string()]), "{case:?}");
            if slot_only {
                let socket = view(&format!("{shown} Jewel Socket 1"));
                assert_eq!(compare_slot_names(&cx, &ruby, Some(socket)), Some(vec![format!("{want} Jewel Socket 1")]), "{case:?}");
            }
        }
    }
}

#[test]
fn new_item_set_sets_mod_flag_when_creating_new_item_set() {
    let mut h = Harness::new();
    h.build.unsaved = false;
    h.apply(vec![Action::NewSet("New Item".into())]);
    assert!(h.build.unsaved);
}

#[test]
fn new_item_set_does_not_copy_equipment_notes_into_a_new_item_set() {
    let mut h = Harness::new();
    h.apply(vec![Action::SetSlotNote { slot: "Belt".into(), note: Some("Active set note".into()) }]);
    assert_eq!(h.slot_note(1, "Belt"), Some("Active set note".into()));
    h.apply(vec![Action::NewSet("New Item Set".into())]);
    assert_eq!(h.items().active_item_set_id, 2);
    assert_eq!(h.slot_note(2, "Belt"), None);
}

/// `spec/System/TestTooltip_spec.lua` `BuildPlanner note popup > adds the item-text control
/// only for a selected item`: a slot's note popup offers the equipped item's planner text.
#[test]
fn slot_note_popup_offers_item_text_only_for_a_selected_item() {
    let ctx = item_context(&Settings::default());
    let ring = Item::new(&ctx, "Rarity: RARE\nExport Ring\nGold Ring\nImplicits: 0\n+10 to maximum Life", None, false);
    let with_item = super::slots_ui::slot_note_editor("Ring 1", None, Some(&ring), &ctx);
    assert!(with_item.offers_item_text());
    assert!(!super::slots_ui::slot_note_editor("Ring 1", Some("note"), None, &ctx).offers_item_text());
}

/// The socket dropdown entry's tooltip is built once per build revision and reused while
/// the build is unchanged (`tooltip:CheckForUpdate` without `Clear`), with no note button
/// involved.
#[test]
fn keeps_item_tooltips_for_socket_slots_without_note_buttons() {
    let mut h = Harness::new();
    let ctx = item_context(&h.settings);
    let jewel = Item::new(&ctx, "Rarity: RARE\nTest Jewel\nRuby", None, false);
    h.apply(vec![Action::AddItem { item: Box::new(jewel), index: None, equip: None, auto_equip: false }]);
    let model = h.tab.model.as_ref().expect("synced model");
    let id = model.order(&h.build.doc.items)[0];
    let flags = env_flags(&h.build);
    let spec = h.build.spec();
    let views = model.slot_views(&h.build.doc.items, &flags, Some(&spec));
    let socket = views
        .iter()
        .find(|v| v.def.node_id.is_some() && model.slot_options(&h.build.doc.items, &flags, Some(&spec), &v.def.name).iter().any(|(i, _)| *i == id))
        .expect("a tree socket listing the jewel");
    drop(spec);
    let cx = TipContext {
        build: &h.build,
        settings: &h.settings,
        item_ctx: &ctx,
        model,
        views: &views,
        flags,
        show_stat_differences: true,
        in_items_tab: true,
        shift: false,
    };
    let item = &model.items[&id];
    let mut tips = TooltipCache::default();
    let first = tips.get(&cx, item, ItemOrigin::Stored(id), Some(socket), false);
    assert!(!first.is_empty());
    let again = tips.get(&cx, item, ItemOrigin::Stored(id), Some(socket), false);
    assert!(Rc::ptr_eq(&first, &again), "the tooltip is kept, not cleared");
}

#[test]
fn new_item_set_creates_a_new_item_set_with_specified_id() {
    let mut doc = ItemsSection::default();
    assert_eq!(sets::new_set_with_id(&mut doc, Some(2), "New Item Set"), 2);
    assert_eq!(doc.item_sets[&2].title, "New Item Set");
    assert_eq!(doc.item_sets[&2].id, 2);
}

#[test]
fn delete_item_set_allows_deletion_of_the_last_item_set() {
    let mut doc = ItemsSection::default();
    assert_eq!(doc.item_set_order.len(), 1);
    sets::remove_set(&mut doc, 1, 0);
    assert!(doc.item_set_order.is_empty());
    assert!(!doc.item_sets.contains_key(&1));
}

#[test]
fn copy_item_set_updates_the_mod_flag() {
    let mut h = Harness::new();
    h.build.unsaved = false;
    h.apply(vec![Action::CopySet(1, "Copied Item".into())]);
    assert!(h.build.unsaved);
}

#[test]
fn rename_item_set_updates_the_mod_flag() {
    let mut h = Harness::new();
    h.build.unsaved = false;
    h.apply(vec![Action::RenameSet(1, "Renamed Item".into())]);
    assert!(h.build.unsaved);
    assert_eq!(h.items().item_sets[&1].title, "Renamed Item");
}

#[test]
fn rename_item_set_does_not_error_on_invalid_item_set_id() {
    let mut h = Harness::new();
    h.build.unsaved = false;
    h.apply(vec![Action::RenameSet(999, "Should Not Error".into())]);
    assert!(!h.build.unsaved);
    assert!(!h.items().item_sets.contains_key(&999));
}

#[test]
fn delete_item_set_deletes_an_item_set_and_removes_from_order_list() {
    let mut h = Harness::new();
    h.apply(vec![Action::NewSet("Item Set To Delete".into())]);
    h.apply(vec![Action::DeleteSet(2)]);
    assert!(!h.items().item_sets.contains_key(&2));
    assert_eq!(h.items().item_set_order, [1]);
}

#[test]
fn delete_item_set_updates_the_mod_flag() {
    let mut h = Harness::new();
    h.apply(vec![Action::NewSet("ToDelete".into())]);
    h.build.unsaved = false;
    h.apply(vec![Action::DeleteSet(2)]);
    assert!(h.build.unsaved);
}

#[test]
fn set_active_item_set_defaults_to_first_item_set_if_invalid_id_provided() {
    let mut h = Harness::new();
    h.apply(vec![Action::NewSet("Second".into())]);
    assert_eq!(h.items().active_item_set_id, 2);
    h.apply(vec![Action::SetActiveSet(999)]);
    assert_eq!(h.items().active_item_set_id, 1);
}

#[test]
fn set_active_item_set_sets_build_flag() {
    let mut h = Harness::new();
    h.apply(vec![Action::NewSet("New Item Set".into()), Action::SetActiveSet(1)]);
    let revision = h.build.revision;
    h.apply(vec![Action::SetActiveSet(2)]);
    assert_eq!(h.items().active_item_set_id, 2);
    assert!(h.build.revision > revision, "switching sets recalculates");
}

#[test]
fn item_set_list_control_adds_an_imported_shared_item_set_to_the_build_once() {
    let mut h = Harness::new();
    h.apply(vec![Action::AddSharedSet { title: "Shared Set".into(), slots: Vec::new(), index: 1 }]);
    let order = &h.items().item_set_order;
    assert_eq!(order.len(), 2);
    assert_eq!(h.items().item_sets[&order[1]].title, "Shared Set");
}

#[test]
fn item_set_service_new_item_set_creates_a_set_and_makes_it_active() {
    let mut h = Harness::new();
    h.apply(vec![Action::NewSet("Service New Item".into())]);
    assert_eq!(h.items().item_set_order.len(), 2);
    assert_eq!(h.items().item_sets[&2].title, "Service New Item");
    assert_eq!(h.items().active_item_set_id, 2);
}

#[test]
fn item_set_service_new_item_set_adds_an_undo_state() {
    let mut h = Harness::new();
    let before = h.tab.undo.len();
    h.apply(vec![Action::NewSet("New Item".into())]);
    assert_eq!(h.tab.undo.len(), before + 1);
}

#[test]
fn item_set_service_copy_item_set_copies_a_set_and_makes_it_active() {
    let mut h = Harness::new();
    h.apply(vec![Action::CopySet(1, "Copied via Service".into())]);
    let copied = h.items().item_set_order[1];
    assert_eq!(h.items().item_sets[&copied].title, "Copied via Service");
    h.apply(vec![Action::NewSet("Item".into())]);
    h.apply(vec![Action::CopySet(1, "Service Copy".into())]);
    assert_eq!(h.items().active_item_set_id, h.items().item_set_order[3]);
}

#[test]
fn item_set_service_copy_item_set_adds_an_undo_state_when_copying_a_item_set() {
    let mut h = Harness::new();
    let before = h.tab.undo.len();
    h.apply(vec![Action::CopySet(1, "Copied Item".into())]);
    assert_eq!(h.tab.undo.len(), before + 1);
}

#[test]
fn item_set_service_rename_item_set_renames_a_set_and_ignores_unknown_ids() {
    let mut h = Harness::new();
    h.apply(vec![Action::NewSet("Original Name".into())]);
    let id = h.items().item_set_order[1];
    h.apply(vec![Action::RenameSet(id, "New Name".into())]);
    assert_eq!(h.items().item_sets[&id].title, "New Name");
    h.apply(vec![Action::RenameSet(10, "Non-existent".into())]);
    assert!(!h.items().item_sets.contains_key(&10));
}

#[test]
fn item_set_service_rename_item_set_adds_an_undo_state_when_renaming() {
    let mut h = Harness::new();
    h.apply(vec![Action::NewSet("Item To Rename".into())]);
    let id = h.items().item_set_order[1];
    let before = h.tab.undo.len();
    h.apply(vec![Action::RenameSet(id, "Renamed Item".into())]);
    assert_eq!(h.tab.undo.len(), before + 1);
}

#[test]
fn item_set_service_delete_item_set_deletes_switches_active_and_keeps_the_last_set() {
    let mut h = Harness::new();
    h.apply(vec![Action::NewSet("Service Delete Me".into())]);
    assert_eq!(h.items().active_item_set_id, 2);
    h.apply(vec![Action::DeleteSet(2)]);
    assert!(!h.items().item_sets.contains_key(&2));
    assert_eq!(h.items().item_set_order, [1]);
    assert_eq!(h.items().active_item_set_id, 1);
    h.apply(vec![Action::DeleteSet(1)]);
    assert_eq!(h.items().item_set_order, [1]);
}

#[test]
fn item_set_service_delete_item_set_adds_an_undo_state_when_deleting() {
    let mut h = Harness::new();
    let before = h.tab.undo.len();
    h.apply(vec![Action::NewSet("Undo Delete Test".into())]);
    h.apply(vec![Action::DeleteSet(2)]);
    assert_eq!(h.tab.undo.len(), before + 2);
}

#[test]
fn item_state_management_preserves_active_slot_flags_when_switching_between_item_sets() {
    let mut h = Harness::new();
    h.apply(vec![Action::NewSet("First Set".into()), Action::NewSet("Second Set".into())]);
    h.apply(vec![Action::SetSlotActive { slot: "Weapon 1".into(), active: true }]);
    let active = |h: &Harness| h.items().active_item_set().and_then(|s| s.slot("Weapon 1")).is_some_and(|s| s.active);
    h.apply(vec![Action::SetActiveSet(2)]);
    assert!(!active(&h));
    h.apply(vec![Action::SetActiveSet(3)]);
    assert!(active(&h));
}

/// A new build and an Items tab editing it through the tab's own edit path, which records
/// undo states, marks the build modified and recalculates.
pub(super) struct Harness {
    pub build: BuildState,
    pub tab: ItemsTab,
    pub settings: Settings,
}

impl Harness {
    pub fn new() -> Self {
        Self::from_doc(BuildDocument::new())
    }

    pub fn from_doc(doc: BuildDocument) -> Self {
        let build = BuildState::from_doc(doc, None, "spec".into(), String::new()).expect("build loads");
        Self { build, tab: ItemsTab::new(), settings: Settings::default() }
    }

    /// Applies the actions as one edit, the way the tab does after drawing a frame.
    pub fn apply(&mut self, actions: Vec<Action>) {
        let ctx = item_context(&self.settings);
        self.tab.sync(&self.build, &ctx);
        let flags = env_flags(&self.build);
        let views = self.tab.model.as_ref().expect("synced model").slot_views(&self.build.doc.items, &flags, Some(&self.build.spec()));
        self.tab.apply_actions(&mut self.build, &self.settings, &ctx, flags, &views, actions);
    }

    pub fn items(&self) -> &ItemsSection {
        &self.build.doc.items
    }

    fn slot_note(&self, set: u32, slot: &str) -> Option<String> {
        self.items().item_sets[&set].slot(slot).and_then(|s| s.note.clone())
    }
}
