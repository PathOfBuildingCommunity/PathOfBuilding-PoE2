//! Combat buffs and debuffs (`doActorMisc`) and enemy modifiers (`applyEnemyModifiers`).

use std::rc::Rc;

use pob_core::{Mod, ModFlag, ModType, TagType, tag};

use super::src_mod;
use crate::calc_tools::mod_mult;
use crate::model::{ActorRef, Env, TableExt};
use crate::mod_store::{ModCfg, StoreRef};

/// `applyEnemyModifiers(actor, clearCache)`: copies the actor's `EnemyModifier` mods to its
/// enemy, once per mod.
pub(crate) fn apply_enemy_modifiers(actor: &ActorRef, clear_cache: bool) {
    let mut cache = actor.applied_enemy_modifiers.borrow_mut();
    if clear_cache || cache.is_none() {
        *cache = Some(Vec::new());
    }
    let cache = cache.as_mut().expect("cache initialised above");
    let Some(enemy) = actor.enemy() else { return };
    let enemy_db = enemy.mod_db();
    for row in actor.mod_db().tabulate(None, None, &["EnemyModifier"]) {
        let Some(inner) = row.value.get("mod").as_mod() else { continue };
        // The Lua caches the evaluated `value.mod` table. Multiplier, PerStat and PercentStat
        // tags evaluate to a fresh copy, so those mods never hit the cache and are added again
        // on every call.
        let copied = row.m.tags.iter().any(|t| matches!(t.ty, TagType::Multiplier | TagType::PerStat | TagType::PercentStat));
        if !copied && cache.iter().any(|m| Rc::ptr_eq(m, &row.m)) {
            continue;
        }
        let mut m = inner.clone();
        let source = m.source.clone().or_else(|| row.m.source.clone());
        if let Some(source) = source {
            m.set_source(&source);
        }
        enemy_db.add_mod(Rc::new(m));
        if !copied {
            cache.push(row.m.clone());
        }
    }
}

/// `doActorMisc(env, actor)`: combat buffs and debuffs (Fortification, Onslaught, Rage,
/// Elusive, ...), enemy modifiers and the enemy's `Slowed` condition.
pub(crate) fn do_actor_misc(env: &Env, actor: &ActorRef) {
    let mod_db = actor.mod_db();
    let enemy_db = actor.enemy().map(|e| e.mod_db());

    if env.mode_combat.get() {
        apply_combat_buffs(env, actor, &mod_db, enemy_db.as_ref());
    }

    apply_enemy_modifiers(actor, false);

    // Slows are detected from negative speed modifiers: the list of slowing effects is long.
    let is_minion = env.minion().is_some_and(|m| Rc::ptr_eq(&m, actor));
    if !Rc::ptr_eq(actor, &env.player) && !is_minion && !mod_db.flag(None, &["UnaffectedBySlows"]) {
        let slow_effect = mod_db.sum_negative_values(ModType::Inc, None, "ActionSpeed")
            + mod_db.sum_negative_values(ModType::Inc, None, "MovementSpeed")
            + mod_db.sum_negative_values(ModType::Inc, None, "TemporalChainsActionSpeed");
        if slow_effect != 0.0 {
            mod_db.add_mod(Mod::flag("Condition:Slowed"));
        }
    }
}

