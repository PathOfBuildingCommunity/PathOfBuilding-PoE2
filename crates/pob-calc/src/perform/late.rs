//! The steps between applying the buffs and the defence pass: impale stacks, extra
//! auras, Dancing Dervish, charges and misc buffs, non-damaging ailments, consecrated
//! ground, the ally life pools and Abyssal Wasting.

use std::collections::BTreeSet;
use std::rc::Rc;

use pob_core::{Mod, ModTag, ModType, SkillType, TagType, Value};

use super::actor::{add_minion_modifiers, do_actor_attribs_conditions, do_actor_charges, do_actor_misc, init_minion_mod_db, merge_keystones};
use super::items::add_keystones;
use super::{Ctx, cond_tag, src_mod};
use crate::calc_tools::mod_mult;
use crate::defence::do_actor_life_mana_spirit;
use crate::mod_store::{ModStore, StoreRef};
use crate::model::{AllyLife, Output, SkillRef, table_ref};
use crate::setup::unarmed_weapon_data;

/// From the impale stacks to Abyssal Wasting.
pub(super) fn process(ctx: &mut Ctx) {
    let env = ctx.env;
    impale_stacks(ctx);
    extra_auras(ctx);
    // `affectedByAura` is an undefined global in the Lua, so `AffectedByAuraMod` mods
    // reach no actor (and raise an error when one exists).
    merge_keystones(env);
    dancing_dervish(ctx);
    do_actor_charges(env, &env.player);
    do_actor_misc(env, &env.player);
    if let Some(minion) = ctx.minion() {
        do_actor_charges(env, &minion);
        do_actor_misc(env, &minion);
    }
    do_actor_life_mana_spirit(&env.player, true);
    ailments(ctx);
    effect_multipliers(ctx);
    do_actor_charges(env, &env.enemy);
    do_actor_misc(env, &env.enemy);
    if ctx.enemy_db.flag(None, &["Condition:OnConsecratedGround"]) {
        let effect = 1.0 + ctx.mod_db.sum(ModType::Inc, None, &["ConsecratedGroundEffect"]) / 100.0;
        let value = ctx.enemy_db.sum(ModType::Inc, None, &["DamageTakenConsecratedGround"]) * effect;
        ctx.enemy_db.add_mod(src_mod("DamageTaken", ModType::Inc, value, "Consecrated Ground"));
    }
    ally_life_pools(ctx);
    abyssal_wasting(ctx);
}

/// Missing or too large configured impale stacks become the maximum.
fn impale_stacks(ctx: &Ctx) {
    let mod_db = &ctx.mod_db;
    let enemy_db = &ctx.enemy_db;
    let max_stacks = mod_db.sum(ModType::Base, None, &["ImpaleStacksMax"])
        * (1.0 + mod_db.sum(ModType::Base, None, &["ImpaleAdditionalDurationChance"]) / 100.0);
    let stacks_mod = || src_mod("Multiplier:ImpaleStacks", ModType::Base, max_stacks, "Config").with_tag(cond_tag("Combat"));
    if !enemy_db.has_mod(ModType::Base, None, &["Multiplier:ImpaleStacks"]) {
        enemy_db.add_mod(stacks_mod());
    } else if enemy_db.sum(ModType::Base, None, &["Multiplier:ImpaleStacks"]) > max_stacks {
        enemy_db.replace_mod(stacks_mod());
    }
}

/// `ExtraAura` list mods on the player, the minion and the main skill's totems.
fn extra_auras(ctx: &mut Ctx) {
    let mod_db = &ctx.mod_db;
    let minion = ctx.minion().filter(|m| !m.mod_db().flag(None, &["HiddenMonster"]));
    let self_scale = |db: &StoreRef| {
        let inc = db.sum(ModType::Inc, None, &["BuffEffectOnSelf", "AuraEffectOnSelf"]);
        let more = db.more(None, &["BuffEffectOnSelf", "AuraEffectOnSelf"]);
        (1.0 + inc / 100.0) * more
    };
    for value in mod_db.list(None, &["ExtraAura"]) {
        let Some(m) = value.get("mod").as_mod() else { continue };
        let list = [Rc::new(m.clone())];
        if !value.get("onlyAllies").truthy() {
            mod_db.scale_add_list(&list, self_scale(mod_db), false);
            if !value.get("notBuff").truthy() {
                mod_db.set_multiplier("BuffOnSelf", mod_db.multiplier("BuffOnSelf") + 1.0);
            }
        }
        if mod_db.flag(None, &["SelfAurasCannotAffectAllies"]) {
            continue;
        }
        if let Some(minion) = &minion {
            let db = minion.mod_db();
            db.scale_add_list(&list, self_scale(&db), false);
        }
        if let Some(exports) = &mut ctx.exports {
            exports.extra_aura.push(list[0].clone());
        }
        let blacklisted = matches!(m.name.as_str(), "Speed" | "CritMultiplier" | "CritChance");
        if ctx.main_flag("totem") && !blacklisted {
            let mut totem = m.clone();
            totem.name = if totem.name.contains("Condition:") {
                totem.name.replace("Condition:", "Condition:Totem")
            } else {
                format!("Totem{}", totem.name)
            };
            mod_db.add_mod(totem);
        }
    }
    for buff in ctx.party.extra_aura.iter().flat_map(|m| m.values()) {
        mod_db.scale_add_list(&buff.mod_list, self_scale(mod_db), false);
        if let Some(minion) = &minion {
            let db = minion.mod_db();
            db.scale_add_list(&buff.mod_list, self_scale(&db), false);
        }
    }
}

