//! Damage reduction, movement and weapon swap speed, recovery on block, avoidances and
//! ailments on self: the end of `calcs.defence`.

use pob_core::common::round_to;
use pob_core::{Mod, ModType};

use super::{DMG_TYPE_LIST, OutputAccess, data_string_list, is_elemental};
use crate::breakdown::{Chain, ChainLink, fmt, mod_breakdown, multi_chain};
use crate::calc_tools;
use crate::model::ActorRef;

/// The sections of `calcs.defence` from damage reduction to the end.
pub(super) fn misc(actor: &ActorRef, spell_suppression_chance: f64) {
    let db = actor.mod_db();
    let enemy_db = actor.enemy().expect("actor has an enemy").mod_db();
    let output = actor.output();
    let breakdown = actor.breakdown();
    let data = pob_data::global();
    let damage_reduction_cap = data.misc_num("DamageReductionCap");
    let avoid_chance_cap = data.misc_num("AvoidChanceCap");

    output.put("DamageReductionMax", db.max(None, &["DamageReductionMax"]).unwrap_or(damage_reduction_cap));
    db.add_mod(Mod::new("ArmourAppliesToPhysicalDamageTaken", ModType::Base, 100.0));
    for damage_type in DMG_TYPE_LIST {
        let type_max = db.max(None, &[&format!("{damage_type}DamageReductionMax")]).unwrap_or(damage_reduction_cap).min(output.num("DamageReductionMax"));
        output.put(format!("{damage_type}DamageReductionMax"), type_max);

        let reduction = format!("{damage_type}DamageReduction");
        let names: Vec<&str> = if is_elemental(damage_type) { vec![&reduction, "ElementalDamageReduction"] } else { vec![&reduction] };
        let base = db.sum(ModType::Base, None, &names).max(0.0);
        let global_max = base.min(type_max).min(type_max);
        output.put(format!("Base{damage_type}DamageReduction"), global_max);

        let base_when_hit = global_max + db.sum(ModType::Base, None, &[&format!("{damage_type}DamageReductionWhenHit")]);
        output.put(format!("Base{damage_type}DamageReductionWhenHit"), base_when_hit.min(type_max).min(type_max));
    }

    let movement_speed_mod = db.override_num(None, &["MovementSpeed"]).unwrap_or_else(|| {
        if db.flag(None, &["MovementSpeedEqualHighestLinkedPlayers"]) {
            actor.party_members().map_or(0.0, |p| p.output().num("MovementSpeedMod"))
        } else {
            round_to((1.0 + db.sum(ModType::Base, None, &["MovementSpeed"])) * calc_tools::mod_mult(&db, None, &["MovementSpeed"]), 3)
        }
    });
    output.put("MovementSpeedMod", movement_speed_mod);
    if db.flag(None, &["MovementSpeedCannotBeBelowBase"]) {
        output.put("MovementSpeedMod", output.num("MovementSpeedMod").max(1.0));
    }
    let movement_speed_mod = output.num("MovementSpeedMod");
    let action_speed_mod = output.num("ActionSpeedMod");
    output.put("EffectiveMovementSpeedMod", round_to(movement_speed_mod * action_speed_mod, 3));
    if let Some(breakdown) = &breakdown {
        let mut lines = Vec::new();
        multi_chain(&mut lines, &Chain {
            links: vec![
                ChainLink::new("%.3f ^8(movement speed modifier)", movement_speed_mod),
                ChainLink::new("%.2f ^8(action speed modifier)", action_speed_mod),
            ],
            total: Some(fmt("= %.3f ^8(effective movement speed modifier)", &[output.num("EffectiveMovementSpeedMod").into()])),
            ..Default::default()
        });
        breakdown.borrow_mut().set_lines("EffectiveMovementSpeedMod", lines);
    }

    if enemy_db.flag(None, &["Blind"]) {
        output.put("BlindEffectMod", calc_tools::mod_mult(&enemy_db, None, &["BlindEffect", "BuffEffectOnSelf"]) * 100.0);
    }

    let weapon_swap_speed = db.sum(ModType::Base, None, &["WeaponSwapSpeed"]);
    let weapon_swap_speed_mod = calc_tools::mod_mult(&db, None, &["WeaponSwapSpeed"]);
    output.put("WeaponSwapSpeedMod", weapon_swap_speed_mod);
    output.put("WeaponSwapSpeed", weapon_swap_speed / weapon_swap_speed_mod);

    output.put("LifeOnBlock", 0.0);
    output.put("LifeOnSuppress", 0.0);
    if !db.flag(None, &["CannotRecoverLifeOutsideLeech"]) {
        output.put("LifeOnBlock", db.sum(ModType::Base, None, &["LifeOnBlock"]));
        output.put("LifeOnSuppress", db.sum(ModType::Base, None, &["LifeOnSuppress"]));
    }
    for key in ["ManaOnBlock", "WardOnBlock", "EnergyShieldOnBlock", "EnergyShieldOnSpellBlock", "EnergyShieldOnSuppress"] {
        output.put(key, db.sum(ModType::Base, None, &[key]));
    }

    output.put("specificTypeAvoidance", false);
    for damage_type in DMG_TYPE_LIST {
        let key = format!("Avoid{damage_type}DamageChance");
        let chance = db.sum(ModType::Base, None, &[&key]).min(avoid_chance_cap);
        output.put(key, chance);
        if chance > 0.0 {
            output.put("specificTypeAvoidance", true);
        }
    }
    output.put("AvoidProjectilesChance", db.sum(ModType::Base, None, &["AvoidProjectilesChance"]).min(avoid_chance_cap));
    output.put("AvoidAllDamageFromHitsChance", db.sum(ModType::Base, None, &["AvoidAllDamageFromHitsChance"]).min(avoid_chance_cap));
    let immune_or = |flag: &str, avoid: &str| if db.flag(None, &[flag]) { 100.0 } else { db.sum(ModType::Base, None, &[avoid]).min(100.0) };
    output.put("BlindAvoidChance", immune_or("BlindImmune", "AvoidBlind"));
    output.put("ImpaleAvoidChance", immune_or("ImpaleImmune", "AvoidImpale"));
    output.borrow_mut().set_flag("CorruptedBloodImmunity", db.flag(None, &["CorruptedBloodImmune"]));
    output.borrow_mut().set_flag("MaimImmunity", db.flag(None, &["MaimImmune"]));
    output.borrow_mut().set_flag("HinderImmunity", db.flag(None, &["HinderImmune"]));
    output.borrow_mut().set_flag("KnockbackImmunity", db.flag(None, &["KnockbackImmune"]));

    if db.flag(None, &["SpellSuppressionAppliesToAilmentAvoidance"]) {
        let percent = db.sum(ModType::Base, None, &["SpellSuppressionAppliesToAilmentAvoidancePercent"]) / 100.0;
        db.add_mod(Mod::new("AvoidElementalAilments", ModType::Base, (percent * spell_suppression_chance).floor()).with_source("Ancestral Vision"));
    }

    let shock_avoid_applies_to_all = db.flag(None, &["ShockAvoidAppliesToElementalAilments"]);
    if shock_avoid_applies_to_all {
        let base = db.sum(ModType::Base, None, &["AvoidShock"]);
        if base != 0.0 {
            db.add_mod(Mod::new("AvoidShockAppliesToElementalAilments", ModType::Base, base).with_source("Stormshroud"));
        }
    }

    output.put("AilmentThreshold", calc_tools::val(&db, "AilmentThreshold", None));
    let non_elemental = data_string_list("nonElementalAilmentTypeList");
    let elemental = data_string_list("elementalAilmentTypeList");
    for ailment in &non_elemental {
        let chance = if db.flag(None, &[&format!("{ailment}Immune")]) {
            100.0
        } else {
            db.sum(ModType::Base, None, &[&format!("Avoid{ailment}"), "AvoidAilments"]).min(100.0).floor()
        };
        output.put(format!("{ailment}AvoidChance"), chance);
    }
    for ailment in &elemental {
        let shock_avoid_applies = shock_avoid_applies_to_all && ailment != "Shock";
        let chance = if db.flag(None, &[&format!("{ailment}Immune"), "ElementalAilmentImmune"]) {
            100.0
        } else {
            let shock = if shock_avoid_applies { db.sum(ModType::Base, None, &["AvoidShock"]) } else { 0.0 };
            (db.sum(ModType::Base, None, &[&format!("Avoid{ailment}"), "AvoidAilments", "AvoidElementalAilments"]) + shock).min(100.0).floor()
        };
        output.put(format!("{ailment}AvoidChance"), chance);
    }

    output.put("CurseAvoidChance", immune_or("CurseImmune", "AvoidCurse"));
    output.put("SilenceAvoidChance", if db.flag(None, &["SilenceImmune"]) { 100.0 } else { output.num("CurseAvoidChance") });
    output.put("CritExtraDamageReduction", db.sum(ModType::Base, None, &["ReduceCritExtraDamage"]).min(100.0));
    output.put("LightRadiusMod", calc_tools::mod_mult(&db, None, &["LightRadius"]));
    if let Some(breakdown) = &breakdown {
        breakdown.borrow_mut().set("LightRadiusMod", mod_breakdown(&db, None, &["LightRadius"]));
    }
    let effect_on_self = |name: &str| db.more(None, &[name]) * (100.0 + db.sum(ModType::Inc, None, &[name]));
    output.put("CurseEffectOnSelf", effect_on_self("CurseEffectOnSelf").max(0.0));
    output.put("ExposureEffectOnSelf", effect_on_self("ExposureEffectOnSelf"));
    output.put("WitherEffectOnSelf", effect_on_self("WitherEffectOnSelf"));

    let debuff_expiration_rate = db.sum(ModType::Base, None, &["SelfDebuffExpirationRate"]);
    let debuff_expiration_modifier = 10000.0 / (100.0 + debuff_expiration_rate);
    output.put("DebuffExpirationRate", debuff_expiration_rate);
    output.put("DebuffExpirationModifier", debuff_expiration_modifier);
    output.put("showDebuffExpirationModifier", debuff_expiration_modifier != 100.0);
    output.put("SelfBlindDuration", effect_on_self("SelfBlindDuration") * debuff_expiration_modifier / 100.0);

    let ignite_applies_to_all = db.flag(None, &["IgniteDurationAppliesToElementalAilments"]);
    if ignite_applies_to_all {
        let inc = db.sum(ModType::Inc, None, &["SelfIgniteDuration"]);
        let more = db.more(None, &["SelfIgniteDuration"]);
        if inc != 0.0 {
            db.add_mod(Mod::new("SelfIgniteDurationToElementalAilments", ModType::Inc, inc).with_source("Firesong"));
        }
        if more != 1.0 {
            db.add_mod(Mod::new("SelfIgniteDurationToElementalAilments", ModType::More, more).with_source("Firesong"));
        }
    }

    let expiration = |ailment: &str| 100.0 + debuff_expiration_rate + db.sum(ModType::Base, None, &[&format!("Self{ailment}DebuffExpirationRate")]);
    for ailment in &non_elemental {
        let duration = format!("Self{ailment}Duration");
        let more = db.more(None, &[&duration, "SelfAilmentDuration"]);
        let inc = (100.0 + db.sum(ModType::Inc, None, &[&duration, "SelfAilmentDuration"])) * 100.0;
        output.put(duration.clone(), inc * more / expiration(ailment));
    }
    for ailment in &elemental {
        let ignite_applies = ignite_applies_to_all && ailment != "Ignite";
        let duration = format!("Self{ailment}Duration");
        let names = [duration.as_str(), "SelfAilmentDuration", "SelfElementalAilmentDuration"];
        let more = db.more(None, &names) * if ignite_applies { db.more(None, &["SelfIgniteDuration"]) } else { 1.0 };
        let ignite_inc = if ignite_applies { db.sum(ModType::Inc, None, &["SelfIgniteDuration"]) } else { 0.0 };
        let inc = (100.0 + db.sum(ModType::Inc, None, &names) + ignite_inc) * 100.0;
        output.put(duration.clone(), more * inc / expiration(ailment));
    }
    for ailment in data_string_list("ailmentTypeList") {
        let magnitude_names = [format!("Enemy{ailment}Magnitude"), "AilmentMagnitude".to_string()];
        let magnitude_names: Vec<&str> = magnitude_names.iter().map(String::as_str).collect();
        let magnitude = if db.flag(None, &[&format!("Condition:{ailment}edSelf")]) {
            calc_tools::mod_mult(&db, None, &magnitude_names)
        } else {
            calc_tools::mod_mult(&enemy_db, None, &magnitude_names)
        };
        let effect = calc_tools::mod_mult(&db, None, &[&format!("Self{ailment}Effect")]) * magnitude * 100.0;
        output.put(format!("Self{ailment}Effect"), effect);
    }
}
