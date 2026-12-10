//! Stat weights: `data.powerStatList`, `GetFromOutput` and the weighting arithmetic of
//! `TradeQueryGenerator.WeightedRatioOutputs` and `TradeQuery` (`ReduceOutput`,
//! `ComputeStatDetails`, `GetResultScorePercent`).

use std::collections::BTreeMap;

use pob_calc::model::Output;
use pob_core::{Table, Value};

/// A stat the searches weigh (an entry of `statSortSelectionList`).
#[derive(Clone, Debug, PartialEq)]
pub struct StatWeight {
    pub label: String,
    pub stat: String,
    pub weight_mult: f64,
    /// The power stat's `transform`, which for item stats is always a negation: lower is
    /// better.
    pub negate: bool,
}

impl StatWeight {
    fn transform(&self, value: f64) -> f64 {
        if self.negate { -value } else { value }
    }
}

/// An entry of `data.powerStatList` usable for item weights.
#[derive(Clone, Debug)]
pub struct PowerStat {
    pub label: String,
    pub stat: String,
    pub negate: bool,
}

/// `data.powerStatList` without `ignoreForItems` entries and the Name sort.
pub fn power_stats() -> Vec<PowerStat> {
    let list = pob_data::global().constant("powerStatList");
    let Some(list) = list.as_table() else { return Vec::new() };
    list.seq
        .iter()
        .filter(|e| !e.get("ignoreForItems").truthy() && e.get("label").as_str() != Some("Name"))
        .filter_map(|e| {
            Some(PowerStat {
                label: e.get("label").as_str()?.to_string(),
                stat: e.get("stat").as_str()?.to_string(),
                negate: e.get("hasTransform").truthy(),
            })
        })
        .collect()
}

/// A weight for `stat` with the power stat's label and transform.
pub fn weight_for(stat: &str, weight_mult: f64) -> Option<StatWeight> {
    let p = power_stats().into_iter().find(|p| p.stat == stat)?;
    Some(StatWeight { label: p.label, stat: p.stat, weight_mult, negate: p.negate })
}

/// `initStatSortSelectionList`.
pub fn default_weights() -> Vec<StatWeight> {
    vec![
        StatWeight { label: "Full DPS".into(), stat: "FullDPS".into(), weight_mult: 1.0, negate: false },
        StatWeight { label: "Effective Hit Pool".into(), stat: "TotalEHP".into(), weight_mult: 0.5, negate: false },
    ]
}

/// `isSameAsDefaultList`.
pub fn is_default_list(list: &[StatWeight]) -> bool {
    list.len() == 2 && list[0].stat == "FullDPS" && list[0].weight_mult == 1.0 && list[1].stat == "TotalEHP" && list[1].weight_mult == 0.5
}

/// The numeric values of a calculation output and of its `Minion` output.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stats {
    pub values: BTreeMap<String, f64>,
    pub minion: Option<BTreeMap<String, f64>>,
}

impl Stats {
    pub fn from_output(output: &Output) -> Self {
        let numbers = |o: &Output| o.values().filter_map(|(k, v)| Some((k.clone(), v.as_num()?))).collect();
        let minion = output.child("Minion").map(|m| numbers(&m.borrow()));
        Self { values: numbers(output), minion }
    }

    /// An output snapshot, with `Minion` as a sub-table.
    pub fn from_table(table: &Table) -> Self {
        let numbers = |t: &Table| t.map.iter().filter_map(|(k, v)| Some((k.clone(), v.as_num()?))).collect();
        let minion = table.get("Minion").and_then(Value::as_table).map(numbers);
        Self { values: numbers(table), minion }
    }

    pub fn get(&self, key: &str) -> Option<f64> {
        self.values.get(key).copied()
    }

    fn num(&self, key: &str) -> f64 {
        self.get(key).unwrap_or(0.0)
    }

    fn minion_num(&self, key: &str) -> f64 {
        self.minion.as_ref().and_then(|m| m.get(key)).copied().unwrap_or(0.0)
    }
}

