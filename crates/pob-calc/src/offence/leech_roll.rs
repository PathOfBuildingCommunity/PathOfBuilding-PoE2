//! The expected leech roll helpers of `CalcOffence.lua`: `getEffectiveRoll`,
//! `calcEffectiveInstanceRoll`, `calcHandEffectiveLeech` and `calcPooledDualWieldLeech`.

use crate::model::Output;

/// `baseResourceList`.
pub(crate) const BASE_RESOURCES: [&str; 3] = ["Life", "Mana", "EnergyShield"];

/// `rollData` of `calcEffectiveInstanceRoll`: the crit and non-crit rolls behind the
/// effective amount.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct RollData {
    pub crit_effective: f64,
    pub non_crit_effective: f64,
    pub crit_roll_factor: f64,
    pub non_crit_roll_factor: f64,
    pub crit_instances: f64,
    pub non_crit_roll_instances: f64,
}

/// The results of `calcEffectiveInstanceRoll`; `roll_data` is `None` where the Lua
/// returns early without it.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct InstanceRoll {
    pub effective_amount: f64,
    pub active_instances: f64,
    pub crit_active_chance: f64,
    pub roll_data: Option<RollData>,
}

/// `getEffectiveRoll(rollMin, rollMax, numInstances, instanceCap)`: the expected roll
/// of the strongest of `num_instances` uniform rolls kept in `instance_cap` slots, and
/// its position in the range.
fn get_effective_roll(roll_min: f64, roll_max: f64, num_instances: f64, instance_cap: f64) -> (f64, f64) {
    if roll_max <= 0.0 || num_instances <= 0.0 || instance_cap <= 0.0 {
        return (0.0, 0.0);
    }
    if num_instances <= instance_cap {
        return ((roll_min + roll_max) / 2.0, 0.5);
    }
    let roll_factor = (num_instances - (instance_cap - 1.0) / 2.0) / (num_instances + 1.0);
    (roll_min + roll_factor * (roll_max - roll_min), roll_factor)
}

/// `calcEffectiveInstanceRoll(hitMin, hitMax, critMin, critMax, critChance, totalInstances, instanceCap)`.
#[allow(clippy::too_many_arguments)]
fn calc_effective_instance_roll(
    hit_min: f64,
    hit_max: f64,
    crit_min: f64,
    crit_max: f64,
    crit_chance: f64,
    total_instances: f64,
    instance_cap: f64,
) -> InstanceRoll {
    if total_instances <= 0.0 || instance_cap <= 0.0 {
        return InstanceRoll::default();
    }
    let crit_instances = if crit_max > 0.0 { total_instances * crit_chance } else { 0.0 };
    let non_crit_instances = if hit_max > 0.0 { total_instances * (1.0 - crit_chance) } else { 0.0 };
    let active_instances = crit_instances + non_crit_instances;
    if active_instances <= 0.0 {
        return InstanceRoll::default();
    }

    let (crit_active_chance, (crit_effective, crit_roll_factor), non_crit_roll_instances, (non_crit_effective, non_crit_roll_factor)) =
        if instance_cap == 1.0 {
            let crit_active_chance = 1.0 - (1.0 - crit_instances / active_instances).powf(active_instances.max(1.0));
            let non_crit_roll_instances = if hit_max > 0.0 { active_instances } else { 0.0 };
            (
                crit_active_chance,
                get_effective_roll(crit_min, crit_max, crit_instances, 1.0),
                non_crit_roll_instances,
                get_effective_roll(hit_min, hit_max, non_crit_roll_instances, 1.0),
            )
        } else {
            let filled_slots = active_instances.min(instance_cap);
            let crit_slots = crit_instances.min(filled_slots);
            let non_crit_slots = filled_slots - crit_slots;
            (
                crit_slots / filled_slots,
                get_effective_roll(crit_min, crit_max, crit_instances, crit_slots),
                non_crit_instances,
                get_effective_roll(hit_min, hit_max, non_crit_instances, non_crit_slots),
            )
        };
    InstanceRoll {
        effective_amount: crit_active_chance * crit_effective + (1.0 - crit_active_chance) * non_crit_effective,
        active_instances,
        crit_active_chance,
        roll_data: Some(RollData {
            crit_effective,
            non_crit_effective,
            crit_roll_factor,
            non_crit_roll_factor,
            crit_instances,
            non_crit_roll_instances,
        }),
    }
}

/// `calcHandEffectiveLeech(handOutput, res)`: the expected over-time leech amount of the
/// strongest active instance of one hand (or the skill), with its damage variance and
/// crit share.
pub(crate) fn calc_hand_effective_leech(hand_output: Option<&Output>, res: &str) -> InstanceRoll {
    let Some(out) = hand_output else {
        return InstanceRoll::default();
    };
    let duration = out.num(&format!("{res}LeechDuration"));
    let total_instances = out.num(&format!("{res}LeechInstances"));
    if duration <= 0.0 || total_instances <= 0.0 {
        return InstanceRoll::default();
    }
    calc_effective_instance_roll(
        out.num(&format!("{res}LeechAmountHitMin")),
        out.num(&format!("{res}LeechAmountHitMax")),
        out.num(&format!("{res}LeechAmountCritMin")),
        out.num(&format!("{res}LeechAmountCritMax")),
        out.num("CritChance") / 100.0,
        total_instances,
        1.0,
    )
}

/// `calcPooledDualWieldLeech(mhOutput, ohOutput, res, mhInstances, ohInstances)`: the
/// expected strongest roll of both hands' simultaneous hits, pooled into their averaged range.
pub(crate) fn calc_pooled_dual_wield_leech(main: &Output, off: &Output, res: &str, main_instances: f64, off_instances: f64) -> f64 {
    let average = |stat: &str| {
        let key = format!("{res}{stat}");
        (main.num(&key) + off.num(&key)) / 2.0
    };
    let pooled_instances = main_instances.max(1.0) + off_instances.max(1.0);
    calc_effective_instance_roll(
        average("LeechAmountHitMin"),
        average("LeechAmountHitMax"),
        average("LeechAmountCritMin"),
        average("LeechAmountCritMax"),
        (main.num("CritChance") + off.num("CritChance")) / 200.0,
        pooled_instances,
        1.0,
    )
    .effective_amount
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effective_roll_moves_toward_the_max_with_more_instances() {
        assert_eq!(get_effective_roll(10.0, 20.0, 0.5, 1.0), (15.0, 0.5));
        assert_eq!(get_effective_roll(10.0, 20.0, 3.0, 1.0), (17.5, 0.75));
        assert_eq!(get_effective_roll(10.0, 0.0, 3.0, 1.0), (0.0, 0.0));
    }

    #[test]
    fn crit_share_uses_the_chance_of_at_least_one_crit() {
        let roll = calc_effective_instance_roll(10.0, 10.0, 20.0, 20.0, 0.5, 2.0, 1.0);
        assert_eq!(roll.active_instances, 2.0);
        assert!((roll.crit_active_chance - 0.75).abs() < 1e-12);
        assert!((roll.effective_amount - 17.5).abs() < 1e-12);
    }
}
