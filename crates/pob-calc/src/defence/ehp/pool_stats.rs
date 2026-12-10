//! The pool sections of `calcs.buildDefenceEstimations`: stun, recoverable life, life
//! loss prevention, energy shield bypass, Mind over Matter, guard, aegis, allies taking
//! damage before you, Vaal Arctic Armour and the total pools.

use std::rc::Rc;

use pob_core::ModType;
use pob_core::lua_fmt::num_to_string;

use super::pools::calc_life_hit_pool_with_loss_prevention;
use super::{Ctx, DMG_TYPES, color, is_elemental};
use crate::breakdown::fmt;
use crate::calc_tools;
use crate::mod_store::ModCfg;

/// Stun threshold, stun avoidance, stun and block durations and the chance to be stunned.
pub(super) fn stun(ctx: &Ctx) {
    let o = &ctx.out;
    let data = pob_data::global();
    let (mut stun_threshold_base, mut stun_threshold_source) = if ctx.flag(&["StunThresholdBasedOnEnergyShieldInsteadOfLife"]) {
        let mult = ctx.sum(ModType::Base, &["StunThresholdEnergyShieldPercent"]);
        (o.num("EnergyShield") * mult / 100.0, format!("{}% of Energy Shield", num_to_string(mult)))
    } else if ctx.flag(&["StunThresholdBasedOnManaInsteadOfLife"]) {
        let mult = ctx.sum(ModType::Base, &["StunThresholdManaPercent"]);
        (o.num("Mana") * mult / 100.0, format!("{}% of Mana", num_to_string(mult)))
    } else if ctx.flag(&["ChaosInoculation"]) {
        (ctx.sum(ModType::Base, &["Life"]), "Life before Chaos Inoculation".to_string())
    } else {
        (o.num("Life"), "Life".to_string())
    };
    if ctx.flag(&["AddESToStunThreshold"]) {
        let es_mult = ctx.sum(ModType::Base, &["ESToStunThresholdPercent"]);
        stun_threshold_base += o.num("EnergyShield") * es_mult / 100.0;
        stun_threshold_source = format!("{stun_threshold_source} and {}% of Energy Shield", num_to_string(es_mult));
    }
    let stun_threshold_inc = 1.0 + ctx.sum(ModType::Inc, &["StunThreshold"]) / 100.0;
    let stun_threshold_more = ctx.mod_db.more(None, &["StunThreshold"]);
    let stun_threshold_mod_base = ctx.sum(ModType::Base, &["StunThreshold"]);
    let stun_threshold = (stun_threshold_base + stun_threshold_mod_base) * stun_threshold_inc * stun_threshold_more;
    o.set("StunThreshold", stun_threshold);

    let mut not_avoid_chance = if ctx.flag(&["StunImmune"]) { 0.0 } else { 100.0 - ctx.sum(ModType::Base, &["AvoidStun"]).min(100.0) };
    if o.num("EnergyShield") > o.num("totalTakenHit") && !ctx.env.mod_db.flag(None, &["EnergyShieldProtectsMana"]) {
        not_avoid_chance *= 0.5;
    }
    let stun_avoid_chance = 100.0 - not_avoid_chance;
    o.set("StunAvoidChance", stun_avoid_chance);

    if ctx.bd.is_some() {
        let mut lines = vec![fmt("%d ^8(base from %s)", &[stun_threshold_base.into(), stun_threshold_source.into()])];
        for source in ["Tree", "Item", "Skill"] {
            let source_val = ctx.mod_db.sum(ModType::Base, Some(&ModCfg::source(source)), &["StunThreshold"]);
            if source_val > 0.0 {
                lines.push(fmt("+ %d ^8(base from %s)", &[source_val.into(), source.into()]));
            }
        }
        if stun_threshold_inc != 1.0 {
            lines.push(fmt("* %.2f ^8(increased threshold)", &[stun_threshold_inc.into()]));
        }
        if stun_threshold_more != 1.0 {
            lines.push(fmt("* %.2f ^8(more threshold)", &[stun_threshold_more.into()]));
        }
        if stun_threshold_inc != 1.0 || stun_threshold_more != 1.0 {
            lines.push(fmt("= %d", &[stun_threshold.into()]));
        }
        ctx.bd_lines("StunThreshold", lines);
        ctx.bd_lines("StunAvoidChance", vec![
            format!("{}NOTE: Having any energy shield when the hit occurs grants 50% chance to avoid stun.", color::CUSTOM),
            format!("{}POB only applies this modifier when ES > Total incoming damage.", color::CUSTOM),
        ]);
    }
    if stun_avoid_chance >= 100.0 {
        o.set("StunDuration", 0.0);
        o.set("BlockDuration", 0.0);
        ctx.bd_lines("StunDuration", vec!["Cannot be Stunned".into()]);
        ctx.bd_lines("BlockDuration", vec!["Cannot be Stunned".into()]);
    } else {
        let stun_duration = 1.0 + ctx.sum(ModType::Inc, &["StunDuration"]) / 100.0;
        let is_minion = ctx.env.minion().is_some_and(|m| Rc::ptr_eq(&m, ctx.actor));
        let base_stun_duration = if is_minion {
            ctx.override_num("StunDuration").unwrap_or_else(|| data.misc_num("MinionBaseStunDuration"))
        } else {
            data.misc_num("StunBaseDuration")
        };
        let stun_recovery = 1.0 + ctx.sum(ModType::Inc, &["StunRecovery"]) / 100.0;
        let stun_and_block_recovery = 1.0 + ctx.sum(ModType::Inc, &["StunRecovery", "BlockRecovery"]) / 100.0;
        let tick_rate = data.misc_num("ServerTickRate");
        let stun = (base_stun_duration * stun_duration / stun_recovery * tick_rate).ceil() / tick_rate;
        let block = (base_stun_duration * stun_duration / stun_and_block_recovery * tick_rate).ceil() / tick_rate;
        o.set("StunDuration", stun);
        o.set("BlockDuration", block);
        if ctx.bd.is_some() {
            let mut stun_lines = vec![fmt("%.2fs ^8(base)", &[base_stun_duration.into()])];
            let mut block_lines = stun_lines.clone();
            if stun_duration != 1.0 {
                stun_lines.push(fmt("* %.2f ^8(increased duration)", &[stun_duration.into()]));
                block_lines.push(fmt("* %.2f ^8(increased duration)", &[stun_duration.into()]));
            }
            if stun_recovery != 1.0 {
                stun_lines.push(fmt("/ %.2f ^8(increased/reduced recovery)", &[stun_recovery.into()]));
            }
            if stun_and_block_recovery != 1.0 {
                block_lines.push(fmt("/ %.2f ^8(increased/reduced block recovery)", &[stun_and_block_recovery.into()]));
            }
            stun_lines.push("rounded up to nearest server tick".into());
            stun_lines.push(fmt("= %.2fs", &[stun.into()]));
            block_lines.push("rounded up to nearest server tick".into());
            block_lines.push(fmt("= %.2fs", &[block.into()]));
            ctx.bd_lines("StunDuration", stun_lines);
            ctx.bd_lines("BlockDuration", block_lines);
        }
    }
    o.set("InterruptStunAvoidChance", ctx.sum(ModType::Base, &["AvoidInterruptStun"]).min(100.0));
    let mut effective_enemy_damage = o.num("totalTakenHit") + o.num("PhysicalTakenHit") * 0.25;
    // The second branch is unreachable as written in the Lua: any category other than
    // "Average" takes the first one.
    if ctx.category != "Average" {
        effective_enemy_damage = effective_enemy_damage * data.misc_num("PhysicalStunMult") * (1.0 + data.misc_num("MeleeStunMult") * 3.0) / 4.0;
    } else if ctx.category != "Melee" {
        effective_enemy_damage *= data.misc_num("PhysicalStunMult");
    }
    let base_stun_chance = (data.misc_num("StunBaseMult") * effective_enemy_damage / stun_threshold).min(100.0);
    let min_stun_chance = data.misc_num("MinStunChanceNeeded");
    let self_stun_chance = (if base_stun_chance > min_stun_chance { base_stun_chance } else { 0.0 }) * not_avoid_chance / 100.0;
    o.set("SelfStunChance", self_stun_chance);
    if ctx.bd.is_some() {
        let mut lines = vec![
            fmt("%d%% ^8(stun multiplier)", &[data.misc_num("StunBaseMult").into()]),
            fmt("* %.1f ^8(effective enemy stun damage)", &[effective_enemy_damage.into()]),
            fmt("/ %d ^8(stun threshold)", &[stun_threshold.into()]),
        ];
        if base_stun_chance < min_stun_chance {
            lines.push(fmt("= %.2f%%", &[base_stun_chance.into()]));
            lines.push(fmt("Stun Chance has to be more than %d%% to stun.", &[min_stun_chance.into()]));
        } else {
            if not_avoid_chance != 100.0 {
                lines.push(fmt("* %.2f ^8(1 - chance to avoid stun)", &[(not_avoid_chance / 100.0).into()]));
            }
            lines.push(fmt("= %.2f%%", &[self_stun_chance.into()]));
        }
        ctx.bd_lines("SelfStunChance", lines);
    }
}

