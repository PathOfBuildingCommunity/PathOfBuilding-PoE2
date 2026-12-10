//! `Modules/CalcSections.lua`: Ailments, leech and other offensive effects.

use super::*;

pub(super) const BLEED: Section = sec(1, "Bleed", 1, colour::OFFENCE, &[
    sub("Bleed", &[
        row("Max Bleed Stacks", &[c("{0:output:BleedStacksMax}", &[m("BleedStacksMax")])]),
        row("Stack Potential", &[c("{2:output:BleedStackPotentialPercent}%", &[bd("BleedStackPotential")])]),
        row("Average Bleed Roll", &[c("{2:output:BleedRollAverage}%", &[bd("BleedRollAverage")])]),
        row("Chance to Bleed", &[
            c("{0:output:BleedChance}%", &[
                bd("MainHand.BleedChance"),
                bd("OffHand.BleedChance"),
                bd("BleedChance"),
                m("BleedChance").label("Main Hand").cfg("weapon1").flag("weapon1Attack"),
                m("BleedChance").label("Off Hand").cfg("weapon2").flag("weapon2Attack"),
                m("SelfBleedChance").label("Enemy modifiers").base().enemy(),
                m("AilmentChance").label("Ailment modifiers").cfg("skill"),
            ]),
        ]),
        row("Magnitude Effect", &[c("x {2:output:BleedMagnitudeEffect}", &[m("AilmentMagnitude").cfg("bleed")])]),
        row("Source Physical", &[
            c("{0:output:BleedPhysicalMin} to {0:output:BleedPhysicalMax}", &[bd("BleedPhysical")]),
        ]).not_flag("attack").have("BleedPhysicalMax").text_size(12),
        row("MH Source Physical", &[
            c("{0:output:MainHand.BleedPhysicalMin} to {0:output:MainHand.BleedPhysicalMax}", &[bd("MainHand.BleedPhysical")]),
        ]).flag("weapon1Attack").have("MainHand.BleedPhysicalMax").bg(colour::MAINHANDBG).text_size(12),
        row("OH Source Physical", &[
            c("{0:output:OffHand.BleedPhysicalMin} to {0:output:OffHand.BleedPhysicalMax}", &[bd("OffHand.BleedPhysical")]),
        ]).flag("weapon2Attack").have("OffHand.BleedPhysicalMax").bg(colour::OFFHANDBG).text_size(12),
        row("Source Lightning", &[
            c("{0:output:BleedLightningMin} to {0:output:BleedLightningMax}", &[bd("BleedLightning")]),
        ]).not_flag("attack").have("BleedLightningMax").text_size(12),
        row("MH Source Lightning", &[
            c("{0:output:MainHand.BleedLightningMin} to {0:output:MainHand.BleedLightningMax}", &[bd("MainHand.BleedLightning")]),
        ]).flag("weapon1Attack").have("MainHand.BleedLightningMax").bg(colour::MAINHANDBG).text_size(12),
        row("OH Source Lightning", &[
            c("{0:output:OffHand.BleedLightningMin} to {0:output:OffHand.BleedLightningMax}", &[bd("OffHand.BleedLightning")]),
        ]).flag("weapon2Attack").have("OffHand.BleedLightningMax").bg(colour::OFFHANDBG).text_size(12),
        row("Source Cold", &[
            c("{0:output:BleedColdMin} to {0:output:BleedColdMax}", &[bd("BleedCold")]),
        ]).not_flag("attack").have("BleedColdMax").text_size(12),
        row("MH Source Cold", &[
            c("{0:output:MainHand.BleedColdMin} to {0:output:MainHand.BleedColdMax}", &[bd("MainHand.BleedCold")]),
        ]).flag("weapon1Attack").have("MainHand.BleedColdMax").bg(colour::MAINHANDBG).text_size(12),
        row("OH Source Cold", &[
            c("{0:output:OffHand.BleedColdMin} to {0:output:OffHand.BleedColdMax}", &[bd("OffHand.BleedCold")]),
        ]).flag("weapon2Attack").have("OffHand.BleedColdMax").bg(colour::OFFHANDBG).text_size(12),
        row("Source Fire", &[
            c("{0:output:BleedFireMin} to {0:output:BleedFireMax}", &[bd("BleedFire")]),
        ]).not_flag("attack").have("BleedFireMax").text_size(12),
        row("MH Source Fire", &[
            c("{0:output:MainHand.BleedFireMin} to {0:output:MainHand.BleedFireMax}", &[bd("MainHand.BleedFire")]),
        ]).flag("weapon1Attack").have("MainHand.BleedFireMax").bg(colour::MAINHANDBG).text_size(12),
        row("OH Source Fire", &[
            c("{0:output:OffHand.BleedFireMin} to {0:output:OffHand.BleedFireMax}", &[bd("OffHand.BleedFire")]),
        ]).flag("weapon2Attack").have("OffHand.BleedFireMax").bg(colour::OFFHANDBG).text_size(12),
        row("Source Chaos", &[
            c("{0:output:BleedChaosMin} to {0:output:BleedChaosMax}", &[bd("BleedChaos")]),
        ]).not_flag("attack").have("BleedChaosMax").text_size(12),
        row("MH Source Chaos", &[
            c("{0:output:MainHand.BleedChaosMin} to {0:output:MainHand.BleedChaosMax}", &[bd("MainHand.BleedChaos")]),
        ]).flag("weapon1Attack").have("MainHand.BleedChaosMax").bg(colour::MAINHANDBG).text_size(12),
        row("OH Source Chaos", &[
            c("{0:output:OffHand.BleedChaosMin} to {0:output:OffHand.BleedChaosMax}", &[bd("OffHand.BleedChaos")]),
        ]).flag("weapon2Attack").have("OffHand.BleedChaosMax").bg(colour::OFFHANDBG).text_size(12),
        row("Effective DPS Mod", &[
            c("x {3:output:BleedEffMult}", &[
                bd("BleedEffMult"),
                ml(&["DamageTaken", "DamageTakenOverTime", "PhysicalDamageTaken", "PhysicalDamageTakenOverTime", "PhysicalDamageReduction"]).label("Enemy modifiers").cfg("bleed").enemy(),
            ]),
        ]).flag("effective").not_skill_data("BleedToFire"),
        row("Effective DPS Mod", &[
            c("x {3:output:BleedEffMult}", &[
                bd("BleedEffMult"),
                ml(&["FireResist", "ElementalResist", "DamageTaken", "DamageTakenOverTime", "FireDamageTaken", "FireDamageTakenOverTime", "ElementalDamageTaken"]).label("Enemy modifiers").cfg("bleed").enemy(),
            ]),
        ]).flag("effective").skill_data("BleedToFire"),
        row("Bleed DPS", &[c("{1:output:BleedDPS}", &[bd("BleedDPS"), bd("MainHand.BleedDPS"), bd("OffHand.BleedDPS")])]),
        row("Bleed Duration", &[
            c("{2:output:BleedDuration}s", &[
                bd("BleedDuration"),
                ml(&["EnemyBleedDuration", "EnemyAilmentDuration", "DamagingAilmentDuration", "BleedFaster"]).label("Player modifiers").cfg("bleed"),
                ml(&["SelfBleedDuration", "SelfAilmentDuration", "SelfBleedFaster", "BleedExpireRate"]).label("Enemy modifiers").enemy(),
            ]),
        ]),
        row("Dmg. of all Bleeds", &[c("{1:output:BleedDamage}", &[bd("MainHand.BleedDamage"), bd("OffHand.BleedDamage"), bd("BleedDamage")])]),
    ]).extra("{0:output:BleedChance}% {1:output:BleedDPS} {2:output:BleedDuration}s").flag("bleed"),
]);

