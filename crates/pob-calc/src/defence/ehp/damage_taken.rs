//! `calcs.applyDmgTakenConversion`, `damageMitigationMultiplierForType` and
//! `calcs.takenHitFromDamage`.

use pob_core::ModType;
use pob_core::common::round;

use super::{DMG_TYPES, is_elemental};
use crate::breakdown::fmt;
use crate::defence::armour_reduction_f;
use crate::model::{ActorRef, Output, SkillRef};
use crate::mod_store::ModStore;

/// A damage table keyed by damage type (`DMG_TYPES` order); `None` is a nil entry.
pub type DamageParts = [Option<f64>; 5];

/// `calcs.applyDmgTakenConversion(activeSkill, output, breakdown, sourceType, baseDmg)`:
/// the breakdown lines (built when `breakdown` is set) and the total damage taken by
/// the actor from `base_dmg` of `source_type` damage dealt to itself.
pub fn apply_dmg_taken_conversion(skill: &SkillRef, output: &Output, breakdown: bool, source_type: &str, base_dmg: f64) -> (Vec<String>, f64) {
    let list = skill.skill_mod_list();
    let mut damage_breakdown = Vec::new();
    let mut total_damage_taken = 0.0;
    let mut shift_table = [0.0; 5];
    let mut total_taken_as = 0.0;
    for (i, damage_type) in DMG_TYPES.iter().enumerate() {
        let taken_as = format!("{source_type}DamageTakenAs{damage_type}");
        let from_hits = format!("{source_type}DamageFromHitsTakenAs{damage_type}");
        let elemental = format!("ElementalDamageTakenAs{damage_type}");
        let elemental_hits = format!("ElementalDamageFromHitsTakenAs{damage_type}");
        let mut names = vec![taken_as.as_str(), from_hits.as_str()];
        if is_elemental(source_type) {
            names.extend([elemental.as_str(), elemental_hits.as_str()]);
        }
        shift_table[i] = list.sum(ModType::Base, None, &names);
        total_taken_as += shift_table[i];
    }
    for (i, damage_type) in DMG_TYPES.iter().enumerate() {
        let damage_taken_as = if *damage_type == source_type { (1.0 - total_taken_as / 100.0).max(0.0) } else { shift_table[i] / 100.0 };
        if damage_taken_as == 0.0 {
            continue;
        }
        let damage = base_dmg * damage_taken_as;
        let taken = format!("{damage_type}DamageTaken");
        let taken_when_hit = format!("{damage_type}DamageTakenWhenHit");
        let mut base_taken_inc = list.sum(ModType::Inc, None, &["DamageTaken", &taken, "DamageTakenWhenHit", &taken_when_hit]);
        let mut base_taken_more = list.more(None, &["DamageTaken", &taken, "DamageTakenWhenHit", &taken_when_hit]);
        if is_elemental(damage_type) {
            base_taken_inc += list.sum(ModType::Inc, None, &["ElementalDamageTaken", "ElementalDamageTakenWhenHit"]);
            base_taken_more *= list.more(None, &["ElementalDamageTaken", "ElementalDamageTakenWhenHit"]);
        }
        let damage_taken_mods = ((1.0 + base_taken_inc / 100.0) * base_taken_more).max(0.0);
        let reduction = if list.flag(None, &[&format!("SelfIgnoreBase{damage_type}DamageReduction")]) {
            0.0
        } else {
            output
                .get(&format!("Base{damage_type}DamageReductionWhenHit"))
                .or_else(|| output.get(&format!("Base{damage_type}DamageReduction")))
                .unwrap_or(0.0)
        };
        let resist = if list.flag(None, &[&format!("SelfIgnore{damage_type}Resistance")]) {
            0.0
        } else {
            output.get(&format!("{damage_type}ResistWhenHit")).or_else(|| output.get(&format!("{damage_type}Resist"))).unwrap_or(0.0)
        };
        let reduction_max = output.num(&format!("{damage_type}DamageReductionMax"));
        let mut armour_reduct = 0.0;
        let res_mult = 1.0 - resist / 100.0;
        let percent_applies = |defence: &str| {
            if list.flag(None, &[&format!("{defence}DoesNotApplyTo{damage_type}DamageTaken")]) {
                0.0
            } else {
                list.sum(ModType::Base, None, &[&format!("{defence}AppliesTo{damage_type}DamageTaken")])
            }
        };
        let percent_of_armour_applies = percent_applies("Armour");
        let percent_of_evasion_applies = percent_applies("Evasion");
        let percent_of_energy_shield_applies = percent_applies("EnergyShield");
        if percent_of_armour_applies > 0.0 || percent_of_evasion_applies > 0.0 || percent_of_energy_shield_applies > 0.0 {
            let eff_armour_from_armour = (output.num("Armour") * percent_of_armour_applies / 100.0) * (1.0 + output.num("ArmourDefense"));
            let eff_armour_from_evasion = output.num("Evasion") * percent_of_evasion_applies / 100.0;
            let eff_armour_from_energy_shield = output.num("EnergyShield") * percent_of_energy_shield_applies / 100.0;
            let eff_armour = eff_armour_from_armour + eff_armour_from_evasion + eff_armour_from_energy_shield;
            armour_reduct = round(if eff_armour != 0.0 && damage != 0.0 { armour_reduction_f(eff_armour, damage) } else { 0.0 });
            armour_reduct = reduction_max.min(armour_reduct);
        }
        let reduct_mult = (1.0 - reduction_max.min(armour_reduct + reduction).max(0.0) / 100.0) * damage_taken_mods;
        let combined_mult = res_mult * reduct_mult;
        let final_damage = damage * combined_mult;
        total_damage_taken += final_damage;

        if breakdown {
            damage_breakdown.push(format!("{damage_type} Damage Taken"));
            if damage_taken_as != 1.0 {
                damage_breakdown.push(fmt(
                    "^8=^7 %d^8 (Base Damage)^7 * %.2f^8 (Damage taken as %s)",
                    &[base_dmg.into(), damage_taken_as.into(), (*damage_type).into()],
                ));
            }
            if combined_mult != 1.0 {
                damage_breakdown.push(fmt(
                    "^8=^7 %d^8 (%s Damage)^7 * %.4f^8 (Damage taken multi)",
                    &[damage.into(), (*damage_type).into(), combined_mult.into()],
                ));
            }
            damage_breakdown.push(fmt("^8=^7 %d^8 (%s Damage taken)", &[final_damage.into(), (*damage_type).into()]));
            damage_breakdown.push(String::new());
        }
    }
    (damage_breakdown, total_damage_taken)
}

