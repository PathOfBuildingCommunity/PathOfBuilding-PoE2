//! The maximum hit taken section of `calcs.buildDefenceEstimations`.

use pob_core::ModType;
use pob_core::common::{round, round_to};

use super::damage_taken::taken_hit_from_damage;
use super::pools::{incoming_damage_breakdown, reduce_pools_by_damage};
use super::{Ctx, DMG_TYPES, Out, is_elemental, row, row_table};
use crate::breakdown::fmt;

/// Maximum hit taken per damage type, and the second smallest of them.
pub(super) fn maximum_hit_taken(ctx: &Ctx) {
    let o = &ctx.out;
    add_hit_pool_extras(ctx);
    for (index, damage_type) in DMG_TYPES.iter().enumerate() {
        let damage_type = *damage_type;
        let (part_min, use_conversion_smoothing) = smallest_part_max_hit(ctx, index, damage_type);
        let enemy_damage_mult = o.num(&format!("{damage_type}EnemyDamageMult"));
        let final_max_hit = if part_min == f64::INFINITY {
            f64::INFINITY
        } else if use_conversion_smoothing {
            round(smoothed_max_hit(ctx, damage_type, part_min) / enemy_damage_mult)
        } else {
            round(part_min / enemy_damage_mult)
        };
        let max_hit_key = format!("{damage_type}MaximumHitTaken");
        o.set(&max_hit_key, final_max_hit);
        if ctx.bd.is_some() {
            max_hit_breakdown(ctx, index, damage_type, &max_hit_key, final_max_hit, enemy_damage_mult, use_conversion_smoothing);
        }
    }

    let mut minimum = f64::INFINITY;
    let mut second_minimum = f64::INFINITY;
    for damage_type in DMG_TYPES {
        let max_hit = o.num(&format!("{damage_type}MaximumHitTaken"));
        if max_hit < minimum {
            second_minimum = minimum;
            minimum = max_hit;
        } else if max_hit < second_minimum {
            second_minimum = max_hit;
        }
    }
    o.set("SecondMinimalMaximumHitTaken", second_minimum);
}

/// Adds ward, aegis, guard and allies taking damage before you to each total hit pool.
fn add_hit_pool_extras(ctx: &Ctx) {
    let o = &ctx.out;
    let ward_applies = ctx.sum(ModType::Base, &["WardBypass"]) == 0.0;
    for damage_type in DMG_TYPES {
        let key = format!("{damage_type}TotalHitPool");
        let mut pool = o.num(&key);
        if ward_applies {
            pool += o.num("Ward");
        }
        let elemental_aegis = if is_elemental(damage_type) { o.num(&format!("{damage_type}AegisDisplay")) } else { 0.0 };
        pool += o.num(&format!("{damage_type}Aegis")).max(o.num("sharedAegis")).max(elemental_aegis);
        // `sharedGuardAbsorbRate or 0 + <type>GuardAbsorbRate or 0` parses as
        // `shared or (0 + typed) or 0`, so only the shared guard counts.
        let guard_rate = o.get("sharedGuardAbsorbRate").unwrap_or_else(|| o.num(&format!("{damage_type}GuardAbsorbRate")));
        if guard_rate > 0.0 {
            let guard_absorb = o.get("sharedGuardAbsorb").unwrap_or_else(|| o.num(&format!("{damage_type}GuardAbsorb")));
            if guard_rate >= 100.0 {
                pool += guard_absorb;
            } else {
                pool = protect_pool(pool, guard_absorb, guard_rate);
            }
        }
        if o.num("FrostShieldLife") > 0.0 {
            pool = protect_pool(pool, o.num("FrostShieldLife"), o.num("FrostShieldDamageMitigation"));
        }
        for (life_key, mitigation_key) in [
            ("TotalSpectreLife", "SpectreAllyDamageMitigation"),
            ("TotalTotemLife", "TotemAllyDamageMitigation"),
            ("TotalVaalRejuvenationTotemLife", "VaalRejuvenationTotemAllyDamageMitigation"),
            ("TotalRadianceSentinelLife", "RadianceSentinelAllyDamageMitigation"),
        ] {
            if let Some(life) = o.get(life_key).filter(|l| *l > 0.0) {
                pool = protect_pool(pool, life, o.num(mitigation_key));
            }
        }
        if let Some(life) = o.get("TotalCompanionLife").filter(|l| *l > 0.0) {
            let mitigation = o.num("CompanionAllyDamageMitigation");
            if mitigation >= 100.0 {
                pool += life;
            } else {
                pool = protect_pool(pool, life, mitigation);
            }
        }
        if let Some(allied) = o.get("AlliedEnergyShield").filter(|l| *l > 0.0) {
            pool = protect_pool(pool, allied, o.num("SoulLinkMitigation"));
        }
        o.set(&key, pool);
    }
}

