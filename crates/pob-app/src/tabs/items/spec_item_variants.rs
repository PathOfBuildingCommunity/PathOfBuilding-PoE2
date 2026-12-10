//! Busted spec ports: `spec/System/TestItemVariants_spec.lua` "item editor": the display
//! item's version and variant dropdowns, their selection, and saving the selections.

use std::collections::BTreeMap;

use pob_build::BuildDocument;
use pob_items::{Item, ItemContext};

use super::actions::Action;
use super::db::item_context;
use super::display_variants::{VariantKind, VariantSelector, select_variant, variant_selectors};
use super::model::Model;
use super::spec_item_mods::{Fixture, base_sum, display_item, texts};
use super::spec_items_tab::Harness;
use super::tooltip::{ItemOrigin, item_tooltip};

const GROUPED_RAW: &str = "Rarity: Unique\nGrouped Test Item\nGold Ring\nVersion: Pre 0.4.0\nVersion: Current\nVariant: Life\nVariant: Energy Shield\nVariant: Mana\nVariant: Armour\nImplicits: 0\n{version:1}{variant:1}{group:1,2}{tags:life}+10 to maximum Life\n{version:2}{variant:2}{group:1,2}{tags:defences}+20 to maximum Energy Shield\n{variant:3}{group:1,2}{tags:mana}+30 to maximum Mana\n{variant:4}{group:1,2}{tags:defences}+40 to Armour";
const UNGROUPED_RAW: &str = "Rarity: Unique\nUngrouped Variant Test Item\nGold Ring\nVersion: Legacy\nVersion: Current\nSelected Variant: 2\nVariant: Life\nVariant: Mana\nVariant: Unreferenced\nImplicits: 0\n{variant:1}{tags:life}+10 to maximum Life\n{variant:2}{tags:mana}+20 to maximum Mana";

#[test]
fn item_editor_shows_independent_version_and_variant_dropdowns() {
    let fixture = Fixture::new(BuildDocument::new());
    let ctx = item_context(&fixture.settings);
    let mut item = display_item(&ctx, &fixture, UNGROUPED_RAW);
    let variant = selector(&item, VariantKind::Variant).expect("the variant dropdown");
    assert!(selector(&item, VariantKind::Version).is_some());
    assert_eq!(variant.entries.len(), 3);
    assert_eq!(variant.entries[1].1, "Mana");
    pick(&ctx, &mut item, VariantKind::Variant, 0);
    assert_eq!(item.variant, Some(1));
    assert_eq!(base_sum(&item, "Life"), 10.0);
    pick(&ctx, &mut item, VariantKind::Version, 0);
    assert_eq!(item.variant, Some(1));
    assert_eq!(base_sum(&item, "Life"), 10.0);
    assert!(!item.raw.contains("{group:"));
    let text = db_tooltip(&fixture, &item);
    assert!(text.contains("Version: Legacy"), "{text}");
    assert!(text.contains("Variant: Life"), "{text}");
}

#[test]
fn item_editor_updates_reusable_pools_when_changing_version_or_selection() {
    let fixture = Fixture::new(BuildDocument::new());
    let ctx = item_context(&fixture.settings);
    let mut item = display_item(&ctx, &fixture, GROUPED_RAW);
    let version = selector(&item, VariantKind::Version).expect("the version dropdown");
    assert_eq!(version.sel_index, 1);
    assert_eq!(first_label(&item, 1), "Energy Shield");
    assert_eq!(first_label(&item, 2), "Mana");
    pick(&ctx, &mut item, VariantKind::Group(2), 1);
    pick(&ctx, &mut item, VariantKind::Group(1), 1);
    assert_eq!(item.variant_group_selections, BTreeMap::from([(1, 3), (2, 4)]));
    pick(&ctx, &mut item, VariantKind::Version, 0);
    assert_eq!(item.variant_group_selections, BTreeMap::from([(1, 3), (2, 4)]));
    assert_eq!(first_label(&item, 1), "Life");
    assert_eq!(first_label(&item, 2), "Life");
    let text = db_tooltip(&fixture, &item);
    assert!(text.contains("Version: Pre 0.4.0"), "{text}");
    assert!(text.contains("Variants: Mana, Armour"), "{text}");
}

