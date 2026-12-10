//! Leech and gain on hit/kill in the damage pass loop (`CalcOffence.lua`, "Leech
//! (per-hand)" to "Calculate gain on kill"): the leech percentage and leechable damage
//! of each damage type, the leech duration and instances, the base leech range, gain on
//! hit and gain on kill.

use pob_core::ModType;

use super::helpers::get_dmg_type_leech_percent;
use super::hit_damage::HitTotals;
use super::leech_roll::{BASE_RESOURCES, calc_hand_effective_leech};
use super::{Ctx, DMG_TYPES, Pass, dmg_index};
use crate::breakdown::leech::leech_base;
use crate::calc_tools::mod_mult;

/// One damage type's entry of `leechPassData[passTag]`: the leechable damage range, its
/// share of the hit and the leech percentages, in [`BASE_RESOURCES`] order.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct LeechPassEntry {
    pub leechable_min: f64,
    pub leechable_max: f64,
    pub share_min: f64,
    pub share_max: f64,
    pub leech_pct: [f64; 3],
}

/// `leechPassData`: the per damage type entries of the non-crit (`Hit`) and crit passes,
/// in [`DMG_TYPES`] order.
#[derive(Clone, Debug, Default)]
pub(crate) struct LeechPassData {
    pub hit: [Option<LeechPassEntry>; 5],
    pub crit: [Option<LeechPassEntry>; 5],
}

impl LeechPassData {
    pub fn pass(&self, crit: bool) -> &[Option<LeechPassEntry>; 5] {
        if crit { &self.crit } else { &self.hit }
    }
}

/// The per-hand leech stages, then gain on hit and gain on kill.
pub(super) fn run(ctx: &Ctx, pass: &Pass, hit_rate: f64, totals: &HitTotals) {
    let pass_data = calc_leech_passes(ctx, pass, totals);
    let hand_hit_rate = calc_leech_instances(ctx, pass, hit_rate);
    calc_base_leech(pass, hand_hit_rate, pass_data.as_ref(), totals.crit_max);
    calc_gain_on_hit(ctx, pass, hit_rate);
    calc_gain_on_kill(ctx, pass);
}

/// The crit and non-crit leech passes: `<Res>LeechFrom<Type>` and the hit's leech amount
/// range (`<Res>LeechAmount<Hit|Crit><Avg|Min|Max>`), with the hit damage capped at
/// `data.misc.LeechDmgCap`.
fn calc_leech_passes(ctx: &Ctx, pass: &Pass, totals: &HitTotals) -> Option<LeechPassData> {
    let sml = &ctx.skill_mod_list;
    let ghost_reaver = sml.flag(None, &["GhostReaver"]);
    let mut pass_data = pass.breakdown.as_ref().map(|_| LeechPassData::default());
    let leech_dmg_cap = pob_data::global().misc_num("LeechDmgCap");

    // Pass 1 is critical strike, pass 2 is non-critical strike.
    for is_crit in [true, false] {
        pass.cfg.skill_cond.set("CriticalStrike", is_crit);
        let cfg = Some(&pass.cfg);
        let blocked = |res: &str| {
            sml.flag(cfg, &[&format!("CannotLeech{res}")])
                || ctx.enemy_db.flag(None, &[&format!("CannotLeech{res}FromSelf")])
                || sml.flag(cfg, &[&format!("CannotGain{res}")])
        };
        let (no_life, no_es, no_mana) = (blocked("Life"), blocked("EnergyShield"), blocked("Mana"));

        let min_max_tag = if is_crit { "Crit" } else { "" };
        let pass_tag = if is_crit { "Crit" } else { "Hit" };
        let all_dmg_actual_avg = if is_crit { totals.crit_avg } else { totals.hit_avg };

        {
            let mut out = pass.output.borrow_mut();
            for res in BASE_RESOURCES {
                for stat in ["Avg", "Min", "Max"] {
                    out.set(format!("{res}LeechAmount{pass_tag}{stat}"), 0.0);
                }
            }
        }

        for dmg_type in DMG_TYPES {
            if !(ctx.flag("hit") && ctx.can_deal(dmg_type)) {
                continue;
            }
            let percents = dmg_type_leech_percents(ctx, pass, dmg_type, [no_life, no_mana, no_es], ghost_reaver);
            let mut out = pass.output.borrow_mut();
            for (res, percent) in BASE_RESOURCES.into_iter().zip(percents) {
                out.set(format!("{res}LeechFrom{dmg_type}"), percent);
            }

            let dmg_type_avg = out.num(&format!("{dmg_type}{pass_tag}Average"));
            let dmg_type_min = out.num(&format!("{dmg_type}{min_max_tag}Min"));
            let dmg_type_max = out.num(&format!("{dmg_type}{min_max_tag}Max"));
            if dmg_type_max <= 0.0 {
                continue;
            }
            // Only this damage type's range varies; the other types are assumed to roll their average.
            let all_dmg_assumed_min = all_dmg_actual_avg - (dmg_type_avg - dmg_type_min);
            let all_dmg_assumed_max = all_dmg_actual_avg + (dmg_type_max - dmg_type_avg);
            let ratio_avg = dmg_type_avg / all_dmg_actual_avg;
            let ratio_min = if all_dmg_assumed_min > 0.0 { dmg_type_min / all_dmg_assumed_min } else { 0.0 };
            let ratio_max = dmg_type_max / all_dmg_assumed_max;
            let leechable_avg = leech_dmg_cap.min(all_dmg_actual_avg) * ratio_avg;
            let leechable_min = leech_dmg_cap.min(all_dmg_assumed_min) * ratio_min;
            let leechable_max = leech_dmg_cap.min(all_dmg_assumed_max) * ratio_max;

            if let Some(data) = &mut pass_data {
                let entries = if is_crit { &mut data.crit } else { &mut data.hit };
                entries[dmg_index(dmg_type)] = Some(LeechPassEntry {
                    leechable_min,
                    leechable_max,
                    share_min: ratio_min,
                    share_max: ratio_max,
                    leech_pct: percents,
                });
            }

            for (res, percent) in BASE_RESOURCES.into_iter().zip(percents) {
                let leech_percent = percent / 100.0;
                if leech_percent <= 0.0 {
                    continue;
                }
                out.add(&format!("{res}LeechAmount{pass_tag}Avg"), leechable_avg * leech_percent);
                out.add(&format!("{res}LeechAmount{pass_tag}Min"), leechable_min * leech_percent);
                out.add(&format!("{res}LeechAmount{pass_tag}Max"), leechable_max * leech_percent);
            }
        }
    }
    pass_data
}

