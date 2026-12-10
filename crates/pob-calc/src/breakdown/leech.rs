//! The leech breakdowns of `Modules/CalcBreakdown.lua`: `breakdown.leechBase`,
//! `leechDuration`, `leechAmount`, `leechRate` and `leechGain`.

use pob_core::{Table, Value};

use super::{Chain, ChainLink, fmt, multi_chain};
use crate::model::Output;
use crate::offence::{LeechBreakdownData, LeechPassData, RollData};

/// `dmgTypeList`.
const DMG_TYPES: [&str; 5] = ["Physical", "Lightning", "Cold", "Fire", "Chaos"];

/// `breakdown.leechBase(handOutput, res, dmgTypeList, hitRate, passData, totalCritMax, rollData)`:
/// the base leech of one hand (or the skill), and a separate table for critical hits
/// when their leech differs from non-crits.
pub(crate) fn leech_base(
    hand_output: &Output,
    res: &str,
    hit_rate: f64,
    pass_data: Option<&LeechPassData>,
    total_crit_max: f64,
    roll_data: Option<&RollData>,
) -> (Value, Option<Value>) {
    let out_num = |stat: &str| hand_output.num(&format!("{res}{stat}"));
    let leech_dmg_cap = pob_data::global().misc_num("LeechDmgCap");
    let crit_chance = hand_output.num("CritChance") / 100.0;
    let hit_avg_total = out_num("LeechAmountHitAvg");
    let crit_avg_total = out_num("LeechAmountCritAvg");
    let hit_min_total = out_num("LeechAmountHitMin");
    let hit_max_total = out_num("LeechAmountHitMax");
    let crit_min_total = out_num("LeechAmountCritMin");
    let crit_max_total = out_num("LeechAmountCritMax");
    let duration = out_num("LeechDuration");
    let active_instances = out_num("LeechActiveInstances");
    let crit_active_chance = out_num("LeechCritActiveChance");
    let crit_differs = crit_chance > 0.0
        && crit_chance < 1.0
        && (round_half(crit_avg_total) != round_half(hit_avg_total)
            || round_half(crit_min_total) != round_half(hit_min_total)
            || round_half(crit_max_total) != round_half(hit_max_total));
    let total_max = hand_output.num("TotalMax");
    let max_possible_hit = if crit_chance > 0.0 { total_max.max(total_crit_max) } else { total_max };
    let is_fully_instant = out_num("LeechInstantProportion") >= 1.0;

    let mut out = Vec::new();
    if max_possible_hit > leech_dmg_cap {
        out.push(fmt("^8Hit damage is capped at %d for leech", &[leech_dmg_cap.into()]));
        if crit_chance > 0.0 && crit_chance < 1.0 && !crit_differs {
            out.push("^8Critical hits have no added effect due to damage cap".into());
        }
        out.push(String::new());
    }

    if active_instances > 0.0 {
        out.push(if active_instances > 1.0 { "Overlapping Instances:" } else { "Active Instances:" }.into());
        out.push(fmt("%.2fs ^8(leech duration)", &[duration.into()]));
        out.push(fmt("x %.2f ^8(hits per second)", &[hit_rate.into()]));
        out.push(fmt("= %.2f", &[active_instances.into()]));
        if active_instances < 1.0 {
            out.push(fmt("^8(%.1f%% leech uptime; non-overlapping instances use average roll)", &[(active_instances * 100.0).into()]));
        }
    }

    let base_eff = out_num("LeechBaseEffective");
    if is_fully_instant {
        out.push("Effective Base Leech (average hit; 100% instant):".into());
        out.push(fmt("= %d", &[round_half(base_eff).into()]));
    } else if crit_differs {
        let total_inst = out_num("LeechInstances");
        let non_crit_inst = roll_data.map_or(if hit_max_total > 0.0 { active_instances } else { 0.0 }, |r| r.non_crit_roll_instances);
        let crit_inst = roll_data.map_or(if crit_max_total > 0.0 { total_inst * crit_chance } else { 0.0 }, |r| r.crit_instances);
        let non_crit_eff = roll_data.map_or(0.0, |r| r.non_crit_effective);
        let crit_eff = roll_data.map_or(0.0, |r| r.crit_effective);
        append_roll_lines(
            &mut out,
            "Non-Crit Base Leech:",
            Some(fmt("%.2f ^8(active instances when no hit crits)", &[non_crit_inst.into()])),
            (hit_min_total, hit_max_total),
            non_crit_inst,
            roll_data.map(|r| r.non_crit_roll_factor),
            non_crit_eff,
            "active instance",
        );
        append_roll_lines(
            &mut out,
            "Crit Base Leech:",
            Some(fmt("%.2f x %.1f%% = %.2f ^8(crit instances)", &[total_inst.into(), (crit_chance * 100.0).into(), crit_inst.into()])),
            (crit_min_total, crit_max_total),
            crit_inst,
            roll_data.map(|r| r.crit_roll_factor),
            crit_eff,
            "crit instance",
        );
        out.push(String::new());
        out.push("Effective Base Leech:".into());
        out.push(fmt("%d x %.1f%% ^8(non-crit portion)", &[round_half(non_crit_eff).into(), ((1.0 - crit_active_chance) * 100.0).into()]));
        out.push(fmt(
            "+ %d x %.1f%% ^8(chance of >= 1 crit in %.2f instances)",
            &[round_half(crit_eff).into(), (crit_active_chance * 100.0).into(), active_instances.max(1.0).into()],
        ));
        out.push(fmt("= %d", &[round_half(base_eff).into()]));
    } else {
        let is_crit_branch = crit_chance >= 1.0 || (hit_max_total <= 0.0 && crit_max_total > 0.0);
        let (single_inst, single_factor) = match roll_data {
            Some(r) if is_crit_branch => (r.crit_instances, Some(r.crit_roll_factor)),
            Some(r) => (r.non_crit_roll_instances, Some(r.non_crit_roll_factor)),
            None => (active_instances, Some(0.5)),
        };
        append_roll_lines(
            &mut out,
            "Effective Base Leech:",
            None,
            (out_num("LeechBaseMin"), out_num("LeechBaseMax")),
            single_inst,
            single_factor,
            base_eff,
            "active instance",
        );
    }

    let mut main = Table::new();
    for line in out {
        main.push(line);
    }
    if crit_differs {
        main.set("label", "Non-Crit Hits");
        set_damage_type_table(&mut main, hand_output, res, pass_data, false, "Hit Dmg");
        let mut crit = Table::new().with("label", "Critical Hits");
        set_damage_type_table(&mut crit, hand_output, res, pass_data, true, "Crit Dmg");
        return (Value::table(main), Some(Value::table(crit)));
    }
    let crit_pass = crit_chance >= 1.0;
    set_damage_type_table(&mut main, hand_output, res, pass_data, crit_pass, if crit_pass { "Crit Dmg" } else { "Hit Dmg" });
    (Value::table(main), None)
}

