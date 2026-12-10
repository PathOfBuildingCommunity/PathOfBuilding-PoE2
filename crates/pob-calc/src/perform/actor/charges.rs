//! Charges (`doActorCharges`) and `calcs.actionSpeedMod`.

use std::rc::Rc;

use pob_core::ModType;

use super::src_mod;
use crate::calc_tools::mod_mult;
use crate::model::{ActorRef, Env};
use crate::mod_store::{ModCfg, StoreRef};

/// `doActorCharges(env, actor)`: current and maximum charges as outputs and multipliers.
pub(crate) fn do_actor_charges(env: &Env, actor: &ActorRef) {
    let mod_db = actor.mod_db();
    let output = actor.output();
    let db = &mod_db;
    let sum = |name: &str| db.sum(ModType::Base, None, &[name]);
    let flag = |name: &str| db.flag(None, &[name]);
    let over = |name: &str| db.override_num(None, &[name]);
    let duration = |name: &str| (sum("ChargeDuration") * mod_mult(db, None, &[name, "ChargeDuration"])).floor();

    let power_max = over("PowerChargesMax").unwrap_or_else(|| sum("PowerChargesMax").max(0.0));
    {
        let mut out = output.borrow_mut();
        out.set("PowerChargesMin", sum("PowerChargesMin").max(0.0));
        out.set("PowerChargesMax", power_max);
        out.set("PowerChargesDuration", duration("PowerChargesDuration"));
    }
    if flag("MaximumFrenzyChargesIsMaximumPowerCharges") {
        add_max_override(db, "MaximumFrenzyChargesIsMaximumPowerCharges", "FrenzyChargesMax", power_max);
    }
    let frenzy_max = over("FrenzyChargesMax").unwrap_or_else(|| {
        let base = if flag("MaximumFrenzyChargesIsMaximumPowerCharges") { power_max } else { sum("FrenzyChargesMax") };
        base.max(0.0)
    });
    {
        let mut out = output.borrow_mut();
        out.set("FrenzyChargesMin", sum("FrenzyChargesMin").max(0.0));
        out.set("FrenzyChargesMax", frenzy_max);
        out.set("FrenzyChargesDuration", duration("FrenzyChargesDuration"));
    }
    if flag("MaximumEnduranceChargesIsMaximumFrenzyCharges") {
        add_max_override(db, "MaximumEnduranceChargesIsMaximumFrenzyCharges", "EnduranceChargesMax", frenzy_max);
    }
    let party_endurance_max = env.party_members().and_then(|party| {
        if !party.mod_db().flag(None, &["PartyMemberMaximumEnduranceChargesEqualToYours"]) {
            return None;
        }
        party.output().borrow().get("EnduranceChargesMax")
    });
    let endurance_max = over("EnduranceChargesMax")
        .or(party_endurance_max)
        .unwrap_or_else(|| {
            if flag("MaximumEnduranceChargesIsMaximumFrenzyCharges") { frenzy_max } else { sum("EnduranceChargesMax") }
        })
        .max(0.0);

    let mut out = output.borrow_mut();
    let endurance_min = sum("EnduranceChargesMin").max(0.0);
    out.set("EnduranceChargesMin", endurance_min);
    out.set("EnduranceChargesMax", endurance_max);
    out.set("EnduranceChargesDuration", duration("EnduranceChargesDuration"));
    for name in ["SiphoningChargesMax", "ChallengerChargesMax", "BlitzChargesMax", "InspirationChargesMax", "CrabBarriersMax"] {
        out.set(name, sum(name).max(0.0));
    }
    let power_min = out.num("PowerChargesMin");
    let frenzy_min = out.num("FrenzyChargesMin");
    let derived_min = |equals: &str, is_max: &str, max: f64, min: f64| {
        if !flag(equals) {
            return 0.0;
        }
        if flag(is_max) { max } else { min }
    };
    let derived_max = |equals: &str, max: f64| if flag(equals) { max.max(0.0) } else { 0.0 };
    out.set(
        "BrutalChargesMin",
        derived_min("MinimumEnduranceChargesEqualsMinimumBrutalCharges", "MinimumEnduranceChargesIsMaximumEnduranceCharges", endurance_max, endurance_min)
            .max(0.0),
    );
    out.set("BrutalChargesMax", derived_max("MaximumEnduranceChargesEqualsMaximumBrutalCharges", endurance_max));
    out.set(
        "AbsorptionChargesMin",
        derived_min("MinimumPowerChargesEqualsMinimumAbsorptionCharges", "MinimumPowerChargesIsMaximumPowerCharges", power_max, power_min).max(0.0),
    );
    out.set("AbsorptionChargesMax", derived_max("MaximumPowerChargesEqualsMaximumAbsorptionCharges", power_max));
    out.set(
        "AfflictionChargesMin",
        derived_min("MinimumFrenzyChargesEqualsMinimumAfflictionCharges", "MinimumFrenzyChargesIsMaximumFrenzyCharges", frenzy_max, frenzy_min)
            .max(0.0),
    );
    out.set("AfflictionChargesMax", derived_max("MaximumFrenzyChargesEqualsMaximumAfflictionCharges", frenzy_max));
    out.set("BloodChargesMax", sum("BloodChargesMax").max(0.0));
    out.set("SpiritChargesMax", sum("SpiritChargesMax").max(0.0));

    for name in [
        "PowerCharges",
        "FrenzyCharges",
        "EnduranceCharges",
        "SiphoningCharges",
        "ChallengerCharges",
        "BlitzCharges",
        "InspirationCharges",
        "GhostShrouds",
        "BrutalCharges",
        "AbsorptionCharges",
        "AfflictionCharges",
        "BloodCharges",
        "SpiritCharges",
    ] {
        out.set(name, 0.0);
    }

    if flag("MinimumFrenzyChargesIsMaximumFrenzyCharges") {
        out.set("FrenzyChargesMin", frenzy_max);
    }
    if flag("MinimumEnduranceChargesIsMaximumEnduranceCharges") {
        out.set("EnduranceChargesMin", endurance_max);
    }
    if flag("MinimumPowerChargesIsMaximumPowerCharges") {
        out.set("PowerChargesMin", power_max);
    }
    if flag("Condition:UsePowerCharges") {
        out.set("PowerCharges", over("PowerCharges").unwrap_or(power_max));
    }
    // Absorption, Affliction and Brutal Charges have no config entry of their own; they take
    // the configured charges they convert from.
    if flag("PowerChargesConvertToAbsorptionCharges") {
        let value = out.num("PowerCharges").max(out.num("AbsorptionChargesMax").min(out.num("AbsorptionChargesMin")));
        out.set("AbsorptionCharges", value);
        out.set("PowerCharges", 0.0);
    } else {
        let value = out.num("PowerCharges").max(power_max.min(out.num("PowerChargesMin")));
        out.set("PowerCharges", value);
    }
    let removable_power = (out.num("PowerCharges") - out.num("PowerChargesMin")).max(0.0);
    let extra_consumable_power = if removable_power > 0.0 {
        let cfg: Option<ModCfg> = actor.main_skill().map(|s| s.skill_cfg().clone());
        db.sum(ModType::Base, cfg.as_ref(), &["Multiplier:ExtraConsumablePowerCharges"])
    } else {
        0.0
    };
    out.set("RemovablePowerCharges", removable_power + extra_consumable_power);
    if flag("Condition:UseFrenzyCharges") {
        out.set("FrenzyCharges", over("FrenzyCharges").unwrap_or(frenzy_max));
    }
    if flag("FrenzyChargesConvertToAfflictionCharges") {
        let value = out.num("FrenzyCharges").max(out.num("AfflictionChargesMax").min(out.num("AfflictionChargesMin")));
        out.set("AfflictionCharges", value);
        out.set("FrenzyCharges", 0.0);
    } else {
        let value = out.num("FrenzyCharges").max(frenzy_max.min(out.num("FrenzyChargesMin")));
        out.set("FrenzyCharges", value);
    }
    let removable_frenzy = (out.num("FrenzyCharges") - out.num("FrenzyChargesMin")).max(0.0);
    out.set("RemovableFrenzyCharges", removable_frenzy);
    if flag("Condition:UseEnduranceCharges") {
        out.set("EnduranceCharges", over("EnduranceCharges").unwrap_or(endurance_max));
    }
    if flag("EnduranceChargesConvertToBrutalCharges") {
        let value = out.num("EnduranceCharges").max(out.num("BrutalChargesMax").min(out.num("BrutalChargesMin")));
        out.set("BrutalCharges", value);
        out.set("EnduranceCharges", 0.0);
    } else {
        let value = out.num("EnduranceCharges").max(endurance_max.min(out.num("EnduranceChargesMin")));
        out.set("EnduranceCharges", value);
    }
    let removable_endurance = (out.num("EnduranceCharges") - out.num("EnduranceChargesMin")).max(0.0);
    out.set("RemovableEnduranceCharges", removable_endurance);
    if flag("UseSiphoningCharges") {
        let value = over("SiphoningCharges").unwrap_or(out.num("SiphoningChargesMax"));
        out.set("SiphoningCharges", value);
    }
    if flag("UseChallengerCharges") {
        let value = over("ChallengerCharges").unwrap_or(out.num("ChallengerChargesMax"));
        out.set("ChallengerCharges", value);
    }
    if flag("UseBlitzCharges") {
        let value = over("BlitzCharges").unwrap_or(out.num("BlitzChargesMax"));
        out.set("BlitzCharges", value);
    }
    if Rc::ptr_eq(actor, &env.player) {
        let value = over("InspirationCharges").unwrap_or(out.num("InspirationChargesMax"));
        out.set("InspirationCharges", value);
    }
    if flag("UseGhostShrouds") {
        out.set("GhostShrouds", over("GhostShrouds").unwrap_or(3.0));
    }
    let blood_max = out.num("BloodChargesMax");
    out.set("BloodCharges", over("BloodCharges").unwrap_or(blood_max).min(blood_max));
    let spirit = over("SpiritCharges").unwrap_or(0.0).min(out.num("SpiritChargesMax"));
    out.set("SpiritCharges", spirit);
    let crab_max = out.num("CrabBarriersMax");
    out.set("CrabBarriers", over("CrabBarriers").unwrap_or(crab_max).min(crab_max));
    if flag("HaveMaximumPowerCharges") {
        out.set("PowerCharges", power_max);
    }
    if flag("HaveMaximumFrenzyCharges") {
        out.set("FrenzyCharges", frenzy_max);
    }
    if flag("HaveMaximumEnduranceCharges") {
        out.set("EnduranceCharges", endurance_max);
    }
    let total = out.num("PowerCharges") + out.num("FrenzyCharges") + out.num("EnduranceCharges");
    out.set("TotalCharges", total);
    let removable_total = out.num("RemovableEnduranceCharges") + out.num("RemovableFrenzyCharges") + out.num("RemovablePowerCharges");
    out.set("RemovableTotalCharges", removable_total);
    for (multiplier, stat) in [
        ("PowerCharge", "PowerCharges"),
        ("PowerChargeMax", "PowerChargesMax"),
        ("RemovablePowerCharge", "RemovablePowerCharges"),
        ("FrenzyCharge", "FrenzyCharges"),
        ("RemovableFrenzyCharge", "RemovableFrenzyCharges"),
        ("EnduranceCharge", "EnduranceCharges"),
        ("RemovableEnduranceCharge", "RemovableEnduranceCharges"),
        ("TotalCharges", "TotalCharges"),
        ("RemovableTotalCharges", "RemovableTotalCharges"),
        ("SiphoningCharge", "SiphoningCharges"),
        ("ChallengerCharge", "ChallengerCharges"),
        ("BlitzCharge", "BlitzCharges"),
        ("InspirationCharge", "InspirationCharges"),
        ("GhostShroud", "GhostShrouds"),
        ("CrabBarrier", "CrabBarriers"),
        ("BrutalCharge", "BrutalCharges"),
        ("AbsorptionCharge", "AbsorptionCharges"),
        ("AfflictionCharge", "AfflictionCharges"),
        ("BloodCharge", "BloodCharges"),
        ("SpiritCharge", "SpiritCharges"),
    ] {
        db.set_multiplier(multiplier, out.num(stat));
    }
}

