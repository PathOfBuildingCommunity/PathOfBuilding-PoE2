//! The stat difference part of the item tooltip: effective flask and charm stats, and the
//! changes from equipping the item in each slot it fits.

use std::rc::Rc;

use pob_build::config::ConfigValue;
use pob_calc::mod_store::ModCfg;
use pob_calc::model::{ItemRef, Override};
use pob_core::{ModType, Table, Value};
use pob_items::Item;

use super::{ItemOrigin, TipContext, Tooltip, fmt};
use crate::format::ColorCode;
use crate::stats::{CompareContext, compare_lines};
use crate::tabs::items::model::SlotView;
use crate::tabs::items::slots::is_item_valid_for_slot;

pub fn add(tt: &mut Tooltip, cx: &TipContext, item: &Item, origin: ItemOrigin, slot: Option<&SlotView>) {
    let hint = if cx.in_items_tab { "" } else { " in the Items tab" };
    if !cx.show_stat_differences {
        tt.add_separator(14.0);
        tt.add_line(14.0, format!("{}Tip: Press Ctrl+D{hint} to enable the display of stat differences.", ColorCode::Tip.escape()));
        return;
    }
    let Some(base_output) = cx.build.compare_base() else { return };
    let base = item.base.expect("checked by the caller");
    let item_ref = calc_item(cx, item, origin);
    if base.flask.is_some() {
        flask_stats(tt, cx, item);
        let active = cx.build.env.as_ref().is_some_and(|e| e.flasks.borrow().iter().any(|f| Rc::ptr_eq(f, &item_ref)));
        let header = if active { "^7Deactivating this flask will give you:" } else { "^7Activating this flask will give you:" };
        let output = cx.build.compare(&Override { toggle_flask: Some(item_ref), ..Default::default() });
        add_compare(tt, cx, &base_output, output.as_ref(), header);
        return;
    }
    if base.charm.is_some() {
        charm_stats(tt, cx, item);
        let active = cx.build.env.as_ref().is_some_and(|e| e.charms.borrow().iter().any(|f| Rc::ptr_eq(f, &item_ref)));
        let header = if active { "^7Deactivating this charm will give you:" } else { "^7Activating this charm will give you:" };
        let output = cx.build.compare(&Override { toggle_charm: Some(item_ref), ..Default::default() });
        add_compare(tt, cx, &base_output, output.as_ref(), header);
        return;
    }
    slot_compares(tt, cx, item, origin, item_ref, slot, &base_output, hint);
}

/// The calculation view of the item: the build's own object for stored items, so
/// identity checks (active flasks) work, a fresh one otherwise.
fn calc_item(cx: &TipContext, item: &Item, origin: ItemOrigin) -> ItemRef {
    if let ItemOrigin::Stored(id) = origin
        && let Some(stored) = cx.build.calc.items_tab.item(id)
    {
        return stored;
    }
    let mut item = item.clone();
    item.build_mod_list(cx.item_ctx);
    Rc::new(pob_engine::items::calc_item(cx.item_ctx, &item))
}

fn add_compare(tt: &mut Tooltip, cx: &TipContext, base: &Table, output: Option<&Table>, header: &str) {
    let Some(output) = output else { return };
    for line in stat_compare_lines(cx, base, output, header) {
        tt.add_line(14.0, line);
    }
}

/// `build:AddStatComparesToTooltip`: the header and the changed stats, or nothing.
pub fn stat_compare_lines(cx: &TipContext, base: &Table, output: &Table, header: &str) -> Vec<String> {
    let ctx = CompareContext {
        player_flags: &cx.build.stats.player.skill_flags,
        minion_flags: cx.build.stats.minion.as_ref().map(|m| &m.skill_flags),
        fmt: &cx.settings.number_format,
    };
    compare_lines(&ctx, base, output, header, None)
}

struct SlotCompare<'a> {
    view: &'a SlotView,
    sel_id: i64,
    output: Option<Table>,
    same_unique: bool,
}