/// Dancing Dervish disables weapons: the player fights unarmed.
fn dancing_dervish(ctx: &Ctx) {
    let env = ctx.env;
    let mod_db = &ctx.mod_db;
    if mod_db.flag(None, &["DisableWeapons"]) {
        *env.player.weapon_data1.borrow_mut() = table_ref(unarmed_weapon_data(env.class_id));
        mod_db.set_condition("Unarmed", true);
        // `env.player.Gloves` is never set, so this always applies.
        mod_db.set_condition("Unencumbered", true);
        return;
    }
    if let Some(list) = env.weapon_mod_list1.borrow().as_ref() {
        mod_db.add_list(&list.mods());
    }
}

/// The strongest Chill and Shock on the enemy and the mods they apply.
fn ailments(ctx: &Ctx) {
    let mod_db = &ctx.mod_db;
    let enemy_db = &ctx.enemy_db;
    let main_list = ctx.main_skill.skill_mod_list();
    let main_cfg = ctx.main_cfg();
    let data = pob_data::global();
    let ailment_data = data.constant("nonDamagingAilment");
    for (ailment, condition) in [("Chill", "Chilled"), ("Shock", "Shocked")] {
        let base = format!("{ailment}Base");
        let override_name = format!("{ailment}Override");
        let minimum_name = format!("{ailment}Minimum");
        let val_name = format!("{ailment}Val");
        // The Lua tests `enemyDB:Sum(...) > 0 or modDB:Sum(...)`; a number is always true,
        // so only the `Already<condition>` flag decides.
        if enemy_db.flag(None, &[&format!("Condition:Already{condition}")]) {
            continue;
        }
        let mut over: f64 = 0.0;
        let mut minimum = 0.0;
        for row in mod_db.tabulate(Some(ModType::Base), None, &[&base, &override_name, &minimum_name]) {
            let m = &row.m;
            // The raw mod value, as the Lua reads `mod.value`.
            let mut effect = m.num();
            let source = m.source.clone().unwrap_or_default();
            if m.name == override_name {
                enemy_db.add_mod(src_mod(format!("Condition:{condition}"), ModType::Flag, true, &source));
            }
            if m.name == base || m.name == minimum_name {
                // Both branches of the Lua's `ChecksHighestDamage` test use this formula.
                effect = effect
                    * mod_mult(&main_list, Some(&main_cfg), &[&format!("Enemy{ailment}Magnitude"), "AilmentMagnitude"])
                    * mod_mult(enemy_db, None, &[&format!("Self{ailment}Magnitude"), "AilmentMagnitude"]);
                let mut new = Mod::new(override_name.clone(), ModType::Base, effect)
                    .with_flags(m.flags)
                    .with_keyword_flags(m.keyword_flags)
                    .with_tags(m.tags.iter().cloned());
                new.source = m.source.clone();
                mod_db.add_mod(new);
                if m.name == minimum_name {
                    minimum += effect;
                }
            }
            over = over.max(effect).max(minimum);
        }
        let ailment_info = ailment_data.get(ailment);
        let max_override = mod_db.override_num(None, &[&format!("{ailment}Max")]);
        let mut max_ailment = max_override.unwrap_or(0.0);
        if max_override.is_none() {
            let base_max = ailment_info.get("max").num_or(0.0);
            for skill in ctx.env.player.active_skills() {
                let skill_max = base_max + skill.base_skill_mod_list().map_or(0.0, |l| l.sum(ModType::Base, None, &[&format!("{ailment}Max")]));
                if skill_max > max_ailment {
                    max_ailment = skill_max;
                }
            }
        }
        let precision = 10f64.powf(ailment_info.get("precision").num_or(0.0));
        let current = (over.max(enemy_db.sum(ModType::Base, None, &[&val_name])).min(max_ailment) * precision).floor() / precision;
        {
            let mut out = ctx.output.borrow_mut();
            out.set(format!("Maximum{ailment}"), max_ailment);
            out.set(format!("Current{ailment}"), current);
        }
        let mods = if ailment == "Chill" { chill_mods(ctx, current) } else { shock_mods(ctx, current) };
        for m in mods {
            enemy_db.add_mod(m);
        }
        enemy_db.add_mod(Mod::new(format!("Condition:Already{condition}"), ModType::Flag, true).with_tag(cond_tag(condition)));
    }
}