/// `<Res>LeechFrom<Type>` for Life, Mana and Energy Shield. A blocked resource skips
/// `getDmgTypeLeechPercent`, whose leech conversion adds mods to the skill.
fn dmg_type_leech_percents(ctx: &Ctx, pass: &Pass, dmg_type: &str, blocked: [bool; 3], ghost_reaver: bool) -> [f64; 3] {
    let sml = &ctx.skill_mod_list;
    let no_life = blocked[0];
    let mut percents = [0.0; 3];
    if ctx.flag("totem") {
        if !no_life {
            percents[0] = sml.sum(ModType::Base, Some(&pass.cfg), &["DamageLifeLeechToPlayer"]);
        }
    } else {
        for (i, res) in BASE_RESOURCES.into_iter().enumerate() {
            if !blocked[i] {
                percents[i] = get_dmg_type_leech_percent(res, dmg_type, sml, &pass.cfg, &ctx.enemy_db);
            }
        }
    }
    if ghost_reaver && !no_life {
        percents[2] += percents[0];
        percents[0] = 0.0;
    }
    percents
}

/// The instant leech share, leech duration and active instances of each resource, and
/// the average leech amount. Returns the hand's hit rate.
fn calc_leech_instances(ctx: &Ctx, pass: &Pass, hit_rate: f64) -> f64 {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&pass.cfg);
    let crit_chance = pass.output.borrow().num("CritChance") / 100.0;
    // Dual wielding weapons that hit separately split the skill's hit rate between the hands.
    let hand_hit_rate = if ctx.flag("bothWeaponAttack") && !ctx.skill.data_flag("combinesHitsWhenDualWielding") {
        hit_rate / 2.0
    } else {
        hit_rate
    };
    let leech_base_duration = pob_data::global().misc_num("LeechBaseDuration");

    for res in BASE_RESOURCES {
        let instant_proportion = sml.sum(ModType::Base, cfg, &[&format!("Instant{res}Leech")]).clamp(0.0, 100.0) / 100.0;
        // Clamped at 99% slower, so the duration stays finite.
        let leech_rate_mod = mod_mult(sml, cfg, &[&format!("{res}LeechRate")]).max(0.01);
        let mut out = pass.output.borrow_mut();
        out.set(format!("{res}LeechInstantProportion"), instant_proportion);
        let duration = leech_base_duration * (1.0 / leech_rate_mod);
        out.set(format!("{res}LeechDuration"), duration);
        out.set(format!("{res}LeechInstances"), duration * hand_hit_rate);
        let amount_avg =
            crit_chance * out.num(&format!("{res}LeechAmountCritAvg")) + (1.0 - crit_chance) * out.num(&format!("{res}LeechAmountHitAvg"));
        out.set(format!("{res}LeechAmountAvg"), amount_avg);
    }

    if sml.flag(cfg, &["ManaLeechRecoversEnergyShield"]) {
        let mut out = pass.output.borrow_mut();
        let proportion = (out.num("EnergyShieldLeechInstantProportion") + out.num("ManaLeechInstantProportion")).min(1.0);
        out.set("EnergyShieldLeechInstantProportion", proportion);
    }
    hand_hit_rate
}