#[allow(clippy::too_many_arguments)]
fn slot_compares(tt: &mut Tooltip, cx: &TipContext, item: &Item, origin: ItemOrigin, item_ref: ItemRef, slot: Option<&SlotView>, base: &Table, hint: &str) {
    let Some(names) = compare_slot_names(cx, item, slot) else { return };
    let compare_slots: Vec<&SlotView> = names.iter().filter_map(|name| cx.views.iter().find(|v| v.def.name == *name).or(slot.filter(|s| s.def.name == *name))).collect();
    tt.add_line(14.0, format!("{}Tip: Press Ctrl+D{hint} to disable the display of stat differences.", ColorCode::Tip.escape()));
    let is_self = |sel: i64| origin == ItemOrigin::Stored(sel);
    let output_for = |view: &SlotView| -> Option<Table> {
        let over = Override { rep_slot_name: Some(view.def.name.clone()), rep_item: (!is_self(view.sel_item_id)).then(|| item_ref.clone()), ..Default::default() };
        cx.build.compare(&over)
    };
    let add_for = |tt: &mut Tooltip, view: &SlotView, sel: i64, output: Option<&Table>| {
        let header = if is_self(sel) {
            format!("^7Removing this item from {} will give you:", view.def.label)
        } else {
            let replacing = cx
                .model
                .items
                .get(&sel)
                .map(|s| format!("\n(replacing {}{}^7)", crate::tabs::items::rarity_code(&s.rarity), s.name))
                .unwrap_or_default();
            format!("^7Equipping this item in {} will give you:{replacing}", view.def.label)
        };
        add_compare(tt, cx, base, output, &header);
    };
    if cx.settings.slot_only_tooltips && slot.is_some() {
        if let Some(view) = compare_slots.first() {
            add_for(tt, view, view.sel_item_id, output_for(view).as_ref());
        }
        return;
    }
    let unique = item.is_unique_or_relic();
    let mut entries: Vec<SlotCompare> = compare_slots
        .into_iter()
        .map(|view| {
            let same_unique = unique && cx.model.items.get(&view.sel_item_id).is_some_and(|s| s.name == item.name);
            SlotCompare { view, sel_id: view.sel_item_id, output: output_for(view), same_unique }
        })
        .collect();
    let same_count = entries.iter().filter(|e| e.same_unique && item.limit.is_some()).count();
    if item.limit.is_some_and(|l| same_count as f64 == l) {
        for e in entries.iter().filter(|e| e.same_unique) {
            add_for(tt, e.view, e.sel_id, e.output.as_ref());
        }
        return;
    }
    let similar = |e: &SlotCompare| -> f64 {
        let Some(other) = cx.model.items.get(&e.sel_id) else { return 0.0 };
        let (Some(a), Some(b)) = (item.base, other.base) else { return 0.0 };
        let same_base = !unique && !other.is_unique_or_relic() && a.item_type == b.item_type && a.sub_type == b.sub_type;
        if same_base || e.same_unique { 1.0 } else { 0.0 }
    };
    let out = |e: &SlotCompare, key: &str| e.output.as_ref().and_then(|o| o.get(key)).and_then(Value::as_num);
    entries.sort_by(|a, b| {
        use std::cmp::Ordering;
        let nums = |e: &SlotCompare| [Some(if e.sel_id == 0 { 1.0 } else { 0.0 }), Some(similar(e)), out(e, "FullDPS"), out(e, "CombinedDPS"), out(e, "TotalEHP")];
        for (x, y) in nums(a).into_iter().zip(nums(b)) {
            if let (Some(x), Some(y)) = (x, y)
                && x != y
            {
                return y.partial_cmp(&x).unwrap_or(Ordering::Equal);
            }
        }
        b.view.def.label.cmp(&a.view.def.label).then_with(|| b.view.def.name.cmp(&a.view.def.name))
    });
    for e in &entries {
        add_for(tt, e.view, e.sel_id, e.output.as_ref());
    }
}

/// The slots the item's stat differences are shown for, in the weapon set the calculation
/// uses (the main skill's set, or the Items tab's when it uses both): the hovered slot
/// alone with "slot only" tooltips, else every shown slot it fits. `None` without an
/// active item set.
pub(in crate::tabs::items) fn compare_slot_names(cx: &TipContext, item: &Item, slot: Option<&SlotView>) -> Option<Vec<String>> {
    let set = cx.build.doc.items.active_item_set()?;
    let weapon_set = cx.build.env.as_ref().map_or(if set.use_second_weapon_set { 2 } else { 1 }, |e| e.weapon_set.get());
    if cx.settings.slot_only_tooltips
        && let Some(slot) = slot
    {
        if slot.def.weapon_set.is_none() {
            return Some(vec![slot.def.name.clone()]);
        }
        let plain = slot.def.name.replace(" Swap", "");
        let name = if weapon_set == 2 { plain.replacen("Weapon 1", "Weapon 1 Swap", 1).replacen("Weapon 2", "Weapon 2 Swap", 1) } else { plain };
        return Some(cx.views.iter().filter(|v| v.def.name == name).map(|v| v.def.name.clone()).collect());
    }
    let spec = cx.build.spec();
    let check = cx.model.check(set, &cx.flags, Some(&spec));
    let names = cx
        .views
        .iter()
        .filter(|v| !v.inactive && v.def.weapon_set.is_none_or(|w| w == weapon_set) && (v.def.weapon_set.is_some() || v.shown))
        .filter(|v| is_item_valid_for_slot(item, &v.def.name, &check))
        .map(|v| v.def.name.clone())
        .collect();
    Some(names)
}