/// `<target> OVERRIDE <value>` from the flag mod's source, unless that source already
/// overrides the maximum.
fn add_max_override(db: &StoreRef, flag_name: &str, target: &str, value: f64) {
    let source = first_mod_source(db, flag_name);
    let cfg = source.split(':').find(|s| !s.is_empty()).map(ModCfg::source).unwrap_or_default();
    if !db.has_mod(ModType::Override, Some(&cfg), &[target]) {
        db.add_mod(src_mod(target, ModType::Override, value, &source));
    }
}

/// `modDB.mods[name][1].source`. The Lua only reads the database's own storage (and errors
/// when the flag comes from a parent); the parents are searched here instead of failing.
fn first_mod_source(db: &StoreRef, name: &str) -> String {
    let mut store = Some(db.clone());
    while let Some(current) = store {
        if let Some(m) = current.mods_named(name).first() {
            return m.source.clone().unwrap_or_default();
        }
        store = current.parent();
    }
    String::new()
}

/// `calcs.actionSpeedMod(actor)`: the action speed multiplier, after slows, Temporal Chains'
/// cap and minimum/maximum action speed.
pub fn action_speed_mod(actor: &ActorRef) -> f64 {
    let mod_db = actor.mod_db();
    let minimum_action_speed = mod_db.max(None, &["MinimumActionSpeed"]).unwrap_or(0.0);
    let maximum_action_speed_reduction = mod_db.max(None, &["MaximumActionSpeedReduction"]);
    let (action_speed_sum, temp_chains_sum) = if mod_db.flag(None, &["UnaffectedBySlows"]) {
        (
            mod_db.sum_positive_values(ModType::Inc, None, "ActionSpeed"),
            mod_db.sum_positive_values(ModType::Inc, None, "TemporalChainsActionSpeed"),
        )
    } else {
        (mod_db.sum(ModType::Inc, None, &["ActionSpeed"]), mod_db.sum(ModType::Inc, None, &["TemporalChainsActionSpeed"]))
    };
    let cap = pob_data::global().misc_num("TemporalChainsEffectCap");
    let mut action_speed_mod = 1.0 + ((-cap).max(temp_chains_sum) + action_speed_sum) / 100.0;
    action_speed_mod = (minimum_action_speed / 100.0).max(action_speed_mod);
    if let Some(reduction) = maximum_action_speed_reduction {
        action_speed_mod = ((100.0 - reduction) / 100.0).min(action_speed_mod);
    }
    action_speed_mod
}
