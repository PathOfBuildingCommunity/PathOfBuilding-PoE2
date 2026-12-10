//! Skill costs, the payable mana pool and Sacrificial Zeal (`CalcOffence.lua`, "Calculate
//! costs" to `runSkillFunc("preDamageFunc")`).

use pob_core::common::{floor_to, round, round_to};
use pob_core::{Mod, ModFlag, ModType, SkillType};

use super::{Cost, Ctx};
use crate::breakdown::fmt;
use crate::calc_tools::mod_mult;
use crate::model::TableExt;

/// `costs.order` with each entry's `type`, `upfront`, `percent` and `text`.
const COST_ORDER: [(&str, &str, bool, bool, &str); 16] = [
    ("Mana", "Mana", true, false, "mana"),
    ("Life", "Life", true, false, "life"),
    ("ES", "ES", true, false, "ES"),
    ("Ward", "Ward", true, false, "runic ward"),
    ("Soul", "Soul", true, false, "soul"),
    ("Rage", "Rage", true, false, "rage"),
    ("ManaPercent", "Mana", true, true, "mana"),
    ("LifePercent", "Life", true, true, "life"),
    ("WardPercent", "Ward", true, true, "runic ward"),
    ("ManaPerMinute", "Mana", false, false, "mana/s"),
    ("LifePerMinute", "Life", false, false, "life/s"),
    ("WardPerMinute", "Ward", false, false, "runic ward/s"),
    ("ManaPercentPerMinute", "Mana", false, true, "mana/s"),
    ("LifePercentPerMinute", "Life", false, true, "life/s"),
    ("ESPerMinute", "ES", false, false, "ES/s"),
    ("ESPercentPerMinute", "ES", false, true, "ES/s"),
];

/// The cost conversion shares of the skill (`BaseManaCostAsLifeCost`, ...), as fractions.
struct Conversions {
    additional_life: f64,
    additional_es: f64,
    hybrid_life: f64,
    ward_pct_of_life: f64,
    ward_pct_of_mana: f64,
}

pub(super) fn run(ctx: &mut Ctx) {
    let mut costs = initial_costs();
    if !ctx.skill_mod_list.flag(Some(&ctx.skill_cfg), &["HasNoCost"]) {
        let sml = &ctx.skill_mod_list;
        let cfg = Some(&ctx.skill_cfg);
        let sum = |name: &str| sml.sum(ModType::Base, cfg, &[name]);
        // Support cost multipliers are applied first and floored to 4 decimals.
        let mut mult = floor_to(sml.more(cfg, &["SupportManaMultiplier"]), 4);
        let conv = Conversions {
            additional_life: sum("BaseManaCostAsLifeCost") / 100.0,
            additional_es: sum("ManaCostAsEnergyShieldCost") / 100.0,
            hybrid_life: sum("HybridManaAndLifeCost_Life").min(100.0) / 100.0,
            ward_pct_of_life: sum("WardCostAsPercentOfLifeCost") / 100.0,
            ward_pct_of_mana: sum("WardCostAsPercentOfManaCost") / 100.0,
        };
        base_costs(ctx, &mut costs, &mut mult, &conv);
        final_costs(ctx, &costs, mult, &conv);
    }
    ctx.costs = costs;

    // Eldritch Battery adds maximum Energy Shield to the mana available for payable-cost damage.
    let es_protects_mana = ctx.mod_db.flag(None, &["EnergyShieldProtectsMana"]);
    {
        let mut out = ctx.output.borrow_mut();
        let pool = out.get("ManaUnreserved").unwrap_or(0.0) + if es_protects_mana { out.num("EnergyShield") } else { 0.0 };
        out.set("ManaCostPayablePool", pool);
    }

    // Sacrificial Zeal grants added spell physical damage equal to 25% of the skill's mana cost.
    if ctx.skill_mod_list.flag(None, &["Condition:SacrificialZeal"]) && ctx.output.borrow().flag("ManaHasCost") {
        let added = (ctx.output.borrow().num("ManaCost") * 0.25).floor();
        for name in ["PhysicalMin", "PhysicalMax"] {
            ctx.skill_mod_list.add_mod(Mod::new(name, ModType::Base, added).with_source("Sacrificial Zeal").with_flags(ModFlag::Spell));
        }
    }
}

