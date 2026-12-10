//! Heralds, consecrated ground and the combination of the player's skill buffs, auras,
//! debuffs, curses and links (`-- Combine buffs/debuffs` in `calcs.perform`).

use std::collections::BTreeSet;
use std::rc::Rc;

use pob_core::{Mod, ModType, SkillType, Value};

use super::actor::get_cached_output_value;
use super::minion_buffs::minion_skill_buffs;
use super::skill_buffs::apply_skill_buff;
use super::{Ctx, src_mod};
use crate::calc_tools::converted_mod_tags;
use crate::calcs::cache_skill_uuid;
use crate::mod_store::ModRef;
use crate::model::SkillRef;

/// Heralds and auras affecting the player, consecrated ground, and the mana conversions
/// of Lightning Mastery and Furious Wellspring.
pub(super) fn heralds_and_ground(ctx: &Ctx) {
    let env = ctx.env;
    let mod_db = &ctx.mod_db;
    if env.mode_buffs.get() {
        let mut heralds = BTreeSet::new();
        let mut auras = BTreeSet::new();
        for skill in env.player.active_skills() {
            let name = skill.skill_cfg().skill_name.clone();
            if skill.has_type(SkillType::Herald) && !heralds.contains(&name) {
                heralds.insert(name);
                mod_db.set_multiplier("Herald", mod_db.multiplier("Herald") + 1.0);
                mod_db.set_condition("AffectedByHerald", true);
            } else if skill.has_type(SkillType::Aura)
                && !skill.has_type(SkillType::AuraAffectsEnemies)
                && !skill.data_flag("auraCannotAffectSelf")
                && !auras.contains(&name)
            {
                auras.insert(name);
                mod_db.set_multiplier("AuraAffectingSelf", mod_db.multiplier("AuraAffectingSelf") + 1.0);
            }
        }
    }

    if mod_db.flag(None, &["Condition:OnConsecratedGround"]) {
        let effect = 1.0 + mod_db.sum(ModType::Inc, None, &["ConsecratedGroundEffect"]) / 100.0;
        mod_db.add_mod(src_mod("LifeRegenPercent", ModType::Base, 5.0 * effect, "Consecrated Ground"));
        mod_db.add_mod(src_mod("CurseEffectOnSelf", ModType::Inc, -50.0 * effect, "Consecrated Ground"));
    }

    if mod_db.flag(None, &["ManaAppliesToShockEffect"]) {
        let multiplier = mod_db.max(None, &["ImprovedManaAppliesToShockEffect"]).unwrap_or(100.0) / 100.0;
        for row in mod_db.tabulate(Some(ModType::Inc), None, &["Mana"]) {
            let m = &row.m;
            let tags = converted_mod_tags(&m.tags, multiplier, false);
            let mut new = Mod::new("EnemyShockMagnitude", ModType::Inc, (m.num() * multiplier).floor())
                .with_flags(m.flags)
                .with_keyword_flags(m.keyword_flags)
                .with_tags(tags);
            new.source = m.source.clone();
            mod_db.add_mod(new);
        }
    }
    if mod_db.flag(None, &["ManaRegenAppliesToRageRegen"]) {
        for row in mod_db.tabulate(Some(ModType::Inc), None, &["ManaRegen"]) {
            let m = &row.m;
            let mut new = Mod::new("RageRegen", ModType::Inc, m.value.clone())
                .with_flags(m.flags)
                .with_keyword_flags(m.keyword_flags)
                .with_tags(m.tags.iter().cloned());
            new.source = m.source.clone();
            mod_db.add_mod(new);
        }
    }
}

/// The spectre ally modifiers, the cached stage maximums and the buffs of every player
/// skill (and of the minions they summon).
pub(super) fn combine(ctx: &mut Ctx) {
    spectre_modifiers(ctx);
    cached_stage_maximums(ctx);
    let env = ctx.env;
    let mut applied_combustion = false;
    let mut warcry_list = BTreeSet::new();
    for skill in env.player.active_skills() {
        let buffs = skill.buff_list.borrow().clone();
        for buff in &buffs {
            apply_skill_buff(ctx, &skill, buff, &mut warcry_list);
        }
        skill_side_effects(ctx, &skill, &mut applied_combustion);
        minion_skill_buffs(ctx, &skill);
    }
}

/// `data.minions[...].modList` ally, minion and player modifiers of the configured spectres.
fn spectre_modifiers(ctx: &mut Ctx) {
    let env = ctx.env;
    let has_active_spectre_skill = env.player.active_skills().iter().any(|skill| {
        // The Lua stops at the first enabled skill that is a spectre skill.
        !skill.has_flag(ctx.calcs, "disable") && skill.granted_effect().id.starts_with("SummonSpectre")
    });
    if !has_active_spectre_skill {
        return;
    }
    let data = pob_data::global();
    for spectre_id in &env.build.spectre_list {
        let Some(spectre) = data.minions.get(spectre_id) else { continue };
        let source = format!("Spectre:{}", spectre.name);
        for mod_data in &spectre.mod_list {
            // The Lua stores the limit on `minionCurses.limit`, which nothing reads.
            if mod_data.name == "EnemyCurseLimit" || mod_data.name == "EnemyMarkLimit" {
                break;
            }
            if mod_data.ty != ModType::List {
                continue;
            }
            let copies = || -> Vec<ModRef> {
                list_values(&mod_data.value)
                    .filter_map(Value::as_mod)
                    .map(|m| {
                        let mut copy = m.clone();
                        copy.source = Some(source.clone());
                        Rc::new(copy)
                    })
                    .collect()
            };
            match mod_data.name.as_str() {
                "AllyModifier" => {
                    let mods = copies();
                    ctx.buffs.entry("Spectre".into()).or_default();
                    ctx.minion_buffs.entry("Spectre".into()).or_default().extend(mods.iter().cloned());
                    ctx.buffs.entry("Spectre".into()).or_default().extend(mods);
                }
                "MinionModifier" => ctx.minion_buffs.entry("Spectre".into()).or_default().extend(copies()),
                "PlayerModifier" => ctx.buffs.entry("Spectre".into()).or_default().extend(copies()),
                _ => {}
            }
        }
    }
}

