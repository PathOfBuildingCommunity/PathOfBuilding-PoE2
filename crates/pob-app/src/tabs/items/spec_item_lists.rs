//! Busted spec ports: `spec/System/TestItemListControl_spec.lua` (the build item list's
//! loadout filter and bulk deletes) and `spec/System/TestItemDBControl_spec.lua`.

use pob_build::BuildDocument;
use pob_build::loadouts::Loadouts;
use pob_engine::LATEST_TREE_VERSION;
use pob_items::Item;
use pob_tree::NodeId;

use super::actions::{self, Action, Edit};
use super::db::item_context;
use super::db_sort::{SortJob, measured_power, sort_options};
use super::display::{from_raw, show_stored};
use super::env_flags;
use super::list_ui::{ListState, filter_matches, unused_items};
use super::model::{Model, set_set_slot};
use super::sets;
use super::slots::tree_socket_slots;
use super::tooltip::TipContext;
use crate::build::state::BuildState;
use crate::settings::Settings;
use crate::tabs::tree::power::power_stats;

const CURRENT: &str = "Current Loadout";

#[test]
fn only_shows_items_from_the_active_item_set_and_passive_tree() {
    let lists = Lists::new();
    let mut state = ListState::default();
    assert_eq!(lists.choose(&mut state, CURRENT), [1, 3, 5]);
}

#[test]
fn uses_the_selected_item_set_and_passive_tree_for_named_loadouts() {
    let lists = Lists::new();
    let mut state = ListState::default();
    assert_eq!(lists.choose(&mut state, "Mapping"), [2, 4, 6]);
}

#[test]
fn matches_linked_sets_and_old_passive_tree_display_names() {
    let mut lists = Lists::new();
    lists.build.doc.items.item_sets.get_mut(&2).unwrap().title = "Gear {mapping}".into();
    lists.build.doc.tree.specs[1].title = Some("Tree {mapping}".into());
    let mut state = ListState::default();
    assert_eq!(lists.choose(&mut state, "Tree {mapping}"), [2, 4, 6]);
    assert_eq!(lists.named("[0.4] Boss"), [1, 3, 5]);
}

#[test]
fn clears_hidden_selections_and_preserves_visible_selections_by_item_id() {
    let lists = Lists::new();
    let mut state = ListState::default();
    state.selected = Some(2);
    lists.choose(&mut state, CURRENT);
    assert_eq!(state.selected, None);
    state.selected = Some(3);
    lists.update(&mut state);
    assert_eq!(state.selected, Some(3));
}

#[test]
fn only_allows_internal_reordering_in_the_unfiltered_item_list() {
    let lists = Lists::new();
    let mut state = ListState::default();
    lists.update(&mut state);
    assert!(state.is_mutable());
    lists.choose(&mut state, CURRENT);
    assert!(!state.is_mutable());
    lists.choose(&mut state, "Any Loadout");
    assert!(state.is_mutable());
}

#[test]
fn refreshes_filter_options_when_loadouts_are_renamed_without_a_new_output_revision() {
    let mut lists = Lists::new();
    let mut state = ListState::default();
    assert!(lists.update(&mut state).0.contains(&"Mapping".to_string()));
    lists.build.doc.items.item_sets.get_mut(&2).unwrap().title = "Renamed".into();
    lists.build.doc.tree.specs[1].title = Some("Renamed".into());
    let (filters, _) = lists.update(&mut state);
    assert!(!filters.contains(&"Mapping".to_string()));
    assert!(filters.contains(&"Renamed".to_string()));
}

#[test]
fn clears_the_canonical_item_order_when_deleting_all_from_a_filtered_list() {
    let mut lists = Lists::new();
    let mut state = ListState::default();
    assert_eq!(lists.choose(&mut state, "Mapping"), [2, 4, 6]);
    let all = lists.model.order(&lists.build.doc.items);
    lists.apply(Action::DeleteItems(all));
    assert!(lists.model.order(&lists.build.doc.items).is_empty());
    assert!(lists.model.items.is_empty());
}

