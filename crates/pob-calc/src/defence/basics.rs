//! Hit, deflect and armour formulas from `Modules/CalcDefence.lua`.

use pob_core::common::round;

/// `calcs.hitChance(evasion, accuracy, uncapped)`.
pub fn hit_chance(evasion: f64, accuracy: f64, uncapped: bool) -> f64 {
    if accuracy < 0.0 {
        return 5.0;
    }
    let raw_chance = (accuracy * 1.25) / (accuracy + evasion * 0.3) * 100.0;
    if uncapped { round(raw_chance).max(5.0) } else { round(raw_chance).min(100.0).max(5.0) }
}

/// `calcs.monsterHitChance(evasion, accuracy)`.
pub fn monster_hit_chance(evasion: f64, accuracy: f64) -> f64 {
    if accuracy < 0.0 {
        return 5.0;
    }
    let raw_chance = (1.0 - (0.95 * evasion) / (evasion + 4.0 * accuracy)) * 100.0;
    round(raw_chance).min(100.0).max(5.0)
}

/// `calcs.deflectChance(deflection, accuracy)`.
pub fn deflect_chance(deflection: f64, accuracy: f64) -> f64 {
    if deflection < 1.0 {
        return 0.0;
    }
    let chance_to_not_deflect = accuracy / (accuracy + deflection * 0.12) * 150.0 - 50.0;
    (100.0 - round(chance_to_not_deflect)).min(pob_data::global().misc_num("DeflectionChanceCap")).max(0.0)
}

/// `calcs.armourReductionF(armour, raw)`: damage reduction from armour, unrounded.
pub fn armour_reduction_f(armour: f64, raw: f64) -> f64 {
    let ratio = pob_data::global().misc_num("ArmourRatio");
    if armour == 0.0 && raw == 0.0 {
        return 0.0;
    }
    if armour < 0.0 {
        let armour = -armour;
        return -(armour / (armour + raw * ratio) * 100.0);
    }
    armour / (armour + raw * ratio) * 100.0
}

/// `calcs.armourReduction(armour, raw)`.
pub fn armour_reduction(armour: f64, raw: f64) -> f64 {
    round(armour_reduction_f(armour, raw))
}
