//! The last sections of `calcs.buildDefenceEstimations`: effective pools against damage
//! over time, build and enemy degens, net regeneration and the incoming hit breakdowns.

use pob_core::{ModType, Value};

use super::pools::{ResourcesLost, incoming_damage_breakdown, reduce_pools_by_damage};
use super::{Ctx, DMG_TYPES, color, row, row_table, tonumber};
use crate::breakdown::fmt;
use crate::model::TableExt;

const BUILD_DEGEN_COLS: [(&str, &str); 6] = [
    ("Base Type", "type"),
    ("Final Type", "type2"),
    ("Base", "base"),
    ("Taken As Percent", "conv"),
    ("Multiplier", "mult"),
    ("Total", "total"),
];
const ENEMY_DEGEN_COLS: [(&str, &str); 7] = [
    ("Source", "source"),
    ("Base Type", "type"),
    ("Final Type", "type2"),
    ("Base", "base"),
    ("Taken As Percent", "conv"),
    ("Multiplier", "mult"),
    ("Total", "total"),
];
const NET_REGEN_COLS: [(&str, &str); 2] = [("Type", "type"), ("Degen", "degen")];

/// Effective health pool against damage over time.
pub(super) fn dot_ehp(ctx: &Ctx) {
    let o = &ctx.out;
    for damage_type in DMG_TYPES {
        let total_pool = o.num(&format!("{damage_type}TotalPool"));
        let dot_mult = o.num(&format!("{damage_type}TakenDotMult"));
        let dot_ehp = total_pool / dot_mult;
        o.set(&format!("{damage_type}DotEHP"), dot_ehp);
        ctx.bd_lines(&format!("{damage_type}DotEHP"), vec![
            fmt("Total Pool: %d", &[total_pool.into()]),
            fmt("Dot Damage Taken modifier: %.2f", &[dot_mult.into()]),
            fmt("Total Effective Dot Pool: %d", &[dot_ehp.into()]),
        ]);
    }
}

/// Degens from the build itself and from the enemy, and the net regeneration after them.
pub(super) fn degens(ctx: &Ctx) {
    build_degen(ctx);
    enemy_degen(ctx);
}