fn initial_costs() -> Vec<Cost> {
    COST_ORDER
        .iter()
        .map(|&(resource, ty, upfront, percent, text)| Cost {
            resource,
            ty,
            upfront,
            percent,
            unaffected_by_generic_cost_mults: resource == "Soul",
            text,
            base_cost: 0.0,
            base_cost_raw: (resource == "Mana").then_some(0.0),
            total_cost: 0.0,
            base_cost_no_mult: 0.0,
            final_base_cost: 0.0,
        })
        .collect()
}

/// The index of `costs[resource]`.
fn index_of(costs: &[Cost], resource: &str) -> usize {
    costs.iter().position(|c| c.resource == resource).expect("cost resource")
}

/// The first pass over `costs.order`: base costs and cost conversions (Petrified Blood,
/// hybrid life/mana costs, ward costs, Hateforge). `mult` is reset to 1 by Hateforge.
fn base_costs(ctx: &Ctx, costs: &mut [Cost], mult: &mut f64, conv: &Conversions) {
    let skill = ctx.skill;
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let sum = |names: &[&str]| sml.sum(ModType::Base, cfg, names);
    let level = skill.active_effect.granted_effect_level.borrow().clone().unwrap_or_default();
    for i in 0..costs.len() {
        let resource = costs[i].resource;
        let skill_cost = sml
            .override_num(cfg, &[&format!("Base{resource}CostOverride")])
            .or_else(|| level.value("cost").get(resource).as_num());
        let mut base_cost = round_to(skill_cost.map_or(0.0, |c| c / cost_divisor(resource)), 2);
        let base_cost_no_mult = sum(&[&format!("{resource}CostNoMult")]);
        let mut divine_blessing_correction = 0.0;
        if costs[i].upfront {
            // Rage costs, or costs of an additional % of maximum life/ES.
            base_cost += sum(&[&format!("{resource}CostBase")]);
            costs[i].total_cost = sum(&[&format!("{resource}Cost"), "Cost"]);
            // Divine Blessing and totem auras pay their reservation as a cost.
            if resource == "Mana" && skill.has_type(SkillType::ReservationBecomesCost) && !costs[i].percent {
                let text = costs[i].text;
                let data_or_level = |key: String| skill.data_num(&key).or_else(|| level.opt_num(&key)).unwrap_or(0.0);
                base_cost += data_or_level(format!("{text}ReservationFlat"));
                let reserved_percent = data_or_level(format!("{text}ReservationPercent"));
                let pool = ctx.output.borrow().get(resource).unwrap_or(0.0);
                base_cost += (pool * reserved_percent / 100.0).floor();
                // A percent reservation is rounded rather than floored in the game.
                divine_blessing_correction =
                    round(pool * reserved_percent / 100.0 * *mult) - (pool * reserved_percent / 100.0 * *mult).floor();
            }
        }
        let val = &mut costs[i];
        val.base_cost += base_cost;
        val.base_cost_no_mult += base_cost_no_mult;
        let final_base_cost_raw = val.base_cost * *mult + val.base_cost_no_mult + divine_blessing_correction;
        val.final_base_cost = final_base_cost_raw.floor();
        val.base_cost_raw = val.base_cost_raw.map(|_| val.base_cost * *mult + val.base_cost_no_mult + divine_blessing_correction);
        match costs[i].ty {
            "Life" => life_cost_conversion(ctx, costs, i, final_base_cost_raw, *mult, conv),
            "ES" if conv.additional_es > 0.0 => {
                let mana = index_of(costs, &resource.replacen("ES", "Mana", 1));
                costs[i].base_cost = costs[mana].base_cost;
                costs[i].final_base_cost = round(final_base_cost_raw + round(costs[mana].final_base_cost * conv.additional_es));
            }
            "Ward" if resource == "Ward" => {
                let mut ward_from_other_costs = 0.0;
                if conv.ward_pct_of_mana != 0.0 {
                    ward_from_other_costs += round(costs[index_of(costs, "Mana")].final_base_cost * conv.ward_pct_of_mana);
                }
                if conv.ward_pct_of_life != 0.0 {
                    ward_from_other_costs += round(costs[index_of(costs, "Life")].final_base_cost * conv.ward_pct_of_life);
                }
                if ward_from_other_costs > 0.0 {
                    costs[i].base_cost += ward_from_other_costs;
                    costs[i].final_base_cost += ward_from_other_costs;
                }
            }
            // Hateforge
            "Rage" if sml.flag(cfg, &["CostRageInsteadOfSouls"]) => {
                let soul = index_of(costs, "Soul");
                costs[i].base_cost = costs[soul].base_cost;
                costs[i].base_cost_no_mult += costs[soul].base_cost_no_mult;
                costs[i].final_base_cost = costs[soul].base_cost;
                *mult = 1.0;
                costs[soul].base_cost = 0.0;
                costs[soul].base_cost_no_mult = 0.0;
                costs[soul].final_base_cost = 0.0;
            }
            _ => {}
        }
    }
}

