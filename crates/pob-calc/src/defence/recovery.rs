//! Arcane Surge, recovery rates, leech caps, regeneration, energy shield recharge and recoup.

use pob_core::common::round_to;
use pob_core::{Mod, ModFlag, ModType, Value};

use super::{DMG_TYPE_LIST, OutputAccess};
use crate::breakdown::{BreakdownRef, Chain, ChainLink, fmt, multi_chain};
use crate::calc_tools;
use crate::model::{ActorRef, OutputRef};
use crate::mod_store::StoreRef;

const RESOURCES: [&str; 5] = ["Mana", "Life", "Energy Shield", "Rage", "Ward"];
const RECOUP_TYPES: [&str; 3] = ["Life", "Mana", "EnergyShield"];

/// The sections of `calcs.defence` from Arcane Surge to recoup.
pub(super) fn recovery(actor: &ActorRef) {
    let db = actor.mod_db();
    let output = actor.output();
    let breakdown = actor.breakdown();
    let data = pob_data::global();

    arcane_surge(&db);

    output.put("LifeRecoveryRateMod", 1.0);
    if !db.flag(None, &["CannotRecoverLifeOutsideLeech"]) {
        output.put("LifeRecoveryRateMod", calc_tools::mod_mult(&db, None, &["LifeRecoveryRate"]));
    }
    output.put("ManaRecoveryRateMod", calc_tools::mod_mult(&db, None, &["ManaRecoveryRate"]));
    output.put("EnergyShieldRecoveryRateMod", calc_tools::mod_mult(&db, None, &["EnergyShieldRecoveryRate"]));

    for (i, resource_name) in RESOURCES.iter().enumerate() {
        regeneration(&db, &output, breakdown.as_ref(), i, resource_name);
    }
    energy_shield_recharge(&db, &output, breakdown.as_ref(), data.misc_num("EnergyShieldRechargeBase"));
    recoup(&db, &output, breakdown.as_ref());
}

/// "Stormweaver's Force of Will adds effect per max mana. Needs to happen before mana
/// regen is calculated."
fn arcane_surge(db: &StoreRef) {
    if !db.condition("AffectedByArcaneSurge") && !db.flag(None, &["Condition:ArcaneSurge"]) {
        return;
    }
    db.set_condition("AffectedByArcaneSurge", true);
    let effect = 1.0 + db.sum(ModType::Inc, None, &["ArcaneSurgeEffect", "BuffEffectOnSelf"]) / 100.0;
    let regen = db.max(None, &["ArcaneSurgeManaRegen"]).unwrap_or(20.0) * effect;
    let regen_stat = if db.flag(None, &["ArcaneSurgeLifeRegen"]) { "LifeRegen" } else { "ManaRegen" };
    db.add_mod(Mod::new(regen_stat, ModType::More, regen).with_source("Arcane Surge"));
    let cast_speed = db.max(None, &["ArcaneSurgeCastSpeed"]).unwrap_or(15.0) * effect;
    db.add_mod(Mod::new("Speed", ModType::Inc, cast_speed).with_source("Arcane Surge").with_flags(ModFlag::Cast));
    let arcane_surge_damage = db.max(None, &["ArcaneSurgeDamage"]).unwrap_or(0.0);
    if arcane_surge_damage != 0.0 {
        db.add_mod(Mod::new("Damage", ModType::More, arcane_surge_damage * effect).with_source("Arcane Surge").with_flags(ModFlag::Spell));
    }
}

