//! Sorting choices by what they do to the build (`buildModSortList`, `getSortedModValue`,
//! `sortModList`, `GetComparisonSlotNameForItem`), shared by the modifier, corrupt and
//! anoint popups and the item databases.

use std::rc::Rc;

use pob_calc::model::{ItemRef, Override};
use pob_core::Table;
use pob_items::{Item, ItemContext};

use super::model::{Model, SlotView};
use super::slots::is_item_valid_for_slot;
use crate::build::state::BuildState;
use crate::tabs::tree::power::{PowerStat, get_from_output, power_stats};

/// `buildModSortList`: "Default", then every power stat items can be sorted by.
pub fn mod_sort_options() -> Vec<Option<&'static PowerStat>> {
    std::iter::once(None).chain(power_stats().iter().filter(|s| s.stat.is_some() && !s.ignore_for_items).map(Some)).collect()
}

pub fn mod_sort_label(option: Option<&PowerStat>) -> String {
    option.map_or_else(|| "Default".into(), |s| s.label.clone())
}

/// The calculation view of an item that is not one of the build's stored items.
pub fn calc_item(ctx: &ItemContext, item: &Item) -> ItemRef {
    let mut item = item.clone();
    item.build_mod_list(ctx);
    Rc::new(pob_engine::items::calc_item(ctx, &item))
}

/// `calcFunc({ repSlotName = slot, repItem = item }, useFullDPS)`.
pub fn output_with_item(build: &BuildState, ctx: &ItemContext, slot: &str, item: &Item, use_full_dps: bool) -> Option<Table> {
    let over = Override { rep_slot_name: Some(slot.to_string()), rep_item: Some(calc_item(ctx, item)), ..Default::default() };
    build.compare_with(&over, Some(use_full_dps))
}

/// `getSortedModValue`: the stat with a copy of `item` changed by `apply`.
pub fn sorted_mod_value(build: &BuildState, ctx: &ItemContext, item: &Item, slot: &str, stat: &PowerStat, apply: impl FnOnce(&mut Item)) -> f64 {
    measured_value(build, ctx, slot, stat, &sort_test_item(ctx, item, apply))
}

/// `getSortedModValue`'s `testItem`: a copy of `item` made from its text, changed by
/// `apply`, then rebuilt.
pub fn sort_test_item(ctx: &ItemContext, item: &Item, apply: impl FnOnce(&mut Item)) -> Item {
    let mut source = item.clone();
    let mut test = Item::new(ctx, &source.build_raw(ctx), None, false);
    test.id = item.id;
    apply(&mut test);
    test.build_and_parse_raw(ctx);
    test
}

/// The stat with `test` in `slot`.
pub fn measured_value(build: &BuildState, ctx: &ItemContext, slot: &str, stat: &PowerStat, test: &Item) -> f64 {
    let full_dps = stat.stat() == Some("FullDPS");
    output_with_item(build, ctx, slot, test, full_dps).map_or(0.0, |o| get_from_output(&o, stat, false))
}

/// `sortModList`: by value, highest first, ties in default order; without values, the
/// default order. Returns indices into the default-ordered list.
pub fn sort_order(values: Option<&[f64]>, len: usize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..len).collect();
    if let Some(values) = values {
        order.sort_by(|a, b| values[*b].partial_cmp(&values[*a]).unwrap_or(std::cmp::Ordering::Equal).then(a.cmp(b)));
    }
    order
}

/// `GetComparisonSlotNameForItem`: where the item is equipped, an empty jewel socket that
/// takes it, or its primary slot.
pub fn comparison_slot(build: &BuildState, model: &Model, views: &[SlotView], flags: &super::model::EnvFlags, item: &Item) -> String {
    let doc = &build.doc.items;
    if let Some(id) = item.id
        && let Some((view, _)) = model.equipped_slot(doc, views, id)
    {
        return view.def.name;
    }
    if item.item_type.as_deref() == Some("Jewel")
        && let Some(set) = doc.active_item_set()
    {
        let spec = build.spec();
        let check = model.check(set, flags, Some(&spec));
        if let Some(view) = views.iter().find(|v| !v.inactive && v.sel_item_id == 0 && v.shown && is_item_valid_for_slot(item, &v.def.name, &check)) {
            return view.def.name.clone();
        }
    }
    item.get_primary_slot()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_by_value_then_default_order() {
        assert_eq!(sort_order(None, 3), [0, 1, 2]);
        assert_eq!(sort_order(Some(&[1.0, 5.0, 1.0, 7.0]), 4), [3, 1, 0, 2]);
    }

    #[test]
    fn sort_options_start_with_default() {
        let options = mod_sort_options();
        assert_eq!(mod_sort_label(options[0]), "Default");
        assert_eq!(options[1].and_then(PowerStat::stat), Some("FullDPS"));
        assert!(options.iter().skip(1).all(|o| o.is_some_and(|s| !s.ignore_for_items)));
    }
}