#[test]
fn deletes_unused_items_across_the_entire_build_while_filtered() {
    let mut lists = Lists::new();
    let mut state = ListState::default();
    assert_eq!(lists.choose(&mut state, "Mapping"), [2, 4, 6]);
    let unused = lists.with_cx(unused_items);
    assert_eq!(unused, [7]);
    lists.apply(Action::DeleteItems(unused));
    assert!(!lists.model.items.contains_key(&7));
    assert!(!lists.model.order(&lists.build.doc.items).contains(&7));
    assert_eq!(lists.update(&mut state).1, [2, 4, 6]);
}

#[test]
fn keeps_bulk_actions_enabled_when_the_filtered_list_is_empty() {
    let mut lists = Lists::new();
    let set = lists.build.doc.items.item_sets.get_mut(&1).unwrap();
    set_set_slot(set, "Body Armour", 0);
    set_set_slot(set, "Body Armour Jewel Socket 1", 0);
    lists.build.spec_mut().jewels.clear();
    let mut state = ListState::default();
    assert!(lists.choose(&mut state, CURRENT).is_empty());
    assert!(!lists.model.order(&lists.build.doc.items).is_empty(), "Del Unused and Del All stay enabled");
}

#[test]
fn item_list_opens_an_item_with_a_double_click() {
    let lists = Lists::new();
    let ctx = item_context(&lists.settings);
    let display = show_stored(&ctx, &lists.model.items, 1).expect("the item opens");
    assert_eq!(display.item.id, Some(1));
}

#[test]
fn sorts_lower_is_better_stats_below_zero() {
    let settings = Settings::default();
    let ctx = item_context(&settings);
    let mut doc = BuildDocument::new();
    doc.build.character_level = 80.0;
    let build = BuildState::from_doc(doc, None, "db".into(), String::new()).unwrap();
    let model = Model::load(&ctx, &build.doc.items);
    let items = [
        Item::new(&ctx, "Rarity: RARE\nInvalid Item\nRuby\n--\n+10 to Strength", None, false),
        Item::new(&ctx, "Rarity: RARE\nBetter Item\nLeather Vest\n--\n+800 to Armour", None, false),
        Item::new(&ctx, "Rarity: RARE\nWorse Item\nLeather Vest\n--\n+5 to Armour", None, false),
    ];
    let stat = power_stats().iter().find(|s| s.stat() == Some("PhysicalTakenHit")).expect("the stat");
    assert!(stat.negate);
    assert!(sort_options().any(|s| std::ptr::eq(s, stat)), "PhysicalTakenHit is a database sort");
    let flags = env_flags(&build);
    let views = model.slot_views(&build.doc.items, &flags, Some(&build.spec()));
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
    let refs: Vec<&Item> = items.iter().collect();
    let mut job = SortJob::new(vec![0, 1, 2], stat);
    let order = std::iter::repeat_with(|| job.step(&cx, &refs)).find_map(|step| step).expect("the sort finishes");
    assert_eq!(order, [1, 2, 0]);
    let powers: Vec<f64> = items.iter().map(|item| measured_power(&cx, item, stat)).collect();
    assert_eq!(powers[0], f64::NEG_INFINITY);
    assert!(powers[1] < 0.0 && powers[2] < powers[1], "{powers:?}");
}

#[test]
fn item_db_opens_an_item_with_a_double_click() {
    let settings = Settings::default();
    let ctx = item_context(&settings);
    let doc = BuildDocument::new();
    let model = Model::load(&ctx, &doc.items);
    let item = from_raw(&ctx, "Rarity: Unique\nTest Item\nPlate Belt", true, &model, &doc.items, settings.migrate_augments).expect("the item opens");
    assert_eq!(item.rarity, "UNIQUE");
    assert_eq!(item.name, "Test Item, Plate Belt");
}

/// The spec's item list: item sets "Boss" (active) and "Mapping" holding body armours 1 and
/// 2 and jewels 5 and 6, trees "Boss" (active) and "Mapping" socketing jewels 3 and 4, and
/// jewel 7 used nowhere.
struct Lists {
    build: BuildState,
    model: Model,
    settings: Settings,
}