fn apply_combat_buffs(env: &Env, actor: &ActorRef, mod_db: &StoreRef, enemy_db: Option<&StoreRef>) {
    let output = actor.output();
    let db = mod_db;
    let flag = |name: &str| db.flag(None, &[name]);
    let sum = |ty: ModType, names: &[&str]| db.sum(ty, None, names);
    let over = |name: &str| db.override_num(None, &[name]);
    let add = |name: &str, ty: ModType, value: f64, source: &str| db.add_mod(src_mod(name, ty, value, source));
    let add_enemy = |m: Mod| {
        if let Some(enemy_db) = enemy_db {
            enemy_db.add_mod(m);
        }
    };
    let buff_effect = || 1.0 + sum(ModType::Inc, &["BuffEffectOnSelf"]) / 100.0;

    if env.player.main_skill().and_then(|s| s.base_skill_mod_list()).is_some_and(|l| l.flag(None, &["Cruelty"])) {
        db.set_multiplier("Cruelty", over("Cruelty").unwrap_or(40.0));
    }
    if sum(ModType::Base, &["MinimumRage"]) > db.multiplier("Rage") {
        db.set_multiplier("Rage", sum(ModType::Base, &["MinimumRage"]));
    }
    let allied_fortify = allied_fortify(env, actor, db);
    if sum(ModType::Base, &["MinimumFortification"]) > 0.0 || allied_fortify > 0.0 {
        db.set_condition("Fortified", true);
    }
    if flag("Fortified") || sum(ModType::Base, &["Multiplier:Fortification"]) > 0.0 {
        // The Lua passes an undefined global `skillCfg` (always nil) for the maximum.
        let max_stacks = over("MaximumFortification").unwrap_or_else(|| sum(ModType::Base, &["MaximumFortification"]));
        let min_stacks = sum(ModType::Base, &["MinimumFortification"]).min(max_stacks);
        let stacks = over("FortificationStacks")
            .or((allied_fortify > 0.0).then_some(allied_fortify))
            .or((min_stacks > 0.0).then_some(min_stacks))
            .unwrap_or(max_stacks);
        output.borrow_mut().set("FortificationStacks", stacks);
        if !flag("Condition:NoFortificationMitigation") {
            let effect = (buff_effect() * stacks).floor();
            add("DamageTakenWhenHit", ModType::More, -effect, "Fortification");
        }
        if stacks >= max_stacks {
            db.add_mod(src_mod("Condition:HaveMaximumFortification", ModType::Flag, true, ""));
        }
        db.set_multiplier("BuffOnSelf", db.multiplier("BuffOnSelf") + 1.0);
    }
    if flag("Onslaught") {
        apply_onslaught(env, db);
    }
    let self_cast = actor
        .main_skill()
        .and_then(|s| s.active_effect.src_instance.as_ref().and_then(|g| g.borrow().self_cast))
        .unwrap_or(false);
    if flag("Fanaticism") && self_cast {
        let effect = (75.0 * buff_effect()).floor();
        db.add_mod(src_mod("Speed", ModType::More, effect, "Fanaticism").with_flags(ModFlag::Cast));
        db.add_mod(src_mod("Cost", ModType::Inc, -effect, "Fanaticism").with_flags(ModFlag::Cast));
        db.add_mod(src_mod("AreaOfEffect", ModType::Inc, effect, "Fanaticism").with_flags(ModFlag::Cast));
    }
    if flag("UnholyMight") {
        let effect = buff_effect();
        // The magnitude is a multiplier because some stats (Mana) aren't known yet for PerStat.
        add("Multiplier:UnholyMightMagnitude", ModType::Base, 100.0, "Unholy Might");
        db.add_mod(
            src_mod("DamageGainAsChaos", ModType::Base, 0.3 * effect, "Unholy Might")
                .with_tag(tag!(Multiplier, var = "UnholyMightMagnitude")),
        );
    }
    if flag("ChaoticMight") {
        add("PhysicalDamageGainAsChaos", ModType::Base, (30.0 * buff_effect()).floor(), "Chaotic Might");
    }
    if flag("Adrenaline") {
        let effect_mod = buff_effect();
        add("Damage", ModType::Inc, (100.0 * effect_mod).floor(), "Adrenaline");
        db.add_mod(src_mod("Speed", ModType::Inc, (25.0 * effect_mod).floor(), "Adrenaline").with_flags(ModFlag::Attack));
        db.add_mod(src_mod("Speed", ModType::Inc, (25.0 * effect_mod).floor(), "Adrenaline").with_flags(ModFlag::Cast));
        add("MovementSpeed", ModType::Inc, (25.0 * effect_mod).floor(), "Adrenaline");
        add("PhysicalDamageReduction", ModType::Base, (10.0 * effect_mod).floor(), "Adrenaline");
    }
    if flag("Convergence") {
        add("ElementalDamage", ModType::More, (30.0 * buff_effect()).floor(), "Convergence");
    }
    if flag("HerEmbrace") {
        db.set_condition("HerEmbrace", true);
        add("AvoidStun", ModType::Base, 100.0, "Her Embrace");
        db.add_mod(src_mod("PhysicalDamageGainAsFire", ModType::Base, 123.0, "Her Embrace").with_flags(ModFlag::Sword));
        add("AvoidFreeze", ModType::Base, 100.0, "Her Embrace");
        add("AvoidChill", ModType::Base, 100.0, "Her Embrace");
        add("AvoidIgnite", ModType::Base, 100.0, "Her Embrace");
        db.add_mod(src_mod("Speed", ModType::Inc, 20.0, "Her Embrace").with_flags(ModFlag::Attack));
        db.add_mod(src_mod("Speed", ModType::Inc, 20.0, "Her Embrace").with_flags(ModFlag::Cast));
        add("MovementSpeed", ModType::Inc, 20.0, "Her Embrace");
    }
    if flag("Condition:PhantasmalMight") {
        // Minus one so the initial buff isn't counted twice.
        let phantasms = output.borrow().get("ActivePhantasmLimit").unwrap_or(1.0);
        db.set_multiplier("BuffOnSelf", db.multiplier("BuffOnSelf") + phantasms - 1.0);
    }
    if flag("Elusive") {
        apply_elusive(actor, db);
    }
    if let Some(effect) = db.max(None, &["WitherEffectStack"]) {
        db.add_mod(src_mod("Condition:CanWither", ModType::Flag, true, "Config"));
        add_enemy(
            src_mod("DamageTakenOverTime", ModType::Inc, effect, "Withered").with_tag(tag!(Multiplier, var = "WitheredStack", limit = 10.0)),
        );
    }
    if flag("Condition:CanInflictIncision") {
        let effect = 10.0 * (1.0 + sum(ModType::Inc, &["IncisionEffect"]) / 100.0);
        add_enemy(src_mod("SelfBleedChance", ModType::Base, effect, "Incision").with_tag(tag!(Multiplier, var = "IncisionStack", limit = 10.0)));
    }
    if flag("Condition:CanBeWithered") {
        let effect = 5.0 * (100.0 + sum(ModType::Inc, &["WitherEffectOnSelf"])) / 100.0 * db.more(None, &["WitherEffectOnSelf"]);
        db.add_mod(
            src_mod("DamageTakenOverTime", ModType::Inc, effect, "Withered").with_tag(tag!(Multiplier, var = "WitheredStack", limit = 10.0)),
        );
    }
    if enemy_db.is_some_and(|e| e.flag(None, &["Condition:ArmourFullyBroken"])) {
        let effect = 25.0 * (1.0 + sum(ModType::Inc, &["FullyBrokenArmourEffect"]) / 100.0);
        let taken = |name: &str| src_mod(name, ModType::Inc, effect, "Fully Broken Armour").with_flags(ModFlag::Hit);
        if flag("FullyBrokenArmourIncreasesAllDamageFromHits") {
            add_enemy(taken("DamageTaken"));
        } else {
            add_enemy(taken("PhysicalDamageTaken"));
            for element in ["Cold", "Fire", "Lightning"] {
                if flag(&format!("ArmourBreak{element}DamageTaken")) {
                    add_enemy(taken(&format!("{element}DamageTaken")));
                }
            }
        }
    }
    if flag("Blind") && !flag("CannotBeBlinded") && !flag("IgnoreBlindHitChance") {
        let mut effect = 1.0 + sum(ModType::Inc, &["BlindEffect", "BuffEffectOnSelf"]) / 100.0;
        if let Some(blind) = over("BlindEffect") {
            effect = (blind / 100.0).min(effect);
        }
        let base_blind = if flag("BlindEffectReversed") { 20.0 } else { -20.0 };
        add("Accuracy", ModType::More, (base_blind * effect).floor(), "Blind");
        add("Evasion", ModType::More, (base_blind * effect).floor(), "Blind");
    }
    // The enemy's Chill is applied with the other non-damaging ailments.
    if flag("Chill") && !Rc::ptr_eq(actor, &env.enemy) {
        let chill = pob_data::global().constant("nonDamagingAilment").get("Chill");
        let chill_value = over("ChillVal").unwrap_or_else(|| chill.get("default").num_or(0.0));
        let chill_self =
            if flag("Condition:ChilledSelf") { sum(ModType::Inc, &["EnemyChillMagnitude"]) / 100.0 } else { 0.0 };
        let total_chill_self_effect = mod_mult(db, None, &["SelfChillEffect"]) + chill_self;
        let effect = (chill_value * total_chill_self_effect)
            .floor()
            .max(0.0)
            .min(over("ChillMax").unwrap_or_else(|| chill.get("max").num_or(0.0)));
        if flag("SelfChillEffectIsReversed") {
            add("ActionSpeed", ModType::Inc, effect, "Chill");
        } else {
            add("ActionSpeed", ModType::Inc, -effect * mod_mult(db, None, &["SlowEffectOnSelf"]), "Chill");
        }
    }
    if flag("Freeze") {
        let effect = (70.0 * mod_mult(db, None, &["SelfChillEffect"])).floor().max(0.0);
        add("ActionSpeed", ModType::Inc, -effect, "Freeze");
    }
    if flag("Unravelling") {
        for (name, var) in [("ChaosCanFreeze", "ColdUnravel"), ("ChaosCanIgnite", "FireUnravel"), ("ChaosCanShock", "LightningUnravel")] {
            db.add_mod(Mod::flag(name).with_tag(tag!(Condition, var = var)));
        }
    }
    if flag("CanLeechLifeOnFullLife") && !flag("GhostReaver") {
        db.set_condition("Leeching", true);
        db.set_condition("LeechingLife", true);
    }
    if flag("CanLeechEnergyShieldOnFullEnergyShield") {
        db.set_condition("Leeching", true);
        db.set_condition("LeechingEnergyShield", true);
    }
    if flag("Condition:CanGainRage") || sum(ModType::Base, &["RageRegen"]) > 0.0 {
        apply_rage(db, &output);
    }
    let mana_burn_config = env.config_input().num("multiplierManaBurnStacks");
    if mana_burn_config > 0.0 {
        let mut max_mana_burn = sum(ModType::Base, &["MaxManaBurnStacks"]);
        if max_mana_burn == 0.0 {
            max_mana_burn = 9999.0;
        }
        let mut stacks = mana_burn_config.min(max_mana_burn);
        add("Multiplier:ManaBurnStacks", ModType::Base, stacks, "Config");
        stacks += db.sum(ModType::Base, Some(&player_cfg()), &["EffectiveManaBurnStacks"]);
        if flag("Condition:WeepingWoundsInsteadOfManaBurn") {
            add("Multiplier:WeepingWoundsStacks", ModType::Base, stacks, "Config");
        } else {
            add("Multiplier:EffectiveManaBurnStacks", ModType::Base, stacks, "Config");
        }
    }
    if sum(ModType::Base, &["CoveredInAshEffect"]) > 0.0 {
        let effect = sum(ModType::Base, &["CoveredInAshEffect"]);
        add_enemy(src_mod("FireDamageTaken", ModType::Inc, effect.min(20.0), "Covered in Ash"));
    }
    if sum(ModType::Base, &["CoveredInFrostEffect"]) > 0.0 {
        let effect = sum(ModType::Base, &["CoveredInFrostEffect"]);
        add_enemy(src_mod("ColdDamageTaken", ModType::Inc, effect.min(20.0), "Covered in Frost"));
    }
    if flag("HasMalediction") {
        add("DamageTaken", ModType::Inc, 10.0, "Malediction");
        add("Damage", ModType::Inc, -10.0, "Malediction");
    }
    if flag("HasMaddeningPresence") {
        add("ActionSpeed", ModType::Inc, -10.0, "Maddening Presence");
        add("Damage", ModType::Inc, -10.0, "Maddening Presence");
    }
    if flag("HasShapersPresence") {
        add("BuffExpireFaster", ModType::More, -20.0, "Shapers Presence");
    }
    if flag("Condition:CanHaveSoulEater") {
        let max = over("SoulEaterMax").unwrap_or_else(|| sum(ModType::Base, &["SoulEaterMax"]));
        db.add_mod(src_mod("Multiplier:SoulEater", ModType::Base, 1.0, "Base").with_tag(tag!(Multiplier, var = "SoulEaterStack", limit = max)));
    }
}