/// Life Recoverable.
pub(super) fn life_recoverable(ctx: &Ctx) {
    let o = &ctx.out;
    let mut recoverable = o.num("LifeUnreserved");
    if ctx.config_flag("conditionLowLife") {
        let threshold = o.get("LowLifePercentage").unwrap_or_else(|| pob_data::global().misc_num("LowPoolThreshold"));
        recoverable = (o.num("Life") * threshold / 100.0).min(o.num("LifeUnreserved"));
        if recoverable < o.num("LifeUnreserved") {
            o.set("CappingLife", true);
        }
    }
    if ctx.flag(&["DamageInsteadReservesLife"]) {
        recoverable = (o.num("LifeCancellableReservation") / 100.0) * o.num("Life");
    }
    o.set("LifeRecoverable", recoverable.max(1.0));
}

/// Life loss prevented and taken over 4 seconds (and Petrified Blood).
pub(super) fn prevented_life_loss(ctx: &Ctx) {
    let o = &ctx.out;
    let recoverable = o.num("LifeRecoverable");
    let prevented_life_loss = ctx.sum(ModType::Base, &["LifeLossPrevented"]).min(100.0);
    o.set("preventedLifeLoss", prevented_life_loss);
    let initial_life_loss_below_half_prevented = ctx.sum(ModType::Base, &["LifeLossBelowHalfPrevented"]);
    let below_half = (1.0 - prevented_life_loss / 100.0) * initial_life_loss_below_half_prevented;
    o.set("preventedLifeLossBelowHalf", below_half);
    let mut portion_life = 1.0;
    let total = if !ctx.config_flag("conditionLowLife") {
        portion_life = (o.num("Life") * 0.5 / recoverable).min(1.0);
        prevented_life_loss + below_half * portion_life
    } else {
        prevented_life_loss + below_half
    };
    o.set("preventedLifeLossTotal", total);
    o.set(
        "LifeHitPool",
        calc_life_hit_pool_with_loss_prevention(recoverable, o.num("Life"), prevented_life_loss, initial_life_loss_below_half_prevented),
    );

    if ctx.bd.is_none() {
        return;
    }
    let mut lines = vec!["Total life protected:".to_string()];
    if prevented_life_loss != 0.0 {
        lines.push(fmt("%.2f ^8(portion taken over 4 seconds instead)", &[(prevented_life_loss / 100.0).into()]));
    }
    let plus = if prevented_life_loss != 0.0 { "+ " } else { "" };
    if below_half != 0.0 {
        if portion_life != 1.0 {
            if prevented_life_loss != 0.0 {
                lines.push(String::new());
            }
            lines.push(fmt(
                "%s%.2f ^8(initial portion taken by petrified blood)",
                &[plus.into(), (initial_life_loss_below_half_prevented / 100.0).into()],
            ));
            if prevented_life_loss != 0.0 {
                lines.push(fmt("* %.2f ^8(portion not already taken over time)", &[(1.0 - prevented_life_loss / 100.0).into()]));
            }
            lines.push(fmt("* %.2f ^8(portion of life on low life)", &[portion_life.into()]));
            lines.push(fmt("= %.2f ^8(final portion taken by petrified blood)", &[(below_half * portion_life / 100.0).into()]));
            lines.push(String::new());
        } else {
            let portion = if prevented_life_loss != 0.0 { "initial portion" } else { "portion" };
            lines.push(fmt(
                "%s%.2f ^8(%s taken by petrified blood)",
                &[plus.into(), (initial_life_loss_below_half_prevented / 100.0).into(), portion.into()],
            ));
            if prevented_life_loss != 0.0 {
                lines.push(fmt("* %.2f ^8(portion not already taken over time)", &[(1.0 - prevented_life_loss / 100.0).into()]));
                lines.push(fmt("= %.2f ^8(final portion taken by petrified blood)", &[(below_half / 100.0).into()]));
            }
        }
    }
    lines.push(fmt("%.2f ^8(portion taken from life)", &[(1.0 - total / 100.0).into()]));
    ctx.bd_lines("preventedLifeLossTotal", lines);
}

