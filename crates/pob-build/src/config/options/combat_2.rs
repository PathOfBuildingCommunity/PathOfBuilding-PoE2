//! Config options: When in combat (part 2 of 3).

use super::*;
use pob_core::ModType as T;
use pob_core::{SkillType, tag};

pub(super) fn rows(r: &mut Vec<ConfigOption>) {
    r.extend([
        check("conditionBlinded", "Are you Blinded?")
            .if_cond("Blinded")
            .apply(|_, a| {
                a.player("Condition:Blinded", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionBurning", "Are you ^xB97123Burning?")
            .if_cond("Burning")
            .apply(|_, a| {
                a.player("Condition:Burning", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionIgnited", "Are you ^xB97123Ignited?")
            .if_cond("Ignited")
            .imply_cond("Burning")
            .tooltip("This also implies that you are ^xB97123Burning.")
            .apply(|_, a| {
                a.player("Condition:Ignited", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionScorched", "Are you ^xB97123Scorched?")
            .if_cond("Scorched")
            .apply(|_, a| {
                a.player("Condition:Scorched", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionChilled", "Are you ^x3F6DB3Chilled?")
            .if_cond("Chilled")
            .apply(|_, a| {
                a.player("Condition:Chilled", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("conditionChilledEffect", "Effect of ^x3F6DB3Chill:")
            .if_option("conditionChilled")
            .apply(|v, a| {
                let val = v.num();
                a.player("ChillVal", T::Override, val, "Chill", [tag!(Condition, var = "Chilled")]);
            }),
        check("conditionSelfChill", "Did you ^x3F6DB3Chill ^7yourself?")
            .if_option("conditionChilled")
            .apply(|_, a| {
                a.player("Condition:ChilledSelf", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionFrozen", "Are you ^x3F6DB3Frozen?")
            .if_cond("Frozen")
            .apply(|_, a| {
                a.player("Condition:Frozen", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionBrittle", "Are you ^x3F6DB3Brittle?")
            .if_cond("Brittle")
            .apply(|_, a| {
                a.player("Condition:Brittle", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionShocked", "Are you ^xADAA47Shocked?")
            .if_cond("Shocked")
            .apply(|_, a| {
                a.player("Condition:Shocked", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("DamageTaken", T::Inc, 15.0, "Shock", [tag!(Condition, var = "Shocked")]);
            }),
        check("conditionSapped", "Are you ^xADAA47Sapped?")
            .if_cond("Sapped")
            .apply(|_, a| {
                a.player("Condition:Sapped", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionBleeding", "Are you Bleeding?")
            .if_cond("Bleeding")
            .apply(|_, a| {
                a.player("Condition:Bleeding", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionPoisoned", "Are you Poisoned?")
            .if_cond("Poisoned")
            .apply(|_, a| {
                a.player("Condition:Poisoned", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionCanBeCurseImmune", "Are you Immune to Curses?")
            .if_flag("Condition:CanBeCurseImmune")
            .apply(|_, a| {
                a.player("AvoidCurse", T::Base, 100.0, "Config", [tag!(Condition, var = "Combat"), tag!(GlobalEffect, effectType = "Global", unscalable = true)]);
            }),
        count("multiplierPoisonOnSelf", "# of Poison on You:")
            .if_mult("PoisonStacks")
            .imply_cond("Poisoned")
            .tooltip("This also implies that you are Poisoned.")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:PoisonStacks", T::Base, val, "Config", [tag!(Condition, var = "Effective")]);
            }),
        count0("multiplierWitheredStackCountSelf", "# of Withered Stacks on you:")
            .if_flag("Condition:CanBeWithered")
            .tooltip("Withered applies 5% increased Damage over Time taken per stack to you, up to 10 stacks.")
            .placeholder(10.0)
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:WitheredStack", T::Base, val.clamp(0.0, 10.0), "Config", [tag!(Condition, var = "Effective")]);
            }),
        count("multiplierNearbyEnemies", "# of nearby Enemies:")
            .if_mult("NearbyEnemies")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:NearbyEnemies", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:OnlyOneNearbyEnemy", T::Flag, val == 1.0, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count0("multiplierNearbyRareOrUniqueEnemies", "# of nearby Rare or Unique Enemies:")
            .if_mult("NearbyRareOrUniqueEnemies")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:NearbyRareOrUniqueEnemies", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Multiplier:NearbyEnemies", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:AtMostOneNearbyRareOrUniqueEnemy", T::Flag, val <= 1.0, "Config", [tag!(Condition, var = "Combat")]);
                a.enemy("Condition:NearbyRareOrUniqueEnemy", T::Flag, val >= 1.0, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionSurrounded", "Are you surrounded?")
            .if_cond("Surrounded")
            .tooltip("You are surrounded if there are at least 5 Enemies within 3 metres of you")
            .apply(|_, a| {
                a.player("Condition:Surrounded", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionHitRecently", "Have you Hit Recently?")
            .if_cond("HitRecently")
            .tooltip("You will automatically be considered to have Hit Recently if your main skill Hits and is self-cast,\nbut you can use this option to force it if necessary.")
            .apply(|_, a| {
                a.player("Condition:HitRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionHitSpellRecently", "Have you Hit with a Spell Recently?")
            .if_cond("HitSpellRecently")
            .imply_cond("HitRecently")
            .tooltip("This also implies that you have Hit Recently.")
            .apply(|_, a| {
                a.player("Condition:HitSpellRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:HitRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionHitMeleeRecently", "Have you Melee Hit Recently?")
            .if_cond("HitMeleeRecently")
            .imply_cond("HitRecently")
            .tooltip("This also implies that you have Hit Recently.")
            .apply(|_, a| {
                a.player("Condition:HitMeleeRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:HitRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionHitProjectileRecently", "Have you Hit with a Proj. Att. Recently?")
            .if_cond("HitProjectileRecently")
            .imply_cond("HitRecently")
            .tooltip("This also implies that you have Hit Recently.")
            .apply(|_, a| {
                a.player("Condition:HitProjectileRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:HitRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionCritRecently", "Have you Crit Recently?")
            .if_cond("CritRecently")
            .imply_cond_list(["SkillCritRecently", "CritInPast8Sec"])
            .tooltip("This also implies that your Skills have Crit Recently.")
            .apply(|_, a| {
                a.player("Condition:CritRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:SkillCritRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:CritInPast8Sec", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionCritInPast8Sec", "Have you Crit in the past 8s?")
            .if_cond("CritInPast8Sec")
            .apply(|_, a| {
                a.player("Condition:CritInPast8Sec", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionSkillCritRecently", "Have your Skills Crit Recently?")
            .if_cond("SkillCritRecently")
            .imply_cond("CritInPast8Sec")
            .apply(|_, a| {
                a.player("Condition:SkillCritRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:CritInPast8Sec", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionCritWithHeraldSkillRecently", "Have your Herald Skills Crit Recently?")
            .if_cond("CritWithHeraldSkillRecently")
            .imply_cond_list(["SkillCritRecently", "CritInPast8Sec"])
            .tooltip("This also implies that your Skills have Crit Recently.")
            .apply(|_, a| {
                a.player("Condition:CritWithHeraldSkillRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:SkillCritRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:CritInPast8Sec", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionNonCritRecently", "Have you dealt a Non-Crit Recently?")
            .if_cond("NonCritRecently")
            .apply(|_, a| {
                a.player("Condition:NonCritRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("LostNonVaalBuffRecently", "Lost a Non-Vaal Guard Skill buff recently?")
            .if_cond("LostNonVaalBuffRecently")
            .apply(|_, a| {
                a.player("Condition:LostNonVaalBuffRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionChannelling", "Are you Channelling?")
            .if_cond("Channelling")
            .tooltip("You will automatically be considered to be Channeling if your main skill is a channelled skill,\nbut you can use this option to force it if necessary.")
            .apply(|_, a| {
                a.player("Condition:Channelling", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierChannelling", "Channeling for # seconds:")
            .if_mult("ChannellingTime")
            .imply_cond("Channelling")
            .tooltip("This also implies that you are channelling")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:ChannellingTime", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:Channelling", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionHitRecentlyWithWeapon", "Have you Hit Recently with Your Weapon?")
            .if_cond("HitRecentlyWithWeapon")
            .tooltip("This also implies that you have Hit Recently.")
            .apply(|_, a| {
                a.player("Condition:HitRecentlyWithWeapon", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionKilledRecently", "Have you Killed Recently?")
            .if_cond("KilledRecently")
            .apply(|_, a| {
                a.player("Condition:KilledRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierKilledRecently", "# of Enemies Killed Recently:")
            .if_mult("EnemyKilledRecently")
            .imply_cond("KilledRecently")
            .tooltip("This also implies that you have Killed Recently.")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:EnemyKilledRecently", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:KilledRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionKilledLast3Seconds", "Have you Killed in the last 3 Seconds?")
            .if_cond("KilledLast3Seconds")
            .imply_cond("KilledRecently")
            .tooltip("This also implies that you have Killed Recently.")
            .apply(|_, a| {
                a.player("Condition:KilledLast3Seconds", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionKilledPoisonedLast2Seconds", "Killed a poisoned enemy in the last 2 Seconds?")
            .if_cond("KilledPoisonedLast2Seconds")
            .imply_cond("KilledRecently")
            .tooltip("This also implies that you have Killed Recently.")
            .apply(|_, a| {
                a.player("Condition:KilledPoisonedLast2Seconds", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionKilledShockedLast3Seconds", "Killed a ^xADAA47Shocked ^7enemy in the last 3 Seconds?")
            .if_cond("KilledShockedLast3Seconds")
            .imply_cond_list(["KilledRecently", "KilledLast3Seconds"])
            .tooltip("This also implies that you have Killed Recently.")
            .apply(|_, a| {
                a.player("Condition:KilledShockedLast3Seconds", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionKilledTauntedEnemyRecently", "Killed a taunted enemy recently?")
            .if_cond("KilledTauntedEnemyRecently")
            .imply_cond_list(["KilledRecently", "TauntedEnemyRecently"])
            .tooltip("This also implies that you have killed and taunted recently.")
            .apply(|_, a| {
                a.player("Condition:KilledTauntedEnemyRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionTotemsNotSummonedInPastTwoSeconds", "No summoned Totems in the past 2 seconds?")
            .if_cond("NoSummonedTotemsInPastTwoSeconds")
            .apply(|_, a| {
                a.player("Condition:NoSummonedTotemsInPastTwoSeconds", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionTotemsKilledRecently", "Have your Totems Killed Recently?")
            .if_cond("TotemsKilledRecently")
            .apply(|_, a| {
                a.player("Condition:TotemsKilledRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionTotemsHitRecently", "Have your Totems Hit Recently?")
            .if_cond("HitRecently")
            .apply(|_, a| {
                a.player("Condition:TotemsHitRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionTotemsHitSpellRecently", "Have your Totems Hit with a Spell Recently?")
            .if_cond("TotemsHitSpellRecently")
            .imply_cond("TotemsHitRecently")
            .tooltip("This also implies that you Totems have Hit Recently.")
            .apply(|_, a| {
                a.player("Condition:TotemsHitSpellRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:TotemsHitRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionUsedBrandRecently", "Have you used a Brand Skill recently?")
            .if_cond("UsedBrandRecently")
            .apply(|_, a| {
                a.player("Condition:UsedBrandRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierTotemsKilledRecently", "# of Enemies Killed by Totems Recently:")
            .if_mult("EnemyKilledByTotemsRecently")
            .imply_cond("TotemsKilledRecently")
            .tooltip("This also implies that your Totems have Killed Recently.")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:EnemyKilledByTotemsRecently", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:TotemsKilledRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionMinionsKilledRecently", "Have your Minions Killed Recently?")
            .if_cond("MinionsKilledRecently")
            .apply(|_, a| {
                a.player("Condition:MinionsKilledRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionMinionsDiedRecently", "Has a Minion Died Recently?")
            .if_cond("MinionsDiedRecently")
            .apply(|_, a| {
                a.player("Condition:MinionsDiedRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierMinionsKilledRecently", "# of Enemies Killed by Minions Recently:")
            .if_mult("EnemyKilledByMinionsRecently")
            .imply_cond("MinionsKilledRecently")
            .tooltip("This also implies that your Minions have Killed Recently.")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:EnemyKilledByMinionsRecently", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:MinionsKilledRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionKilledAffectedByDoT", "Killed enemy affected by your DoT Recently?")
            .if_cond("KilledAffectedByDotRecently")
            .apply(|_, a| {
                a.player("Condition:KilledAffectedByDotRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierShockedEnemyKilledRecently", "# of ^xADAA47Shocked ^7Enemies Killed Recently:")
            .if_mult("ShockedEnemyKilledRecently")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:ShockedEnemyKilledRecently", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierShockedNonShockedEnemyRecently", "# of Non-^xADAA47Shocked ^7Enemies ^xADAA47Shocked ^7 Recently:")
            .if_mult("ShockedNonShockedEnemyRecently")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:ShockedNonShockedEnemyRecently", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionFrozenEnemyRecently", "Have you ^x3F6DB3Frozen ^7an enemy Recently?")
            .if_cond("FrozenEnemyRecently")
            .apply(|_, a| {
                a.player("Condition:FrozenEnemyRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionChilledEnemyRecently", "Have you ^x3F6DB3Chilled ^7an enemy Recently?")
            .if_cond("ChilledEnemyRecently")
            .apply(|_, a| {
                a.player("Condition:ChilledEnemyRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionShatteredEnemyRecently", "Have you ^x3F6DB3Shattered ^7an enemy Recently?")
            .if_cond("ShatteredEnemyRecently")
            .apply(|_, a| {
                a.player("Condition:ShatteredEnemyRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionIgnitedEnemyRecently", "Have you ^xB97123Ignited ^7an enemy Recently?")
            .if_cond("IgnitedEnemyRecently")
            .apply(|_, a| {
                a.player("Condition:IgnitedEnemyRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierIgniteAppliedRecently", "# of ^xB97123Ignites ^7applied Recently:")
            .if_mult("IgniteAppliedRecently")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:IgniteAppliedRecently", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionShockedEnemyRecently", "Have you ^xADAA47Shocked ^7an enemy Recently?")
            .if_cond("ShockedEnemyRecently")
            .apply(|_, a| {
                a.player("Condition:ShockedEnemyRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionStunnedEnemyRecently", "Have you Stunned an enemy Recently?")
            .if_cond("StunnedEnemyRecently")
            .apply(|_, a| {
                a.player("Condition:StunnedEnemyRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionPinnedEnemyRecently", "Have you Pinned an enemy Recently?")
            .if_cond("PinnedEnemyRecently")
            .apply(|_, a| {
                a.player("Condition:PinnedEnemyRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierPoisonAppliedRecently", "# of Poisons applied Recently:")
            .if_mult("PoisonAppliedRecently")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:PoisonAppliedRecently", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierLifeSpentRecently", "# of ^xE05030Life ^7spent Recently:")
            .if_mult("LifeSpentRecently")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:LifeSpentRecently", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierLifeSpentPast8s", "# of ^xE05030Life ^7spent in past 8s:")
            .if_mult("LifeSpentPast8s")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:LifeSpentPast8s", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierManaSpentRecently", "# of ^x7070FFMana ^7spent Recently:")
            .if_mult("ManaSpentRecently")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:ManaSpentRecently", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionStunnedRecently", "Have you been Stunned Recently?")
            .if_cond("StunnedRecently")
            .imply_cond("BeenHitRecently")
            .apply(|_, a| {
                a.player("Condition:StunnedRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:BeenHitRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierStunnedRecently", "# of times Stunned Recently:")
            .if_option("conditionStunnedRecently")
            .placeholder(1.0)
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:StunnedRecently", T::Base, f64::min(val, 100.0), "Config", [tag!(Condition, var = "Combat"), tag!(Condition, var = "StunnedRecently")]);
            }),
        check("conditionShapeshifted", "Currently Shapeshifted?")
            .apply(|_, a| {
                a.player("Condition:Shapeshifted", T::Flag, true, "Config", []);
            }),
        check("conditionShapeshiftToAnimal", "Shapeshifted to animal recently?")
            .if_skill_type(&[SkillType::Bear, SkillType::Wolf, SkillType::Wyvern])
            .apply(|_, a| {
                a.player("Condition:ShapeshiftToAnimal", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionShapeshiftToHuman", "Shapeshifted to human recently?")
            .if_skill_type(&[SkillType::Shapeshift])
            .apply(|_, a| {
                a.player("Condition:ShapeshiftToHuman", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionInfusionConsumedRecently", "Infusion consumed recently?")
            .apply(|_, a| {
                a.player("Condition:InfusionConsumedRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionInDodgeRoll", "Are you in dodge roll?")
            .if_cond("InDodgeRoll")
            .apply(|_, a| {
                a.player("Condition:InDodgeRoll", T::Flag, true, "Config", [tag!(Condition, var = "Combat"), tag!(Condition, var = "CannotDodgeRoll", neg = true)]);
            }),
        check("conditionBeenHitRecently", "Have you been Hit Recently?")
            .if_cond("BeenHitRecently")
            .apply(|_, a| {
                a.player("Condition:BeenHitRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierBeenHitRecently", "# of times you have been Hit Recently:")
            .if_mult("BeenHitRecently")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:BeenHitRecently", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:BeenHitRecently", T::Flag, 1.0 <= val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionBeenHitByAttackRecently", "Have you been Hit by an Attack Recently?")
            .if_cond("BeenHitByAttackRecently")
            .apply(|_, a| {
                a.player("Condition:BeenHitByAttackRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionBeenCritRecently", "Have you been Crit Recently?")
            .if_cond("BeenCritRecently")
            .apply(|_, a| {
                a.player("Condition:BeenCritRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionConsumed12SteelShardsRecently", "Consumed 12 Steel Shards Recently?")
            .if_cond("Consumed12SteelShardsRecently")
            .apply(|_, a| {
                a.player("Condition:Consumed12SteelShardsRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionGainedPowerChargeRecently", "Gained a Power Charge Recently?")
            .if_cond("GainedPowerChargeRecently")
            .apply(|_, a| {
                a.player("Condition:GainedPowerChargeRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionGainedFrenzyChargeRecently", "Gained a Frenzy Charge Recently?")
            .if_cond("GainedFrenzyChargeRecently")
            .apply(|_, a| {
                a.player("Condition:GainedFrenzyChargeRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionBeenSavageHitRecently", "Have you taken a Savage Hit Recently?")
            .if_cond("BeenSavageHitRecently")
            .imply_cond("BeenHitRecently")
            .tooltip("This also implies that you have been Hit Recently.")
            .apply(|_, a| {
                a.player("Condition:BeenSavageHitRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:BeenHitRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionHitByFireDamageRecently", "Have you been hit by ^xB97123Fire ^7Recently?")
            .if_cond("HitByFireDamageRecently")
            .imply_cond("BeenHitRecently")
            .tooltip("This also implies that you have been Hit Recently.")
            .apply(|_, a| {
                a.player("Condition:HitByFireDamageRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:BeenHitRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionHitByColdDamageRecently", "Have you been hit by ^x3F6DB3Cold ^7Recently?")
            .if_cond("HitByColdDamageRecently")
            .imply_cond("BeenHitRecently")
            .tooltip("This also implies that you have been Hit Recently.")
            .apply(|_, a| {
                a.player("Condition:HitByColdDamageRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:BeenHitRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionHitByLightningDamageRecently", "Have you been hit by ^xADAA47Light. ^7Recently?")
            .if_cond("HitByLightningDamageRecently")
            .imply_cond("BeenHitRecently")
            .tooltip("This also implies that you have been Hit Recently.")
            .apply(|_, a| {
                a.player("Condition:HitByLightningDamageRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:BeenHitRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionHitBySpellDamageRecently", "Have you taken Spell Damage Recently?")
            .if_cond("HitBySpellDamageRecently")
            .imply_cond("BeenHitRecently")
            .tooltip("This also implies that you have been Hit Recently.")
            .apply(|_, a| {
                a.player("Condition:HitBySpellDamageRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:BeenHitRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
    ]);
}