/// `buildLeechDamageTypeTable(handOutput, res, dmgTypeList, passData, passTag, dmgLabel)`:
/// the per damage type `colList` and `rowList` of a Hit or Crit pass.
fn set_damage_type_table(table: &mut Table, hand_output: &Output, res: &str, pass_data: Option<&LeechPassData>, crit: bool, dmg_label: &str) {
    let mut col_list = Table::new();
    let cols = [
        ("Damage Type", "type"),
        (dmg_label, "hitDmg"),
        ("Hit Share", "share"),
        ("Leechable Dmg", "dmg"),
        ("Leech %", "pct"),
        ("Base Leech", "baseLeech"),
    ];
    for (label, key) in cols {
        col_list.push(Table::new().with("label", label).with("key", key));
    }
    let res_index = ["Life", "Mana", "EnergyShield"].iter().position(|r| *r == res).expect("leech resource");
    let min_max_tag = if crit { "Crit" } else { "" };
    let mut row_list = Table::new();
    for (i, dmg_type) in DMG_TYPES.into_iter().enumerate() {
        let pre_min = hand_output.num(&format!("{dmg_type}{min_max_tag}Min"));
        let pre_max = hand_output.num(&format!("{dmg_type}{min_max_tag}Max"));
        if pre_max <= 0.0 {
            continue;
        }
        let entry = pass_data.and_then(|d| d.pass(crit)[i]);
        let leech_pct = entry.map_or_else(|| hand_output.num(&format!("{res}LeechFrom{dmg_type}")), |e| e.leech_pct[res_index]);
        let leech_dmg_min = entry.map_or(0.0, |e| e.leechable_min);
        let leech_dmg_max = entry.map_or(0.0, |e| e.leechable_max);
        let share_min = entry.map_or(0.0, |e| e.share_min) * 100.0;
        let share_max = entry.map_or(0.0, |e| e.share_max) * 100.0;
        let share = if (share_max - share_min).abs() > 0.05 {
            fmt("%.1f%% - %.1f%%", &[share_min.into(), share_max.into()])
        } else {
            fmt("%.1f%%", &[share_max.into()])
        };
        let leeches = leech_pct > 0.0;
        let row = Table::new()
            .with("type", format!("{}{dmg_type}^7", dmg_type_color(dmg_type)))
            .with("hitDmg", format_leech_range(pre_min, pre_max))
            .with("share", share)
            .with("dmg", if leeches { format_leech_range(leech_dmg_min, leech_dmg_max) } else { "0".into() })
            .with("pct", if leeches { fmt("%.2f%%", &[leech_pct.into()]) } else { "0%".into() })
            .with(
                "baseLeech",
                if leeches { format_leech_range(leech_dmg_min * leech_pct / 100.0, leech_dmg_max * leech_pct / 100.0) } else { "0".into() },
            );
        row_list.push(row);
    }
    table.set("colList", col_list);
    table.set("rowList", row_list);
}

