//! `canDeal` and the damage conversion table (`CalcOffence.lua`, "Cache global damage
//! disabling flags" to "Configure damage passes").

use pob_core::common::round;
use pob_core::{Table, Value};

use super::helpers::process_damage_conversion;
use super::{ConversionRow, Ctx, DMG_TYPES};

pub(super) fn run(ctx: &mut Ctx) {
    let cfg = Some(&ctx.skill_cfg);
    for (i, damage_type) in DMG_TYPES.iter().enumerate() {
        ctx.can_deal[i] = !ctx.skill_mod_list.flag(cfg, &[&format!("DealNo{damage_type}"), "DealNoDamage"]);
    }

    let sml = &ctx.skill_mod_list;
    let cfg = &ctx.skill_cfg;
    let mut table = [ConversionRow::default(); 5];
    ctx.gain_table = [[None; 5]; 5];

    for (i, damage_type) in DMG_TYPES.iter().enumerate() {
        let (skill_conv, skill_total) = process_damage_conversion(sml, cfg, damage_type, true);
        table[i].to = skill_conv;
        table[i].mult = 1.0 - (skill_total / 100.0).min(1.0);
    }

    for (i, damage_type) in DMG_TYPES.iter().enumerate() {
        // `tempConversions[fromType]`: `mult` for the unconverted share of this type,
        // `base` for a share already converted to another type.
        let mut temp: Vec<(usize, f64, [f64; 5])> = Vec::new();
        if table[i].mult > 0.0 {
            let (global_conv, global_total) = process_damage_conversion(sml, cfg, damage_type, false);
            if global_total > 0.0 {
                let unconverted = table[i].mult;
                temp.push((i, unconverted * (1.0 - global_total / 100.0), global_conv.map(|g| unconverted * g)));
            }
        }
        for (j, to_type) in DMG_TYPES.iter().enumerate() {
            let amount = table[i].to[j];
            if amount <= 0.0 {
                continue;
            }
            let (global_conv, global_total) = process_damage_conversion(sml, cfg, to_type, false);
            if global_total > 0.0 {
                temp.retain(|(from, _, _)| *from != j);
                temp.push((j, amount * (1.0 - global_total / 100.0), global_conv.map(|g| amount * g)));
            }
        }
        // The Lua applies `tempConversions` with `pairs`; damage type order is used here.
        temp.sort_by_key(|(from, _, _)| *from);
        for (from, value, conv) in temp {
            if from == i {
                table[i].mult = value;
            } else {
                table[i].to[from] = value;
            }
            for (to, amount) in conv.iter().enumerate() {
                table[i].to[to] += amount;
            }
        }
        // The game stores each final conversion destination as a whole percent.
        let mut converted_total = 0.0;
        for to in &mut table[i].to {
            let conversion = round(*to * 100.0);
            *to = conversion / 100.0;
            converted_total += conversion;
        }
        table[i].mult = 1.0 - (converted_total / 100.0).min(1.0);
    }
    ctx.skill.extra.borrow_mut().set("conversionTable", conversion_table_value(&table));
    ctx.conversion_table = table;
}

/// `activeSkill.conversionTable` as the Lua table: `[from][to]` shares plus `[from].mult`.
fn conversion_table_value(table: &[ConversionRow; 5]) -> Table {
    let mut out = Table::new();
    for (row, from) in table.iter().zip(DMG_TYPES) {
        let mut entry = Table::new();
        for (amount, to) in row.to.iter().zip(DMG_TYPES) {
            entry.set(to, *amount);
        }
        entry.set("mult", row.mult);
        out.set(from, Value::table(entry));
    }
    out
}
