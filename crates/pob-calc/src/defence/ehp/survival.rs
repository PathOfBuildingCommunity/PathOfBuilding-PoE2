//! The survival sections of `calcs.buildDefenceEstimations`: hits to die, EHP, survival
//! time, recoup, life loss over time, net recovery and PvP damage.

use pob_core::ModType;

use super::pools::{DamageIn, number_of_hits_to_die};
use super::{Ctx, DMG_TYPES, is_elemental};
use crate::breakdown::fmt;

/// Number of hits to die, mitigated hits, chance to not be hit, EHP and survival time.
pub(super) fn hits_and_ehp(ctx: &Ctx) {
    let o = &ctx.out;
    let category = ctx.category.as_str();
    let data = pob_data::global();
    {
        let mut damage_in = DamageIn::new(DMG_TYPES.map(|t| o.num(&format!("{t}TakenHit"))));
        damage_in.limit_ehp_speedup = o.num("preventedLifeLossTotal") > 0.0;
        let hits = number_of_hits_to_die(o, ctx.actor, &mut damage_in);
        o.set("NumberOfDamagingHits", hits);
    }

    {
        let mut damage_in = DamageIn::new([0.0; 5]);
        let mut block_chance = o.num("EffectiveBlockChance") / 100.0;
        if category != "Melee" && category != "Untyped" {
            block_chance = o.num(&format!("Effective{category}BlockChance")) / 100.0;
        }
        let block_effect = 1.0 - block_chance * o.num("BlockEffect") / 100.0;
        let mut suppress_chance = 0.0;
        let mut suppression_effect = 1.0;
        let mut extra_avoid_chance = 0.0;
        let mut average_avoid_chance = 0.0;
        let gain_on_block = !ctx.config_flag("DisableEHPGainOnBlock");
        if gain_on_block {
            damage_in.life_when_hit = o.num("LifeOnBlock") * block_chance;
            damage_in.mana_when_hit = o.num("ManaOnBlock") * block_chance;
            damage_in.energy_shield_when_hit = o.num("EnergyShieldOnBlock") * block_chance;
            damage_in.ward_when_hit = o.num("WardOnBlock") * block_chance;
            if category == "Spell" || category == "SpellProjectile" {
                damage_in.energy_shield_when_hit += o.num("EnergyShieldOnSpellBlock") * block_chance;
            } else if category == "Average" {
                damage_in.energy_shield_when_hit += o.num("EnergyShieldOnSpellBlock") / 2.0 * block_chance;
            }
        }
        if matches!(category, "Spell" | "SpellProjectile" | "Average") {
            suppress_chance = o.num("EffectiveSpellSuppressionChance") / 100.0;
        }
        // Full suppression is already part of the damage reduction.
        if suppress_chance < 1.0 {
            if category == "Average" {
                suppress_chance /= 2.0;
            }
            damage_in.energy_shield_when_hit += o.num("EnergyShieldOnSuppress") * suppress_chance;
            damage_in.life_when_hit += o.num("LifeOnSuppress") * suppress_chance;
            suppression_effect = 1.0 - suppress_chance * o.num("SpellSuppressionEffect") / 100.0;
        } else {
            let portion = if category == "Average" { 0.5 } else { 1.0 };
            damage_in.energy_shield_when_hit += o.num("EnergyShieldOnSuppress") * portion;
            damage_in.life_when_hit += o.num("LifeOnSuppress") * portion;
        }
        let deflect_chance = o.num("DeflectChance");
        let effective_deflect_multi = if deflect_chance < 100.0 { 1.0 - deflect_chance * o.num("DeflectEffect") / 10000.0 } else { 1.0 };
        if category == "Projectile" || category == "SpellProjectile" {
            extra_avoid_chance += o.num("AvoidProjectilesChance");
        } else if category == "Average" {
            extra_avoid_chance += o.num("AvoidProjectilesChance") / 2.0;
        }
        if gain_on_block {
            if damage_in.life_when_hit != 0.0
                || damage_in.mana_when_hit != 0.0
                || damage_in.energy_shield_when_hit != 0.0
                || damage_in.ward_when_hit != 0.0
            {
                damage_in.gain_when_hit = true;
            }
        } else {
            damage_in.life_when_hit = 0.0;
            damage_in.mana_when_hit = 0.0;
            damage_in.energy_shield_when_hit = 0.0;
            damage_in.ward_when_hit = 0.0;
        }
        // The Lua also stores a reduced `DamageIn[type.."EnergyShieldBypass"]` for
        // `BlockedDamageDoesntBypassES`, but nothing reads it.
        let specific_type_avoidance = o.flag("specificTypeAvoidance");
        let worst_of = ctx.worst_of();
        for (i, damage_type) in DMG_TYPES.iter().enumerate() {
            let mut avoid_chance = 0.0;
            if specific_type_avoidance {
                avoid_chance = (o.num(&format!("Avoid{damage_type}DamageChance")) + extra_avoid_chance).min(data.misc_num("AvoidChanceCap"));
                if worst_of > 1.0 {
                    avoid_chance = avoid_chance / 100.0 * avoid_chance;
                    if worst_of == 4.0 {
                        avoid_chance = avoid_chance / 100.0 * avoid_chance;
                    }
                }
                average_avoid_chance += avoid_chance;
            }
            damage_in.damage[i] =
                o.num(&format!("{damage_type}TakenHit")) * (block_effect * suppression_effect * effective_deflect_multi * (1.0 - avoid_chance / 100.0));
        }
        if o.num("anyRecoup") > 0.0 {
            damage_in.track_recoupable = true;
            for damage_type in DMG_TYPES {
                o.set(&format!("{damage_type}RecoupableDamageTaken"), 0.0);
            }
        }
        if o.num("preventedLifeLossTotal") > 0.0 {
            damage_in.track_life_loss_over_time = true;
            o.set("LifeLossLostOverTime", 0.0);
            o.set("LifeBelowHalfLossLostOverTime", 0.0);
        }
        damage_in.limit_ehp_speedup = damage_in.track_recoupable || damage_in.track_life_loss_over_time || damage_in.gain_when_hit;
        average_avoid_chance /= 5.0;
        let configured_damage_chance = 100.0 * (block_effect * suppression_effect * effective_deflect_multi * (1.0 - average_avoid_chance / 100.0));
        o.set("ConfiguredDamageChance", configured_damage_chance);
        let mitigated = if configured_damage_chance != 100.0
            || damage_in.track_recoupable
            || damage_in.track_life_loss_over_time
            || damage_in.gain_when_hit
        {
            number_of_hits_to_die(o, ctx.actor, &mut damage_in)
        } else {
            o.num("NumberOfDamagingHits")
        };
        o.set("NumberOfMitigatedDamagingHits", mitigated);
        if ctx.bd.is_some() {
            let mut lines = vec![fmt("%.2f ^8(chance for block to fail)", &[(1.0 - block_chance).into()])];
            if o.flag("ShowBlockEffect") {
                lines.push(fmt("x %.2f ^8(block effect)", &[(o.num("BlockEffect") / 100.0).into()]));
            }
            if suppression_effect != 1.0 {
                lines.push(fmt("x %.3f ^8(suppression effect)", &[suppression_effect.into()]));
            }
            if effective_deflect_multi != 1.0 {
                lines.push(fmt("x %.3f ^8(deflect effect)", &[effective_deflect_multi.into()]));
            }
            if average_avoid_chance > 0.0 {
                lines.push(fmt("x %.2f ^8(chance for avoidance to fail)", &[(1.0 - average_avoid_chance / 100.0).into()]));
            }
            lines.push(fmt(
                "= %.1f%% ^8(of damage taken from a%s hit)",
                &[configured_damage_chance.into(), format!("{}{category}", article(category)).into()],
            ));
            ctx.bd_lines("ConfiguredDamageChance", lines);
        }
    }

    let total_hits = o.num("NumberOfMitigatedDamagingHits") / (1.0 - o.num("ConfiguredNotHitChance") / 100.0);
    o.set("TotalNumberOfHits", total_hits);
    if ctx.bd.is_some() {
        not_hit_breakdown(ctx);
    }

    let total_ehp = total_hits * o.num("totalEnemyDamageIn");
    o.set("TotalEHP", total_ehp);
    ctx.bd_lines("TotalEHP", vec![
        fmt("%.2f ^8(total average number of hits you can take)", &[total_hits.into()]),
        fmt("x %d ^8(total incoming damage)", &[o.num("totalEnemyDamageIn").into()]),
        fmt("= %d ^8(total damage you can take)", &[total_ehp.into()]),
    ]);

    let survival_time = total_hits * o.num("enemySkillTime");
    o.set("EHPSurvivalTime", survival_time);
    ctx.bd_lines("EHPSurvivalTime", vec![
        fmt("%.2f ^8(total average number of hits you can take)", &[total_hits.into()]),
        fmt("x %.2f ^8enemy attack/cast time", &[o.num("enemySkillTime").into()]),
        fmt("= %.2f seconds ^8(total time it would take to die)", &[survival_time.into()]),
    ]);
}