fn build_degen(ctx: &Ctx) {
    let o = &ctx.out;
    o.set("TotalBuildDegen", 0.0);
    for (i, damage_type) in DMG_TYPES.iter().enumerate() {
        let base_val = ctx.sum(ModType::Base, &[&format!("{damage_type}Degen")]);
        if base_val <= 0.0 {
            continue;
        }
        // `pairs(damageOverTimeShiftTable[type])`, walked in damage type order.
        let shift = ctx.actor.damage_over_time_shift_table.borrow()[i];
        for (j, converted_type) in DMG_TYPES.iter().enumerate() {
            let convert_percent = shift[j];
            if convert_percent <= 0.0 {
                continue;
            }
            let dot_mult = o.num(&format!("{converted_type}TakenDotMult"));
            let total = base_val * (convert_percent / 100.0) * dot_mult;
            let key = format!("{converted_type}BuildDegen");
            o.set(&key, o.get(&key).unwrap_or(0.0) + total);
            o.set("TotalBuildDegen", o.num("TotalBuildDegen") + total);
            if ctx.bd.is_none() {
                continue;
            }
            let cells = degen_cells(None, damage_type, base_val, convert_percent, dot_mult, total);
            if !ctx.bd_has("TotalBuildDegen") {
                ctx.bd_set("TotalBuildDegen", row_table(None, &BUILD_DEGEN_COLS));
            }
            let mut total_row = row(&cells);
            total_row.set("type2", *converted_type);
            ctx.bd_row("TotalBuildDegen", total_row);
            if !ctx.bd_has(&key) {
                ctx.bd_set(&key, row_table(None, &[BUILD_DEGEN_COLS[0], BUILD_DEGEN_COLS[2], BUILD_DEGEN_COLS[3], BUILD_DEGEN_COLS[4], BUILD_DEGEN_COLS[5]]));
            }
            ctx.bd_row(&key, row(&cells));
        }
    }
    if o.num("TotalBuildDegen") == 0.0 {
        o.set("TotalBuildDegen", Value::Nil);
        return;
    }
    let net = NetRegen::new(ctx, "Net");
    let mut totals = (0.0, 0.0, 0.0);
    for damage_type in DMG_TYPES {
        let Some(degen) = o.get(&format!("{damage_type}BuildDegen")) else { continue };
        totals = net.add(ctx, damage_type, degen, totals);
    }
    let (life, mana, energy_shield) = totals;
    let net_life = o.num("LifeRegenRecovery") - life;
    let net_mana = o.num("ManaRegenRecovery") - mana;
    let net_energy_shield = o.num("EnergyShieldRegenRecovery") - energy_shield;
    let net_ward = o.num("WardRegenRecovery");
    o.set("NetLifeRegen", net_life);
    o.set("NetManaRegen", net_mana);
    o.set("NetEnergyShieldRegen", net_energy_shield);
    o.set("NetWardRegen", net_ward);
    let total_net = net_life + net_mana + net_energy_shield + net_ward;
    o.set("TotalNetRegen", total_net);
    if ctx.bd.is_none() {
        return;
    }
    ctx.bd_push("NetLifeRegen", fmt("%.1f ^8(total life regen)", &[o.num("LifeRegenRecovery").into()]));
    ctx.bd_push("NetLifeRegen", fmt("- %.1f ^8(total life degen)", &[life.into()]));
    ctx.bd_push("NetLifeRegen", fmt("= %.1f", &[net_life.into()]));
    ctx.bd_push("NetManaRegen", fmt("%.1f ^8(total mana regen)", &[o.num("ManaRegenRecovery").into()]));
    ctx.bd_push("NetManaRegen", fmt("- %.1f ^8(total mana degen)", &[mana.into()]));
    ctx.bd_push("NetManaRegen", fmt("= %.1f", &[net_mana.into()]));
    ctx.bd_lines("NetWardRegen", vec![fmt("%.1f ^8(total runic ward regen)", &[net_ward.into()])]);
    ctx.bd_push("NetEnergyShieldRegen", fmt("%.1f ^8(total energy shield regen)", &[o.num("EnergyShieldRegenRecovery").into()]));
    ctx.bd_push("NetEnergyShieldRegen", fmt("- %.1f ^8(total energy shield degen)", &[energy_shield.into()]));
    ctx.bd_push("NetEnergyShieldRegen", fmt("= %.1f", &[net_energy_shield.into()]));
    ctx.bd_lines("TotalNetRegen", vec![
        fmt("Net Life Regen: %.1f", &[net_life.into()]),
        fmt("+ Net Mana Regen: %.1f", &[net_mana.into()]),
        fmt("+ Net Energy Shield Regen: %.1f", &[net_energy_shield.into()]),
        fmt("+ Net Runic Ward Regen: %.1f", &[net_ward.into()]),
        fmt("= Total Net Regen: %.1f", &[total_net.into()]),
    ]);
}

