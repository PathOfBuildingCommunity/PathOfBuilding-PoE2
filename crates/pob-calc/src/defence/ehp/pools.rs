//! `calcLifeHitPoolWithLossPrevention`, `calcs.reducePoolsByDamage`,
//! `incomingDamageBreakdown` and `numberOfHitsToDie`.

use pob_core::{ModType, Table};

use super::damage_taken::DamageParts;
use super::{DMG_TYPES, Out, color, is_elemental};
use crate::breakdown::fmt;
use crate::model::{ActorRef, Output};

/// An entry of `AlliesTakenBeforeYou`: a pool that takes part of each hit before you.
#[derive(Clone, Debug)]
pub struct AllyPool {
    /// The Lua table key (`"frostShield"`, `"spectres"`, ...).
    pub name: &'static str,
    pub remaining: f64,
    pub percent: f64,
}

/// `poolTable.Aegis`.
#[derive(Clone, Debug, Default)]
pub struct Aegis {
    pub shared: f64,
    pub shared_elemental: f64,
    pub by_type: [f64; 5],
}

/// `poolTable.Guard`.
#[derive(Clone, Debug, Default)]
pub struct Guard {
    pub shared: f64,
    pub by_type: [f64; 5],
}

/// `resourcesLostToTypeDamage[damageType]`; `None` is a nil entry.
#[derive(Clone, Debug, Default)]
pub struct ResourcesLost {
    /// Damage taken by each ally pool, in `AlliesTakenBeforeYou` order.
    pub allies: Vec<(&'static str, f64)>,
    pub aegis: Option<f64>,
    pub shared_elemental_aegis: Option<f64>,
    pub shared_aegis: Option<f64>,
    pub guard: Option<f64>,
    pub shared_guard: Option<f64>,
    pub energy_shield: Option<f64>,
    pub eternal_life_prevented: Option<f64>,
    pub mana: Option<f64>,
    pub life_loss_prevented: Option<f64>,
    pub life: Option<f64>,
    pub runic_ward: Option<f64>,
    pub overkill: Option<f64>,
}

impl ResourcesLost {
    pub fn ally(&self, name: &str) -> Option<f64> {
        self.allies.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
    }
}

/// The pool table `calcs.reducePoolsByDamage` takes and returns.
#[derive(Clone, Debug, Default)]
pub struct Pools {
    /// `AlliesTakenBeforeYou`. The Lua keys it by name and walks it with `pairs`; the
    /// pools are kept here in the order the Lua creates them.
    pub allies: Vec<AllyPool>,
    pub aegis: Aegis,
    pub guard: Guard,
    pub ward: f64,
    pub energy_shield: f64,
    pub mana: f64,
    pub life: f64,
    pub damage_taken_that_can_be_recouped: DamageParts,
    pub life_loss_lost_over_time: f64,
    pub life_below_half_loss_lost_over_time: f64,
    pub overkill_damage: f64,
    pub hit_pool_remaining: f64,
    pub resources_lost: [ResourcesLost; 5],
}

impl Pools {
    pub fn ally(&self, name: &str) -> Option<&AllyPool> {
        self.allies.iter().find(|a| a.name == name)
    }
}

/// `calcLifeHitPoolWithLossPrevention(life, maxLife, lifeLossPrevented, lifeLossBelowHalfPrevented)`.
pub(super) fn calc_life_hit_pool_with_loss_prevention(life: f64, max_life: f64, life_loss_prevented: f64, life_loss_below_half_prevented: f64) -> f64 {
    let half_life = max_life * 0.5;
    let above_low = (life - half_life).max(0.0);
    above_low / (1.0 - life_loss_prevented / 100.0)
        + life.min(half_life) / (1.0 - life_loss_below_half_prevented / 100.0) / (1.0 - life_loss_prevented / 100.0)
}

/// The ally pools from the actor's output (`alliesTakenBeforeYou` built from `output`).
pub(super) fn allies_from_output(output: &Output) -> Vec<AllyPool> {
    let sources: [(&'static str, &str, &str); 7] = [
        ("frostShield", "FrostShieldLife", "FrostShieldDamageMitigation"),
        ("spectres", "TotalSpectreLife", "SpectreAllyDamageMitigation"),
        ("totems", "TotalTotemLife", "TotemAllyDamageMitigation"),
        ("vaalRejuvenationTotems", "TotalVaalRejuvenationTotemLife", "VaalRejuvenationTotemAllyDamageMitigation"),
        ("radianceSentinel", "TotalRadianceSentinelLife", "RadianceSentinelAllyDamageMitigation"),
        ("companion", "TotalCompanionLife", "CompanionAllyDamageMitigation"),
        ("soulLink", "AlliedEnergyShield", "SoulLinkMitigation"),
    ];
    sources
        .iter()
        .filter_map(|(name, life, mitigation)| {
            let remaining = output.get(life)?;
            Some(AllyPool { name, remaining, percent: output.num(mitigation) / 100.0 })
        })
        .collect()
}

/// `calcs.reducePoolsByDamage(poolTable, damageTable, actor)`: the pools left after
/// `damage` (already mitigated) is taken. Without `pools`, the actor's full pools are used.
pub fn reduce_pools_by_damage(pools: Option<Pools>, damage: &DamageParts, actor: &ActorRef) -> Pools {
    let output = actor.output();
    let output = output.borrow();
    let mod_db = actor.mod_db();
    let provided = pools.is_some();
    let pool_tbl = pools.unwrap_or_default();

    let mut allies = if provided { pool_tbl.allies } else { allies_from_output(&output) };
    let mut damage_taken_that_can_be_recouped = pool_tbl.damage_taken_that_can_be_recouped;
    let mut aegis = if provided {
        pool_tbl.aegis
    } else {
        let mut aegis = Aegis { shared: output.num("sharedAegis"), shared_elemental: output.num("sharedElementalAegis"), by_type: [0.0; 5] };
        for (i, damage_type) in DMG_TYPES.iter().enumerate() {
            if damage[i].is_some() {
                aegis.by_type[i] = output.num(&format!("{damage_type}Aegis"));
            }
        }
        aegis
    };
    let mut guard = if provided {
        pool_tbl.guard
    } else {
        let mut guard = Guard { shared: output.num("sharedGuardAbsorb"), by_type: [0.0; 5] };
        for (i, damage_type) in DMG_TYPES.iter().enumerate() {
            if damage[i].is_some() {
                guard.by_type[i] = output.num(&format!("{damage_type}GuardAbsorb"));
            }
        }
        guard
    };

    let mut ward = if provided { pool_tbl.ward } else { output.num("Ward") };
    let ward_applies = mod_db.sum(ModType::Base, None, &["WardBypass"]) == 0.0;

    let mut energy_shield = if provided { pool_tbl.energy_shield } else { output.num("EnergyShieldRecoveryCap") };
    let mut mana = if provided { pool_tbl.mana } else { output.num("ManaUnreserved") };
    let mut life = if provided { pool_tbl.life } else { output.num("LifeRecoverable") };
    let life_loss_below_half_prevented = mod_db.sum(ModType::Base, None, &["LifeLossBelowHalfPrevented"]);
    let mut life_loss_lost_over_time = pool_tbl.life_loss_lost_over_time;
    let mut life_below_half_loss_lost_over_time = pool_tbl.life_below_half_loss_lost_over_time;
    let mut overkill_damage = 0.0;
    let mut resources_lost: [ResourcesLost; 5] = Default::default();
    let mut mom_pool_remaining = f64::INFINITY;
    let mut es_pool_remaining = f64::INFINITY;

    let mut damage_remainders_before_es: DamageParts = [None; 5];
    for (i, damage_type) in DMG_TYPES.iter().enumerate() {
        let Some(mut damage_remainder) = damage[i] else { continue };
        let lost = &mut resources_lost[i];
        for ally in allies.iter_mut() {
            if ally.remaining > 0.0 {
                let temp_damage = (damage_remainder * ally.percent).min(ally.remaining);
                ally.remaining -= temp_damage;
                damage_remainder -= temp_damage;
                if temp_damage >= 1.0 {
                    lost.allies.push((ally.name, temp_damage));
                }
            }
        }
        damage_taken_that_can_be_recouped[i] = Some(damage_taken_that_can_be_recouped[i].unwrap_or(0.0) + damage_remainder);
        if aegis.by_type[i] > 0.0 {
            let temp_damage = damage_remainder.min(aegis.by_type[i]);
            aegis.by_type[i] -= temp_damage;
            damage_remainder -= temp_damage;
            lost.aegis = (temp_damage >= 1.0).then_some(temp_damage);
        }
        if is_elemental(damage_type) && aegis.shared_elemental > 0.0 {
            let temp_damage = damage_remainder.min(aegis.shared_elemental);
            aegis.shared_elemental -= temp_damage;
            damage_remainder -= temp_damage;
            lost.shared_elemental_aegis = (temp_damage >= 1.0).then_some(temp_damage);
        }
        if aegis.shared > 0.0 {
            let temp_damage = damage_remainder.min(aegis.shared);
            aegis.shared -= temp_damage;
            damage_remainder -= temp_damage;
            lost.shared_aegis = (temp_damage >= 1.0).then_some(temp_damage);
        }
        if guard.by_type[i] > 0.0 {
            let temp_damage = (damage_remainder * output.num(&format!("{damage_type}GuardAbsorbRate")) / 100.0).min(guard.by_type[i]);
            guard.by_type[i] -= temp_damage;
            damage_remainder -= temp_damage;
            lost.guard = (temp_damage >= 1.0).then_some(temp_damage);
        }
        if guard.shared > 0.0 {
            let temp_damage = (damage_remainder * output.num("sharedGuardAbsorbRate") / 100.0).min(guard.shared);
            guard.shared -= temp_damage;
            damage_remainder -= temp_damage;
            lost.shared_guard = (temp_damage >= 1.0).then_some(temp_damage);
        }
        damage_remainders_before_es[i] = (damage_remainder > 0.0).then_some(damage_remainder);
    }

    let max_life = output.num("Life");
    let prevented_life_loss = output.num("preventedLifeLoss");
    for i in (0..DMG_TYPES.len()).rev() {
        let damage_type = DMG_TYPES[i];
        let Some(mut damage_remainder) = damage_remainders_before_es[i] else { continue };
        let lost = &mut resources_lost[i];
        let es_damage_type_multiplier = if damage_type == "Chaos" && !mod_db.flag(None, &["ChaosNotDoubleESDamage"]) { 2.0 } else { 1.0 };
        let es_bypass = output.num(&format!("{damage_type}EnergyShieldBypass")) / 100.0;
        let life_hit_pool = calc_life_hit_pool_with_loss_prevention(life, max_life, prevented_life_loss, life_loss_below_half_prevented);
        let mom_effect = (output.num("sharedMindOverMatter") + output.num(&format!("{damage_type}MindOverMatter"))).min(100.0) / 100.0;
        let mom_pool = if mom_effect < 1.0 { (life_hit_pool / (1.0 - mom_effect) - life_hit_pool).min(mana) } else { mana };
        if energy_shield > 0.0 && mod_db.flag(None, &["EternalLife"]) {
            let temp_damage = damage_remainder.min(energy_shield / (1.0 - es_bypass) / es_damage_type_multiplier);
            energy_shield -= temp_damage * (1.0 - es_bypass) * es_damage_type_multiplier;
            es_pool_remaining = es_pool_remaining.min(energy_shield);
            damage_remainder -= temp_damage;
            lost.energy_shield = (temp_damage >= 1.0).then_some(temp_damage * (1.0 - es_bypass) * es_damage_type_multiplier);
            lost.eternal_life_prevented = (temp_damage >= 1.0).then_some(temp_damage * es_bypass);
        } else if energy_shield > 0.0 && es_bypass < 1.0 {
            let mom_eb_pool = if es_bypass > 0.0 {
                ((mom_pool + life_hit_pool) / es_bypass * es_damage_type_multiplier - (mom_pool + life_hit_pool)).min(energy_shield)
            } else {
                energy_shield
            };
            let temp_damage = (damage_remainder * (1.0 - es_bypass)).min(mom_eb_pool / es_damage_type_multiplier);
            es_pool_remaining = es_pool_remaining.min(mom_eb_pool - temp_damage * es_damage_type_multiplier);
            energy_shield -= temp_damage * es_damage_type_multiplier;
            damage_remainder -= temp_damage;
            lost.energy_shield = (temp_damage >= 1.0).then_some(temp_damage * es_damage_type_multiplier);
        }
        if mom_effect > 0.0 && mana > 0.0 {
            let mom_damage = damage_remainder * mom_effect;
            let temp_damage = mom_damage.min(mom_pool);
            mom_pool_remaining = mom_pool_remaining.min(mom_pool - temp_damage);
            mana -= temp_damage;
            damage_remainder -= temp_damage;
            lost.mana = (temp_damage >= 1.0).then_some(temp_damage);
        } else {
            mom_pool_remaining = 0.0;
        }
        if output.num("preventedLifeLossTotal") > 0.0 {
            let half_life = max_life * 0.5;
            let life_over_half_life = (life - half_life).max(0.0);
            let prevent_percent = prevented_life_loss / 100.0;
            let pool_above_low = life_over_half_life / (1.0 - prevent_percent);
            let prevent_below_half_percent = life_loss_below_half_prevented / 100.0;
            let damage_that_life_can_still_take =
                pool_above_low + life.min(half_life).max(0.0) / (1.0 - prevent_below_half_percent) / (1.0 - prevented_life_loss / 100.0);
            if damage_that_life_can_still_take < damage_remainder {
                overkill_damage += damage_remainder - damage_that_life_can_still_take;
                damage_remainder = damage_that_life_can_still_take;
            }
            if output.num("preventedLifeLossBelowHalf") != 0.0 {
                let damage_to_split = damage_remainder.min(pool_above_low);
                let lost_life = damage_to_split * (1.0 - prevent_percent);
                let prevented_loss = damage_to_split * prevent_percent;
                damage_remainder -= damage_to_split;
                life_loss_lost_over_time += prevented_loss;
                life -= lost_life;
                lost.life = Some(lost_life);
                let mut life_loss_prevented = prevented_loss;
                if life <= half_life {
                    let unspecifically_low_life_prevented_damage = damage_remainder * prevent_percent;
                    life_loss_lost_over_time += unspecifically_low_life_prevented_damage;
                    damage_remainder -= unspecifically_low_life_prevented_damage;
                    let specifically_low_life_prevented_damage = damage_remainder * prevent_below_half_percent;
                    life_below_half_loss_lost_over_time += specifically_low_life_prevented_damage;
                    damage_remainder -= specifically_low_life_prevented_damage;
                    life_loss_prevented += unspecifically_low_life_prevented_damage + specifically_low_life_prevented_damage;
                }
                lost.life_loss_prevented = (life_loss_prevented >= 1.0).then_some(life_loss_prevented);
            } else {
                let temp_damage = damage_remainder * prevented_life_loss / 100.0;
                life_loss_lost_over_time += temp_damage;
                damage_remainder -= temp_damage;
                lost.life_loss_prevented = (temp_damage >= 1.0).then_some(temp_damage);
            }
        }
        if life > 0.0 {
            let temp_damage = damage_remainder.min(life - 1.0);
            life -= temp_damage;
            damage_remainder -= temp_damage;
            lost.life = Some(lost.life.unwrap_or(0.0) + if temp_damage > 0.0 { temp_damage } else { 0.0 });
            if ward > 0.0 && ward_applies {
                let temp_damage = damage_remainder.min(ward);
                ward -= temp_damage;
                damage_remainder -= temp_damage;
                lost.runic_ward = (temp_damage >= 1.0).then_some(temp_damage);
            }
            if damage_remainder > 0.0 {
                let temp_damage = damage_remainder.min(life);
                life -= temp_damage;
                damage_remainder -= temp_damage;
                lost.life = Some(lost.life.unwrap_or(0.0) + if temp_damage > 0.0 { temp_damage } else { 0.0 });
            }
        }
        overkill_damage += damage_remainder;
        lost.overkill = (damage_remainder >= 1.0).then_some(damage_remainder);
    }
    let hit_pool_remaining = calc_life_hit_pool_with_loss_prevention(life, max_life, prevented_life_loss, life_loss_below_half_prevented)
        + if mom_pool_remaining != f64::INFINITY { mom_pool_remaining } else { 0.0 }
        + if es_pool_remaining != f64::INFINITY { es_pool_remaining } else { 0.0 }
        + if ward_applies { ward } else { 0.0 };

    Pools {
        allies,
        aegis,
        guard,
        ward,
        energy_shield,
        mana,
        life,
        damage_taken_that_can_be_recouped,
        life_loss_lost_over_time,
        life_below_half_loss_lost_over_time,
        overkill_damage,
        hit_pool_remaining: hit_pool_remaining.floor(),
        resources_lost,
    }
}

/// `incomingDamageBreakdown(breakdownTable, poolsRemaining, output)`: appends the
/// resources a hit drains to `table`.
pub(super) fn incoming_damage_breakdown(table: &mut Table, pools: &Pools, output: &Output) {
    let mut push = |line: String| table.push(line);
    let ally_line = |push: &mut dyn FnMut(String), total_key: &str, name: &str, label: &str| {
        let Some(total) = output.get(total_key).filter(|t| *t > 0.0) else { return };
        let remaining = pools.ally(name).map_or(0.0, |a| a.remaining);
        push(fmt(&format!("\t%d {}{label} ^7(%d remaining)", color::GEM), &[(total - remaining).into(), remaining.into()]));
    };
    ally_line(&mut push, "FrostShieldLife", "frostShield", "Frost Shield Life");
    ally_line(&mut push, "TotalSpectreLife", "spectres", "Total Spectre Life");
    ally_line(&mut push, "TotalTotemLife", "totems", "Total Totem Life");
    ally_line(&mut push, "TotalVaalRejuvenationTotemLife", "vaalRejuvenationTotems", "Total Vaal Rejuvenation Totem Life");
    ally_line(&mut push, "TotalRadianceSentinelLife", "radianceSentinel", "Total Sentinel of Radiance Life");
    ally_line(&mut push, "TotalCompanionLife", "companion", "Total Companion Life");
    ally_line(&mut push, "AlliedEnergyShield", "soulLink", "Total Allied Energy shield");
    for (i, damage_type) in DMG_TYPES.iter().enumerate() {
        if let Some(aegis) = pools.resources_lost[i].aegis {
            push(fmt(
                &format!("\t%d {}%s Aegis charge ^7(%d remaining)", color::GEM),
                &[aegis.into(), (*damage_type).into(), pools.aegis.by_type[i].into()],
            ));
        }
    }
    if let Some(shared) = output.get("sharedElementalAegis").filter(|s| *s != pools.aegis.shared_elemental) {
        push(fmt(
            &format!("\t%d {}Elemental Aegis charge ^7(%d remaining)", color::GEM),
            &[(shared - pools.aegis.shared_elemental).into(), pools.aegis.shared_elemental.into()],
        ));
    }
    if let Some(shared) = output.get("sharedAegis").filter(|s| *s > 0.0) {
        push(fmt(
            &format!("\t%d {}Shared Aegis charge ^7(%d remaining)", color::GEM),
            &[(shared - pools.aegis.shared).into(), pools.aegis.shared.into()],
        ));
    }
    let mut eternal_life_prevented = 0.0;
    for (i, damage_type) in DMG_TYPES.iter().enumerate() {
        eternal_life_prevented += pools.resources_lost[i].eternal_life_prevented.unwrap_or(0.0);
        if let Some(guard) = pools.resources_lost[i].guard {
            push(fmt(
                &format!("\n\t%d {}%s Guard charge ^7(%d remaining)", color::SCOURGE),
                &[guard.into(), (*damage_type).into(), pools.guard.by_type[i].into()],
            ));
        }
    }
    if let Some(shared) = output.get("sharedGuardAbsorb").filter(|s| *s > 0.0) {
        push(fmt(
            &format!("\t%d {}Shared Guard charge ^7(%d remaining)", color::SCOURGE),
            &[(shared - pools.guard.shared).into(), pools.guard.shared.into()],
        ));
    }
    let es_cap = output.get("EnergyShieldRecoveryCap");
    if let Some(cap) = es_cap.filter(|c| *c != pools.energy_shield && *c > 0.0) {
        push(fmt(
            &format!("\t%d {}Energy Shield ^7(%d remaining)", color::ES),
            &[(cap - pools.energy_shield).into(), pools.energy_shield.into()],
        ));
    }
    if eternal_life_prevented > 0.0 {
        push(fmt(&format!("\t%d {}Life change prevented by Eternal Life", color::POSITIVE), &[eternal_life_prevented.into()]));
    }
    if let Some(mana) = output.get("ManaUnreserved").filter(|m| *m != pools.mana && *m > 0.0) {
        push(fmt(&format!("\t%d {}Mana ^7(%d remaining)", color::MANA), &[(mana - pools.mana).into(), pools.mana.into()]));
    }
    if pools.life_loss_lost_over_time + pools.life_below_half_loss_lost_over_time > 0.0 {
        push(fmt(
            &format!("\t%d {}Life ^7Loss Prevented", color::LIFE),
            &[(pools.life_loss_lost_over_time + pools.life_below_half_loss_lost_over_time).into()],
        ));
    }
    push(fmt(
        &format!("\t%d {}Life ^7(%d remaining)", color::LIFE),
        &[(output.num("LifeRecoverable") - pools.life).into(), pools.life.into()],
    ));
    if let Some(ward) = output.get("Ward").filter(|w| *w > 0.0) {
        push(fmt(&format!("\t%d {}Runic Ward ^7(%d remaining)", color::WARD), &[(ward - pools.ward).into(), pools.ward.into()]));
    }
    if pools.overkill_damage >= 1.0 {
        push(fmt(&format!("\t%d {}Overkill damage", color::NEGATIVE), &[pools.overkill_damage.into()]));
    }
}

/// `DamageIn`: the hit `numberOfHitsToDie` repeats, and its bookkeeping.
#[derive(Clone, Debug)]
pub(super) struct DamageIn {
    pub damage: [f64; 5],
    pub cycles: f64,
    pub iterations: f64,
    pub cycles_ran: bool,
    pub track_recoupable: bool,
    pub track_life_loss_over_time: bool,
    pub limit_ehp_speedup: bool,
    pub gain_when_hit: bool,
    pub life_when_hit: f64,
    pub mana_when_hit: f64,
    pub energy_shield_when_hit: f64,
    pub ward_when_hit: f64,
}

impl DamageIn {
    /// A single hit (`cycles = 1`, `iterations = 0`).
    pub fn new(damage: [f64; 5]) -> Self {
        Self {
            damage,
            cycles: 1.0,
            iterations: 0.0,
            cycles_ran: false,
            track_recoupable: false,
            track_life_loss_over_time: false,
            limit_ehp_speedup: false,
            gain_when_hit: false,
            life_when_hit: 0.0,
            mana_when_hit: 0.0,
            energy_shield_when_hit: 0.0,
            ward_when_hit: 0.0,
        }
    }
}

/// `numberOfHitsToDie(output, actor, DamageIn)`.
pub(super) fn number_of_hits_to_die(out: &Out, actor: &ActorRef, damage_in: &mut DamageIn) -> f64 {
    let data = pob_data::global();
    let mut num_hits = 0.0;

    if damage_in.damage.iter().sum::<f64>() == 0.0 {
        return f64::INFINITY;
    }

    let (allies, mut pool_table, vaal_arctic_armour_life, vaal_arctic_armour_mitigation, life_recoverable, mana_unreserved, es_cap, out_ward) = {
        let output = out.0.borrow();
        let mut ward = output.num("Ward");
        // Runic Ward only protects the first hit, so it is left out of batched hits.
        if damage_in.cycles > 1.0 {
            ward = 0.0;
        }
        let mut aegis = Aegis { shared: output.num("sharedAegis"), shared_elemental: output.num("sharedElementalAegis"), by_type: [0.0; 5] };
        let mut guard = Guard { shared: output.num("sharedGuardAbsorb"), by_type: [0.0; 5] };
        for (i, damage_type) in DMG_TYPES.iter().enumerate() {
            aegis.by_type[i] = output.num(&format!("{damage_type}Aegis"));
            guard.by_type[i] = output.num(&format!("{damage_type}GuardAbsorb"));
        }
        let allies = allies_from_output(&output);
        let pools = Pools {
            allies: Vec::new(),
            aegis,
            guard,
            ward,
            energy_shield: output.num("EnergyShieldRecoveryCap"),
            mana: output.num("ManaUnreserved"),
            life: output.num("LifeRecoverable"),
            life_loss_lost_over_time: output.num("LifeLossLostOverTime"),
            life_below_half_loss_lost_over_time: output.num("LifeBelowHalfLossLostOverTime"),
            ..Default::default()
        };
        (
            allies,
            pools,
            output.num("VaalArcticArmourLife"),
            output.num("VaalArcticArmourMitigation"),
            output.num("LifeRecoverable"),
            output.num("ManaUnreserved"),
            output.num("EnergyShieldRecoveryCap"),
            output.num("Ward"),
        )
    };
    pool_table.allies = allies;

    if damage_in.cycles != 1.0 {
        damage_in.track_recoupable = false;
        damage_in.track_life_loss_over_time = false;
    }
    let mut vaal_arctic_armour_hits_left = vaal_arctic_armour_life;
    if damage_in.cycles > 1.0 {
        vaal_arctic_armour_hits_left = 0.0;
    }

    let mut iteration_multiplier = 1.0;
    let mut damage_total = 0.0;
    let max_damage = data.misc_num("ehpCalcMaxDamage");
    let max_iterations = data.misc_num("ehpCalcMaxIterationsToCalc");
    while pool_table.life > 0.0 && damage_in.iterations < max_iterations {
        damage_in.iterations += 1.0;
        let mut damage: DamageParts = [None; 5];
        damage_total = 0.0;
        let vaal_arctic_armour_multiplier = if vaal_arctic_armour_hits_left > 0.0 {
            1.0 - vaal_arctic_armour_mitigation * (vaal_arctic_armour_hits_left / iteration_multiplier).min(1.0)
        } else {
            1.0
        };
        vaal_arctic_armour_hits_left -= iteration_multiplier;
        for (i, dealt) in damage_in.damage.iter().enumerate() {
            damage[i] = (*dealt > 0.0).then(|| dealt * iteration_multiplier * vaal_arctic_armour_multiplier);
            damage_total += dealt;
        }
        if damage_in.gain_when_hit && (iteration_multiplier > 1.0 || damage_in.cycles > 1.0) {
            let gain_mult = iteration_multiplier * damage_in.cycles;
            pool_table.life = (pool_table.life + damage_in.life_when_hit * (gain_mult - 1.0)).min(gain_mult * life_recoverable);
            pool_table.mana = (pool_table.mana + damage_in.mana_when_hit * (gain_mult - 1.0)).min(gain_mult * mana_unreserved);
            pool_table.energy_shield = (pool_table.energy_shield + damage_in.energy_shield_when_hit * (gain_mult - 1.0)).min(gain_mult * es_cap);
            pool_table.ward = (pool_table.ward + damage_in.ward_when_hit * (gain_mult - 1.0)).min(gain_mult * out_ward);
        }
        pool_table = reduce_pools_by_damage(Some(pool_table), &damage, actor);

        // Surviving the damage cap means surviving an unbounded number of hits.
        if pool_table.life > 0.0 && damage_total >= max_damage {
            return f64::INFINITY;
        }
        if damage_in.gain_when_hit && pool_table.life > 0.0 {
            pool_table.life = (pool_table.life + damage_in.life_when_hit).min(life_recoverable);
            pool_table.mana = (pool_table.mana + damage_in.mana_when_hit).min(mana_unreserved);
            pool_table.energy_shield = (pool_table.energy_shield + damage_in.energy_shield_when_hit).min(es_cap);
            pool_table.ward = (pool_table.ward + damage_in.ward_when_hit).min(out_ward);
        }
        iteration_multiplier = 1.0;
        // Mind over Matter and life loss prevention can fold too many hits into one, so
        // the speedup is limited for them.
        let speed_up = if damage_in.limit_ehp_speedup { 4.0 } else { data.misc_num("ehpCalcSpeedUp") };
        if !damage_in.cycles_ran && pool_table.life > 0.0 && damage_in.iterations < max_iterations {
            let mut accelerated = DamageIn {
                cycles: damage_in.cycles * speed_up,
                iterations: damage_in.iterations,
                limit_ehp_speedup: damage_in.limit_ehp_speedup,
                ..DamageIn::new(damage_in.damage.map(|d| d * speed_up))
            };
            if damage_in.gain_when_hit {
                accelerated.gain_when_hit = true;
                accelerated.life_when_hit = damage_in.life_when_hit;
                accelerated.mana_when_hit = damage_in.mana_when_hit;
                accelerated.energy_shield_when_hit = damage_in.energy_shield_when_hit;
                accelerated.ward_when_hit = damage_in.ward_when_hit;
            }
            iteration_multiplier = ((number_of_hits_to_die(out, actor, &mut accelerated) - 1.0) * speed_up - 1.0).max(1.0);
            if iteration_multiplier == f64::INFINITY {
                return f64::INFINITY;
            }
            damage_in.iterations = accelerated.iterations;
            damage_in.cycles_ran = true;
        }
        num_hits += iteration_multiplier;
    }
    if damage_in.track_recoupable {
        for (i, damage_type) in DMG_TYPES.iter().enumerate() {
            let Some(recoupable) = pool_table.damage_taken_that_can_be_recouped[i] else { continue };
            let key = format!("{damage_type}RecoupableDamageTaken");
            let total = out.num(&key) + recoupable;
            out.set(&key, total);
        }
    }
    if damage_in.track_life_loss_over_time {
        let lost = out.num("LifeLossLostOverTime") + pool_table.life_loss_lost_over_time;
        out.set("LifeLossLostOverTime", lost);
        let lost = out.num("LifeBelowHalfLossLostOverTime") + pool_table.life_below_half_loss_lost_over_time;
        out.set("LifeBelowHalfLossLostOverTime", lost);
    }

    // Overkill only counts on the final pass so it doesn't skew the speedup.
    if pool_table.life == 0.0 && damage_in.cycles == 1.0 {
        num_hits -= pool_table.overkill_damage / damage_total;
    }
    damage_total = damage_in.damage.iter().map(|d| d * num_hits).sum();
    if pool_table.life >= 0.0 && damage_total >= max_damage {
        return f64::INFINITY;
    }
    if num_hits.is_nan() {
        return 0.0;
    }
    num_hits.max(0.0)
}
