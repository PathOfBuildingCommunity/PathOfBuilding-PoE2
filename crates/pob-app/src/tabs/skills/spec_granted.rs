//! `spec/System/TestSkills_spec.lua` cases on generated socket groups: default attacks,
//! item- and tree-granted skills, the supports added to them, and their weapon sets.
//!
//! The Lua specs equip items through `itemsTab.slots[...]:SetSelItemId`; here the item
//! goes into the document's active item set and the build is rebuilt, as the Items tab
//! does. A rebuild makes new live groups, so groups are found again by their source.

use std::cell::RefCell;
use std::rc::Rc;

use pob_calc::model::{GemInstance, GroupRef};
use pob_engine::weapon_sets::Validate;
use pob_items::Item;
use pob_tree::NodeId;

use super::SkillsTab;
use super::edit::{self, GroupEdit, is_generated_source_gem};
use super::group_detail::{DetailState, weapon_set_editable, weapon_set_validity};
use crate::build::state::BuildState;
use crate::settings::Settings;
use crate::tabs::items::db::item_context;
use crate::tabs::items::model::{item_entry, set_selection};

/// The Lua `newBuild()`: level 1 in automatic level mode.
fn new_build() -> BuildState {
    BuildState::new_build(None, 0.0).expect("new build")
}

/// `itemsTab:AddItem(new("Item"):Item(raw), true)`: stored, not equipped. Returns its id.
fn add_item(build: &mut BuildState, raw: &str) -> i64 {
    let ctx = item_context(&Settings::default());
    let id = build.doc.items.items.iter().filter_map(|e| e.id).fold(0.0, f64::max) as i64 + 1;
    let mut item = Item::new(&ctx, raw, None, false);
    item.id = Some(id);
    build.doc.items.items.push(item_entry(&ctx, &mut item));
    id
}

/// `itemsTab.slots[slot]:SetSelItemId(id)` and the recalculation it triggers.
fn equip(build: &mut BuildState, slot: &str, id: i64) {
    set_selection(&mut build.doc.items, slot, id);
    build.unsaved = true;
    build.rebuild();
}

fn use_second_weapon_set(build: &mut BuildState, second: bool) {
    let set_id = build.doc.items.active_item_set_id;
    build.doc.items.item_sets.get_mut(&set_id).expect("active item set").use_second_weapon_set = second;
    build.rebuild();
}

/// `findGrantedGroup("slot", slot)`.
fn group_in_slot(build: &BuildState, slot: &str) -> Option<GroupRef> {
    build.calc.socket_groups().into_iter().find(|g| g.borrow().slot.as_deref() == Some(slot))
}

/// `findGrantedGroup("sourceItem", item)`.
fn group_from_item(build: &BuildState, id: i64) -> Option<GroupRef> {
    build.calc.socket_groups().into_iter().find(|g| g.borrow().source_item.as_ref().is_some_and(|item| item.id == id))
}

/// `findGrantedGroup("sourceNode", node)`.
fn group_from_node(build: &BuildState, node: NodeId) -> Option<GroupRef> {
    build.calc.socket_groups().into_iter().find(|g| g.borrow().source_node == Some(node))
}

/// `table.insert(group.gemList, { nameSpec = name, level = 1, quality = 0, enabled = true,
/// enableGlobal1 = true, count = 1 })` and `ProcessSocketGroup(group)`.
fn insert_gem(build: &BuildState, group: &GroupRef, name: &str) {
    let gem = GemInstance { name_spec: name.into(), level: 1.0, quality: 0.0, enabled: true, enable_global1: true, count: 1.0, ..Default::default() };
    group.borrow_mut().gem_list.push(Rc::new(RefCell::new(gem)));
    edit::process(build, group);
}

/// `recalculate()`: `buildFlag` and a frame, after writing the live groups to the document.
fn recalculate(build: &mut BuildState) {
    edit::commit(build);
}

fn gem_names(group: &GroupRef) -> Vec<String> {
    group.borrow().gem_list.iter().map(|g| g.borrow().name_spec.clone()).collect()
}