/// One iteration of the regeneration loop over `resources`.
fn regeneration(db: &StoreRef, output: &OutputRef, breakdown: Option<&BreakdownRef>, i: usize, resource_name: &str) {
    let resource = resource_name.replace(' ', "");
    let pool = output.num(&resource);
    let mut base_regen = 0.0;
    let regen_names = [format!("{resource}Regen"), format!("{resource}RecoveryRate")];
    let regen_names: Vec<&str> = regen_names.iter().map(String::as_str).collect();
    let mut inc = db.sum(ModType::Inc, None, &regen_names);
    let more = db.more(None, &regen_names);
    let mut regen_rate = 0.0;
    let recovery_rate_mod = output.opt(&format!("{resource}RecoveryRateMod")).unwrap_or(1.0);
    if db.flag(None, &[&format!("No{resource}Regen")]) || db.flag(None, &[&format!("CannotGain{resource}")]) {
        output.put(format!("{resource}Regen"), 0.0);
    } else {
        if inc != 0.0 {
            for later in &RESOURCES[i + 1..] {
                let later_resource = later.replace(' ', "");
                if db.flag(None, &[&format!("{resource}RegenTo{later_resource}Regen")]) {
                    let source = format!("{resource_name} instead applies to {later}");
                    db.add_mod(Mod::new(format!("{later_resource}Regen"), ModType::Inc, inc).with_source(source));
                    inc = 0.0;
                }
            }
        }
        base_regen = db.sum(ModType::Base, None, &[&format!("{resource}Regen")])
            + pool * db.sum(ModType::Base, None, &[&format!("{resource}RegenPercent")]) / 100.0;
        let regen = base_regen * (1.0 + inc / 100.0) * more;
        if regen != 0.0 {
            for later in &RESOURCES[i + 1..] {
                let later_resource = later.replace(' ', "");
                if db.flag(None, &[&format!("{resource}RegenerationRecovers{later_resource}")]) {
                    let source = format!("{resource_name} Regeneration Recovers {later}");
                    db.add_mod(Mod::new(format!("{later_resource}Recovery"), ModType::Base, regen).with_source(source));
                }
            }
        }
        regen_rate = round_to(regen, 1);
        output.put(format!("{resource}Regen"), regen_rate);
    }
    output.put(format!("{resource}RegenInc"), inc);
    let base_degen = db.sum(ModType::Base, None, &[&format!("{resource}Degen")])
        + pool * db.sum(ModType::Base, None, &[&format!("{resource}DegenPercent")]) / 100.0;
    let degen_rate = if base_degen > 0.0 { base_degen * calc_tools::mod_mult(db, None, &[&format!("{resource}Degen")]) } else { 0.0 };
    output.put(format!("{resource}Degen"), degen_rate);
    let recovery_rate = db.sum(ModType::Base, None, &[&format!("{resource}Recovery")]) * recovery_rate_mod;
    output.put(format!("{resource}Recovery"), recovery_rate);
    let overflow_recovery = db.sum(ModType::Base, None, &[&format!("Overflow{resource}Recovery")]);
    let unaffected = db.flag(None, &[&format!("UnaffectedBy{resource}Regen")]);
    let regen_recovery_key = format!("{resource}RegenRecovery");
    let applied_regen = if unaffected { 0.0 } else { regen_rate };
    output.put(regen_recovery_key.clone(), applied_regen - degen_rate + recovery_rate + overflow_recovery);
    if resource == "Life" && db.flag(None, &["ZealotsOath"]) && output.num(&regen_recovery_key) > 0.0 {
        let overflow = output.num("LifeRegenRecovery") - recovery_rate;
        db.add_mod(Mod::new("OverflowEnergyShieldRecovery", ModType::Base, overflow).with_source("Zealot's Oath"));
        output.put(regen_recovery_key.clone(), 0.0);
    }
    let regen_recovery = output.num(&regen_recovery_key);
    if regen_recovery > 0.0 {
        db.add_mod(Mod::new(format!("Condition:CanGain{resource}"), ModType::Flag, true).with_source(format!("{resource_name}Regen")));
    }
    output.put(format!("{resource}RegenPercent"), if pool > 0.0 { round_to(regen_recovery / pool * 100.0, 1) } else { 0.0 });
    let Some(breakdown) = breakdown else { return };
    let mut lines = Vec::new();
    multi_chain(&mut lines, &Chain {
        label: Some(format!("{resource_name} Regeneration:")),
        base: Some(ChainLink::new("%.1f ^8(base)", base_regen)),
        links: vec![ChainLink::new("%.2f ^8(increased/reduced)", 1.0 + inc / 100.0), ChainLink::new("%.2f ^8(more/less)", more)],
        total: Some(fmt("= %.1f ^8per second", &[regen_rate.into()])),
        ..Default::default()
    });
    if unaffected {
        lines.push(format!("Unaffected by {resource_name} Regen"));
    }
    if degen_rate != 0.0 {
        lines.push(fmt("- %.1f ^8(degen)", &[degen_rate.into()]));
        lines.push(fmt("= %.1f ^8per second", &[(applied_regen - degen_rate).into()]));
    }
    if recovery_rate != 0.0 {
        lines.push(fmt("+ %.1f ^8(recovery)", &[recovery_rate.into()]));
        lines.push(fmt("= %.1f ^8per second", &[(regen_recovery - overflow_recovery).into()]));
    }
    if overflow_recovery != 0.0 {
        lines.push(fmt("+ %.1f ^8(overflow recovery)", &[overflow_recovery.into()]));
        lines.push(fmt("= %.1f ^8per second", &[regen_recovery.into()]));
    }
    if resource == "Life" && db.flag(None, &["ZealotsOath"]) {
        lines.push("Excess recovery applied to Energy Shield".to_string());
    }
    breakdown.borrow_mut().set_lines(regen_recovery_key, lines);
}