/// `{ actor = "player" }`.
fn player_cfg() -> ModCfg {
    ModCfg { actor: Some("player".into()), ..Default::default() }
}

/// The Fortification granted by the parent or a party member (`alliedFortify`).
fn allied_fortify(env: &Env, actor: &ActorRef, db: &StoreRef) -> f64 {
    let from_parent = db
        .flag(None, &["YourFortifyEqualToParent"])
        .then(|| actor.parent().and_then(|p| p.output().borrow().get("FortificationStacks")))
        .flatten();
    let from_party = || {
        let party = env.party_members()?;
        if !party.mod_db().flag(None, &["PartyMemberFortifyEqualToYours"]) {
            return None;
        }
        party.output().borrow().get("FortificationStacks")
    };
    from_parent.or_else(from_party).unwrap_or(0.0)
}

/// Onslaught, scaled by the strongest Silver Flask's effect when one grants it.
fn apply_onslaught(env: &Env, db: &StoreRef) {
    let player = player_cfg();
    let mut onslaught_from_flask = false;
    // Negative rather than 0 so reduced flask effect still applies.
    let mut flask_effect_inc = -100.0;
    for item in env.flasks.borrow().iter() {
        if !item.base_name.as_deref().is_some_and(|n| n.contains("Silver Flask")) {
            continue;
        }
        onslaught_from_flask = true;
        let mut cur = item.flask_data.as_ref().map_or(0.0, |d| d.num("effectInc")) + db.sum(ModType::Inc, Some(&player), &["FlaskEffect"]);
        if item.rarity == "MAGIC" {
            cur += db.sum(ModType::Inc, Some(&player), &["MagicUtilityFlaskEffect"]);
        }
        if flask_effect_inc < cur / 100.0 {
            flask_effect_inc = cur / 100.0;
        }
    }
    let onslaught_effect_inc = db.sum(ModType::Inc, None, &["OnslaughtEffect", "BuffEffectOnSelf"]) / 100.0;
    let effect = if onslaught_from_flask {
        (10.0 * (1.0 + flask_effect_inc + onslaught_effect_inc)).floor()
    } else {
        (10.0 * (1.0 + onslaught_effect_inc)).floor()
    };
    db.add_mod(src_mod("Speed", ModType::Inc, 2.0 * effect, "Onslaught").with_flags(ModFlag::Attack));
    db.add_mod(src_mod("Speed", ModType::Inc, 2.0 * effect, "Onslaught").with_flags(ModFlag::Cast));
    db.add_mod(src_mod("WarcrySpeed", ModType::Inc, 2.0 * effect, "Onslaught"));
    db.add_mod(src_mod("MovementSpeed", ModType::Inc, effect, "Onslaught"));
}