fn display_level(group: &GroupRef) -> f64 {
    let g = group.borrow();
    let skill = g.display_skill_list.as_ref().and_then(|l| l.first()).and_then(|w| w.upgrade()).expect("display skill");
    skill.active_effect.level()
}

/// `node.alloc = true; spec.allocNodes[node.id] = node`.
fn poke_alloc(build: &BuildState, id: NodeId, alloc: bool) {
    let mut spec = build.spec_mut();
    spec.nodes.get_mut(&id).expect("node").alloc = alloc;
    if alloc {
        spec.alloc_nodes.insert(id);
    } else {
        spec.alloc_nodes.remove(&id);
    }
}

fn sets(group: &GroupRef) -> (bool, bool) {
    let g = group.borrow();
    (g.set1, g.set2)
}

#[test]
fn reconciles_weapon_set_assignments_after_equipment_changes() {
    let mut build = new_build();
    let staff = add_item(&mut build, "New Item\nRazor Quarterstaff");
    let bow = add_item(&mut build, "New Item\nCrude Bow");
    set_selection(&mut build.doc.items, "Weapon 1", staff);
    equip(&mut build, "Weapon 1 Swap", bow);
    let mut tab = SkillsTab::default();
    tab.paste(&mut build, "Falling Thunder 20/0  1");
    let group = group_in_list(&build, "Falling Thunder");
    let index = build.calc.skills_tab.borrow().index_of(&group).expect("index");
    edit::set_main_group(&mut build, index - 1);
    assert_eq!(sets(&group), (true, true));

    let (calc, env, revision) = (build.calc.clone(), build.env.clone().expect("calculated"), build.revision);
    assert!(build.weapon_sets.reconcile(&calc, &env, revision, &Validate::Group(group.clone())));
    assert_eq!(sets(&group), (true, false));
    assert_eq!(env.weapon_set.get(), 1);

    set_selection(&mut build.doc.items, "Weapon 1", bow);
    equip(&mut build, "Weapon 1 Swap", staff);
    let group = group_in_list(&build, "Falling Thunder");
    assert_eq!(sets(&group), (false, true));
    assert_eq!(build.env.as_ref().expect("calculated").weapon_set.get(), 2);

    equip(&mut build, "Weapon 1 Swap", bow);
    assert_eq!(sets(&group_in_list(&build, "Falling Thunder")), (true, true));
}

fn group_in_list(build: &BuildState, label: &str) -> GroupRef {
    build.calc.socket_groups().into_iter().find(|g| g.borrow().display_label.as_deref() == Some(label)).unwrap_or_else(|| panic!("no {label} group"))
}

#[test]
fn keeps_both_sets_default_attacks_and_treats_a_quiver_as_unarmed() {
    let mut build = new_build();
    let bow = add_item(&mut build, "New Item\nCrude Bow");
    let quiver = add_item(&mut build, "New Item\nBroadhead Quiver");
    let staff = add_item(&mut build, "New Item\nRazor Quarterstaff");
    set_selection(&mut build.doc.items, "Weapon 1", bow);
    set_selection(&mut build.doc.items, "Weapon 2", quiver);
    equip(&mut build, "Weapon 1 Swap", staff);

    let attack = group_in_slot(&build, "Weapon 1").expect("bow default attack");
    assert_eq!(gem_names(&attack)[0], "Bow Shot");
    assert_eq!(sets(&attack), (true, false));
    assert!(pob_engine::weapon_sets::is_locked(&build.calc, &attack.borrow()));
    insert_gem(&build, &attack, "Minion Pact I");
    let main_label = build.calc.socket_group(build.main_socket_group()).and_then(|g| g.borrow().display_label.clone());

    use_second_weapon_set(&mut build, true);
    let attack = group_in_slot(&build, "Weapon 1").expect("set 1 default attack is kept");
    assert_eq!(gem_names(&attack), ["Bow Shot", "Minion Pact I"]);
    let main = build.calc.socket_group(build.main_socket_group()).and_then(|g| g.borrow().display_label.clone());
    assert_eq!(main, main_label, "the main group stays selected");
    assert_eq!(gem_names(&group_in_slot(&build, "Weapon 1 Swap").expect("staff default attack"))[0], "Quarterstaff Strike");

    equip(&mut build, "Weapon 1", 0);
    assert!(group_in_slot(&build, "Weapon 1").is_none());

    set_selection(&mut build.doc.items, "Weapon 1", bow);
    use_second_weapon_set(&mut build, false);
    let restored = group_in_slot(&build, "Weapon 1").expect("restored default attack");
    assert_eq!(&gem_names(&restored)[..2], ["Bow Shot", "Minion Pact I"]);
}