/// `data.costs[resource].Divisor`.
fn cost_divisor(resource: &str) -> f64 {
    let costs = &pob_data::global().costs;
    let Some(list) = costs.as_table() else { return f64::NAN };
    list.seq
        .iter()
        .find(|c| c.get("Resource").as_str() == Some(resource))
        .map_or(f64::NAN, |c| c.get("Divisor").num_or(f64::NAN))
}

/// Mana costs paid with life instead (Blood Magic, Petrified Blood, hybrid life/mana costs).
fn life_cost_conversion(ctx: &Ctx, costs: &mut [Cost], i: usize, final_base_cost_raw: f64, mult: f64, conv: &Conversions) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let mana_type = costs[i].resource.replacen("Life", "Mana", 1);
    let mana = index_of(costs, &mana_type);
    let mana_total_cost = || sml.sum(ModType::Base, cfg, &[&format!("{mana_type}Cost")]);
    if sml.flag(cfg, &["CostLifeInsteadOfMana"]) {
        costs[i].base_cost += costs[mana].base_cost;
        costs[i].base_cost_no_mult += costs[mana].base_cost_no_mult;
        costs[i].final_base_cost += costs[mana].final_base_cost;
        if costs[i].upfront {
            let mana_total = mana_total_cost();
            costs[i].total_cost += mana_total.max(0.0);
            costs[mana].total_cost -= mana_total;
        }
        costs[mana].base_cost = 0.0;
        // The Lua sets `baseCostRaw = 0` even on entries that had none, which gives them a raw cost.
        costs[mana].base_cost_raw = Some(0.0);
        costs[mana].final_base_cost = 0.0;
        costs[mana].base_cost_no_mult = 0.0;
    } else if conv.additional_life > 0.0 || conv.hybrid_life > 0.0 {
        costs[i].base_cost = costs[mana].base_cost;
        costs[i].final_base_cost = round(
            final_base_cost_raw
                + round(costs[mana].final_base_cost * conv.hybrid_life)
                + (costs[i].base_cost * mult).floor() * conv.additional_life,
        );
        if costs[i].upfront && conv.hybrid_life > 0.0 {
            // Positive flat mana cost is converted and rounded separately from the base cost.
            costs[i].total_cost += round(mana_total_cost().max(0.0) * conv.hybrid_life);
        }
    }
}