/// `appendLeechRollLines(out, header, countLine, rollMin, rollMax, instances, rollFactor, effectiveAmt, singleLabel)`.
#[allow(clippy::too_many_arguments)]
fn append_roll_lines(
    out: &mut Vec<String>,
    header: &str,
    count_line: Option<String>,
    (roll_min, roll_max): (f64, f64),
    instances: f64,
    roll_factor: Option<f64>,
    effective_amt: f64,
    single_label: &str,
) {
    out.push(String::new());
    out.push(header.into());
    if let Some(count_line) = count_line {
        out.push(count_line);
    }
    let (r_min, r_max) = (round_half(roll_min), round_half(roll_max));
    if r_min != r_max {
        let roll_pct = roll_factor.unwrap_or(0.5) * 100.0;
        if instances > 1.0 {
            out.push(fmt("%.2f / (%.2f + 1) = %.1f%% ^8(expected roll)", &[instances.into(), instances.into(), roll_pct.into()]));
        } else {
            out.push(fmt(&format!("50.0%% ^8(expected roll; <= 1 {single_label})"), &[]));
        }
        out.push(fmt(
            "%d + (%d - %d) x %.1f%% ^8(min + (max - min) x expected roll)",
            &[r_min.into(), r_max.into(), r_min.into(), roll_pct.into()],
        ));
    }
    out.push(fmt("= %d", &[round_half(effective_amt).into()]));
}

/// `formatLeechRange(minVal, maxVal)`: a rounded `min - max` range, or one number when
/// the rounded ends are equal.
fn format_leech_range(min_val: f64, max_val: f64) -> String {
    let (r_min, r_max) = (round_half(min_val), round_half(max_val));
    if r_min != r_max { fmt("%d - %d", &[r_min.into(), r_max.into()]) } else { fmt("%d", &[r_max.into()]) }
}

/// `breakdown.leechDuration(res, rawSpeedMod)`: the base duration over the leech speed modifier.
pub(crate) fn leech_duration(output: &Output, res: &str, raw_speed_mod: f64) -> Vec<String> {
    if output.num(&format!("{res}LeechInstantProportion")) >= 1.0 {
        return vec!["0.00s ^8(100% of leech is instant)".into()];
    }
    let duration = output.num(&format!("{res}LeechDuration"));
    let clamped_speed_mod = raw_speed_mod.max(0.01);
    let mut out = vec![fmt("%.2fs ^8(base leech duration)", &[pob_data::global().misc_num("LeechBaseDuration").into()])];
    if clamped_speed_mod != 1.0 {
        let clamp_note = if raw_speed_mod < 0.01 { ", clamped at 99% slower" } else { "" };
        out.push(fmt("/ %.2f ^8(leech speed modifier%s)", &[clamped_speed_mod.into(), clamp_note.into()]));
    }
    out.push(fmt("= %.2fs", &[duration.into()]));
    out
}

