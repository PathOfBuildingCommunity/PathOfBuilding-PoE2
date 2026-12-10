//! Enemy mitigation of a hit (`CalcOffence.lua`, "Apply enemy resistances and damage
//! taken modifiers"): armour and physical damage reduction, resistances, penetration,
//! damage taken, and the `<Type>EffMult` output and breakdown.

use pob_core::{Mod, ModTag, ModType, TagType};

use super::helpers::{calc_hit_resist, calc_resist_for_type};
use super::{Ctx, DMG_TYPES, Pass, is_elemental, push_line};
use crate::breakdown::{self, EffMultExtra, fmt};
use crate::calc_tools::val;
use crate::defence::armour_reduction_f;
use crate::mod_store::ModCfg;
use crate::model::TableExt;

/// The enemy resistance used for a hit and the penetration that applies to it.
struct HitResist {
    resist: f64,
    pen: f64,
    min_pen: f64,
    /// The damage type whose resistance is used (`sourceRes` before labelling).
    source_res: &'static str,
    /// Extra increased damage taken (`ElementalDamageTaken`).
    taken_inc: f64,
}

/// The effective DPS multiplier of one damage type's hit (`effMult`), also stored as
/// `output.<Type>EffMult`. `hit_avg` is the pre-mitigation average hit, used for armour.
pub(super) fn effective_multiplier(ctx: &Ctx, pass: &Pass, damage_type: &'static str, hit_avg: f64, crit: bool) -> f64 {
    let sml = &ctx.skill_mod_list;
    let enemy_db = &ctx.enemy_db;
    let cfg = &pass.cfg;
    let c = Some(cfg);
    let taken_type = format!("{damage_type}DamageTaken");
    let mut taken_inc = enemy_db.sum(ModType::Inc, c, &["DamageTaken", &taken_type]);
    let taken_more = enemy_db.more(c, &["DamageTaken", &taken_type]);

    let hit_resist = if damage_type == "Physical" {
        HitResist { resist: physical_resist(ctx, cfg, hit_avg), pen: 0.0, min_pen: 0.0, source_res: damage_type, taken_inc: 0.0 }
    } else {
        non_physical_resist(ctx, cfg, damage_type)
    };
    let HitResist { resist, pen, min_pen, .. } = hit_resist;
    taken_inc += hit_resist.taken_inc;

    let invert_chance =
        if is_elemental(damage_type) { sml.sum(ModType::Chance, c, &["HitsInvertEleResChance"]).clamp(0.0, 1.0) } else { 0.0 };
    let source_res = resist_source_label(ctx, hit_resist.source_res);
    if ctx.flag("projectile") {
        taken_inc += enemy_db.sum(ModType::Inc, None, &["ProjectileDamageTaken"]);
    }
    if ctx.flag("projectile") && ctx.flag("attack") {
        taken_inc += enemy_db.sum(ModType::Inc, None, &["ProjectileAttackDamageTaken"]);
    }
    if ctx.flag("trap") || ctx.flag("mine") {
        taken_inc += enemy_db.sum(ModType::Inc, None, &["TrapMineDamageTaken"]);
    }
    let mut eff_mult = (1.0 + taken_inc / 100.0) * taken_more;
    let use_res = use_this_resist(ctx, c, damage_type);
    let mut effective_resist = resist;
    let cannot_ele_pen_ignore = is_elemental(damage_type) && sml.flag(c, &["CannotElePenIgnore"]);
    let ignore_non_negative_ele_res = is_elemental(damage_type) && ctx.mod_db.flag(c, &["IgnoreNonNegativeEleRes"]);
    let normal_hit_resist = calc_hit_resist(resist, min_pen, pen, cannot_ele_pen_ignore, ignore_non_negative_ele_res);
    let inverted_hit_resist = calc_hit_resist(-resist, min_pen, pen, cannot_ele_pen_ignore, ignore_non_negative_ele_res);
    let uses_resistance = cannot_ele_pen_ignore || use_res;
    if uses_resistance {
        effective_resist = if is_elemental(damage_type) && invert_chance > 0.0 {
            normal_hit_resist * (1.0 - invert_chance) + inverted_hit_resist * invert_chance
        } else {
            normal_hit_resist
        };
        eff_mult *= 1.0 - effective_resist / 100.0;
    }
    pass.output.borrow_mut().set(format!("{damage_type}EffMult"), eff_mult);

    let Some(b) = pass.breakdown.as_ref().filter(|_| !crit) else { return eff_mult };
    let changed = eff_mult != 1.0 || source_res != damage_type || invert_chance > 0.0;
    let shown_pen = if changed && cannot_ele_pen_ignore {
        0.0
    } else if changed || resist - pen < min_pen {
        pen
    } else {
        return eff_mult;
    };
    let breakdown_resist = if invert_chance > 0.0 { resist } else { normal_hit_resist };
    push_line(b, damage_type, fmt("x %.3f ^8(effective DPS modifier)", &[eff_mult.into()]));
    let lines = breakdown::eff_mult(
        damage_type,
        breakdown_resist,
        shown_pen,
        taken_inc,
        eff_mult,
        taken_more,
        Some(source_res.as_str()),
        uses_resistance,
        EffMultExtra {
            invert_chance: Some(invert_chance),
            min_pen: Some(min_pen),
            effective_resist: Some(effective_resist),
            normal_hit_resist: Some(normal_hit_resist),
            inverted_hit_resist: Some(inverted_hit_resist),
        },
    );
    b.borrow_mut().set_lines(format!("{damage_type}EffMult"), lines);
    eff_mult
}