#[test]
fn item_editor_disables_exhausted_pools_and_restores_legacy_controls() {
    let fixture = Fixture::new(BuildDocument::new());
    let ctx = item_context(&fixture.settings);
    let exhausted = display_item(&ctx, &fixture, "Rarity: Unique\nExhausted Pool\nGold Ring\nVariant: Life\nImplicits: 0\n{variant:1}{group:1,2}+10 to maximum Life");
    let second = selector(&exhausted, VariantKind::Group(2)).expect("the second group's dropdown");
    assert!(!second.enabled);
    assert_eq!(second.entries[0].1, "No available variants");
    assert_eq!(base_sum(&exhausted, "Life"), 10.0);

    let mut legacy = display_item(&ctx, &fixture, "Rarity: Unique\nLegacy Test\nGold Ring\nVariant: Life\nVariant: Mana\nImplicits: 0\n{variant:1}+10 to maximum Life\n{variant:2}+20 to maximum Mana");
    assert!(selector(&legacy, VariantKind::Version).is_none());
    assert!(selector(&legacy, VariantKind::Variant).expect("the variant dropdown").enabled);
    assert!(variant_selectors(&legacy).iter().all(|s| !matches!(s.kind, VariantKind::Alt(_) | VariantKind::Group(_))));
    pick(&ctx, &mut legacy, VariantKind::Variant, 0);
    assert_eq!(base_sum(&legacy, "Life"), 10.0);
}

#[test]
fn item_editor_hides_inactive_groups_and_restores_their_selections_when_changing_version() {
    let fixture = Fixture::new(BuildDocument::new());
    let ctx = item_context(&fixture.settings);
    let raw = "Rarity: Unique\nChanging Pools\nGold Ring\nVersion: Legacy\nVersion: Current\nVariant: Life\nVariant: Mana\nVariant: Armour\nImplicits: 0\n{version:1}{variant:1}{group:2}+10 to maximum Life\n{version:2}{variant:2}{group:4}+20 to maximum Mana\n{variant:3}{group:7}+30 to Armour";
    let mut item = display_item(&ctx, &fixture, raw);
    assert_eq!(group_kinds(&item), [VariantKind::Group(4), VariantKind::Group(7)]);
    pick(&ctx, &mut item, VariantKind::Version, 0);
    assert_eq!(group_kinds(&item), [VariantKind::Group(2), VariantKind::Group(7)]);
    assert_eq!(first_label(&item, 2), "Life");
    pick(&ctx, &mut item, VariantKind::Version, 1);
    assert_eq!(group_kinds(&item), [VariantKind::Group(4), VariantKind::Group(7)]);
    assert_eq!(first_label(&item, 4), "Mana");
    assert_eq!(item.variant_group_selections.get(&4), Some(&2));
}

#[test]
fn item_editor_saves_and_loads_group_selections_in_build_xml() {
    let mut h = Harness::new();
    let ctx = item_context(&h.settings);
    let model = Model::load(&ctx, &h.build.doc.items);
    let mut item = super::display::from_raw(&ctx, GROUPED_RAW, false, &model, &h.build.doc.items, h.settings.migrate_augments).expect("the item");
    item.selected_version = Some(1);
    item.variant_group_selections = BTreeMap::from([(1, 4), (2, 1)]);
    item.build_and_parse_raw(&ctx);
    h.apply(vec![Action::SaveDisplayItem(Box::new(item))]);
    let doc = BuildDocument::load(&h.build.doc.save()).expect("the saved build loads");
    let restored = Model::load(&ctx, &doc.items);
    let first = doc.items.items.first().and_then(|entry| entry.id).expect("the saved item") as i64;
    let restored = &restored.items[&first];
    assert_eq!(restored.selected_version, Some(1));
    assert_eq!(restored.variant_group_selections, BTreeMap::from([(1, 4), (2, 1)]));
    assert_eq!(base_sum(restored, "Life"), 10.0);
}

fn selector(item: &Item, kind: VariantKind) -> Option<VariantSelector> {
    variant_selectors(item).into_iter().find(|s| s.kind == kind)
}

fn first_label(item: &Item, group: i64) -> String {
    selector(item, VariantKind::Group(group)).map(|s| s.entries[0].1.clone()).unwrap_or_default()
}

fn group_kinds(item: &Item) -> Vec<VariantKind> {
    variant_selectors(item).into_iter().map(|s| s.kind).filter(|k| matches!(k, VariantKind::Group(_))).collect()
}

/// `control:SetSel(entry + 1)` on the shown dropdown, then the item rebuilt as the display
/// editor does after a change.
fn pick(ctx: &ItemContext, item: &mut Item, kind: VariantKind, entry: usize) {
    let shown = selector(item, kind).unwrap_or_else(|| panic!("no {kind:?} dropdown"));
    let value = shown.entries[entry].0.expect("a selectable entry");
    select_variant(item, kind, value);
    item.build_and_parse_raw(ctx);
    item.build_mod_list(ctx);
}

fn db_tooltip(fixture: &Fixture, item: &Item) -> String {
    texts(&fixture.with(|cx| item_tooltip(cx, item, ItemOrigin::Other, None, true))).join("\n")
}
