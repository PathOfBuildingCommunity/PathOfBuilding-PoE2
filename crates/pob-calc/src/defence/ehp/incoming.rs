//! The first sections of `calcs.buildDefenceEstimations`: chance not to be hit, enemy
//! damage, damage taken as, damage taken multipliers and incoming hit multipliers.

use pob_core::{KeywordFlag, ModFlag, ModType};

use super::{Ctx, DMG_TYPES, is_elemental, row, row_table, tonumber};
use crate::breakdown::{Chain, ChainLink, fmt, multi_chain};
use crate::calc_tools;
use crate::defence::armour_reduction;
use crate::mod_store::ModCfg;
use crate::model::TableExt;

/// `NOT64(x)`: the complement within the 53 bits a Lua double holds exactly.
fn not64(x: u64) -> u64 {
    !x & ((1u64 << 53) - 1)
}

/// Chance to not be hit.
pub(super) fn not_hit_chance(ctx: &Ctx) {
    if ctx.category == "DamageOverTime" {
        return;
    }
    let o = &ctx.out;
    let worst_of = ctx.worst_of();
    let avoid_all = 1.0 - o.num("AvoidAllDamageFromHitsChance") / 100.0;
    let avoid_projectiles = 1.0 - (if o.flag("specificTypeAvoidance") { 0.0 } else { o.num("AvoidProjectilesChance") }) / 100.0;
    let attack_dodge = 1.0 - o.num("EffectiveAttackDodgeChance") / 100.0;
    let spell_dodge = 1.0 - o.num("EffectiveSpellDodgeChance") / 100.0;
    o.set("MeleeNotHitChance", 100.0 - (1.0 - o.num("MeleeEvadeChance") / 100.0) * attack_dodge * avoid_all * 100.0);
    o.set("ProjectileNotHitChance", 100.0 - (1.0 - o.num("ProjectileEvadeChance") / 100.0) * attack_dodge * avoid_all * avoid_projectiles * 100.0);
    o.set("SpellNotHitChance", 100.0 - (1.0 - o.num("SpellEvadeChance") / 100.0) * spell_dodge * avoid_all * 100.0);
    o.set(
        "SpellProjectileNotHitChance",
        100.0 - (1.0 - o.num("SpellProjectileEvadeChance") / 100.0) * spell_dodge * avoid_all * avoid_projectiles * 100.0,
    );
    o.set("UntypedNotHitChance", 100.0 - avoid_all * 100.0);
    o.set(
        "AverageNotHitChance",
        (o.num("MeleeNotHitChance") + o.num("ProjectileNotHitChance") + o.num("SpellNotHitChance") + o.num("SpellProjectileNotHitChance")) / 4.0,
    );
    // The Lua averages the spell not-hit chances here, not the spell evade chances.
    o.set(
        "AverageEvadeChance",
        (o.num("MeleeEvadeChance") + o.num("ProjectileEvadeChance") + o.num("SpellNotHitChance") + o.num("SpellProjectileNotHitChance")) / 4.0,
    );
    let configured_not_hit = o.get(&format!("{}NotHitChance", ctx.category));
    o.set("ConfiguredNotHitChance", configured_not_hit);
    o.set("ConfiguredEvadeChance", o.get(&format!("{}EvadeChance", ctx.category)).unwrap_or(0.0));
    if worst_of > 1.0 {
        let unlucky = |o: &super::Out| {
            let not_hit = o.num("ConfiguredNotHitChance");
            o.set("ConfiguredNotHitChance", not_hit / 100.0 * not_hit);
            let evade = o.num("ConfiguredEvadeChance");
            o.set("ConfiguredEvadeChance", evade / 100.0 * evade);
        };
        unlucky(o);
        if worst_of == 4.0 {
            unlucky(o);
        }
    }
}