/// `useThisResist(cfg, damageType)`: false when the skill ignores the damage type's
/// resistance or the enemy ignores its own.
fn use_this_resist(ctx: &Ctx, cfg: Option<&ModCfg>, damage_type: &str) -> bool {
    let ignore = format!("Ignore{damage_type}Resistance");
    let mut names = vec![ignore.as_str()];
    if is_elemental(damage_type) {
        names.push("IgnoreElementalResistances");
    }
    !ctx.skill_mod_list.flag(cfg, &names) && !ctx.enemy_db.flag(None, &[&format!("SelfIgnore{damage_type}Resistance")])
}

/// The enemy's physical damage reduction against a hit, from armour (with armour break
/// below zero and ignored armour) and flat reduction.
fn physical_resist(ctx: &Ctx, cfg: &ModCfg, hit_avg: f64) -> f64 {
    let sml = &ctx.skill_mod_list;
    let enemy_db = &ctx.enemy_db;
    let c = Some(cfg);
    let data = pob_data::global();
    let mut enemy_armour_min = 0.0;
    if ctx.mod_db.get_condition("CanArmourBreakBelowZero", c, false) {
        let config_armour = enemy_db.sum(ModType::Base, Some(&ModCfg::source("Config")), &["Armour"]);
        enemy_armour_min = -config_armour;
        // Replacing keeps the max armour break mod from doubling up across passes.
        enemy_db.replace_mod(
            Mod::new("Armour", ModType::Override, -config_armour)
                .with_source("ArmourBreak")
                .with_tag(ModTag::new(TagType::Condition).with("var", "ArmourBrokenBelowZeroMax"))
                .with_tag(ModTag::new(TagType::GlobalEffect).with("effectType", "Debuff").with("effectName", "ArmourBreak")),
        );
    }
    let mut enemy_armour = enemy_db.override_num(None, &["Armour"]).unwrap_or_else(|| val(enemy_db, "Armour", None).max(enemy_armour_min));
    let chance_ignore_enemy_armour = (sml.sum(ModType::Base, c, &["ChanceToIgnoreEnemyArmour"]) / 100.0).min(1.0);
    let ignore_enemy_armour = if sml.flag(c, &["IgnoreEnemyArmour"]) { enemy_armour } else { val(enemy_db, "IgnoreArmour", None) };
    if enemy_armour > 0.0 {
        enemy_armour = (enemy_armour - ignore_enemy_armour).max(0.0);
    }
    let armour_reduction = armour_reduction_f(enemy_armour, hit_avg * sml.more(c, &["CalcArmourAsThoughDealing"]));
    let mut chance_ignore_reduction = sml.sum(ModType::Base, c, &["ChanceToIgnoreEnemyPhysicalDamageReduction"]).min(100.0);
    if chance_ignore_reduction > 0.0 && chance_ignore_reduction < 100.0 {
        match ctx.env.config_input().opt_str("ChanceToIgnoreEnemyPhysicalDamageReductionMode") {
            Some("MAX") => chance_ignore_reduction = 100.0,
            Some("MIN") => chance_ignore_reduction = 0.0,
            _ => {}
        }
    }
    if sml.flag(c, &["IgnoreEnemyPhysicalDamageReduction"]) || chance_ignore_reduction >= 100.0 {
        return 0.0;
    }
    let reduction = enemy_db.sum(ModType::Base, None, &["PhysicalDamageReduction"])
        + sml.sum(ModType::Base, c, &["EnemyPhysicalDamageReduction"])
        + armour_reduction * (1.0 - chance_ignore_enemy_armour);
    let resist = reduction.max(-data.misc_num("NegArmourDmgBonusCap")).min(data.misc_num("EnemyPhysicalDamageReductionCap"));
    if resist > 0.0 {
        let partial_ignore = sml.sum(ModType::Base, None, &["PartialIgnoreEnemyPhysicalDamageReduction"]);
        resist * (1.0 - (partial_ignore / 100.0 + chance_ignore_reduction / 100.0))
    } else {
        resist
    }
}

