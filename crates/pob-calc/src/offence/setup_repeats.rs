//! Barrage and skill repeats (`CalcOffence.lua`, "Applies DPS multiplier based on
//! projectile count" to the trap and mine repeat count).

use pob_core::{Mod, ModType, SkillType};

use super::Ctx;
use super::setup::derived_mod;
use crate::breakdown::fmt;
use crate::calc_tools::mod_mult;
use crate::model::TableExt;

/// Sequential projectiles: each additional projectile is another repeat of the skill.
pub(super) fn barrage(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let has = |flag: &str| sml.flag(None, &[flag]);
    if !ctx.skill.has_type(SkillType::Barrageable)
        || !has("SequentialProjectiles")
        || has("OneShotProj")
        || has("NoAdditionalProjectiles")
        || has("TriggeredBySnipe")
    {
        return;
    }
    let cfg = Some(&ctx.skill_cfg);
    let sum = |name: &str| sml.sum(ModType::Base, cfg, &[name]);
    let barrage_repeats = sum("BarrageRepeats");
    if barrage_repeats > 0.0 {
        let dps_multi = (1.0 + barrage_repeats) * mod_mult(sml, cfg, &["BarrageRepeatDamage"]);
        sml.add_mod(Mod::new("DPS", ModType::More, dps_multi).with_source("Barrage Repeats"));
        return;
    }
    let projectiles = || sum("ProjectileCount") + 2.0 * sum("TwoAdditionalProjectilesChance") / 100.0 + sum("SurpassingProjectileChance") / 100.0;
    let additional_projectiles = (projectiles() - 1.0) * sml.more(cfg, &["ProjectileCount"]);
    if additional_projectiles <= 0.0 {
        return;
    }
    let mut penalty = sum("BarrageAttackTimePenalty");
    // Unless the skill says otherwise, each additional projectile adds 100% of the attack time.
    if penalty == 0.0 {
        penalty = 100.0;
    }
    let source = format!("{}{}", ctx.skill.granted_effect().name, fmt(": %d%% attack time per add. projectile", &[penalty.into()]));
    sml.replace_mod(Mod::new("SkillAttackTime", ModType::More, penalty * additional_projectiles).with_source(source));
    sml.add_mod(Mod::new("DPS", ModType::More, projectiles()).with_source("Barrage Repeats"));
}

/// `output.Repeats` and the repeat damage, area and double damage bonuses, averaged over
/// the repeats or taken for the final repeat depending on the `repeatMode` config.
pub(super) fn repeats(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let repeat_count = if repeat_skill_types_check(ctx) { sml.sum(ModType::Base, cfg, &["RepeatCount"]) } else { 0.0 };
    let repeats = 1.0 + repeat_count;
    ctx.output.borrow_mut().set("Repeats", repeats);
    if repeats <= 1.0 {
        return;
    }
    ctx.output.borrow_mut().set("RepeatCount", repeats);
    let repeat_mode = ctx.env.config_input().opt_str("repeatMode");
    if repeat_mode == Some("NONE") {
        return;
    }
    let average = repeat_mode == Some("AVERAGE");
    let mods = |ty: ModType, name: &str| sml.tabulate(Some(ty), cfg, &[name]).into_iter().map(|row| row.m);
    let add = |m: &Mod, name: &str, ty: ModType, value: f64| sml.add_mod(derived_mod(m, name, ty, value));

    for m in mods(ModType::Inc, "RepeatAreaOfEffect") {
        let value = if average { m.num() * (repeats - 1.0) / repeats } else { m.num() };
        add(&m, "AreaOfEffect", ModType::Inc, value);
    }
    for m in mods(ModType::Inc, "RepeatFinalAreaOfEffect") {
        let value = if average { m.num() / repeats } else { m.num() };
        add(&m, "AreaOfEffect", ModType::Inc, value);
    }
    for m in mods(ModType::Inc, "RepeatPerRepeatAreaOfEffect") {
        let value = m.num() * (repeats - 1.0);
        add(&m, "AreaOfEffect", ModType::Inc, if average { value / 2.0 } else { value });
    }
    for m in mods(ModType::Base, "RepeatFinalDoubleDamageChance") {
        let value = if average { m.num() / repeats } else { m.num() };
        add(&m, "DoubleDamageChance", ModType::Base, value);
    }

    let mut damage_final_more_total = 1.0;
    let mut damage_more_total = 0.0;
    for m in mods(ModType::More, "RepeatFinalDamage") {
        let mut value = m.num();
        damage_final_more_total *= 1.0 + value / 100.0;
        damage_more_total += value;
        if average && !sml.flag(None, &["OnlyFinalRepeat"]) {
            value /= repeats;
        }
        add(&m, "Damage", ModType::More, value);
    }
    for m in mods(ModType::More, "RepeatPerRepeatDamage") {
        let per_repeat = m.num();
        let mut value = per_repeat * (repeats - 1.0);
        if average {
            value = if damage_final_more_total != 1.0 {
                // The damage of every repeat, scaled by the final repeat multipliers and
                // averaged: Greater Echo with 20% quality Divergent Echo is
                // (100 + 130 + 160 + 190 * 1.6) / 1.15 / 4 - 100 = 50.87% more damage.
                ((100.0 + per_repeat * (repeats - 2.0) / 2.0) * (repeats - 1.0) + (100.0 + per_repeat * (repeats - 1.0)) * damage_final_more_total)
                    / (repeats + damage_more_total / 100.0)
                    - 100.0
            } else {
                value / 2.0
            };
        }
        add(&m, "Damage", ModType::More, value);
    }

    let mut last_mod = None;
    damage_final_more_total = damage_more_total;
    for (count, word) in [(2.0, "One"), (3.0, "Two"), (4.0, "Three")] {
        if count > repeats {
            break;
        }
        let name = format!("Repeat{word}Damage");
        if average {
            for m in mods(ModType::More, &name) {
                damage_more_total += m.num();
                last_mod = Some(m);
            }
        } else if count == repeats {
            for m in mods(ModType::More, &name) {
                add(&m, "Damage", ModType::More, m.num());
            }
        }
    }
    if average && let Some(m) = &last_mod {
        let value = (damage_more_total / repeats + 100.0) / (1.0 + damage_final_more_total / repeats / 100.0) - 100.0;
        add(m, "Damage", ModType::More, value);
    }
    if sml.flag(None, &["FinalRepeatSumsDamage"]) {
        for m in mods(ModType::Flag, "FinalRepeatSumsDamage") {
            let value = (100.0 * repeats + damage_final_more_total) / (1.0 + damage_final_more_total / 100.0) - 100.0;
            add(&m, "Damage", ModType::More, value);
        }
    }
    if ctx.flag("trap") || ctx.flag("mine") {
        sml.add_mod(Mod::new("DPS", ModType::More, (repeats - 1.0) * 100.0).with_source("Repeat Count"));
    }
}

/// `repeatSkillTypesCheck(activeSkill.skillTypes)`: attacks and spells repeat unless a
/// skill type or `CannotRepeat` excludes them.
fn repeat_skill_types_check(ctx: &Ctx) -> bool {
    let skill = ctx.skill;
    let excluded = [SkillType::Instant, SkillType::Channel, SkillType::Triggered, SkillType::Retaliation, SkillType::NonRepeatable];
    if excluded.iter().any(|t| skill.has_type(*t)) {
        return false;
    }
    !ctx.skill_mod_list.flag(None, &["CannotRepeat"]) && (skill.has_type(SkillType::Attack) || skill.has_type(SkillType::Spell))
}