/// Energy Shield bypass.
pub(super) fn energy_shield_bypass(ctx: &Ctx) {
    let o = &ctx.out;
    o.set("AnyBypass", false);
    o.set("MinimumBypass", 100.0);
    for damage_type in DMG_TYPES {
        let key = format!("{damage_type}EnergyShieldBypass");
        let bypass = if ctx.flag(&["UnblockedDamageDoesBypassES"]) {
            o.set("AnyBypass", true);
            100.0
        } else {
            let bypass = ctx.override_num(&key).unwrap_or_else(|| ctx.sum(ModType::Base, &[&key]));
            if bypass != 0.0 {
                o.set("AnyBypass", true);
            }
            bypass
        };
        let bypass = bypass.min(100.0).max(0.0);
        o.set(&key, bypass);
        o.set("MinimumBypass", o.num("MinimumBypass").min(bypass));
    }
}

/// Mind over Matter: the life pool extended by mana, shared and per damage type.
pub(super) fn mind_over_matter(ctx: &Ctx) {
    let o = &ctx.out;
    o.set("ehpSectionAnySpecificTypes", false);
    o.set("OnlySharedMindOverMatter", false);
    o.set("AnySpecificMindOverMatter", false);
    let shared = ctx.sum(ModType::Base, &["DamageTakenFromManaBeforeLife"]).min(100.0);
    o.set("sharedMindOverMatter", shared);
    let es_protects_mana = ctx.flag(&["EnergyShieldProtectsMana"]);
    if shared > 0.0 {
        o.set("OnlySharedMindOverMatter", true);
        let mut source_pool = o.get("ManaUnreserved").unwrap_or(0.0).max(0.0);
        let mut source_hit_pool = source_pool;
        let mut mana_text = "unreserved mana".to_string();
        let es_bypass = o.num("MinimumBypass") / 100.0;
        if es_protects_mana && es_bypass < 1.0 {
            mana_text.push_str(" + non-bypassed energy shield");
            if es_bypass > 0.0 {
                let mana_protected = (source_pool / es_bypass - source_pool).min(o.num("EnergyShieldRecoveryCap"));
                source_pool = (source_pool - mana_protected).max(-o.num("LifeRecoverable"))
                    + (source_pool + o.num("LifeRecoverable")).min(mana_protected) / es_bypass;
                source_hit_pool = (source_hit_pool - mana_protected).max(-o.num("LifeHitPool"))
                    + (source_hit_pool + o.num("LifeHitPool")).min(mana_protected) / es_bypass;
            } else {
                source_pool += o.num("EnergyShieldRecoveryCap");
                source_hit_pool = source_pool;
            }
        }
        let mut pool_protected = source_pool / (shared / 100.0) * (1.0 - shared / 100.0);
        let hit_pool_protected = source_hit_pool / (shared / 100.0) * (1.0 - shared / 100.0);
        let (effective_life, hit_pool) = mom_pools(ctx, shared, source_pool, source_hit_pool, pool_protected, hit_pool_protected);
        if shared >= 100.0 {
            pool_protected = f64::INFINITY;
        }
        o.set("sharedManaEffectiveLife", effective_life);
        o.set("sharedMoMHitPool", hit_pool);
        ctx.bd_lines("sharedMindOverMatter", mom_lines(source_pool, &mana_text, shared, pool_protected, effective_life));
    } else {
        o.set("sharedManaEffectiveLife", o.num("LifeRecoverable"));
        o.set("sharedMoMHitPool", o.num("LifeHitPool"));
    }
    for damage_type in DMG_TYPES {
        let typed_mom = ctx.sum(ModType::Base, &[&format!("{damage_type}DamageTakenFromManaBeforeLife")]).min(100.0 - shared);
        o.set(&format!("{damage_type}MindOverMatter"), typed_mom);
        let bypass = o.num(&format!("{damage_type}EnergyShieldBypass"));
        if !(typed_mom > 0.0 || (bypass > o.num("MinimumBypass") && shared > 0.0)) {
            o.set(&format!("{damage_type}ManaEffectiveLife"), o.num("sharedManaEffectiveLife"));
            o.set(&format!("{damage_type}MoMHitPool"), o.num("sharedMoMHitPool"));
            continue;
        }
        let mind_over_matter = typed_mom + shared;
        o.set("ehpSectionAnySpecificTypes", true);
        o.set("AnySpecificMindOverMatter", true);
        o.set("OnlySharedMindOverMatter", false);
        let mut source_pool = o.get("ManaUnreserved").unwrap_or(0.0).max(0.0);
        let mut source_hit_pool = source_pool;
        let mut mana_text = "unreserved mana".to_string();
        if es_protects_mana && bypass < 100.0 {
            mana_text.push_str(" + non-bypassed energy shield");
            if bypass > 0.0 {
                let mana_protected = o.num("EnergyShieldRecoveryCap") / (1.0 - bypass / 100.0) * (bypass / 100.0);
                source_pool = (source_pool - mana_protected).max(-o.num("LifeRecoverable"))
                    + (source_pool + o.num("LifeRecoverable")).min(mana_protected) / (bypass / 100.0);
                source_hit_pool = (source_hit_pool - mana_protected).max(-o.num("LifeHitPool"))
                    + (source_hit_pool + o.num("LifeHitPool")).min(mana_protected) / (bypass / 100.0);
            } else {
                source_pool += o.num("EnergyShieldRecoveryCap");
                source_hit_pool = source_pool;
            }
        }
        let mut pool_protected = source_pool / (mind_over_matter / 100.0) * (1.0 - mind_over_matter / 100.0);
        let hit_pool_protected = source_hit_pool / (mind_over_matter / 100.0) * (1.0 - mind_over_matter / 100.0);
        let (effective_life, hit_pool) = mom_pools(ctx, mind_over_matter, source_pool, source_hit_pool, pool_protected, hit_pool_protected);
        if mind_over_matter >= 100.0 {
            pool_protected = f64::INFINITY;
        }
        o.set(&format!("{damage_type}ManaEffectiveLife"), effective_life);
        o.set(&format!("{damage_type}MoMHitPool"), hit_pool);
        ctx.bd_lines(
            &format!("{damage_type}MindOverMatter"),
            mom_lines(source_pool, &mana_text, mind_over_matter, pool_protected, effective_life),
        );
    }
}