pub(super) const POISON: Section = sec(1, "Poison", 1, colour::OFFENCE, &[
    sub("Poison", &[
        row("Max Poison Stacks", &[
            c("{1:output:PoisonStacksMax}", &[
                m("PoisonStacks"),
                m("PoisonStacks").label("Main Hand").cfg("weapon1").flag("weapon1Attack"),
                m("PoisonStacks").label("Off Hand").cfg("weapon2").flag("weapon2Attack"),
            ]),
        ]),
        row("Stack Potential", &[c("{2:output:PoisonStackPotentialPercent}%", &[bd("PoisonStackPotential")])]),
        row("Average Poison Roll", &[c("{2:output:PoisonRollAverage}%", &[bd("PoisonRollAverage")])]),
        row("Chance to Poison", &[
            c("{0:output:PoisonChance}%", &[
                bd("MainHand.PoisonChance"),
                bd("OffHand.PoisonChance"),
                bd("PoisonChance"),
                m("PoisonChance").base().cfg("skill").not_flag("attack"),
                m("PoisonChance").label("Main Hand").cfg("weapon1").flag("weapon1Attack"),
                m("PoisonChance").label("Off Hand").cfg("weapon2").flag("weapon2Attack"),
                m("AilmentChance").label("Ailment modifiers").cfg("skill"),
            ]),
        ]),
        row("Magnitude Effect", &[c("x {2:output:PoisonMagnitudeEffect}", &[m("AilmentMagnitude").cfg("poison")])]),
        row("Source Physical", &[
            c("{0:output:PoisonPhysicalMin} to {0:output:PoisonPhysicalMax}", &[bd("PoisonPhysical")]),
        ]).not_flag("attack").have("PoisonPhysicalMax").text_size(12),
        row("MH Source Physical", &[
            c("{0:output:MainHand.PoisonPhysicalMin} to {0:output:MainHand.PoisonPhysicalMax}", &[bd("MainHand.PoisonPhysical")]),
        ]).flag("weapon1Attack").have("MainHand.PoisonPhysicalMax").bg(colour::MAINHANDBG).text_size(12),
        row("OH Source Physical", &[
            c("{0:output:OffHand.PoisonPhysicalMin} to {0:output:OffHand.PoisonPhysicalMax}", &[bd("OffHand.PoisonPhysical")]),
        ]).flag("weapon2Attack").have("OffHand.PoisonPhysicalMax").bg(colour::OFFHANDBG).text_size(12),
        row("Source Lightning", &[
            c("{0:output:PoisonLightningMin} to {0:output:PoisonLightningMax}", &[bd("PoisonLightning")]),
        ]).not_flag("attack").have("PoisonLightningMax").text_size(12),
        row("MH Source Lightning", &[
            c("{0:output:MainHand.PoisonLightningMin} to {0:output:MainHand.PoisonLightningMax}", &[bd("MainHand.PoisonLightning")]),
        ]).flag("weapon1Attack").have("MainHand.PoisonLightningMax").bg(colour::MAINHANDBG).text_size(12),
        row("OH Source Lightning", &[
            c("{0:output:OffHand.PoisonLightningMin} to {0:output:OffHand.PoisonLightningMax}", &[bd("OffHand.PoisonLightning")]),
        ]).flag("weapon2Attack").have("OffHand.PoisonLightningMax").bg(colour::OFFHANDBG).text_size(12),
        row("Source Cold", &[
            c("{0:output:PoisonColdMin} to {0:output:PoisonColdMax}", &[bd("PoisonCold")]),
        ]).not_flag("attack").have("PoisonColdMax").text_size(12),
        row("MH Source Cold", &[
            c("{0:output:MainHand.PoisonColdMin} to {0:output:MainHand.PoisonColdMax}", &[bd("MainHand.PoisonCold")]),
        ]).flag("weapon1Attack").have("MainHand.PoisonColdMax").bg(colour::MAINHANDBG).text_size(12),
        row("OH Source Cold", &[
            c("{0:output:OffHand.PoisonColdMin} to {0:output:OffHand.PoisonColdMax}", &[bd("OffHand.PoisonCold")]),
        ]).flag("weapon2Attack").have("OffHand.PoisonColdMax").bg(colour::OFFHANDBG).text_size(12),
        row("Source Fire", &[
            c("{0:output:PoisonFireMin} to {0:output:PoisonFireMax}", &[bd("PoisonFire")]),
        ]).not_flag("attack").have("PoisonFireMax").text_size(12),
        row("MH Source Fire", &[
            c("{0:output:MainHand.PoisonFireMin} to {0:output:MainHand.PoisonFireMax}", &[bd("MainHand.PoisonFire")]),
        ]).flag("weapon1Attack").have("MainHand.PoisonFireMax").bg(colour::MAINHANDBG).text_size(12),
        row("OH Source Fire", &[
            c("{0:output:OffHand.PoisonFireMin} to {0:output:OffHand.PoisonFireMax}", &[bd("OffHand.PoisonFire")]),
        ]).flag("weapon2Attack").have("OffHand.PoisonFireMax").bg(colour::OFFHANDBG).text_size(12),
        row("Source Chaos", &[
            c("{0:output:PoisonChaosMin} to {0:output:PoisonChaosMax}", &[bd("PoisonChaos")]),
        ]).not_flag("attack").have("PoisonChaosMax").text_size(12),
        row("MH Source Chaos", &[
            c("{0:output:MainHand.PoisonChaosMin} to {0:output:MainHand.PoisonChaosMax}", &[bd("MainHand.PoisonChaos")]),
        ]).flag("weapon1Attack").have("MainHand.PoisonChaosMax").bg(colour::MAINHANDBG).text_size(12),
        row("OH Source Chaos", &[
            c("{0:output:OffHand.PoisonChaosMin} to {0:output:OffHand.PoisonChaosMax}", &[bd("OffHand.PoisonChaos")]),
        ]).flag("weapon2Attack").have("OffHand.PoisonChaosMax").bg(colour::OFFHANDBG).text_size(12),
        row("Effective DPS Mod", &[
            c("x {3:output:PoisonEffMult}", &[
                bd("PoisonEffMult"),
                ml(&["ChaosResist", "DamageTaken", "DamageTakenOverTime", "ChaosDamageTaken", "ChaosDamageTakenOverTime"]).label("Enemy modifiers").enemy(),
            ]),
        ]).flag("effective"),
        row("Poison DPS", &[c("{1:output:PoisonDPS}", &[bd("PoisonDPS"), bd("MainHand.PoisonDPS"), bd("OffHand.PoisonDPS")])]),
        row("Caustic Ground", &[c("{0:output:CausticGroundDPS}", &[bd("CausticGroundDPS")])]).have("CausticGroundFromPoison"),
        row("Poison Duration", &[
            c("{2:output:PoisonDuration}s", &[
                bd("PoisonDuration"),
                ml(&["EnemyPoisonDuration", "EnemyAilmentDuration", "DamagingAilmentDuration", "PoisonFaster"]).label("Player modifiers").cfg("poison").not_skill_data("poisonDurationIsSkillDuration"),
                ml(&["EnemyPoisonDuration", "EnemyAilmentDuration", "DamagingAilmentDuration", "PoisonFaster", "Duration"]).label("Player modifiers").cfg("poison").skill_data("poisonDurationIsSkillDuration"),
                ml(&["SelfPoisonDuration", "SelfAilmentDuration", "SelfPoisonFaster"]).label("Enemy modifiers").enemy(),
            ]),
        ]),
        row("Dmg. of all Poisons", &[c("{1:output:PoisonDamage}", &[bd("MainHand.PoisonDamage"), bd("OffHand.PoisonDamage"), bd("PoisonDamage")])]),
    ]).extra("{0:output:PoisonChance}% {1:output:PoisonDPS} {2:output:PoisonDuration}s").flag("poison"),
]);