/// Enemy degens: configured damage over time, or the enemy's ignites and poisons.
fn enemy_degen(ctx: &Ctx) {
    let o = &ctx.out;
    let data = pob_data::global();
    let dot_category = ctx.category == "DamageOverTime";
    let enemy_crit_ailment_effect = 1.0 + o.get("EnemyCritChance").unwrap_or(0.0) / 100.0 * 0.5 * (1.0 - o.num("CritExtraDamageReduction") / 100.0);
    // Keeps ailments from showing up when the enemy has a low crit chance and no other way
    // to apply them.
    let enemy_crit_threshold = 10.1;
    let enemy_bleed_chance = 0.0;
    let mut enemy_ignite_chance = 0.0;
    if o.get("SelfIgniteEffect") != Some(0.0) && o.num("IgniteAvoidChance") < 100.0 && o.get("SelfIgniteDuration") != Some(0.0) && !dot_category {
        enemy_ignite_chance = ctx.enemy_db.sum(ModType::Base, None, &["IgniteChance", "ElementalAilmentChance", "AilmentChance"]);
        let enemy_crit_chance = o.num("EnemyCritChance");
        let enemy_crit_ailment_chance = if !ctx.flag(&["CritsOnYouDontAlwaysApplyElementalAilments"])
            && (enemy_crit_chance > enemy_crit_threshold || enemy_ignite_chance > 0.0)
        {
            enemy_crit_chance
        } else {
            0.0
        };
        enemy_ignite_chance = (enemy_crit_ailment_chance + (1.0 - enemy_crit_ailment_chance / 100.0) * enemy_ignite_chance)
            * (1.0 - o.num("IgniteAvoidChance") / 100.0);
    }
    let mut enemy_poison_chance = 0.0;
    if o.get("SelfPoisonEffect") != Some(0.0) && o.num("PoisonAvoidChance") < 100.0 && o.get("SelfPoisonDuration") != Some(0.0) && !dot_category {
        enemy_poison_chance = ctx.enemy_db.sum(ModType::Base, None, &["PoisonChance"]) * (1.0 - o.num("PoisonAvoidChance") / 100.0);
    }
    let any_ailment = enemy_ignite_chance + enemy_poison_chance + enemy_bleed_chance > 0.0;
    if !(dot_category || any_ailment) {
        return;
    }
    o.set("TotalDegen", o.get("TotalBuildDegen").unwrap_or(0.0));
    if dot_category {
        let input = ctx.env.config_input();
        let placeholder = ctx.env.config_placeholder();
        for (i, damage_type) in DMG_TYPES.iter().enumerate() {
            let key = format!("enemy{damage_type}Damage");
            let (source, base_val) = match tonumber(input.value(&key)) {
                Some(value) => ("Config", value),
                None => ("Default", tonumber(placeholder.value(&key)).unwrap_or(0.0)),
            };
            if base_val > 0.0 {
                add_enemy_degen(ctx, source, i, base_val);
            }
        }
    } else {
        // `pairs(ailmentList)` over Bleed, Ignite and Poison; walked in that order.
        // Bleed never applies here, its chance is always 0.
        let mut ailments: Vec<(&str, usize, Vec<&str>)> = Vec::new();
        if enemy_ignite_chance > 0.0 {
            let source_types = if ctx.enemy_db.flag(None, &["AllDamageIgnites"]) { DMG_TYPES.to_vec() } else { vec!["Fire"] };
            ailments.push(("Ignite", 3, source_types));
        }
        if enemy_poison_chance > 0.0 {
            ailments.push(("Poison", 4, vec!["Physical", "Chaos"]));
        }
        for (source, ailment_type, source_types) in ailments {
            let taken: f64 = source_types.iter().map(|t| o.num(&format!("{t}TakenDamage"))).sum();
            let base_val = taken
                * data.misc_num(&format!("{source}PercentBase"))
                * (enemy_crit_ailment_effect / o.num("EnemyCritEffect"))
                * o.num(&format!("Self{source}Effect"))
                / 100.0;
            if base_val > 0.0 {
                add_enemy_degen(ctx, source, ailment_type, base_val);
            }
        }
    }
    if o.get("TotalDegen") == Some(o.get("TotalBuildDegen").unwrap_or(0.0)) {
        o.set("TotalDegen", Value::Nil);
        return;
    }
    comprehensive_net_regen(ctx);
}

/// Adds `base_val` of `DMG_TYPES[from]` damage over time, after taken as conversion and
/// damage over time multipliers, to the enemy degens.
fn add_enemy_degen(ctx: &Ctx, source: &str, from: usize, base_val: f64) {
    let o = &ctx.out;
    let damage_type = DMG_TYPES[from];
    let shift = ctx.actor.damage_over_time_shift_table.borrow()[from];
    for (j, converted_type) in DMG_TYPES.iter().enumerate() {
        let convert_percent = shift[j];
        if convert_percent <= 0.0 {
            continue;
        }
        let dot_mult = o.num(&format!("{converted_type}TakenDotMult"));
        let total = base_val * (convert_percent / 100.0) * dot_mult;
        let key = format!("{converted_type}EnemyDegen");
        o.set(&key, o.get(&key).unwrap_or(0.0) + total);
        o.set("TotalDegen", o.num("TotalDegen") + total);
        if ctx.bd.is_none() {
            continue;
        }
        let cells = degen_cells(Some(source), damage_type, base_val, convert_percent, dot_mult, total);
        if !ctx.bd_has("TotalDegen") {
            ctx.bd_set("TotalDegen", row_table(None, &ENEMY_DEGEN_COLS));
        }
        let mut total_row = row(&cells);
        total_row.set("type2", *converted_type);
        ctx.bd_row("TotalDegen", total_row);
        if !ctx.bd_has(&key) {
            ctx.bd_set(
                &key,
                row_table(None, &[ENEMY_DEGEN_COLS[0], ENEMY_DEGEN_COLS[1], ENEMY_DEGEN_COLS[3], ENEMY_DEGEN_COLS[4], ENEMY_DEGEN_COLS[5], ENEMY_DEGEN_COLS[6]]),
            );
        }
        ctx.bd_row(&key, row(&cells));
    }
}