/// `(damageCategoryConfig == "Average" and "n " or (damageCategoryConfig == "Untyped" and "n " or " "))`.
fn article(category: &str) -> &'static str {
    if category == "Average" || category == "Untyped" { "n " } else { " " }
}

/// The chance to not be hit and total number of hits breakdowns.
fn not_hit_breakdown(ctx: &Ctx) {
    let o = &ctx.out;
    let category = ctx.category.as_str();
    let specific_type_avoidance = o.flag("specificTypeAvoidance");
    let mut lines = Vec::new();
    if category == "Melee" || category == "Projectile" {
        let evade = o.num(&format!("{category}EvadeChance"));
        if evade > 0.0 {
            lines.push(fmt("%.2f ^8(chance for evasion to fail)", &[(1.0 - evade / 100.0).into()]));
        }
        if o.num("AttackDodgeChance") > 0.0 {
            lines.push(fmt("x %.2f ^8(chance for dodge to fail)", &[(1.0 - o.num("AttackDodgeChance") / 100.0).into()]));
        }
        if category == "Projectile" && !specific_type_avoidance && o.num("AvoidProjectilesChance") > 0.0 {
            lines.push(fmt("x %.2f ^8(chance for avoidance to fail)", &[(1.0 - o.num("AvoidProjectilesChance") / 100.0).into()]));
        }
    } else if category == "Spell" || category == "SpellProjectile" {
        let evade = o.num(&format!("{category}EvadeChance"));
        if evade > 0.0 {
            lines.push(fmt("%.2f ^8(chance for evasion to fail)", &[(1.0 - evade / 100.0).into()]));
        }
        if o.num("SpellDodgeChance") > 0.0 {
            lines.push(fmt("%.2f ^8(chance for dodge to fail)", &[(1.0 - o.num("SpellDodgeChance") / 100.0).into()]));
        }
        if category == "SpellProjectile" && !specific_type_avoidance && o.num("AvoidProjectilesChance") > 0.0 {
            lines.push(fmt("x %.2f ^8(chance for avoidance to fail)", &[(1.0 - o.num("AvoidProjectilesChance") / 100.0).into()]));
        }
    } else if category == "Average" {
        let (melee, projectile, spell, spell_projectile) =
            (o.num("MeleeEvadeChance"), o.num("ProjectileEvadeChance"), o.num("SpellNotHitChance"), o.num("SpellProjectileNotHitChance"));
        if melee > 0.0 || projectile > 0.0 || spell > 0.0 || spell_projectile > 0.0 {
            lines.push(fmt(
                "%.2f ^8(chance for evasion to fail)",
                &[(1.0 - (melee + projectile + spell + spell_projectile) / 4.0 / 100.0).into()],
            ));
        }
        if o.num("AttackDodgeChance") > 0.0 || o.num("SpellDodgeChance") > 0.0 {
            lines.push(fmt(
                "x%.2f ^8(chance for dodge to fail)",
                &[(1.0 - (o.num("AttackDodgeChance") + o.num("SpellDodgeChance")) / 2.0 / 100.0).into()],
            ));
        }
        if !specific_type_avoidance && o.num("AvoidProjectilesChance") > 0.0 {
            lines.push(fmt("x %.2f ^8(chance for avoidance to fail)", &[(1.0 - o.num("AvoidProjectilesChance") / 2.0 / 100.0).into()]));
        }
    }
    if o.num("AvoidAllDamageFromHitsChance") > 0.0 {
        lines.push(fmt("x %.2f ^8(chance for damage avoidance to fail)", &[(1.0 - o.num("AvoidAllDamageFromHitsChance") / 100.0).into()]));
    }
    let worst_of = ctx.worst_of();
    if worst_of > 1.0 {
        lines.push(fmt("unlucky worst of %d", &[worst_of.into()]));
    }
    lines.push(fmt(
        "= %d%% ^8(chance to be hit by a%s hit)",
        &[(100.0 - o.num("ConfiguredNotHitChance")).into(), format!("{}{category}", article(category)).into()],
    ));
    ctx.bd_lines("ConfiguredNotHitChance", lines);
    ctx.bd_lines("TotalNumberOfHits", vec![
        fmt("%.2f ^8(Number of mitigated hits)", &[o.num("NumberOfMitigatedDamagingHits").into()]),
        fmt("/ %.2f ^8(Chance to even be hit)", &[(1.0 - o.num("ConfiguredNotHitChance") / 100.0).into()]),
        fmt("= %.2f ^8(total average number of hits you can take)", &[o.num("TotalNumberOfHits").into()]),
    ]);
}