/// The energy shield recharge section (applied to life with Eldritch Battery-like mods).
fn energy_shield_recharge(db: &StoreRef, output: &OutputRef, breakdown: Option<&BreakdownRef>, recharge_base: f64) {
    let applies_to_life = db.flag(None, &["EnergyShieldRechargeAppliesToLife"]) && !db.flag(None, &["CannotRecoverLifeOutsideLeech"]);
    // `Flag(...) and not Flag(...)`: nil without the first flag, false when blocked.
    let applies_value = if db.flag(None, &["EnergyShieldRechargeAppliesToLife"]) { Value::Bool(applies_to_life) } else { Value::Nil };
    output.put("EnergyShieldRechargeAppliesToLife", applies_value);
    let applies_to_es = !(db.flag(None, &["NoEnergyShieldRecharge"]) || db.flag(None, &["CannotGainEnergyShield"]));
    output.put("EnergyShieldRechargeAppliesToEnergyShield", applies_to_es);

    if !applies_to_life && !applies_to_es {
        output.put("EnergyShieldRecharge", 0.0);
        return;
    }
    let inc = db.sum(ModType::Inc, None, &["EnergyShieldRecharge"]);
    let more = db.more(None, &["EnergyShieldRecharge"]);
    let targets = [(applies_to_life, "Life"), (applies_to_es, "EnergyShield")];
    for pool in targets.into_iter().filter_map(|(applies, pool)| applies.then_some(pool)) {
        recharge_pool(output, breakdown, pool, recharge_base, inc, more);
    }
    let data = pob_data::global();
    let recharge_delay_base = db
        .override_num(None, &["EnergyShieldRechargeBase"])
        .unwrap_or_else(|| data.misc_num("EnergyShieldRechargeDelay") + db.sum(ModType::Base, None, &["EnergyShieldRechargeFaster"]));
    let faster = 1.0 + db.sum(ModType::Inc, None, &["EnergyShieldRechargeFaster"]) / 100.0;
    let delay = recharge_delay_base / faster;
    output.put("EnergyShieldRechargeDelay", delay);
    if let Some(breakdown) = breakdown
        && delay != recharge_delay_base
    {
        breakdown.borrow_mut().set_lines("EnergyShieldRechargeDelay", vec![
            fmt("%.2fs ^8(base)", &[recharge_delay_base.into()]),
            fmt("/ %.2f ^8(faster start)", &[faster.into()]),
            fmt("= %.2fs", &[delay.into()]),
        ]);
    }
}

/// `output.<pool>Recharge` and its breakdown, for Life or Energy Shield.
fn recharge_pool(output: &OutputRef, breakdown: Option<&BreakdownRef>, pool: &str, recharge_base: f64, inc: f64, more: f64) {
    let key = format!("{pool}Recharge");
    let pool_value = output.num(pool);
    let rate_mod = output.num(&format!("{pool}RecoveryRateMod"));
    let recharge = pool_value * recharge_base * (1.0 + inc / 100.0) * more;
    output.put(key.clone(), round_to(recharge * rate_mod, 1));
    let Some(breakdown) = breakdown else { return };
    let mut lines = Vec::new();
    multi_chain(&mut lines, &Chain {
        label: Some("Recharge rate:".into()),
        base: Some(ChainLink::with_args("%.1f ^8(%.1f%% per second)", vec![(pool_value * recharge_base).into(), (recharge_base * 100.0).into()])),
        links: vec![ChainLink::new("%.2f ^8(increased/reduced)", 1.0 + inc / 100.0), ChainLink::new("%.2f ^8(more/less)", more)],
        total: Some(fmt("= %.1f ^8per second", &[recharge.into()])),
        ..Default::default()
    });
    multi_chain(&mut lines, &Chain {
        label: Some("Effective Recharge rate:".into()),
        base: Some(ChainLink::new("%.1f", recharge)),
        links: vec![ChainLink::new("%.2f ^8(recovery rate modifier)", rate_mod)],
        total: Some(fmt("= %.1f ^8per second", &[output.num(&key).into()])),
        ..Default::default()
    });
    breakdown.borrow_mut().set_lines(key, lines);
}

