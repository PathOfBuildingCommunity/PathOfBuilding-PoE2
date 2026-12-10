//! Config options: When in combat (part 3 of 3).

use super::*;
use pob_core::ModType as T;
use pob_core::{SkillType, tag};

pub(super) fn rows(r: &mut Vec<ConfigOption>) {
    r.extend([
        check("conditionTakenFireDamageFromEnemyHitRecently", "Taken ^xB97123Fire ^7Damage from enemy Hit Recently?")
            .if_cond("TakenFireDamageFromEnemyHitRecently")
            .imply_cond("BeenHitRecently")
            .tooltip("This also implies that you have been Hit Recently.")
            .apply(|_, a| {
                a.player("Condition:TakenFireDamageFromEnemyHitRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:BeenHitRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionBlockedRecently", "Have you Blocked Recently?")
            .if_cond("BlockedRecently")
            .apply(|_, a| {
                a.player("Condition:BlockedRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionActiveBlockedRecently", "Have you Active Blocked Recently?")
            .if_cond("ActiveBlockedRecently")
            .apply(|_, a| {
                a.player("Condition:ActiveBlockedRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionBlockedAttackRecently", "Have you Blocked an Attack Recently?")
            .if_cond("BlockedAttackRecently")
            .imply_cond("BlockedRecently")
            .tooltip("This also implies that you have Blocked Recently.")
            .apply(|_, a| {
                a.player("Condition:BlockedAttackRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:BlockedRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionBlockedSpellRecently", "Have you Blocked a Spell Recently?")
            .if_cond("BlockedSpellRecently")
            .imply_cond("BlockedRecently")
            .tooltip("This also implies that you have Blocked Recently.")
            .apply(|_, a| {
                a.player("Condition:BlockedSpellRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:BlockedRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionParriedRecently", "Have you Parried Recently?")
            .if_cond("ParriedRecently")
            .apply(|_, a| {
                a.player("Condition:ParriedRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:BlockedRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionDodgeRolledRecently", "Have you Dodge Rolled Recently?")
            .if_cond("DodgeRolledRecently")
            .apply(|_, a| {
                a.player("Condition:DodgeRolledRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionEnergyShieldRechargeRecently", "^x88FFFFEnergy Shield ^7Recharge started Recently?")
            .if_cond("EnergyShieldRechargeRecently")
            .apply(|_, a| {
                a.player("Condition:EnergyShieldRechargeRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionEnergyShieldRechargePastTwoSec", "^x88FFFFES ^7Recharge started past 2 seconds?")
            .if_cond("EnergyShieldRechargePastTwoSec")
            .apply(|_, a| {
                a.player("Condition:EnergyShieldRechargePastTwoSec", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionStoppedTakingDamageOverTimeRecently", "Have you stopped taking DoT recently?")
            .if_cond("StoppedTakingDamageOverTimeRecently")
            .apply(|_, a| {
                a.player("Condition:StoppedTakingDamageOverTimeRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionConvergence", "Do you have Convergence?")
            .if_flag("Condition:CanGainConvergence")
            .apply(|_, a| {
                a.player("Condition:Convergence", T::Flag, true, "Config", [tag!(Condition, var = "Combat"), tag!(Condition, var = "CanGainConvergence")]);
            }),
        list("buffPendulum", "Is Pendulum of Destruction active?", vec![ch(0.0, "None"), ch("AREA", "Area of Effect"), ch("DAMAGE", "Elemental Damage")])
            .if_cond("PendulumOfDestructionAreaOfEffect")
            .apply(|v, a| {
                let val = v;
                if *val == "AREA" {
                    a.player("Condition:PendulumOfDestructionAreaOfEffect", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                } else if *val == "DAMAGE" {
                    a.player("Condition:PendulumOfDestructionElementalDamage", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                }
            }),
        list("buffConflux", "Conflux Buff:", vec![ch(0.0, "None"), ch("CHILLING", "^x3F6DB3Chilling"), ch("SHOCKING", "^xADAA47Shocking"), ch("IGNITING", "^xB97123Igniting"), ch("ALL", "^x3F6DB3Chill ^7+ ^xADAA47Shock ^7+ ^xB97123Ignite")])
            .if_cond("ChillingConflux")
            .apply(|v, a| {
                let val = v;
                if *val == "CHILLING" || *val == "ALL" {
                    a.player("Condition:ChillingConflux", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                }
                if *val == "SHOCKING" || *val == "ALL" {
                    a.player("Condition:ShockingConflux", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                }
                if *val == "IGNITING" || *val == "ALL" {
                    a.player("Condition:IgnitingConflux", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                }
            }),
        list("highestDamageType", "Highest damage type Override:", vec![ch("NONE", "Default"), ch("Physical", "Physical"), ch("Lightning", "Lightning"), ch("Cold", "Cold"), ch("Fire", "Fire"), ch("Chaos", "Chaos")])
            .if_flag("ChecksHighestDamage")
            .tooltip("Determines whether modifiers that depend on the highest damage type apply.")
            .apply(|v, a| {
                let val = v.str();
                if val != "NONE" {
                    a.player(&format!("Condition:{}IsHighestDamageType", val), T::Flag, true, "Config", []);
                    a.player("IsHighestDamageTypeOVERRIDE", T::Flag, true, "Config", []);
                }
            }),
        list("buffHeartstopper", "Heartstopper Mode:", vec![ch(0.0, "None"), ch("AVERAGE", "Average"), ch("HIT", "Hit"), ch("DOT", "Damage over Time")])
            .if_cond("HeartstopperHIT")
            .apply(|v, a| {
                let val = v;
                if *val == "HIT" {
                    a.player("Condition:HeartstopperHIT", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                } else if *val == "DOT" {
                    a.player("Condition:HeartstopperDOT", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                } else if *val == "AVERAGE" {
                    a.player("Condition:HeartstopperAVERAGE", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                }
            }),
        check("buffBastionOfHope", "Is Bastion of Hope active?")
            .if_cond("BastionOfHopeActive")
            .apply(|_, a| {
                a.player("Condition:BastionOfHopeActive", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("buffNgamahuFlamesAdvance", "Is Magmatic Strikes active?")
            .if_cond("NgamahuFlamesAdvance")
            .apply(|_, a| {
                a.player("Condition:NgamahuFlamesAdvance", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("buffHerEmbrace", "Are you in Her Embrace?")
            .if_cond("HerEmbrace")
            .tooltip("This option is specific to Oni-Goroshi.")
            .apply(|_, a| {
                a.player("HerEmbrace", T::Flag, true, "Config", [tag!(Condition, var = "Combat"), tag!(Condition, var = "CanGainHerEmbrace")]);
            }),
        check("conditionChampionIntimidate", "Is Champion's Intimidate active?")
            .if_enemy_cond("ChampionIntimidate")
            .default_state(true)
            .apply(|_, a| {
                a.enemy("Condition:ChampionIntimidate", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionUsedSkillRecently", "Have you used a Skill Recently?")
            .if_cond("UsedSkillRecently")
            .apply(|_, a| {
                a.player("Condition:UsedSkillRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierSkillUsedRecently", "# of Skills Used Recently:")
            .if_mult("SkillUsedRecently")
            .imply_cond("UsedSkillRecently")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:SkillUsedRecently", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:UsedSkillRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionAttackedRecently", "Have you Attacked Recently?")
            .if_cond("AttackedRecently")
            .imply_cond("UsedSkillRecently")
            .tooltip("This also implies that you have used a Skill Recently.\nYou will automatically be considered to have Attacked Recently if your main skill is an attack,\nbut you can use this option to force it if necessary.")
            .apply(|_, a| {
                a.player("Condition:AttackedRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:UsedSkillRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionCastSpellRecently", "Have you Cast a Spell Recently?")
            .if_cond("CastSpellRecently")
            .imply_cond("UsedSkillRecently")
            .tooltip("This also implies that you have used a Skill Recently.\nYou will automatically be considered to have Cast a Spell Recently if your main skill is a spell,\nbut you can use this option to force it if necessary.")
            .apply(|_, a| {
                a.player("Condition:CastSpellRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:UsedSkillRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierNonInstantSpellCastRecently", "# of Non-Instant Spells Cast Recently:")
            .if_mult("NonInstantSpellCastRecently")
            .imply_cond("CastSpellRecently")
            .tooltip("Only the number of different spells you cast count")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:NonInstantSpellCastRecently", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierAppliedAilmentsRecently", "# of Recently Applied Ailments:")
            .if_mult("AppliedAilmentsRecently")
            .tooltip("Number of recently applied ailments")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:AppliedAilmentsRecently", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionLinkedRecently", "Have you Linked recently?")
            .if_cond("LinkedRecently")
            .apply(|_, a| {
                a.player("Condition:LinkedRecently", T::Flag, true, "Config", []);
            }),
        check("conditionStunnedWhileCastingRecently", "Stunned while Casting Recently?")
            .if_cond("StunnedWhileCastingRecently")
            .apply(|_, a| {
                a.player("Condition:StunnedWhileCastingRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionCastLast1Seconds", "Have you Cast a Spell in the last second?")
            .if_cond("CastLast1Seconds")
            .imply_cond("CastSpellRecently")
            .apply(|_, a| {
                a.player("Condition:CastLast1Seconds", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierCastLast8Seconds", "How many spells cast in the last 8 seconds?")
            .if_mult("CastLast8Seconds")
            .tooltip("Only non-instant spells you cast count")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:CastLast8Seconds", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionSuppressedRecently", "Have you Suppressed Recently?")
            .if_cond("SuppressedRecently")
            .apply(|_, a| {
                a.player("Condition:SuppressedRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierHitsSuppressedRecently", "# of Hits Suppressed Recently:")
            .if_mult("HitsSuppressedRecently")
            .imply_cond("SuppressedRecently")
            .tooltip("This also implies that you have Suppressed Recently.")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:HitsSuppressedRecently", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:SuppressedRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionUsedFireSkillRecently", "Have you used a ^xB97123Fire ^7Skill Recently?")
            .if_cond("UsedFireSkillRecently")
            .imply_cond("UsedSkillRecently")
            .tooltip("This also implies that you have used a Skill Recently.")
            .apply(|_, a| {
                a.player("Condition:UsedFireSkillRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:UsedSkillRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionUsedColdSkillRecently", "Have you used a ^x3F6DB3Cold ^7Skill Recently?")
            .if_cond("UsedColdSkillRecently")
            .imply_cond("UsedSkillRecently")
            .tooltip("This also implies that you have used a Skill Recently.")
            .apply(|_, a| {
                a.player("Condition:UsedColdSkillRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:UsedSkillRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionUsedMinionSkillRecently", "Have you used a Minion Skill Recently?")
            .if_cond("UsedMinionSkillRecently")
            .imply_cond("UsedSkillRecently")
            .tooltip("This also implies that you have used a Skill Recently.\nYou will automatically be considered to have used a Minion skill Recently if your main skill is a Minion skill,\nbut you can use this option to force it if necessary.")
            .apply(|_, a| {
                a.player("Condition:UsedMinionSkillRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:UsedSkillRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionUsedTravelSkillRecently", "Have you used a Travel Skill Recently?")
            .if_cond("UsedTravelSkillRecently")
            .imply_cond("UsedSkillRecently")
            .tooltip("This also implies that you have used a Skill Recently..")
            .apply(|_, a| {
                a.player("Condition:UsedTravelSkillRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:UsedMovementSkillRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:UsedSkillRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionUsedDashRecently", "Have you cast Dash Recently?")
            .if_cond("CastDashRecently")
            .imply_cond_list(["UsedTravelSkillRecently", "UsedMovementSkillRecently", "UsedSkillRecently"])
            .tooltip("This also implies that you have used a Skill Recently..")
            .apply(|_, a| {
                a.player("Condition:CastDashRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:UsedTravelSkillRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:UsedMovementSkillRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:UsedSkillRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionUsedMovementSkillRecently", "Have you used a Movement Skill Recently?")
            .if_cond("UsedMovementSkillRecently")
            .imply_cond("UsedSkillRecently")
            .tooltip("This also implies that you have used a Skill Recently.\nYou will automatically be considered to have used a Movement skill Recently if your main skill is a movement skill,\nbut you can use this option to force it if necessary.")
            .apply(|_, a| {
                a.player("Condition:UsedMovementSkillRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:UsedSkillRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionUsedVaalSkillRecently", "Have you used a Vaal Skill Recently?")
            .if_cond("UsedVaalSkillRecently")
            .imply_cond("UsedSkillRecently")
            .tooltip("This also implies that you have used a Skill Recently.\nYou will automatically be considered to have used a Vaal skill Recently if your main skill is a Vaal skill,\nbut you can use this option to force it if necessary.")
            .apply(|_, a| {
                a.player("Condition:UsedVaalSkillRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:UsedSkillRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionSoulGainPrevention", "Do you have Soul Gain Prevention?")
            .if_cond("SoulGainPrevention")
            .apply(|_, a| {
                a.player("Condition:SoulGainPrevention", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionUsedWarcryRecently", "Have you used a Warcry Recently?")
            .if_flag("warcry")
            .imply_cond_list(["UsedWarcryInPast8Seconds", "UsedSkillRecently"])
            .tooltip("This also implies that you have used a Skill Recently.")
            .apply(|_, a| {
                a.player("Condition:UsedWarcryRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:UsedWarcryInPast8Seconds", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:UsedSkillRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierWarcryUsedRecently", "# of Warcries Used Recently:")
            .placeholder(1.0)
            .if_option("conditionUsedWarcryRecently")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:WarcryUsedRecently", T::Base, f64::min(val, 100.0), "Config", [tag!(Condition, var = "Combat"), tag!(Condition, var = "UsedWarcryRecently")]);
            }),
        check("conditionUsedWarcryInPast8Seconds", "Used a Warcry in the past 8 seconds?")
            .if_cond("UsedWarcryInPast8Seconds")
            .apply(|_, a| {
                a.player("Condition:UsedWarcryInPast8Seconds", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierAffectedByWarcryBuffDuration", "# of seconds Affected by a Warcry Buff:")
            .if_mult("AffectedByWarcryBuffDuration")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:AffectedByWarcryBuffDuration", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("DetonatedMinesRecently", "Have you Detonated a Mine Recently")
            .if_cond("DetonatedMinesRecently")
            .apply(|_, a| {
                a.player("Condition:DetonatedMinesRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierMineDetonatedRecently", "# of Mines Detonated Recently:")
            .if_mult("MineDetonatedRecently")
            .imply_cond("DetonatedMinesRecently")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:MineDetonatedRecently", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("minesPerThrow", "# of Mines per throw:")
            .if_flag("mine")
            .tooltip("This will override the number of Mines per throw")
            .apply(|v, a| {
                let val = v.num();
                a.player("MineThrowCount", T::Override, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("TriggeredTrapsRecently", "Have you Triggered a Trap Recently?")
            .if_cond("TriggeredTrapsRecently")
            .apply(|_, a| {
                a.player("Condition:TriggeredTrapsRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierTrapTriggeredRecently", "# of Traps Triggered Recently:")
            .if_mult("TrapTriggeredRecently")
            .imply_cond("TriggeredTrapRecently")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:TrapTriggeredRecently", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionThrownTrapOrMineRecently", "Have you thrown a Trap or Mine Recently?")
            .if_cond("TrapOrMineThrownRecently")
            .apply(|_, a| {
                a.player("Condition:TrapOrMineThrownRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("trapsPerThrow", "# of Traps per throw:")
            .if_flag("trap")
            .tooltip("This will override the number of Traps per throw")
            .apply(|v, a| {
                let val = v.num();
                a.player("TrapThrowCount", T::Override, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionTriggeredSkillRecently", "Have you Triggered a skill Recently?")
            .if_skill_type(&[SkillType::Triggered])
            .apply(|_, a| {
                a.player("Condition:TriggeredSkillRecently", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionCursedEnemyRecently", "Have you Cursed an enemy Recently?")
            .if_cond("CursedEnemyRecently")
            .apply(|_, a| {
                a.player("Condition:CursedEnemyRecently", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionCastMarkRecently", "Have you used a Mark Recently?")
            .if_cond("CastMarkRecently")
            .apply(|_, a| {
                a.player("Condition:CastMarkRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionSpawnedCorpseRecently", "Spawned a corpse Recently?")
            .if_cond("SpawnedCorpseRecently")
            .apply(|_, a| {
                a.player("Condition:SpawnedCorpseRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionConsumedCorpseRecently", "Consumed a corpse Recently?")
            .if_cond("ConsumedCorpseRecently")
            .apply(|_, a| {
                a.player("Condition:ConsumedCorpseRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionConsumedCorpseInPast2Sec", "Consumed a corpse in the past 2s?")
            .if_cond("ConsumedCorpseInPast2Sec")
            .imply_cond("ConsumedCorpseRecently")
            .tooltip("This also implies you have 'Consumed a corpse Recently'")
            .apply(|_, a| {
                a.player("Condition:ConsumedCorpseInPast2Sec", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierCorpseConsumedRecently", "# of Corpses Consumed Recently:")
            .if_mult("CorpseConsumedRecently")
            .imply_cond("ConsumedCorpseRecently")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:CorpseConsumedRecently", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:ConsumedCorpseRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionRavenousCorpseConsumed", "Has Ravenous consumed a corpse?")
            .if_skill("Ravenous")
            .imply_cond("ConsumedCorpseRecently")
            .tooltip("Corpse must be the same type as the monster you're fighting.\nThis also implies you have 'Consumed a corpse Recently'")
            .apply(|_, a| {
                a.player("Condition:RavenousCorpseConsumed", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionTauntedEnemyRecently", "Taunted an enemy Recently?")
            .if_cond("TauntedEnemyRecently")
            .apply(|_, a| {
                a.player("Condition:TauntedEnemyRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionReloadedRecently", "Have you Reloaded Recently?")
            .if_skill_type(&[SkillType::CrossbowAmmoSkill])
            .apply(|_, a| {
                a.player("Condition:ReloadedRecently", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionLostEnduranceChargeInPast8Sec", "Lost an Endurance Charge in the past 8s?")
            .if_cond("LostEnduranceChargeInPast8Sec")
            .apply(|_, a| {
                a.player("Condition:LostEnduranceChargeInPast8Sec", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierEnduranceChargesLostRecently", "# of Endurance Charges lost Recently:")
            .if_mult("EnduranceChargesLostRecently")
            .imply_cond("LostEnduranceChargeInPast8Sec")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:EnduranceChargesLostRecently", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:LostEnduranceChargeInPast8Sec", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionBlockedHitFromUniqueEnemyInPast10Sec", "Blocked a Hit from a Unique enemy in the past 10s?")
            .if_cond("BlockedHitFromUniqueEnemyInPast10Sec")
            .apply(|_, a| {
                a.player("Condition:BlockedHitFromUniqueEnemyInPast10Sec", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionKilledUniqueEnemy", "Killed a Rare or Unique enemy Recently?")
            .if_cond("KilledUniqueEnemy")
            .apply(|_, a| {
                a.player("Condition:KilledUniqueEnemy", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierBlockedPast10Sec", "Number of times you've Blocked in the past 10s")
            .if_mult("BlockedPast10Sec")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:BlockedPast10Sec", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionImpaledRecently", "Impaled an enemy recently?")
            .if_cond("ImpaledRecently")
            .apply(|_, a| {
                a.player("Condition:ImpaledRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count0("multiplierImpalesOnEnemy", "# of Impales on enemy (if not maximum):")
            .if_flag("impale")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("Multiplier:ImpaleStacks", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierFragileRegrowth", "# of Fragile Regrowth Stacks:")
            .if_mult("FragileRegrowthCount")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:FragileRegrowthCount", T::Base, f64::min(val, 10.0), "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionHaveArborix", "Do you have Iron Reflexes?")
            .if_flag("Condition:HaveArborix")
            .tooltip("This option is specific to Arborix.")
            .apply(|_, a| {
                a.player("Condition:HaveIronReflexes", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Keystone", T::List, "Iron Reflexes", "Config", []);
            }),
        list("conditionHaveAugyre", "Augyre rotating buff:", vec![ch("EleOverload", "Elemental Overload"), ch("ResTechnique", "Resolute Technique")])
            .if_flag("Condition:HaveAugyre")
            .tooltip("This option is specific to Augyre.")
            .apply(|v, a| {
                let val = v.str();
                if val == "EleOverload" {
                    a.player("Condition:HaveElementalOverload", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                    a.player("Keystone", T::List, "Elemental Overload", "Config", []);
                } else if val == "ResTechnique" {
                    a.player("Condition:HaveResoluteTechnique", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                    a.player("Keystone", T::List, "Resolute Technique", "Config", []);
                }
            }),
        check("conditionHaveVulconus", "Do you have Avatar Of Fire?")
            .if_flag("Condition:HaveVulconus")
            .tooltip("This option is specific to Vulconus.")
            .apply(|_, a| {
                a.player("Condition:HaveAvatarOfFire", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Keystone", T::List, "Avatar of Fire", "Config", []);
            }),
        check("conditionHaveManaStorm", "Do you have Manastorm's Buff?")
            .if_flag("Condition:HaveManaStorm")
            .tooltip("This option enables Manastorm's ^xADAA47Lightning ^7Damage Buff.\n(When you cast a Spell, Sacrifice all ^x7070FFMana ^7to gain Added Maximum ^xADAA47Lightning ^7Damage\nequal to 50% of Sacrificed ^x7070FFMana ^7for 4 seconds)")
            .apply(|_, a| {
                a.player("Condition:SacrificeManaForLightning", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        list("GamblesprintMovementSpeed", "Gamblesprint Movement Speed", vec![ch(0.0, "0%"), ch(10.0, "10%"), ch(20.0, "20%"), ch(30.0, "30%"), ch(40.0, "40%")])
            .default_index(3)
            .if_flag("Condition:HaveGamblesprint")
            .tooltip("This option sets the Movement Speed from Gamblesprint boots.")
            .apply(|v, a| {
                let val = v.num();
                a.player("MovementSpeed", T::Inc, val, "Config", [tag!(Condition, var = "Combat"), tag!(Condition, var = "HaveGamblesprint")]);
            }),
        check("EverlastingSacrifice", "Do you have Everlasting Sacrifice?")
            .if_flag("Condition:EverlastingSacrifice")
            .tooltip("This option enables the Everlasting Sacrifice buff that grants +5% to all maximum resists.")
            .apply(|_, a| {
                a.player("ElementalResistMax", T::Base, 5.0, "Config", [tag!(Condition, var = "Combat"), tag!(Condition, var = "EverlastingSacrifice")]);
                a.player("ChaosResistMax", T::Base, 5.0, "Config", [tag!(Condition, var = "Combat"), tag!(Condition, var = "EverlastingSacrifice")]);
            }),
        check("buffFanaticism", "Do you have Fanaticism?")
            .if_flag("Condition:CanGainFanaticism")
            .tooltip("This will enable the Fanaticism buff itself. (Grants 75% more cast speed, reduced skill cost, and increased area of effect)")
            .apply(|_, a| {
                a.player("Condition:Fanaticism", T::Flag, true, "Config", [tag!(Condition, var = "Combat"), tag!(Condition, var = "CanGainFanaticism")]);
            }),
        check("conditionHitsAlwaysStun", "Do your hits always Stun?")
            .if_cond("AlwaysStunning")
            .apply(|_, a| {
                a.player("Condition:AlwaysStunning", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionHitsAlwaysHeavyStun", "Do your hits always Heavy Stun?")
            .if_cond("AlwaysHeavyStunning")
            .apply(|_, a| {
                a.player("Condition:AlwaysHeavyStunning", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierPvpTvalueOverride", "PvP Tvalue override (ms):")
            .if_flag("isPvP")
            .tooltip("Tvalue in milliseconds. This overrides the Tvalue of a given skill, for instance any with fixed Tvalues, or modified Tvalues")
            .apply(|v, a| {
                let val = v.num();
                a.player("MultiplierPvpTvalueOverride", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierPvpDamage", "Custom PvP Damage multiplier percent:")
            .if_flag("isPvP")
            .tooltip("This multiplies the damage of a given skill in pvp, for instance any with damage multiplier specific to pvp (from skill or support or item like sire of shards)")
            .apply(|v, a| {
                let val = v.num();
                a.player("PvpDamageMultiplier", T::More, val - 100.0, "Config", []);
            }),
        count("reservedDarkness", "Reserved Darkness:")
            .if_flag("PlayerHasDarkness")
            .apply(|v, a| {
                let val = v.num();
                a.player("ReservedDarkness", T::Base, val, "Config", []);
            }),
        count("multiplierHazardsTriggeredRecently", "# of Hazards triggered recently:")
            .if_mult("HazardsTriggeredRecently")
            .if_flag("CanCreateHazards")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:HazardsTriggeredRecently", T::Base, f64::max(val, 0.0), "Config", [tag!(Condition, var = "Combat")]);
            }),
    ]);
}