/// The second pass over `costs.order`: the final costs after increases, more multipliers and
/// cost efficiency, with their breakdowns.
fn final_costs(ctx: &Ctx, costs: &[Cost], mult: f64, conv: &Conversions) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    for val in costs {
        let resource = if val.upfront { val.resource.to_string() } else { val.resource.replacen("Minute", "Second", 1) };
        let has_cost = val.base_cost > 0.0 || val.total_cost > 0.0 || val.base_cost_no_mult > 0.0 || val.final_base_cost > 0.0;
        ctx.output.borrow_mut().set(format!("{resource}HasCost"), has_cost);
        let cost_name = format!("{resource}Cost");
        let type_cost = format!("{}Cost", val.ty);
        let more_type = sml.more(cfg, &[&type_cost]);
        let mut more_cost = 1.0;
        let inc;
        let cost_efficiency = mod_mult(sml, cfg, &[&format!("{}CostEfficiency", val.ty), "CostEfficiency"]);
        let round_upfront = |cost: f64| if val.upfront && !val.percent { round(cost) } else { cost };
        let mut cost;
        let cost_raw;
        if !val.unaffected_by_generic_cost_mults {
            more_cost = sml.more(cfg, &["Cost"]);
            inc = sml.sum(ModType::Inc, cfg, &[&type_cost, "Cost"]);
            let mut raw = val
                .base_cost_raw
                .map(|r| (((1.0 + inc / 100.0) * r * more_type * more_cost / cost_efficiency).max(0.0) + val.total_cost).max(0.0));
            cost = scale_whole(val.final_base_cost, 1.0 + inc / 100.0, inc < 0.0);
            cost = scale_whole(cost, more_type, more_type < 1.0);
            cost = scale_whole(cost, more_cost, more_cost < 1.0);
            cost = (cost / cost_efficiency).max(0.0);
            // The game stores upfront resource costs as whole numbers after efficiency.
            cost = (round_upfront(cost) + val.total_cost).max(0.0);
            if val.ty == "Mana" && conv.hybrid_life > 0.0 {
                cost = ((1.0 - conv.hybrid_life) * cost).floor().max(0.0);
                raw = raw.map(|r| ((1.0 - conv.hybrid_life) * r).max(0.0));
            }
            cost_raw = raw;
        } else {
            inc = sml.sum(ModType::Inc, cfg, &[&type_cost]);
            cost = (val.base_cost + val.base_cost_no_mult).floor();
            cost = ((1.0 + inc / 100.0) * cost).max(0.0);
            cost = (more_type * cost).max(0.0);
            cost = (cost / cost_efficiency).max(0.0);
            cost = (round_upfront(cost) + val.total_cost).max(0.0);
            cost_raw = val.base_cost_raw.map(|r| {
                (((1.0 + inc / 100.0) * (r + val.base_cost_no_mult) * more_type / cost_efficiency).max(0.0) + val.total_cost).max(0.0)
            });
        }
        {
            let mut out = ctx.output.borrow_mut();
            out.set(cost_name.as_str(), cost);
            out.set(format!("{cost_name}Raw"), cost_raw);
        }
        let Some(b) = &ctx.breakdown else { continue };
        if !has_cost {
            continue;
        }
        let pct = if val.percent { "%%" } else { "" };
        let text = val.text;
        let life_instead_of_mana = sml.flag(cfg, &["CostLifeInsteadOfMana"]);
        let mut lines = vec![fmt(&format!("%.2f{pct} ^8(base {text} cost)"), &[val.base_cost.into()])];
        if mult != 1.0 {
            lines.push(fmt("x %.4f ^8(cost multiplier)", &[mult.into()]));
        }
        if val.base_cost_no_mult != 0.0 {
            lines.push(fmt(&format!("+ %d ^8(additional {text} cost)"), &[val.base_cost_no_mult.into()]));
        }
        if val.ty == "Life" && conv.hybrid_life + conv.additional_life != 0.0 && !life_instead_of_mana {
            lines.push(fmt("x %.2f ^8(mana cost conversion)", &[(conv.hybrid_life + conv.additional_life).into()]));
        }
        if val.ty == "ES" && conv.additional_es != 0.0 && !life_instead_of_mana {
            lines.push(fmt("x %.2f ^8(mana cost conversion)", &[conv.additional_es.into()]));
        }
        if inc != 0.0 {
            lines.push(fmt(&format!("x %.2f ^8(increased/reduced {text} cost)"), &[(1.0 + inc / 100.0).into()]));
        }
        if more_cost != 1.0 {
            lines.push(fmt("x %.2f ^8(more/less cost)", &[more_cost.into()]));
        }
        if more_type != 1.0 {
            lines.push(fmt(&format!("x %.2f ^8(more/less {text} cost)"), &[more_type.into()]));
        }
        if cost_efficiency != 1.0 {
            lines.push(fmt(&format!("/ %.2f ^8({text} cost efficiency)"), &[cost_efficiency.into()]));
        }
        if val.total_cost != 0.0 {
            lines.push(fmt(&format!("%+d ^8(total {text} cost)"), &[val.total_cost.into()]));
        }
        if val.ty == "Mana" && conv.hybrid_life > 0.0 {
            lines.push(fmt("x %.2f ^8(%d%% paid for with life)", &[(1.0 - conv.hybrid_life).into(), (conv.hybrid_life * 100.0).into()]));
        }
        let total_fmt = if val.upfront { "d" } else { ".2f" };
        lines.push(fmt(&format!("= %{total_fmt}{pct}"), &[cost.into()]));
        b.borrow_mut().set_lines(cost_name, lines);
    }
}

/// `m_max(0, round_fn(multiplier * cost))`: a reduction rounds the cost up, anything else
/// rounds it down.
fn scale_whole(cost: f64, multiplier: f64, reduction: bool) -> f64 {
    let scaled = multiplier * cost;
    if reduction { scaled.ceil().max(0.0) } else { scaled.floor().max(0.0) }
}