#[test]
fn merges_default_attacks_into_the_user_group_without_losing_settings_or_other_active_gems() {
    let mut build = new_build();
    let bow = add_item(&mut build, "New Item\nCrude Bow");
    equip(&mut build, "Weapon 1", bow);
    let generated = build.calc.socket_groups().into_iter().find(|g| g.borrow().source.as_deref() == Some("Default Attack")).expect("default attack");
    insert_gem(&build, &generated, "Spark");
    let mut tab = SkillsTab::default();
    tab.track_calc(&build);
    // `calcsTab.input.skill_number = #socketGroupList`: the pasted group's position before
    // the calculation merges the default attack into it.
    let pasted_position = build.calc.socket_groups().len() as f64 + 1.0;
    build.calc.calcs_input.borrow_mut().set("skill_number", pasted_position);
    tab.paste(&mut build, "Label: My attack\nBow Shot 20/0  1\nMinion Pact I 1/0  1\nFireball 1/0  1");
    let pasted = tab.display.and_then(|i| edit::group_at(&build, i)).expect("pasted group");
    {
        let mut g = pasted.borrow_mut();
        g.enabled = false;
        g.include_in_full_dps = true;
        g.group_count = Some(3.0);
    }
    recalculate(&mut build);
    tab.track_calc(&build);

    let groups = build.calc.socket_groups();
    assert_eq!(groups.len(), 1);
    assert!(Rc::ptr_eq(&groups[0], &pasted));
    assert!(build.calc.socket_group(build.main_socket_group()).is_some_and(|g| Rc::ptr_eq(&g, &pasted)));
    let skill_number = build.calc.calcs_input.borrow().get("skill_number").and_then(pob_core::Value::as_num).expect("skill_number") as usize;
    assert!(build.calc.socket_group(skill_number).is_some_and(|g| Rc::ptr_eq(&g, &pasted)));
    assert!(tab.display.and_then(|i| edit::group_at(&build, i)).is_some_and(|g| Rc::ptr_eq(&g, &pasted)));
    {
        let g = pasted.borrow();
        assert_eq!(g.label.as_deref(), Some("My attack"));
        assert!(!g.enabled);
        assert!(g.include_in_full_dps);
        assert_eq!(g.group_count, Some(3.0));
    }
    assert_eq!(gem_names(&pasted), ["Bow Shot", "Minion Pact I", "Fireball", "Spark"]);
    recalculate(&mut build);
    assert_eq!(pasted.borrow().gem_list.len(), 4);
}

#[test]
fn preserves_supports_on_item_granted_skill_groups_when_the_item_is_re_equipped() {
    let mut build = new_build();
    let item = add_item(&mut build, "New Item\nRazor Quarterstaff\nGrants Skill: Level 1 Fireball\n+2 to Level of all Spell Skills");
    equip(&mut build, "Weapon 1", item);

    let granted = group_from_item(&build, item).expect("granted group");
    assert_eq!(display_level(&granted), 3.0);
    assert_eq!(gem_names(&granted)[0], "Fireball");
    assert!(is_generated_source_gem(&granted.borrow(), 0), "the source gem's name can't be edited");
    let validity = weapon_set_validity(&mut build, &granted);
    for valid in validity {
        assert!(!weapon_set_editable(&build, &granted.borrow(), valid), "a weapon's granted skill keeps its weapon set");
    }
    {
        let g = granted.borrow();
        let mut source = g.gem_list[0].borrow_mut();
        source.quality = 20.0;
        source.enabled = false;
        source.count = 2.0;
        source.corrupted = true;
        source.corrupt_level = 1.0;
        source.enable_global1 = false;
        source.enable_global2 = false;
    }
    insert_gem(&build, &granted, "Arcane Tempo I");
    recalculate(&mut build);
    assert_eq!(granted.borrow().gem_list.len(), 2);

    equip(&mut build, "Weapon 1", 0);
    assert!(group_from_item(&build, item).is_none());
    let cached = build.calc.skills_tab.borrow().removed_socket_group_list.values().next().cloned().expect("cached group");
    {
        let c = cached.borrow();
        assert!(c.source_item.is_none());
        assert!(c.display_skill_list.is_none());
        assert_eq!(c.gem_list[0].borrow().name_spec, "Arcane Tempo I");
        assert!(c.gem_list[0].borrow().display_effect().is_none());
    }

    equip(&mut build, "Weapon 1", item);
    let restored = group_from_item(&build, item).expect("restored group");
    assert!(!Rc::ptr_eq(&restored, &granted));
    assert_eq!(gem_names(&restored), ["Fireball", "Arcane Tempo I"]);
    let source = restored.borrow().gem_list[0].clone();
    let s = source.borrow();
    assert_eq!(
        (s.quality, s.enabled, s.count, s.corrupted, s.corrupt_level, s.enable_global1, s.enable_global2),
        (0.0, true, 1.0, false, 0.0, true, true)
    );
}