/// Recoup of damage taken during the EHP calculation, and pseudo recoup of mitigated
/// physical damage.
pub(super) fn recoup(ctx: &Ctx) {
    let o = &ctx.out;
    if !(o.num("anyRecoup") > 0.0 && ctx.category != "DamageOverTime") {
        return;
    }
    let mut total_damage = 0.0;
    let mut total_elemental_damage = 0.0;
    let total_physical_damage_mitigated = o.num("NumberOfMitigatedDamagingHits") * (o.num("PhysicalTakenDamage") - o.num("PhysicalTakenHit"));
    let mut extra_pseudo_recoup: [Option<(f64, f64)>; 3] = [None; 3];
    for damage_type in DMG_TYPES {
        let recoupable = o.num(&format!("{damage_type}RecoupableDamageTaken"));
        total_damage += recoupable;
        if is_elemental(damage_type) {
            total_elemental_damage += recoupable;
        }
    }
    let recoup_type_list = ["Life", "Mana", "EnergyShield"];
    let survival_time = o.num("EHPSurvivalTime");
    for (i, recoup_type) in recoup_type_list.iter().enumerate() {
        let recoup_time = if ctx.flag(&[&format!("4Second{recoup_type}Recoup")]) || ctx.flag(&["4SecondRecoup"]) { 4.0 } else { 8.0 };
        let total_key = format!("Total{recoup_type}RecoupRecovery");
        let mut total_recovery = o.get(&format!("{recoup_type}Recoup")).unwrap_or(0.0) / 100.0 * total_damage;
        let elemental_recoup = o.get(&format!("Elemental{recoup_type}Recoup")).unwrap_or(0.0);
        if elemental_recoup > 0.0 && total_elemental_damage > 0.0 {
            total_recovery += elemental_recoup / 100.0 * total_elemental_damage;
        }
        for damage_type in DMG_TYPES {
            let type_recoup = o.get(&format!("{damage_type}{recoup_type}Recoup")).unwrap_or(0.0);
            let recoupable = o.num(&format!("{damage_type}RecoupableDamageTaken"));
            if type_recoup > 0.0 && recoupable > 0.0 {
                total_recovery += type_recoup / 100.0 * recoupable;
            }
        }
        o.set(&total_key, total_recovery);
        let pseudo_key = format!("Total{recoup_type}PseudoRecoup");
        let mut pseudo = o.get(&format!("PhysicalDamageMitigated{recoup_type}PseudoRecoup")).unwrap_or(0.0) / 100.0 * total_physical_damage_mitigated;
        let pseudo_recoup_duration = o.get(&format!("PhysicalDamageMitigated{recoup_type}PseudoRecoupDuration")).unwrap_or(4.0);
        // Pious Path
        if pseudo != 0.0 {
            for (j, next) in recoup_type_list.iter().enumerate().skip(i + 1) {
                if ctx.flag(&[&format!("{recoup_type}RegenerationRecovers{next}")])
                    && !ctx.flag(&[&format!("UnaffectedBy{next}Regen")])
                    && !ctx.flag(&[&format!("No{next}Regen")])
                    && !ctx.flag(&[&format!("CannotGain{next}")])
                {
                    let rate = o.num(&format!("{next}RecoveryRateMod")) / o.num(&format!("{recoup_type}RecoveryRateMod"));
                    extra_pseudo_recoup[j] = Some((pseudo * rate, pseudo_recoup_duration));
                }
            }
        }
        if ctx.flag(&[&format!("UnaffectedBy{recoup_type}Regen")]) {
            pseudo = 0.0;
        }
        o.set(&pseudo_key, pseudo);
        let extra = extra_pseudo_recoup[i];
        let max = total_recovery / recoup_time + pseudo / pseudo_recoup_duration + extra.map_or(0.0, |(amount, duration)| amount / duration);
        let avg = total_recovery / (survival_time + recoup_time)
            + pseudo / (survival_time + pseudo_recoup_duration)
            + extra.map_or(0.0, |(amount, duration)| amount / (survival_time + duration));
        o.set(&format!("{recoup_type}RecoupRecoveryMax"), max);
        o.set(&format!("{recoup_type}RecoupRecoveryAvg"), avg);
        if ctx.bd.is_none() {
            continue;
        }
        let mut multiple_types = 0;
        let mut lines = Vec::new();
        if let Some(recoup) = o.get(&format!("{recoup_type}Recoup")).filter(|r| *r > 0.0) {
            lines.push(fmt("%d ^8(total damage taken during ehp calcs)", &[total_damage.into()]));
            lines.push(fmt("* %.2f ^8(percent of damage recouped)", &[(recoup / 100.0).into()]));
            multiple_types += 1;
        }
        let plus = |n: i32| if n > 0 { "+" } else { "" };
        // The elemental and per-type lines print the total damage taken, as in the Lua.
        if elemental_recoup > 0.0 && total_elemental_damage > 0.0 {
            if multiple_types > 0 {
                lines.push(String::new());
            }
            lines.push(fmt("%s%d ^8(total elemental damage taken during ehp calcs)", &[plus(multiple_types).into(), total_damage.into()]));
            lines.push(fmt("* %.2f ^8(percent of damage recouped)", &[(elemental_recoup / 100.0).into()]));
            multiple_types += 1;
        }
        for damage_type in DMG_TYPES {
            let type_recoup = o.get(&format!("{damage_type}{recoup_type}Recoup")).unwrap_or(0.0);
            if type_recoup > 0.0 && o.num(&format!("{damage_type}RecoupableDamageTaken")) > 0.0 {
                if multiple_types > 0 {
                    lines.push(String::new());
                }
                lines.push(fmt(
                    "%s%d ^8(total %s damage taken during ehp calcs)",
                    &[plus(multiple_types).into(), total_damage.into(), damage_type.into()],
                ));
                lines.push(fmt("* %.2f ^8(percent of damage recouped)", &[(type_recoup / 100.0).into()]));
                multiple_types += 1;
            }
        }
        lines.push(fmt("= %d ^8(total damage recoup amount)", &[total_recovery.into()]));
        let mut avg_lines = lines.clone();
        lines.push(fmt("/ %.2f ^8(over %d seconds)", &[recoup_time.into(), recoup_time.into()]));
        if pseudo > 0.0 {
            lines.push(fmt("+ %.2f ^8(total damage mitigated pseudo recoup amount)", &[pseudo.into()]));
            lines.push(fmt("/ %.2f ^8(over %d seconds)", &[pseudo_recoup_duration.into(), pseudo_recoup_duration.into()]));
        }
        if let Some((amount, duration)) = extra {
            lines.push(fmt("+ %.2f ^8(total damage mitigated pseudo recoup amount)", &[amount.into()]));
            lines.push(fmt("/ %.2f ^8(over %d seconds)", &[duration.into(), duration.into()]));
        }
        lines.push(fmt("= %.2f per second ^8", &[max.into()]));
        avg_lines.push(fmt(
            "/ %.2f ^8(total time of the recoup (survival time + %d seconds))",
            &[(survival_time + recoup_time).into(), recoup_time.into()],
        ));
        if pseudo > 0.0 {
            avg_lines.push(fmt("+ %.2f ^8(total damage mitigated pseudo recoup amount)", &[pseudo.into()]));
            avg_lines.push(fmt(
                "/ %.2f ^8(total time of the recoup (survival time + %d seconds)",
                &[(survival_time + pseudo_recoup_duration).into(), pseudo_recoup_duration.into()],
            ));
        }
        if let Some((amount, duration)) = extra {
            avg_lines.push(fmt("+ %.2f ^8(total damage mitigated pseudo recoup amount)", &[amount.into()]));
            avg_lines.push(fmt(
                "/ %.2f ^8(total time of the recoup (survival time + %d seconds)",
                &[(survival_time + duration).into(), duration.into()],
            ));
        }
        avg_lines.push(fmt("= %.2f per second ^8", &[avg.into()]));
        ctx.bd_lines(&format!("{recoup_type}RecoupRecoveryMax"), lines);
        ctx.bd_lines(&format!("{recoup_type}RecoupRecoveryAvg"), avg_lines);
    }
}