fn effective_lines(tt: &mut Tooltip, title: &str, stats: Vec<String>) {
    if stats.is_empty() {
        return;
    }
    tt.add_line(14.0, title);
    for stat in stats {
        tt.add_line(14.0, stat);
    }
}

fn player_cfg() -> ModCfg {
    ModCfg { actor: Some("player".into()), ..Default::default() }
}

/// "Effective flask stats": recovery, effect, charges and uptime with the build's modifiers.
fn flask_stats(tt: &mut Tooltip, cx: &TipContext, item: &Item) {
    let (Some(env), Some(data), Some(flask)) = (&cx.build.env, &item.flask_data, item.base.and_then(|b| b.flask.as_ref())) else { return };
    let db = &env.mod_db;
    let d = |key: &str| data.get(key).and_then(Value::as_num).unwrap_or(0.0);
    let out = |key: &str| cx.output_num(key);
    let inc = |name: &str| db.sum(ModType::Inc, None, &[name]);
    let base_sum = |names: &[&str]| db.sum(ModType::Base, None, names);
    let has_life = flask.get("life").is_some_and(Value::truthy);
    let has_mana = flask.get("mana").is_some_and(Value::truthy);
    let dur_inc = inc("FlaskDuration");
    let effect_inc = db.sum(ModType::Inc, Some(&player_cfg()), &["FlaskEffect"]);
    let mut stats = Vec::new();
    let mut life_dur = 0.0;
    let mut mana_dur = 0.0;
    let rate_inc = inc("FlaskRecoveryRate");
    if has_life {
        let life_inc = inc("FlaskLifeRecovery");
        let life_more = db.more(None, &["FlaskLifeRecovery"]);
        let life_rate_inc = inc("FlaskLifeRecoveryRate");
        let instant_perc = d("instantPerc") + base_sum(&["FlaskInstantRecovery", "LifeFlaskInstantRecovery"]);
        let more_low_life = db.more(None, &["FlaskLifeRecoveryLowLife"]);
        let low_life_multi = if more_low_life > 1.0 { (more_low_life - 1.0) / (1.0 + effect_inc / 100.0) + 1.0 } else { 1.0 };
        let scale = (1.0 + life_inc / 100.0) * life_more * (1.0 + effect_inc / 100.0) * low_life_multi;
        let inst = d("lifeBase") * instant_perc / 100.0 * scale;
        let base = d("lifeBase") * (1.0 - instant_perc / 100.0) * scale * (1.0 + dur_inc / 100.0);
        let grad = base * out("LifeRecoveryRateMod");
        let es_grad = base * out("EnergyShieldRecoveryRateMod");
        life_dur = d("duration") * (1.0 + dur_inc / 100.0) / (1.0 + rate_inc / 100.0) / (1.0 + life_rate_inc / 100.0);
        if !db.flag(None, &["LifeFlaskDoesNotApply"]) {
            let full_life = matches!(cx.build.doc.config.input("conditionFullLife"), Some(ConfigValue::Bool(true)));
            if d("lifeAdditional") > 0.0 && !full_life {
                let total_additional = d("lifeAdditional") / 100.0 * d("lifeTotal") * out("LifeRecoveryRateMod");
                let additional_grad = life_dur / 10.0 * total_additional;
                let leftover_dur = 10.0 - life_dur;
                let leftover = total_additional - additional_grad;
                if inst > 0.0 {
                    if grad > 0.0 {
                        stats.push(fmt("^8Life recovered: ^7%d ^8(^7%d^8 instantly, plus ^7%d ^8over^7 %.2fs^8, and an additional ^7%d ^8over subsequent ^7%.2fs^8)", &[
                            (inst + grad + total_additional).into(),
                            inst.into(),
                            (grad + additional_grad).into(),
                            life_dur.into(),
                            leftover.into(),
                            leftover_dur.into(),
                        ]));
                    } else {
                        life_dur = 0.0;
                        stats.push(fmt("^8Life recovered: ^7%d ^8(^7%d^8 instantly, and an additional ^7%d ^8over ^7%.2fs^8)", &[(inst + total_additional).into(), inst.into(), total_additional.into(), 10.0.into()]));
                    }
                } else {
                    stats.push(fmt("^8Life recovered: ^7%d ^8(^7%d ^8over ^7%.2fs^8, and an additional ^7%d ^8over subsequent ^7%.2fs^8)", &[
                        (grad + total_additional).into(),
                        (grad + additional_grad).into(),
                        life_dur.into(),
                        leftover.into(),
                        leftover_dur.into(),
                    ]));
                }
            } else if inst > 0.0 && grad > 0.0 {
                stats.push(fmt("^8Life recovered: ^7%d ^8(^7%d^8 instantly, plus ^7%d ^8over^7 %.2fs^8)", &[(inst + grad).into(), inst.into(), grad.into(), life_dur.into()]));
            } else if inst + grad != d("lifeTotal") || (inst == 0.0 && life_dur != d("duration")) {
                if inst > 0.0 {
                    life_dur = 0.0;
                    stats.push(fmt("^8Life recovered: ^7%d ^8instantly", &[inst.into()]));
                } else if grad > 0.0 {
                    stats.push(fmt("^8Life recovered: ^7%d ^8over ^7%.2fs", &[grad.into(), life_dur.into()]));
                }
            }
        }
        if db.flag(None, &["LifeFlaskAppliesToEnergyShield"]) {
            if inst > 0.0 && es_grad > 0.0 {
                stats.push(fmt("^8Energy Shield recovered: ^7%d ^8(^7%d^8 instantly, plus ^7%d ^8over^7 %.2fs^8)", &[(inst + es_grad).into(), inst.into(), es_grad.into(), life_dur.into()]));
            } else if inst > 0.0 && es_grad == 0.0 {
                stats.push(fmt("^8Energy Shield recovered: ^7%d ^8instantly", &[inst.into()]));
            } else if inst == 0.0 && es_grad > 0.0 {
                stats.push(fmt("^8Energy Shield recovered: ^7%d ^8over ^7%.2fs", &[es_grad.into(), life_dur.into()]));
            }
        }
    }
    if has_mana {
        let mana_inc = inc("FlaskManaRecovery");
        let mana_more = db.more(None, &["FlaskManaRecovery"]);
        let mana_rate_inc = inc("FlaskManaRecoveryRate");
        let instant_perc = d("instantPerc") + base_sum(&["FlaskInstantRecovery", "ManaFlaskInstantRecovery"]);
        let scale = (1.0 + mana_inc / 100.0) * mana_more * (1.0 + effect_inc / 100.0);
        let inst = d("manaBase") * instant_perc / 100.0 * scale;
        let base = d("manaBase") * (1.0 - instant_perc / 100.0) * scale * (1.0 + dur_inc / 100.0);
        let grad = base * out("ManaRecoveryRateMod");
        let life_grad = base * out("LifeRecoveryRateMod");
        mana_dur = d("duration") * (1.0 + dur_inc / 100.0) / (1.0 + rate_inc / 100.0) / (1.0 + mana_rate_inc / 100.0);
        if inst > 0.0 && grad > 0.0 {
            stats.push(fmt("^8Mana recovered: ^7%d ^8(^7%d^8 instantly, plus ^7%d ^8over^7 %.2fs^8)", &[(inst + grad).into(), inst.into(), grad.into(), mana_dur.into()]));
        } else if inst + grad != d("manaTotal") || (inst == 0.0 && mana_dur != d("duration")) {
            if inst > 0.0 {
                mana_dur = 0.0;
                stats.push(fmt("^8Mana recovered: ^7%d ^8instantly", &[inst.into()]));
            } else if grad > 0.0 {
                stats.push(fmt("^8Mana recovered: ^7%d ^8over ^7%.2fs", &[grad.into(), mana_dur.into()]));
            }
        }
        if db.flag(None, &["ManaFlaskAppliesToLife"]) && life_grad > 0.0 {
            stats.push(fmt("^8Life recovered: ^7%d ^8over ^7%.2fs", &[life_grad.into(), mana_dur.into()]));
        }
    }
    let effect_mod = 1.0 + (d("effectInc") + effect_inc) / 100.0;
    if effect_mod != 1.0 {
        stats.push(fmt("^8Flask effect modifier: ^7%+d%%", &[(effect_mod * 100.0 - 100.0).into()]));
    }
    let typed = |name: &str, f: &dyn Fn(&str) -> f64| {
        let mut v = 0.0;
        if has_life {
            v += f(&format!("Life{name}"));
        }
        if has_mana {
            v += f(&format!("Mana{name}"));
        }
        v
    };
    let used_inc = inc("FlaskChargesUsed") + typed("FlaskChargesUsed", &|n| inc(n));
    if used_inc != 0.0 {
        let used = (d("chargesUsed") * (1.0 + used_inc / 100.0)).floor();
        stats.push(fmt("^8Charges used: ^7%d ^8of ^7%d ^8(^7%d ^8uses)", &[used.into(), d("chargesMax").into(), (d("chargesMax") / used).floor().into()]));
    }
    let gain_inc = d("gainInc") + inc("FlaskChargesGained") + typed("FlaskChargesGained", &|n| inc(n));
    let gain_mod = d("gainMod") * (1.0 + gain_inc / 100.0);
    if gain_mod != 1.0 {
        stats.push(fmt("^8Charge gain modifier: ^7%+d%%", &[(gain_mod * 100.0 - 100.0).into()]));
    }
    let generated = d("gainBase") + base_sum(&["FlaskChargesGenerated"]) + typed("FlaskChargesGenerated", &|n| base_sum(&[n]));
    let total_generated = generated * gain_mod;
    if total_generated > 0.0 {
        stats.push(fmt("^8Charges generated: ^7%.2f^8 per second", &[total_generated.into()]));
    }
    let not_consume = base_sum(&["FlaskChanceNotConsumeCharges"]).min(100.0);
    if not_consume != 0.0 {
        stats.push(fmt("^8Chance to not consume charges: ^7%d%%", &[not_consume.into()]));
    }
    let mut has_uptime = !has_life && !has_mana;
    let mut duration = d("duration") * (1.0 + dur_inc / 100.0);
    if has_life && (data.get("lifeEffectNotRemoved").is_some_and(Value::truthy) || db.flag(None, &["LifeFlaskEffectNotRemoved"])) {
        has_uptime = true;
        duration = life_dur;
    } else if has_mana && (data.get("manaEffectNotRemoved").is_some_and(Value::truthy) || db.flag(None, &["ManaFlaskEffectNotRemoved"])) {
        has_uptime = true;
        duration = mana_dur;
    }
    let charges_used = d("chargesUsed") * (1.0 + used_inc / 100.0);
    if has_uptime && charges_used > 0.0 && duration > 0.0 {
        let average_generated = total_generated * duration;
        let minimum = (average_generated / charges_used * 100.0).min(100.0);
        if minimum < 100.0 && not_consume < 100.0 {
            let average_used = charges_used * (100.0 - not_consume) / 100.0;
            let average = (average_generated / average_used * 100.0).min(100.0);
            stats.push(fmt("^8Flask uptime: ^7%d%%^8 average, ^7%d%%^8 minimum", &[average.into(), minimum.into()]));
        } else {
            stats.push("^8Flask uptime: ^7100%^8".into());
        }
    }
    effective_lines(tt, "^7Effective flask stats:", stats);
}