/// `data.powerStatList.GetFromOutput(output, statTable, skipTransform)`.
pub fn get_from_output(output: &Stats, stat: &StatWeight, skip_transform: bool) -> f64 {
    let value = raw_stat(output, &stat.stat);
    if skip_transform { value } else { stat.transform(value) }
}

fn raw_stat(output: &Stats, stat: &str) -> f64 {
    if stat == "FullDPS" {
        if let Some(v) = output.get(stat) {
            return v;
        }
        return output.num("CombinedDPS") + output.minion_num("CombinedDPS");
    }
    if let Some(minion_stat) = stat.strip_prefix("Minion").filter(|s| !s.is_empty()) {
        return output.minion_num(minion_stat);
    }
    if stat == "AverageDamage" || stat == "TotalDot" || stat.contains("DPS") {
        return output.num(stat) + output.minion_num(stat);
    }
    output.num(stat)
}

fn plain(stat: &str) -> StatWeight {
    StatWeight { label: String::new(), stat: stat.into(), weight_mult: 0.0, negate: false }
}

const FULL_DPS_FALLBACK: [&str; 3] = ["TotalDPS", "TotalDotDPS", "CombinedDPS"];

/// `TradeQueryGenerator.WeightedRatioOutputs`.
pub fn weighted_ratio_outputs(base: &Stats, new: &Stats, weights: &[StatWeight]) -> f64 {
    let max_increase = max_stat_increase();
    let ratio_sums = |stats: &[StatWeight]| {
        let base_sum: f64 = stats.iter().map(|s| get_from_output(base, s, true)).sum();
        let new_sum: f64 = stats.iter().map(|s| get_from_output(new, s, true)).sum();
        if base_sum == f64::INFINITY {
            0.0
        } else if new_sum == f64::INFINITY {
            max_increase
        } else {
            (new_sum / if base_sum != 0.0 { base_sum } else { 1.0 }).min(max_increase)
        }
    };
    let mut mean = 0.0;
    for weight in weights {
        let mut ratio = if weight.stat == "FullDPS" && !(base.get("FullDPS").is_some() && new.get("FullDPS").is_some()) {
            ratio_sums(&FULL_DPS_FALLBACK.map(plain))
        } else {
            ratio_sums(std::slice::from_ref(weight))
        };
        ratio = weight.transform(ratio);
        mean += ratio * weight.weight_mult;
    }
    mean
}

/// `data.misc.maxStatIncrease`.
pub fn max_stat_increase() -> f64 {
    pob_data::global().misc_num("maxStatIncrease")
}

/// `TradeQuery:ReduceOutput`: only the weighted values, with player and minion damage
/// already combined.
pub fn reduce_output(output: &Stats, weights: &[StatWeight]) -> Stats {
    let mut small = Stats::default();
    for weight in weights {
        small.values.insert(weight.stat.clone(), get_from_output(output, weight, false));
        if weight.stat == "FullDPS" && output.get("FullDPS").is_none() {
            for stat in FULL_DPS_FALLBACK {
                small.values.insert(stat.into(), get_from_output(output, &plain(stat), false));
            }
        }
    }
    small
}

/// A row of a result's score breakdown.
#[derive(Clone, Debug, PartialEq)]
pub struct StatDetail {
    pub label: String,
    pub stat: String,
    pub percent_change: f64,
    pub weight_mult: f64,
}

/// `TradeQuery:ComputeStatDetails`.
pub fn compute_stat_details(base: &Stats, new: &Stats, weights: &[StatWeight]) -> Vec<StatDetail> {
    weights
        .iter()
        .map(|weight| {
            let ratio = stat_ratio(base, new, weight);
            let percent_change = if weight.negate { (weight.transform(ratio) - weight.transform(1.0)) * 100.0 } else { (ratio - 1.0) * 100.0 };
            StatDetail { label: weight.label.clone(), stat: weight.stat.clone(), percent_change, weight_mult: weight.weight_mult }
        })
        .collect()
}