fn degen_cells(source: Option<&str>, damage_type: &str, base_val: f64, convert_percent: f64, dot_mult: f64, total: f64) -> Vec<(&'static str, String)> {
    let mut cells = Vec::with_capacity(6);
    if let Some(source) = source {
        cells.push(("source", source.to_string()));
    }
    cells.extend([
        ("type", damage_type.to_string()),
        ("base", fmt("%.1f", &[base_val.into()])),
        ("conv", fmt("x %.2f%%", &[convert_percent.into()])),
        ("mult", fmt("x %.2f", &[dot_mult.into()])),
        ("total", fmt("%.1f", &[total.into()])),
    ]);
    cells
}

/// Net regeneration after build and enemy degens, recoup and life lost over time.
fn comprehensive_net_regen(ctx: &Ctx) {
    let o = &ctx.out;
    let net = NetRegen::new(ctx, "ComprehensiveNet");
    let mut totals = (0.0, 0.0, 0.0);
    for damage_type in DMG_TYPES {
        let type_degen = o.get(&format!("{damage_type}BuildDegen")).unwrap_or(0.0) + o.get(&format!("{damage_type}EnemyDegen")).unwrap_or(0.0);
        if type_degen != 0.0 {
            totals = net.add(ctx, damage_type, type_degen, totals);
        }
    }
    let (life, mana, energy_shield) = totals;
    let life_recoup = o.get("LifeRecoupRecoveryAvg").unwrap_or(0.0);
    let mana_recoup = o.get("ManaRecoupRecoveryAvg").unwrap_or(0.0);
    let energy_shield_recoup = o.get("EnergyShieldRecoupRecoveryAvg").unwrap_or(0.0);
    let life_loss_lost = o.get("LifeLossLostAvg").unwrap_or(0.0);
    let net_life = o.num("LifeRegenRecovery") + life_recoup - life - life_loss_lost;
    let net_mana = o.num("ManaRegenRecovery") + mana_recoup - mana;
    let net_ward = o.num("WardRegenRecovery");
    let net_energy_shield = o.num("EnergyShieldRegenRecovery") + energy_shield_recoup - energy_shield;
    o.set("ComprehensiveNetLifeRegen", net_life);
    o.set("ComprehensiveNetManaRegen", net_mana);
    o.set("ComprehensiveNetWardRegen", net_ward);
    o.set("ComprehensiveNetEnergyShieldRegen", net_energy_shield);
    let total_net = net_life + net_mana + net_ward + net_energy_shield;
    o.set("ComprehensiveTotalNetRegen", total_net);
    if ctx.bd.is_none() {
        return;
    }
    ctx.bd_push("ComprehensiveNetLifeRegen", fmt("%.1f ^8(total life regen)", &[o.num("LifeRegenRecovery").into()]));
    if life_recoup != 0.0 {
        ctx.bd_push("ComprehensiveNetLifeRegen", fmt("+ %.1f ^8(average life recoup)", &[life_recoup.into()]));
    }
    ctx.bd_push("ComprehensiveNetLifeRegen", fmt("- %.1f ^8(total life degen)", &[life.into()]));
    if life_loss_lost != 0.0 {
        ctx.bd_push("ComprehensiveNetLifeRegen", fmt("- %.1f ^8(average life lost over time)", &[life_loss_lost.into()]));
    }
    ctx.bd_push("ComprehensiveNetLifeRegen", fmt("= %.1f", &[net_life.into()]));
    ctx.bd_push("ComprehensiveNetManaRegen", fmt("%.1f ^8(total mana regen)", &[o.num("ManaRegenRecovery").into()]));
    if mana_recoup != 0.0 {
        ctx.bd_push("ComprehensiveNetManaRegen", fmt("+ %.1f ^8(average mana recoup)", &[mana_recoup.into()]));
    }
    ctx.bd_push("ComprehensiveNetManaRegen", fmt("- %.1f ^8(total mana degen)", &[mana.into()]));
    ctx.bd_push("ComprehensiveNetManaRegen", fmt("= %.1f", &[net_mana.into()]));
    ctx.bd_lines("ComprehensiveNetWardRegen", vec![fmt("%.1f ^8(total runic ward regen)", &[o.num("WardRegenRecovery").into()])]);
    ctx.bd_push(
        "ComprehensiveNetEnergyShieldRegen",
        fmt("%.1f ^8(total energy shield regen)", &[o.num("EnergyShieldRegenRecovery").into()]),
    );
    if energy_shield_recoup != 0.0 {
        ctx.bd_push("ComprehensiveNetEnergyShieldRegen", fmt("+ %.1f ^8(average energy shield recoup)", &[energy_shield_recoup.into()]));
    }
    ctx.bd_push("ComprehensiveNetEnergyShieldRegen", fmt("- %.1f ^8(total energy shield degen)", &[energy_shield.into()]));
    ctx.bd_push("ComprehensiveNetEnergyShieldRegen", fmt("= %.1f", &[net_energy_shield.into()]));
    ctx.bd_lines("ComprehensiveTotalNetRegen", vec![
        fmt("Net Life Regen: %.1f", &[net_life.into()]),
        fmt("+ Net Mana Regen: %.1f", &[net_mana.into()]),
        fmt("+ Net Runic Ward Regen: %.1f", &[net_ward.into()]),
        fmt("+ Net Energy Shield Regen: %.1f", &[net_energy_shield.into()]),
        fmt("= Total Net Regen: %.1f", &[total_net.into()]),
    ]);
}

