//! `runSkillFunc("preDamageFunc")` and the corpse and monster explosion bases
//! (`CalcOffence.lua`, up to "Cache global damage disabling flags"). The skill hooks are
//! the `preDamageFunc` entries of `Data/Skills/*.lua`, keyed by skill id.

use std::collections::BTreeMap;

use pob_core::{Mod, ModType, Value};

use super::helpers::level_table;
use super::{Ctx, DMG_TYPES};
use crate::model::TableExt;

pub(super) fn run(ctx: &mut Ctx) {
    if ctx.skill.granted_effect().has_pre_damage_func() {
        pre_damage_func(ctx);
    }

    let skill = ctx.skill;
    let corpse_life = skill.data_num("corpseLife");
    ctx.monster_life = corpse_life.or_else(|| level_table("monsterLifeTable", ctx.env.enemy_level)).unwrap_or(100.0);
    if skill.data_flag("explodeCorpse") {
        let damage_type = skill.skill_data.borrow().opt_str("corpseExplosionDamageType").unwrap_or("Physical").to_string();
        let mult = skill.data_num("corpseExplosionLifeMultiplier").or_else(|| skill.data_num("selfFireExplosionLifeMultiplier"));
        let bonus = ctx.monster_life * mult.unwrap_or(f64::NAN);
        skill.set_data(&format!("{damage_type}BonusMin"), bonus);
        skill.set_data(&format!("{damage_type}BonusMax"), bonus);
    }
    if ctx.flag("monsterExplode") {
        for damage_type in DMG_TYPES {
            let percentage = skill.data_num(&format!("{damage_type}EffectiveExplodePercentage"));
            let base = percentage.unwrap_or(0.0) * ctx.monster_life / 100.0;
            skill.set_data(&format!("{damage_type}Min"), base);
            skill.set_data(&format!("{damage_type}Max"), base);
        }
    }
}

/// `grantedEffect.preDamageFunc(activeSkill, output, breakdown)`.
fn pre_damage_func(ctx: &Ctx) {
    let skill = ctx.skill;
    let stage = |name: &str| ctx.skill_mod_list.sum(ModType::Base, Some(&ctx.skill_cfg), &[name]);
    let set = |key: &str, value: Option<f64>| skill.set_data(key, value.map_or(Value::Nil, Value::Num));
    let set_both = |value: Option<f64>| {
        set("hitTimeMultiplier", value);
        set("channelTimeMultiplier", value);
    };
    match skill.granted_effect().id.as_str() {
        "DetonatingArrowPlayer" => set_both(Some(stage("Multiplier:DetonatingArrowStage"))),
        "SnipePlayer" | "GatheringStormPlayer" | "PerfectStrikePlayer" => set_both(skill.data_num("channelPercentOfAttackTime")),
        "BonestormPlayer" => {
            let stages = stage("Multiplier:BonestormStage");
            // `math.ceil(stages / output.ProjectileCount or 1)`: the `or 1` never applies.
            let projectiles = ctx.output.borrow().get("ProjectileCount").unwrap_or(f64::NAN);
            set_both(Some((stages / projectiles).ceil()));
            set("dpsMultiplier", Some(stages));
        }
        "FlameblastPlayer" => set("channelTimeMultiplier", Some(stage("Multiplier:FlameblastStage"))),
        "IncineratePlayer" => set("channelTimeMultiplier", Some(stage("Multiplier:IncinerateStage"))),
        "TemperWeaponPlayer" => set("channelTimeMultiplier", Some(stage("Multiplier:TemperWeaponStage"))),
        "FlickerStrikePlayer" => set("averageBurstHits", Some(1.0 + stage("AdditionalFlickersPerPowerCharge"))),
        "PlasmaBlastPlayer" => set("channelTimeMultiplier", Some(1.0)),
        "ShieldChargePlayer" => set_both(Some(1.0)),
        "SuperchargedSlamPlayer" => set_both(Some(stage("Multiplier:SuperchargedSlamStage"))),
        "MinionInstability" => {
            let life = ctx.output.borrow().num("Life");
            let mult = skill.data_num("selfFireExplosionLifeMultiplier").unwrap_or(f64::NAN);
            set("FireBonusMin", Some(life * mult));
            set("FireBonusMax", Some(life * mult));
        }
        "EnemyExplode" => enemy_explode(ctx),
        "ChaosFrogExplosionPlayer" => {
            let interval = stage("ToadSpawnInterval");
            if interval == 0.0 {
                set("hitTimeMultiplier", Some(f64::INFINITY));
                ctx.skill_mod_list.add_mod(Mod::flag("DealNoDamage").with_source("Doedre's Undoing"));
            } else {
                set("hitTimeMultiplier", Some(interval / 1000.0));
            }
        }
        _ => {}
    }
}