#[test]
fn does_not_cache_untouched_generated_skill_groups() {
    let mut build = new_build();
    let item = add_item(&mut build, "New Item\nRazor Quarterstaff\nGrants Skill: Level 1 Fireball");
    equip(&mut build, "Weapon 1", item);
    equip(&mut build, "Weapon 1", 0);
    assert!(build.calc.skills_tab.borrow().removed_socket_group_list.is_empty());
    assert!(build.doc.skills.active().removed_socket_groups.is_empty());
}

#[test]
fn preserves_generated_supports_when_the_granted_skill_level_changes() {
    let mut build = new_build();
    build.doc.build.character_level = 90.0;
    build.doc.build.character_level_auto_mode = false;
    let raw = "New Item\nRazor Quarterstaff\nGrants Skill: Level 1 Fireball\n+100 to Intelligence";
    let item = add_item(&mut build, raw);
    equip(&mut build, "Weapon 1", item);

    let granted = group_from_item(&build, item).expect("granted group");
    {
        let g = granted.borrow();
        let source = g.gem_list[0].borrow();
        assert_eq!((source.source_level, source.level), (Some(1.0), 1.0));
    }
    insert_gem(&build, &granted, "Arcane Tempo I");
    // `item.grantedSkills[1].level = 2` on the stored item.
    build.sync_spec_to_doc();
    let entry = build.doc.items.items.iter_mut().find(|e| e.id == Some(item as f64)).expect("stored item");
    entry.raw = entry.raw.replace("Grants Skill: Level 1 Fireball", "Grants Skill: Level 2 Fireball");
    build.rebuild();

    let granted = group_from_item(&build, item).expect("the same granted group");
    assert_eq!(granted.borrow().gem_list[0].borrow().level, 2.0);
    assert_eq!(gem_names(&granted)[1], "Arcane Tempo I");
}

/// `node 11641` grants a skill; the spec allocates it by setting `node.alloc` directly.
const GRANTING_NODE: NodeId = 11641;

#[test]
fn updates_the_displayed_level_of_a_tree_granted_skill_when_the_character_levels_up() {
    let mut build = new_build();
    build.doc.build.character_level = 1.0;
    build.doc.build.character_level_auto_mode = false;
    build.rebuild();
    poke_alloc(&build, GRANTING_NODE, true);
    recalculate(&mut build);

    let granted = group_from_node(&build, GRANTING_NODE).expect("tree-granted group");
    let mut detail = DetailState::default();
    detail.load(Some(&granted));
    assert_eq!(detail.level_text(0), Some("1"));

    build.doc.build.character_level = 3.0;
    build.sync_spec_to_doc();
    build.rebuild();
    poke_alloc(&build, GRANTING_NODE, true);
    recalculate(&mut build);
    let granted = group_from_node(&build, GRANTING_NODE).expect("tree-granted group");
    assert_eq!(granted.borrow().gem_list[0].borrow().level, 2.0);
    detail.load(Some(&granted));
    assert_eq!(detail.level_text(0), Some("2"));
}