/// The `<prefix>LifeRegen`, `<prefix>ManaRegen` and `<prefix>EnergyShieldRegen` degen
/// breakdowns, and the split of each type's degen between life, mana and energy shield.
struct NetRegen {
    life_key: String,
    mana_key: String,
    energy_shield_key: String,
}

impl NetRegen {
    fn new(ctx: &Ctx, prefix: &str) -> Self {
        let net = Self {
            life_key: format!("{prefix}LifeRegen"),
            mana_key: format!("{prefix}ManaRegen"),
            energy_shield_key: format!("{prefix}EnergyShieldRegen"),
        };
        if ctx.bd.is_some() {
            ctx.bd_set(&net.life_key, row_table(Some("Total Life Degen"), &NET_REGEN_COLS));
            ctx.bd_set(&net.mana_key, row_table(Some("Total Mana Degen"), &NET_REGEN_COLS));
            ctx.bd_set(&net.energy_shield_key, row_table(Some("Total Energy Shield Degen"), &NET_REGEN_COLS));
        }
        net
    }

    /// Splits `degen` of `damage_type` between life, mana and energy shield, adds it to
    /// `totals` and records the breakdown rows.
    fn add(&self, ctx: &Ctx, damage_type: &str, degen: f64, totals: (f64, f64, f64)) -> (f64, f64, f64) {
        let o = &ctx.out;
        let taken_from_mana = o.num(&format!("{damage_type}MindOverMatter")) + o.num("sharedMindOverMatter");
        let bypass = o.num(&format!("{damage_type}EnergyShieldBypass"));
        let (life, mana, energy_shield) = if o.num("EnergyShieldRegenRecovery") > 0.0 {
            let (life, energy_shield) = if ctx.flag(&["EnergyShieldProtectsMana"]) {
                (degen * (1.0 - taken_from_mana / 100.0), degen * (1.0 - bypass / 100.0) * (taken_from_mana / 100.0))
            } else {
                (degen * (bypass / 100.0) * (1.0 - taken_from_mana / 100.0), degen * (1.0 - bypass / 100.0))
            };
            (life, degen * (bypass / 100.0) * (taken_from_mana / 100.0), energy_shield)
        } else {
            (degen * (1.0 - taken_from_mana / 100.0), degen * (taken_from_mana / 100.0), 0.0)
        };
        for (key, value) in [(&self.life_key, life), (&self.mana_key, mana), (&self.energy_shield_key, energy_shield)] {
            ctx.bd_row(key, row(&[("type", damage_type.to_string()), ("degen", fmt("%.2f", &[value.into()]))]));
        }
        (totals.0 + life, totals.1 + mana, totals.2 + energy_shield)
    }
}

/// The total taken hit breakdown rows, the resources that hit drains, and each damage
/// type's part of it.
pub(super) fn incoming_damage_breakdowns(ctx: &Ctx) {
    let Some(bd) = &ctx.bd else { return };
    let o = &ctx.out;
    let mut taken_hit = [None; 5];
    for (i, damage_type) in DMG_TYPES.iter().enumerate() {
        let hit = o.num(&format!("{damage_type}TakenHit"));
        taken_hit[i] = (hit > 0.0).then_some(hit);
        ctx.bd_row(
            "totalTakenHit",
            row(&[
                ("type", damage_type.to_string()),
                ("incoming", fmt("%.1f incoming damage", &[o.num(&format!("{damage_type}TakenDamage")).into()])),
                ("mult", fmt("x %.3f damage mult", &[o.num(&format!("{damage_type}TakenHitMult")).into()])),
                ("value", fmt("%d", &[hit.ceil().into()])),
            ]),
        );
    }
    let pools = reduce_pools_by_damage(None, &taken_hit, ctx.actor);
    {
        let mut bd = bd.borrow_mut();
        let table = bd.entry("totalTakenHit");
        table.push("Such a hit would drain the following resources:");
        incoming_damage_breakdown(table, &pools, &o.0.borrow());
    }
    let chaos_not_double = ctx.flag(&["ChaosNotDoubleESDamage"]);
    for (i, damage_type) in DMG_TYPES.iter().enumerate() {
        let lines = type_resource_lines(o, damage_type, &pools.resources_lost[i], chaos_not_double);
        ctx.bd_lines(&format!("{damage_type}TakenHit"), lines);
    }
}