/// Enemy damage input and modifications.
pub(super) fn enemy_damage(ctx: &Ctx) {
    let o = &ctx.out;
    let enemy_db = &ctx.enemy_db;
    let input = ctx.env.config_input();
    let placeholder = ctx.env.config_placeholder();
    o.set("totalEnemyDamage", 0.0);
    o.set("totalEnemyDamageIn", 0.0);
    if ctx.category == "DamageOverTime" {
        for damage_type in DMG_TYPES {
            o.set(&format!("{damage_type}EnemyPen"), 0.0);
            o.set(&format!("{damage_type}EnemyDamageMult"), enemy_damage_mult(ctx, damage_type));
            o.set(&format!("{damage_type}EnemyOverwhelm"), 0.0);
            o.set(&format!("{damage_type}EnemyDamage"), 0.0);
        }
        return;
    }
    ctx.bd_set(
        "totalEnemyDamage",
        row_table(Some("Total damage from the enemy"), &[
            ("Type", "type"),
            ("Value", "value"),
            ("Mult", "mult"),
            ("Crit", "crit"),
            ("Conversion", "convMult"),
            ("Final", "final"),
            ("From", "from"),
        ]),
    );
    let config_value = |key: &str| tonumber(input.value(key)).or_else(|| tonumber(placeholder.value(key)));
    let mut enemy_crit_chance = if enemy_db.flag(None, &["NeverCrit"]) {
        0.0
    } else if enemy_db.flag(None, &["AlwaysCrit"]) {
        100.0
    } else {
        let base = ctx.override_num("enemyCritChance").or_else(|| config_value("enemyCritChance")).unwrap_or(0.0);
        let inc = 1.0 + ctx.sum(ModType::Inc, &["EnemyCritChance"]) / 100.0 + enemy_db.sum(ModType::Inc, None, &["CritChance"]) / 100.0;
        (base * inc * (1.0 - o.num("ConfiguredEvadeChance") / 100.0)).min(100.0).max(0.0)
    };
    if ctx.flag(&["EnemyUnluckyCrit"]) {
        enemy_crit_chance = enemy_crit_chance / 100.0 * enemy_crit_chance;
    }
    o.set("EnemyCritChance", enemy_crit_chance);
    let hit_cfg = ModCfg::flags(ModFlag::Hit);
    let enemy_crit_damage = ((config_value("enemyCritDamage").unwrap_or(0.0) + enemy_db.sum(ModType::Base, None, &["CritMultiplier"]))
        * (1.0 + enemy_db.sum(ModType::Inc, Some(&hit_cfg), &["CritMultiplier"]) / 100.0))
        .max(0.0);
    let crit_effect = 1.0 + enemy_crit_chance / 100.0 * (enemy_crit_damage / 100.0) * (1.0 - o.num("CritExtraDamageReduction") / 100.0);
    o.set("EnemyCritEffect", crit_effect);
    let enemy_cfg = ModCfg::keyword_flags(not64(KeywordFlag::MatchAll));
    // `enemyDamageConversion[to][from]`; only Physical damage converts, so `from` is always Physical.
    let mut enemy_damage_conversion: [Option<f64>; 5] = [None; 5];
    for (index, damage_type) in DMG_TYPES.iter().enumerate() {
        let damage_type = *damage_type;
        let enemy_damage_mult = enemy_damage_mult(ctx, damage_type);
        let mut enemy_damage = tonumber(input.value(&format!("enemy{damage_type}Damage")));
        let mut enemy_pen = tonumber(input.value(&format!("enemy{damage_type}Pen")));
        let mut enemy_overwhelm = tonumber(input.value(&format!("enemy{damage_type}Overwhelm")));
        let source_str = if enemy_damage.is_none() { "Default" } else { "Config" };
        if enemy_damage.is_none() {
            enemy_damage = Some(tonumber(placeholder.value(&format!("enemy{damage_type}Damage"))).unwrap_or(0.0));
        }
        if enemy_pen.is_none() {
            enemy_pen = Some(tonumber(placeholder.value(&format!("enemy{damage_type}Pen"))).unwrap_or(0.0));
        }
        if enemy_overwhelm.is_none() {
            // The Lua reads `enemy<Type>enemyOverwhelm`, a key the placeholders never have.
            enemy_overwhelm = Some(tonumber(placeholder.value(&format!("enemy{damage_type}enemyOverwhelm"))).unwrap_or(0.0));
        }
        let mut enemy_damage = enemy_damage.unwrap_or(0.0);
        let enemy_pen = enemy_pen.unwrap_or(0.0);
        let mut enemy_overwhelm = enemy_overwhelm.unwrap_or(0.0);

        enemy_damage += (enemy_db.sum(ModType::Base, Some(&enemy_cfg), &[&format!("{damage_type}Min")])
            + enemy_db.sum(ModType::Base, Some(&enemy_cfg), &[&format!("{damage_type}Max")]))
            / 2.0;

        let mut conversion_total = 0.0;
        if damage_type == "Physical" {
            let mut skill = [0.0; 5];
            let mut conv = [0.0; 5];
            let mut total = 0.0;
            let mut total_skill = 0.0;
            for (i, to) in DMG_TYPES.iter().enumerate() {
                skill[i] = enemy_db.sum(ModType::Base, Some(&enemy_cfg), &[&format!("{damage_type}DamageSkillConvertTo{to}")]);
                conv[i] = enemy_db.sum(ModType::Base, Some(&enemy_cfg), &[&format!("{damage_type}DamageConvertTo{to}")]);
                total_skill += skill[i];
                total += conv[i];
            }
            if total_skill > 100.0 {
                let mult = 100.0 / total_skill;
                total_skill *= mult;
                total = 0.0;
                for i in 0..5 {
                    skill[i] *= mult;
                    conv[i] = 0.0;
                }
            } else if total + total_skill > 100.0 {
                let mult = (100.0 - total_skill) / total;
                total *= mult;
                for value in conv.iter_mut() {
                    *value *= mult;
                }
            }
            conversion_total = total + total_skill;
            for (i, to) in DMG_TYPES.iter().enumerate() {
                let gain_as = enemy_db.sum(ModType::Base, Some(&enemy_cfg), &[&format!("{damage_type}DamageGainAs{to}"), &format!("DamageGainAs{to}")]);
                let gain_as_percent = (gain_as + skill[i] + conv[i]) / 100.0;
                if gain_as_percent > 0.0 {
                    enemy_damage_conversion[i] = Some(enemy_damage * gain_as_percent);
                }
            }
        }

        enemy_overwhelm += enemy_db.sum(ModType::Base, None, &["PhysicalOverwhelm"]) + ctx.sum(ModType::Base, &["EnemyPhysicalOverwhelm"]);

        o.set(&format!("{damage_type}EnemyPen"), enemy_pen);
        o.set(&format!("{damage_type}EnemyDamageMult"), enemy_damage_mult);
        o.set(&format!("{damage_type}EnemyOverwhelm"), enemy_overwhelm);
        o.set("totalEnemyDamageIn", o.num("totalEnemyDamageIn") + enemy_damage);
        let enemy_damage_key = format!("{damage_type}EnemyDamage");
        let mut type_damage = enemy_damage * (1.0 - conversion_total / 100.0) * enemy_damage_mult * crit_effect;
        let mut conversion_extra = -enemy_damage * enemy_damage_mult * crit_effect + type_damage;
        if let Some(converted) = enemy_damage_conversion[index] {
            let mult = enemy_damage_mult_from(ctx, damage_type, "Physical");
            type_damage += converted * mult * crit_effect;
            conversion_extra += converted * mult * crit_effect;
        }
        o.set(&enemy_damage_key, type_damage);
        o.set("totalEnemyDamage", o.num("totalEnemyDamage") + type_damage);
        if ctx.bd.is_some() {
            let mut lines = vec![
                fmt("from %s: %d", &[source_str.into(), enemy_damage.into()]),
                fmt("* %.2f (modifiers to enemy damage)", &[enemy_damage_mult.into()]),
                fmt("* %.3f (enemy crit effect)", &[crit_effect.into()]),
            ];
            let conversion_abs = if conversion_extra >= 0.0 { conversion_extra } else { -conversion_extra };
            if conversion_extra != 0.0 {
                let sign = if conversion_extra > 0.0 { "+" } else { "-" };
                lines.push(fmt("%s %d (enemy damage conversion)", &[sign.into(), conversion_abs.into()]));
            }
            lines.push(fmt("= %d", &[type_damage.into()]));
            ctx.bd_lines(&enemy_damage_key, lines);
            let conv_sign = if conversion_extra > 0.0 {
                "+"
            } else if conversion_extra < 0.0 {
                "-"
            } else {
                ""
            };
            ctx.bd_row(
                "totalEnemyDamage",
                row(&[
                    ("type", damage_type.to_string()),
                    ("value", fmt("%d", &[enemy_damage.into()])),
                    ("mult", fmt("%.2f", &[enemy_damage_mult.into()])),
                    ("crit", fmt("%.2f", &[crit_effect.into()])),
                    ("convMult", fmt("%s%d", &[conv_sign.into(), conversion_abs.into()])),
                    ("final", fmt("%d", &[type_damage.into()])),
                    ("from", source_str.to_string()),
                ]),
            );
        }
    }
}

