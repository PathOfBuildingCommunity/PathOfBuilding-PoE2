//! `Modules/CalcSections.lua`: The damage taken section.

use super::*;

pub(super) const DAMAGE_TAKEN: Section = sec(3, "DamageTaken", 1, colour::DEFENCE, &[
    sub("Damage Taken", &[
        row0(&[
            c("Total:", &[]),
            c("Physical:", &[]),
            c("^xADAA47Lightning:", &[]),
            c("^x3F6DB3Cold:", &[]),
            c("^xB97123Fire:", &[]),
            c("^xD02090Chaos:", &[]),
        ]),
        row("Enemy Damage", &[
            c("{2:output:totalEnemyDamage}", &[
                bd("totalEnemyDamage"),
                ml(&["Damage", "CritChance", "CritMultiplier"]).label("Enemy modifiers").enemy(),
                ml(&["PhysicalDamageGainAsLightning", "PhysicalDamageSkillConvertToLightning", "PhysicalDamageConvertToLightning", "PhysicalDamageGainAsCold", "PhysicalDamageSkillConvertToCold", "PhysicalDamageConvertToCold", "PhysicalDamageGainAsFire", "PhysicalDamageSkillConvertToFire", "PhysicalDamageConvertToFire", "PhysicalDamageGainAsChaos", "PhysicalDamageSkillConvertToChaos", "PhysicalDamageConvertToChaos"]).label("Enemy Conversion modifiers").enemy(),
            ]),
            c("{2:output:PhysicalEnemyDamage}", &[
                bd("PhysicalEnemyDamage"),
                ml(&["Damage", "PhysicalDamage", "CritChance", "CritMultiplier"]).label("Enemy modifiers").enemy(),
                ml(&["PhysicalDamageGainAsLightning", "PhysicalDamageSkillConvertToLightning", "PhysicalDamageConvertToLightning", "PhysicalDamageGainAsCold", "PhysicalDamageSkillConvertToCold", "PhysicalDamageConvertToCold", "PhysicalDamageGainAsFire", "PhysicalDamageSkillConvertToFire", "PhysicalDamageConvertToFire", "PhysicalDamageGainAsChaos", "PhysicalDamageSkillConvertToChaos", "PhysicalDamageConvertToChaos"]).label("Enemy Conversion modifiers").enemy(),
            ]),
            c("{2:output:LightningEnemyDamage}", &[
                bd("LightningEnemyDamage"),
                ml(&["Damage", "LightningDamage", "ElementalDamage", "CritChance", "CritMultiplier"]).label("Enemy modifiers").enemy(),
                ml(&["PhysicalDamageGainAsLightning", "PhysicalDamageSkillConvertToLightning", "PhysicalDamageConvertToLightning"]).label("Enemy Conversion modifiers").enemy(),
            ]),
            c("{2:output:ColdEnemyDamage}", &[
                bd("ColdEnemyDamage"),
                ml(&["Damage", "ColdDamage", "ElementalDamage", "CritChance", "CritMultiplier"]).label("Enemy modifiers").enemy(),
                ml(&["PhysicalDamageGainAsCold", "PhysicalDamageSkillConvertToCold", "PhysicalDamageConvertToCold"]).label("Enemy Conversion modifiers").enemy(),
            ]),
            c("{2:output:FireEnemyDamage}", &[
                bd("FireEnemyDamage"),
                ml(&["Damage", "FireDamage", "ElementalDamage", "CritChance", "CritMultiplier"]).label("Enemy modifiers").enemy(),
                ml(&["PhysicalDamageGainAsFire", "PhysicalDamageSkillConvertToFire", "PhysicalDamageConvertToFire"]).label("Enemy Conversion modifiers").enemy(),
            ]),
            c("{2:output:ChaosEnemyDamage}", &[
                bd("ChaosEnemyDamage"),
                ml(&["Damage", "ChaosDamage", "CritChance", "CritMultiplier"]).label("Enemy modifiers").enemy(),
                ml(&["PhysicalDamageGainAsChaos", "PhysicalDamageSkillConvertToChaos", "PhysicalDamageConvertToChaos"]).label("Enemy Conversion modifiers").enemy(),
            ]),
        ]),
        row("Taken As", &[
            c("{2:output:totalTakenDamage}", &[bd("totalTakenDamage")]),
            c("{2:output:PhysicalTakenDamage}", &[
                bd("PhysicalTakenDamage"),
                ml(&["PhysicalDamageTakenAsLightning", "PhysicalDamageFromHitsTakenAsLightning", "PhysicalDamageTakenAsCold", "PhysicalDamageFromHitsTakenAsCold", "PhysicalDamageTakenAsFire", "PhysicalDamageFromHitsTakenAsFire", "PhysicalDamageTakenAsChaos", "PhysicalDamageFromHitsTakenAsChaos"]).label("Physical Taken as"),
                ml(&["LightningDamageTakenAsPhysical", "LightningDamageFromHitsTakenAsPhysical", "ColdDamageTakenAsPhysical", "ColdDamageFromHitsTakenAsPhysical", "FireDamageTakenAsPhysical", "FireDamageFromHitsTakenAsPhysical", "ElementalDamageTakenAsPhysical", "ElementalDamageFromHitsTakenAsPhysical", "ChaosDamageTakenAsPhysical", "ChaosDamageFromHitsTakenAsPhysical"]).label("Taken as Physical"),
            ]),
            c("{2:output:LightningTakenDamage}", &[
                bd("LightningTakenDamage"),
                ml(&["LightningDamageTakenAsPhysical", "LightningDamageFromHitsTakenAsPhysical", "LightningDamageTakenAsCold", "LightningDamageFromHitsTakenAsCold", "LightningDamageTakenAsFire", "LightningDamageFromHitsTakenAsFire", "ElementalDamageTakenAsPhysical", "ElementalDamageFromHitsTakenAsPhysical", "ElementalDamageTakenAsChaos", "ElementalDamageFromHitsTakenAsChaos", "LightningDamageTakenAsChaos", "LightningDamageFromHitsTakenAsChaos"]).label("Lightning Taken as"),
                ml(&["PhysicalDamageTakenAsLightning", "PhysicalDamageFromHitsTakenAsLightning", "ColdDamageTakenAsLightning", "ColdDamageFromHitsTakenAsLightning", "FireDamageTakenAsLightning", "FireDamageFromHitsTakenAsLightning", "ChaosDamageTakenAsLightning", "ChaosDamageFromHitsTakenAsLightning"]).label("Taken as Lightning"),
            ]),
            c("{2:output:ColdTakenDamage}", &[
                bd("ColdTakenDamage"),
                ml(&["ColdDamageTakenAsPhysical", "ColdDamageFromHitsTakenAsPhysical", "ColdDamageTakenAsLightning", "ColdDamageFromHitsTakenAsLightning", "ColdDamageTakenAsFire", "ColdDamageFromHitsTakenAsFire", "ElementalDamageTakenAsPhysical", "ElementalDamageFromHitsTakenAsPhysical", "ElementalDamageTakenAsChaos", "ElementalDamageFromHitsTakenAsChaos", "ColdDamageTakenAsChaos", "ColdDamageFromHitsTakenAsChaos"]).label("Cold Taken as"),
                ml(&["PhysicalDamageTakenAsCold", "PhysicalDamageFromHitsTakenAsCold", "LightningDamageTakenAsCold", "LightningDamageFromHitsTakenAsCold", "FireDamageTakenAsCold", "FireDamageFromHitsTakenAsCold", "ChaosDamageTakenAsCold", "ChaosDamageFromHitsTakenAsCold"]).label("Taken as Cold"),
            ]),
            c("{2:output:FireTakenDamage}", &[
                bd("FireTakenDamage"),
                ml(&["FireDamageTakenAsPhysical", "FireDamageFromHitsTakenAsPhysical", "FireDamageTakenAsLightning", "FireDamageFromHitsTakenAsLightning", "FireDamageTakenAsCold", "FireDamageFromHitsTakenAsCold", "ElementalDamageTakenAsPhysical", "ElementalDamageFromHitsTakenAsPhysical", "ElementalDamageTakenAsChaos", "ElementalDamageFromHitsTakenAsChaos", "FireDamageTakenAsChaos", "FireDamageFromHitsTakenAsChaos"]).label("Fire Taken as"),
                ml(&["PhysicalDamageTakenAsFire", "PhysicalDamageFromHitsTakenAsFire", "LightningDamageTakenAsFire", "LightningDamageFromHitsTakenAsFire", "ColdDamageTakenAsFire", "ColdDamageFromHitsTakenAsFire", "ChaosDamageTakenAsFire", "ChaosDamageFromHitsTakenAsFire"]).label("Taken as Fire"),
            ]),
            c("{2:output:ChaosTakenDamage}", &[
                bd("ChaosTakenDamage"),
                ml(&["ChaosDamageTakenAsPhysical", "ChaosDamageFromHitsTakenAsPhysical", "ChaosDamageTakenAsLightning", "ChaosDamageFromHitsTakenAsLightning", "ChaosDamageTakenAsCold", "ChaosDamageFromHitsTakenAsCold", "ChaosDamageTakenAsFire", "ChaosDamageFromHitsTakenAsFire"]).label("Chaos Taken as"),
                ml(&["PhysicalDamageTakenAsChaos", "PhysicalDamageFromHitsTakenAsChaos", "LightningDamageTakenAsChaos", "LightningDamageFromHitsTakenAsChaos", "ColdDamageTakenAsChaos", "ColdDamageFromHitsTakenAsChaos", "FireDamageTakenAsChaos", "FireDamageFromHitsTakenAsChaos", "ElementalDamageTakenAsChaos", "ElementalDamageFromHitsTakenAsChaos"]).label("Taken as Chaos"),
            ]),
        ]),
    ]).col_width(95),
    sub("Damaging Hits", &[
        row("Hit taken Mult.", &[
            c("", &[]),
            c("x {3:output:PhysicalTakenHitMult}", &[
                bd("PhysicalTakenHitMult"),
                ml(&["DamageTaken", "DamageTakenWhenHit", "AttackDamageTaken", "SpellDamageTaken", "PhysicalDamageTaken", "PhysicalDamageTakenWhenHit", "PhysicalDamageTakenAsFire", "PhysicalDamageTakenAsCold", "PhysicalDamageTakenAsLightning", "PhysicalDamageTakenAsChaos"]),
            ]),
            c("x {3:output:LightningTakenHitMult}", &[
                bd("LightningTakenHitMult"),
                ml(&["DamageTaken", "DamageTakenWhenHit", "AttackDamageTaken", "SpellDamageTaken", "LightningDamageTaken", "LightningDamageTakenWhenHit", "ElementalDamageTaken", "ElementalDamageTakenWhenHit", "LightningDamageTakenAsPhysical", "LightningDamageTakenAsFire", "LightningDamageTakenAsCold", "LightningDamageTakenAsChaos", "ElementalDamageTakenAsPhysical", "ElementalDamageTakenAsChaos", "SelfIgnoreLightningResistance"]),
            ]),
            c("x {3:output:ColdTakenHitMult}", &[
                bd("ColdTakenHitMult"),
                ml(&["DamageTaken", "DamageTakenWhenHit", "AttackDamageTaken", "SpellDamageTaken", "ColdDamageTaken", "ColdDamageTakenWhenHit", "ElementalDamageTaken", "ElementalDamageTakenWhenHit", "ColdDamageTakenAsPhysical", "ColdDamageTakenAsFire", "ColdDamageTakenAsLightning", "ColdDamageTakenAsChaos", "ElementalDamageTakenAsPhysical", "ElementalDamageTakenAsChaos", "SelfIgnoreColdResistance"]),
            ]),
            c("x {3:output:FireTakenHitMult}", &[
                bd("FireTakenHitMult"),
                ml(&["DamageTaken", "DamageTakenWhenHit", "AttackDamageTaken", "SpellDamageTaken", "FireDamageTaken", "FireDamageTakenWhenHit", "ElementalDamageTaken", "ElementalDamageTakenWhenHit", "FireDamageTakenAsPhysical", "FireDamageTakenAsCold", "FireDamageTakenAsLightning", "FireDamageTakenAsChaos", "ElementalDamageTakenAsPhysical", "ElementalDamageTakenAsChaos", "SelfIgnoreFireResistance"]),
            ]),
            c("x {3:output:ChaosTakenHitMult}", &[
                bd("ChaosTakenHitMult"),
                ml(&["DamageTaken", "DamageTakenWhenHit", "AttackDamageTaken", "SpellDamageTaken", "ChaosDamageTaken", "ChaosDamageTakenWhenHit", "ChaosDamageTakenAsPhysical", "ChaosDamageTakenAsFire", "ChaosDamageTakenAsCold", "ChaosDamageTakenAsLightning", "SelfIgnoreChaosResistance"]),
            ]),
        ]),
        row("Reflect taken", &[
            c("", &[]),
            c("x {2:output:PhysicalTakenReflectMult}", &[
                bd("PhysicalTakenReflectMult"),
                ml(&["DamageTaken", "DamageTakenWhenHit", "PhysicalDamageTaken", "PhysicalDamageTakenWhenHit", "PhysicalReflectedDamageTaken", "PhysicalDamageTakenAsFire", "PhysicalDamageTakenAsCold", "PhysicalDamageTakenAsLightning", "PhysicalDamageTakenAsChaos"]),
            ]),
            c("x {2:output:LightningTakenReflectMult}", &[
                bd("LightningTakenReflectMult"),
                ml(&["DamageTaken", "DamageTakenWhenHit", "LightningDamageTaken", "LightningDamageTakenWhenHit", "LightningReflectedDamageTaken", "ElementalDamageTaken", "ElementalDamageTakenWhenHit", "ElementalReflectedDamageTaken", "LightningDamageTakenAsPhysical", "LightningDamageTakenAsFire", "LightningDamageTakenAsCold", "LightningDamageTakenAsChaos", "ElementalDamageTakenAsPhysical", "ElementalDamageTakenAsChaos"]),
            ]),
            c("x {2:output:ColdTakenReflectMult}", &[
                bd("ColdTakenReflectMult"),
                ml(&["DamageTaken", "DamageTakenWhenHit", "ColdDamageTaken", "ColdDamageTakenWhenHit", "ColdReflectedDamageTaken", "ElementalDamageTaken", "ElementalDamageTakenWhenHit", "ElementalReflectedDamageTaken", "ColdDamageTakenAsPhysical", "ColdDamageTakenAsFire", "ColdDamageTakenAsLightning", "ColdDamageTakenAsChaos", "ElementalDamageTakenAsPhysical", "ElementalDamageTakenAsChaos"]),
            ]),
            c("x {2:output:FireTakenReflectMult}", &[
                bd("FireTakenReflectMult"),
                ml(&["DamageTaken", "DamageTakenWhenHit", "FireDamageTaken", "FireDamageTakenWhenHit", "FireReflectedDamageTaken", "ElementalDamageTaken", "ElementalDamageTakenWhenHit", "ElementalReflectedDamageTaken", "ElementalDamageTakenOverTime", "FireDamageTakenAsPhysical", "FireDamageTakenAsCold", "FireDamageTakenAsLightning", "FireDamageTakenAsChaos", "ElementalDamageTakenAsPhysical", "ElementalDamageTakenAsChaos"]),
            ]),
            c("x {2:output:ChaosTakenReflectMult}", &[
                bd("ChaosTakenReflectMult"),
                ml(&["DamageTaken", "DamageTakenWhenHit", "ChaosDamageTaken", "ChaosDamageTakenWhenHit", "ChaosDamageTakenAsPhysical", "ChaosDamageTakenAsFire", "ChaosDamageTakenAsCold", "ChaosDamageTakenAsLightning"]),
            ]),
        ]).have("AnyTakenReflect"),
        row("Hit taken", &[
            c("{2:output:totalTakenHit}", &[bd("totalTakenHit")]),
            c("{2:output:PhysicalTakenHit}", &[bd("PhysicalTakenHit")]),
            c("{2:output:LightningTakenHit}", &[bd("LightningTakenHit")]),
            c("{2:output:ColdTakenHit}", &[bd("ColdTakenHit")]),
            c("{2:output:FireTakenHit}", &[bd("FireTakenHit")]),
            c("{2:output:ChaosTakenHit}", &[bd("ChaosTakenHit")]),
        ]),
        row("PvP Hit taken", &[
            c("{2:output:PvPTotalTakenHit}", &[bd("PvPTotalTakenHit"), m("MultiplierPvpDamage").label("Enemy PvP Multiplier").enemy()]),
        ]).have("PvPTotalTakenHit"),
        row("ES Bypass %", &[
            c(" ", &[]),
            c("{0:output:PhysicalEnergyShieldBypass}%", &[
                bd("PhysicalEnergyShieldBypass"),
                ml(&["PhysicalEnergyShieldBypass", "BlockedDamageDoesntBypassES", "UnblockedDamageDoesBypassES"]),
            ]),
            c("{0:output:LightningEnergyShieldBypass}%", &[
                bd("LightningEnergyShieldBypass"),
                ml(&["LightningEnergyShieldBypass", "BlockedDamageDoesntBypassES", "UnblockedDamageDoesBypassES"]),
            ]),
            c("{0:output:ColdEnergyShieldBypass}%", &[
                bd("ColdEnergyShieldBypass"),
                ml(&["ColdEnergyShieldBypass", "BlockedDamageDoesntBypassES", "UnblockedDamageDoesBypassES"]),
            ]),
            c("{0:output:FireEnergyShieldBypass}%", &[
                bd("FireEnergyShieldBypass"),
                ml(&["FireEnergyShieldBypass", "BlockedDamageDoesntBypassES", "UnblockedDamageDoesBypassES"]),
            ]),
            c("{0:output:ChaosEnergyShieldBypass}%", &[
                bd("ChaosEnergyShieldBypass"),
                ml(&["ChaosEnergyShieldBypass", "ChaosNotBypassEnergyShield", "BlockedDamageDoesntBypassES", "UnblockedDamageDoesBypassES"]),
            ]),
        ]).have("AnyBypass"),
        row0(&[
            c("Shared:", &[]),
            c("Physical:", &[]),
            c("^xADAA47Lightning:", &[]),
            c("^x3F6DB3Cold:", &[]),
            c("^xB97123Fire:", &[]),
            c("^xD02090Chaos:", &[]),
        ]).have("ehpSectionAnySpecificTypes"),
        row("Prevented Life Loss", &[
            c("{0:output:preventedLifeLossTotal}", &[bd("preventedLifeLossTotal"), ml(&["LifeLossPrevented", "LifeLossBelowHalfPrevented"])]),
        ]).have("preventedLifeLossTotal"),
        row("Mind over Matter %", &[
            c("{0:output:sharedMindOverMatter}%", &[bd("sharedMindOverMatter"), m("DamageTakenFromManaBeforeLife")]),
        ]).have("OnlySharedMindOverMatter"),
        row("Mind over Matter %", &[
            c("{0:output:sharedMindOverMatter}%", &[bd("sharedMindOverMatter"), m("DamageTakenFromManaBeforeLife")]),
            c("+{0:output:PhysicalMindOverMatter}%", &[bd("PhysicalMindOverMatter"), m("DamageTakenFromManaBeforeLife")]),
            c("+{0:output:LightningMindOverMatter}%", &[
                bd("LightningMindOverMatter"),
                ml(&["DamageTakenFromManaBeforeLife", "LightningDamageTakenFromManaBeforeLife"]),
            ]),
            c("+{0:output:ColdMindOverMatter}%", &[bd("ColdMindOverMatter"), m("DamageTakenFromManaBeforeLife")]),
            c("+{0:output:FireMindOverMatter}%", &[bd("FireMindOverMatter"), m("DamageTakenFromManaBeforeLife")]),
            c("+{0:output:ChaosMindOverMatter}%", &[
                bd("ChaosMindOverMatter"),
                ml(&["DamageTakenFromManaBeforeLife", "ChaosDamageTakenFromManaBeforeLife"]),
            ]),
        ]).have("AnySpecificMindOverMatter"),
        row("Guard", &[
            c("{0:output:sharedGuardAbsorb}", &[bd("sharedGuardAbsorb"), ml(&["GuardAbsorbRate", "GuardAbsorbLimit"])]),
        ]).have("OnlySharedGuard"),
        row("Guard", &[
            c("{0:output:sharedGuardAbsorb}", &[bd("sharedGuardAbsorb"), ml(&["GuardAbsorbRate", "GuardAbsorbLimit"])]),
            c("+{0:output:PhysicalGuardAbsorb}", &[bd("PhysicalGuardAbsorb"), ml(&["PhysicalGuardAbsorbRate", "PhysicalGuardAbsorbLimit"])]),
            c("+{0:output:LightningGuardAbsorb}", &[bd("LightningGuardAbsorb"), ml(&["LightningGuardAbsorbRate", "LightningGuardAbsorbLimit"])]),
            c("+{0:output:ColdGuardAbsorb}", &[bd("ColdGuardAbsorb"), ml(&["ColdGuardAbsorbRate", "ColdGuardAbsorbLimit"])]),
            c("+{0:output:FireGuardAbsorb}", &[bd("FireGuardAbsorb"), ml(&["FireGuardAbsorbRate", "FireGuardAbsorbLimit"])]),
            c("+{0:output:ChaosGuardAbsorb}", &[bd("ChaosGuardAbsorb"), ml(&["ChaosGuardAbsorbRate", "ChaosGuardAbsorbLimit"])]),
        ]).have("AnyGuard"),
        row("Aegis", &[
            c("{0:output:sharedAegis}", &[bd("sharedAegis"), ml(&["sharedAegisValue"])]),
            c("+{0:output:PhysicalAegis}", &[bd("PhysicalAegis"), ml(&["PhysicalAegisValue"])]),
            c("+{0:output:LightningAegisDisplay}", &[bd("LightningAegis"), ml(&["LightningAegisValue", "ElementalAegisValue"])]),
            c("+{0:output:ColdAegisDisplay}", &[bd("ColdAegis"), ml(&["ColdAegisValue", "ElementalAegisValue"])]),
            c("+{0:output:FireAegisDisplay}", &[bd("FireAegis"), ml(&["FireAegisValue", "ElementalAegisValue"])]),
            c("+{0:output:ChaosAegis}", &[bd("ChaosAegis"), ml(&["ChaosAegisValue"])]),
        ]).have("AnyAegis"),
        row("Frost Shield", &[
            c("{0:output:FrostShieldLife}", &[bd("FrostShieldLife"), ml(&["FrostGlobeHealth", "FrostGlobeDamageMitigation"])]),
        ]).have("FrostShieldLife"),
        row("Spectre Ally", &[
            c("{0:output:TotalSpectreLife}", &[bd("TotalSpectreLife"), ml(&["TotalSpectreLife", "TakenFromSpectresBeforeYou"])]),
        ]).have("TotalSpectreLife"),
        row("Totem Ally", &[
            c("{0:output:TotalTotemLife}", &[bd("TotalTotemLife"), ml(&["TotalTotemLife", "TakenFromTotemsBeforeYou"])]),
        ]).have("TotalTotemLife"),
        row("Vaal Rejuv. Totem", &[
            c("{0:output:TotalVaalRejuvenationTotemLife}", &[
                bd("TotalVaalRejuvenationTotemLife"),
                ml(&["TotalVaalRejuvenationTotemLife", "takenFromVaalRejuvenationTotemsBeforeYou", "TakenFromTotemsBeforeYou"]),
            ]),
        ]).have("TotalVaalRejuvenationTotemLife"),
        row("Companion Ally", &[
            c("{0:output:TotalCompanionLife}", &[
                bd("TotalCompanionLife"),
                ml(&["TotalCompanionLife", "TakenFromCompanionBeforeYou", "TakenFromCompanionBeforeYouFromDeflected"]),
            ]),
        ]).have("TotalCompanionLife"),
        row("Soul Link", &[
            c("{0:output:AlliedEnergyShield}", &[bd("AlliedEnergyShield"), ml(&["AlliedEnergyShield", "TakenFromParentESBeforeYou"])]),
        ]).have("AlliedEnergyShield"),
        row("Hits before death", &[c("{2:output:NumberOfDamagingHits}", &[])]),
    ]).col_width(95),
    sub("Effective \"Health\" Pool", &[
        row("Unmitigated %", &[
            c("{0:output:ConfiguredDamageChance}%", &[
                bd("ConfiguredDamageChance"),
                ml(&["CannotBeSuppressed", "CannotBeBlocked", "reduceEnemyBlock"]).label("Enemy modifiers").enemy(),
            ]),
        ]),
        row("Mitigated hits", &[c("{2:output:NumberOfMitigatedDamagingHits}", &[])]),
        row("Enemy miss chance", &[
            c("{0:output:ConfiguredNotHitChance}%", &[
                bd("ConfiguredNotHitChance"),
                ml(&["CannotBeEvaded", "CannotBeDodged", "reduceEnemyDodge"]).label("Enemy modifiers").enemy(),
            ]),
        ]),
        row("Hits before death", &[c("{2:output:TotalNumberOfHits}", &[bd("TotalNumberOfHits")])]),
        row("Effective Hit Pool", &[c("{0:output:TotalEHP}", &[bd("TotalEHP")])]),
        row("Time before death", &[
            c("{2:output:EHPSurvivalTime}s", &[
                bd("EHPSurvivalTime"),
                ml(&["TemporalChainsActionSpeed", "ActionSpeed", "Speed", "MinimumActionSpeed"]).label("Enemy modifiers").enemy(),
            ]),
        ]),
    ]).extra("{0:output:TotalEHP}"),
    sub("Maximum Hit Taken", &[
        row0(&[
            c("^xC8C8C8Physical:", &[]),
            c("^xADAA47Lightning:", &[]),
            c("^x3F6DB3Cold:", &[]),
            c("^xB97123Fire:", &[]),
            c("^xD02090Chaos:", &[]),
        ]),
        row("Maximum Hit Taken", &[
            c("{0:output:PhysicalMaximumHitTaken}", &[bd("PhysicalMaximumHitTaken")]),
            c("{0:output:LightningMaximumHitTaken}", &[bd("LightningMaximumHitTaken")]),
            c("{0:output:ColdMaximumHitTaken}", &[bd("ColdMaximumHitTaken")]),
            c("{0:output:FireMaximumHitTaken}", &[bd("FireMaximumHitTaken")]),
            c("{0:output:ChaosMaximumHitTaken}", &[bd("ChaosMaximumHitTaken")]),
        ]),
    ]).col_width(114),
    sub("Recoup and Hit Taken Over Time", &[
        row0(&[c("^xE05030Life:", &[]), c("^x7070FFMana:", &[]), c("^x88FFFFEnergy Shield:", &[])]),
        row("Recoup Max.", &[
            c("{0:output:LifeRecoupRecoveryMax}", &[
                bd("LifeRecoupRecoveryMax"),
                ml(&["LifeRecoup", "PhysicalLifeRecoup", "LightningLifeRecoup", "ColdLifeRecoup", "FireLifeRecoup", "ChaosLifeRecoup", "PhysicalDamageMitigatedLifePseudoRecoup"]).label("Sources"),
                m("LifeRecoveryRate").label("Recovery modifiers"),
                m("3SecondRecoup").label("Faster Recoup"),
            ]),
            c("{0:output:ManaRecoupRecoveryMax}", &[
                bd("ManaRecoupRecoveryMax"),
                m("ManaRecoup").label("Sources"),
                m("ManaRecoveryRate").label("Recovery modifiers"),
                m("3SecondRecoup").label("Faster Recoup"),
            ]),
            c("{0:output:EnergyShieldRecoupRecoveryMax}", &[
                bd("EnergyShieldRecoupRecoveryMax"),
                ml(&["EnergyShieldRecoup", "ElementalEnergyShieldRecoup", "PhysicalEnergyShieldRecoup", "LightningEnergyShieldRecoup", "ColdEnergyShieldRecoup", "FireEnergyShieldRecoup", "ChaosEnergyShieldRecoup", "PhysicalDamageMitigatedEnergyShieldPseudoRecoup"]).label("Sources"),
                m("EnergyShieldRecoveryRate").label("Recovery modifiers"),
                m("3SecondRecoup").label("Faster Recoup"),
            ]),
        ]).have("anyRecoup"),
        row("Recoup Avg.", &[
            c("{0:output:LifeRecoupRecoveryAvg}", &[
                bd("LifeRecoupRecoveryAvg"),
                ml(&["LifeRecoup", "PhysicalLifeRecoup", "LightningLifeRecoup", "ColdLifeRecoup", "FireLifeRecoup", "ChaosLifeRecoup", "PhysicalDamageMitigatedLifePseudoRecoup"]).label("Sources"),
                m("LifeRecoveryRate").label("Recovery modifiers"),
                m("3SecondRecoup").label("Faster Recoup"),
            ]),
            c("{0:output:ManaRecoupRecoveryAvg}", &[
                bd("ManaRecoupRecoveryAvg"),
                m("ManaRecoup").label("Sources"),
                m("ManaRecoveryRate").label("Recovery modifiers"),
                m("3SecondRecoup").label("Faster Recoup"),
            ]),
            c("{0:output:EnergyShieldRecoupRecoveryAvg}", &[
                bd("EnergyShieldRecoupRecoveryAvg"),
                ml(&["EnergyShieldRecoup", "ElementalEnergyShieldRecoup", "PhysicalEnergyShieldRecoup", "LightningEnergyShieldRecoup", "ColdEnergyShieldRecoup", "FireEnergyShieldRecoup", "ChaosEnergyShieldRecoup", "PhysicalDamageMitigatedEnergyShieldPseudoRecoup"]).label("Sources"),
                m("EnergyShieldRecoveryRate").label("Recovery modifiers"),
                m("3SecondRecoup").label("Faster Recoup"),
            ]),
        ]).have("anyRecoup"),
        row("Hit Over Time Max.", &[
            c("{0:output:LifeLossLostMax}", &[
                bd("LifeLossLostMax"),
                ml(&["LifeLossPrevented", "LifeLossBelowHalfPrevented", "LifeLossLost", "LifeLossBelowHalfLost"]),
            ]),
        ]).have("preventedLifeLossTotal"),
        row("Hit Over Time Avg.", &[
            c("{0:output:LifeLossLostAvg}", &[
                bd("LifeLossLostAvg"),
                ml(&["LifeLossPrevented", "LifeLossBelowHalfPrevented", "LifeLossLost", "LifeLossBelowHalfLost"]),
            ]),
        ]).have("preventedLifeLossTotal"),
        row("Net Max.", &[c("{0:output:netLifeRecoupAndLossLostOverTimeMax}", &[bd("netLifeRecoupAndLossLostOverTimeMax")])]).have("showNetRecoup"),
        row("Net Avg.", &[c("{0:output:netLifeRecoupAndLossLostOverTimeAvg}", &[bd("netLifeRecoupAndLossLostOverTimeAvg")])]).have("showNetRecoup"),
    ]).collapsed().extra("^xE05030{0:output:netLifeRecoupAndLossLostOverTimeAvg}, ^x7070FF{0:output:ManaRecoupRecoveryAvg}, ^x88FFFF{0:output:EnergyShieldRecoupRecoveryAvg}").col_width(190),
    sub("Dots and Build Degens", &[
        row0(&[
            c("^xC8C8C8Physical:", &[]),
            c("^xADAA47Lightning:", &[]),
            c("^x3F6DB3Cold:", &[]),
            c("^xB97123Fire:", &[]),
            c("^xD02090Chaos:", &[]),
        ]),
        row("DoT taken", &[
            c("x {2:output:PhysicalTakenDotMult}", &[
                bd("PhysicalTakenDotMult"),
                ml(&["DamageTaken", "DamageTakenOverTime", "PhysicalDamageTaken", "PhysicalDamageTakenOverTime"]),
                ml(&["PhysicalDamageTakenAsLightning", "PhysicalDamageTakenAsCold", "PhysicalDamageTakenAsFire", "PhysicalDamageTakenAsChaos"]).label("Physical Taken as"),
                ml(&["LightningDamageTakenAsPhysical", "ColdDamageTakenAsPhysical", "FireDamageTakenAsPhysical", "ElementalDamageTakenAsPhysical", "ChaosDamageTakenAsPhysical"]).label("Taken as Physical"),
            ]),
            c("x {2:output:LightningTakenDotMult}", &[
                bd("LightningTakenDotMult"),
                ml(&["DamageTaken", "DamageTakenOverTime", "LightningDamageTaken", "LightningDamageTakenOverTime", "ElementalDamageTaken", "ElementalDamageTakenOverTime", "SelfIgnoreLightningResistance"]),
                ml(&["LightningDamageTakenAsPhysical", "LightningDamageTakenAsCold", "LightningDamageTakenAsFire", "ElementalDamageTakenAsPhysical", "ElementalDamageTakenAsChaos", "LightningDamageTakenAsChaos"]).label("Lightning Taken as"),
                ml(&["PhysicalDamageTakenAsLightning", "ColdDamageTakenAsLightning", "FireDamageTakenAsLightning", "ChaosDamageTakenAsLightning"]).label("Taken as Lightning"),
            ]),
            c("x {2:output:ColdTakenDotMult}", &[
                bd("ColdTakenDotMult"),
                ml(&["DamageTaken", "DamageTakenOverTime", "ColdDamageTaken", "ColdDamageTakenOverTime", "ElementalDamageTaken", "ElementalDamageTakenOverTime", "SelfIgnoreColdResistance"]),
                ml(&["ColdDamageTakenAsPhysical", "ColdDamageTakenAsLightning", "ColdDamageTakenAsFire", "ElementalDamageTakenAsPhysical", "ElementalDamageTakenAsChaos", "ColdDamageTakenAsChaos"]).label("Cold Taken as"),
                ml(&["PhysicalDamageTakenAsCold", "LightningDamageTakenAsCold", "FireDamageTakenAsCold", "ChaosDamageTakenAsCold"]).label("Taken as Cold"),
            ]),
            c("x {2:output:FireTakenDotMult}", &[
                bd("FireTakenDotMult"),
                ml(&["DamageTaken", "DamageTakenOverTime", "FireDamageTaken", "FireDamageTakenOverTime", "ElementalDamageTaken", "ElementalDamageTakenOverTime", "SelfIgnoreFireResistance"]),
                ml(&["FireDamageTakenAsPhysical", "FireDamageTakenAsLightning", "FireDamageTakenAsCold", "ElementalDamageTakenAsPhysical", "ElementalDamageTakenAsChaos", "FireDamageTakenAsChaos"]).label("Fire Taken as"),
                ml(&["PhysicalDamageTakenAsFire", "LightningDamageTakenAsFire", "ColdDamageTakenAsFire", "FireDamageTakenAsCold", "ChaosDamageTakenAsFire"]).label("Taken as Fire"),
            ]),
            c("x {2:output:ChaosTakenDotMult}", &[
                bd("ChaosTakenDotMult"),
                ml(&["DamageTaken", "DamageTakenOverTime", "ChaosDamageTaken", "ChaosDamageTakenOverTime", "SelfIgnoreChaosResistance"]),
                ml(&["ChaosDamageTakenAsPhysical", "ChaosDamageTakenAsLightning", "ChaosDamageTakenAsCold", "ChaosDamageTakenAsFire"]).label("Chaos Taken as"),
                ml(&["PhysicalDamageTakenAsChaos", "LightningDamageTakenAsChaos", "ColdDamageTakenAsChaos", "FireDamageTakenAsChaos", "ElementalDamageTakenAsChaos"]).label("Taken as Chaos"),
            ]),
        ]),
        row("Total Pool", &[
            c("{0:output:PhysicalTotalPool}", &[bd("PhysicalTotalPool")]),
            c("{0:output:LightningTotalPool}", &[bd("LightningTotalPool")]),
            c("{0:output:ColdTotalPool}", &[bd("ColdTotalPool")]),
            c("{0:output:FireTotalPool}", &[bd("FireTotalPool")]),
            c("{0:output:ChaosTotalPool}", &[bd("ChaosTotalPool")]),
        ]),
        row("Effective DoT Pool", &[
            c("{0:output:PhysicalDotEHP}", &[bd("PhysicalDotEHP")]),
            c("{0:output:LightningDotEHP}", &[bd("LightningDotEHP")]),
            c("{0:output:ColdDotEHP}", &[bd("ColdDotEHP")]),
            c("{0:output:FireDotEHP}", &[bd("FireDotEHP")]),
            c("{0:output:ChaosDotEHP}", &[bd("ChaosDotEHP")]),
        ]),
        row("Degens", &[
            c("{0:output:PhysicalBuildDegen}", &[bd("PhysicalBuildDegen"), m("PhysicalDegen")]),
            c("{0:output:LightningBuildDegen}", &[bd("LightningBuildDegen"), m("LightningDegen")]),
            c("{0:output:ColdBuildDegen}", &[bd("ColdBuildDegen"), m("ColdDegen")]),
            c("{0:output:FireBuildDegen}", &[bd("FireBuildDegen"), m("FireDegen")]),
            c("{0:output:ChaosBuildDegen}", &[bd("ChaosBuildDegen"), m("ChaosDegen")]),
        ]).have("TotalBuildDegen"),
        row("Total Degen", &[
            c("{1:output:TotalBuildDegen}", &[
                bd("TotalBuildDegen"),
                ml(&["PhysicalDegen", "FireDegen", "ColdDegen", "LightningDegen", "ChaosDegen"]).label("Sources").base(),
            ]),
        ]).have("TotalBuildDegen"),
        row("Total Net Recovery", &[c("{1:output:TotalNetRegen}", &[bd("TotalNetRegen")])]).have("TotalNetRegen"),
        row("Net Life Recovery", &[c("{1:output:NetLifeRegen}", &[bd("NetLifeRegen")])]).have("NetLifeRegen").color("^xE05030"),
        row("Net Mana Recovery", &[c("{1:output:NetManaRegen}", &[bd("NetManaRegen")])]).have("NetManaRegen").color("^x7070FF"),
        row("Net ES Recovery", &[c("{1:output:NetEnergyShieldRegen}", &[bd("NetEnergyShieldRegen")])]).have("NetEnergyShieldRegen").color("^x88FFFF"),
    ]).col_width(114),
    sub("Enemy Degens", &[
        row0(&[
            c("^xC8C8C8Physical:", &[]),
            c("^xADAA47Lightning:", &[]),
            c("^x3F6DB3Cold:", &[]),
            c("^xB97123Fire:", &[]),
            c("^xD02090Chaos:", &[]),
        ]),
        row("Degens", &[
            c("{0:output:PhysicalEnemyDegen}", &[bd("PhysicalEnemyDegen")]),
            c("{0:output:LightningEnemyDegen}", &[bd("LightningEnemyDegen")]),
            c("{0:output:ColdEnemyDegen}", &[bd("ColdEnemyDegen")]),
            c("{0:output:FireEnemyDegen}", &[bd("FireEnemyDegen")]),
            c("{0:output:ChaosEnemyDegen}", &[bd("ChaosEnemyDegen")]),
        ]).have("TotalDegen"),
        row("Total Degen", &[c("{1:output:TotalDegen}", &[bd("TotalDegen")])]).have("TotalDegen"),
        row("Total Net Recovery", &[
            c("{1:output:ComprehensiveTotalNetRegen}", &[bd("ComprehensiveTotalNetRegen")]),
        ]).have("ComprehensiveTotalNetRegen"),
        row("Net Life Recovery", &[
            c("{1:output:ComprehensiveNetLifeRegen}", &[bd("ComprehensiveNetLifeRegen")]),
        ]).have("ComprehensiveNetLifeRegen").color("^xE05030"),
        row("Net Mana Recovery", &[
            c("{1:output:ComprehensiveNetManaRegen}", &[bd("ComprehensiveNetManaRegen")]),
        ]).have("ComprehensiveNetManaRegen").color("^x7070FF"),
        row("Net ES Recovery", &[
            c("{1:output:ComprehensiveNetEnergyShieldRegen}", &[bd("ComprehensiveNetEnergyShieldRegen")]),
        ]).have("ComprehensiveNetEnergyShieldRegen").color("^x88FFFF"),
    ]).collapsed().col_width(114),
]);
