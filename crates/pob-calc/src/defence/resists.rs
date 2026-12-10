//! Resistances: conversions, maximums and totals for the actor and its totems.

use pob_core::common::modf_int;
use pob_core::lua_fmt::num_to_string;
use pob_core::{Mod, ModFlag, ModType};

use super::{OutputAccess, RESIST_TYPE_LIST, is_elemental};
use crate::calc_tools;
use crate::model::ActorRef;
use crate::mod_store::{ModCfg, StoreRef};

/// The resistance section of `calcs.defence`.
pub(super) fn resistances(actor: &ActorRef) {
    let db = actor.mod_db();
    let output = actor.output();
    let breakdown = actor.breakdown();
    let data = pob_data::global();
    let max_resist_cap = data.misc_num("MaxResistCap");

    output.put("PhysicalResist", 0.0);

    convert_max_resists(&db);
    convert_resists(&db);

    if db.flag(None, &["ElementalResistMaxIsHighestResistMax"]) {
        let mut highest_resist_max = 0.0;
        let mut highest_resist_max_type = "";
        for elem in RESIST_TYPE_LIST {
            let resist_max = db
                .override_num(None, &[&format!("{elem}ResistMax")])
                .unwrap_or_else(|| max_resist_cap.min(db.sum(ModType::Base, None, &with_elemental(&format!("{elem}ResistMax"), elem, "ElementalResistMax"))));
            if resist_max > highest_resist_max && is_elemental(elem) {
                highest_resist_max = resist_max;
                highest_resist_max_type = elem;
            }
        }
        for elem in RESIST_TYPE_LIST {
            if is_elemental(elem) {
                let source = format!("{highest_resist_max_type} Melding of the Flesh");
                db.add_mod(Mod::new(format!("{elem}ResistMax"), ModType::Override, highest_resist_max).with_source(source));
            }
        }
    }

    for elem in RESIST_TYPE_LIST {
        let resist = format!("{elem}Resist");
        let totem_resist = format!("Totem{elem}Resist");
        let mut min = data.misc_num("ResistFloor");
        let mut total = db.override_num(None, &[&resist]);
        let mut totem_max = db.override_num(None, &[&format!("Totem{elem}ResistMax")]).unwrap_or_else(|| {
            max_resist_cap.min(db.sum(ModType::Base, None, &with_elemental(&format!("Totem{elem}ResistMax"), elem, "TotemElementalResistMax")))
        });
        let mut totem_total = db.override_num(None, &[&totem_resist]);
        let mut dot_total = None;
        if total.is_none() {
            let names = with_elemental(&resist, elem, "ElementalResist");
            let base = db.sum(ModType::Base, None, &names);
            let inc = calc_tools::mod_mult(&db, None, &names).max(0.0);
            total = Some(base * inc);
            let dot_cfg = ModCfg::flags(ModFlag::Dot);
            let dot_base = db.sum(ModType::Base, Some(&dot_cfg), &names);
            dot_total = Some(dot_base * inc);
        }
        if totem_total.is_none() {
            let names = with_elemental(&totem_resist, elem, "TotemElementalResist");
            let base = db.sum(ModType::Base, None, &names);
            totem_total = Some(base * calc_tools::mod_mult(&db, None, &names).max(0.0));
        }

        let total = modf_int(total.unwrap_or(0.0));
        output.put(format!("{elem}ResistTotal"), total);
        let max_name = format!("{elem}ResistMax");
        let max_names = with_elemental(&max_name, elem, "ElementalResistMax");
        let mut max = if db.flag(None, &["MaxBlockChanceModsApplyMaxResist"]) {
            let block_max_bonus = if db.override_value(None, &["BlockChanceMax"]).truthy() { 0.0 } else { db.sum(ModType::Base, None, &["BlockChanceMax"]) };
            db.override_num(None, &[&format!("{elem}ResistMax")])
                .unwrap_or_else(|| max_resist_cap.min(db.sum(ModType::Base, None, &max_names) + block_max_bonus))
        } else {
            db.override_num(None, &[&format!("{elem}ResistMax")]).unwrap_or_else(|| max_resist_cap.min(db.sum(ModType::Base, None, &max_names)))
        };

        let dot_total = dot_total.map_or(total, modf_int);
        let totem_total = modf_int(totem_total.unwrap_or(0.0));
        min = modf_int(min);
        max = modf_int(max);
        totem_max = modf_int(totem_max);

        let fin = total.min(max).max(min);
        let dot_final = dot_total.min(max).max(min);
        let totem_final = totem_total.min(totem_max).max(min);

        output.put(resist.clone(), fin);
        output.put(format!("{elem}ResistOverCap"), (total - max).max(0.0));
        output.put(format!("{elem}ResistOver75"), (fin - 75.0).max(0.0));
        output.put(format!("Missing{elem}Resist"), (max - fin).max(0.0));
        output.put(format!("{elem}ResistOverTime"), dot_final);
        output.put(totem_resist.clone(), totem_final);
        output.put(format!("Totem{elem}ResistTotal"), totem_total);
        output.put(format!("Totem{elem}ResistOverCap"), (totem_total - totem_max).max(0.0));
        output.put(format!("MissingTotem{elem}Resist"), (totem_max - totem_final).max(0.0));
        if let Some(breakdown) = &breakdown {
            let n = num_to_string;
            let mut bd = breakdown.borrow_mut();
            bd.set_lines(resist, vec![format!("Min: {}%", n(min)), format!("Max: {}%", n(max)), format!("Total: {}%", n(total))]);
            bd.set_lines(totem_resist, vec![format!("Min: {}%", n(min)), format!("Max: {}%", n(totem_max)), format!("Total: {}%", n(totem_total))]);
        }
    }
}