fn type_resource_lines(o: &super::Out, damage_type: &str, lost: &ResourcesLost, chaos_not_double: bool) -> Vec<String> {
    let mut lines = vec![
        fmt("Final %s Damage taken:", &[damage_type.into()]),
        fmt("%.1f incoming damage", &[o.num(&format!("{damage_type}TakenDamage")).into()]),
        fmt("x %.3f damage mult", &[o.num(&format!("{damage_type}TakenHitMult")).into()]),
        fmt("= %.1f", &[o.num(&format!("{damage_type}TakenHit")).into()]),
        "This part of the hit drains the following resources:".to_string(),
    ];
    let mut sum = 0.0;
    let mut add = |lines: &mut Vec<String>, amount: Option<f64>, line: &dyn Fn(f64) -> String| {
        let Some(amount) = amount else { return };
        sum += amount;
        lines.push(line(amount));
    };
    let gem = |label: &'static str| move |amount: f64| fmt(&format!("\t%d {}{label}", color::GEM), &[amount.into()]);
    // The per-type breakdown leaves out companions.
    add(&mut lines, lost.ally("frostShield"), &gem("Frost Shield Life"));
    add(&mut lines, lost.ally("spectres"), &gem("Total Spectre Life"));
    add(&mut lines, lost.ally("totems"), &gem("Total Totem Life"));
    add(&mut lines, lost.ally("vaalRejuvenationTotems"), &gem("Total Vaal Rejuvenation Totem Life"));
    add(&mut lines, lost.ally("radianceSentinel"), &gem("Total Sentinel of Radiance Life"));
    add(&mut lines, lost.ally("soulLink"), &gem("Total Allied Energy shield"));
    add(&mut lines, lost.aegis, &|amount| fmt(&format!("\t%d {}%s Aegis charge", color::GEM), &[amount.into(), damage_type.into()]));
    add(&mut lines, lost.shared_elemental_aegis, &gem("Elemental Aegis charge"));
    add(&mut lines, lost.shared_aegis, &gem("Shared Aegis charge"));
    add(&mut lines, lost.guard, &|amount| fmt(&format!("\n\t%d {}%s Guard charge", color::SCOURGE), &[amount.into(), damage_type.into()]));
    add(&mut lines, lost.shared_guard, &|amount| fmt(&format!("\t%d {}Shared Guard charge", color::SCOURGE), &[amount.into()]));
    add(&mut lines, lost.energy_shield, &|amount| {
        // `Chaos and "<note>" and not ChaosNotDoubleESDamage or ""` yields `true`, not the note.
        let note: Value = if damage_type == "Chaos" && !chaos_not_double { true.into() } else { "".into() };
        fmt(&format!("\t%d {}Energy Shield%s", color::ES), &[amount.into(), note])
    });
    if let Some(prevented) = lost.eternal_life_prevented {
        lines.push(fmt(&format!("\t%d {}Life change prevented by Eternal Life", color::POSITIVE), &[prevented.into()]));
    }
    add(&mut lines, lost.mana, &|amount| fmt(&format!("\t%d {}Mana", color::MANA), &[amount.into()]));
    add(&mut lines, lost.life_loss_prevented.filter(|v| *v > 0.0), &|amount| {
        fmt(&format!("\t%d {}Life ^7Loss Prevented", color::LIFE), &[amount.into()])
    });
    add(&mut lines, lost.life.filter(|v| *v > 0.0), &|amount| fmt(&format!("\t%d {}Life", color::LIFE), &[amount.into()]));
    add(&mut lines, lost.runic_ward, &|amount| fmt(&format!("\t%d {}Runic Ward", color::WARD), &[amount.into()]));
    add(&mut lines, lost.overkill, &|amount| fmt(&format!("\t%d {}Overkill damage", color::NEGATIVE), &[amount.into()]));
    lines.push(fmt("\t^8(%d total)", &[sum.into()]));
    lines
}