/// The effective life and hit pool with `mom` percent of damage taken from mana.
fn mom_pools(ctx: &Ctx, mom: f64, source_pool: f64, source_hit_pool: f64, pool_protected: f64, hit_pool_protected: f64) -> (f64, f64) {
    let life = ctx.out.num("LifeRecoverable");
    let hit_pool = ctx.out.num("LifeHitPool");
    if mom >= 100.0 {
        return (life + source_pool, hit_pool + source_hit_pool);
    }
    (
        (life - pool_protected).max(0.0) + life.min(pool_protected) / (1.0 - mom / 100.0),
        (hit_pool - hit_pool_protected).max(0.0) + hit_pool.min(hit_pool_protected) / (1.0 - mom / 100.0),
    )
}

fn mom_lines(source_pool: f64, mana_text: &str, mom: f64, pool_protected: f64, effective_life: f64) -> Vec<String> {
    vec![
        "Total life protected:".into(),
        fmt("%d ^8(%s)", &[source_pool.into(), mana_text.into()]),
        fmt("/ %.2f ^8(portion taken from mana)", &[(mom / 100.0).into()]),
        fmt("x %.2f ^8(portion taken from life)", &[(1.0 - mom / 100.0).into()]),
        fmt("= %d", &[pool_protected.into()]),
        fmt("Effective life: %d", &[effective_life.into()]),
    ]
}