/// `damageMitigationMultiplierForType(output, modDB, damageType, damage, type)`.
fn damage_mitigation_multiplier_for_type(output: &Output, mod_db: &ModStore, damage_type: &str, damage: f64, ty: &str) -> f64 {
    let effective_applied_armour = output.num(&format!("{ty}EffectiveAppliedArmour"));
    let armour_dr_percent = armour_reduction_f(effective_applied_armour, damage);
    let flat_dr_percent = if mod_db.flag(None, &[&format!("SelfIgnoreBase{ty}DamageReduction")]) {
        0.0
    } else {
        output.get(&format!("Base{ty}DamageReductionWhenHit")).or_else(|| output.get(&format!("Base{ty}DamageReduction"))).unwrap_or(0.0)
    };
    let reduction_max = output.num(&format!("{damage_type}DamageReductionMax"));
    let total_dr_percent = reduction_max.min(armour_dr_percent + flat_dr_percent);
    let enemy_overwhelm_percent =
        if mod_db.flag(None, &[&format!("SelfIgnore{ty}DamageReduction")]) { 0.0 } else { output.num(&format!("{ty}EnemyOverwhelm")) };
    let total_dr_multi = 1.0 - reduction_max.min(total_dr_percent - enemy_overwhelm_percent).max(0.0) / 100.0;
    let total_resist_mult = output.num(&format!("{ty}ResistTakenHitMulti"));
    total_resist_mult * total_dr_multi
}

/// `calcs.takenHitFromDamage(rawDamage, damageType, actor)`: the damage taken from a raw
/// hit of `damage_type` after conversion and mitigation, and its parts by taken type.
///
/// The Lua iterates the shift table with `pairs`; the parts are summed here in
/// `DMG_TYPES` order.
pub fn taken_hit_from_damage(raw_damage: f64, damage_type: &str, actor: &ActorRef) -> (f64, DamageParts) {
    let output = actor.output();
    let output = output.borrow();
    let mod_db = actor.mod_db();
    let from = DMG_TYPES.iter().position(|t| *t == damage_type).expect("unknown damage type");
    let shift = actor.damage_shift_table.borrow()[from];
    let mut received_damage_sum = 0.0;
    let mut damages: DamageParts = [None; 5];
    for (i, converted_type) in DMG_TYPES.iter().enumerate() {
        let convert_percent = shift[i];
        let taken_flat = output.num(&format!("{converted_type}takenFlat"));
        if !(convert_percent > 0.0 || taken_flat != 0.0) {
            continue;
        }
        let converted_damage = raw_damage * convert_percent / 100.0;
        let vaal_arctic = (-mod_db.sum(ModType::More, None, &["VaalArcticArmourMitigation"]) / 100.0).min(1.0);
        let mitigation = damage_mitigation_multiplier_for_type(&output, &mod_db, damage_type, converted_damage, converted_type);
        let after_reduction = output.num(&format!("{converted_type}AfterReductionTakenHitMulti"));
        let reduced_damage = round((converted_damage * mitigation + taken_flat).max(0.0) * after_reduction) * (1.0 - vaal_arctic);
        received_damage_sum += reduced_damage;
        damages[i] = (reduced_damage > 0.0 || convert_percent > 0.0).then_some(reduced_damage);
    }
    (received_damage_sum, damages)
}