/// Petrified blood "degen": life loss prevented now and taken over time.
pub(super) fn petrified_blood(ctx: &Ctx) {
    let o = &ctx.out;
    let (Some(lost_over_time), Some(below_half_lost)) = (o.get("LifeLossLostOverTime"), o.get("LifeBelowHalfLossLostOverTime")) else { return };
    if o.num("preventedLifeLossTotal") <= 0.0 {
        return;
    }
    let life_loss_below_half_lost = ctx.sum(ModType::Base, &["LifeLossBelowHalfLost"]) / 100.0;
    let life_loss_lost = ctx.sum(ModType::Base, &["LifeLossLost"]) / 100.0;
    let lost = lost_over_time * life_loss_lost + below_half_lost * life_loss_below_half_lost;
    let survival_time = o.num("EHPSurvivalTime");
    let max = lost / 4.0;
    let avg = lost / (survival_time + 4.0);
    o.set("LifeLossLostMax", max);
    o.set("LifeLossLostAvg", avg);
    if ctx.bd.is_none() {
        return;
    }
    let source_lines = || {
        let mut lines = Vec::new();
        if lost_over_time != 0.0 {
            lines.push(fmt("( %d ^8(total damage prevented by Grasping Wounds / Sacrifice of Flesh)", &[lost_over_time.into()]));
            if life_loss_lost != 0.0 {
                lines.push(fmt("* %.2f ^8(percent of damage taken from Sacrifice of Flesh)", &[life_loss_lost.into()]));
            }
        }
        if below_half_lost != 0.0 {
            let open = if lost_over_time != 0.0 { "+" } else { "(" };
            lines.push(fmt("%s %d ^8(total damage prevented by petrified blood)", &[open.into(), below_half_lost.into()]));
            lines.push(fmt("* %.2f ^8(percent of damage taken from petrified blood)", &[life_loss_below_half_lost.into()]));
        }
        lines
    };
    let mut max_lines = source_lines();
    max_lines.push(fmt(") / %.2f ^8(over 4 seconds)", &[4.0.into()]));
    max_lines.push(fmt("= %.2f per second", &[max.into()]));
    ctx.bd_lines("LifeLossLostMax", max_lines);
    let mut avg_lines = source_lines();
    avg_lines.push(fmt(") / %.2f ^8(total time of the degen (survival time + 4 seconds))", &[(survival_time + 4.0).into()]));
    avg_lines.push(fmt("= %.2f per second", &[avg.into()]));
    ctx.bd_lines("LifeLossLostAvg", avg_lines);
}

