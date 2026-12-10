//! The damage a skill deals to its user (`CalcOffence.lua`, "Self hit dmg calcs") and the
//! module-level `selfHitHandlers`.

use pob_core::{ModType, Value};

use super::Ctx;
use crate::defence::apply_dmg_taken_conversion;
use crate::breakdown::fmt;

/// A `selfHitHandlers` entry: the breakdown lines and the damage taken per cast, or `None`
/// when the source does not apply.
type SelfHitHandler = fn(&Ctx) -> Option<(Vec<String>, f64)>;

/// `selfHitHandlers`. The Lua walks this table with `pairs`; this is its literal order.
const SELF_HIT_HANDLERS: [SelfHitHandler; 2] = [heartbound_loop, trauma];

pub(super) fn run(ctx: &Ctx) {
    for handler in SELF_HIT_HANDLERS {
        let Some((lines, damage_taken)) = handler(ctx) else {
            continue;
        };
        ctx.output.borrow_mut().add("SelfHitDamage", damage_taken);
        if let Some(b) = &ctx.breakdown {
            let mut b = b.borrow_mut();
            let entry = b.entry("SelfHitDamage");
            entry.seq.extend(lines.into_iter().map(Value::Str));
            entry.push("");
        }
    }
    // The Lua then adds `output.FRDamageTaken` (Forbidden Rite), but it walks the
    // `{ FRDamageTaken = "Forbidden Rite" }` hash table with `ipairs`, so that loop never runs.
    if let Some(b) = &ctx.breakdown
        && let Some(entry) = b.borrow_mut().get_mut("SelfHitDamage").and_then(Value::as_table_mut)
    {
        entry.seq.pop();
    }
}

/// `selfHitHandlers["Heartbound Loop"]`: the ring's damage per summoned skeleton.
fn heartbound_loop(ctx: &Ctx) -> Option<(Vec<String>, f64)> {
    if ctx.skill.granted_effect().name != "Summon Skeletons" {
        return None;
    }
    let mut damage_type = None;
    let mut damage_value = None;
    // Combines the damage of both rings (with catalysts); both are assumed to deal the same type.
    for value in ctx.skill_mod_list.list(None, &["HeartboundLoopSelfDamage"]) {
        damage_value = Some(damage_value.unwrap_or(0.0) + value.get("baseDamage").num_or(0.0));
        damage_type = Some(title_case(value.get("damageType").as_str().unwrap_or("")));
    }
    let (damage_type, damage_value) = (damage_type?, damage_value?);
    // applyDmgTakenConversion does not account for "And protect me from Harm".
    let (mut lines, total_taken) = apply_dmg_taken_conversion(ctx.skill, &ctx.output.borrow(), ctx.breakdown.is_some(), &damage_type, damage_value);
    let minions = ctx.output.borrow().num("SummonedMinionsPerCast");
    if ctx.breakdown.is_some() {
        lines.insert(0, fmt("Heartbound Loop base damage: %d", &[damage_value.into()]));
        lines.insert(1, String::new());
        lines.push(fmt(
            "Total Heartbound Loop damage taken per cast/attack: %.2f * %d ^8(minions per cast)^7 = %.2f",
            &[total_taken.into(), minions.into(), (total_taken * minions).into()],
        ));
    }
    Some((lines, total_taken * minions))
}

/// `selfHitHandlers["Trauma"]`: the physical damage taken per Trauma stack.
fn trauma(ctx: &Ctx) -> Option<(Vec<String>, f64)> {
    let damage_type = "Physical";
    let sml = &ctx.skill_mod_list;
    let stacks = sml.sum(ModType::Base, None, &["Multiplier:TraumaStacks"]).max(1.0);
    let damage_per_trauma = sml.sum(ModType::Base, None, &["TraumaSelfDamageTakenLife"]);
    if !ctx.skill.base_skill_mod_list().is_some_and(|b| b.flag(None, &["HasTrauma"])) {
        return None;
    }
    let damage_value = damage_per_trauma * stacks;
    // applyDmgTakenConversion does not account for "And protect me from Harm".
    let (mut lines, total_taken) = apply_dmg_taken_conversion(ctx.skill, &ctx.output.borrow(), ctx.breakdown.is_some(), damage_type, damage_value);
    if ctx.breakdown.is_some() {
        let sustainable = sml.sum(ModType::Base, Some(&ctx.skill_cfg), &["Multiplier:SustainableTraumaStacks"]) == stacks;
        lines.insert(
            0,
            fmt(
                "%d ^8(base %s damage)^7 * %.2f ^8(%s trauma)^7 = %.2f %s damage",
                &[
                    damage_per_trauma.into(),
                    damage_type.into(),
                    stacks.into(),
                    (if sustainable { "sustainable" } else { "current" }).into(),
                    damage_value.into(),
                    damage_type.into(),
                ],
            ),
        );
        lines.insert(1, String::new());
        lines.push(fmt("Total Trauma damage taken per cast/attack: %.2f ", &[total_taken.into()]));
    }
    Some((lines, total_taken))
}

/// `string.gsub(" "..s, "%W%l", string.upper):sub(2)`: capitalises each word.
fn title_case(s: &str) -> String {
    let titled = pob_lua_pattern::replace_with(&format!(" {s}"), "%W%l", |caps| Some(caps.str(0).to_uppercase()));
    titled[1..].to_string()
}