/// `breakdown.leechAmount(res, leechData, enemyLeechResistance, enemyLevel)`: combines
/// the hands and applies the leech amount and enemy leech resistance modifiers.
pub(crate) fn leech_amount(output: &Output, res: &str, data: &LeechBreakdownData, enemy_leech_resistance: f64, enemy_level: f64) -> Vec<String> {
    let mut out = Vec::new();
    let instant_prop = output.num(&format!("{res}LeechInstantProportion"));
    let instant_amt = output.num(&format!("{res}LeechAmountInstant"));
    let total_amt = output.num(&format!("{res}LeechAmountTotal"));
    let over_time_amt = (total_amt - instant_amt).max(0.0);
    let has_instant = instant_prop > 0.0 && instant_amt > 0.0;
    let enemy_leech_res_mod = ((100.0 - enemy_leech_resistance) / 100.0).max(0.0);
    let resistance_link = || {
        ChainLink::with_args(
            "%.4f ^8(level %d enemy leech resistance: %.2f%%)",
            vec![enemy_leech_res_mod.into(), enemy_level.into(), enemy_leech_resistance.into()],
        )
    };

    if over_time_amt > 0.0 && data.hit_over_time_amount > 0.0 {
        let combined_rounded = round_half(data.hit_raw_amount);
        if data.is_dual_wield {
            dual_wield_lines(&mut out, data, combined_rounded);
            out.push(String::new());
        }
        let hit_label = if has_instant {
            Some("Over-Time Leech Amount:".to_string())
        } else if data.is_dual_wield {
            Some("Final Leech Amount:".to_string())
        } else {
            None
        };
        let base_label = if data.is_dual_wield { "combined base leech" } else { "effective base leech" };
        let hit_lines = multi_chain(&mut out, &Chain {
            label: hit_label,
            base: Some(ChainLink::with_args("%d ^8(%s)", vec![combined_rounded.into(), base_label.into()])),
            links: vec![ChainLink::new("%.2f ^8(leech amount modifier)", data.amount_mod), resistance_link()],
            no_total: true,
            ..Default::default()
        });
        if has_instant {
            if hit_lines > 0 {
                out.push(fmt("= %.1f", &[data.hit_over_time_scaled.into()]));
            }
            out.push(fmt("x %.2f ^8(non-instant portion)", &[(1.0 - instant_prop).into()]));
        }
        out.push(fmt("= %.1f", &[data.hit_over_time_amount.into()]));
    }

    if has_instant {
        if !out.is_empty() {
            out.push(String::new());
        }
        out.push("Instant Leech Amount (average instance):".into());
        out.push("^8(uses average instance, not strongest active instance)".into());
        let hit_instant_lines = multi_chain(&mut out, &Chain {
            base: Some(ChainLink::with_args("%d ^8(average base leech)", vec![round_half(data.avg_base_per_hit).into()])),
            links: vec![ChainLink::new("%.2f ^8(leech amount modifier)", data.amount_mod), resistance_link()],
            no_total: true,
            ..Default::default()
        });
        if instant_prop < 1.0 {
            if hit_instant_lines > 0 {
                out.push(fmt("= %.1f", &[(data.avg_base_per_hit * data.amount_mod * enemy_leech_res_mod).into()]));
            }
            out.push(fmt("x %.2f ^8(instant portion)", &[instant_prop.into()]));
        }
        out.push(fmt("= %.1f", &[data.hit_instant_per_hit.into()]));

        if over_time_amt > 0.0 {
            out.push(String::new());
            out.push("Total:".into());
            out.push(fmt("%.1f ^8(over-time)", &[over_time_amt.into()]));
            out.push(fmt("+ %.1f ^8(instant)", &[data.hit_instant_per_hit.into()]));
            out.push(fmt("= %.1f", &[total_amt.into()]));
        }
    }
    out
}