/// The pool after a source absorbing `percent` of each hit, up to `absorb`, is added.
fn protect_pool(pool: f64, absorb: f64, percent: f64) -> f64 {
    let pool_protected = absorb / (percent / 100.0) * (1.0 - percent / 100.0);
    (pool - pool_protected).max(0.0) + pool.min(pool_protected) / (1.0 - percent / 100.0)
}

/// The smallest raw hit of `damage_type` that empties the pool of one of the types it is
/// taken as, and whether conversion makes that only an approximation.
fn smallest_part_max_hit(ctx: &Ctx, index: usize, damage_type: &str) -> (f64, bool) {
    let o = &ctx.out;
    let misc = pob_data::global();
    let armour_ratio = misc.misc_num("ArmourRatio");
    let shift = ctx.actor.damage_shift_table.borrow()[index];
    let mut part_min = f64::INFINITY;
    let mut use_conversion_smoothing = false;
    for (j, converted_type) in DMG_TYPES.iter().enumerate() {
        let convert_percent = shift[j];
        let taken_flat = o.num(&format!("{converted_type}takenFlat"));
        if !(convert_percent > 0.0 || taken_flat != 0.0) {
            continue;
        }
        let effective_applied_armour = o.num(&format!("{converted_type}EffectiveAppliedArmour"));
        let damage_converted_multi = convert_percent / 100.0;
        let total_hit_pool = o.num(&format!("{converted_type}TotalHitPool"));
        let total_taken_multi = o.num(&format!("{converted_type}AfterReductionTakenHitMulti")) * (1.0 - o.num("VaalArcticArmourMitigation"));
        let total_resist_mult = o.num(&format!("{converted_type}ResistTakenHitMulti"));
        let hit_taken = if damage_converted_multi <= 0.0 {
            let taken_without_incoming = taken_flat.max(0.0) * total_taken_multi;
            if taken_without_incoming >= total_hit_pool { 0.0 } else { f64::INFINITY }
        } else if effective_applied_armour == 0.0 && convert_percent == 100.0 {
            let dr_multi = total_resist_mult * (1.0 - o.num(&format!("{converted_type}DamageReduction")) / 100.0);
            (total_hit_pool / damage_converted_multi / dr_multi - taken_flat).max(0.0) / total_taken_multi
        } else {
            let reduction_percent = if ctx.flag(&[&format!("SelfIgnoreBase{converted_type}DamageReduction")]) {
                0.0
            } else {
                o.get(&format!("Base{converted_type}DamageReductionWhenHit")).unwrap_or_else(|| o.num(&format!("Base{converted_type}DamageReduction")))
            };
            let enemy_overwhelm_percent =
                if ctx.flag(&[&format!("SelfIgnore{converted_type}DamageReduction")]) { 0.0 } else { o.num(&format!("{converted_type}EnemyOverwhelm")) };
            let flat_dr = reduction_percent / 100.0;

            // Solving `pool = ((RAW * DCM * (1 - armourDR - flatDR + overwhelm) * RM) + takenFlat) * TM`
            // with `armourDR = AA / (AA + ArmourRatio * RAW * DCM)` for RAW gives a quadratic.
            // Each converted part is solved on its own and the caps are applied afterwards.
            let one_minus_flat_plus_overwhelm = 1.0 - flat_dr + enemy_overwhelm_percent / 100.0;
            let hp_ttm_tf_dcm_trm = (total_hit_pool / total_taken_multi - taken_flat) / (damage_converted_multi * total_resist_mult);
            let a = armour_ratio * damage_converted_multi * one_minus_flat_plus_overwhelm;
            let b = effective_applied_armour * one_minus_flat_plus_overwhelm
                - effective_applied_armour
                - hp_ttm_tf_dcm_trm * armour_ratio * damage_converted_multi;
            let c = -hp_ttm_tf_dcm_trm * effective_applied_armour;
            let raw = if a != 0.0 { ((b * b - 4.0 * a * c).max(0.0).sqrt() - b) / (2.0 * a) } else { f64::INFINITY };

            let no_dr_max_hit =
                total_hit_pool / damage_converted_multi / total_resist_mult / total_taken_multi * (1.0 - taken_flat * total_taken_multi / total_hit_pool);
            // The cap reads the reduction max of the incoming type, not the converted one.
            let max_dr_max_hit = no_dr_max_hit / (1.0 - (o.num(&format!("{damage_type}DamageReductionMax")) - enemy_overwhelm_percent) / 100.0);
            use_conversion_smoothing = use_conversion_smoothing || convert_percent != 100.0;
            lua_max(lua_min(raw, max_dr_max_hit), no_dr_max_hit).floor()
        };
        part_min = lua_min(part_min, hit_taken);
    }
    (part_min, use_conversion_smoothing)
}