/// `calcLib.mod(enemyDB, nil, "Damage", type.."Damage", isElemental[type] and "ElementalDamage" or nil)`.
fn enemy_damage_mult(ctx: &Ctx, damage_type: &str) -> f64 {
    let typed = format!("{damage_type}Damage");
    let mut names = vec!["Damage", typed.as_str()];
    if is_elemental(damage_type) {
        names.push("ElementalDamage");
    }
    calc_tools::mod_mult(&ctx.enemy_db, None, &names)
}

/// The damage multiplier for damage of `from` converted to `damage_type`. A name listed
/// twice (Physical to Physical) is counted twice, as in the Lua.
fn enemy_damage_mult_from(ctx: &Ctx, damage_type: &str, from: &str) -> f64 {
    let typed = format!("{damage_type}Damage");
    let from_typed = format!("{from}Damage");
    let mut names = vec!["Damage", typed.as_str(), from_typed.as_str()];
    if is_elemental(damage_type) {
        names.push("ElementalDamage");
    }
    if is_elemental(from) {
        names.push("ElementalDamage");
    }
    calc_tools::mod_mult(&ctx.enemy_db, None, &names)
}

/// Damage taken as: the shift tables and the damage of each type taken after conversion.
pub(super) fn damage_taken_as(ctx: &Ctx) {
    let o = &ctx.out;
    let mut shift_tables = [[0.0; 5]; 5];
    let mut dot_shift_tables = [[0.0; 5]; 5];
    for (i, damage_type) in DMG_TYPES.iter().enumerate() {
        let mut dest_total = 0.0;
        let mut dot_destination_total = 0.0;
        for (j, dest_type) in DMG_TYPES.iter().enumerate() {
            if j == i {
                continue;
            }
            let taken_as = format!("{damage_type}DamageTakenAs{dest_type}");
            let elemental_taken_as = format!("ElementalDamageTakenAs{dest_type}");
            let mut names = vec![taken_as.as_str()];
            if is_elemental(damage_type) {
                names.push(&elemental_taken_as);
            }
            dot_shift_tables[i][j] = ctx.sum(ModType::Base, &names);
            dot_destination_total += dot_shift_tables[i][j];
            let from_hits = format!("{damage_type}DamageFromHitsTakenAs{dest_type}");
            let elemental_from_hits = format!("ElementalDamageFromHitsTakenAs{dest_type}");
            let mut hit_names = vec![from_hits.as_str()];
            if is_elemental(damage_type) {
                hit_names.push(&elemental_from_hits);
            }
            shift_tables[i][j] = dot_shift_tables[i][j] + ctx.sum(ModType::Base, &hit_names);
            dest_total += shift_tables[i][j];
        }
        dot_shift_tables[i][i] = (100.0 - dot_destination_total).max(0.0);
        shift_tables[i][i] = (100.0 - dest_total).max(0.0);
        ctx.actor.damage_over_time_shift_table.borrow_mut()[i] = dot_shift_tables[i];
        ctx.actor.damage_shift_table.borrow_mut()[i] = shift_tables[i];

        let taken = o.num(&format!("{damage_type}EnemyDamage")) * shift_tables[i][i] / 100.0;
        o.set(&format!("{damage_type}TakenDamage"), taken);
        if ctx.bd.is_some() {
            let key = format!("{damage_type}TakenDamage");
            ctx.bd_set(&key, row_table(Some("Taken"), &[("Type", "type"), ("Value", "value")]));
            ctx.bd_row(&key, row(&[("type", damage_type.to_string()), ("value", fmt("%d", &[taken.into()]))]));
        }
    }
    for (i, damage_type) in DMG_TYPES.iter().enumerate() {
        for (j, converted_type) in DMG_TYPES.iter().enumerate() {
            if i == j {
                continue;
            }
            let damage = o.num(&format!("{damage_type}EnemyDamage")) * shift_tables[i][j] / 100.0;
            let key = format!("{converted_type}TakenDamage");
            o.set(&key, o.num(&key) + damage);
            if damage > 0.0 {
                ctx.bd_row(&key, row(&[("type", damage_type.to_string()), ("value", fmt("%d", &[damage.into()]))]));
            }
        }
    }
    o.set("totalTakenDamage", 0.0);
    ctx.bd_set("totalTakenDamage", row_table(Some("Total damage taken from the enemy after taken as"), &[("Type", "type"), ("Value", "value")]));
    for damage_type in DMG_TYPES {
        let taken = o.num(&format!("{damage_type}TakenDamage"));
        o.set("totalTakenDamage", o.num("totalTakenDamage") + taken);
        ctx.bd_row("totalTakenDamage", row(&[("type", damage_type.to_string()), ("value", fmt("%d", &[taken.into()]))]));
    }
}