/// Guard skills absorbing part of each hit.
pub(super) fn guard(ctx: &Ctx) {
    let o = &ctx.out;
    o.set("AnyGuard", false);
    let shared_rate = ctx.sum(ModType::Base, &["GuardAbsorbRate"]).min(100.0);
    o.set("sharedGuardAbsorbRate", shared_rate);
    if shared_rate > 0.0 {
        o.set("OnlySharedGuard", true);
        let absorb = calc_tools::val(&ctx.mod_db, "GuardAbsorbLimit", None);
        o.set("sharedGuardAbsorb", absorb);
        ctx.bd_lines("sharedGuardAbsorb", guard_lines(absorb, shared_rate));
    }
    for damage_type in DMG_TYPES {
        let rate = ctx.sum(ModType::Base, &[&format!("{damage_type}GuardAbsorbRate")]).min(100.0);
        o.set(&format!("{damage_type}GuardAbsorbRate"), rate);
        if rate <= 0.0 {
            continue;
        }
        o.set("ehpSectionAnySpecificTypes", true);
        o.set("AnyGuard", true);
        o.set("OnlySharedGuard", false);
        let absorb = calc_tools::val(&ctx.mod_db, &format!("{damage_type}GuardAbsorbLimit"), None);
        o.set(&format!("{damage_type}GuardAbsorb"), absorb);
        ctx.bd_lines(&format!("{damage_type}GuardAbsorb"), guard_lines(absorb, rate));
    }
}