/// `modDB:Override(nil, "<name>StacksMax") or modDB:Sum("BASE", nil, "<name>StacksMax")`.
fn stacks_max(db: &StoreRef, name: &str) -> f64 {
    db.override_num(None, &[name]).unwrap_or_else(|| db.sum(ModType::Base, None, &[name]))
}

fn shock_stacks_tag(ctx: &Ctx) -> ModTag {
    ModTag::new(TagType::Multiplier).with("var", "ShockStacks").with("limit", stacks_max(&ctx.mod_db, "ShockStacksMax"))
}

fn chill_mods(ctx: &Ctx, num: f64) -> Vec<Mod> {
    let mod_db = &ctx.mod_db;
    let enemy_db = &ctx.enemy_db;
    let chilled = || cond_tag("Chilled");
    let mut mods = Vec::new();
    // Reduced Slowing Potency, such as on Unique enemies, lessens the slow but not the Chill magnitude.
    let slow = num * mod_mult(enemy_db, None, &["SlowEffectOnSelf"]);
    if mod_db.flag(None, &["ChillCanStack"]) {
        let stacks = enemy_db.sum(ModType::Base, None, &["Multiplier:ChillStacks"]).min(stacks_max(mod_db, "ChillStacksMax"));
        ctx.output.borrow_mut().set("CurrentChill", num * stacks);
        if ctx.breakdown.is_some() {
            // The Lua tags the chill stacks mod with the shock stacks multiplier.
            mods.push(src_mod("ActionSpeed", ModType::Inc, -slow, "Chill Stacks").with_tag(chilled()).with_tag(shock_stacks_tag(ctx)));
        }
    } else {
        mods.push(src_mod("ActionSpeed", ModType::Inc, -slow, "Chill").with_tag(chilled()));
    }
    let has_bonechill = ctx.output.borrow().flag("HasBonechill");
    if has_bonechill && (ctx.has_guaranteed_bonechill || enemy_db.sum(ModType::Base, None, &["ChillVal"]) > 0.0) {
        mods.push(src_mod("ColdDamageTaken", ModType::Inc, num, "Bonechill").with_tag(chilled()));
    }
    if mod_db.flag(None, &["ChillEffectIncDamageTaken"]) {
        mods.push(src_mod("DamageTaken", ModType::Inc, num, "Asphyxia's Wrath").with_tag(chilled()));
    }
    mods
}

fn shock_mods(ctx: &Ctx, num: f64) -> Vec<Mod> {
    let mod_db = &ctx.mod_db;
    let shocked = || cond_tag("Shocked");
    if !mod_db.flag(None, &["ShockCanStack"]) {
        return vec![src_mod("DamageTaken", ModType::Inc, num, "Shock").with_tag(shocked())];
    }
    let stacks = ctx.enemy_db.sum(ModType::Base, None, &["Multiplier:ShockStacks"]).min(stacks_max(mod_db, "ShockStacksMax"));
    let mut mods = vec![src_mod("DamageTaken", ModType::Inc, num, "Shock").with_tag(shocked()).with_tag(shock_stacks_tag(ctx))];
    {
        let mut out = ctx.output.borrow_mut();
        out.set("ShockStackCount", stacks);
        out.set("CurrentShock", num * stacks);
    }
    if ctx.breakdown.is_some() {
        mods.push(src_mod("DamageTakenByShock", ModType::Inc, num, "Shock Stacks").with_tag(shocked()).with_tag(shock_stacks_tag(ctx)));
    }
    mods
}