#[test]
fn allows_weapon_set_selection_for_skills_granted_by_non_weapon_items() {
    let mut build = new_build();
    let item = add_item(&mut build, "New Item\nChain Mail\nGrants Skill: Level 1 Fireball");
    equip(&mut build, "Body Armour", item);

    let granted = group_from_item(&build, item).expect("granted group");
    let validity = weapon_set_validity(&mut build, &granted);
    for valid in validity {
        assert!(weapon_set_editable(&build, &granted.borrow(), valid));
    }
    edit::edit_group(&mut build, &granted, GroupEdit::Set(2, false));
    recalculate(&mut build);
    assert_eq!(sets(&granted), (true, false));
}

#[test]
fn preserves_supports_on_tree_granted_skill_groups_when_the_node_is_reallocated() {
    let mut build = new_build();
    poke_alloc(&build, GRANTING_NODE, true);
    recalculate(&mut build);
    let granted = group_from_node(&build, GRANTING_NODE).expect("tree-granted group");
    insert_gem(&build, &granted, "Arcane Tempo I");
    recalculate(&mut build);
    assert_eq!(granted.borrow().gem_list.len(), 2);

    poke_alloc(&build, GRANTING_NODE, false);
    recalculate(&mut build);
    poke_alloc(&build, GRANTING_NODE, true);
    recalculate(&mut build);

    let restored = group_from_node(&build, GRANTING_NODE).expect("restored group");
    assert!(!Rc::ptr_eq(&restored, &granted));
    assert_eq!(restored.borrow().gem_list.len(), 2);
}

#[test]
fn test_pinnacle_of_power_granted_by_adonia_s_ego() {
    let mut build = new_build();
    let item = add_item(&mut build, "Rarity: Unique\nAdonia's Ego\nSiphoning Wand\nImplicits: 0\nGrants Skill: Pinnacle of Power\n");
    equip(&mut build, "Weapon 1", item);
    let pinnacle = build
        .calc
        .socket_groups()
        .iter()
        .flat_map(|g| g.borrow().gem_list.clone())
        .rfind(|gem| gem.borrow().name_spec == "Pinnacle of Power")
        .expect("Pinnacle of Power gem");
    assert_eq!(pinnacle.borrow().level, 20.0);
    assert!(build.env.is_some(), "{:?}", build.calc_error);
}

/// The UI half of "uses the main skill's weapon set for non-skill sidebar values": the side
/// bar heading, the Calcs tab's socket group row and a comparison of the saved build.
#[test]
fn labels_the_main_skill_s_weapon_set_in_the_side_bar_calcs_tab_and_comparison() {
    let mut build = new_build();
    let mut tab = SkillsTab::default();
    tab.paste(&mut build, "Spark 20/0  1");
    let group = edit::group_at(&build, 0).expect("Spark group");
    edit::edit_group(&mut build, &group, GroupEdit::Set(2, false));
    assert_eq!(super::main_skill_heading(&build), "Main Skill: Set 1");

    let strength = 61472;
    poke_alloc(&build, strength, true);
    build.spec_mut().nodes.get_mut(&strength).expect("Strength node").alloc_mode = 2;
    edit::edit_group(&mut build, &group, GroupEdit::Set(2, true));
    edit::edit_group(&mut build, &group, GroupEdit::Set(1, false));

    assert_eq!(build.env.as_ref().expect("calculated").weapon_set.get(), 2);
    assert!(!build.doc.items.active_item_set().expect("item set").use_second_weapon_set);
    assert_eq!(super::main_skill_heading(&build), "Main Skill: Set 2");
    assert_eq!(crate::tabs::calcs::socket_group_label(&build), "Socket Group: Set 2");

    build.sync_spec_to_doc();
    let comparison = crate::tabs::compare::entry::CompareEntry::from_xml(&build.doc.save(), "Set 2 comparison").expect("comparison imports");
    assert_eq!(comparison.state.env.as_ref().expect("comparison calculated").weapon_set.get(), 2);
    assert_eq!(crate::tabs::calcs::socket_group_label(&comparison.state), "Socket Group: Set 2");
}