fn guard_lines(absorb: f64, rate: f64) -> Vec<String> {
    let life_protected = absorb / (rate / 100.0) * (1.0 - rate / 100.0);
    vec![
        "Total life protected:".into(),
        fmt("%d ^8(guard limit)", &[absorb.into()]),
        fmt("/ %.2f ^8(portion taken from guard)", &[(rate / 100.0).into()]),
        fmt("x %.2f ^8(portion taken from life and energy shield)", &[(1.0 - rate / 100.0).into()]),
        fmt("= %d", &[life_protected.into()]),
    ]
}

/// Aegis: shared, elemental and per damage type.
pub(super) fn aegis(ctx: &Ctx) {
    let o = &ctx.out;
    o.set("AnyAegis", false);
    let shared = ctx.mod_db.max(None, &["AegisValue"]).unwrap_or(0.0);
    let shared_elemental = ctx.mod_db.max(None, &["ElementalAegisValue"]).unwrap_or(0.0);
    o.set("sharedAegis", shared);
    o.set("sharedElementalAegis", shared_elemental);
    if shared > 0.0 {
        o.set("AnyAegis", true);
    }
    if shared_elemental > 0.0 {
        o.set("ehpSectionAnySpecificTypes", true);
        o.set("AnyAegis", true);
    }
    for damage_type in DMG_TYPES {
        let aegis_value = ctx.mod_db.max(None, &[&format!("{damage_type}AegisValue")]).unwrap_or(0.0);
        let aegis = if aegis_value > 0.0 {
            o.set("ehpSectionAnySpecificTypes", true);
            o.set("AnyAegis", true);
            aegis_value
        } else {
            0.0
        };
        o.set(&format!("{damage_type}Aegis"), aegis);
        if is_elemental(damage_type) {
            o.set(&format!("{damage_type}AegisDisplay"), aegis + shared_elemental);
        }
    }
}