/// Refines a converted max hit by simulating it against the pools a few times.
fn smoothed_max_hit(ctx: &Ctx, damage_type: &str, part_min: f64) -> f64 {
    let o = &ctx.out;
    let passes = pob_data::global().misc_num("maxHitSmoothingPasses") as i64;
    let mut pass_incoming_damage = part_min;
    let mut previous_overkill: Option<f64> = None;
    for n in 1..=passes {
        let (_, pass_damages) = taken_hit_from_damage(pass_incoming_damage, damage_type, ctx.actor);
        let pass_pools = reduce_pools_by_damage(None, &pass_damages, ctx.actor);
        let pass_overkill = pass_pools.overkill_damage - pass_pools.hit_pool_remaining;
        let mut pass_ratio: f64 = 0.0;
        for (i, part) in pass_damages.iter().enumerate() {
            if part.is_none() {
                continue;
            }
            let part_pool = o.num(&format!("{}TotalHitPool", DMG_TYPES[i]));
            if part_pool > 0.0 {
                pass_ratio = lua_max(pass_ratio, (pass_overkill + part_pool) / part_pool);
            }
        }
        if pass_ratio <= 0.0 {
            pass_ratio = 1.0;
        }
        let mut step_size = 1.0;
        if let Some(previous) = previous_overkill.filter(|p| n > 1 && *p != 0.0 && !p.is_nan()) {
            step_size = lua_min(((pass_overkill - previous) / previous).abs(), 2.0);
        }
        let step_adjust = if step_size > 1.0 {
            -pass_overkill / step_size
        } else if n > 1 {
            -pass_overkill * step_size
        } else {
            0.0
        };
        previous_overkill = Some(pass_overkill);
        pass_incoming_damage = (pass_incoming_damage + step_adjust) / pass_ratio.sqrt();
        if pass_overkill < 1.0 && pass_overkill > -1.0 {
            break;
        }
    }
    pass_incoming_damage
}

fn max_hit_breakdown(
    ctx: &Ctx,
    index: usize,
    damage_type: &str,
    max_hit_key: &str,
    final_max_hit: f64,
    enemy_damage_mult: f64,
    use_conversion_smoothing: bool,
) {
    let o: &Out = &ctx.out;
    let mut table = row_table(Some("Maximum hit damage breakdown"), &[
        ("Type", "type"),
        ("Pool", "pool"),
        ("Incoming", "incoming"),
        ("Multi", "multi"),
        ("Taken", "taken"),
    ]);
    let (full_taken, mut taken_damages) = taken_hit_from_damage(final_max_hit * enemy_damage_mult, damage_type, ctx.actor);
    let full_taken = if full_taken.is_nan() { 0.0 } else { full_taken };
    let shift = ctx.actor.damage_shift_table.borrow()[index];
    // `pairs(takenDamages)`; rows are emitted in damage type order.
    let mut rows = pob_core::Table::new();
    for (i, taken) in taken_damages.iter_mut().enumerate() {
        let Some(taken_amount) = taken else { continue };
        let taken_type = DMG_TYPES[i];
        let conversion = shift[i];
        let incoming = final_max_hit * enemy_damage_mult * conversion / 100.0;
        let nan_to_zero = if taken_amount.is_nan() { 0.0 } else { *taken_amount };
        *taken_amount = nan_to_zero;
        rows.push(row(&[
            ("type", fmt("%d%% as %s", &[conversion.into(), taken_type.into()])),
            ("pool", fmt("%d", &[o.num(&format!("{taken_type}TotalHitPool")).into()])),
            ("incoming", fmt("%.0f", &[incoming.into()])),
            ("multi", fmt("x%.3f", &[(nan_to_zero / incoming).into()])),
            ("taken", fmt("%.0f", &[nan_to_zero.into()])),
        ]));
    }
    table.set("rowList", rows);

    let full_multi = full_taken / final_max_hit / enemy_damage_mult;
    table.push("^8Maximum hit is calculated in reverse -");
    table.push("^8from health pools, via damage reductions, to the max hit:");
    table.push(fmt("%d ^8(used pool)", &[full_taken.into()]));
    if round_to(full_multi, 2) != 1.0 {
        table.push(fmt("/ %.2f ^8(modifiers to damage taken)", &[full_multi.into()]));
    }
    if enemy_damage_mult != 1.0 {
        table.push(fmt("/ %.2f ^8(modifiers to enemy damage)", &[enemy_damage_mult.into()]));
    }
    table.push(fmt(
        "= %.0f ^8maximum survivable enemy damage%s",
        &[final_max_hit.into(), (if use_conversion_smoothing { " (approximate)" } else { "" }).into()],
    ));
    table.push("^8Such a hit would drain the following resources:");
    let pools = reduce_pools_by_damage(None, &taken_damages, ctx.actor);
    incoming_damage_breakdown(&mut table, &pools, &o.0.borrow());
    ctx.bd_set(max_hit_key, table);
}

/// Lua `math.min(a, b)`: `b` when `b < a`, else `a` (so NaN in `a` is kept).
fn lua_min(a: f64, b: f64) -> f64 {
    if b < a { b } else { a }
}

/// Lua `math.max(a, b)`: `b` when `b > a`, else `a`.
fn lua_max(a: f64, b: f64) -> f64 {
    if b > a { b } else { a }
}