/// The base and per damage type recoup outputs and the physical damage pseudo recoup.
fn recoup(db: &StoreRef, output: &OutputRef, breakdown: Option<&BreakdownRef>) {
    output.put("anyRecoup", 0.0);
    for recoup_type in RECOUP_TYPES {
        let recoup = db.sum(ModType::Base, None, &[&format!("{recoup_type}Recoup")]);
        calc_recoup(output, breakdown, db, recoup, recoup_type, "");
        sacrosanctum(db, recoup_type, "", recoup);
    }
    for recoup_type in RECOUP_TYPES {
        for damage_type in DMG_TYPE_LIST {
            let recoup = db.sum(ModType::Base, None, &[&format!("{damage_type}{recoup_type}Recoup")]);
            calc_recoup(output, breakdown, db, recoup, recoup_type, damage_type);
            sacrosanctum(db, recoup_type, damage_type, recoup);
        }
    }
    for resource in RECOUP_TYPES {
        if db.flag(None, &[&format!("No{resource}Regen")]) || db.flag(None, &[&format!("CannotGain{resource}")]) {
            continue;
        }
        let pseudo_recoup = db.sum(ModType::Base, None, &[&format!("PhysicalDamageMitigated{resource}PseudoRecoup")]);
        if pseudo_recoup <= 0.0 {
            continue;
        }
        let duration_key = format!("PhysicalDamageMitigated{resource}PseudoRecoupDuration");
        let recoup_key = format!("PhysicalDamageMitigated{resource}PseudoRecoup");
        let mut duration = db.sum(ModType::Base, None, &[&duration_key]);
        if duration == 0.0 {
            duration = 4.0;
        }
        output.put(duration_key.clone(), duration);
        let inc = db.sum(ModType::Inc, None, &[&format!("{resource}Regen")]);
        let more = db.more(None, &[&format!("{resource}Regen")]);
        let rate_mod = output.num(&format!("{resource}RecoveryRateMod"));
        let value = pseudo_recoup * (1.0 + inc / 100.0) * more * rate_mod;
        output.put(recoup_key.clone(), value);
        output.put("anyRecoup", output.num("anyRecoup") + value);
        let Some(breakdown) = breakdown else { continue };
        let mut lines = Vec::new();
        if rate_mod != 1.0 || inc != 0.0 || more != 1.0 {
            lines.push(fmt("%d%% ^8(base)", &[pseudo_recoup.into()]));
            if inc != 0.0 || more != 1.0 {
                lines.push(fmt("* %.2f ^8(regeneration rate modifier)", &[((1.0 + inc / 100.0) * more).into()]));
            }
            if rate_mod != 1.0 {
                lines.push(fmt("* %.2f ^8(recovery rate modifier)", &[rate_mod.into()]));
            }
        }
        lines.push(fmt("= %.1f%% over %d seconds", &[value.into(), duration.into()]));
        breakdown.borrow_mut().set_lines(recoup_key, lines);
    }
}

/// Sacrosanctum: `Add<type>RecoupToEnergyShieldRecoup` replaces the energy shield recoup.
fn sacrosanctum(db: &StoreRef, recoup_type: &str, damage_type: &str, recoup: f64) {
    let flag = format!("Add{recoup_type}RecoupToEnergyShieldRecoup");
    if !db.flag(None, &[&flag]) {
        return;
    }
    let Some(row) = db.tabulate(Some(ModType::Flag), None, &[&flag]).into_iter().next() else { return };
    let mut m = Mod::new(format!("{damage_type}EnergyShieldRecoup"), ModType::Base, recoup);
    m.source = row.m.source.clone();
    db.replace_mod(m);
}

/// `calcRecoup(output, breakdown, modDB, recoup, recoupType, damageType)`.
fn calc_recoup(output: &OutputRef, breakdown: Option<&BreakdownRef>, db: &StoreRef, recoup: f64, recoup_type: &str, damage_type: &str) {
    let key = format!("{damage_type}{recoup_type}Recoup");
    let rate_mod = output.num(&format!("{recoup_type}RecoveryRateMod"));
    let value = recoup * rate_mod;
    output.put(key.clone(), value);
    output.put("anyRecoup", output.num("anyRecoup") + value);
    let Some(breakdown) = breakdown else { return };
    let four_second = db.flag(None, &[&format!("4Second{recoup_type}Recoup")]) || db.flag(None, &["4SecondRecoup"]);
    let seconds = Value::Num(if four_second { 4.0 } else { 8.0 });
    let lines = if rate_mod != 1.0 {
        vec![
            fmt("%d%% ^8(base)", &[recoup.into()]),
            fmt("* %.2f ^8(recovery rate modifier)", &[rate_mod.into()]),
            fmt("= %.1f%% over %d seconds", &[value.into(), seconds]),
        ]
    } else {
        vec![fmt("%d%% over %d seconds", &[value.into(), seconds])]
    };
    breakdown.borrow_mut().set_lines(key, lines);
}