/// Net life recovery over time from enemy hits.
pub(super) fn net_recovery(ctx: &Ctx) {
    let o = &ctx.out;
    let recoup_avg = o.get("LifeRecoupRecoveryAvg").unwrap_or(0.0);
    let prevented = o.num("preventedLifeLossTotal");
    if !(recoup_avg > 0.0 || prevented > 0.0) {
        return;
    }
    let max = o.get("LifeRecoupRecoveryMax").unwrap_or(0.0) - o.get("LifeLossLostMax").unwrap_or(0.0);
    let avg = recoup_avg - o.get("LifeLossLostAvg").unwrap_or(0.0);
    o.set("netLifeRecoupAndLossLostOverTimeMax", max);
    o.set("netLifeRecoupAndLossLostOverTimeAvg", avg);
    if !(recoup_avg > 0.0 && prevented > 0.0) {
        return;
    }
    o.set("showNetRecoup", true);
    ctx.bd_lines("netLifeRecoupAndLossLostOverTimeMax", vec![
        fmt("%.2f ^8(total life recouped per second)", &[o.num("LifeRecoupRecoveryMax").into()]),
        fmt("- %.2f ^8(total life taken over time per second)", &[o.num("LifeLossLostMax").into()]),
        fmt("= %.2f per second", &[max.into()]),
    ]);
    ctx.bd_lines("netLifeRecoupAndLossLostOverTimeAvg", vec![
        fmt("%.2f ^8(total life recouped per second)", &[o.num("LifeRecoupRecoveryAvg").into()]),
        fmt("- %.2f ^8(total life taken over time per second)", &[o.num("LifeLossLostAvg").into()]),
        fmt("= %.2f per second", &[avg.into()]),
    ]);
}

