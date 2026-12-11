-- Item data (c) Grinding Gear Games

return {
-- Boots: Armour
[[
Atziri's Step
Cinched Boots
Source: Drops from unique{Atziri's Vault} in normal{Vaal Temple}
League: Fate of the Vaal
UniqueMovementVelocity27
UniqueLocalIncreasedEvasionRatingPercent34
UniqueIncreasedLife55
UniqueEvasionAppliesToDeflection4
UniqueDeflectDamagePrevented1
UniqueCannotBeLightStunnedByDeflectedHits1
]],[[
Birth of Fury
Stone Greaves
Version: Pre 0.1.1
Version: Pre 1.0.0
Version: Current
Implicits: 1
{version:3}Grants Skill: Flamewalker
{version:1}UniqueMovementVelocity20[15,15]
{version:2,3}UniqueMovementVelocity20
UniqueIncreasedLife34
{version:1}UniqueFireResist21[10,20]
{version:2,3}UniqueFireResist21
{version:1,2}Drop Ignited Ground while moving, which lasts 8 seconds and Ignites as though dealing Fire Damage equal to 10% of your maximum Life
{version:3}+(40-60) to Armour
{version:3}25% of Armour applies to Fire Damage
{version:3}Flammability cannot be inflicted on you
]],[[
Corpsewade
Iron Greaves
UniqueMovementVelocity4
UniqueLocalIncreasedPhysicalDamageReductionRatingPercent9
UniqueStrength11
UniqueTriggerDecomposeOnStep1
]],[[
The Infinite Pursuit
Bronze Greaves
Version: Pre 0.1.1
Version: Pre 1.0.0
Version: Current
Implicits: 1
{version:3}Grants Skill: Bonespear Field
{version:1,2}10% increased Movement Speed
UniqueLocalIncreasedPhysicalDamageReductionRatingPercent16
UniqueIncreasedLife23
{version:1,2}UniqueAilmentChanceRecieved1
{version:1}UniqueMovementVelocityWithAilment1[20,20]
{version:2}UniqueMovementVelocityWithAilment1[25,25]
{version:3}UniqueMovementVelocity9
{version:3}(10-20)% increased Hazard Critical Hit Chance
{version:3}50% increased Hazard Critical Hit Damage Bonus
]],[[
Legionstride
Rough Greaves
Version: Pre 0.1.1
Version: Pre 1.0.0
Version: Current
{version:1}UniqueLocalIncreasedPhysicalDamageReductionRatingPercent4
{version:2,3}UniqueLocalIncreasedPhysicalDamageReductionRating4
{version:1}UniqueStunThreshold5[30,50]
{version:2,3}UniqueStunThreshold5
UniqueRangedAttackDamageTaken1
UniqueBlockPercent1
{version:3}20% increased Movement Speed while Sprinting
{version:3}100% increased Block chance while Sprinting
]],[[
Trampletoe
Trimmed Greaves
Version: Pre 0.1.1
Version: Pre 1.0.0
Version: Current
{version:1}UniqueMovementVelocity5[10,10]
{version:2}UniqueMovementVelocity5[15,15]
UniqueLocalIncreasedPhysicalDamageReductionRatingPercent10
UniqueReducedLocalAttributeRequirements4
UniqueOverkillDamagePhysical1
{version:3}UniqueMovementVelocity5
]],
-- Boots: Evasion
[[
Briarpatch
Laced Boots
Variant: Pre 0.1.1
Variant: Current
UniqueMovementVelocity19
UniqueIncreasedLife33
UniqueStunThreshold15
{variant:1}UniqueThornsCriticalStrikeChance1[15,15]
{variant:2}UniqueThornsCriticalStrikeChance1
{variant:2}UniqueAttackerTakesDamage4
]],[[
Bushwhack
Lizardscale Boots
UniqueMovementVelocity10
UniqueLocalIncreasedEvasionRatingPercent10
UniqueDexterity16
UniquePhysicalDamagePin1
]],[[
Gamblesprint
Embossed Boots
Variant: Pre 0.1.1
Variant: Current
UniqueLocalIncreasedEvasionRatingPercent13
{variant:2}UniqueItemFoundRarityIncrease18
UniqueDexterity20
{variant:1}UniqueLightningResist11[5,15]
{variant:2}UniqueLightningResist11
UniqueRandomMovementVelocityOnHit1
]],[[
Thunderstep
Steeltoe Boots
Version: Pre 0.1.1
Version: Pre 1.0.0
Version: Current
Implicits: 1
{version:3}Grants Skill: Thunderous Impact
{version:1}UniqueMovementVelocity2[10,15]
{version:2}UniqueMovementVelocity2[10,20]
{version:1,2}UniqueLocalIncreasedEvasionRatingPercent3[40,60]
UniqueMaximumLightningResist1
{version:1}UniqueLightningResist6[25,35]
{version:2,3}UniqueLightningResist6
{version:3}UniqueMovementVelocity2
{version:3}UniqueLocalIncreasedEvasionRatingPercent3
{version:3}+(10-15) to Dexterity
{version:3}Skills which leap into the air Trigger Thunderous Impact when you land
]],
-- Boots: Energy Shield
[[
Bones of Ullr
Lattice Sandals
Variant: Pre 0.1.1
Variant: Pre 0.3.0
Variant: Current
{variant:3}UniqueMovementVelocity25
UniqueLocalIncreasedEnergyShieldPercent5
{variant:1}UniqueIncreasedLife8[25,25]
{variant:2,3}UniqueIncreasedLife8
{variant:1}UniqueIncreasedMana6[25,25]
{variant:2}UniqueIncreasedMana6
{variant:1,2}UniqueUndeadMinionReservation1[-20,-20]
{variant:3}UniqueUndeadMinionReservation1
]],[[
Luminous Pace
Straw Sandals
Variant: Pre 0.1.1
Variant: Current
UniqueMovementVelocity7
{variant:2}UniqueLocalIncreasedEnergyShield12
UniqueIntelligence15
UniqueEnergyShieldRechargeRate1
UniqueEnergyShieldDelay3
]],[[
Wanderlust
Wrapped Sandals
UniqueMovementVelocity11
UniqueLocalIncreasedEnergyShield6
UniqueDexterity21
UniqueNoSlowPotency1
]],[[
Windscream
Feathered Sandals
Version: Pre 0.1.1
Version: Pre 1.0.0
Version: Current
{version:1}UniqueMovementVelocity14[10,15]
{version:2}UniqueMovementVelocity14[10,20]
UniqueLocalIncreasedEnergyShieldPercent15
UniqueIntelligence23
{version:2,3}UniqueCurseCastSpeed1
UniqueCurseNoActivationDelay1
{version:3}UniqueMovementVelocity14
Whispers of Doom
]],[[
Wondertrap
Silk Slippers
Variant: Pre 0.1.1
Variant: Current
{variant:1}UniqueMovementVelocity3[5,15]
{variant:2}UniqueMovementVelocity3
{variant:2}UniqueLocalIncreasedEnergyShield13
{variant:1}UniqueStrength9[5,15]
{variant:2}UniqueStrength9
{variant:1}UniqueDexterity9[5,15]
{variant:2}UniqueDexterity9
{variant:1}UniqueIntelligence8[5,15]
{variant:2}UniqueIntelligence8
UniqueItemRarityOnLowLife1
]],
-- Boots: Armour/Evasion
[[
Darkray Vectors
Braced Sabatons
UniqueLocalIncreasedArmourAndEvasion6
UniqueLightningResist4
UniqueLightRadius6
UniqueMovementVelocityPerFrenzyCharge1
UniqueMaximumFrenzyCharges1
]],[[
The Knight-errant
Mail Sabatons
Version: Pre 0.1.1
Version: Pre 1.0.0
Version: Current
UniqueMovementVelocity1
UniqueLocalIncreasedArmourAndEvasion3
{version:1,2}UniqueStunThreshold2
{version:1,2}UniqueIronReflexes1
{version:2}UniqueAilmentThreshold1
{version:3}UniqueStunAndAilmentThreshold1
{version:3}UniqueGainValourPerMetreTravelled1
{version:3}UniqueAlternatingArmourAndEvasion1
]],[[
Obern's Bastion
Stacked Sabatons
Version: Pre 1.0.0
Version: Current
Implicits: 1
{version:2}Grants Skill: Bastion of Light
UniqueLocalIncreasedArmourAndEvasion18
UniqueLifeRegeneration8
UniqueStunRecovery1
UniqueReducedChillDuration1
UniqueReducedFreezeDuration1
UniqueReducedShockDuration1
]],[[
Shankgonne
Covered Sabatons
League: Rise of the Abyssal
BlackPowderBlitzUnique__1
UniqueLocalIncreasedArmourAndEvasion31
UniqueItemFoundRarityIncrease23
UniqueFireResist35
UniqueArmourAppliesToDeflection1
UniqueStunThreshold20
UniqueCannotSprint1
]],
-- Boots: Armour/Energy Shield
[[
Decree of Flight
Ancient Leggings
League: Runes of Aldur
UniqueMovementVelocity29
UniqueLocalIncreasedArmourAndEnergyShield27
UniqueDodgeRollSpeed1
UniqueGuardFromMissingEnergyShieldOnDodge1
UniqueMaximumGuardBasedOnEnergyShield1
UniqueDivineFlight1
]],[[
Wake of Destruction
Secured Leggings
Variant: Pre 0.1.1
Variant: Current
{variant:2}UniqueMovementVelocity24
UniqueLocalIncreasedArmourAndEnergyShield1
UniqueAddedLightningDamage1
UniqueShockedGroundWhileMoving1
]],
-- Boots: Evasion/Energy Shield
[[
Beetlebite
Threaded Shoes
Version: Pre 1.0.0
Version: Current
Source: Drops in Act 2
Implicits: 1
{version:2}Grants Skill: Beetle Swarm
{version:1}(20-30)% increased Movement Speed
UniqueLocalIncreasedEvasionAndEnergyShield13
UniqueAggravateBleedOnPresence1
{version:2}UniqueMovementVelocity21
50% chance to Knock Back Bleeding Enemies
Adds (5-7) to (10-14) Physical Damage to Attacks
]],[[
Ghostmarch
Threaded Shoes
Variant: Pre 0.4.0.
Variant: Current
{variant:2}UniqueMovementVelocity28
UniqueLocalIncreasedEvasionAndEnergyShield7
UniqueIncreasedMana10
UniqueChaosResist1
UniqueDodgeRollPhasing1
]],[[
Powertread
Hunting Shoes
Version: Pre 0.1.1
Version: Pre 0.4.0
Version: Pre 1.0.0
Version: Current
Implicits: 1
{version:4}Grants Skill: Power Leylines
{version:1,2}UniqueMovementVelocity17[10,15]
{version:3,4}UniqueMovementVelocity17
UniqueLocalIncreasedEvasionAndEnergyShield11
UniqueIntelligence26
UniqueMaximumPowerCharges1
{version:1}UniqueCriticalMultiplierPerPowerCharge1[8,8]
{version:2,3}12% increased Critical Damage Bonus per Power Charge
{version:4}20% chance for Remnants to be Power Charge Remnants instead
]],
-- Boots: Armour/Evasion/Energy Shield
[[
Ab Aeterno
Grand Cuisses
Source: Drops from unique{Arbiter of Ash} in normal{The Burning Monolith}
Version: Pre 0.4.0
Version: Pre 0.5.0
Version: Pre 1.0.0
Version: Current
{version:1,2,3}UniqueMovementVelocity22[15,30]
{version:4}UniqueMovementVelocity22[30,30]
{version:1}UniqueLocalArmourAndEvasionAndEnergyShield4[60,80]
{version:2}UniqueLocalArmourAndEvasionAndEnergyShield4[100,150]
{version:3,4}UniqueLocalArmourAndEvasionAndEnergyShield4
UniqueDodgeRollAvoidAllDamage1
{version:1,2}UniqueSpeedPerDodgeRoll20Seconds1
{version:3,4}UniqueOverencumbranceOnDodge1
{version:3,4}UniqueUnaffectedBySlowsWhileSprinting1
]],
}