/// `name, isElemental[elem] and elementalName`: the Lua passes `false` for
/// non-elemental types, which matches no mods.
fn with_elemental<'a>(name: &'a str, elem: &str, elemental_name: &'a str) -> Vec<&'a str> {
    if is_elemental(elem) { vec![name, elemental_name] } else { vec![name] }
}

/// `<from>MaxResConvertTo<to>` mods.
fn convert_max_resists(db: &StoreRef) {
    for res_from in RESIST_TYPE_LIST {
        let mut max_res: Option<f64> = None;
        for res_to in RESIST_TYPE_LIST {
            let conversion_rate = db.sum(ModType::Base, None, &[&format!("{res_from}MaxResConvertTo{res_to}")]) / 100.0;
            if conversion_rate == 0.0 {
                continue;
            }
            let max_res = *max_res.get_or_insert_with(|| non_base_total(db, ModType::Base, &format!("{res_from}ResistMax")));
            if max_res != 0.0 {
                let source = format!("{res_from} To {res_to} Max Resistance Conversion");
                db.add_mod(Mod::new(format!("{res_to}ResistMax"), ModType::Base, max_res * conversion_rate).with_source(source));
            }
        }
    }
}

/// `<from>ResConvertTo<to>` mods.
fn convert_resists(db: &StoreRef) {
    for res_from in RESIST_TYPE_LIST {
        let mut res: Option<f64> = None;
        for res_to in RESIST_TYPE_LIST {
            let conversion_rate = db.sum(ModType::Base, None, &[&format!("{res_from}ResConvertTo{res_to}")]) / 100.0;
            if conversion_rate == 0.0 {
                continue;
            }
            let res = *res.get_or_insert_with(|| non_base_total(db, ModType::Base, &format!("{res_from}Resist")));
            let to_name = format!("{res_to}Resist");
            if res != 0.0 {
                let source = format!("{res_from} To {res_to} Resistance Conversion");
                db.add_mod(Mod::new(to_name.clone(), ModType::Base, res * conversion_rate).with_source(source));
            }
            for ty in [ModType::Inc, ModType::More] {
                for row in db.tabulate(Some(ty), None, &[&format!("{res_from}Resist")]) {
                    let mut m = Mod::new(to_name.clone(), ty, row.value.num_or(0.0) * conversion_rate);
                    m.source = row.m.source.clone();
                    db.add_mod(m);
                }
            }
        }
    }
}

/// The sum of the tabulated values whose mod source is not `"Base"`.
fn non_base_total(db: &StoreRef, ty: ModType, name: &str) -> f64 {
    db.tabulate(Some(ty), None, &[name]).iter().filter(|row| row.m.source.as_deref() != Some("Base")).map(|row| row.value.num_or(0.0)).sum()
}