/// `pairs(modData.value)`: the sequence part, then the keyed part.
fn list_values(value: &Value) -> impl Iterator<Item = &Value> {
    let table = value.as_table();
    table.into_iter().flat_map(|t| t.seq.iter().chain(t.map.values()))
}

/// Stage maximums of Blight, Penance Brand, Scorching Ray and Earthquake of Amplification,
/// read from the skill's cached pass.
fn cached_stage_maximums(ctx: &Ctx) {
    let env = ctx.env;
    let main_cfg = ctx.main_cfg();
    for skill in env.player.active_skills() {
        if skill.has_flag(ctx.calcs, "disable") || env.limited_skills.borrow().contains(&cache_skill_uuid(&skill, env)) {
            continue;
        }
        let name = skill.granted_effect().name.as_str();
        let part2 = skill.skill_part.get() == Some(2.0);
        let list = skill.skill_mod_list();
        let add_stages = |maximum: f64, stage_name: &str| {
            list.add_mod(src_mod(format!("Multiplier:{stage_name}MaxStages"), ModType::Base, maximum, "Base"));
            list.add_mod(src_mod(format!("Multiplier:{stage_name}StageAfterFirst"), ModType::Base, maximum, "Base"));
        };
        if matches!(name, "Blight" | "Blight of Contagion" | "Blight of Atrophy") && part2 {
            let values = get_cached_output_value(env, &skill, &["Speed", "Duration"]);
            let (rate, duration) = (values[0].unwrap_or(f64::NAN), values[1].unwrap_or(f64::NAN));
            let base_max_stages = list.sum(ModType::Base, Some(&main_cfg), &["BlightBaseMaxStages"]);
            let maximum = ((rate * duration).floor() - 1.0).min(base_max_stages - 1.0);
            add_stages(maximum, &super::strip_whitespace(name));
        }
        if name == "Penance Brand of Dissipation" && part2 {
            let values = get_cached_output_value(env, &skill, &["HitSpeed", "Duration"]);
            let (frequency, duration) = (values[0].unwrap_or(0.0), values[1].unwrap_or(f64::NAN));
            let ticks = ((frequency * duration).floor() - 1.0).min(19.0).max(0.0);
            add_stages(ticks, "PenanceBrandofDissipation");
        }
        if matches!(name, "Scorching Ray" | "Scorching Ray of Immolation") && part2 {
            add_stages(7.0, &super::strip_whitespace(name));
        }
        if name == "Earthquake of Amplification" && part2 {
            let duration = get_cached_output_value(env, &skill, &["Duration"])[0].unwrap_or(f64::NAN);
            list.add_mod(src_mod("Multiplier:100msEarthquakeDuration", ModType::Base, (duration * 10.0).floor(), "Skill:EarthquakeAltX"));
        }
    }
}

/// Wither, Critical Weakness, parry and Combustion after a skill's buffs.
fn skill_side_effects(ctx: &Ctx, skill: &SkillRef, applied_combustion: &mut bool) {
    let mod_db = &ctx.mod_db;
    let skill_list = skill.skill_mod_list();
    let minion_can_wither = skill.minion().is_some() && ctx.minion().is_some_and(|m| m.mod_db().flag(None, &["Condition:CanWither"]));
    if skill_list.flag(None, &["Condition:CanWither"]) || minion_can_wither {
        let effect = if skill.minion().is_some() {
            5.0
        } else {
            (5.0 * (1.0 + mod_db.sum(ModType::Inc, None, &["WitherEffect"]) / 100.0)).floor()
        };
        mod_db.add_mod(Mod::new("WitherEffectStack", ModType::Max, effect));
    }
    if skill_list.flag(None, &["ApplyCriticalWeakness"]) {
        mod_db.add_mod(Mod::flag("ApplyCriticalWeakness"));
    }
    if skill_list.flag(None, &["CanParry"]) {
        mod_db.add_mod(Mod::flag("CanParry"));
    }
    if ctx.enemy_db.flag(None, &["Condition:Ignited"])
        && (skill.has_type(SkillType::Damage) || skill.has_type(SkillType::Attack))
        && !*applied_combustion
    {
        let cfg = skill.skill_cfg().clone();
        let has_combustion = skill.support_list.iter().any(|s| s.granted_effect.name == "Combustion");
        if has_combustion && !skill_list.flag(Some(&cfg), &["CannotIgnite"]) {
            let value = skill_list.sum(ModType::Base, Some(&cfg), &["CombustionFireResist"]);
            let tag = super::global_effect("Debuff").with("effectName", "Combustion");
            ctx.enemy_db.add_mod(src_mod("FireResist", ModType::Base, value, "Combustion").with_tag(tag).with_tag(super::cond_tag("Ignited")));
            *applied_combustion = true;
        }
    }
}