/// PvP damage scaling of the hit taken.
pub(super) fn pvp(ctx: &Ctx) {
    if !ctx.config_flag("PvpScaling") {
        return;
    }
    let o = &ctx.out;
    let data = pob_data::global();
    let pvp_t_value = o.num("enemySkillTime");
    let pvp_multiplier = ctx.config_num("enemyMultiplierPvpDamage").unwrap_or(100.0) / 100.0;
    let non_elemental1 = data.misc_num("PvpNonElemental1");
    let non_elemental2 = data.misc_num("PvpNonElemental2");
    let elemental1 = data.misc_num("PvpElemental1");
    let elemental2 = data.misc_num("PvpElemental2");
    let total_taken_hit = o.num("totalTakenHit");
    let percentage_non_elemental = (o.num("PhysicalTakenHit") + o.num("ChaosTakenHit")) / total_taken_hit;
    let percentage_elemental = 1.0 - percentage_non_elemental;
    let portion_non_elemental =
        (total_taken_hit / pvp_t_value / non_elemental2).powf(non_elemental1) * pvp_t_value * non_elemental2 * percentage_non_elemental;
    let portion_elemental = (total_taken_hit / pvp_t_value / elemental2).powf(elemental1) * pvp_t_value * elemental2 * percentage_elemental;
    let total = (portion_non_elemental + portion_elemental) * pvp_multiplier;
    o.set("PvPTotalTakenHit", total);
    if ctx.bd.is_none() {
        return;
    }
    let percent_both = percentage_non_elemental > 0.0 && percentage_elemental > 0.0;
    let mut lines = vec![
        fmt(
            "Pvp Formula is (D/(T*M))^E*T*%s, where D is the damage, T is the time taken,",
            &[(if percent_both { "M*P" } else { "M" }).into()],
        ),
        fmt(
            " M is the multiplier%s",
            &[(if percent_both { ", E is the exponent and P is the percentage of that type (ele or non ele)" } else { " and E is the exponent" }).into()],
        ),
    ];
    let portion_line = |mult2: f64, exp: f64, percentage: Option<f64>, portion: f64| match percentage {
        Some(p) => fmt(
            "(%.1f / (%.2f * %.1f)) ^ %.2f * %.2f * %.1f * %.2f = %.1f",
            &[total_taken_hit.into(), pvp_t_value.into(), mult2.into(), exp.into(), pvp_t_value.into(), mult2.into(), p.into(), portion.into()],
        ),
        None => fmt(
            "(%.1f / (%.2f * %.1f)) ^ %.2f * %.2f * %.1f = %.1f",
            &[total_taken_hit.into(), pvp_t_value.into(), mult2.into(), exp.into(), pvp_t_value.into(), mult2.into(), portion.into()],
        ),
    };
    if percent_both {
        lines.push(fmt(
            "(M= %.1f for ele and %.1f for non-ele)(E= %.2f for ele and %.2f for non-ele)",
            &[elemental2.into(), non_elemental2.into(), elemental1.into(), non_elemental1.into()],
        ));
        lines.push(portion_line(non_elemental2, non_elemental1, Some(percentage_non_elemental), portion_non_elemental));
        lines.push(portion_line(elemental2, elemental1, Some(percentage_elemental), portion_elemental));
        lines.push(fmt(
            "(portionNonElemental + portionElemental)%s",
            &[(if pvp_multiplier != 1.0 { " * PvP multiplier" } else { " " }).into()],
        ));
        if pvp_multiplier != 1.0 {
            lines.push(fmt("(%.1f + %.1f) * %g", &[portion_non_elemental.into(), portion_elemental.into(), pvp_multiplier.into()]));
        } else {
            lines.push(fmt("%.1f + %.1f", &[portion_non_elemental.into(), portion_elemental.into()]));
        }
    } else if percentage_elemental <= 0.0 {
        lines.push(fmt("(M= %.1f for non-ele)(E= %.2f for non-ele)", &[non_elemental2.into(), non_elemental1.into()]));
        lines.push(portion_line(non_elemental2, non_elemental1, None, portion_non_elemental));
        if pvp_multiplier != 1.0 {
            lines.push(fmt("%.1f * %g ^8(portionNonElemental * PvP multiplier)", &[portion_non_elemental.into(), pvp_multiplier.into()]));
        }
    } else if percentage_non_elemental <= 0.0 {
        lines.push(fmt("(M= %.1f for ele)(E= %.2f for ele)", &[elemental2.into(), elemental1.into()]));
        lines.push(portion_line(elemental2, elemental1, None, portion_elemental));
        if pvp_multiplier != 1.0 {
            lines.push(fmt("%.1f * %g ^8(portionElemental * PvP multiplier)", &[portion_elemental.into(), pvp_multiplier.into()]));
        }
    }
    lines.push(fmt("= %.1f", &[total.into()]));
    ctx.bd_lines("PvPTotalTakenHit", lines);
}
