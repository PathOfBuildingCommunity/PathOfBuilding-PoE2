//! Config options: For effective DPS (part 1 of 2).

use super::*;
use pob_core::ModType as T;
use pob_core::tag;

pub(super) fn rows(r: &mut Vec<ConfigOption>) {
    r.extend([
        section("For Effective DPS", 1),
        count("enemyDistance", "Distance to enemy:")
            .tooltip("10 units equals 1 metre\nPlayer and Minion Attacks incur an Accuracy penalty based on distance from the origin of the damage to the target,\nwith no penalty for targets within 2 metres and up to 90% less Accuracy for targets further than 12 metres away-")
            .placeholder(20.0)
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:enemyDistance", T::Base, val, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("skillForkCount", "# of times Skill has Forked:")
            .if_flag("forking")
            .apply(|v, a| {
                let val = v.num();
                a.player("ForkedCount", T::Base, val, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("skillChainCount", "# of times Skill has Chained:")
            .if_stat(["Chain", "ChainRemaining"])
            .if_flag("chaining")
            .apply(|v, a| {
                let val = v.num();
                a.player("ChainCount", T::Base, val, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("skillPierceCount", "# of times Skill has Pierced:")
            .if_stat("PiercedCount")
            .if_flag("piercing")
            .apply(|v, a| {
                let val = v.num();
                a.player("PiercedCount", T::Base, val, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count0("multiplierBoltsReloadedPer6Seconds", "# bolts reloaded past 6 seconds")
            .tooltip("Override number of bolts reloaded in the past 6 seconds.\nUsed to calculate damage bonus from Fresh Clip I support.\nAssumes calculated average if no value is specified.")
            .if_skill("Fresh Clip I")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:BoltsReloadedPastSixSeconds", T::Override, val, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count0("multiplierBoltsReloadedPer8Seconds", "# bolts reloaded past 8 seconds")
            .tooltip("Override number of bolts reloaded in the past 8 seconds.\nUsed to calculate damage bonus from Fresh Clip II support.\nAssumes calculated average if no value is specified.")
            .if_skill("Fresh Clip II")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:BoltsReloadedPastEightSeconds", T::Override, val, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("multiplierDifferentAmmoFired", "# different Ammo Types Shot past 10s")
            .tooltip("Number of different Ammunition types used in tha past 10s")
            .if_mult("DifferentAmmoFired")
            .placeholder(1.0)
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:DifferentAmmoFired", T::Base, val, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("multiplierDifferentGrenadeFired", "# different Grenade Types Shot past 10s")
            .tooltip("Number of different Grenade types used in tha past 10s")
            .if_mult("DifferentGrenadeFired")
            .placeholder(1.0)
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:DifferentGrenadeFired", T::Base, val, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionAtCloseRange", "Is the enemy at Close Range?")
            .if_cond("AtCloseRange")
            .apply(|_, a| {
                a.player("Condition:AtCloseRange", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("enemyMultiplierEnemyPresenceSeconds", "Enemy in Your Presence Duration")
            .tooltip("Number of seconds the enemy has been in your presence.")
            .if_enemy_mult("EnemyPresenceSeconds")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("Multiplier:EnemyPresenceSeconds", T::Base, val, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyExitedPresenceRecently", "Enemy exited Presence Recently?")
            .if_enemy_cond("ExitedPresenceRecently")
            .tooltip("Enemy has exited your Presence recently")
            .apply(|_, a| {
                a.enemy("Condition:ExitedPresenceRecently", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyExitedPresenceRecently", "Enemy entered Presence Recently?")
            .if_enemy_cond("EnteredPresenceRecently")
            .tooltip("Enemy has entered your Presence recently")
            .apply(|_, a| {
                a.enemy("Condition:EnteredPresenceRecently", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyMoving", "Is the enemy Moving?")
            .if_mod("BleedChance")
            .tooltip("Bleeding deals an extra 100% damage while the target is moving, or if the Bleeding is Aggravated")
            .apply(|_, a| {
                a.enemy("Condition:Moving", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionBleedAggravated", "Is the Bleed Aggravated?")
            .if_mod("BleedChance")
            .tooltip("Bleeding deals an extra 100% damage while the target is moving, or if the Bleeding is Aggravated")
            .apply(|_, a| {
                a.enemy("Condition:BleedAggravated", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyFullLife", "Is the enemy on Full ^xE05030Life?")
            .if_enemy_cond("FullLife")
            .apply(|_, a| {
                a.enemy("Condition:FullLife", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyLowLife", "Is the enemy on Low ^xE05030Life?")
            .if_enemy_cond("LowLife")
            .apply(|_, a| {
                a.enemy("Condition:LowLife", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyArmourBroken", "Is enemy Armour Broken?")
            .if_flag("Condition:CanArmourBreak")
            .tooltip("Some Skills, Items, Support Gems and other effects can Break Armour, which lowers a target's Armour by a specified amount.\nIf this brings the target's Armour value to 0, their Armour is Fully Broken for 12 seconds.")
            .apply(|_, a| {
                a.enemy("Condition:ArmourFullyBroken", T::Flag, true, "ArmourBreak", [tag!(Condition, var = "Effective")]);
                a.enemy("Condition:ArmourBrokenBelowZeroMax", T::Flag, true, "ArmourBreak", [tag!(Condition, var = "Effective"), tag!(ActorCondition, actor = "enemy", var = "CanArmourBreakBelowZero")]);
                a.enemy("Armour", T::Override, 0.0, "ArmourBreak", [tag!(Condition, var = "ArmourFullyBroken"), tag!(GlobalEffect, effectType = "Debuff", effectName = "ArmourBreak"), tag!(ActorCondition, actor = "enemy", var = "CanArmourBreakBelowZero", neg = true)]);
            }),
        count("multiplierArmourBreak", "# of Broken Armour (if not maximum):")
            .if_option("conditionEnemyArmourBroken")
            .tooltip("Use this field to set a custom Armour Break value.\nIf left empty or set to 0, Fully Broken Armour will be assumed.\nArmour cannot be broken below 0 unless stated otherwise.\nIf so, Armour can be broken up to the inverse of its original value.")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("Condition:ArmourBroken", T::Flag, val > 0.0, "ArmourBreak", [tag!(Condition, var = "Effective")]);
                a.enemy_replace("Condition:ArmourFullyBroken", T::Flag, val < 1.0, "ArmourBreak", [tag!(Condition, var = "Effective"), tag!(ActorCondition, actor = "enemy", var = "CanArmourBreakBelowZero", neg = true)]);
                a.enemy_replace("Condition:ArmourBrokenBelowZeroMax", T::Flag, val < 1.0, "ArmourBreak", [tag!(Condition, var = "Effective"), tag!(ActorCondition, actor = "enemy", var = "CanArmourBreakBelowZero")]);
                a.enemy("Multiplier:ArmourBreakStack", T::Base, val, "ArmourBreak", [tag!(Condition, var = "ArmourBroken")]);
                a.enemy("Armour", T::Base, -1.0, "ArmourBreak", [tag!(Multiplier, var = "ArmourBreakStack"), tag!(GlobalEffect, effectType = "Debuff", effectName = "ArmourBreak")]);
            }),
        check("conditionEnemyCursed", "Is the enemy Cursed?")
            .if_enemy_cond("Cursed")
            .tooltip("The enemy will automatically be considered to be Cursed if you have at least one curse enabled,\nbut you can use this option to force it if necessary.")
            .apply(|_, a| {
                a.enemy("Condition:Cursed", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyDazed", "Is the enemy Dazed?")
            .tooltip("Dazed enemies take 50% more stun buildup for 8 seconds.")
            .apply(|_, a| {
                a.enemy("Condition:Dazed", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyStunned", "Is the enemy Stunned?")
            .if_enemy_cond("Stunned")
            .apply(|_, a| {
                a.enemy("Condition:Stunned", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyHeavyStunned", "Is the enemy Heavy Stunned?")
            .if_enemy_cond("HeavyStunned")
            .tooltip("This also implies that the enemy is stunned.")
            .apply(|_, a| {
                a.enemy("Condition:HeavyStunned", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
                a.enemy("Condition:Stunned", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
                a.enemy("Condition:Immobilised", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyBleeding", "Is the enemy Bleeding?")
            .if_enemy_cond("Bleeding")
            .apply(|_, a| {
                a.enemy("Condition:Bleeding", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("multiplierBleedsOnEnemy", "# of Bleeds on enemy (if not average):")
            .if_flag("BleedCanStack")
            .imply_cond("Bleeding")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("Multiplier:BleedStacks", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierRuptureStacks", "# of Rupture stacks?")
            .if_flag("Condition:CanInflictRupture")
            .tooltip("Rupture applies more bleed damage and faster bleeds for 3 seconds, up to 3 stacks")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("Multiplier:RuptureStack", T::Base, val, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("multiplierIncisionStackCount", "# of Incision Stacks:")
            .if_flag("Condition:CanInflictIncision")
            .tooltip("Incision applies 10% chance to Bleed the enemy, up to 10 stacks.")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("Multiplier:IncisionStack", T::Base, f64::min(val, 10.0), "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("multiplierFaerieFireStackCount", "# of Faerie Fire Stacks:")
            .if_flag("Condition:CanInflictFaerieFire")
            .tooltip("Each Faerie Fire Debuff causes Hits against the affected target to Gain 2% of damage as Extra Damage of a random Element.\nThe Debuff lasts 8 seconds, and up to 10 can be applied to each target.")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("Multiplier:FaerieFireStack", T::Base, f64::min(val, 10.0), "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyPoisoned", "Is the enemy Poisoned?")
            .if_enemy_cond("Poisoned")
            .apply(|_, a| {
                a.enemy("Condition:Poisoned", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("multiplierPoisonOnEnemy", "# of Poisons on enemy (if not average):")
            .if_flag("PoisonCanStack")
            .imply_cond("Poisoned")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("Multiplier:PoisonStacks", T::Base, val, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("multiplierCurseExpiredOnEnemy", "#% of Curse Expired on enemy:")
            .if_enemy_mult("CurseExpired")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("Multiplier:CurseExpired", T::Base, val, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("multiplierCurseDurationExpiredOnEnemy", "Curse Duration Expired on enemy:")
            .if_enemy_mult("CurseDurationExpired")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("Multiplier:CurseDurationExpired", T::Base, val, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("multiplierWitheredStackCount", "# of Withered Stacks:")
            .if_flag("Condition:CanWither")
            .tooltip("Withered applies 5% increased Damage over Time taken per stack to the enemy, up to 10 stacks.")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("Multiplier:WitheredStack", T::Base, val.clamp(0.0, 10.0), "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("multiplierCorrosionStackCount", "# of Corrosion Stacks:")
            .if_flag("Condition:CanCorrode")
            .tooltip("Each stack of Corrosion applies -5000 to total Armour and -1000 to total ^x33FF77Evasion Rating ^7to the enemy.\nCorrosion lasts 4 seconds and refreshes the duration of existing Corrosion stacks\nCorrosion has no stack limit")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("Multiplier:CorrosionStack", T::Base, val, "Config", [tag!(Condition, var = "Effective")]);
                a.enemy("Armour", T::Base, -5000.0, "Corrosion", [tag!(Multiplier, var = "CorrosionStack"), tag!(ActorCondition, actor = "enemy", var = "CanCorrode")]);
                a.enemy("Evasion", T::Base, -1000.0, "Corrosion", [tag!(Multiplier, var = "CorrosionStack"), tag!(ActorCondition, actor = "enemy", var = "CanCorrode")]);
            }),
        count("multiplierEnsnaredStackCount", "# of Ensnare Stacks:")
            .if_skill("Ensnaring Arrow")
            .tooltip("While ensnared, enemies take increased Projectile Damage from Attack Hits\nEnsnared enemies always count as moving, and have less movement speed while trying to break the snare.")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:EnsnareStackCount", T::Base, val, "Config", [tag!(Condition, var = "Effective")]);
                a.enemy("Condition:Moving", T::Flag, true, "Config", [tag!(MultiplierThreshold, actor = "enemy", var = "EnsnareStackCount", threshold = 1.0)]);
            }),
        check("conditionEnemyMaimed", "Is the enemy Maimed?")
            .tooltip("In addition to allowing 'against Maimed Enemies' modifiers to apply,\n Maim applies the following effects.\n -30% Reduced Movement Speed \n -15% Reduced ^x33FF77Evasion")
            .apply(|_, a| {
                a.enemy("Condition:Maimed", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyHindered", "Is the enemy Hindered?")
            .if_enemy_cond("Hindered")
            .apply(|_, a| {
                a.enemy("Condition:Hindered", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyBlinded", "Is the enemy Blinded?")
            .tooltip("In addition to allowing 'against Blinded Enemies' modifiers to apply,\n Blind applies the following effects.\n -20% Less Accuracy \n -20% Less ^x33FF77Evasion")
            .apply(|_, a| {
                a.enemy("Condition:Blinded", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("overrideBuffBlinded", "Effect of Blind (if not maximum):")
            .if_option("conditionEnemyBlinded")
            .tooltip("If you have a guaranteed source of Blind, the strongest one will apply.")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("BlindEffect", T::Override, val, "Config", [tag!(GlobalEffect, effectType = "Buff")]);
            }),
        check("conditionEnemyPinned", "Is the enemy Pinned?")
            .tooltip("Pinned enemies cannot move and cannot evade 4 seconds.\n They are also Light Stunned when they become pinned.")
            .apply(|_, a| {
                a.enemy("Condition:Pinned", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
                a.enemy("Condition:Immobilised", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
                a.enemy("CannotEvade", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
                a.enemy("Condition:StunnedRecently", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyTaunted", "Is the enemy Taunted?")
            .if_enemy_cond("Taunted")
            .apply(|_, a| {
                a.enemy("Condition:Taunted", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyDebilitated", "Is the enemy Debilitated?")
            .if_mod("DebilitateChance")
            .tooltip("Debilitated enemies deal 10% less damage.")
            .apply(|_, a| {
                a.enemy("Condition:Debilitated", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyImmobilised", "Is the enemy Immobilised?")
            .if_enemy_cond("Immobilised")
            .tooltip("A target is immobilised if it cannot move, for example due to being Frozen, Pinned, Heavy Stunned, or Electrocuted.")
            .apply(|_, a| {
                a.enemy("Condition:Immobilised", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyPacified", "Is the enemy Pacified?")
            .if_skill("Pacify")
            .tooltip("Enemies are Pacified after 60% of Pacify's duration has expired")
            .apply(|_, a| {
                a.enemy("Condition:Pacified", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyAffectedByHazardRecently", "Enemy affected by Hazard recently?")
            .if_enemy_cond("AffectedByHazardRecently")
            .apply(|_, a| {
                a.enemy("Condition:AffectedByHazardRecently", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyBurning", "Is the enemy ^xB97123Burning?")
            .if_enemy_cond("Burning")
            .apply(|_, a| {
                a.enemy("Condition:Burning", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyIgnited", "Is the enemy ^xB97123Ignited?")
            .if_enemy_cond("Ignited")
            .imply_cond("Burning")
            .tooltip("This also implies that the enemy is ^xB97123Burning.")
            .apply(|_, a| {
                a.enemy("Condition:Ignited", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("multiplierIgniteOnEnemy", "# of ^xB97123Ignites^7 on enemy (if not average):")
            .if_flag("IgniteCanStack")
            .imply_cond("Ignited")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("Multiplier:IgniteStacks", T::Base, val, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyScorched", "Is the enemy ^xB97123Scorched?")
            .if_flag("inflictScorch")
            .tooltip("^xB97123Scorched ^7enemies have lowered elemental resistances, up to -30%.\nThis option will also allow you to input the effect of ^xB97123Scorched.")
            .apply(|_, a| {
                a.enemy("Condition:Scorched", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
                a.enemy("Condition:ScorchedConfig", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("conditionScorchedEffect", "Effect of ^xB97123Scorched:")
            .if_option("conditionEnemyScorched")
            .tooltip("This effect will only be applied while you can inflict ^xB97123Scorched.")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("ScorchVal", T::Base, val, "Config", [tag!(Condition, var = "ScorchedConfig")]);
            }),
        count0("ScorchStacks", "^xB97123Scorch ^7Stacks")
            .if_flag("ScorchCanStack")
            .if_option("conditionEnemyScorched")
            .placeholder(1.0)
            .tooltip("Amount of stacks of ^xB97123Scorch ^7applied to the enemy.")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("Multiplier:ScorchStacks", T::Base, val, "Config", [tag!(Condition, var = "Effective")]);
            }),
    ]);
}