/// The resistance and penetration of an elemental or chaos hit, using the lowest (or
/// highest) elemental resistance when the skill says so.
fn non_physical_resist(ctx: &Ctx, cfg: &ModCfg, damage_type: &'static str) -> HitResist {
    let sml = &ctx.skill_mod_list;
    let c = Some(cfg);
    let penetration = |element: &str| {
        let pen = sml.sum(ModType::Base, c, &[&format!("{element}Penetration"), "ElementalPenetration"]);
        let min_pen = sml.sum(ModType::Base, c, &[&format!("{element}PenetrationMinimum"), "ElementalPenetrationMinimum"]);
        (pen, min_pen)
    };
    let elemental_taken = || ctx.enemy_db.sum(ModType::Inc, c, &["ElementalDamageTaken"]);
    let mut r =
        HitResist { resist: calc_resist_for_type(ctx, damage_type, c), pen: 0.0, min_pen: 0.0, source_res: damage_type, taken_inc: 0.0 };
    let chaos_uses_other =
        (sml.flag(c, &["ChaosDamageUsesLowestResistance"]) || sml.flag(c, &["ChaosDamageUsesHighestResistance"])) && damage_type == "Chaos";
    if chaos_uses_other || (sml.flag(c, &["ElementalDamageUsesLowestResistance"]) && is_elemental(damage_type)) {
        let mut element_used = damage_type;
        if is_elemental(damage_type) {
            r.taken_inc += elemental_taken();
        }
        for ele_damage_type in DMG_TYPES {
            if !is_elemental(ele_damage_type) || !use_this_resist(ctx, c, ele_damage_type) || damage_type == ele_damage_type {
                continue;
            }
            let current_element_resist = calc_resist_for_type(ctx, ele_damage_type, c);
            let better = if sml.flag(c, &["ChaosDamageUsesHighestResistance"]) {
                r.resist < current_element_resist
            } else {
                r.resist > current_element_resist
            };
            if better {
                r.resist = current_element_resist;
                element_used = ele_damage_type;
            }
        }
        if is_elemental(element_used) {
            (r.pen, r.min_pen) = penetration(element_used);
        } else if element_used == "Chaos" {
            r.pen = sml.sum(ModType::Base, c, &["ChaosPenetration"]);
        }
        r.source_res = element_used;
    } else if is_elemental(damage_type) {
        (r.pen, r.min_pen) = penetration(damage_type);
        r.taken_inc += elemental_taken();
    } else if damage_type == "Chaos" {
        r.pen = sml.sum(ModType::Base, c, &["ChaosPenetration"]);
    }
    r
}

/// `sourceRes` as shown in the breakdown: the damage type, or whose resistance the enemy
/// copies.
fn resist_source_label(ctx: &Ctx, source_res: &str) -> String {
    let equal_flag = format!("Enemy{source_res}ResistEqualToYours");
    if ctx.env.mod_db.flag(None, &[&equal_flag]) {
        return format!("Your {source_res} Resistance");
    }
    if ctx.env.party_members().is_some_and(|p| p.mod_db().flag(None, &[&equal_flag])) {
        return format!("Party Member {source_res} Resistance");
    }
    source_res.to_string()
}
