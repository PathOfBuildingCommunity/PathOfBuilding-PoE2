//! "Leech (combined)" of `CalcOffence.lua`: combines the hands' leech, applies the leech
//! amount modifiers and the enemy's leech resistance, and fills the leech rates, the
//! leech skill flags, the leech + gain on hit totals and their breakdowns.

use super::helpers::level_table;
use super::hit::hit_speed;
use super::leech_roll::{BASE_RESOURCES, InstanceRoll, calc_hand_effective_leech, calc_pooled_dual_wield_leech};
use super::{Combine, Ctx};
use crate::breakdown::fmt;
use crate::breakdown::leech::{leech_amount, leech_duration, leech_gain, leech_rate};
use crate::calc_tools::mod_mult;
use crate::model::Output;

/// `leechBreakdownData[res]`: the values behind a resource's combined leech.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct LeechBreakdownData {
    pub amount_mod: f64,
    pub hit_raw_amount: f64,
    pub avg_base_per_hit: f64,
    pub hit_over_time_scaled: f64,
    pub hit_over_time_amount: f64,
    pub hit_instant_per_hit: f64,
    pub over_time_instances: f64,
    pub is_dual_wield: bool,
    pub combines_hits: bool,
    pub double_hits: bool,
    pub combined_hit_capped: bool,
    pub alternating_non_overlap: bool,
    pub mh_amount: f64,
    pub oh_amount: f64,
    pub mh_instances: f64,
    pub oh_instances: f64,
}

/// The strongest-instance leech of the skill before the amount and resistance modifiers.
#[derive(Default)]
struct CombinedRaw {
    effective_raw: f64,
    active_instances: f64,
    mh: InstanceRoll,
    oh: InstanceRoll,
    combined_hit_capped: bool,
    alternating_non_overlap: bool,
}

pub(super) fn run(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let skill_cfg = Some(&ctx.skill_cfg);
    let hit_rate = {
        let out = ctx.output.borrow();
        out.num("HitChance") / 100.0 * hit_speed(ctx) * out.get("DpsMultiplier").unwrap_or(1.0)
    };
    let enemy_leech_resistance = level_table("monsterLeechResistanceTable", ctx.env.enemy_level).unwrap_or(f64::NAN) / 100.0;
    let enemy_leech_res_mod = ((100.0 - enemy_leech_resistance) / 100.0).max(0.0);

    let mut breakdown_data = [LeechBreakdownData::default(); 3];
    for (i, res) in BASE_RESOURCES.into_iter().enumerate() {
        let amount_mod = mod_mult(sml, skill_cfg, &[&format!("{res}LeechAmount")]).max(0.0);
        let recovery_rate_mod = ctx.output.borrow().get(&format!("{res}RecoveryRateMod")).unwrap_or(1.0);
        let raw = if ctx.is_attack { combine_hands(ctx, res) } else { skill_raw(ctx, res) };

        let mut out = ctx.output.borrow_mut();
        let duration = out.num(&format!("{res}LeechDuration"));
        let instant_prop = out.num(&format!("{res}LeechInstantProportion"));
        out.set(format!("{res}LeechInstances"), raw.active_instances);

        // Hit-based leech, after the leech damage cap and the enemy's leech resistance.
        let avg_base_per_hit = out.num(&format!("{res}LeechAmountAvg"));
        let hit_avg_scaled = avg_base_per_hit * amount_mod * enemy_leech_res_mod;
        let hit_instant_per_hit = hit_avg_scaled * instant_prop;
        let hit_instant_rate = hit_instant_per_hit * hit_rate;
        let hit_over_time_scaled = raw.effective_raw * amount_mod * enemy_leech_res_mod;
        let hit_over_time_amount = hit_over_time_scaled * (1.0 - instant_prop);
        let hit_over_time_rate = if duration > 0.0 {
            (hit_over_time_amount / duration) * recovery_rate_mod * raw.active_instances.min(1.0)
        } else {
            0.0
        };

        out.set(format!("{res}LeechAmountInstant"), hit_instant_per_hit);
        out.set(format!("{res}LeechRateInstant"), hit_instant_rate);
        out.set(format!("{res}LeechRateOverTime"), hit_over_time_rate);
        out.set(format!("{res}LeechAmountTotal"), hit_over_time_amount + hit_instant_per_hit);
        out.set(format!("{res}LeechRateTotal"), hit_instant_rate + hit_over_time_rate);
        out.set(format!("{res}LeechAmountPerHit"), hit_instant_per_hit + hit_avg_scaled * (1.0 - instant_prop) * recovery_rate_mod);

        breakdown_data[i] = LeechBreakdownData {
            amount_mod,
            hit_raw_amount: raw.effective_raw,
            avg_base_per_hit,
            hit_over_time_scaled,
            hit_over_time_amount,
            hit_instant_per_hit,
            over_time_instances: raw.active_instances,
            is_dual_wield: ctx.is_attack && ctx.flag("bothWeaponAttack"),
            combines_hits: ctx.skill.data_flag("combinesHitsWhenDualWielding"),
            double_hits: ctx.skill.data_flag("doubleHitsWhenDualWielding"),
            combined_hit_capped: raw.combined_hit_capped,
            alternating_non_overlap: raw.alternating_non_overlap,
            mh_amount: raw.mh.effective_amount,
            oh_amount: raw.oh.effective_amount,
            mh_instances: raw.mh.active_instances,
            oh_instances: raw.oh.active_instances,
        };
    }

    apply_leech_keystones(ctx);
    let flags = set_leech_flags(ctx);
    set_gain(ctx);
    if ctx.breakdown.is_some() {
        fill_breakdowns(ctx, hit_rate, enemy_leech_resistance, flags, &breakdown_data);
    }
}