/// Damage taken multipliers for hits, reflects and damage over time.
pub(super) fn taken_multipliers(ctx: &Ctx) {
    let o = &ctx.out;
    o.set("AnyTakenReflect", false);
    for damage_type in DMG_TYPES {
        let typed = |suffix: &str| format!("{damage_type}{suffix}");
        let mut base_taken_inc = ctx.sum(ModType::Inc, &["DamageTaken", &typed("DamageTaken")]);
        let mut base_taken_more = ctx.more(&["DamageTaken", &typed("DamageTaken")]);
        if is_elemental(damage_type) {
            base_taken_inc += ctx.sum(ModType::Inc, &["ElementalDamageTaken"]);
            base_taken_more *= ctx.more(&["ElementalDamageTaken"]);
        }
        {
            let mut taken_inc = base_taken_inc + ctx.sum(ModType::Inc, &["DamageTakenWhenHit", &typed("DamageTakenWhenHit")]);
            let mut taken_more = base_taken_more * ctx.more(&["DamageTakenWhenHit", &typed("DamageTakenWhenHit")]);
            if is_elemental(damage_type) {
                taken_inc += ctx.sum(ModType::Inc, &["ElementalDamageTakenWhenHit"]);
                taken_more *= ctx.more(&["ElementalDamageTakenWhenHit"]);
            }
            o.set(&typed("TakenHitMult"), ((1.0 + taken_inc / 100.0) * taken_more).max(0.0));

            for hit_type in ["Attack", "Spell"] {
                let base_taken_inc_type = taken_inc + ctx.sum(ModType::Inc, &[&format!("{hit_type}DamageTaken")]);
                let base_taken_more_type = taken_more * ctx.more(&[&format!("{hit_type}DamageTaken")]);
                let mult = ((1.0 + base_taken_inc_type / 100.0) * base_taken_more_type).max(0.0);
                o.set(&format!("{hit_type}TakenHitMult"), mult);
                o.set(&format!("{damage_type}{hit_type}TakenHitMult"), mult);
            }
            taken_inc += ctx.sum(ModType::Inc, &["ReflectedDamageTaken", &typed("ReflectedDamageTaken")]);
            taken_more *= ctx.more(&["ReflectedDamageTaken", &typed("ReflectedDamageTaken")]);
            if is_elemental(damage_type) {
                taken_inc += ctx.sum(ModType::Inc, &["ElementalReflectedDamageTaken"]);
                taken_more *= ctx.more(&["ElementalReflectedDamageTaken"]);
            }
            o.set(&typed("TakenReflect"), ((1.0 + taken_inc / 100.0) * taken_more).max(0.0));
            if o.num(&typed("TakenReflect")) != o.num(&typed("TakenHitMult")) {
                // The Lua leaves reflect multipliers disabled here pending a rework.
                o.set("AnyTakenReflect", false);
            }
        }
        {
            let mut taken_inc = base_taken_inc + ctx.sum(ModType::Inc, &["DamageTakenOverTime", &typed("DamageTakenOverTime")]);
            let mut taken_more = base_taken_more * ctx.more(&["DamageTakenOverTime", &typed("DamageTakenOverTime")]);
            if is_elemental(damage_type) {
                taken_inc += ctx.sum(ModType::Inc, &["ElementalDamageTakenOverTime"]);
                taken_more *= ctx.more(&["ElementalDamageTakenOverTime"]);
            }
            let resist = if ctx.flag(&[&format!("SelfIgnore{damage_type}Resistance")]) {
                0.0
            } else {
                o.get(&typed("ResistOverTime")).unwrap_or_else(|| o.num(&typed("Resist")))
            };
            let reduction =
                if ctx.flag(&[&format!("SelfIgnoreBase{damage_type}DamageReduction")]) { 0.0 } else { o.num(&format!("Base{damage_type}DamageReduction")) };
            let mult = ((1.0 - resist / 100.0) * (1.0 - reduction / 100.0) * (1.0 + taken_inc / 100.0) * taken_more).max(0.0);
            o.set(&typed("TakenDotMult"), mult);
            if ctx.bd.is_some() {
                let mut lines = Vec::new();
                multi_chain(
                    &mut lines,
                    &Chain {
                        label: Some("DoT Multiplier:".into()),
                        links: vec![
                            ChainLink::new("%.2f ^8(resistance)", 1.0 - resist / 100.0),
                            ChainLink::with_args(
                                "%.2f ^8(%s damage reduction)",
                                vec![(1.0 - reduction / 100.0).into(), damage_type.to_lowercase().into()],
                            ),
                            ChainLink::new("%.2f ^8(increased/reduced damage taken)", 1.0 + taken_inc / 100.0),
                            ChainLink::new("%.2f ^8(more/less damage taken)", taken_more),
                        ],
                        total: Some(fmt("= %.2f", &[mult.into()])),
                        ..Default::default()
                    },
                );
                ctx.bd_lines(&typed("TakenDotMult"), lines);
            }
        }
    }
}

