//! The sort of the item databases (`ItemDBControl:BuildSortOrder` and `ListBuilder`): by
//! name, or by the most a stat gains from the item in any slot it fits, measured a slice
//! per frame.

use std::cmp::Ordering;
use std::time::{Duration, Instant};

use pob_calc::model::Override;
use pob_items::Item;

use super::stat_sort::calc_item;
use super::slots::is_item_valid_for_slot;
use super::tooltip::TipContext;
use crate::tabs::tree::power::{PowerStat, get_from_output, power_stats};

/// The Lua list builder yields every 50 ms.
const FRAME_BUDGET: Duration = Duration::from_millis(50);

/// The "Sort by ..." entries: `powerStatList` without `ignoreForItems` ("Name" first).
pub fn sort_options() -> impl Iterator<Item = &'static PowerStat> {
    power_stats().iter().filter(|s| !s.ignore_for_items)
}

/// A list being measured for a stat sort.
pub struct SortJob {
    list: Vec<usize>,
    powers: Vec<f64>,
    stat: &'static PowerStat,
}

impl SortJob {
    pub fn new(list: Vec<usize>, stat: &'static PowerStat) -> Self {
        Self { powers: Vec::with_capacity(list.len()), list, stat }
    }

    pub fn percent(&self) -> usize {
        self.powers.len() * 100 / self.list.len().max(1)
    }

    /// Measures items until the frame budget runs out; the sorted list once done.
    pub fn step(&mut self, cx: &TipContext, items: &[&Item]) -> Option<Vec<usize>> {
        let start = Instant::now();
        while self.powers.len() < self.list.len() {
            let item = items[self.list[self.powers.len()]];
            self.powers.push(measured_power(cx, item, self.stat));
            if start.elapsed() > FRAME_BUDGET {
                return None;
            }
        }
        let mut order: Vec<(usize, f64)> = self.list.iter().copied().zip(self.powers.iter().copied()).collect();
        order.sort_by(|(a, pa), (b, pb)| pb.partial_cmp(pa).unwrap_or(Ordering::Equal).then_with(|| name_cmp(items[*a], items[*b])));
        Some(order.into_iter().map(|(i, _)| i).collect())
    }
}

/// `item.measuredPower`: the highest value of the stat over the slots the item fits in the
/// active weapon set (toggled for flasks and charms); `-inf` when it fits none.
pub fn measured_power(cx: &TipContext, item: &Item, stat: &PowerStat) -> f64 {
    let doc = &cx.build.doc.items;
    let Some(set) = doc.active_item_set() else { return f64::NEG_INFINITY };
    let Some(base) = item.base else { return f64::NEG_INFINITY };
    let weapon_set = cx.build.env.as_ref().map_or(if set.use_second_weapon_set { 2 } else { 1 }, |e| e.weapon_set.get());
    let use_full_dps = Some(stat.stat() == Some("FullDPS"));
    let item_ref = calc_item(cx.item_ctx, item);
    let spec = cx.build.spec();
    let check = cx.model.check(set, &cx.flags, Some(&spec));
    let slots: Vec<String> = cx
        .views
        .iter()
        .filter(|v| !v.inactive && v.def.weapon_set.is_none_or(|w| w == weapon_set) && is_item_valid_for_slot(item, &v.def.name, &check))
        .map(|v| v.def.name.clone())
        .collect();
    drop(spec);
    let mut best: Option<f64> = None;
    for slot in slots {
        let over = if base.flask.is_some() {
            Override { toggle_flask: Some(item_ref.clone()), ..Default::default() }
        } else if base.charm.is_some() {
            Override { toggle_charm: Some(item_ref.clone()), ..Default::default() }
        } else {
            Override { rep_slot_name: Some(slot), rep_item: Some(item_ref.clone()), ..Default::default() }
        };
        let Some(output) = cx.build.compare_with(&over, use_full_dps) else { continue };
        let power = get_from_output(&output, stat, false);
        best = Some(best.map_or(power, |b| if power > b { power } else { b }));
    }
    best.unwrap_or(f64::NEG_INFINITY)
}

/// The NAME sort: by name ignoring a leading "The ".
pub fn name_cmp(a: &Item, b: &Item) -> Ordering {
    let key = |i: &Item| i.name.strip_prefix("The ").unwrap_or(&i.name).as_bytes().to_vec();
    key(a).cmp(&key(b))
}