/// The attack branch: combines the hands' instant share, average amount and duration,
/// then picks or pools the hands' strongest instances by dual wield mode.
fn combine_hands(ctx: &Ctx, res: &str) -> CombinedRaw {
    ctx.combine_stat(&format!("{res}LeechInstantProportion"), Combine::Average);
    ctx.combine_stat(&format!("{res}LeechAmountAvg"), Combine::Dps);
    ctx.combine_stat(&format!("{res}LeechDuration"), Combine::Or);
    let both_weapons = ctx.flag("bothWeaponAttack");
    let (main, off) = {
        let out = ctx.output.borrow();
        (out.child("MainHand"), out.child("OffHand"))
    };
    let main = main.as_ref().map(|m| m.borrow());
    let off = off.as_ref().map(|o| o.borrow());
    let hand_num = |hand: &Option<std::cell::Ref<'_, Output>>, stat: &str| hand.as_ref().map_or(0.0, |h| h.num(stat));
    {
        let mut out = ctx.output.borrow_mut();
        let duration_key = format!("{res}LeechDuration");
        if both_weapons && out.num(&format!("{res}LeechInstantProportion")) < 1.0 && out.num(&duration_key) <= 0.0 {
            out.set(duration_key.clone(), hand_num(&main, &duration_key).max(hand_num(&off, &duration_key)));
        }
    }

    let mh = calc_hand_effective_leech(main.as_deref(), res);
    let oh = calc_hand_effective_leech(off.as_deref(), res);
    let mut raw = CombinedRaw { mh, oh, ..Default::default() };
    let (mh_amount, oh_amount, mh_instances, oh_instances) = (mh.effective_amount, oh.effective_amount, mh.active_instances, oh.active_instances);

    if !both_weapons {
        // A single weapon: the stronger hand.
        (raw.effective_raw, raw.active_instances) = if mh_amount >= oh_amount { (mh_amount, mh_instances) } else { (oh_amount, oh_instances) };
        return raw;
    }
    let (Some(main), Some(off)) = (main.as_deref(), off.as_deref()) else {
        return raw;
    };
    if ctx.skill.data_flag("combinesHitsWhenDualWielding") {
        // Both weapons combine into a single hit, capped at the leech damage cap.
        let mh_hit = main.num("AverageHit");
        let oh_hit = off.num("AverageHit");
        let combined_hit = mh_hit + oh_hit;
        let cap = pob_data::global().misc_num("LeechDmgCap");
        if combined_hit > cap && mh_hit > 0.0 && oh_hit > 0.0 {
            let mh_cap_scale = mh_hit / cap.min(mh_hit);
            let oh_cap_scale = oh_hit / cap.min(oh_hit);
            let combined_scale = cap / combined_hit;
            raw.effective_raw = (mh_amount * mh_cap_scale + oh_amount * oh_cap_scale) * combined_scale;
            let avg_key = format!("{res}LeechAmountAvg");
            let combined_avg = (main.num(&avg_key) * mh_cap_scale + off.num(&avg_key) * oh_cap_scale) * combined_scale;
            ctx.output.borrow_mut().set(avg_key, combined_avg);
            raw.combined_hit_capped = true;
        } else {
            raw.effective_raw = mh_amount + oh_amount;
        }
        raw.active_instances = mh_instances.max(oh_instances);
    } else if ctx.skill.data_flag("doubleHitsWhenDualWielding") {
        // Both weapons hit separately on the same attack: the strongest instance applies,
        // with the pooled roll when both hands overlap.
        let pooled_amount =
            if mh_amount > 0.0 && oh_amount > 0.0 { calc_pooled_dual_wield_leech(main, off, res, mh_instances, oh_instances) } else { 0.0 };
        raw.effective_raw = mh_amount.max(oh_amount).max(pooled_amount);
        raw.active_instances = mh_instances.max(oh_instances);
    } else {
        // Alternating weapons.
        raw.active_instances = mh_instances + oh_instances;
        if raw.active_instances > 0.0 && raw.active_instances < 1.0 {
            // Non-overlapping hits: each hand leeches alone during its share of the uptime.
            raw.effective_raw = (mh_amount * mh_instances + oh_amount * oh_instances) / raw.active_instances;
            raw.alternating_non_overlap = true;
        } else {
            raw.effective_raw = mh_amount.max(oh_amount);
        }
    }
    raw
}