/// The "Combined Base Leech" lines of a dual wield attack.
fn dual_wield_lines(out: &mut Vec<String>, data: &LeechBreakdownData, combined_rounded: f64) {
    if data.combines_hits {
        out.push("Combined Base Leech (both weapons hit as one):".into());
        out.push(fmt("%d ^8(Main Hand)", &[round_half(data.mh_amount).into()]));
        out.push(fmt("+ %d ^8(Off Hand)", &[round_half(data.oh_amount).into()]));
        if data.combined_hit_capped {
            out.push(fmt("^8(combined hit scaled to %d damage cap)", &[pob_data::global().misc_num("LeechDmgCap").into()]));
        }
        out.push(fmt("= %d", &[combined_rounded.into()]));
    } else if data.alternating_non_overlap {
        let total_inst = data.mh_instances + data.oh_instances;
        let mh_share = if total_inst > 0.0 { data.mh_instances / total_inst * 100.0 } else { 50.0 };
        let oh_share = if total_inst > 0.0 { data.oh_instances / total_inst * 100.0 } else { 50.0 };
        out.push("Combined Base Leech (alternating, non-overlapping):".into());
        out.push(fmt("%d x %.1f%% ^8(Main Hand)", &[round_half(data.mh_amount).into(), mh_share.into()]));
        out.push(fmt("+ %d x %.1f%% ^8(Off Hand)", &[round_half(data.oh_amount).into(), oh_share.into()]));
        out.push(fmt("= %d", &[combined_rounded.into()]));
    } else {
        let (header, note) = if data.double_hits {
            ("Combined Base Leech (both weapons hit separately):", "expected strongest simultaneous hit")
        } else {
            ("Combined Base Leech (alternating weapons):", "strongest active instance applies")
        };
        out.push(header.into());
        out.push(fmt("%d ^8(Main Hand)", &[round_half(data.mh_amount).into()]));
        out.push(fmt("%d ^8(Off Hand)", &[round_half(data.oh_amount).into()]));
        out.push(fmt("= %d ^8(%s)", &[combined_rounded.into(), note.into()]));
    }
}

/// `breakdown.leechRate(res, hitRate, leechData)`: the leech recovery per second, or per
/// hit for skills that show average damage.
pub(crate) fn leech_rate(output: &Output, res: &str, hit_rate: f64, data: &LeechBreakdownData, show_average: bool) -> Vec<String> {
    let mut out = Vec::new();
    let num = |stat: &str| output.num(&format!("{res}{stat}"));
    let instant_amt = num("LeechAmountInstant");
    let instant_rate = num("LeechRateInstant");
    let over_time_rate = num("LeechRateOverTime");
    let total_rate = num("LeechRateTotal");
    let instant_prop = num("LeechInstantProportion");
    let duration = num("LeechDuration");
    let recovery_rate_mod = output.get(&format!("{res}RecoveryRateMod")).unwrap_or(1.0);
    let instant_pct = round_half(instant_prop * 100.0);

    if show_average {
        let per_hit = num("LeechAmountPerHit");
        let over_time_per_hit = (per_hit - instant_amt).max(0.0);
        if instant_amt > 0.0 {
            out.push("Instant Leech:".into());
            out.push(fmt("%.1f ^8(%d%% instant)", &[instant_amt.into(), instant_pct.into()]));
        }
        if over_time_per_hit > 0.0 {
            if instant_amt > 0.0 {
                out.push(String::new());
            }
            let divisor = if recovery_rate_mod > 0.0 { recovery_rate_mod } else { 1.0 };
            multi_chain(&mut out, &Chain {
                label: Some("Over-Time Leech:".into()),
                base: Some(ChainLink::new("%.1f ^8(over-time leech per hit)", over_time_per_hit / divisor)),
                links: vec![ChainLink::new("%.2f ^8(recovery rate modifier)", recovery_rate_mod)],
                total: Some(fmt("= %.1f", &[over_time_per_hit.into()])),
                ..Default::default()
            });
        }
        if instant_amt > 0.0 && over_time_per_hit > 0.0 {
            out.push(String::new());
            out.push("Total Leech per Hit:".into());
            out.push(fmt("%.1f ^8(instant)", &[instant_amt.into()]));
            out.push(fmt("+ %.1f ^8(over-time)", &[over_time_per_hit.into()]));
            out.push(fmt("= %.1f ^8per hit", &[per_hit.into()]));
        }
        return out;
    }

    if instant_rate > 0.0 {
        multi_chain(&mut out, &Chain {
            label: Some("Instant Leech Rate:".into()),
            base: Some(ChainLink::with_args(
                "%.1f ^8(instant leech per instance; %d%% instant)",
                vec![data.hit_instant_per_hit.into(), instant_pct.into()],
            )),
            links: vec![ChainLink::new("%.2f ^8(hits per second)", hit_rate)],
            total: Some(fmt("= %.1f ^8per second", &[instant_rate.into()])),
            ..Default::default()
        });
    }
    if over_time_rate > 0.0 {
        if instant_rate > 0.0 {
            out.push(String::new());
        }
        out.push("Over-Time Leech Rate:".into());
        out.push(fmt("%.1f ^8(active instance over-time amount)", &[data.hit_over_time_amount.into()]));
        out.push(fmt("/ %.2fs ^8(leech duration)", &[duration.into()]));
        let active_instances = data.over_time_instances;
        multi_chain(&mut out, &Chain {
            links: vec![
                ChainLink::new("%.2f ^8(recovery rate modifier)", recovery_rate_mod),
                ChainLink::with_args("%.2f ^8(uptime with %.2f active instances)", vec![active_instances.min(1.0).into(), active_instances.into()]),
            ],
            total: Some(fmt("= %.1f ^8per second", &[over_time_rate.into()])),
            ..Default::default()
        });
    }
    if instant_rate > 0.0 && over_time_rate > 0.0 {
        out.push(String::new());
        out.push("Total Leech Rate:".into());
        out.push(fmt("%.1f ^8(instant)", &[instant_rate.into()]));
        out.push(fmt("+ %.1f ^8(over-time)", &[over_time_rate.into()]));
        out.push(fmt("= %.1f ^8per second", &[total_rate.into()]));
    }
    out
}