pub(super) const IGNITE: Section = sec(1, "Ignite", 1, colour::OFFENCE, &[
    sub("Ignite", &[
        row("Enemy Ail. Thresh.", &[c("{0:output:EnemyAilmentThreshold}", &[m("EnemyAilmentThreshold")])]),
        row("Max Ignite Stacks", &[c("{1:output:IgniteStacksMax}", &[m("IgniteStacks")])]),
        row("Stack Potential", &[c("{2:output:IgniteStackPotentialPercent}%", &[bd("IgniteStackPotential")])]),
        row("Average Ignite Roll", &[c("{2:output:IgniteRollAverage}%", &[bd("IgniteRollAverage")])]),
        row("Chance to Ignite", &[
            c("{0:output:IgniteChancePerHit}%", &[
                bd("MainHand.IgniteChance"),
                bd("OffHand.IgniteChance"),
                bd("IgniteChance"),
                m("EnemyIgniteChance").label("Player modifiers").cfg("skill"),
                m("SelfIgniteChance").label("Enemy modifiers").enemy(),
                m("AilmentChance").label("Ailment modifiers").cfg("skill"),
            ]),
        ]),
        row("Magnitude Effect", &[c("x {2:output:IgniteMagnitudeEffect}", &[m("AilmentMagnitude").cfg("ignite")])]),
        row("Source Physical", &[
            c("{0:output:IgnitePhysicalMin} to {0:output:IgnitePhysicalMax}", &[bd("IgnitePhysical")]),
        ]).not_flag("attack").have("IgnitePhysicalMax").text_size(12),
        row("MH Source Physical", &[
            c("{0:output:MainHand.IgnitePhysicalMin} to {0:output:MainHand.IgnitePhysicalMax}", &[bd("MainHand.IgnitePhysical")]),
        ]).flag("weapon1Attack").have("MainHand.IgnitePhysicalMax").bg(colour::MAINHANDBG).text_size(12),
        row("OH Source Physical", &[
            c("{0:output:OffHand.IgnitePhysicalMin} to {0:output:OffHand.IgnitePhysicalMax}", &[bd("OffHand.IgnitePhysical")]),
        ]).flag("weapon2Attack").have("OffHand.IgnitePhysicalMax").bg(colour::OFFHANDBG).text_size(12),
        row("Source Lightning", &[
            c("{0:output:IgniteLightningMin} to {0:output:IgniteLightningMax}", &[bd("IgniteLightning")]),
        ]).not_flag("attack").have("IgniteLightningMax").text_size(12),
        row("MH Source Lightning", &[
            c("{0:output:MainHand.IgniteLightningMin} to {0:output:MainHand.IgniteLightningMax}", &[bd("MainHand.IgniteLightning")]),
        ]).flag("weapon1Attack").have("MainHand.IgniteLightningMax").bg(colour::MAINHANDBG).text_size(12),
        row("OH Source Lightning", &[
            c("{0:output:OffHand.IgniteLightningMin} to {0:output:OffHand.IgniteLightningMax}", &[bd("OffHand.IgniteLightning")]),
        ]).flag("weapon2Attack").have("OffHand.IgniteLightningMax").bg(colour::OFFHANDBG).text_size(12),
        row("Source Cold", &[
            c("{0:output:IgniteColdMin} to {0:output:IgniteColdMax}", &[bd("IgniteCold")]),
        ]).not_flag("attack").have("IgniteColdMax").text_size(12),
        row("MH Source Cold", &[
            c("{0:output:MainHand.IgniteColdMin} to {0:output:MainHand.IgniteColdMax}", &[bd("MainHand.IgniteCold")]),
        ]).flag("weapon1Attack").have("MainHand.IgniteColdMax").bg(colour::MAINHANDBG).text_size(12),
        row("OH Source Cold", &[
            c("{0:output:OffHand.IgniteColdMin} to {0:output:OffHand.IgniteColdMax}", &[bd("OffHand.IgniteCold")]),
        ]).flag("weapon2Attack").have("OffHand.IgniteColdMax").bg(colour::OFFHANDBG).text_size(12),
        row("Source Fire", &[
            c("{0:output:IgniteFireMin} to {0:output:IgniteFireMax}", &[bd("IgniteFire")]),
        ]).not_flag("attack").have("IgniteFireMax").text_size(12),
        row("MH Source Fire", &[
            c("{0:output:MainHand.IgniteFireMin} to {0:output:MainHand.IgniteFireMax}", &[bd("MainHand.IgniteFire")]),
        ]).flag("weapon1Attack").have("MainHand.IgniteFireMax").bg(colour::MAINHANDBG).text_size(12),
        row("OH Source Fire", &[
            c("{0:output:OffHand.IgniteFireMin} to {0:output:OffHand.IgniteFireMax}", &[bd("OffHand.IgniteFire")]),
        ]).flag("weapon2Attack").have("OffHand.IgniteFireMax").bg(colour::OFFHANDBG).text_size(12),
        row("Source Chaos", &[
            c("{0:output:IgniteChaosMin} to {0:output:IgniteChaosMax}", &[bd("IgniteChaos")]),
        ]).not_flag("attack").have("IgniteChaosMax").text_size(12),
        row("MH Source Chaos", &[
            c("{0:output:MainHand.IgniteChaosMin} to {0:output:MainHand.IgniteChaosMax}", &[bd("MainHand.IgniteChaos")]),
        ]).flag("weapon1Attack").have("MainHand.IgniteChaosMax").bg(colour::MAINHANDBG).text_size(12),
        row("OH Source Chaos", &[
            c("{0:output:OffHand.IgniteChaosMin} to {0:output:OffHand.IgniteChaosMax}", &[bd("OffHand.IgniteChaos")]),
        ]).flag("weapon2Attack").have("OffHand.IgniteChaosMax").bg(colour::OFFHANDBG).text_size(12),
        row("Effective DPS Mod", &[
            c("x {3:output:IgniteEffMult}", &[
                bd("IgniteEffMult"),
                ml(&["FireResist", "ElementalResist", "DamageTaken", "DamageTakenOverTime", "FireDamageTaken", "FireDamageTakenOverTime", "ElementalDamageTaken"]).label("Enemy modifiers").enemy(),
            ]),
        ]).flag("effective").not_skill_data("IgniteToChaos"),
        row("Effective DPS Mod", &[
            c("x {3:output:IgniteEffMult}", &[
                bd("IgniteEffMult"),
                ml(&["ChaosResist", "DamageTaken", "DamageTakenOverTime", "ChaosDamageTaken", "ChaosDamageTakenOverTime"]).label("Enemy modifiers").enemy(),
            ]),
        ]).flag("effective").skill_data("IgniteToChaos"),
        row("Ignite DPS", &[c("{1:output:IgniteDPS}", &[bd("IgniteDPS"), bd("MainHand.IgniteDPS"), bd("OffHand.IgniteDPS")])]),
        row("Burning Ground", &[c("{0:output:BurningGroundDPS}", &[bd("BurningGroundDPS")])]).have("BurningGroundFromIgnite"),
        row("Ignite Duration", &[
            c("{2:output:IgniteDuration}s", &[
                bd("IgniteDuration"),
                ml(&["EnemyIgniteDuration", "EnemyAilmentDuration", "EnemyElementalAilmentDuration", "DamagingAilmentDuration", "IgniteFaster", "IgniteSlower"]).label("Player modifiers").cfg("skill"),
                ml(&["SelfIgniteDuration", "SelfAilmentDuration", "SelfElementalAilmentDuration", "SelfIgniteFaster"]).label("Enemy modifiers").enemy(),
            ]),
        ]),
        row("Dmg. of all Ignites", &[c("{1:output:IgniteDamage}", &[bd("MainHand.IgniteDamage"), bd("OffHand.IgniteDamage"), bd("IgniteDamage")])]),
    ]).extra("{0:output:IgniteChancePerHit}% {1:output:IgniteDPS} {2:output:IgniteDuration}s").flag("ignite"),
]);