impl Lists {
    fn new() -> Self {
        let settings = Settings::default();
        let ctx = item_context(&settings);
        let mut doc = BuildDocument::new();
        doc.items.item_sets.get_mut(&1).expect("the default set").title = "Boss".into();
        sets::new_set(&mut doc.items, "Mapping");
        doc.tree.specs[0].title = Some("Boss".into());
        let mut mapping = doc.tree.specs[0].clone();
        mapping.title = Some("Mapping".into());
        doc.tree.specs.push(mapping);
        let mut build = BuildState::from_doc(doc, None, "lists".into(), String::new()).expect("build loads");
        let sockets: Vec<NodeId> = tree_socket_slots(&build.spec()).iter().filter_map(|d| d.node_id).take(2).collect();
        let mut model = Model::load(&ctx, &build.doc.items);
        let raws = ["Rarity: RARE\nBoss Coat\nLeather Vest", "Rarity: RARE\nMapping Coat\nLeather Vest"].into_iter().map(String::from);
        let jewels = (3..=7).map(|n| format!("Rarity: RARE\nJewel {n}\nRuby\n--\n+10 to Strength"));
        for raw in raws.chain(jewels) {
            model.add_item(&mut build.doc.items, &ctx, Item::new(&ctx, &raw, None, false), None, None);
        }
        for (set, coat, jewel) in [(1, 1, 5), (2, 2, 6)] {
            let set = build.doc.items.item_sets.get_mut(&set).unwrap();
            set_set_slot(set, "Body Armour", coat);
            set_set_slot(set, "Body Armour Jewel Socket 1", jewel);
        }
        {
            let mut spec = build.spec_mut();
            spec.jewels.insert(sockets[0], 3);
            spec.alloc_nodes.insert(sockets[0]);
        }
        let mapping = &mut build.doc.tree.specs[1];
        mapping.nodes = Some(sockets[1].to_string());
        mapping.sockets = vec![(sockets[1].to_string(), "4".into())];
        assert_eq!(model.order(&build.doc.items), [1, 2, 3, 4, 5, 6, 7]);
        Self { build, model, settings }
    }

    fn with_cx<R>(&self, f: impl FnOnce(&TipContext, &Loadouts) -> R) -> R {
        let ctx = item_context(&self.settings);
        let flags = env_flags(&self.build);
        let views = self.model.slot_views(&self.build.doc.items, &flags, Some(&self.build.spec()));
        let cx = TipContext {
            build: &self.build,
            settings: &self.settings,
            item_ctx: &ctx,
            model: &self.model,
            views: &views,
            flags,
            show_stat_differences: true,
            in_items_tab: true,
            shift: false,
        };
        f(&cx, &Loadouts::sync(&self.build.doc, LATEST_TREE_VERSION))
    }

    /// The filters and the listed item ids, as the list's next draw has them.
    fn update(&self, state: &mut ListState) -> (Vec<String>, Vec<i64>) {
        self.with_cx(|cx, loadouts| state.update(cx, loadouts))
    }

    /// Picks the filter in the dropdown; the item ids it lists.
    fn choose(&self, state: &mut ListState, filter: &str) -> Vec<i64> {
        let (filters, _) = self.update(state);
        let index = filters.iter().position(|f| f == filter).unwrap_or_else(|| panic!("{filter} in {filters:?}"));
        state.choose_filter(&filters, index);
        self.update(state).1
    }

    /// The item ids a loadout filter entry of that name lists.
    fn named(&self, filter: &str) -> Vec<i64> {
        let order = self.model.order(&self.build.doc.items);
        self.with_cx(|cx, loadouts| order.into_iter().filter(|id| filter_matches(cx, loadouts, filter, 3, *id)).collect())
    }

    fn apply(&mut self, action: Action) {
        let ctx = item_context(&self.settings);
        let flags = env_flags(&self.build);
        let views = self.model.slot_views(&self.build.doc.items, &flags, Some(&self.build.spec()));
        actions::apply(&mut Edit { build: &mut self.build, model: &mut self.model, ctx: &ctx, flags, views: &views }, action);
    }
}