/// `breakdown.leechGain(res, hitRate, leechBreakdown)`: the sidebar's leech + gain on hit
/// recovery; the leech breakdown itself when there is no gain on hit.
pub(crate) fn leech_gain(output: &Output, res: &str, hit_rate: f64, leech_breakdown: Option<Value>, show_average: bool) -> Option<Value> {
    let num = |stat: &str| output.num(&format!("{res}{stat}"));
    let mut out = Vec::new();
    if show_average {
        let leech_per_hit = num("LeechAmountPerHit");
        let on_hit = num("OnHit");
        if on_hit <= 0.0 {
            return leech_breakdown;
        }
        if leech_per_hit > 0.0 {
            out.push("Leech per Hit:".into());
            out.push(fmt("= %.1f", &[leech_per_hit.into()]));
            out.push(String::new());
        }
        out.push("Gain on Hit:".into());
        out.push(fmt("= %.1f", &[on_hit.into()]));
        if leech_per_hit > 0.0 {
            out.push(String::new());
            out.push("Total Recovery per Hit:".into());
            out.push(fmt("%.1f ^8(leech)", &[leech_per_hit.into()]));
            out.push(fmt("+ %.1f ^8(gain on hit)", &[on_hit.into()]));
            out.push(fmt("= %.1f ^8per hit", &[(leech_per_hit + on_hit).into()]));
        }
        return Some(Value::list(out));
    }
    let leech_rate = num("LeechRateTotal");
    let instant_rate = num("LeechRateInstant");
    let over_time_rate = num("LeechRateOverTime");
    let on_hit = num("OnHit");
    let on_hit_rate = num("OnHitRate");
    if on_hit_rate <= 0.0 {
        return leech_breakdown;
    }
    if leech_rate > 0.0 {
        out.push("Leech Rate:".into());
        if instant_rate > 0.0 && over_time_rate > 0.0 {
            out.push(fmt("%.1f ^8(instant leech)", &[instant_rate.into()]));
            out.push(fmt("+ %.1f ^8(over-time leech)", &[over_time_rate.into()]));
        }
        out.push(fmt("= %.1f ^8per second", &[leech_rate.into()]));
        out.push(String::new());
    }
    multi_chain(&mut out, &Chain {
        label: Some("Gain on Hit Rate:".into()),
        base: Some(ChainLink::new("%.1f ^8(gain per hit)", on_hit)),
        links: vec![ChainLink::new("%.2f ^8(hits per second)", hit_rate)],
        total: Some(fmt("= %.1f ^8per second", &[on_hit_rate.into()])),
        ..Default::default()
    });
    if leech_rate > 0.0 {
        out.push(String::new());
        out.push("Total Recovery on Hit:".into());
        out.push(fmt("%.1f ^8(leech)", &[leech_rate.into()]));
        out.push(fmt("+ %.1f ^8(gain on hit)", &[on_hit_rate.into()]));
        out.push(fmt("= %.1f ^8per second", &[(leech_rate + on_hit_rate).into()]));
    }
    Some(Value::list(out))
}

/// `colorCodes[dmgType:upper()] or colorCodes.NORMAL`.
fn dmg_type_color(dmg_type: &str) -> &'static str {
    match dmg_type {
        "Fire" => "^xB97123",
        "Cold" => "^x3F6DB3",
        "Lightning" => "^xADAA47",
        "Chaos" => "^xD02090",
        _ => "^xC8C8C8",
    }
}

/// `m_floor(x + 0.5)`.
fn round_half(x: f64) -> f64 {
    (x + 0.5).floor()
}