/// Damage taken from allies before you: frost shield, spectres, totems, companions,
/// allied energy shield.
pub(super) fn allies_taken_before_you(ctx: &Ctx) {
    let o = &ctx.out;
    let frost_shield_life = ctx.sum(ModType::Base, &["FrostGlobeHealth"]);
    let frost_shield_mitigation = ctx.sum(ModType::Base, &["FrostGlobeDamageMitigation"]);
    o.set("FrostShieldLife", frost_shield_life);
    o.set("FrostShieldDamageMitigation", frost_shield_mitigation);
    let life_protected = frost_shield_life / (frost_shield_mitigation / 100.0) * (1.0 - frost_shield_mitigation / 100.0);
    ctx.bd_lines("FrostShieldLife", vec![
        "Total life protected:".into(),
        fmt("%d ^8(frost shield limit)", &[frost_shield_life.into()]),
        fmt("/ %.2f ^8(portion taken from frost shield)", &[(frost_shield_mitigation / 100.0).into()]),
        fmt("x %.2f ^8(portion taken from life and energy shield)", &[(1.0 - frost_shield_mitigation / 100.0).into()]),
        fmt("= %d", &[life_protected.into()]),
    ]);

    let spectre_mitigation = ctx.sum(ModType::Base, &["TakenFromSpectresBeforeYou"]);
    o.set("SpectreAllyDamageMitigation", spectre_mitigation);
    if spectre_mitigation != 0.0 {
        let configured = ctx.override_num("TotalSpectreLife");
        let total = configured.unwrap_or_else(|| ctx.sum(ModType::Base, &["TotalSpectreLife"]));
        o.set("TotalSpectreLife", total);
        if ctx.bd.is_some() {
            let lines = match configured {
                Some(_) => vec![fmt("%d ^8(from config)", &[total.into()])],
                None => ally_life_lines(ctx.actor.spectre_life_list.borrow().as_deref()),
            };
            ctx.bd_lines("TotalSpectreLife", lines);
        }
    }

    let totem_mitigation = ctx.sum(ModType::Base, &["TakenFromTotemsBeforeYou"]);
    o.set("TotemAllyDamageMitigation", totem_mitigation);
    if totem_mitigation != 0.0 {
        o.set("TotalTotemLife", ctx.sum(ModType::Base, &["TotalTotemLife"]));
    }

    let vaal_totem_mitigation = ctx.sum(ModType::Base, &["takenFromVaalRejuvenationTotemsBeforeYou"]) + totem_mitigation;
    o.set("VaalRejuvenationTotemAllyDamageMitigation", vaal_totem_mitigation);
    if vaal_totem_mitigation != totem_mitigation {
        o.set("TotalVaalRejuvenationTotemLife", ctx.sum(ModType::Base, &["TotalVaalRejuvenationTotemLife"]));
    }

    let sentinel_mitigation = ctx.sum(ModType::Base, &["takenFromRadianceSentinelBeforeYou"]);
    o.set("RadianceSentinelAllyDamageMitigation", sentinel_mitigation);
    if sentinel_mitigation != 0.0 {
        o.set("TotalRadianceSentinelLife", ctx.sum(ModType::Base, &["TotalRadianceSentinelLife"]));
    }

    let companion_mitigation = ctx.sum(ModType::Base, &["TakenFromCompanionBeforeYou"]);
    let companion_mitigation_from_deflected = ctx.sum(ModType::Base, &["TakenFromCompanionBeforeYouFromDeflected"]);
    let deflect_chance = o.get("DeflectChance").unwrap_or(0.0);
    let companion_total = companion_mitigation + companion_mitigation_from_deflected * deflect_chance / 100.0;
    o.set("CompanionAllyDamageMitigation", companion_total);
    if companion_total != 0.0 {
        let configured = ctx.override_num("TotalCompanionLife");
        let total = configured.unwrap_or_else(|| ctx.sum(ModType::Base, &["TotalCompanionLife"]));
        o.set("TotalCompanionLife", total);
        if ctx.bd.is_some() {
            let lines = match configured {
                Some(_) => vec![fmt("%d ^8(from config)", &[total.into()])],
                None => ally_life_lines(ctx.actor.companion_life_list.borrow().as_deref()),
            };
            ctx.bd_lines("TotalCompanionLife", lines);
            if companion_mitigation_from_deflected != 0.0 {
                ctx.bd_lines("CompanionAllyDamageMitigation", vec![
                    fmt("%d%% ^8(taken from hits)", &[companion_mitigation.into()]),
                    fmt(
                        "+ %d%% x %.2f ^8(taken from deflected hits, scaled by deflect chance)",
                        &[companion_mitigation_from_deflected.into(), (deflect_chance / 100.0).into()],
                    ),
                    fmt("= %.1f%%", &[companion_total.into()]),
                ]);
            }
        }
    }

    let soul_link = ctx.sum(ModType::Base, &["TakenFromParentESBeforeYou"]);
    o.set("SoulLinkMitigation", soul_link);
    if soul_link != 0.0 {
        let allied = ctx.actor.parent().and_then(|p| p.output.borrow().as_ref().and_then(|out| out.borrow().get("EnergyShieldRecoveryCap")));
        o.set("AlliedEnergyShield", allied.unwrap_or(0.0));
    } else {
        let party_link = ctx.sum(ModType::Base, &["TakenFromPartyMemberESBeforeYou"]);
        o.set("SoulLinkMitigation", party_link);
        if party_link != 0.0 {
            let allied =
                ctx.actor.party_members().and_then(|p| p.output.borrow().as_ref().and_then(|out| out.borrow().get("EnergyShieldRecoveryCap")));
            o.set("AlliedEnergyShield", allied.unwrap_or(0.0));
        }
    }
}