fn charm_stats(tt: &mut Tooltip, cx: &TipContext, item: &Item) {
    let (Some(env), Some(data)) = (&cx.build.env, &item.charm_data) else { return };
    let db = &env.mod_db;
    let d = |key: &str| data.get(key).and_then(Value::as_num).unwrap_or(0.0);
    let dur_inc = db.sum(ModType::Inc, None, &["CharmDuration"]);
    let mut effect_inc = db.sum(ModType::Inc, Some(&player_cfg()), &["CharmEffect"]);
    if item.rarity == "MAGIC" {
        effect_inc += db.sum(ModType::Inc, Some(&player_cfg()), &["MagicCharmEffect"]);
    }
    let mut stats = Vec::new();
    let effect_mod = (1.0 + (d("effectInc") + effect_inc) / 100.0) * (1.0 + item.quality.unwrap_or(0.0) / 100.0);
    if effect_mod != 1.0 {
        stats.push(fmt("^8Charm effect modifier: ^7%+d%%", &[(effect_mod * 100.0 - 100.0).into()]));
    }
    if dur_inc != 0.0 {
        stats.push(fmt("^8Charm effect duration: ^7%.1f0s", &[(d("duration") * (1.0 + dur_inc / 100.0)).into()]));
    }
    effective_lines(tt, "^7Effective charm stats:", stats);
}