pub(super) const DECAY: Section = sec(1, "Decay", 1, colour::OFFENCE, &[
    sub("Decay", &[
        row("Total Increased", &[c("{0:mod:1}%", &[ml(&["Damage", "ChaosDamage"]).inc().cfg("decay")])]),
        row("Total More", &[c("{0:mod:1}%", &[ml(&["Damage", "ChaosDamage"]).more().cfg("decay")])]),
        row("Effective DPS Mod", &[
            c("x {3:output:DecayEffMult}", &[
                bd("DecayEffMult"),
                ml(&["ChaosResist", "DamageTaken", "DamageTakenOverTime", "ChaosDamageTaken", "ChaosDamageTakenOverTime"]).label("Enemy modifiers").enemy(),
            ]),
        ]).flag("effective"),
        row("Decay DPS", &[c("{1:output:DecayDPS}", &[bd("DecayDPS")])]),
        row("Decay Duration", &[c("{2:output:DecayDuration}s", &[bd("DecayDuration")])]),
    ]).extra("{1:output:DecayDPS} {2:output:DecayDuration}s").flag("decay"),
]);

pub(super) const LEECH_GAIN: Section = sec(1, "LeechGain", 1, colour::OFFENCE, &[
    sub("Leech & Gain on Hit", &[
        row("Life Leech Base", &[
            c("{0:output:LifeLeechBaseEffective}", &[
                bd("LifeLeechBase"),
                bd("LifeLeechBaseCrit"),
                ml(LIFE_LEECH_MODS).label("Player modifiers").base().cfg("skill").not_flag("totem"),
                ml(&["DamageLifeLeechToPlayer"]).label("Totem modifiers").base().cfg("skill").flag("totem"),
                ml(&["SelfDamageLifeLeech"]).label("Enemy modifiers").base().enemy(),
                ml(LIFE_LEECH_CONVERT).label("Leech Conversion").cfg("skill"),
            ]),
        ]).flag("leechLife").not_flag("attack").have("LifeLeechBaseMax"),
        row("MH Life Leech Base", &[
            c("{0:output:MainHand.LifeLeechBaseEffective}", &[
                bd("MainHand.LifeLeechBase"),
                bd("MainHand.LifeLeechBaseCrit"),
                ml(LIFE_LEECH_MODS).label("Main Hand").base().cfg("weapon1").not_flag("totem"),
                ml(&["DamageLifeLeechToPlayer"]).label("Totem modifiers").base().cfg("skill").flag("totem"),
                ml(&["SelfDamageLifeLeech"]).label("Enemy modifiers").base().enemy(),
                ml(LIFE_LEECH_CONVERT).label("Leech Conversion").cfg("weapon1"),
            ]),
        ]).flag_list(&["leechLife", "weapon1Attack"]).have("MainHand.LifeLeechBaseMax").bg(colour::MAINHANDBG),
        row("OH Life Leech Base", &[
            c("{0:output:OffHand.LifeLeechBaseEffective}", &[
                bd("OffHand.LifeLeechBase"),
                bd("OffHand.LifeLeechBaseCrit"),
                ml(LIFE_LEECH_MODS).label("Off Hand").base().cfg("weapon2").not_flag("totem"),
                ml(&["DamageLifeLeechToPlayer"]).label("Totem modifiers").base().cfg("skill").flag("totem"),
                ml(&["SelfDamageLifeLeech"]).label("Enemy modifiers").base().enemy(),
                ml(LIFE_LEECH_CONVERT).label("Leech Conversion").cfg("weapon2"),
            ]),
        ]).flag_list(&["leechLife", "weapon2Attack"]).have("OffHand.LifeLeechBaseMax").bg(colour::OFFHANDBG),
        row("Life Leech Duration", &[
            c("{2:output:LifeLeechDuration}s", &[bd("LifeLeechDuration"), m("LifeLeechRate").label("Leech Speed").cfg("skill")]),
        ]).flag("leechLife"),
        row("Life Leech Amount", &[c("{1:output:LifeLeechAmountTotal}", &[bd("LifeLeechAmount"), m("LifeLeechAmount")])]).flag("leechLife"),
        row("Life Leech Rate", &[
            c("{1:output:LifeLeechRateTotal}", &[
                bd("LifeLeech"),
                m("LifeRecoveryRate").label("Recovery Rate"),
                m("InstantLifeLeech").label("Instant Leech").cfg("skill"),
            ]),
        ]).flag("leechLife").not_flag("showAverage"),
        row("Life Leech per Hit", &[
            c("{1:output:LifeLeechAmountPerHit}", &[
                bd("LifeLeech"),
                m("LifeRecoveryRate").label("Recovery Rate"),
                m("InstantLifeLeech").label("Instant Leech").cfg("skill"),
            ]),
        ]).flag_list(&["leechLife", "showAverage"]),
        row("Life Gain Rate", &[
            c("{1:output:LifeOnHitRate}", &[
                bd("LifeOnHitRate"),
                m("LifeOnHit").label("Player modifiers").base().cfg("skill").not_flag("attack"),
                m("LifeOnHit").label("Main Hand").base().cfg("weapon1").flag("weapon1Attack"),
                m("LifeOnHit").label("Off Hand").base().cfg("weapon2").flag("weapon2Attack"),
                ml(&["SelfLifeOnHit"]).label("Enemy modifiers").base().cfg("skill").enemy(),
            ]),
        ]).not_flag("showAverage").have("LifeOnHitRate"),
        row("Life Gain per Hit", &[
            c("{1:output:LifeOnHit}", &[
                m("LifeOnHit").label("Player modifiers").base().cfg("skill").not_flag("attack"),
                m("LifeOnHit").label("Main Hand").base().cfg("weapon1").flag("weapon1Attack"),
                m("LifeOnHit").label("Off Hand").base().cfg("weapon2").flag("weapon2Attack"),
                ml(&["SelfLifeOnHit"]).label("Enemy modifiers").base().cfg("skill").enemy(),
            ]),
        ]).flag("showAverage").have("LifeOnHit"),
        row("Life Gain on Kill", &[c("{1:output:LifeOnKill}", &[m("LifeOnKill")])]).have("LifeOnKill"),
        row("ES Leech Base", &[
            c("{0:output:EnergyShieldLeechBaseEffective}", &[
                bd("EnergyShieldLeechBase"),
                bd("EnergyShieldLeechBaseCrit"),
                ml(ENERGY_SHIELD_LEECH_MODS).label("Player modifiers").base().cfg("skill").not_flag("totem"),
                ml(&["DamageEnergyShieldLeechToPlayer"]).label("Totem modifiers").base().cfg("skill").flag("totem"),
                ml(&["SelfDamageEnergyShieldLeech"]).label("Enemy modifiers").base().enemy(),
                ml(ENERGY_SHIELD_LEECH_CONVERT).label("Leech Conversion").cfg("skill"),
            ]),
        ]).flag("leechES").not_flag("attack").have("EnergyShieldLeechBaseMax"),
        row("MH ES Leech Base", &[
            c("{0:output:MainHand.EnergyShieldLeechBaseEffective}", &[
                bd("MainHand.EnergyShieldLeechBase"),
                bd("MainHand.EnergyShieldLeechBaseCrit"),
                ml(ENERGY_SHIELD_LEECH_MODS).label("Main Hand").base().cfg("weapon1").not_flag("totem"),
                ml(&["DamageEnergyShieldLeechToPlayer"]).label("Totem modifiers").base().cfg("skill").flag("totem"),
                ml(&["SelfDamageEnergyShieldLeech"]).label("Enemy modifiers").base().enemy(),
                ml(ENERGY_SHIELD_LEECH_CONVERT).label("Leech Conversion").cfg("weapon1"),
            ]),
        ]).flag_list(&["leechES", "weapon1Attack"]).have("MainHand.EnergyShieldLeechBaseMax").bg(colour::MAINHANDBG),
        row("OH ES Leech Base", &[
            c("{0:output:OffHand.EnergyShieldLeechBaseEffective}", &[
                bd("OffHand.EnergyShieldLeechBase"),
                bd("OffHand.EnergyShieldLeechBaseCrit"),
                ml(ENERGY_SHIELD_LEECH_MODS).label("Off Hand").base().cfg("weapon2").not_flag("totem"),
                ml(&["DamageEnergyShieldLeechToPlayer"]).label("Totem modifiers").base().cfg("skill").flag("totem"),
                ml(&["SelfDamageEnergyShieldLeech"]).label("Enemy modifiers").base().enemy(),
                ml(ENERGY_SHIELD_LEECH_CONVERT).label("Leech Conversion").cfg("weapon2"),
            ]),
        ]).flag_list(&["leechES", "weapon2Attack"]).have("OffHand.EnergyShieldLeechBaseMax").bg(colour::OFFHANDBG),
        row("ES Leech Duration", &[
            c("{2:output:EnergyShieldLeechDuration}s", &[bd("EnergyShieldLeechDuration"), m("EnergyShieldLeechRate").label("Leech Speed").cfg("skill")]),
        ]).flag("leechES"),
        row("ES Leech Amount", &[c("{1:output:EnergyShieldLeechAmountTotal}", &[bd("EnergyShieldLeechAmount"), m("EnergyShieldLeechAmount")])]).flag("leechES"),
        row("ES Leech Rate", &[
            c("{1:output:EnergyShieldLeechRateTotal}", &[
                bd("EnergyShieldLeech"),
                m("EnergyShieldRecoveryRate").label("Recovery Rate"),
                m("InstantEnergyShieldLeech").label("Instant Leech").cfg("skill"),
            ]),
        ]).flag("leechES").not_flag("showAverage"),
        row("ES Leech per Hit", &[
            c("{1:output:EnergyShieldLeechAmountPerHit}", &[
                bd("EnergyShieldLeech"),
                m("EnergyShieldRecoveryRate").label("Recovery Rate"),
                m("InstantEnergyShieldLeech").label("Instant Leech").cfg("skill"),
            ]),
        ]).flag_list(&["leechES", "showAverage"]),
        row("ES Gain Rate", &[
            c("{1:output:EnergyShieldOnHitRate}", &[
                bd("EnergyShieldOnHitRate"),
                m("EnergyShieldOnHit").label("Player modifiers").base().cfg("skill").not_flag("attack"),
                m("EnergyShieldOnHit").label("Main Hand").base().cfg("weapon1").flag("weapon1Attack"),
                m("EnergyShieldOnHit").label("Off Hand").base().cfg("weapon2").flag("weapon2Attack"),
                ml(&["SelfEnergyShieldOnHit"]).label("Enemy modifiers").base().enemy(),
            ]),
        ]).not_flag("showAverage").have("EnergyShieldOnHitRate"),
        row("ES Gain per Hit", &[
            c("{1:output:EnergyShieldOnHit}", &[
                m("EnergyShieldOnHit").label("Player modifiers").base().cfg("skill").not_flag("attack"),
                m("EnergyShieldOnHit").label("Main Hand").base().cfg("weapon1").flag("weapon1Attack"),
                m("EnergyShieldOnHit").label("Off Hand").base().cfg("weapon2").flag("weapon2Attack"),
                ml(&["SelfEnergyShieldOnHit"]).label("Enemy modifiers").base().cfg("skill").enemy(),
            ]),
        ]).flag("showAverage").have("EnergyShieldOnHit"),
        row("ES Gain on Kill", &[c("{1:output:EnergyShieldOnKill}", &[m("EnergyShieldOnKill")])]).have("EnergyShieldOnKill"),
        row("Mana Leech Base", &[
            c("{0:output:ManaLeechBaseEffective}", &[
                bd("ManaLeechBase"),
                bd("ManaLeechBaseCrit"),
                ml(MANA_LEECH_MODS).label("Player modifiers").base().cfg("skill"),
                ml(&["SelfDamageManaLeech"]).label("Enemy modifiers").base().cfg("skill").enemy(),
                ml(MANA_LEECH_CONVERT).label("Leech Conversion").cfg("skill"),
            ]),
        ]).flag("leechMana").not_flag("attack").have("ManaLeechBaseMax"),
        row("MH Mana Leech Base", &[
            c("{0:output:MainHand.ManaLeechBaseEffective}", &[
                bd("MainHand.ManaLeechBase"),
                bd("MainHand.ManaLeechBaseCrit"),
                ml(MANA_LEECH_MODS).label("Main Hand").base().cfg("weapon1"),
                ml(&["SelfDamageManaLeech"]).label("Enemy modifiers").base().cfg("skill").enemy(),
                ml(MANA_LEECH_CONVERT).label("Leech Conversion").cfg("weapon1"),
            ]),
        ]).flag_list(&["leechMana", "weapon1Attack"]).have("MainHand.ManaLeechBaseMax").bg(colour::MAINHANDBG),
        row("OH Mana Leech Base", &[
            c("{0:output:OffHand.ManaLeechBaseEffective}", &[
                bd("OffHand.ManaLeechBase"),
                bd("OffHand.ManaLeechBaseCrit"),
                ml(MANA_LEECH_MODS).label("Off Hand").base().cfg("weapon2"),
                ml(&["SelfDamageManaLeech"]).label("Enemy modifiers").base().cfg("skill").enemy(),
                ml(MANA_LEECH_CONVERT).label("Leech Conversion").cfg("weapon2"),
            ]),
        ]).flag_list(&["leechMana", "weapon2Attack"]).have("OffHand.ManaLeechBaseMax").bg(colour::OFFHANDBG),
        row("Mana Leech Duration", &[
            c("{2:output:ManaLeechDuration}s", &[bd("ManaLeechDuration"), m("ManaLeechRate").label("Leech Speed").cfg("skill")]),
        ]).flag("leechMana"),
        row("Mana Leech Amount", &[c("{1:output:ManaLeechAmountTotal}", &[bd("ManaLeechAmount"), m("ManaLeechAmount")])]).flag("leechMana"),
        row("Mana Leech Rate", &[
            c("{1:output:ManaLeechRateTotal}", &[
                bd("ManaLeech"),
                m("ManaRecoveryRate").label("Recovery Rate"),
                m("InstantManaLeech").label("Instant Leech").cfg("skill"),
            ]),
        ]).flag("leechMana").not_flag("showAverage"),
        row("Mana Leech per Hit", &[
            c("{1:output:ManaLeechAmountPerHit}", &[
                bd("ManaLeech"),
                m("ManaRecoveryRate").label("Recovery Rate"),
                m("InstantManaLeech").label("Instant Leech").cfg("skill"),
            ]),
        ]).flag_list(&["leechMana", "showAverage"]),
        row("Mana Gain Rate", &[
            c("{1:output:ManaOnHitRate}", &[
                bd("ManaOnHitRate"),
                m("ManaOnHit").label("Player modifiers").base().cfg("skill").not_flag("attack"),
                m("ManaOnHit").label("Main Hand").base().cfg("weapon1").flag("weapon1Attack"),
                m("ManaOnHit").label("Off Hand").base().cfg("weapon2").flag("weapon2Attack"),
                ml(&["SelfManaOnHit"]).label("Enemy modifiers").base().cfg("skill").enemy(),
            ]),
        ]).not_flag("showAverage").have("ManaOnHitRate"),
        row("Mana Gain per Hit", &[
            c("{1:output:ManaOnHit}", &[
                m("ManaOnHit").label("Player modifiers").base().cfg("skill").not_flag("attack"),
                m("ManaOnHit").label("Main Hand").base().cfg("weapon1").flag("weapon1Attack"),
                m("ManaOnHit").label("Off Hand").base().cfg("weapon2").flag("weapon2Attack"),
                ml(&["SelfManaOnHit"]).label("Enemy modifiers").base().cfg("skill").enemy(),
            ]),
        ]).flag("showAverage").have("ManaOnHit"),
        row("Mana Gain on Kill", &[c("{1:output:ManaOnKill}", &[m("ManaOnKill")])]).have("ManaOnKill"),
    ]),
]);