/// `Multiplier:ChillEffect` and `Multiplier:ShockEffect` raised to the current effects.
fn effect_multipliers(ctx: &Ctx) {
    let enemy_db = &ctx.enemy_db;
    for (multiplier, current) in [("Multiplier:ChillEffect", "CurrentChill"), ("Multiplier:ShockEffect", "CurrentShock")] {
        let existing = enemy_db.sum(ModType::Base, None, &[multiplier]);
        let current = ctx.output.borrow().num(current);
        if existing < current {
            enemy_db.add_mod(src_mod(multiplier, ModType::Base, current - existing, ""));
        }
    }
}

/// The spectre and companion life pools that take damage before the player; they only
/// feed the EHP estimations.
fn ally_life_pools(ctx: &Ctx) {
    let mod_db = &ctx.mod_db;
    let player = &ctx.env.player;
    if ctx.skip_ehp {
        return;
    }
    if mod_db.has_mod(ModType::Base, None, &["TakenFromSpectresBeforeYou"]) && mod_db.override_num(None, &["TotalSpectreLife"]).is_none() {
        let (total, list) = minion_life_pool(ctx, |skill| ctx.skill_flag(skill, "spectre") && !skill.has_type(SkillType::MinionsAreUndamagable));
        mod_db.add_mod(src_mod("TotalSpectreLife", ModType::Base, total, "Spectres"));
        *player.spectre_life_list.borrow_mut() = Some(list);
    }
    if mod_db.has_mod(ModType::Base, None, &["TakenFromCompanionBeforeYou", "TakenFromCompanionBeforeYouFromDeflected"])
        && mod_db.override_num(None, &["TotalCompanionLife"]).is_none()
    {
        let (total, list) = minion_life_pool(ctx, |skill| skill.has_type(SkillType::Companion) && !skill.has_type(SkillType::MinionsAreUndamagable));
        mod_db.add_mod(src_mod("TotalCompanionLife", ModType::Base, total, "Companions"));
        *player.companion_life_list.borrow_mut() = Some(list);
    }
}

/// `calcMinionLifePool(env, buffs, includeSkill)`.
fn minion_life_pool(ctx: &Ctx, include: impl Fn(&SkillRef) -> bool) -> (f64, Vec<AllyLife>) {
    let env = ctx.env;
    let mut total = 0.0;
    let mut list = Vec::new();
    let mut seen: BTreeSet<*const crate::model::Actor> = BTreeSet::new();
    let env_minion = ctx.minion();
    for skill in env.player.active_skills() {
        let Some(minion) = skill.minion() else { continue };
        if seen.contains(&Rc::as_ptr(&minion)) || ctx.skill_flag(&skill, "disable") || !include(&skill) {
            continue;
        }
        seen.insert(Rc::as_ptr(&minion));
        if !env_minion.as_ref().is_some_and(|m| Rc::ptr_eq(m, &minion)) {
            if minion.output.borrow().is_none() {
                *minion.output.borrow_mut() = Some(Output::new_ref());
            }
            init_minion_mod_db(env, &skill);
            add_minion_modifiers(&skill.skill_mod_list(), &skill.skill_cfg(), &minion);
            add_keystones(env, &minion.mod_db());
            for buff_list in ctx.buffs.values() {
                let store = ModStore::new_list(None);
                store.add_list(buff_list);
                add_minion_modifiers(&store, &skill.skill_cfg(), &minion);
            }
            do_actor_attribs_conditions(env, &minion);
        }
        do_actor_life_mana_spirit(&minion, true);
        let life = minion.output().borrow().num("Life");
        total += life;
        let name = minion.minion_data().map_or_else(|| skill.granted_effect().name.clone(), |d| d.name.clone());
        list.push(AllyLife { name, life });
    }
    (total, list)
}

/// `AbyssalWastingAlsoGrants` mods, scaled by the wasting effect unless unscalable.
fn abyssal_wasting(ctx: &Ctx) {
    let mod_db = &ctx.mod_db;
    if !ctx.enemy_db.flag(Some(&ctx.main_cfg()), &["AbyssalWasted"]) {
        return;
    }
    let effect = 1.0 + mod_db.sum(ModType::Inc, None, &["AbyssalWastingEffect"]) / 100.0;
    for value in mod_db.list(None, &["AbyssalWastingAlsoGrants"]) {
        let Some(m) = value.get("mod").as_mod() else { continue };
        let mut m = m.clone();
        if !value.get("unscalable").truthy() {
            m.value = Value::Num(pob_core::common::round_to(m.num() * effect, 2).trunc());
        }
        let db = if value.get("applyToEnemy").truthy() { &ctx.enemy_db } else { mod_db };
        db.add_mod(m);
    }
}