/// Elusive: the effect from the strongest skill plus increases, and its avoidance and speed.
fn apply_elusive(actor: &ActorRef, db: &StoreRef) {
    let output = actor.output();
    let max_skill_inc = db.max(Some(&ModCfg::source("Skill")), &["ElusiveEffect"]).unwrap_or(0.0);
    let mut inc = db.sum(ModType::Inc, None, &["ElusiveEffect", "BuffEffectOnSelf"]);
    if actor.main_skill().is_some_and(|s| s.skill_mod_list().flag(None, &["SupportedByNightblade"])) {
        inc += db.sum(ModType::Inc, None, &["NightbladeSupportedElusiveEffect"]);
    }
    inc += max_skill_inc;
    let elusive_effect_mod = (1.0 + inc / 100.0) * db.more(None, &["ElusiveEffect", "BuffEffectOnSelf"]) * 100.0;
    let min_threshold = db.override_num(None, &["ElusiveEffectMinThreshold"]).unwrap_or(0.0);
    output.borrow_mut().set("ElusiveEffectMod", (elusive_effect_mod + min_threshold) / 2.0);
    db.add_mod(src_mod("ElusiveEffect", ModType::Inc, max_skill_inc, "Max Skill Effect"));
    if let Some(over) = db.override_num(None, &["ElusiveEffect"]) {
        output.borrow_mut().set("ElusiveEffectMod", over.min(elusive_effect_mod));
    }
    let effect = output.borrow().num("ElusiveEffectMod") / 100.0;
    db.set_condition("Elusive", true);
    db.add_mod(src_mod("AvoidAllDamageFromHitsChance", ModType::Base, (15.0 * effect).floor(), "Elusive"));
    db.add_mod(src_mod("MovementSpeed", ModType::Inc, (30.0 * effect).floor(), "Elusive"));
}