pub(super) const ELE_AILMENTS: Section = sec(1, "EleAilments", 1, colour::OFFENCE, &[
    sub("Non-Damaging Ailments", &[
        row("Enemy Ail. Thresh.", &[c("{0:output:EnemyAilmentThreshold}", &[m("EnemyAilmentThreshold")])]),
        row("Scorch Effect Mod", &[
            c("x {2:output:ScorchEffectMod}", &[
                bd("ScorchEffectMod"),
                bd("MainHand.ScorchDPS"),
                bd("OffHand.ScorchDPS"),
                bd("ScorchDPS"),
                ml(&["EnemyScorchEffect", "ScorchAsThoughDealing"]).label("Player modifiers").cfg("skill"),
                m("SelfScorchEffect").label("Enemy modifiers").enemy(),
            ]),
        ]).flag("scorch").bg(colour::SCORCHBG),
        row("Chance to Scorch", &[
            c("{0:output:ScorchChance}%", &[
                bd("MainHand.ScorchChance"),
                bd("OffHand.ScorchChance"),
                bd("ScorchChance"),
                m("EnemyScorchChance").label("Player modifiers").cfg("skill"),
                m("SelfScorchChance").label("Enemy modifiers").enemy(),
            ]),
        ]).flag("scorch").bg(colour::SCORCHBG),
        row("Scorch Duration", &[
            c("{2:output:ScorchDuration}s", &[
                bd("MainHand.ScorchDuration"),
                bd("OffHand.ScorchDuration"),
                bd("ScorchDuration"),
                ml(&["EnemyScorchDuration", "EnemyAilmentDuration", "EnemyElementalAilmentDuration"]).label("Player modifiers").cfg("skill"),
                ml(&["SelfScorchDuration", "SelfAilmentDuration", "SelfElementalAilmentDuration", "BuffExpireFaster"]).label("Enemy modifiers").enemy(),
            ]),
        ]).flag("scorch").bg(colour::SCORCHBG),
        row("Maximum Scorch", &[c("{0:output:MaximumScorch}%", &[m("ScorchMax")])]).flag("scorch").bg(colour::SCORCHBG),
        row("Current Scorch", &[
            c("{0:output:CurrentScorch}%", &[
                m("ScorchVal").label("Configured Scorch").base().enemy(),
                m("ScorchOverride").label("Guaranteed Scorches").base(),
                m("ElementalResistByScorch").label("Total Scorch").cfg("skill").enemy(),
            ]),
        ]).have("CurrentScorch").bg(colour::SCORCHBG),
        row("Effect of Chill", &[c("{0:output:ChillSourceEffect}%", &[bd("DotChill")])]).flag("chill").have("ChillSourceEffect").bg(colour::CHILLBG),
        row("Chill Effect Mod", &[
            c("x {2:output:ChillEffectMod}", &[
                bd("ChillEffectMod"),
                bd("MainHand.ChillDPS"),
                bd("OffHand.ChillDPS"),
                bd("ChillDPS"),
                ml(&["EnemyChillMagnitude", "AilmentMagnitude", "ChillAsThoughDealing"]).label("Player modifiers").cfg("skill"),
                m("SelfChillEffect").label("Enemy modifiers").enemy(),
            ]),
        ]).flag("chill").bg(colour::CHILLBG),
        row("Chill Duration", &[
            c("{2:output:ChillDuration}s", &[
                bd("MainHand.ChillDuration"),
                bd("OffHand.ChillDuration"),
                bd("ChillDuration"),
                ml(&["EnemyChillDuration", "EnemyAilmentDuration", "EnemyElementalAilmentDuration"]).label("Player modifiers").cfg("skill"),
                ml(&["SelfChillDuration", "SelfAilmentDuration", "SelfElementalAilmentDuration", "BuffExpireFaster"]).label("Enemy modifiers").enemy(),
            ]),
        ]).flag("chill").bg(colour::CHILLBG),
        row("Maximum Chill", &[c("{0:output:MaximumChill}%", &[m("ChillMax")])]).flag("chill").bg(colour::CHILLBG),
        row("Current Chill", &[
            c("{0:output:CurrentChill}%", &[
                m("ChillVal").label("Configured Chill").base().enemy(),
                m("ChillOverride").label("Guaranteed Chills").base(),
            ]),
        ]).have("CurrentChill").bg(colour::CHILLBG),
        row("Chance to Freeze", &[
            c("{0:output:FreezeChance}%", &[
                bd("MainHand.FreezeChance"),
                bd("OffHand.FreezeChance"),
                bd("FreezeChance"),
                m("EnemyFreezeChance").label("Player modifiers").cfg("skill"),
                m("SelfFreezeChance").label("Enemy modifiers").enemy(),
            ]),
        ]).flag("freeze").bg(colour::FREEZEBG),
        row("Freeze Duration", &[
            c("x {2:output:FreezeDurationMod}", &[
                bd("FreezeDurationMod"),
                bd("MainHand.FreezeDPS"),
                bd("OffHand.FreezeDPS"),
                bd("FreezeDPS"),
                ml(&["EnemyFreezeDuration", "EnemyAilmentDuration", "EnemyElementalAilmentDuration", "FreezeAsThoughDealing"]).label("Player modifiers").cfg("skill"),
                ml(&["SelfFreezeDuration", "SelfAilmentDuration", "SelfElementalAilmentDuration", "BuffExpireFaster", "HoarfrostFreezeDuration"]).label("Enemy modifiers").enemy(),
            ]),
        ]).flag("freeze").bg(colour::FREEZEBG),
        row("Brittle Effect Mod", &[
            c("x {2:output:BrittleEffectMod}", &[
                bd("BrittleEffectMod"),
                bd("MainHand.BrittleDPS"),
                bd("OffHand.BrittleDPS"),
                bd("BrittleDPS"),
                ml(&["EnemyBrittleEffect", "BrittleAsThoughDealing"]).label("Player modifiers").cfg("skill"),
                m("SelfBrittleEffect").label("Enemy modifiers").enemy(),
            ]),
        ]).flag("brittle").bg(colour::BRITTLEBG),
        row("Chance to Brittle", &[
            c("{0:output:BrittleChance}%", &[
                bd("MainHand.BrittleChance"),
                bd("OffHand.BrittleChance"),
                bd("BrittleChance"),
                m("EnemyBrittleChance").label("Player modifiers").cfg("skill"),
                m("SelfBrittleChance").label("Enemy modifiers").enemy(),
            ]),
        ]).flag("brittle").bg(colour::BRITTLEBG),
        row("Brittle Duration", &[
            c("{2:output:BrittleDuration}s", &[
                bd("MainHand.BrittleDuration"),
                bd("OffHand.BrittleDuration"),
                bd("BrittleDuration"),
                ml(&["EnemyBrittleDuration", "EnemyAilmentDuration", "EnemyElementalAilmentDuration"]).label("Player modifiers").cfg("skill"),
                ml(&["SelfBrittleDuration", "SelfAilmentDuration", "SelfElementalAilmentDuration", "BuffExpireFaster"]).label("Enemy modifiers").enemy(),
            ]),
        ]).flag("brittle").bg(colour::BRITTLEBG),
        row("Maximum Brittle", &[c("{0:output:MaximumBrittle}%", &[m("BrittleMax")])]).flag("brittle").bg(colour::BRITTLEBG),
        row("Current Brittle", &[
            c("{0:output:CurrentBrittle}%", &[
                m("BrittleVal").label("Configured Brittle").base().enemy(),
                m("BrittleOverride").label("Guaranteed Brittles").base(),
            ]),
        ]).have("CurrentBrittle").bg(colour::BRITTLEBG),
        row("Shock Effect Mod", &[
            c("x {2:output:ShockEffectMod}", &[
                bd("ShockEffectMod"),
                bd("MainHand.ShockDPS"),
                bd("OffHand.ShockDPS"),
                bd("ShockDPS"),
                ml(&["EnemyShockMagnitude", "AilmentMagnitude", "ShockAsThoughDealing"]).label("Player modifiers").cfg("skill").not_flag("attack"),
                ml(&["EnemyShockMagnitude", "AilmentMagnitude", "ShockAsThoughDealing"]).label("Main hand modifiers").cfg("weapon1").flag("weapon1Attack"),
                ml(&["EnemyShockMagnitude", "AilmentMagnitude", "ShockAsThoughDealing"]).label("Off hand modifiers").cfg("weapon2").flag("weapon2Attack"),
                m("SelfShockMagnitude").label("Enemy modifiers").enemy(),
            ]),
        ]).flag("shock").bg(colour::SHOCKBG),
        row("Chance to Shock", &[
            c("{0:output:ShockChance}%", &[
                bd("MainHand.ShockChance"),
                bd("OffHand.ShockChance"),
                bd("ShockChance"),
                m("EnemyShockChance").label("Player modifiers").cfg("skill"),
                m("SelfShockChance").label("Enemy modifiers").enemy(),
            ]),
        ]).flag("shock").bg(colour::SHOCKBG),
        row("Shock Duration", &[
            c("{2:output:ShockDuration}s", &[
                bd("MainHand.ShockDuration"),
                bd("OffHand.ShockDuration"),
                bd("ShockDuration"),
                ml(&["EnemyShockDuration", "EnemyAilmentDuration", "EnemyElementalAilmentDuration"]).label("Player modifiers").cfg("skill"),
                ml(&["SelfShockDuration", "SelfAilmentDuration", "SelfElementalAilmentDuration", "BuffExpireFaster"]).label("Enemy modifiers").enemy(),
            ]),
        ]).flag("shock").bg(colour::SHOCKBG),
        row("Maximum Shock", &[c("{0:output:MaximumShock}%", &[m("ShockMax")])]).flag("shock").bg(colour::SHOCKBG),
        row("Shock Stacks", &[c("{0:output:ShockStackCount}", &[])]).have("ShockStackCount").bg(colour::SHOCKBG),
        row("Current Shock", &[
            c("{0:output:CurrentShock}%", &[
                m("ShockVal").label("Configured Shock").base().enemy(),
                m("ShockOverride").label("Guaranteed Shocks").base(),
                m("DamageTakenByShock").label("Total Shock").cfg("skill").enemy(),
            ]),
        ]).have("CurrentShock").bg(colour::SHOCKBG),
        row("Sap Effect Mod", &[
            c("x {2:output:SapEffectMod}", &[
                bd("SapEffectMod"),
                bd("MainHand.SapDPS"),
                bd("OffHand.SapDPS"),
                bd("SapDPS"),
                ml(&["EnemySapEffect", "SapAsThoughDealing"]).label("Player modifiers").cfg("skill"),
                m("SelfSapEffect").label("Enemy modifiers").enemy(),
            ]),
        ]).flag("sap").bg(colour::SAPBG),
        row("Chance to Sap", &[
            c("{0:output:SapChance}%", &[
                bd("MainHand.SapChance"),
                bd("OffHand.SapChance"),
                bd("SapChance"),
                m("EnemySapChance").label("Player modifiers").cfg("skill"),
                m("SelfSapChance").label("Enemy modifiers").enemy(),
            ]),
        ]).flag("sap").bg(colour::SAPBG),
        row("Sap Duration", &[
            c("{2:output:SapDuration}s", &[
                bd("MainHand.SapDuration"),
                bd("OffHand.SapDuration"),
                bd("SapDuration"),
                ml(&["EnemySapDuration", "EnemyAilmentDuration", "EnemyElementalAilmentDuration"]).label("Player modifiers").cfg("skill"),
                ml(&["SelfSapDuration", "SelfAilmentDuration", "SelfElementalAilmentDuration", "BuffExpireFaster"]).label("Enemy modifiers").enemy(),
            ]),
        ]).flag("sap").bg(colour::SAPBG),
        row("Maximum Sap", &[c("{0:output:MaximumSap}%", &[m("SapMax")])]).flag("sap").bg(colour::SAPBG),
        row("Current Sap", &[
            c("{0:output:CurrentSap}%", &[m("SapVal").label("Configured Sap").base().enemy(), m("SapOverride").label("Guaranteed Saps").base()]),
        ]).have("CurrentSap").bg(colour::SAPBG),
        row("Freeze Buildup", &[
            c("{1:output:FreezeBuildupAvg}%", &[
                bd("FreezeBuildup"),
                ml(&["EnemyFreezeBuildup", "EnemyImmobilisationBuildup"]).label("Player modifiers").cfg("skill"),
                ml(&["PoiseThreshold", "EnemyFreezeThreshold", "FreezeBuildup", "ImmobilisationBuildup", "EnemyAilmentThreshold"]).label("Enemy modifiers").enemy(),
            ]),
        ]).have("FreezeBuildupAvg"),
        row("Electrocute Buildup", &[
            c("{1:output:ElectrocuteBuildupAvg}%", &[
                bd("ElectrocuteBuildup"),
                ml(&["EnemyElectrocuteBuildup", "EnemyImmobilisationBuildup"]).label("Player modifiers").cfg("skill"),
                ml(&["PoiseThreshold", "EnemyElectrocuteThreshold", "ElectrocuteBuildup", "ImmobilisationBuildup", "EnemyAilmentThreshold"]).label("Enemy modifiers").enemy(),
            ]),
        ]).have("ElectrocuteBuildupAvg"),
        row("Stun Buildup", &[
            c("{1:output:HeavyStunBuildupAvg}%", &[
                bd("HeavyStunBuildup"),
                ml(&["EnemyHeavyStunBuildup", "EnemyImmobilisationBuildup", "PhysicalHeavyStunBuildup"]).label("Player modifiers").cfg("skill"),
                ml(&["PoiseThreshold", "EnemyHeavyStunThreshold", "EnemyStunThreshold", "HeavyStunBuildup", "ImmobilisationBuildup", "StunBuildup"]).label("Enemy modifiers").enemy(),
            ]),
        ]).have("HeavyStunBuildupAvg"),
        row("Pin Buildup", &[
            c("{1:output:PinBuildupAvg}%", &[
                bd("PinBuildup"),
                ml(&["EnemyPinBuildup", "EnemyImmobilisationBuildup"]).label("Player modifiers").cfg("skill"),
                ml(&["PoiseThreshold", "EnemyPinThreshold", "PinBuildup", "ImmobilisationBuildup"]).label("Enemy modifiers").enemy(),
            ]),
        ]).have("PinBuildupAvg"),
    ]),
]);