/// Non-attacks leech from the skill's own pass.
fn skill_raw(ctx: &Ctx, res: &str) -> CombinedRaw {
    let roll = calc_hand_effective_leech(Some(&ctx.output.borrow()), res);
    CombinedRaw { effective_raw: roll.effective_amount, active_instances: roll.active_instances, ..Default::default() }
}

/// Unaffected by non-instant life leech, then Immortal Ambition (on full life, life
/// leech is energy shield leech).
fn apply_leech_keystones(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let mut out = ctx.output.borrow_mut();
    if sml.flag(None, &["UnaffectedByNonInstantLifeLeech"]) {
        out.set("LifeLeechRateOverTime", 0.0);
        out.set("LifeLeechInstances", 0.0);
        let instant_amount = out.value("LifeLeechAmountInstant").clone();
        out.set("LifeLeechAmountTotal", instant_amount.clone());
        let instant_rate = out.value("LifeLeechRateInstant").clone();
        out.set("LifeLeechRateTotal", instant_rate);
        out.set("LifeLeechAmountPerHit", instant_amount);
    }
    if sml.flag(None, &["ImmortalAmbition"]) {
        for stat in ["LeechRateTotal", "LeechAmountTotal", "LeechAmountPerHit"] {
            let moved = out.num(&format!("EnergyShield{stat}")) + out.num(&format!("Life{stat}"));
            out.set(format!("EnergyShield{stat}"), moved);
        }
        for stat in ["LeechRateTotal", "LeechAmountTotal", "LeechAmountPerHit"] {
            out.set(format!("Life{stat}"), 0.0);
        }
    }
}

/// `skillFlags.leechLife`, `leechES` and `leechMana`, in [`BASE_RESOURCES`] order.
fn set_leech_flags(ctx: &Ctx) -> [bool; 3] {
    let leeches = |res: &str| {
        let out = ctx.output.borrow();
        out.num(&format!("{res}LeechRateTotal")) > 0.0 || out.num(&format!("{res}LeechAmountPerHit")) > 0.0
    };
    let (life, es, mana) = (leeches("Life"), leeches("EnergyShield"), leeches("Mana"));
    ctx.set_flag("leechLife", life);
    ctx.set_flag("leechES", es);
    ctx.set_flag("leechMana", mana);
    [life, mana, es]
}

/// `<Res>LeechGainPerHit` (show average) or `<Res>LeechGainRate`.
fn set_gain(ctx: &Ctx) {
    let show_average = ctx.skill.data_flag("showAverage");
    let mut out = ctx.output.borrow_mut();
    for res in ["Life", "EnergyShield", "Mana"] {
        if show_average {
            let gain = out.num(&format!("{res}LeechAmountPerHit")) + out.num(&format!("{res}OnHit"));
            out.set(format!("{res}LeechGainPerHit"), gain);
        } else {
            let gain = out.num(&format!("{res}LeechRateTotal")) + out.num(&format!("{res}OnHitRate"));
            out.set(format!("{res}LeechGainRate"), gain);
        }
    }
}

fn fill_breakdowns(ctx: &Ctx, hit_rate: f64, enemy_leech_resistance: f64, flags: [bool; 3], data: &[LeechBreakdownData; 3]) {
    let Some(b) = &ctx.breakdown else { return };
    let show_average = ctx.skill.data_flag("showAverage");
    for (i, res) in BASE_RESOURCES.into_iter().enumerate() {
        if flags[i] {
            let raw_speed_mod = mod_mult(&ctx.skill_mod_list, Some(&ctx.skill_cfg), &[&format!("{res}LeechRate")]);
            let out = ctx.output.borrow();
            let duration = leech_duration(&out, res, raw_speed_mod);
            let amount = leech_amount(&out, res, &data[i], enemy_leech_resistance, ctx.env.enemy_level);
            let rate = leech_rate(&out, res, hit_rate, &data[i], show_average);
            let mut bd = b.borrow_mut();
            bd.set_lines(format!("{res}LeechDuration"), duration);
            bd.set_lines(format!("{res}LeechAmount"), amount);
            bd.set_lines(format!("{res}Leech"), rate);
        }
        let (on_hit, on_hit_rate) = {
            let out = ctx.output.borrow();
            (out.num(&format!("{res}OnHit")), out.num(&format!("{res}OnHitRate")))
        };
        if on_hit_rate > 0.0 {
            b.borrow_mut().set_lines(
                format!("{res}OnHitRate"),
                vec![
                    fmt("%.1f ^8(gain per hit)", &[on_hit.into()]),
                    fmt("x %.2f ^8(hits per second)", &[hit_rate.into()]),
                    fmt("= %.1f ^8per second", &[on_hit_rate.into()]),
                ],
            );
        }
        if flags[i] || on_hit_rate > 0.0 || on_hit > 0.0 {
            let leech = b.borrow().get(&format!("{res}Leech")).cloned();
            let gain = leech_gain(&ctx.output.borrow(), res, hit_rate, leech, show_average);
            b.borrow_mut().set(format!("{res}LeechGain"), gain.unwrap_or_default());
        }
    }
}