fn ally_life_lines(list: Option<&[crate::model::AllyLife]>) -> Vec<String> {
    list.unwrap_or_default().iter().map(|ally| fmt("%d ^8(%s)", &[ally.life.into(), ally.name.clone().into()])).collect()
}

/// Vaal Arctic Armour.
pub(super) fn vaal_arctic_armour(ctx: &Ctx) {
    ctx.out.set("VaalArcticArmourLife", ctx.sum(ModType::Base, &["VaalArcticArmourMaxHits"]));
    ctx.out.set("VaalArcticArmourMitigation", (-ctx.sum(ModType::More, &["VaalArcticArmourMitigation"]) / 100.0).min(1.0));
}

/// The total pool against each damage type: life, Mind over Matter, energy shield and ward.
pub(super) fn total_pool(ctx: &Ctx) {
    let o = &ctx.out;
    let ward = if ctx.sum(ModType::Base, &["WardBypass"]) == 0.0 { o.num("Ward") } else { 0.0 };
    let eternal_life = ctx.flag(&["EternalLife"]);
    let chaos_not_double = ctx.flag(&["ChaosNotDoubleESDamage"]);
    let es_cap = o.num("EnergyShieldRecoveryCap");
    for damage_type in DMG_TYPES {
        let mana_effective_life = o.num(&format!("{damage_type}ManaEffectiveLife"));
        let mut total_pool = mana_effective_life;
        let mut total_hit_pool = o.num(&format!("{damage_type}MoMHitPool"));
        let es_bypass = o.num(&format!("{damage_type}EnergyShieldBypass")) / 100.0;
        let chaos_es_multiplier = if damage_type == "Chaos" && !chaos_not_double { 2.0 } else { 1.0 };
        if eternal_life {
            total_pool += es_cap / (1.0 - es_bypass) / chaos_es_multiplier;
            total_hit_pool += es_cap / (1.0 - es_bypass) / chaos_es_multiplier;
        } else if es_bypass < 1.0 {
            if es_bypass > 0.0 {
                let pool_protected = es_cap / (1.0 - es_bypass) * es_bypass / chaos_es_multiplier;
                total_pool = (total_pool - pool_protected).max(0.0) + total_pool.min(pool_protected) / es_bypass;
                total_hit_pool = (total_hit_pool - pool_protected).max(0.0) + total_hit_pool.min(pool_protected) / es_bypass;
            } else {
                total_pool += es_cap / chaos_es_multiplier;
                total_hit_pool += es_cap / chaos_es_multiplier;
            }
        }
        let pool_before_ward = total_pool;
        total_pool = pool_before_ward + ward;
        o.set(&format!("{damage_type}TotalPool"), total_pool);
        o.set(&format!("{damage_type}TotalHitPool"), total_hit_pool);
        if ctx.bd.is_none() {
            continue;
        }
        let life_recoverable = o.num("LifeRecoverable");
        let mut lines = vec![fmt("Life: %d", &[life_recoverable.into()])];
        if mana_effective_life != life_recoverable {
            lines.push(fmt("Mana through MoM: %d", &[(mana_effective_life - life_recoverable).into()]));
        }
        if eternal_life {
            // `Chaos and "<note>" and not ChaosNotDoubleESDamage or ""` yields `true`, not the note.
            let note: pob_core::Value = if damage_type == "Chaos" && !chaos_not_double { true.into() } else { "".into() };
            lines.push(fmt("Energy Shield: %d%s", &[(es_cap / chaos_es_multiplier).into(), note]));
            lines.push(fmt(
                "Life change prevented by Eternal Life: %d",
                &[(pool_before_ward - mana_effective_life - es_cap / chaos_es_multiplier).into()],
            ));
        } else if es_bypass < 1.0 {
            lines.push(fmt("Non-bypassed Energy Shield: %d", &[(pool_before_ward - mana_effective_life).into()]));
        }
        if ward > 0.0 {
            lines.push(fmt("Runic Ward: %d", &[ward.into()]));
        }
        lines.push(fmt("Total Pool: %d", &[total_pool.into()]));
        ctx.bd_lines(&format!("{damage_type}TotalPool"), lines);
    }
}