pub(super) const MISC_EFFECTS: Section = sec(1, "MiscEffects", 1, colour::OFFENCE, &[
    sub("Other Effects", &[
        row("Stun Threshold", &[c("x {2:output:EnemyStunThresholdMod}", &[m("EnemyStunThreshold").cfg("skill")])]).flag("hit").not_flag("attack"),
        row("Stun Duration", &[
            c("{2:output:EnemyStunDuration}s", &[
                bd("EnemyStunDuration"),
                ml(&["EnemyStunDuration", "EnemyStunDurationOnCrit", "DoubleEnemyStunDurationChance"]).label("Player modifiers").cfg("skill"),
                ml(&["StunRecovery", "SelfDoubleStunDurationChance"]).label("Enemy modifiers").enemy(),
            ]),
        ]).flag("hit").not_flag("attack"),
        row("MH Stun Threshold", &[
            c("x {2:output:MainHand.EnemyStunThresholdMod}", &[m("EnemyStunThreshold").cfg("weapon1")]),
        ]).flag_list(&["hit", "weapon1Attack"]).bg(colour::MAINHANDBG),
        row("MH Stun Duration", &[
            c("{2:output:MainHand.EnemyStunDuration}s", &[
                bd("MainHand.EnemyStunDuration"),
                ml(&["EnemyStunDuration", "EnemyStunDurationOnCrit", "DoubleEnemyStunDurationChance"]).label("Player modifiers").cfg("weapon1"),
                ml(&["StunRecovery", "SelfDoubleStunDurationChance"]).label("Enemy modifiers").enemy(),
            ]),
        ]).flag_list(&["hit", "weapon1Attack"]).bg(colour::MAINHANDBG),
        row("OH Stun Threshold", &[
            c("x {2:output:OffHand.EnemyStunThresholdMod}", &[m("EnemyStunThreshold").cfg("weapon2")]),
        ]).flag_list(&["hit", "weapon2Attack"]).bg(colour::OFFHANDBG),
        row("OH Stun Duration", &[
            c("{2:output:OffHand.EnemyStunDuration}s", &[
                bd("OffHand.EnemyStunDuration"),
                ml(&["EnemyStunDuration", "EnemyStunDurationOnCrit", "DoubleEnemyStunDurationChance"]).label("Player modifiers").cfg("weapon2"),
                ml(&["StunRecovery", "SelfDoubleStunDurationChance"]).label("Enemy modifiers").enemy(),
            ]),
        ]).flag_list(&["hit", "weapon2Attack"]).bg(colour::OFFHANDBG),
        row("Knockback Chance", &[
            c("{0:output:KnockbackChance}%", &[
                m("EnemyKnockbackChance").label("Player modifiers").cfg("skill"),
                m("SelfKnockbackChance").label("Enemy modifiers").enemy(),
            ]),
        ]).have("KnockbackChance"),
        row("Knockback Dist.", &[
            c("{0:output:KnockbackDistance}", &[bd("KnockbackDistance"), m("EnemyKnockbackDistance").cfg("skill")]),
        ]).have("KnockbackChance"),
        row("MH K.B. Chance", &[
            c("{0:output:MainHand.KnockbackChance}%", &[
                m("EnemyKnockbackChance").label("Player modifiers").cfg("weapon1"),
                m("SelfKnockbackChance").label("Enemy modifiers").enemy(),
            ]),
        ]).have("MainHand.KnockbackChance").bg(colour::MAINHANDBG),
        row("MH K.B. Dist.", &[
            c("{0:output:MainHand.KnockbackDistance}", &[bd("MainHand.KnockbackDistance"), m("EnemyKnockbackDistance").cfg("weapon1")]),
        ]).have("MainHand.KnockbackChance").bg(colour::MAINHANDBG),
        row("OH K.B. Chance", &[
            c("{0:output:OffHand.KnockbackChance}%", &[
                m("EnemyKnockbackChance").label("Player modifiers").cfg("weapon2"),
                m("SelfKnockbackChance").label("Enemy modifiers").enemy(),
            ]),
        ]).have("OffHand.KnockbackChance").bg(colour::OFFHANDBG),
        row("OH K.B. Dist.", &[
            c("{0:output:OffHand.KnockbackDistance}", &[bd("OffHand.KnockbackDistance"), m("EnemyKnockbackDistance").cfg("weapon2")]),
        ]).have("OffHand.KnockbackChance").bg(colour::OFFHANDBG),
        row("Presence Mod", &[c("{2:output:PresenceMod}", &[bd("PresenceMod"), m("PresenceRadius").cfg("skill")])]).have("PresenceMod"),
        row("Presence Radius", &[
            c("{1:output:PresenceRadiusMetres}m", &[bd("PresenceRadius"), m("PresenceArea").cfg("skill")]),
        ]).have("PresenceRadius"),
        row("Surrounded Mod", &[c("{2:output:SurroundedMod}", &[bd("SurroundedMod"), m("SurroundedRadius").cfg("skill")])]).have("SurroundedMod"),
        row("Surrounded Radius", &[
            c("{1:output:SurroundedRadiusMetres}m", &[bd("SurroundedRadius"), m("SurroundedArea").cfg("skill")]),
        ]).have("SurroundedRadius"),
        row("Chance to Blind", &[c("{0:mod:1}%", &[m("BlindChance").base().cfg("skill")])]),
        row("Chance to Daze", &[c("{0:mod:1}%", &[m("DazeChance").base().cfg("skill")])]),
        row("Chance to Rearm", &[c("{2:mod:1}%", &[m("HazardRearmChance").base().cfg("skill")])]).have("HazardRearmChance"),
        row("Inc. Quiver Effect", &[c("{0:mod:1}%", &[m("EffectOfBonusesFromQuiver").inc().cfg("skill")])]),
        row("Inc. Item Quantity", &[c("{0:mod:1}%", &[m("LootQuantity").inc().cfg("skill")])]),
        row("IIQ for Normal Mobs", &[
            c("{0:output:LootQuantityNormalEnemies}%", &[ml(&["LootQuantityNormalEnemies", "LootQuantity"])]),
        ]).have("LootQuantityNormalEnemies"),
        row("Inc. Item Rarity", &[c("{0:mod:1}%", &[m("LootRarity").inc().cfg("skill")])]),
        row("IIR for Magic Mobs", &[
            c("{0:output:LootRarityMagicEnemies}%", &[ml(&["LootRarityMagicEnemies", "LootRarity"])]),
        ]).have("LootRarityMagicEnemies"),
        row("Culling Strike", &[
            c("{2:output:CullPercent}%", &[bd("CullingStrike"), ml(&["CullPercent", "CriticalCullPercent"])]),
        ]).have("CullPercent"),
        row("Enemy Life Recovery", &[c("{0:output:EnemyLifeRegen}%", &[m("LifeRegen").inc().enemy()])]).have("EnemyLifeRegen"),
        row("Enemy Mana Recovery", &[c("{0:output:EnemyManaRegen}%", &[m("ManaRegen").inc().enemy()])]).have("EnemyManaRegen"),
        row("Enemy ES Recovery", &[c("{0:output:EnemyEnergyShieldRegen}%", &[m("EnergyShieldRegen").inc().enemy()])]).have("EnemyEnergyShieldRegen"),
        row("MS While Casting", &[
            c("{1:output:MovementSpeedWhileUsingSkillPercent}%", &[
                bd("MovementSpeedWhileUsingSkill"),
                ml(&["SkillMovementSpeed", "MovementSpeedPenalty"]).cfg("skill"),
            ]),
        ]),
    ]),
]);