/// Rage stacks, their effect and the inherent rage loss.
fn apply_rage(db: &StoreRef, output: &crate::model::OutputRef) {
    // The Lua passes an undefined global `skillCfg` (always nil) for the maximum.
    let max_stacks = db.sum(ModType::Base, None, &["MaximumRage"]) * mod_mult(db, None, &["MaximumRage"]);
    let min_stacks = db.sum(ModType::Base, None, &["MinimumRage"]).min(max_stacks);
    let rage_config = db.sum(ModType::Base, None, &["Multiplier:RageStack"]);
    let stacks = rage_config.min(max_stacks).max(if min_stacks > 0.0 { min_stacks } else { 0.0 });
    let rage_effect = db.override_num(None, &["RageEffect"]).unwrap_or_else(|| (stacks * mod_mult(db, None, &["RageEffect"])).floor());
    // Mods with stat tags read the output while they are evaluated, so each write borrows
    // it only for that write.
    output.borrow_mut().set("RageEffect", rage_effect);
    db.add_mod(src_mod("Multiplier:RageEffect", ModType::Base, rage_effect, "Base"));
    output.borrow_mut().set("Rage", stacks);
    output.borrow_mut().set("MaximumRage", max_stacks);
    db.add_mod(src_mod("Multiplier:Rage", ModType::Base, stacks, "Base"));
    let flags = if db.flag(None, &["Condition:RageSpellDamage"]) { ModFlag::Spell } else { ModFlag::Attack };
    db.add_mod(src_mod("Damage", ModType::More, rage_effect, "Rage").with_flags(flags));
    if stacks == max_stacks {
        db.add_mod(src_mod("Condition:HaveMaximumRage", ModType::Flag, true, ""));
    }
    let loss_delay = 2.0 + db.sum(ModType::Base, None, &["InherentRageLossDelay"]);
    output.borrow_mut().set("InherentRageLossDelay", loss_delay);
    let loss = if db.flag(None, &["InherentRageLossIsPrevented"]) {
        0.0
    } else {
        10.0 * (1.0 + db.sum(ModType::Inc, None, &["InherentRageLoss"]) / 100.0)
    };
    output.borrow_mut().set("InherentRageLoss", loss);
}