/// The effective base leech of the strongest active instance and the base leech range
/// of each resource, with the `<Res>LeechBase` breakdowns.
fn calc_base_leech(pass: &Pass, hand_hit_rate: f64, pass_data: Option<&LeechPassData>, total_crit_max: f64) {
    let crit_chance = pass.output.borrow().num("CritChance") / 100.0;
    for res in BASE_RESOURCES {
        let roll = {
            let mut out = pass.output.borrow_mut();
            let fully_instant = out.num(&format!("{res}LeechInstantProportion")) >= 1.0;
            if fully_instant {
                out.set(format!("{res}LeechDuration"), 0.0);
                out.set(format!("{res}LeechInstances"), 0.0);
            }
            let roll = calc_hand_effective_leech(Some(&*out), res);
            out.set(format!("{res}LeechActiveInstances"), roll.active_instances);
            out.set(format!("{res}LeechCritActiveChance"), roll.crit_active_chance);
            let base_effective = if fully_instant { out.num(&format!("{res}LeechAmountAvg")) } else { roll.effective_amount };
            out.set(format!("{res}LeechBaseEffective"), base_effective);

            let amount = |stat: &str| out.num(&format!("{res}LeechAmount{stat}"));
            let (hit_min, hit_max, crit_min, crit_max) = (amount("HitMin"), amount("HitMax"), amount("CritMin"), amount("CritMax"));
            let (base_min, base_max) = if crit_chance >= 1.0 || (hit_max <= 0.0 && crit_max > 0.0) {
                (crit_min, crit_max)
            } else if crit_chance <= 0.0 {
                (hit_min, hit_max)
            } else {
                (hit_min.min(crit_min), hit_max.max(crit_max))
            };
            out.set(format!("{res}LeechBaseMin"), base_min);
            out.set(format!("{res}LeechBaseMax"), base_max);
            if base_max <= 0.0 {
                continue;
            }
            roll
        };
        let Some(b) = &pass.breakdown else { continue };
        let (base, crit) = leech_base(&pass.output.borrow(), res, hand_hit_rate, pass_data, total_crit_max, roll.roll_data.as_ref());
        let mut bd = b.borrow_mut();
        bd.set(format!("{res}LeechBase"), base);
        bd.set(format!("{res}LeechBaseCrit"), crit.unwrap_or_default());
    }
}

fn calc_gain_on_hit(ctx: &Ctx, pass: &Pass, hit_rate: f64) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&pass.cfg);
    let on_hit = |resource: &str| {
        sml.sum(ModType::Base, cfg, &[&format!("{resource}OnHit")])
            + ctx.enemy_db.sum(ModType::Base, cfg, &[&format!("Self{resource}OnHit")])
    };
    let gains = if ctx.flag("mine") || ctx.flag("trap") || ctx.flag("totem") || ctx.flag("fakeHit") {
        [0.0; 3]
    } else {
        [
            if !sml.flag(cfg, &["CannotGainLife"]) && !sml.flag(cfg, &["CannotRecoverLifeOutsideLeech"]) { on_hit("Life") } else { 0.0 },
            if !sml.flag(cfg, &["CannotGainEnergyShield"]) { on_hit("EnergyShield") } else { 0.0 },
            if !sml.flag(cfg, &["CannotGainMana"]) { on_hit("Mana") } else { 0.0 },
        ]
    };
    let mut out = pass.output.borrow_mut();
    for (resource, gain) in ["Life", "EnergyShield", "Mana"].into_iter().zip(gains) {
        out.set(format!("{resource}OnHit"), gain);
        out.set(format!("{resource}OnHitRate"), gain * hit_rate);
    }
}

fn calc_gain_on_kill(ctx: &Ctx, pass: &Pass) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&pass.cfg);
    let on_kill = |resource: &str| sml.sum(ModType::Base, cfg, &[&format!("{resource}OnKill")]).floor();
    let gains = if ctx.flag("totem") {
        [0.0; 3]
    } else {
        [
            if !sml.flag(cfg, &["CannotGainLife"]) && !sml.flag(cfg, &["CannotRecoverLifeOutsideLeech"]) { on_kill("Life") } else { 0.0 },
            if !sml.flag(cfg, &["CannotGainEnergyShield"]) { on_kill("EnergyShield") } else { 0.0 },
            if !sml.flag(cfg, &["CannotGainMana"]) { on_kill("Mana") } else { 0.0 },
        ]
    };
    let mut out = pass.output.borrow_mut();
    for (resource, gain) in ["Life", "EnergyShield", "Mana"].into_iter().zip(gains) {
        out.set(format!("{resource}OnKill"), gain);
    }
}