/// The `preDamageFunc` of `EnemyExplode` (on kill monster explosions).
fn enemy_explode(ctx: &Ctx) {
    let skill = ctx.skill;
    let cfg = Some(&ctx.skill_cfg);
    let effect = &skill.active_effect;
    let index = |calcs: bool| effect.stat_set_for(calcs).as_ref().map(|s| s.index);
    let stat_set_index = index(false).or_else(|| index(true));
    let mut explode_chance = 0.0;
    let add = |key: String, amount: f64, accumulate: bool| {
        let current = if accumulate { skill.data_num(&key).unwrap_or(0.0) } else { 0.0 };
        skill.set_data(&key, current + amount);
    };
    let set_percentages = |ty: &str, amount: f64, accumulate: bool| {
        if ty == "RandomElement" {
            for element in ["Fire", "Cold", "Lightning"] {
                add(format!("{element}EffectiveExplodePercentage"), amount / 3.0, accumulate);
            }
        } else {
            add(format!("{ty}EffectiveExplodePercentage"), amount, accumulate);
        }
    };
    if stat_set_index != Some(3) {
        let source = effect.src_instance.as_ref().and_then(|g| g.borrow().explode_source.as_ref().map(|s| s.key.clone())).map(|s| {
            // Tree sources are stored by node id; the Lua prefixes them with "Tree:".
            if s.parse::<f64>().is_ok() { format!("Tree:{s}") } else { s }
        });
        for entry in ctx.skill_mod_list.tabulate(Some(ModType::List), cfg, &["ExplodeMod"]) {
            if entry.m.source != source {
                continue;
            }
            let value = &entry.value;
            let ty = value.get("type").as_str().unwrap_or("");
            set_percentages(ty, value.get("amount").num_or(0.0), false);
            explode_chance = if stat_set_index == Some(2) { 1.0 } else { value.get("value").num_or(0.0) / 100.0 };
        }
    } else {
        // `typeAmountChances[type][amount]`; the Lua walks both levels with `pairs`.
        let mut type_amount_chances: BTreeMap<String, Vec<(f64, f64)>> = BTreeMap::new();
        for value in ctx.skill_mod_list.list(cfg, &["ExplodeMod"]) {
            let ty = value.get("type").as_str().unwrap_or("").to_string();
            let amount = value.get("amount").num_or(0.0);
            let chance = value.get("value").num_or(0.0) / 100.0;
            let chances = type_amount_chances.entry(ty).or_default();
            match chances.iter_mut().find(|(a, _)| *a == amount) {
                Some((_, c)) => *c += chance,
                None => chances.push((amount, chance)),
            }
        }
        for (ty, amount_chances) in &type_amount_chances {
            let mut phys_explode_chance: f64 = 0.0;
            for &(amount, chance) in amount_chances {
                set_percentages(ty, amount * chance, true);
                if ty == "Physical" {
                    phys_explode_chance = 1.0 - (1.0 - phys_explode_chance) * (1.0 - chance);
                }
                explode_chance = 1.0 - (1.0 - explode_chance) * (1.0 - chance);
            }
            if ty == "Physical" && phys_explode_chance != 0.0 {
                ctx.skill_mod_list.add_mod(Mod::new("CalcArmourAsThoughDealing", ModType::More, 100.0 / phys_explode_chance.min(1.0) - 100.0));
            }
        }
    }
    ctx.output.borrow_mut().set("ExplodeChance", (explode_chance * 100.0).min(100.0));
}