/// Incoming hit damage multipliers: armour, resistances, flat damage taken and impale.
pub(super) fn incoming_hit_multipliers(ctx: &Ctx) {
    let o = &ctx.out;
    let data = pob_data::global();
    let category = ctx.category.as_str();
    o.set("totalTakenHit", 0.0);
    ctx.bd_set(
        "totalTakenHit",
        row_table(Some("Total damage taken after mitigation"), &[
            ("Type", "type"),
            ("Incoming", "incoming"),
            ("Mult", "mult"),
            ("Value", "value"),
        ]),
    );
    let impale_flags = if matches!(category, "Melee" | "Projectile" | "Average") { ModFlag::Attack } else { 0 };
    let impale_cfg = ModCfg::flags(impale_flags);
    let enemy_impale_chance = ctx.enemy_db.sum(ModType::Base, Some(&impale_cfg), &["ImpaleChance"])
        * if category == "Average" { 0.5 } else { 1.0 }
        * (1.0 - o.get("ImpaleAvoidChance").unwrap_or(0.0));
    for damage_type in DMG_TYPES {
        let typed = |suffix: &str| format!("{damage_type}{suffix}");
        let resist = if ctx.flag(&[&format!("SelfIgnore{damage_type}Resistance")]) {
            0.0
        } else {
            o.get(&typed("ResistWhenHit")).unwrap_or_else(|| o.num(&typed("Resist")))
        };
        let reduction = if ctx.flag(&[&format!("SelfIgnoreBase{damage_type}DamageReduction")]) {
            0.0
        } else {
            o.get(&format!("Base{damage_type}DamageReductionWhenHit")).unwrap_or_else(|| o.num(&format!("Base{damage_type}DamageReduction")))
        };
        let enemy_pen = if ctx.flag(&[&format!("SelfIgnore{damage_type}Resistance"), &format!("EnemyCannotPen{damage_type}Resistance")]) {
            0.0
        } else {
            o.num(&typed("EnemyPen"))
        };
        let enemy_overwhelm = if ctx.flag(&[&format!("SelfIgnore{damage_type}DamageReduction")]) { 0.0 } else { o.num(&typed("EnemyOverwhelm")) };
        let damage = o.num(&typed("TakenDamage"));
        let mut impale_damage = if enemy_impale_chance > 0.0 && damage_type == "Physical" { damage * data.misc_num("ImpaleStoredDamageBase") } else { 0.0 };

        let mut armour_reduct = 0.0;
        let mut impale_armour_reduct = 0.0;
        let mut percent_of_armour_applies = 0.0;
        if !ctx.flag(&[&format!("ArmourDoesNotApplyTo{damage_type}DamageTaken")]) {
            percent_of_armour_applies = ctx.sum(ModType::Base, &[&format!("ArmourAppliesTo{damage_type}DamageTaken")]);
        }
        if is_elemental(damage_type) && !ctx.flag(&["ArmourDoesNotApplyToElementalDamageTaken"]) {
            percent_of_armour_applies += ctx.sum(ModType::Base, &["ArmourAppliesToElementalDamageTaken"]);
        }
        let mut effective_applied_armour = (o.num("Armour") * percent_of_armour_applies / 100.0) * (1.0 + o.num("ArmourDefense"));
        let effective_armour_from_armour = effective_applied_armour;
        let percent_applies = |defence: &str| {
            if ctx.flag(&[&format!("{defence}DoesNotApplyTo{damage_type}DamageTaken")]) {
                0.0
            } else {
                ctx.sum(ModType::Base, &[&format!("{defence}AppliesTo{damage_type}DamageTaken")])
            }
        };
        let percent_of_evasion_applies = percent_applies("Evasion");
        let percent_of_energy_shield_applies = percent_applies("EnergyShield");
        // `effectiveArmourFromOther`, walked with `pairs` in the Lua; kept in insertion order.
        let mut effective_armour_from_other: Vec<(&str, f64, f64)> = Vec::new();
        if percent_of_evasion_applies > 0.0 {
            effective_armour_from_other.push(("Evasion", (o.num("Evasion") * percent_of_evasion_applies / 100.0).max(0.0), percent_of_evasion_applies));
        }
        if percent_of_energy_shield_applies > 0.0 {
            effective_armour_from_other.push((
                "Energy Shield",
                (o.num("EnergyShield") * percent_of_energy_shield_applies / 100.0).max(0.0),
                percent_of_energy_shield_applies,
            ));
        }
        for (_, amount, _) in &effective_armour_from_other {
            effective_applied_armour += amount;
        }

        let res_mult = 1.0 - (if resist > 0.0 { (resist - enemy_pen).max(0.0) } else { resist }) / 100.0;
        let mut taken_flat =
            ctx.sum(ModType::Base, &["DamageTaken", &typed("DamageTaken"), "DamageTakenWhenHit", &typed("DamageTakenWhenHit")]);
        match category {
            "Melee" | "Projectile" => {
                taken_flat += ctx.sum(ModType::Base, &[
                    "DamageTakenFromAttacks",
                    &typed("DamageTakenFromAttacks"),
                    &format!("{damage_type}DamageTakenFrom{category}Attacks"),
                ]);
            }
            "Spell" | "SpellProjectile" => {
                taken_flat += ctx.sum(ModType::Base, &[
                    "DamageTakenFromSpells",
                    &typed("DamageTakenFromSpells"),
                    &typed("DamageTakenFromSpellProjectiles"),
                ]);
            }
            "Average" => {
                taken_flat += ctx.sum(ModType::Base, &["DamageTakenFromAttacks", &typed("DamageTakenFromAttacks")]) / 2.0
                    + ctx.sum(ModType::Base, &[&typed("DamageTakenFromProjectileAttacks")]) / 4.0
                    + ctx.sum(ModType::Base, &["DamageTakenFromSpells", &typed("DamageTakenFromSpells")]) / 2.0
                    + ctx.sum(ModType::Base, &["DamageTakenFromSpellProjectiles", &typed("DamageTakenFromSpellProjectiles")]) / 4.0;
            }
            _ => {}
        }
        o.set(&typed("takenFlat"), taken_flat);
        let reduction_max = o.num(&typed("DamageReductionMax"));
        if effective_applied_armour > 0.0 {
            armour_reduct = armour_reduction(effective_applied_armour, damage);
            armour_reduct = reduction_max.min(armour_reduct);
            if impale_damage > 0.0 {
                impale_armour_reduct = reduction_max.min(armour_reduction(effective_applied_armour, impale_damage));
            }
        }
        let total_reduct = reduction_max.min(armour_reduct + reduction);
        let reduct_mult = 1.0 - reduction_max.min(total_reduct - enemy_overwhelm).max(0.0) / 100.0;
        o.set(&typed("DamageReduction"), 100.0 - reduct_mult * 100.0);
        if impale_damage > 0.0 {
            impale_damage *= res_mult * (1.0 - reduction_max.min(reduction_max.min(impale_armour_reduct + reduction) - enemy_overwhelm).max(0.0) / 100.0);
            impale_damage = impale_damage * enemy_impale_chance / 100.0 * 5.0 * o.num(&typed("TakenReflect"));
        }
        if ctx.bd.is_some() {
            let mut lines = Vec::new();
            if armour_reduct != 0.0 {
                let default_applies = if damage_type == "Physical" { 100.0 } else { 0.0 };
                if percent_of_armour_applies != default_applies && percent_of_armour_applies > 0.0 {
                    lines.push(fmt("%d%% percent of Armour applies", &[percent_of_armour_applies.into()]));
                    lines.push(fmt("Armour contributing to reduction: %d", &[effective_armour_from_armour.into()]));
                }
                if effective_armour_from_armour == effective_applied_armour {
                    lines.push(fmt("Reduction from Armour: %d%%", &[armour_reduct.into()]));
                } else {
                    for (label, amount, percent) in &effective_armour_from_other {
                        lines.push(fmt("%d%% percent of %s applies", &[(*percent).into(), (*label).into()]));
                        lines.push(fmt("%s contributing to reduction: %d", &[(*label).into(), (*amount).into()]));
                    }
                    lines.push(fmt("Combined Defence used for reduction: %d", &[effective_applied_armour.into()]));
                    lines.push(fmt("Reduction from combined Defence: %d%%", &[armour_reduct.into()]));
                }
                if res_mult != 1.0 {
                    lines.push(fmt("Enemy Hit Damage After Resistance: %d ^8(total incoming damage)", &[(damage * res_mult).into()]));
                } else {
                    lines.push(fmt("Enemy Hit Damage: %d ^8(total incoming damage)", &[damage.into()]));
                }
            }
            if reduction != 0.0 {
                lines.push(fmt("Base %s Damage Reduction: %d%%", &[damage_type.into(), reduction.into()]));
            }
            if enemy_overwhelm != 0.0 {
                lines.push(fmt("Enemy Overwhelm %s Damage: %d%%", &[damage_type.into(), enemy_overwhelm.into()]));
            }
            let parts = [armour_reduct, reduction, enemy_overwhelm].iter().filter(|v| **v != 0.0).count();
            if parts >= 2 {
                lines.push(fmt("Total %s Damage Reduction: %d%%", &[damage_type.into(), (100.0 - reduct_mult * 100.0).into()]));
            }
            ctx.bd_lines(&typed("DamageReduction"), lines);
        }
        let mut taken_mult = o.num(&typed("TakenHitMult"));
        let mut spell_suppress_mult = 1.0;
        let full_suppress = o.num("EffectiveSpellSuppressionChance") == 100.0;
        match category {
            "Melee" | "Projectile" => taken_mult = o.num(&typed("AttackTakenHitMult")),
            "Spell" | "SpellProjectile" => {
                taken_mult = o.num(&typed("SpellTakenHitMult"));
                spell_suppress_mult = if full_suppress { 1.0 - o.num("SpellSuppressionEffect") / 100.0 } else { 1.0 };
            }
            "Average" => {
                taken_mult = (o.num(&typed("SpellTakenHitMult")) + o.num(&typed("AttackTakenHitMult"))) / 2.0;
                spell_suppress_mult = if full_suppress { 1.0 - o.num("SpellSuppressionEffect") / 100.0 / 2.0 } else { 1.0 };
            }
            _ => {}
        }
        let deflect_multi = if o.num("DeflectChance") == 100.0 { 1.0 - o.num("DeflectEffect") / 100.0 } else { 1.0 };
        o.set(&typed("EffectiveAppliedArmour"), effective_applied_armour);
        o.set(&typed("ResistTakenHitMulti"), res_mult);
        let after_reduction_multi = taken_mult * spell_suppress_mult * deflect_multi;
        o.set(&typed("AfterReductionTakenHitMulti"), after_reduction_multi);
        let base_mult = res_mult * reduct_mult;
        o.set(&typed("BaseTakenHitMult"), base_mult * after_reduction_multi);
        let taken_mult_reflect = o.num(&typed("TakenReflect"));
        let final_reflect = base_mult * taken_mult_reflect;
        let taken_hit = (damage * base_mult + taken_flat).max(0.0) * after_reduction_multi + impale_damage;
        o.set(&typed("TakenHit"), taken_hit);
        let taken_hit_mult = if damage > 0.0 { taken_hit / damage } else { 0.0 };
        o.set(&typed("TakenHitMult"), taken_hit_mult);
        o.set("totalTakenHit", o.num("totalTakenHit") + taken_hit);
        let any_taken_reflect = o.flag("AnyTakenReflect");
        if any_taken_reflect {
            o.set(&typed("TakenReflectMult"), final_reflect);
        }
        if ctx.bd.is_none() {
            continue;
        }
        let mut lines = Vec::new();
        if reduction != 0.0 {
            lines.push(fmt("Base %s Damage Taken: %.2f", &[damage_type.into(), (1.0 - reduction / 100.0).into()]));
        }
        if armour_reduct != 0.0 {
            let default_applies = if damage_type == "Physical" { 100.0 } else { 0.0 };
            if percent_of_armour_applies != default_applies && percent_of_armour_applies > 0.0 {
                lines.push(fmt("%d%% percent of Armour applies", &[percent_of_armour_applies.into()]));
            }
            if effective_armour_from_armour == effective_applied_armour {
                lines.push(fmt("Reduction from Armour: %.2f", &[(1.0 - armour_reduct / 100.0).into()]));
            } else {
                if effective_armour_from_armour > 0.0 {
                    lines.push(fmt("Armour contributing to reduction: %d", &[effective_armour_from_armour.into()]));
                }
                for (label, amount, percent) in &effective_armour_from_other {
                    lines.push(fmt("%d%% percent of %s applies", &[(*percent).into(), (*label).into()]));
                    lines.push(fmt("%s contributing to reduction: %d", &[(*label).into(), (*amount).into()]));
                }
                lines.push(fmt("Combined Defence used for reduction: %d", &[effective_applied_armour.into()]));
                lines.push(fmt("Reduction from combined Defence: %.2f", &[(1.0 - armour_reduct / 100.0).into()]));
            }
        }
        if enemy_overwhelm != 0.0 {
            lines.push(fmt("+ Enemy Overwhelm %s Damage: %.2f", &[damage_type.into(), (enemy_overwhelm / 100.0).into()]));
        }
        if reduction != 0.0 || armour_reduct != 0.0 || enemy_overwhelm != 0.0 {
            lines.push(fmt("= %.2f", &[reduct_mult.into()]));
        }
        if resist != 0.0 {
            lines.push(fmt("Resistance: %.2f", &[(1.0 - resist / 100.0).into()]));
        }
        if enemy_pen != 0.0 {
            lines.push(fmt("+ Enemy Pen: %.2f", &[(enemy_pen / 100.0).into()]));
        }
        if resist <= 0.0 && enemy_pen != 0.0 {
            lines.push(fmt("= %.2f ^8(Negative resistance unaffected by penetration)", &[res_mult.into()]));
        } else if resist - enemy_pen < 0.0 {
            lines.push(fmt("= %.2f ^8(Penetration cannot bring resistances below 0)", &[res_mult.into()]));
        } else if resist != 0.0 {
            lines.push(fmt("= %.2f", &[res_mult.into()]));
        }
        if res_mult != 1.0 && reduct_mult != 1.0 {
            lines.push(fmt("%.2f x %.2f = %.3f", &[res_mult.into(), reduct_mult.into(), base_mult.into()]));
        }
        if taken_flat != 0.0 {
            lines.push(fmt("+ Flat: %d", &[taken_flat.into()]));
        }
        if taken_mult != 1.0 {
            lines.push(fmt("x Taken: %.3f", &[taken_mult.into()]));
        }
        if spell_suppress_mult != 1.0 {
            lines.push(fmt("x Spell Suppression: %.3f", &[spell_suppress_mult.into()]));
        }
        if deflect_multi != 1.0 {
            lines.push(fmt("x Deflection: %.3f", &[deflect_multi.into()]));
        }
        if impale_damage != 0.0 {
            lines.push(fmt("+ Impale: %.1f", &[impale_damage.into()]));
        }
        if taken_flat != 0.0 || after_reduction_multi != 1.0 || impale_damage != 0.0 {
            lines.push(fmt("= %.3f", &[taken_hit_mult.into()]));
        }
        ctx.bd_lines(&typed("TakenHitMult"), lines);
        if any_taken_reflect {
            let mut lines = vec![fmt("Resistance: %.3f", &[(1.0 - resist / 100.0).into()])];
            if enemy_pen > 0.0 {
                lines.push(fmt("Enemy Pen: %.2f", &[enemy_pen.into()]));
            }
            lines.push(fmt("Taken: %.3f", &[taken_mult_reflect.into()]));
            lines.push(fmt("= %.3f", &[final_reflect.into()]));
            ctx.bd_lines(&typed("TakenReflectMult"), lines);
        }
    }
}