/// `getTradeStatRatio`.
fn stat_ratio(base: &Stats, new: &Stats, weight: &StatWeight) -> f64 {
    let max_increase = max_stat_increase();
    let fallback = weight.stat == "FullDPS" && !(base.get("FullDPS").is_some() && new.get("FullDPS").is_some());
    let value = |o: &Stats| {
        if fallback { FULL_DPS_FALLBACK.iter().map(|s| get_from_output(o, &plain(s), true)).sum() } else { get_from_output(o, weight, true) }
    };
    let (base_stat, new_stat) = (value(base), value(new));
    if base_stat == f64::INFINITY {
        return if new_stat == f64::INFINITY { 1.0 } else { 0.0 };
    }
    if new_stat == f64::INFINITY {
        return max_increase;
    }
    if base_stat == 0.0 {
        if new_stat == 0.0 {
            return 1.0;
        }
        return if new_stat > 0.0 { max_increase } else { 0.0 };
    }
    (new_stat / base_stat).min(max_increase)
}

/// `TradeQuery:GetResultScorePercent`: the weighted mean of the percentage changes.
pub fn result_score_percent(details: &[StatDetail]) -> Option<f64> {
    let total: f64 = details.iter().map(|d| d.weight_mult).sum();
    let score: f64 = details.iter().map(|d| d.percent_change * d.weight_mult).sum();
    (total > 0.0).then(|| score / total)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stats(values: &[(&str, f64)], minion: Option<&[(&str, f64)]>) -> Stats {
        let map = |v: &[(&str, f64)]| v.iter().map(|(k, v)| (k.to_string(), *v)).collect();
        Stats { values: map(values), minion: minion.map(map) }
    }

    fn weight(stat: &str, mult: f64) -> StatWeight {
        StatWeight { label: stat.into(), stat: stat.into(), weight_mult: mult, negate: false }
    }

    // The WeightedRatioOutputs cases of spec/System/TestTradeQueryGenerator_spec.lua; the
    // maximum increase there is raised to 1000, here it is the data's 2.
    #[test]
    fn weighted_ratio_infinite_base() {
        let r = weighted_ratio_outputs(&stats(&[("TotalDPS", f64::INFINITY)], None), &stats(&[("TotalDPS", 100.0)], None), &[weight("TotalDPS", 1.0)]);
        assert_eq!(r, 0.0);
    }

    #[test]
    fn weighted_ratio_zero_base_is_capped() {
        let r = weighted_ratio_outputs(&stats(&[("TotalDPS", 0.0)], None), &stats(&[("TotalDPS", 100.0)], None), &[weight("TotalDPS", 1.0)]);
        assert_eq!(r, max_stat_increase());
    }

    #[test]
    fn weighted_ratio_minion_stat() {
        let base = stats(&[("Life", 10.0)], Some(&[("Life", 100.0)]));
        let new = stats(&[("Life", 10.0)], Some(&[("Life", 150.0)]));
        assert_eq!(weighted_ratio_outputs(&base, &new, &[weight("MinionLife", 1.0)]), 1.5);
        // Non-minion stats read the player even when the minion has the stat.
        let new = stats(&[("Life", 15.0)], Some(&[("Life", 1000.0)]));
        assert_eq!(weighted_ratio_outputs(&base, &new, &[weight("Life", 1.0)]), 1.5);
    }

    #[test]
    fn weighted_ratio_lower_is_better() {
        let w = StatWeight { negate: true, ..weight("MaxHit", 1.0) };
        let r = weighted_ratio_outputs(&stats(&[("MaxHit", 100.0)], None), &stats(&[("MaxHit", 10.0)], None), &[w]);
        assert!((r + 0.1).abs() < 1e-4);
    }

    #[test]
    fn weighted_ratio_full_dps() {
        let base = stats(&[("FullDPS", 100.0)], Some(&[("FullDPS", 100.0)]));
        let new = stats(&[("FullDPS", 150.0)], Some(&[("FullDPS", 1000.0)]));
        assert_eq!(weighted_ratio_outputs(&base, &new, &[weight("FullDPS", 1.0)]), 1.5);
        // Without FullDPS the player and minion DPS are summed once.
        let base = stats(&[], Some(&[("TotalDPS", 10.0), ("TotalDotDPS", 0.0), ("CombinedDPS", 10.0)]));
        let new = stats(&[], Some(&[("TotalDPS", 15.0), ("TotalDotDPS", 0.0), ("CombinedDPS", 15.0)]));
        assert_eq!(weighted_ratio_outputs(&base, &new, &[weight("FullDPS", 1.0)]), 1.5);
    }

    #[test]
    fn weighted_ratio_player_stat_with_minion_output() {
        let base = stats(&[("Spirit", 100.0)], Some(&[("AverageDamage", 100.0)]));
        let new = stats(&[("Spirit", 120.0)], Some(&[("AverageDamage", 100.0)]));
        assert_eq!(weighted_ratio_outputs(&base, &new, &[weight("Spirit", 1.0)]), 1.2);
    }

    #[test]
    fn light_radius_is_a_player_stat() {
        let list = power_stats();
        assert!(list.iter().any(|p| p.stat == "LightRadiusMod"));
        assert!(!list.iter().any(|p| p.stat == "MinionLightRadiusMod"));
        let r = weighted_ratio_outputs(&stats(&[("LightRadiusMod", 1.0)], None), &stats(&[("LightRadiusMod", 1.25)], None), &[weight("LightRadiusMod", 1.0)]);
        assert_eq!(r, 1.25);
    }

    // spec/System/TestTradeQuery_spec.lua
    #[test]
    fn reduce_output_combines_minion_damage() {
        let out = stats(&[("AverageDamage", 10.0), ("Life", 100.0)], Some(&[("AverageDamage", 250.0), ("Life", 200.0)]));
        let small = reduce_output(&out, &[weight("AverageDamage", 1.0)]);
        assert_eq!(small.get("AverageDamage"), Some(260.0));
        assert_eq!(small.get("Life"), None);
    }

    #[test]
    fn reduce_output_keeps_full_dps_fallback() {
        let weights = [weight("FullDPS", 1.0)];
        let base = stats(&[("CombinedDPS", 100.0), ("TotalDPS", 100.0), ("TotalDotDPS", 0.0)], None);
        let reduced = reduce_output(&stats(&[("CombinedDPS", 120.0), ("TotalDPS", 120.0), ("TotalDotDPS", 0.0)], None), &weights);
        assert_eq!(weighted_ratio_outputs(&base, &reduced, &weights), 1.2);
    }

    #[test]
    fn stat_details() {
        let full = [weight("FullDPS", 1.0)];
        let d = compute_stat_details(
            &stats(&[("CombinedDPS", 100.0), ("TotalDPS", 100.0), ("TotalDotDPS", 0.0)], None),
            &stats(&[("CombinedDPS", 100.0), ("TotalDPS", 200.0), ("TotalDotDPS", 0.0)], None),
            &full,
        );
        assert_eq!(d[0].percent_change, 50.0);

        let taken = [StatWeight { negate: true, ..weight("PhysicalTakenHit", 1.0) }];
        let d = compute_stat_details(&stats(&[("PhysicalTakenHit", 100.0)], None), &stats(&[("PhysicalTakenHit", 80.0)], None), &taken);
        assert!((d[0].percent_change - 20.0).abs() < 1e-4);

        let max = max_stat_increase();
        let life = [weight("Life", 1.0)];
        let d = compute_stat_details(&stats(&[("Life", 1.0)], None), &stats(&[("Life", max + 1.0)], None), &life);
        assert_eq!(d[0].percent_change, (max - 1.0) * 100.0);

        let block = [weight("BlockChance", 1.0)];
        let zero = stats(&[("BlockChance", 0.0)], None);
        assert_eq!(compute_stat_details(&zero, &zero, &block)[0].percent_change, 0.0);
        let d = compute_stat_details(&zero, &stats(&[("BlockChance", 0.5)], None), &block);
        assert_eq!(d[0].percent_change, (max - 1.0) * 100.0);
    }

    #[test]
    fn score_percent_is_weighted_mean() {
        let detail = |p: f64, w: f64| StatDetail { label: String::new(), stat: String::new(), percent_change: p, weight_mult: w };
        let r = result_score_percent(&[detail(10.0, 1.0), detail(-10.0, 0.5)]).unwrap();
        assert!((r - 10.0 / 3.0).abs() < 1e-4);
        assert_eq!(result_score_percent(&[]), None);
    }
}
