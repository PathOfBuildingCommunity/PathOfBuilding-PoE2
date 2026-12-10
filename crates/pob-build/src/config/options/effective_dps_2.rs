//! Config options: For effective DPS (part 2 of 2).

use super::*;
use pob_core::ModType as T;
use pob_core::tag;

pub(super) fn rows(r: &mut Vec<ConfigOption>) {
    r.extend([
        check("conditionEnemyOnScorchedGround", "Is the enemy on ^xB97123Scorched ^7Ground?")
            .tooltip("This also implies that the enemy is ^xB97123Scorched.")
            .if_enemy_cond("OnScorchedGround")
            .apply(|_, a| {
                a.enemy("Condition:Scorched", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
                a.enemy("Condition:OnScorchedGround", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyChilled", "Is the enemy ^x3F6DB3Chilled?")
            .apply(|_, a| {
                a.enemy("Condition:Chilled", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
                a.enemy("Condition:ChilledConfig", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("multiplierChilledByYouSeconds", "Seconds of chill on enemy?")
            .if_enemy_cond("ChilledByYou")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("Multiplier:ChilledByYouSeconds", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
                a.enemy("Condition:ChilledByYou", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("conditionEnemyChilledEffect", "Effect of ^x3F6DB3Chill:")
            .if_option("conditionEnemyChilled")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("ChillVal", T::Base, val, "Chill", [tag!(Condition, var = "ChilledConfig")]);
            }),
        count("ChillStacks", "^xADAA47Chill ^7Stacks")
            .if_flag("ChillCanStack")
            .if_option("conditionEnemyChilled")
            .placeholder(1.0)
            .tooltip("Amount of stacks of ^xADAA47Chill ^7applied to the enemy.")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("Multiplier:ChillStacks", T::Base, val, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyChilledByYourHits", "Is the enemy ^x3F6DB3Chilled ^7by your Hits?")
            .if_enemy_cond("ChilledByYourHits")
            .apply(|_, a| {
                a.enemy("Condition:Chilled", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
                a.enemy("Condition:ChilledByYourHits", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("HoarfrostStacks", "^x3F6DB3Hoarfrost ^7Stacks")
            .if_flag("HitsCanInflictHoarfrost")
            .tooltip("Amount of stacks of ^x3F6DB3Hoarfrost ^7applied to the enemy.")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("HoarfrostFreezeDuration", T::Inc, val * 20.0, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyFrozen", "Is the enemy ^x3F6DB3Frozen?")
            .if_enemy_cond("Frozen")
            .apply(|_, a| {
                a.enemy("Condition:Frozen", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
                a.enemy("Condition:Immobilised", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("multiplierFrozenByYouSeconds", "Seconds of freeze on enemy?")
            .if_enemy_cond("FrozenByYou")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("Multiplier:FrozenByYouSeconds", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
                a.enemy("Condition:FrozenByYou", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyOnChilledGround", "Is the enemy on ^x3F6DB3Chilled ^7Ground?")
            .if_enemy_cond("OnChilledGround")
            .imply_cond("Chilled")
            .tooltip("This also implies that the enemy is ^x3F6DB3Chilled.")
            .apply(|_, a| {
                a.enemy("Condition:OnChilledGround", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
                a.enemy("Condition:Chilled", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyBrittle", "Is the enemy ^x3F6DB3Brittle?")
            .if_flag("inflictBrittle")
            .tooltip("Hits against ^x3F6DB3Brittle ^7enemies have up to +6% Critical Strike Chance.\nThis option will also allow you to input the effect of ^x3F6DB3Brittle.")
            .apply(|_, a| {
                a.enemy("Condition:Brittle", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
                a.enemy("Condition:BrittleConfig", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("conditionBrittleEffect", "Effect of ^x3F6DB3Brittle:")
            .if_option("conditionEnemyBrittle")
            .tooltip("This effect will only be applied while you can inflict ^x3F6DB3Brittle.")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("BrittleVal", T::Base, val, "Config", [tag!(Condition, var = "BrittleConfig")]);
            }),
        check("conditionEnemyOnBrittleGround", "Is the enemy on ^xADAA47Brittle ^7Ground?")
            .tooltip("This also implies that the enemy is ^xADAA47Brittle.")
            .if_enemy_cond("OnBrittleGround")
            .apply(|_, a| {
                a.enemy("Condition:Brittle", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
                a.enemy("Condition:OnBrittleGround", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyShocked", "Is the enemy ^xADAA47Shocked?")
            .tooltip("In addition to allowing any 'against ^xADAA47Shocked ^7Enemies' modifiers to apply,\nthis will allow you to input the effect of the ^xADAA47Shock ^7applied to the enemy.")
            .apply(|_, a| {
                a.enemy("Condition:Shocked", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
                a.enemy("Condition:ShockedConfig", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("conditionShockEffect", "Effect of ^xADAA47Shock^7 (if not maximum):")
            .if_option("conditionEnemyShocked")
            .tooltip("If you have a guaranteed source of ^xADAA47Shock^7,\nthe strongest one will apply instead unless this option would apply a stronger ^xADAA47Shock.")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("ShockVal", T::Base, val, "Shock", [tag!(Condition, var = "ShockedConfig")]);
            }),
        count("ShockStacks", "^xADAA47Shock ^7Stacks")
            .if_flag("ShockCanStack")
            .if_option("conditionEnemyShocked")
            .placeholder(1.0)
            .tooltip("Amount of stacks of ^xADAA47Shock ^7applied to the enemy.")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("Multiplier:ShockStacks", T::Base, val, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyElectrocuted", "Is the enemy ^xADAA47Electrocuted?")
            .if_enemy_cond("Electrocuted")
            .apply(|_, a| {
                a.enemy("Condition:Electrocuted", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
                a.enemy("Condition:Immobilised", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyOnShockedGround", "Is the enemy on ^xADAA47Shocked ^7Ground?")
            .tooltip("This also implies that the enemy is ^xADAA47Shocked.")
            .if_enemy_cond("OnShockedGround")
            .apply(|_, a| {
                a.enemy("Condition:Shocked", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
                a.enemy("Condition:OnShockedGround", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemySapped", "Is the enemy ^xADAA47Sapped?")
            .if_flag("inflictSap")
            .tooltip("^xADAA47Sapped ^7enemies deal less damage, up to 20%.")
            .apply(|_, a| {
                a.enemy("Condition:Sapped", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
                a.enemy("Condition:SappedConfig", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("conditionSapEffect", "Effect of ^xADAA47Sap:")
            .if_option("conditionEnemySapped")
            .tooltip("If you have a guaranteed source of ^xADAA47Sap^7,\nthe strongest one will apply instead unless this option would apply a stronger ^xADAA47Sap.")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("SapVal", T::Base, val, "Sap", [tag!(Condition, var = "SappedConfig")]);
            }),
        check("conditionEnemyOnSappedGround", "Is the enemy on ^xADAA47Sapped ^7Ground?")
            .tooltip("This also implies that the enemy is ^xADAA47Sapped.")
            .if_enemy_cond("OnSappedGround")
            .apply(|_, a| {
                a.enemy("Condition:Sapped", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
                a.enemy("Condition:OnSappedGround", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("multiplierFreezeShockIgniteOnEnemy", "# of ^x3F6DB3Freeze ^7/ ^xADAA47Shock ^7/ ^xB97123Ignite ^7on enemy:")
            .if_mult("FreezeShockIgniteOnEnemy")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:FreezeShockIgniteOnEnemy", T::Base, val, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyFireExposure", "Is the enemy Exposed to ^xB97123Fire?")
            .if_flag("Condition:CanApplyFireExposure")
            .tooltip("This applies -20% ^xB97123Fire Resistance ^7to the enemy.")
            .apply(|_, a| {
                a.enemy("FireExposure", T::Base, 20.0, "Config", [tag!(Condition, var = "Effective"), tag!(ActorCondition, actor = "enemy", var = "CanApplyFireExposure")]);
            }),
        check("conditionEnemyColdExposure", "Is the enemy Exposed to ^x3F6DB3Cold?")
            .if_flag("Condition:CanApplyColdExposure")
            .tooltip("This applies -20% ^x3F6DB3Cold Resistance ^7to the enemy.")
            .apply(|_, a| {
                a.enemy("ColdExposure", T::Base, 20.0, "Config", [tag!(Condition, var = "Effective"), tag!(ActorCondition, actor = "enemy", var = "CanApplyColdExposure")]);
            }),
        check("conditionEnemyLightningExposure", "Is the enemy Exposed to ^xADAA47Lightning?")
            .if_flag("Condition:CanApplyLightningExposure")
            .tooltip("This applies -20% ^xADAA47Lightning Resistance ^7to the enemy.")
            .apply(|_, a| {
                a.enemy("LightningExposure", T::Base, 20.0, "Config", [tag!(Condition, var = "Effective"), tag!(ActorCondition, actor = "enemy", var = "CanApplyLightningExposure")]);
            }),
        check("conditionEnemyIsolated", "Is the enemy Isolated?")
            .if_enemy_cond("Isolated")
            .tooltip("A target is Isolated if none of its allies are within 6m of it.")
            .apply(|_, a| {
                a.enemy("Condition:Isolated", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyIntimidated", "Is the enemy Intimidated?")
            .tooltip("Intimidate is a Debuff that inflicts 10% increased damage taken and 10% reduced damage dealt.")
            .apply(|_, a| {
                a.enemy("Condition:Intimidated", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyCrushed", "Is the enemy Crushed?")
            .tooltip("Crushed enemies have 15% reduced Physical Damage Reduction.")
            .apply(|_, a| {
                a.enemy("Condition:Crushed", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionNearLinkedTarget", "Is the enemy near you Linked target?")
            .if_enemy_cond("NearLinkedTarget")
            .apply(|_, a| {
                a.enemy("Condition:NearLinkedTarget", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyUnnerved", "Is the enemy Unnerved?")
            .tooltip("Unnerved enemies take 10% increased Spell Damage.")
            .apply(|_, a| {
                a.enemy("Condition:Unnerved", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyCriticalWeakness", "Is the enemy Critically Weak")
            .if_flag("ApplyCriticalWeakness")
            .tooltip("Hits against Critically Weak enemies gain up to +10% to Total Critical Hit Chance. Critical Weakness lasts 8 seconds by default.")
            .apply(|_, a| {
                a.enemy("Condition:ApplyCriticalWeakness", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count0("enemyCriticalWeaknessStacks", "Critical Weakness stacks:")
            .if_option("conditionEnemyCriticalWeakness")
            .tooltip("Each stack adds +1% to Total Critical Hit Chance against the enemy, up to 10 stacks.")
            .placeholder(10.0)
            .apply(|v, a| {
                let val = v.num();
                a.enemy("SelfCritChance", T::Base, val.clamp(0.0, 10.0), "Critical Weakness", [tag!(Condition, var = "ApplyCriticalWeakness")]);
            }),
        check("conditionEnemyCoveredInAsh", "Is the enemy covered in Ash?")
            .tooltip("Covered in Ash applies the following to the enemy:\n\t20% increased ^xB97123Fire ^7Damage taken\n\t20% less Movement Speed")
            .apply(|_, a| {
                a.player("CoveredInAshEffect", T::Base, 20.0, "Covered in Ash", []);
            }),
        check("conditionEnemyCoveredInFrost", "Is the enemy covered in Frost?")
            .tooltip("Covered in Frost applies the following to the enemy:\n\t20% increased ^x3F6DB3Cold ^7Damage taken\n\t50% less Critical Strike Chance")
            .apply(|_, a| {
                a.player("CoveredInFrostEffect", T::Base, 20.0, "Covered in Frost", []);
            }),
        check("conditionEnemyHasOpenWeakness", "Does enemy have Open Weakness?")
            .if_cond("EnemyHasOpenWeakness")
            .apply(|_, a| {
                a.player("Condition:EnemyHasOpenWeakness", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionOpenWeaknessEnemyPresence", "Enemy Open Weakness Presence?")
            .if_cond("OpenWeaknessEnemyPresence")
            .apply(|_, a| {
                a.player("Condition:OpenWeaknessEnemyPresence", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionEnemyOnConsecratedGround", "Is the enemy on Consecrated Ground?")
            .if_enemy_cond("OnConsecratedGround")
            .apply(|_, a| {
                a.enemy("Condition:OnConsecratedGround", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyHaveEnergyShield", "Does the enemy have ^x88FFFFEnergy Shield^7?")
            .if_enemy_cond("HaveEnergyShield")
            .apply(|_, a| {
                a.enemy("Condition:HaveEnergyShield", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyOnProfaneGround", "Is the enemy on Profane Ground?")
            .if_flag("Condition:CreateProfaneGround")
            .tooltip("Enemies on Profane Ground receive the following modifiers:\n\t10% increased Effect of Curses\n\t100% increased chance to be Critically Hit")
            .apply(|_, a| {
                a.enemy("Condition:OnProfaneGround", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
                a.enemy("CurseEffectOnSelf", T::Inc, 10.0, "Config", [tag!(Condition, var = "OnProfaneGround")]);
                a.enemy("SelfCritChance", T::Inc, 100.0, "Config", [tag!(Condition, var = "OnProfaneGround")]);
            }),
        count("multiplierEnemyAffectedByGraspingVines", "# of Grasping Vines affecting enemy:")
            .if_mult("GraspingVinesAffectingEnemy")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:GraspingVinesAffectingEnemy", T::Base, val, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyOnFungalGround", "Is the enemy on Fungal Ground?")
            .if_cond(["OnFungalGround", "CreateFungalGround"])
            .tooltip("Enemies on your Fungal Ground have -10% to all Resistances.")
            .apply(|_, a| {
                a.enemy("Condition:OnFungalGround", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyInChillingArea", "Is the enemy in a ^x3F6DB3Chilling ^7area?")
            .if_enemy_cond("InChillingArea")
            .apply(|_, a| {
                a.enemy("Condition:InChillingArea", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyInFrostGlobe", "Is the enemy in the Frost Shield area?")
            .if_enemy_cond("EnemyInFrostGlobe")
            .apply(|_, a| {
                a.enemy("Condition:EnemyInFrostGlobe", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("enemyConditionHitByFireDamage", "Enemy was Hit by ^xB97123Fire ^7Damage?")
            .if_flag("ElementalEquilibrium")
            .apply(|_, a| {
                a.enemy("Condition:HitByFireDamage", T::Flag, true, "Config", []);
            }),
        check("enemyConditionHitByColdDamage", "Enemy was Hit by ^x3F6DB3Cold ^7Damage?")
            .if_flag("ElementalEquilibrium")
            .apply(|_, a| {
                a.enemy("Condition:HitByColdDamage", T::Flag, true, "Config", []);
            }),
        check("enemyConditionHitByLightningDamage", "Enemy was Hit by ^xADAA47Light. ^7Damage?")
            .if_flag("ElementalEquilibrium")
            .apply(|_, a| {
                a.enemy("Condition:HitByLightningDamage", T::Flag, true, "Config", []);
            }),
        check("enemyInRFOrScorchingRay", "Is the enemy in RF or Scorching Ray:")
            .if_cond("InRFOrScorchingRay")
            .if_skill(["Righteous Fire", "Scorching Ray"])
            .transfigured()
            .apply(|_, a| {
                a.player("Condition:InRFOrScorchingRay", T::Flag, true, "Config", []);
            }),
        check("EEIgnoreHitDamage", "Ignore Skill Hit Damage?")
            .if_flag("ElementalEquilibrium")
            .tooltip("This option prevents EE from being reset by the hit damage of your main skill."),
        check("conditionBetweenYouAndLinkedTarget", "Is the enemy in your Link beams?")
            .if_enemy_cond("BetweenYouAndLinkedTarget")
            .tooltip("This option sets whether an enemy is between you and your linked target.")
            .apply(|_, a| {
                a.enemy("Condition:BetweenYouAndLinkedTarget", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionEnemyFireResZero", "Enemy hit you with ^xB97123Fire Damage^7?")
            .if_flag("Condition:HaveTrickstersSmile")
            .tooltip("This option sets whether or not the enemy has hit you with ^xB97123Fire Damage^7 in the last 4 seconds.")
            .apply(|_, a| {
                a.enemy("FireResist", T::Override, 0.0, "Config", [tag!(Condition, var = "Effective"), tag!(ActorCondition, actor = "enemy", var = "HaveTrickstersSmile")]);
            }),
        check("conditionEnemyColdResZero", "Enemy hit you with ^x3F6DB3Cold Damage^7?")
            .if_flag("Condition:HaveTrickstersSmile")
            .tooltip("This option sets whether or not the enemy has hit you with ^x3F6DB3Cold Damage^7 in the last 4 seconds.")
            .apply(|_, a| {
                a.enemy("ColdResist", T::Override, 0.0, "Config", [tag!(Condition, var = "Effective"), tag!(ActorCondition, actor = "enemy", var = "HaveTrickstersSmile")]);
            }),
        check("conditionEnemyLightningResZero", "Enemy hit you with ^xADAA47Light. Damage^7?")
            .if_flag("Condition:HaveTrickstersSmile")
            .tooltip("This option sets whether or not the enemy has hit you with ^xADAA47Lightning Damage^7 in the last 4 seconds.")
            .apply(|_, a| {
                a.enemy("LightningResist", T::Override, 0.0, "Config", [tag!(Condition, var = "Effective"), tag!(ActorCondition, actor = "enemy", var = "HaveTrickstersSmile")]);
            }),
    ]);
}
