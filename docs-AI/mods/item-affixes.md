# Item Affixes (ModItem.lua)

[← Back to index](../README.md)


Source: [`src/Data/ModItem.lua`](../../src/Data/ModItem.lua) — 2672 mod entries in 608 prefix/suffix groups. Entry types: Prefix ×1480, Suffix ×1192.

Each entry has: `type` (Prefix/Suffix), `affix` name, one or more stat lines, `statOrder`, `level` (minimum item level), `group` (only one mod per group per item), `weightKey`/`weightVal` (spawn weights by base tag — the first key matching the base's tags wins), `modTags` and `tradeHashes`.

Per-category affix lists are on each equipment page. This page lists every group once.

| Type | Group | Tiers | Level | Spawns on tags | Highest tier text |
|---|---|---|---|---|---|
| Prefix | AbyssTargetMod | 1 | 1–1 | (essence/special only) | Bears the Mark of the Abyssal Lord |
| Prefix | AccuracyAttackSpeedHybrid | 1 | 65–65 | (essence/special only) | +(327-427) to Accuracy Rating / (5-8)% increased Attack Speed |
| Prefix | AccuracyCritChanceHybrid | 1 | 65–65 | (essence/special only) | +(327-427) to Accuracy Rating / (5-8)% increased Critical Hit Chance |
| Prefix | AddedColdDamagePerFrenzyCharge | 2 | 63–63 | (essence/special only) | 8 to 12 Added Cold Damage per Frenzy Charge |
| Prefix | AdditionalPierce | 1 | 1–1 | (essence/special only) | Projectiles Pierce an additional Target |
| Prefix | AilmentEffect | 2 | 45–75 | decay | (26-32)% increased Magnitude of Ailments you inflict |
| Prefix | AilmentThresholdAndIncreasedAilmentThreshold | 2 | 1–1 | (essence/special only) | +(260-350) to Ailment Threshold / (26-35)% increased Elemental Ailment Threshold |
| Prefix | AllDefences | 1 | 72–72 | (essence/special only) | (20-30)% increased Global Armour, Evasion and Energy Shield |
| Prefix | AllFlaskChargeGeneration | 5 | 1–75 | belt | Flasks gain (0.57-0.62) charges per Second |
| Prefix | AlliesInPresenceAddedChaosDamage | 9 | 1–75 | (essence/special only) | Allies in your Presence deal (24-29) to (38-47) added Attack Chaos Damage |
| Prefix | AlliesInPresenceAddedColdDamage | 9 | 1–75 | sceptre | Allies in your Presence deal (21-24) to (32-37) added Attack Cold Damage |
| Prefix | AlliesInPresenceAddedFireDamage | 9 | 1–75 | sceptre | Allies in your Presence deal (25-29) to (39-45) added Attack Fire Damage |
| Prefix | AlliesInPresenceAddedLightningDamage | 9 | 1–75 | sceptre | Allies in your Presence deal (1-4) to (60-71) added Attack Lightning Damage |
| Prefix | AlliesInPresenceAddedPhysicalDamage | 9 | 1–75 | sceptre | Allies in your Presence deal (12-19) to (22-32) added Attack Physical Damage |
| Prefix | AlliesInPresenceAllDamage | 8 | 1–82 | sceptre | Allies in your Presence deal (105-119)% increased Damage |
| Prefix | AlliesInPresenceIncreasedAccuracy | 8 | 1–67 | (essence/special only) | Allies in your Presence have +(347-450) to Accuracy Rating |
| Prefix | AnaemiaOnHit | 1 | 1–1 | (essence/special only) | Inflict Anaemia on Hit, increasing additional Life Loss from Corrupted Blood by (2-3)% |
| Prefix | ArcaneSurgeEffect | 4 | 24–79 | genesis_tree_caster | (33-39)% increased effect of Arcane Surge on you |
| Prefix | ArchonEffect | 1 | 1–1 | (essence/special only) | (20-39)% increased effect of Archon Buffs on you |
| Prefix | ArmourBreakEffect | 3 | 45–75 | berserking | (40-60)% increased effect of Fully Broken Armour |
| Prefix | ArmourEnchantmentHeistResistanceModifierEffect | 1 | 65–65 | (essence/special only) | (20-30)% increased Explicit Resistance Modifier magnitudes |
| Prefix | AttackDamage | 5 | 4–81 | (essence/special only) | (30-34)% increased Attack Damage |
| Prefix | AttackDamageAndBaseMaximumMana | 1 | 1–1 | (essence/special only) | +(36-42) to maximum Mana / (15-35)% increased Attack Damage |
| Prefix | AttackDamageGainedAsCold | 9 | 1–1 | (essence/special only) | Attacks Gain (21-23)% of Damage as Extra Cold Damage |
| Prefix | AttackDamageGainedAsFire | 9 | 1–1 | (essence/special only) | Attacks Gain (21-23)% of Damage as Extra Fire Damage |
| Prefix | AttackDamageGainedAsLightning | 9 | 1–1 | (essence/special only) | Attacks Gain (21-23)% of Damage as Extra Lightning Damage |
| Prefix | AttackDamageGainedAsPhysical | 9 | 1–1 | (essence/special only) | Attacks Gain (21-23)% of Damage as Extra Physical Damage |
| Prefix | AttackDamageOnLowLife | 1 | 1–1 | (essence/special only) | (20-30)% increased Attack Damage while on Low Life |
| Prefix | AttackerTakesDamageNoRange | 3 | 58–82 | (essence/special only) | Reflects (151-200) Physical Damage to Melee Attackers |
| Prefix | AttacksBlindOnHitChance | 9 | 1–1 | (essence/special only) | (36-38)% chance to Blind Enemies on Hit with Attacks |
| Prefix | BaseLifeAndMana | 1 | 65–65 | soul | +(19-189) to maximum Life / +(19-189) to maximum Mana |
| Prefix | BaseSpirit | 8 | 16–78 | amulet, body_armour | +(57-61) to Spirit |
| Prefix | BeltFlaskLifeRecoveryRate | 13 | 1–82 | belt | (32-35)% increased Flask Life Recovery rate |
| Prefix | BeltFlaskManaRecoveryRate | 9 | 5–82 | belt | (21-25)% increased Flask Mana Recovery rate |
| Prefix | BeltIncreasedCharmDuration | 5 | 8–75 | belt | (28-33)% increased Charm Effect Duration |
| Prefix | BleedDotMultiplier | 2 | 45–75 | decay | (30-42)% increased Magnitude of Bleeding you inflict |
| Prefix | ChaosDamage | 3 | 62–82 | (essence/special only) | Adds (23-37) to (49-61) Chaos Damage to Attacks |
| Prefix | ChaosDamageWeaponPrefix | 16 | 2–81 | (essence/special only) | (209-238)% increased Chaos Damage |
| Prefix | ColdDamage | 9 | 1–75 | gloves, quiver, ring | Adds (21-24) to (32-37) Cold damage to Attacks |
| Prefix | ColdDamageAsPortionOfDamage | 1 | 1–1 | (essence/special only) | Gain (10-20)% of Physical Damage as Extra Cold Damage |
| Prefix | ColdDamageIfColdInfusionCollectedLast8Seconds | 1 | 1–1 | (essence/special only) | (41-59)% increased Cold Damage if you've collected a Cold Infusion in the past 8 seconds |
| Prefix | ColdDamagePercentage | 6 | 8–75 | ring | (35-40)% increased Cold Damage |
| Prefix | ColdDamageWeaponPrefix | 16 | 2–81 | (essence/special only) | (209-238)% increased Cold Damage |
| Prefix | ColdResistancePenetration | 13 | 10–82 | (essence/special only) | Damage Penetrates (15-16)% Cold Resistance |
| Prefix | CriticalHitChanceAgainstMarkedEnemies | 2 | 1–1 | (essence/special only) | (45-55)% increased Critical Hit Chance against Marked Enemies |
| Prefix | CurseEffectiveness | 4 | 31–77 | genesis_tree_caster | (10-12)% increased Curse Magnitudes |
| Prefix | DamageGainedAsChaos | 14 | 5–80 | (essence/special only) | Gain (55-60)% of Damage as Extra Chaos Damage |
| Prefix | DamageGainedAsChaosWhileMissingRunicWard | 2 | 25–25 | (essence/special only) | Gain (42-52)% of Damage as Extra Chaos Damage while you are missing Runic Ward |
| Prefix | DamageGainedAsCold | 12 | 5–80 | staff, wand | Gain (55-60)% of Damage as Extra Cold Damage |
| Prefix | DamageGainedAsColdWhileMissingRunicWard | 2 | 25–25 | (essence/special only) | Gain (42-52)% of Damage as Extra Cold Damage while you are missing Runic Ward |
| Prefix | DamageGainedAsFire | 12 | 5–80 | staff, wand | Gain (55-60)% of Damage as Extra Fire Damage |
| Prefix | DamageGainedAsFireWhileMissingRunicWard | 2 | 25–25 | (essence/special only) | Gain (42-52)% of Damage as Extra Fire Damage while you are missing Runic Ward |
| Prefix | DamageGainedAsLightning | 12 | 5–80 | staff, wand | Gain (55-60)% of Damage as Extra Lightning Damage |
| Prefix | DamageGainedAsLightningWhileMissingRunicWard | 2 | 25–25 | (essence/special only) | Gain (42-52)% of Damage as Extra Lightning Damage while you are missing Runic Ward |
| Prefix | DamageRemovedFromManaBeforeLife | 5 | 1–77 | genesis_tree_caster | (13-15)% of Damage is taken from Mana before Life |
| Prefix | DamageRemovedFromSpectres | 1 | 1–1 | (essence/special only) | 5% of Damage from Hits is taken from your Spectres' Life before you |
| Prefix | DamageWithBowSkills | 6 | 1–81 | quiver | (41-45)% increased Damage with Bow Skills |
| Prefix | DamageasExtraCold | 2 | 72–72 | (essence/special only) | Gain (25-33)% of Damage as Extra Cold Damage |
| Prefix | DamageasExtraFire | 2 | 72–72 | (essence/special only) | Gain (25-33)% of Damage as Extra Fire Damage |
| Prefix | DamageasExtraLightning | 2 | 72–72 | (essence/special only) | Gain (25-33)% of Damage as Extra Lightning Damage |
| Prefix | DamageasExtraPhysical | 2 | 72–72 | (essence/special only) | Gain (25-33)% of Damage as Extra Physical Damage |
| Prefix | DestructionInfluenceCriticalModifierEffect | 1 | 65–65 | (essence/special only) | (20-30)% increased Explicit Critical Modifier magnitudes |
| Prefix | DestructionInfluenceSpeedModifierEffect | 1 | 65–65 | (essence/special only) | (25-30)% increased Explicit Speed Modifier magnitudes |
| Prefix | DodgeRollDistance | 2 | 45–78 | chronomancy | +(0.4-0.5) metres to Dodge Roll distance |
| Prefix | ElementalPenetration | 1 | 45–45 | (essence/special only) | Damage Penetrates (9-15)% Elemental Resistances |
| Prefix | EnemiesDestroyedOnKillAndBurningEnemiesExplodeOnKillChance | 2 | 1–1 | (essence/special only) | Enemies killed by your Hits are destroyed / Burning Enemies you kill have a (16-20)% chance to Explode, dealing a / tenth of their maximum Life as Fire Damage |
| Prefix | EnemiesDyingInPresenceRecoverMana | 1 | 1–1 | (essence/special only) | Recover (2-6)% of your maximum Mana when an Enemy dies in your Presence |
| Prefix | EnemiesExplodeOnDeathPhysicalChance | 2 | 1–1 | (essence/special only) | Enemies you kill have a (16-20)% chance to explode, dealing a tenth of their maximum Life as Physical damage |
| Prefix | EnemiesTakeIncreasedDamagePerAilmentType | 2 | 1–1 | (essence/special only) | Enemies take (11-15)% increased Damage for each Elemental Ailment type among / your Ailments on them |
| Prefix | EnergyShield | 10 | 1–80 | amulet, genesis_tree_caster | +(80-89) to maximum Energy Shield |
| Prefix | EssenceSpellSkillLevel | 2 | 72–72 | (essence/special only) | +3 to Level of all Spell Skills |
| Prefix | EvasionRating | 9 | 1–70 | ring | +(203-233) to Evasion Rating |
| Prefix | ExplodeOnKillChaos | 2 | 1–1 | (essence/special only) | Enemies you kill have a (9-12)% chance to explode, dealing a quarter of their maximum Life as Chaos damage |
| Prefix | FasterAilmentDamage | 2 | 45–75 | decay | Damaging Ailments deal damage (14-20)% faster |
| Prefix | FireDamage | 9 | 1–75 | gloves, quiver, ring | Adds (25-29) to (37-45) Fire damage to Attacks |
| Prefix | FireDamageAsPortionOfDamage | 2 | 63–63 | (essence/special only) | Gain 15% of Physical Damage as Extra Fire Damage |
| Prefix | FireDamageIfFireInfusionCollectedLast8Seconds | 1 | 1–1 | (essence/special only) | (41-59)% increased Fire Damage if you've collected a Fire Infusion in the past 8 seconds |
| Prefix | FireDamagePercentage | 6 | 8–75 | ring | (35-40)% increased Fire Damage |
| Prefix | FireDamageWeaponPrefix | 16 | 2–81 | (essence/special only) | (209-238)% increased Fire Damage |
| Prefix | FireResistancePenetration | 11 | 26–82 | (essence/special only) | Damage Penetrates (15-16)% Fire Resistance |
| Prefix | FishingLineStrength | 1 | 1–1 | fishing_rod | (20-40)% increased Fishing Line Strength |
| Prefix | FishingLureType | 1 | 1–1 | fishing_rod | Rhoa Feather Lure |
| Prefix | FishingPoolConsumption | 1 | 1–1 | fishing_rod | (15-30)% reduced Fishing Pool Consumption |
| Prefix | FocusMoreSpellDamage | 5 | 1–55 | focus | (20-21)% more Spell Damage |
| Prefix | GlobalEnergyShieldPercent | 7 | 2–75 | amulet | (45-50)% increased maximum Energy Shield |
| Prefix | GlobalEvasionRatingPercent | 7 | 2–77 | amulet | (45-50)% increased Evasion Rating |
| Prefix | GlobalIncreaseChaosSpellSkillGemLevelWeapon | 9 | 2–78 | staff, wand | +5 to Level of all Chaos Spell Skills |
| Prefix | GlobalIncreaseColdSpellSkillGemLevelWeapon | 9 | 2–78 | staff, wand | +5 to Level of all Cold Spell Skills |
| Prefix | GlobalIncreaseFireSpellSkillGemLevelWeapon | 9 | 2–78 | staff, wand | +5 to Level of all Fire Spell Skills |
| Prefix | GlobalIncreaseLightningSpellSkillGemLevelWeapon | 9 | 2–78 | staff, wand | +5 to Level of all Lightning Spell Skills |
| Prefix | GlobalIncreaseMinionSpellSkillGemLevelWeapon | 4 | 2–78 | sceptre | +4 to Level of all Minion Skills |
| Prefix | GlobalIncreasePhysicalSpellSkillGemLevelWeapon | 9 | 2–78 | staff, wand | +5 to Level of all Physical Spell Skills |
| Prefix | GlobalIncreaseSpellSkillGemLevel | 1 | 33–33 | focus | +1 to Level of all Spell Skills |
| Prefix | GlobalIncreaseSpellSkillGemLevelWeapon | 7 | 5–78 | staff, wand | +4 to Level of all Spell Skills |
| Prefix | GlobalMaximumRunicWard | 1 | 13–13 | (essence/special only) | +(37-49) to maximum Runic Ward |
| Prefix | GlobalPhysicalDamageReductionRatingPercent | 7 | 2–75 | amulet | (45-50)% increased Armour |
| Prefix | GlobalRunicWardPercent | 1 | 13–13 | (essence/special only) | (6-10)% increased maximum Runic Ward |
| Prefix | GloryGeneration | 2 | 45–75 | berserking | (50-85)% increased Glory generation |
| Prefix | HandWrapsAttackDamageOnLowMana | 9 | 1–1 | (essence/special only) | (26-27)% more Attack damage while on Low Mana |
| Prefix | HandWrapsDamageTakenOnLowLife | 13 | 1–1 | (essence/special only) | 17% less damage taken while on Low Life |
| Prefix | HandWrapsMoreGlobalEvasionEnergyShield | 50 | 1–1 | (essence/special only) | (21-22)% more Global Evasion Rating and Energy Shield |
| Prefix | IgniteEffect | 2 | 45–75 | decay | (35-50)% increased Ignite Magnitude |
| Prefix | IncreasedAccuracy | 9 | 1–76 | amulet, gloves, helmet, quiver, ring | +(451-550) to Accuracy Rating |
| Prefix | IncreasedChaosDamage | 6 | 8–75 | ring | (35-40)% increased Chaos Damage |
| Prefix | IncreasedLife | 13 | 1–80 | amulet, belt, body_armour, boots, gloves, helmet, ring, shield | +(225-250) to maximum Life |
| Prefix | IncreasedMana | 25 | 1–82 | amulet, belt, boots, focus, gloves, helmet, ring, sceptre, staff, wand | +(180-189) to maximum Mana |
| Prefix | IncreasedWeaponElementalDamagePercent | 12 | 4–81 | bow, one_hand_weapon, two_hand_weapon | (120-139)% increased Elemental Damage with Attacks |
| Prefix | ItemFoundRarityIncreasePrefix | 5 | 10–81 | amulet, helmet, ring | (23-25)% increased Rarity of Items found |
| Prefix | LifeLeechLocalPermyriad | 7 | 1–82 | (essence/special only) | Leeches (1.1-1.3)% of Physical Damage as Life |
| Prefix | LifeOnHitIfCritRecently | 1 | 1–1 | (essence/special only) | Gain (16-24) Life per Enemy Hit with Attacks if you have dealt a Critical Hit Recently |
| Prefix | LightningDamage | 9 | 1–75 | gloves, quiver, ring | Adds (1-4) to (60-71) Lightning damage to Attacks |
| Prefix | LightningDamageIfLightningInfusionCollectedLast8Seconds | 1 | 1–1 | (essence/special only) | (41-59)% increased Lightning Damage if you've collected a Lightning Infusion in the past 8 seconds |
| Prefix | LightningDamagePercentage | 6 | 8–75 | ring | (35-40)% increased Lightning Damage |
| Prefix | LightningDamageWeaponPrefix | 16 | 2–81 | (essence/special only) | (209-238)% increased Lightning Damage |
| Prefix | LightningResistancePenetration | 9 | 42–82 | (essence/special only) | Damage Penetrates (15-16)% Lightning Resistance |
| Prefix | LocalAccuracyRating | 10 | 8–82 | ranged, weapon | +(551-650) to Accuracy Rating |
| Prefix | LocalArmourAndEnergyShield | 8 | 2–75 | body_armour, shield, str_int_armour | (101-110)% increased Armour and Energy Shield |
| Prefix | LocalArmourAndEnergyShieldAndStunThreshold | 6 | 10–74 | str_int_armour | (39-42)% increased Armour and Energy Shield / +(95-136) to Stun Threshold |
| Prefix | LocalArmourAndEvasion | 8 | 2–75 | body_armour, shield, str_dex_armour | (101-110)% increased Armour and Evasion |
| Prefix | LocalArmourAndEvasionAndEnergyShield | 8 | 2–75 | str_dex_int_armour | (101-110)% increased Armour, Evasion and Energy Shield |
| Prefix | LocalArmourAndEvasionAndStunThreshold | 6 | 10–74 | str_dex_armour | (39-42)% increased Armour and Evasion / +(95-136) to Stun Threshold |
| Prefix | LocalArmourAndStunThreshold | 6 | 10–74 | str_armour | (39-42)% increased Armour / +(95-136) to Stun Threshold |
| Prefix | LocalBaseArmourAndEnergyShield | 8 | 1–75 | str_dex_int_armour, str_int_armour | +(150-170) to Armour / +(43-48) to maximum Energy Shield |
| Prefix | LocalBaseArmourAndEvasionRating | 8 | 1–75 | str_dex_armour, str_dex_int_armour | +(150-170) to Armour / +(142-161) to Evasion Rating |
| Prefix | LocalBaseEvasionAndEnergyShieldPerLevel | 33 | 1–1 | (essence/special only) | Has +4 to Evasion Rating per 2 player levels / Has +1 to maximum Energy Shield per 2 player levels |
| Prefix | LocalBaseEvasionRatingAndEnergyShield | 8 | 1–75 | dex_int_armour, str_dex_int_armour | +(142-161) to Evasion Rating / +(43-48) to maximum Energy Shield |
| Prefix | LocalChaosDamage | 24 | 1–83 | (essence/special only) | Adds (56-87) to (105-160) Chaos damage |
| Prefix | LocalChaosDamageTwoHand | 4 | 62–83 | (essence/special only) | Adds (98-149) to (183-280) Chaos damage |
| Prefix | LocalChaosPenetration | 1 | 65–65 | (essence/special only) | Attacks with this Weapon Penetrate (15-25)% Chaos Resistance |
| Prefix | LocalColdDamage | 20 | 1–81 | axe, bow, claw, crossbow, dagger, flail, mace, spear, sword, talisman, trap, warstaff | Adds (102-114) to (154-173) Cold Damage |
| Prefix | LocalEnergyShield | 11 | 1–79 | int_armour, str_dex_int_armour | +(91-96) to maximum Energy Shield |
| Prefix | LocalEnergyShieldAndStunThreshold | 6 | 10–74 | int_armour | (39-42)% increased Energy Shield / +(95-136) to Stun Threshold |
| Prefix | LocalEnergyShieldPercent | 8 | 2–75 | body_armour, int_armour, shield | (101-110)% increased Energy Shield |
| Prefix | LocalEvasionAndEnergyShield | 8 | 2–75 | body_armour, dex_int_armour, shield | (101-110)% increased Evasion and Energy Shield |
| Prefix | LocalEvasionAndEnergyShieldAndStunThreshold | 6 | 10–74 | dex_int_armour | (39-42)% increased Evasion and Energy Shield / +(95-136) to Stun Threshold |
| Prefix | LocalEvasionAndStunThreshold | 6 | 10–74 | dex_armour | (39-42)% increased Evasion Rating / +(95-136) to Stun Threshold |
| Prefix | LocalEvasionRating | 11 | 1–79 | dex_armour, str_dex_int_armour | +(262-300) to Evasion Rating |
| Prefix | LocalEvasionRatingIncreasePercent | 8 | 2–75 | body_armour, dex_armour, shield | (101-110)% increased Evasion Rating |
| Prefix | LocalFireDamage | 20 | 1–81 | axe, bow, claw, crossbow, dagger, flail, mace, spear, sword, talisman, trap, warstaff | Adds (123-143) to (187-216) Fire Damage |
| Prefix | LocalIncreasedArmourAndBase | 6 | 8–78 | str_armour | +(76-95) to Armour / (39-42)% increased Armour |
| Prefix | LocalIncreasedArmourAndEnergyShieldAndBase | 6 | 8–78 | str_int_armour | +(42-52) to Armour / +(13-15) to maximum Energy Shield / (39-42)% increased Armour and Energy Shield |
| Prefix | LocalIncreasedArmourAndEnergyShieldAndLife | 6 | 8–78 | str_int_armour | (39-42)% increased Armour and Energy Shield / +(42-49) to maximum Life |
| Prefix | LocalIncreasedArmourAndEnergyShieldAndMana | 6 | 8–78 | str_int_armour | (39-42)% increased Armour and Energy Shield / +(33-39) to maximum Mana |
| Prefix | LocalIncreasedArmourAndEnergyShieldAndManaNoLife | 1 | 65–65 | soul | (6-52)% increased Armour and Energy Shield / +(7-57) to maximum Mana |
| Prefix | LocalIncreasedArmourAndEnergyShieldAndSpiritNoLife | 1 | 65–65 | soul | (6-52)% increased Armour and Energy Shield / +(1-24) to Spirit |
| Prefix | LocalIncreasedArmourAndEvasionAndBase | 6 | 8–78 | str_dex_armour | +(42-52) to Armour / +(40-50) to Evasion Rating / (39-42)% increased Armour and Evasion |
| Prefix | LocalIncreasedArmourAndEvasionAndLife | 6 | 8–78 | str_dex_armour | (39-42)% increased Armour and Evasion / +(42-49) to maximum Life |
| Prefix | LocalIncreasedArmourAndEvasionAndMana | 6 | 8–78 | str_dex_armour | (39-42)% increased Armour and Evasion / +(33-39) to maximum Mana |
| Prefix | LocalIncreasedArmourAndEvasionAndManaNoLife | 1 | 65–65 | soul | (6-52)% increased Armour and Evasion / +(7-57) to maximum Mana |
| Prefix | LocalIncreasedArmourAndEvasionAndSpiritNoLife | 1 | 65–65 | soul | (6-52)% increased Armour and Evasion / +(1-24) to Spirit |
| Prefix | LocalIncreasedArmourAndLife | 6 | 8–78 | str_armour | (39-42)% increased Armour / +(42-49) to maximum Life |
| Prefix | LocalIncreasedArmourAndMana | 6 | 8–78 | str_armour | (39-42)% increased Armour / +(33-39) to maximum Mana |
| Prefix | LocalIncreasedArmourAndManaNoLife | 1 | 65–65 | soul | (6-52)% increased Armour / +(7-57) to maximum Mana |
| Prefix | LocalIncreasedArmourAndSpiritNoLife | 1 | 65–65 | soul | (6-52)% increased Armour / +(1-24) to Spirit |
| Prefix | LocalIncreasedBlockPercentage | 7 | 1–82 | shield | (76-81)% increased Block chance |
| Prefix | LocalIncreasedEnergyShieldAndBase | 6 | 8–78 | int_armour | +(26-30) to maximum Energy Shield / (39-42)% increased Energy Shield |
| Prefix | LocalIncreasedEnergyShieldAndLife | 6 | 8–78 | int_armour | (39-42)% increased Energy Shield / +(42-49) to maximum Life |
| Prefix | LocalIncreasedEnergyShieldAndMana | 6 | 8–78 | int_armour | (39-42)% increased Energy Shield / +(33-39) to maximum Mana |
| Prefix | LocalIncreasedEnergyShieldAndManaNoLife | 1 | 65–65 | soul | (6-52)% increased Energy Shield / +(7-57) to maximum Mana |
| Prefix | LocalIncreasedEnergyShieldAndSpiritNoLife | 1 | 65–65 | soul | (6-52)% increased Energy Shield / +(1-24) to Spirit |
| Prefix | LocalIncreasedEvasionAndBase | 6 | 8–78 | dex_armour | +(71-90) to Evasion Rating / (39-42)% increased Evasion Rating |
| Prefix | LocalIncreasedEvasionAndEnergyShieldAndBase | 6 | 8–78 | dex_int_armour | +(40-50) to Evasion Rating / +(13-15) to maximum Energy Shield / (39-42)% increased Evasion and Energy Shield |
| Prefix | LocalIncreasedEvasionAndEnergyShieldAndLife | 6 | 8–78 | dex_int_armour | (39-42)% increased Evasion and Energy Shield / +(42-49) to maximum Life |
| Prefix | LocalIncreasedEvasionAndEnergyShieldAndMana | 6 | 8–78 | dex_int_armour | (39-42)% increased Evasion and Energy Shield / +(33-39) to maximum Mana |
| Prefix | LocalIncreasedEvasionAndEnergyShieldAndManaNoLife | 1 | 65–65 | soul | (6-52)% increased Evasion and Energy Shield / +(7-57) to maximum Mana |
| Prefix | LocalIncreasedEvasionAndEnergyShieldAndSpiritNoLife | 1 | 65–65 | soul | (6-52)% increased Evasion and Energy Shield / +(1-24) to Spirit |
| Prefix | LocalIncreasedEvasionAndLife | 6 | 8–78 | dex_armour | (39-42)% increased Evasion Rating / +(42-49) to maximum Life |
| Prefix | LocalIncreasedEvasionAndMana | 6 | 8–78 | dex_armour | (39-42)% increased Evasion Rating / +(33-39) to maximum Mana |
| Prefix | LocalIncreasedEvasionAndManaNoLife | 1 | 65–65 | soul | (6-52)% increased Evasion Rating / +(7-57) to maximum Mana |
| Prefix | LocalIncreasedEvasionAndSpiritNoLife | 1 | 65–65 | soul | (6-52)% increased Evasion Rating / +(1-24) to Spirit |
| Prefix | LocalIncreasedPhysicalDamagePercentAndAccuracyRating | 8 | 8–81 | weapon | (75-79)% increased Physical Damage / +(175-200) to Accuracy Rating |
| Prefix | LocalIncreasedSpiritAndMana | 7 | 2–70 | sceptre | (35-38)% increased Spirit / +(42-45) to maximum Mana |
| Prefix | LocalIncreasedSpiritPercent | 8 | 1–82 | sceptre | (61-65)% increased Spirit |
| Prefix | LocalLightningDamage | 20 | 1–81 | axe, bow, claw, crossbow, dagger, flail, mace, spear, sword, talisman, trap, warstaff | Adds (1-18) to (283-328) Lightning Damage |
| Prefix | LocalMaximumQuality | 1 | 72–72 | (essence/special only) | +20% to Maximum Quality |
| Prefix | LocalPhysicalDamage | 18 | 1–75 | bow, one_hand_weapon, two_hand_weapon | Adds (34-51) to (58-86) Physical Damage |
| Prefix | LocalPhysicalDamagePercent | 8 | 1–82 | weapon | (170-179)% increased Physical Damage |
| Prefix | LocalPhysicalDamageReductionRating | 11 | 1–79 | str_armour, str_dex_int_armour | +(278-310) to Armour |
| Prefix | LocalPhysicalDamageReductionRatingPercent | 8 | 2–75 | body_armour, shield, str_armour | (101-110)% increased Armour |
| Prefix | LocalRunicWardIncreasePercent | 2 | 25–65 | (essence/special only) | (31-40)% increased Runic Ward |
| Prefix | ManaCostBaseNonChannelled | 1 | 1–1 | (essence/special only) | Non-Channelling Skills Cost -(8-3) Mana |
| Prefix | ManaCostEfficiency | 1 | 25–25 | (essence/special only) | (18-29)% increased Mana Cost Efficiency |
| Prefix | ManaNearbyAllyAttackSpeedHybrid | 1 | 65–65 | (essence/special only) | +(110-114) to maximum Mana / Allies in your Presence have (4-8)% increased Attack Speed |
| Prefix | ManaSpellLevelHybrid | 1 | 65–65 | (essence/special only) | +(142-188) to maximum Mana / +1 to Level of all Spell Skills |
| Prefix | MarkEffect | 2 | 45–65 | marksman | (25-39)% increased Effect of your Mark Skills |
| Prefix | MaximumLifeIncreasePercent | 5 | 33–75 | amulet, soul | (7-8)% increased maximum Life |
| Prefix | MaximumManaIncreasePercent | 5 | 33–75 | amulet, soul | (7-8)% increased maximum Mana |
| Prefix | MaximumRage | 2 | 45–75 | berserking | +(8-12) to Maximum Rage |
| Prefix | MaximumSpiritPercentageAllowBaseSpirit | 1 | 65–65 | soul | (1-15)% increased Spirit |
| Prefix | MeleeAttackAdditionalProjectiles | 3 | 1–1 | (essence/special only) | Melee Attacks fire 3 additional Projectiles |
| Prefix | MinionArmourBreak | 1 | 1–1 | (essence/special only) | Minions Break Armour equal to (2-4)% of Physical damage dealt |
| Prefix | MinionCommandSkillDamage | 6 | 18–81 | genesis_tree_minion | Minions deal (53-61)% increased Damage with Command Skills |
| Prefix | MinionDamage | 8 | 13–82 | genesis_tree_minion | Minions deal (28-31)% increased Damage |
| Prefix | MinionDamagePerDifferentCommandSkillUsedLast15Seconds | 1 | 1–1 | (essence/special only) | (7-12)% increased Minion Damage per different Command Skill used in the past 15 seconds |
| Prefix | MinionDamagingAilments | 1 | 1–1 | (essence/special only) | Minions have (35-45)% increased Magnitude of Damaging Ailments |
| Prefix | MinionLife | 6 | 18–75 | genesis_tree_minion | Minions have (27-30)% increased maximum Life |
| Prefix | MinionReviveSpeed | 4 | 24–76 | genesis_tree_minion | Minions Revive (10-12)% faster |
| Prefix | MinionsGiganticRevivedRecently | 1 | 1–1 | (essence/special only) | Your Minions are Gigantic if they have Revived Recently |
| Prefix | MovementVelocity | 6 | 1–82 | boots | 35% increased Movement Speed |
| Prefix | MovementVelocitySlowPotencyHybrid | 3 | 65–78 | chronomancy | (30-32)% increased Movement Speed / (21-25)% reduced Slowing Potency of Debuffs on You |
| Prefix | MovementVelocityWhileSprinting | 2 | 45–78 | chronomancy | (17-23)% increased Movement Speed while Sprinting |
| Prefix | OfferingEffect | 1 | 1–1 | (essence/special only) | Offering Skills have (16-23)% increased Buff effect |
| Prefix | PercentDamageGoesToMana | 1 | 1–1 | (essence/special only) | (25-45)% of Damage taken Recouped as Mana |
| Prefix | PhysicalDamage | 9 | 1–75 | gloves, quiver, ring | Adds (12-19) to (22-32) Physical Damage to Attacks |
| Prefix | PhysicalDamageMaximumLife | 1 | 1–1 | (essence/special only) | Attacks have added Physical damage equal to (1-3)% of maximum Life |
| Prefix | PhysicalDamageReductionRating | 10 | 1–80 | belt | +(312-351) to Armour |
| Prefix | PhysicalDamageTakenAsChaos | 1 | 72–72 | (essence/special only) | (10-15)% of Physical Damage from Hits taken as Chaos Damage |
| Prefix | PhysicalDamageTakenAsCold | 1 | 63–63 | (essence/special only) | 15% of Physical Damage from Hits taken as Cold Damage |
| Prefix | PhysicalDamageTakenAsFirePercent | 1 | 1–1 | (essence/special only) | 10% of Physical Damage from Hits taken as Fire Damage |
| Prefix | PhysicalSpellDamageWeaponPrefix | 16 | 2–81 | (essence/special only) | (209-238)% increased Spell Physical Damage |
| Prefix | PoisonEffect | 2 | 45–75 | decay | (30-42)% increased Magnitude of Poison you inflict |
| Prefix | ProjectileDamage | 3 | 45–75 | marksman | (31-40)% increased Projectile Damage |
| Prefix | ProjectileDamagePerPowerCharge | 3 | 1–1 | (essence/special only) | (5-6)% increased Projectile Damage per Power Charge |
| Prefix | ProjectileSpeed | 8 | 14–82 | marksman, quiver | (36-40)% increased Projectile Speed |
| Prefix | RageCostEfficiency | 2 | 45–75 | berserking | (35-60)% increased Rage Cost Efficiency |
| Prefix | RecoupLifeAndEnergyShield | 36 | 1–1 | (essence/special only) | 8% of Damage Taken Recouped as Life, Mana and Energy Shield |
| Prefix | RecoverRunicWardOnCharmUse | 1 | 25–25 | (essence/special only) | Recover (32-45) Runic Ward when a Charm is used |
| Prefix | ReducedAttackManaCost | 1 | 1–1 | (essence/special only) | (15-40)% reduced Mana Cost of Attacks |
| Prefix | SpellAddedColdDamage | 10 | 1–82 | (essence/special only) | Adds (35-45) to (66-74) Cold Damage to Spells |
| Prefix | SpellAddedColdDamageTwoHand | 10 | 1–82 | (essence/special only) | Adds (57-66) to (100-111) Cold Damage to Spells |
| Prefix | SpellAddedFireDamage | 10 | 1–82 | (essence/special only) | Adds 67 to (80-90) Fire Damage to Spells |
| Prefix | SpellAddedFireDamageTwoHand | 10 | 1–82 | (essence/special only) | Adds (67-81) to (120-135) Fire Damage to Spells |
| Prefix | SpellAddedLightningDamage | 10 | 1–82 | (essence/special only) | Adds (4-11) to (134-144) Lightning Damage to Spells |
| Prefix | SpellAddedLightningDamageTwoHand | 10 | 1–82 | (essence/special only) | Adds (6-16) to (201-216) Lightning Damage to Spells |
| Prefix | SpellCooldownRecovery | 5 | 12–74 | genesis_tree_caster | Spells have (21-25)% increased Cooldown Recovery Rate |
| Prefix | SpellDamage | 14 | 1–82 | amulet, genesis_tree_caster | (35-39)% increased Spell Damage |
| Prefix | SpellDamageDuringManaFlaskEffect | 6 | 12–80 | genesis_tree_caster | (50-55)% increased Spell Damage during any Flask Effect |
| Prefix | SpellDamageGainedAsChaos | 1 | 1–1 | (essence/special only) | Spells Gain (8-12)% of Damage as extra Chaos Damage |
| Prefix | SpellDamageGainedAsCold | 1 | 1–1 | (essence/special only) | Gain (8-12)% of Damage as Extra Cold Damage with Spells |
| Prefix | SpellDamageGainedAsFire | 1 | 1–1 | (essence/special only) | Gain (8-12)% of Damage as Extra Fire Damage with Spells |
| Prefix | SpellDamageGainedAsLightning | 1 | 1–1 | (essence/special only) | Gain (8-12)% of Damage as Extra Lightning Damage with Spells |
| Prefix | SpellManaCostEfficiency | 6 | 12–77 | genesis_tree_caster | (23-26)% increased Mana Cost Efficiency of Spells |
| Prefix | StaffMoreSpellDamage | 8 | 1–80 | staff | (88-99)% more Spell Damage |
| Prefix | StaffMoreSpellDamageManaHybrid | 7 | 2–79 | staff | (35-40)% more Spell Damage / +(83-90) to maximum Mana |
| Prefix | ThornsPhysicalDamage | 7 | 1–74 | belt, body_armour, shield | (101-151) to (152-220) Physical Thorns damage |
| Prefix | WandMoreSpellDamage | 8 | 1–80 | wand | (52-57)% more Spell Damage |
| Prefix | WandMoreSpellDamageManaHybrid | 7 | 2–80 | wand | (25-28)% more Spell Damage / +(42-45) to maximum Mana |
| Prefix | WarcryDamage | 3 | 45–75 | berserking | (50-75)% increased Damage with Warcries |
| Prefix | WarcryPower | 2 | 45–75 | berserking | (35-55)% increased total Power counted by Warcries |
| Prefix | WardRegenerationRate | 1 | 13–13 | (essence/special only) | (15-20)% increased Runic Ward Regeneration Rate |
| Prefix | WeaponSpellDamage | 16 | 1–80 | (essence/special only) | (209-238)% increased Spell Damage |
| Prefix | WeaponSpellDamageAndMana | 14 | 2–80 | (essence/special only) | (45-49)% increased Spell Damage / +(42-45) to maximum Mana |
| Suffix | AbyssTargetMod | 1 | 1–1 | (essence/special only) | Bears the Mark of the Abyssal Lord |
| Suffix | AddedFireDamageIfBlockedRecently | 1 | 63–63 | (essence/special only) | Adds 60 to 100 Fire Damage if you've Blocked Recently |
| Suffix | AdditionalAmmo | 2 | 55–82 | crossbow | Loads 2 additional bolts |
| Suffix | AdditionalArrowChanceCanExceed100% | 6 | 46–82 | bow, quiver | Bow Attacks have +(175-200)% Surpassing chance to fire an additional Projectile |
| Suffix | AdditionalArrows | 2 | 55–82 | (essence/special only) | Bow Attacks fire 2 additional Arrows |
| Suffix | AdditionalBallistaTotem | 1 | 65–65 | (essence/special only) | +2 to Ballista Totem Limit |
| Suffix | AdditionalBlock | 1 | 1–1 | (essence/special only) | +(10-20)% to Block chance |
| Suffix | AdditionalChainChance | 2 | 1–1 | (essence/special only) | Projectiles have (46-65)% additional chance to Chain |
| Suffix | AdditionalCharm | 2 | 45–75 | (essence/special only) | Has +2 Charm Slots |
| Suffix | AdditionalCurseOnEnemies | 1 | 1–1 | (essence/special only) | You can apply an additional Curse |
| Suffix | AdditionalCurseOnEnemiesAndCurseMagnitude | 1 | 1–1 | (essence/special only) | You can apply an additional Curse / (5-15)% increased Curse Magnitudes |
| Suffix | AdditionalEnduranceChargeChance | 1 | 50–50 | mace, talisman | (30-50)% chance when you gain an Endurance Charge to gain an additional Endurance Charge |
| Suffix | AdditionalFissureChance | 1 | 55–55 | mace | Skills which create Fissures have a (40-60)% chance to create an additional Fissure |
| Suffix | AdditionalFrenzyChargeChance | 1 | 50–50 | bow, spear, sword | (30-50)% chance when you gain a Frenzy Charge to gain an additional Frenzy Charge |
| Suffix | AdditionalMaximumSeals | 1 | 1–1 | (essence/special only) | Sealed Skills have +1 to maximum Seals |
| Suffix | AdditionalPhysicalDamageReductionDuringFlaskEffect | 1 | 63–63 | (essence/special only) | 5% additional Physical Damage Reduction during any Flask Effect |
| Suffix | AdditionalPierce | 1 | 1–1 | (essence/special only) | Projectiles Pierce 2 additional Targets |
| Suffix | AdditionalPowerChargeChance | 1 | 50–50 | staff, talisman, wand, warstaff | (30-50)% chance when you gain a Power Charge to gain an additional Power Charge |
| Suffix | AdditionalProjectileChance | 12 | 1–75 | marksman | +(51-66)% Surpassing chance to fire an additional Projectile |
| Suffix | AdditionalShadeLimit | 1 | 55–55 | dagger | +1 to Shade Limit |
| Suffix | AftershockChance | 2 | 50–70 | mace | (21-30)% Surpassing chance for Slam Skills you use yourself to cause an Aftershock |
| Suffix | AggravateBleedOnAttackHitChance | 1 | 1–1 | (essence/special only) | (10-20)% chance to Aggravate Bleeding on targets you Hit with Attacks |
| Suffix | AggravateOldBleedOnHit | 1 | 1–1 | (essence/special only) | Attack Hits Aggravate any Bleeding on targets which is older than (3-4) seconds |
| Suffix | AilmentDurationOnYou | 1 | 65–65 | soul | (5-50)% reduced duration of Ailments on you |
| Suffix | AilmentEffect | 1 | 45–45 | (essence/special only) | (20-30)% increased Magnitude of Ailments you inflict |
| Suffix | AlchemistsGeniusOnFlaskUseChance | 1 | 63–63 | (essence/special only) | Gain Alchemist's Genius when you use a Flask |
| Suffix | AllAttributes | 14 | 1–82 | amulet, ring | +(23-24) to all Attributes |
| Suffix | AllFlaskChargeGeneration | 1 | 45–45 | (essence/special only) | Flasks gain (0.75-1) charges per Second |
| Suffix | AllResistances | 12 | 1–80 | amulet, ring, str_int_shield | +(17-18)% to all Elemental Resistances |
| Suffix | AlliesInPresenceAllResistances | 6 | 12–80 | sceptre | Allies in your Presence have +(17-18)% to all Elemental Resistances |
| Suffix | AlliesInPresenceCriticalStrikeChance | 6 | 11–76 | sceptre | Allies in your Presence have (35-38)% increased Critical Hit Chance |
| Suffix | AlliesInPresenceCriticalStrikeMultiplier | 6 | 8–73 | sceptre | Allies in your Presence have (35-39)% increased Critical Damage Bonus |
| Suffix | AlliesInPresenceIncreasedAttackSpeed | 4 | 5–55 | sceptre | Allies in your Presence have (14-16)% increased Attack Speed |
| Suffix | AlliesInPresenceIncreasedCastSpeed | 4 | 6–56 | sceptre | Allies in your Presence have (17-20)% increased Cast Speed |
| Suffix | AlliesInPresenceLifeRegeneration | 10 | 1–75 | sceptre | Allies in your Presence Regenerate (29.1-33) Life per second |
| Suffix | ArchonDuration | 2 | 1–45 | (essence/special only) | (35-42)% increased Archon Buff duration |
| Suffix | ArchonUndeathOnOfferingUse | 1 | 1–1 | (essence/special only) | (35-50)% chance to gain Archon of Undeath when you create an Offering |
| Suffix | AreaOfEffect | 1 | 63–63 | (essence/special only) | 25% increased Area of Effect |
| Suffix | ArmourAppliesToElementalDamage | 6 | 1–81 | str_armour, str_dex_armour, str_dex_int_armour, str_int_armour | +(44-50)% of Armour also applies to Elemental Damage |
| Suffix | ArmourBreak | 2 | 55–70 | mace, sword | Break (76-100)% increased Armour |
| Suffix | ArmourBreakDuration | 2 | 45–75 | berserking | (100-150)% increased Armour Break Duration |
| Suffix | AttackAndCastSpeed | 3 | 15–70 | (essence/special only) | (7-8)% increased Attack and Cast Speed |
| Suffix | AttackAndCastSpeedDuringFlaskEffect | 1 | 63–63 | (essence/special only) | 10% increased Attack and Cast Speed during any Flask Effect |
| Suffix | AttackAreaOfEffectPerIntelligence | 1 | 1–1 | (essence/special only) | 1% increased Area of Effect for Attacks per 10 Intelligence |
| Suffix | AttackCriticalStrikeChance | 6 | 5–72 | quiver | (35-38)% increased Critical Hit Chance for Attacks |
| Suffix | AttackCriticalStrikeMultiplier | 6 | 8–74 | quiver | (35-39)% increased Critical Damage Bonus for Attack Damage |
| Suffix | AttackLightningDamageMaximumMana | 1 | 1–1 | (essence/special only) | Attack Skills have Added Lightning Damage equal to (1-5)% of maximum Mana |
| Suffix | AttackSpeedIfNotHitRecently | 1 | 1–1 | (essence/special only) | (13-17)% increased Attack Speed if you haven't been Hit Recently |
| Suffix | AttackSpeedOnFullLife | 1 | 1–1 | (essence/special only) | (17-23)% increased Attack Speed when on Full Life |
| Suffix | AttackSpeedWhileMissingRunicWard | 1 | 25–25 | (essence/special only) | (10-15)% increased Attack Speed while missing Runic Ward |
| Suffix | AttributeIncreasedLocalPhysicalDamageHybrid | 1 | 65–65 | (essence/special only) | (15-20)% increased Physical Damage / +(7-10) to all Attributes |
| Suffix | AvoidChill | 1 | 1–1 | (essence/special only) | (20-50)% chance to Avoid being Chilled |
| Suffix | AvoidElementalStatusAilments | 8 | 23–82 | (essence/special only) | (31-35)% chance to Avoid Elemental Ailments |
| Suffix | AvoidIgnite | 5 | 1–82 | (essence/special only) | (56-60)% chance to Avoid being Ignited |
| Suffix | AvoidShock | 1 | 1–1 | (essence/special only) | (20-50)% chance to Avoid being Shocked |
| Suffix | AvoidStun | 7 | 1–82 | (essence/special only) | (31-44)% chance to Avoid being Stunned |
| Suffix | BaseBleedChanceAppliesToPoison | 1 | 1–1 | (essence/special only) | Chance to Poison is calculated from your base chance to inflict Bleeding instead |
| Suffix | BaseCriticalHitChance | 5 | 1–1 | (essence/special only) | +(1.7-2)% to Critical Hit Chance |
| Suffix | BaseCurseDuration | 1 | 75–75 | decay | (50-99)% increased Curse Duration |
| Suffix | BasePoisonChanceAppliesToBleed | 1 | 1–1 | (essence/special only) | Chance to inflict Bleeding is calculated from your base chance to Poison instead |
| Suffix | BaseSpirit | 1 | 45–45 | (essence/special only) | +(10-15) to Spirit |
| Suffix | BellHitLimit | 1 | 65–65 | (essence/special only) | Tempest Bells are destroyed after an additional (4-5) Hits |
| Suffix | BeltIncreasedCharmChargesGained | 6 | 2–81 | belt | (35-40)% increased Charm Charges gained |
| Suffix | BeltIncreasedFlaskChargesGained | 6 | 2–81 | belt | (35-40)% increased Flask Charges gained |
| Suffix | BeltReducedCharmChargesUsed | 6 | 3–81 | belt | (23-25)% reduced Charm Charges used |
| Suffix | BeltReducedFlaskChargesUsed | 6 | 3–81 | belt | (23-25)% reduced Flask Charges used |
| Suffix | BleedDuration | 2 | 30–60 | (essence/special only) | (13-18)% increased Bleeding Duration |
| Suffix | BlockVsProjectiles | 6 | 8–81 | (essence/special only) | +(11-12)% chance to Block Projectile Attack Damage |
| Suffix | CannotBePoisoned | 1 | 63–63 | (essence/special only) | Cannot be Poisoned |
| Suffix | CastSpeedDamageAsExtraColdHybrid | 2 | 65–65 | (essence/special only) | Gain (7-11)% of Elemental Damage as Extra Cold Damage / (26-31)% increased Cast Speed |
| Suffix | CastSpeedDuringManaFlaskEffect | 4 | 22–76 | genesis_tree_caster | (17-19)% increased Cast Speed during any Mana Flask Effect |
| Suffix | ChainFromTerrain | 2 | 45–75 | marksman | Projectiles have (20-32)% chance to Chain an additional time from terrain |
| Suffix | ChanceToAvoidFreezeAndChill | 5 | 1–1 | (essence/special only) | (56-60)% chance to Avoid being Frozen |
| Suffix | ChanceToBleed | 1 | 1–1 | (essence/special only) | Attacks have (35-80)% chance to inflict Bleeding |
| Suffix | ChanceToGainNaturesArchon | 1 | 65–65 | (essence/special only) | (25-50)% chance to gain Nature's Archon when your Plants Overgrow |
| Suffix | ChanceToGenerateAdditionalCombo | 2 | 45–75 | berserking | (40-60)% chance to build an additional Combo on Hit |
| Suffix | ChanceToNotConsumeInfusionIfLostArchonPast6Seconds | 1 | 1–1 | (essence/special only) | Skills have (40-50)% chance to not remove Elemental Infusions but still count as consuming them if you've lost an Archon Buff in the past 6 seconds |
| Suffix | ChanceToPierce | 7 | 11–77 | marksman, quiver | +(24-26)% Surpassing chance to Pierce a target |
| Suffix | ChanceToRecoverManaOnSkillUse | 1 | 63–63 | (essence/special only) | 10% chance to Recover 10% of maximum Mana when you use a Skill |
| Suffix | ChanceToRefund40PercentGlory | 1 | 65–65 | (essence/special only) | (60-75)% chance for Skills to retain 40% of Glory on use |
| Suffix | ChaosAndMaxColdResistance | 1 | 1–1 | (essence/special only) | +(2-3)% to Maximum Cold Resistance / +(13-17)% to Chaos Resistance |
| Suffix | ChaosAndMaxFireResistance | 1 | 1–1 | (essence/special only) | +(2-3)% to Maximum Fire Resistance / +(13-17)% to Chaos Resistance |
| Suffix | ChaosAndMaxLightningResistance | 1 | 1–1 | (essence/special only) | +(2-3)% to Maximum Lightning Resistance / +(13-17)% to Chaos Resistance |
| Suffix | ChaosDamageMaximumLife | 1 | 1–1 | (essence/special only) | Attacks have added Chaos damage equal to (1-3)% of maximum Life |
| Suffix | ChaosDamageOverTimeMultiplier | 2 | 68–80 | amulet_elder, gloves_elder | +(16-20)% to Chaos Damage over Time Multiplier |
| Suffix | ChaosDamageOverTimeTaken | 1 | 63–63 | (essence/special only) | 25% reduced Chaos Damage taken over time |
| Suffix | ChaosPenetrationWithAttacks | 2 | 1–1 | (essence/special only) | Damage with Weapons Penetrates (14-19)% Chaos Resistance |
| Suffix | ChaosResistance | 8 | 16–81 | amulet, armour, belt, ring | +(24-27)% to Chaos Resistance |
| Suffix | ChaosResistanceAndMax | 6 | 1–1 | (essence/special only) | +2% to Maximum Chaos Resistance / +(22-25)% to Chaos Resistance |
| Suffix | ChaosResistancePerPoisonOnSelfAndReflectPoisonToSelf | 1 | 1–1 | (essence/special only) | +(12-23)% to Chaos Resistance per Poison on you / Poison you inflict is Reflected to you |
| Suffix | ChaosResistanceWhileUsingFlask | 1 | 63–63 | (essence/special only) | +50% to Chaos Resistance during any Flask Effect |
| Suffix | ChargeChanceToNotConsume | 2 | 45–78 | chronomancy | Skills have (11-15)% chance to not remove Charges but still count as consuming them |
| Suffix | CharmChargeGeneration | 1 | 1–1 | (essence/special only) | Charms gain (0.13-0.27) charges per Second |
| Suffix | ColdAndChaosDamageResistance | 1 | 65–65 | soul | +(3-31)% to Cold and Chaos Resistances |
| Suffix | ColdDamageOverTimeMultiplier | 2 | 68–80 | amulet_shaper, gloves_shaper | +(16-20)% to Cold Damage over Time Multiplier |
| Suffix | ColdResistance | 8 | 1–82 | amulet, armour, belt, ring | +(41-45)% to Cold Resistance |
| Suffix | ColdResistanceAndMax | 8 | 1–1 | (essence/special only) | +3% to Maximum Cold Resistance / +(36-40)% to Cold Resistance |
| Suffix | CorruptForTwoEnchantments | 1 | 1–1 | (essence/special only) | On Corruption, Item gains two Enchantments |
| Suffix | CriticalAilmentEffect | 2 | 1–1 | (essence/special only) | (15-25)% increased Magnitude of Damaging Ailments you inflict with Critical Hits |
| Suffix | CriticalStrikeChance | 9 | 5–75 | amulet, gloves, helmet, marksman | (28-34)% increased Critical Hit Chance |
| Suffix | CriticalStrikeMultiplier | 6 | 8–74 | amulet | (35-39)% increased Critical Damage Bonus |
| Suffix | CrushOnHitChance | 1 | 63–63 | (essence/special only) | (15-25)% chance to Crush on Hit |
| Suffix | CurseDelay | 1 | 75–75 | decay | (20-30)% faster Curse Activation |
| Suffix | CurseEffectiveness | 6 | 45–75 | decay, staff, wand | (22-29)% increased Curse Magnitudes |
| Suffix | DamageAgainstMarkedEnemies | 2 | 1–1 | (essence/special only) | (20-29)% increased Damage with Hits against Marked Enemy |
| Suffix | DamageGainedAsColdVsDazed | 1 | 1–1 | (essence/special only) | Gain (11-15)% of Physical Damage as Extra Cold Damage against Dazed Enemies |
| Suffix | DamageIncreasePerPoisonOnSelfAndReflectPoisonToSelf | 1 | 1–1 | (essence/special only) | (20-35)% increased Damage for each Poison on you up to a maximum of 75% / Poison you inflict is Reflected to you |
| Suffix | DamageTakenGainedAsLife | 5 | 30–79 | amulet | (22-24)% of Damage taken Recouped as Life |
| Suffix | DamageWhileLeeching | 1 | 1–1 | (essence/special only) | (30-50)% increased Damage while Leeching |
| Suffix | DamagingAilmentDuration | 3 | 45–75 | decay | (20-30)% increased Duration of Damaging Ailments on Enemies |
| Suffix | DamagingAilmentEffect | 2 | 55–70 | bow, crossbow, dagger, spear, sword | (31-45)% increased Magnitude of Damaging Ailments you inflict |
| Suffix | DazeBuildup | 1 | 1–1 | (essence/special only) | Dazes on Hit |
| Suffix | DebuffTimePassed | 2 | 45–78 | chronomancy | Debuffs on you expire (70-89)% faster |
| Suffix | DecayOnHit | 1 | 63–63 | (essence/special only) | Your Hits inflict Decay, dealing 700 Chaos Damage per second for 8 seconds |
| Suffix | DeflectDamageTaken | 5 | 1–1 | (essence/special only) | Prevent +7% of Damage from Deflected Hits |
| Suffix | DeflectDamageTakenRecoupedAsLife | 1 | 1–1 | (essence/special only) | (12-23)% of Damage taken from Deflected Hits Recouped as Life |
| Suffix | DestructionInfluenceChaosModifierEffect | 1 | 65–65 | destruction | (15-20)% increased Explicit Chaos Modifier magnitudes |
| Suffix | DestructionInfluenceColdModifierEffect | 1 | 65–65 | destruction | (15-20)% increased Explicit Cold Modifier magnitudes |
| Suffix | DestructionInfluenceElementalModifierEffect | 1 | 65–65 | destruction | (15-20)% increased Explicit Elemental Damage Modifier magnitudes |
| Suffix | DestructionInfluenceFireModifierEffect | 1 | 65–65 | destruction | (15-20)% increased Explicit Fire Modifier magnitudes |
| Suffix | DestructionInfluenceLightningModifierEffect | 1 | 65–65 | destruction | (15-20)% increased Explicit Lightning Modifier magnitudes |
| Suffix | DestructionInfluenceManaModifierEffect | 1 | 65–65 | destruction | (25-30)% increased Explicit Mana Modifier magnitudes |
| Suffix | DestructionInfluencePhysicalModifierEffect | 1 | 65–65 | destruction | (10-15)% increased Explicit Physical Modifier magnitudes |
| Suffix | Dexterity | 9 | 1–81 | amulet, bow, claw, crossbow, dagger, dex_armour, dex_int_armour, gloves, quiver, ring, spear, str_dex_armour, str_dex_int_armour, sword, trap, warstaff | +(34-36) to Dexterity |
| Suffix | DisplaySupportedSkillsDealDamageOnLowLife | 1 | 63–63 | (essence/special only) | Socketed Gems deal 30% more Damage while on Low Life |
| Suffix | DruidShapeshiftEffect | 2 | 55–75 | talisman | (20-30)% increased bonuses gained from Shapeshifting forms |
| Suffix | ElementalDamageTakenWhileStationary | 1 | 63–63 | (essence/special only) | 5% reduced Elemental Damage Taken while stationary |
| Suffix | ElementalExposureEffect | 6 | 1–75 | decay, staff, wand | (35-50)% increased Exposure Effect |
| Suffix | ElementalPenetration | 2 | 1–1 | (essence/special only) | Damage Penetrates (14-17)% Elemental Resistances |
| Suffix | ElementalPenetrationDuringFlaskEffect | 1 | 63–63 | (essence/special only) | Damage Penetrates 5% Elemental Resistances during any Flask Effect |
| Suffix | ElementalSkillLimit | 1 | 65–65 | (essence/special only) | +1 to Limit for Elemental Skills |
| Suffix | EnergyShieldDelay | 12 | 1–81 | (essence/special only) | (51-55)% faster start of Energy Shield Recharge |
| Suffix | EnergyShieldRegeneration | 6 | 1–81 | dex_int_armour, focus, int_armour, str_dex_int_armour, str_int_armour | (24-27)% increased Energy Shield Recharge Rate |
| Suffix | EssenceAttackSkillLevel | 2 | 72–72 | (essence/special only) | +3 to Level of all Attack Skills |
| Suffix | EssenceAuraEffect | 1 | 72–72 | (essence/special only) | Aura Skills have (15-20)% increased Magnitudes |
| Suffix | EssenceColdRecoupLife | 1 | 72–72 | (essence/special only) | (26-30)% of Cold Damage taken Recouped as Life |
| Suffix | EssenceFireRecoupLife | 1 | 72–72 | (essence/special only) | (26-30)% of Fire Damage taken Recouped as Life |
| Suffix | EssenceGoldDropped | 1 | 72–72 | (essence/special only) | (10-15)% increased Quantity of Gold Dropped by Slain Enemies |
| Suffix | EssenceLightningRecoupLife | 1 | 72–72 | (essence/special only) | (26-30)% of Lightning Damage taken Recouped as Life |
| Suffix | EssenceOnslaughtonKill | 1 | 72–72 | (essence/special only) | (20-25)% chance to gain Onslaught on Killing Hits with this Weapon |
| Suffix | EssenceReducedCriticalDamageAgainstYou | 1 | 72–72 | (essence/special only) | Hits against you have (40-50)% reduced Critical Damage Bonus |
| Suffix | EssenceSpellSkillLevel | 2 | 72–72 | (essence/special only) | +5 to Level of all Spell Skills |
| Suffix | EvasionAppliesToDeflection | 6 | 1–81 | dex_armour, dex_int_armour, str_dex_armour, str_dex_int_armour | Gain Deflection Rating equal to (24-26)% of Evasion Rating |
| Suffix | FireAndChaosDamageResistance | 1 | 65–65 | soul | +(3-31)% to Fire and Chaos Resistances |
| Suffix | FireBurstOnHit | 1 | 63–63 | (essence/special only) | Cast Level 20 Fire Burst on Hit |
| Suffix | FireDamageOverTimeMultiplier | 2 | 68–80 | amulet_shaper, gloves_shaper | +(16-20)% to Fire Damage over Time Multiplier |
| Suffix | FireResistance | 8 | 1–82 | amulet, armour, belt, ring | +(41-45)% to Fire Resistance |
| Suffix | FireResistanceAndMax | 8 | 1–1 | (essence/special only) | +3% to Maximum Fire Resistance / +(36-40)% to Fire Resistance |
| Suffix | FireSpellBaseCriticalChance | 1 | 1–1 | (essence/special only) | +(4-5)% to Fire Spell Critical Hit Chance |
| Suffix | FishingCastDistance | 1 | 1–1 | fishing_rod | (30-50)% increased Fishing Range |
| Suffix | FishingHookType | 1 | 1–1 | fishing_rod | Karui Stone Hook |
| Suffix | FishingQuantity | 1 | 1–1 | fishing_rod | (15-20)% increased Quantity of Fish Caught |
| Suffix | FishingRarity | 1 | 1–1 | fishing_rod | (25-40)% increased Rarity of Fish Caught |
| Suffix | ForkingProjectiles | 2 | 45–75 | marksman | Projectiles have (51-100)% chance for an additional Projectile when Forking |
| Suffix | FortifyEffect | 1 | 63–63 | (essence/special only) | +3 to maximum Fortification |
| Suffix | FreezeDamageIncrease | 5 | 15–75 | staff, wand | (71-80)% increased Freeze Buildup |
| Suffix | GainLifeOnBlock | 6 | 11–75 | (essence/special only) | (86-100) Life gained when you Block |
| Suffix | GainManaOnBlock | 4 | 15–75 | (essence/special only) | (31-39) Mana gained when you Block |
| Suffix | GainRageWhenHit | 2 | 45–75 | berserking | Gain (6-10) Rage when Hit by an Enemy |
| Suffix | GenerateLifeAndManaFlasksChargesPerMinute | 1 | 1–1 | (essence/special only) | Life Flasks gain (0.13-0.27) charges per Second / Mana Flasks gain (0.13-0.27) charges per Second |
| Suffix | GlobalCooldownRecovery | 11 | 1–78 | chronomancy | (24-30)% increased Cooldown Recovery Rate |
| Suffix | GlobalEnergyShieldPercent | 1 | 1–1 | (essence/special only) | (7-16)% increased maximum Energy Shield |
| Suffix | GlobalIncreaseChaosSpellSkillGemLevel | 3 | 5–75 | (essence/special only) | +3 to Level of all Chaos Spell Skills |
| Suffix | GlobalIncreaseChaosSpellSkillGemLevelWeapon | 10 | 2–81 | (essence/special only) | +7 to Level of all Chaos Spell Skills |
| Suffix | GlobalIncreaseColdSpellSkillGemLevel | 3 | 5–75 | (essence/special only) | +3 to Level of all Cold Spell Skills |
| Suffix | GlobalIncreaseColdSpellSkillGemLevelWeapon | 10 | 2–81 | (essence/special only) | +7 to Level of all Cold Spell Skills |
| Suffix | GlobalIncreaseFireSpellSkillGemLevel | 3 | 5–75 | (essence/special only) | +3 to Level of all Fire Spell Skills |
| Suffix | GlobalIncreaseFireSpellSkillGemLevelWeapon | 10 | 2–81 | (essence/special only) | +7 to Level of all Fire Spell Skills |
| Suffix | GlobalIncreaseLightningSpellSkillGemLevel | 3 | 5–75 | (essence/special only) | +3 to Level of all Lightning Spell Skills |
| Suffix | GlobalIncreaseLightningSpellSkillGemLevelWeapon | 10 | 2–81 | (essence/special only) | +7 to Level of all Lightning Spell Skills |
| Suffix | GlobalIncreaseMeleeSkillGemLevel | 8 | 2–81 | amulet, gloves, one_hand_weapon, spear | +4 to Level of all Melee Skills |
| Suffix | GlobalIncreaseMeleeSkillGemLevelWeapon | 5 | 2–81 | two_hand_weapon | +5 to Level of all Melee Skills |
| Suffix | GlobalIncreaseMinionSpellSkillGemLevel | 5 | 5–75 | amulet, genesis_tree_minion, helmet | +3 to Level of all Minion Skills |
| Suffix | GlobalIncreaseMinionSpellSkillGemLevelWeapon | 5 | 2–81 | (essence/special only) | +5 to Level of all Minion Skills |
| Suffix | GlobalIncreasePhysicalSpellSkillGemLevel | 3 | 5–75 | (essence/special only) | +3 to Level of all Physical Spell Skills |
| Suffix | GlobalIncreasePhysicalSpellSkillGemLevelWeapon | 10 | 2–81 | (essence/special only) | +7 to Level of all Physical Spell Skills |
| Suffix | GlobalIncreaseProjectileSkillGemLevel | 5 | 5–75 | amulet, marksman, quiver | +3 to Level of all Projectile Skills |
| Suffix | GlobalIncreaseProjectileSkillGemLevelWeapon | 10 | 2–81 | bow, crossbow, spear | +5 to Level of all Projectile Skills |
| Suffix | GlobalIncreaseSpellSkillGemLevel | 4 | 10–75 | amulet, genesis_tree_caster | +3 to Level of all Spell Skills |
| Suffix | GlobalIncreaseSpellSkillGemLevelWeapon | 8 | 5–78 | (essence/special only) | +(5-6) to Level of all Spell Skills |
| Suffix | GlobalIncreaseTrapSkillGemLevel | 3 | 5–75 | amulet | +3 to Level of all Trap Skills |
| Suffix | GlobalIncreaseTrapSkillGemLevelWeapon | 5 | 2–81 | trap | +5 to Level of all Trap Skills |
| Suffix | GlobalMaximumRunicWard | 1 | 25–25 | (essence/special only) | +(51-74) to maximum Runic Ward |
| Suffix | GlobalSkillGemQuality | 1 | 1–1 | (essence/special only) | +(10-12)% to Quality of all Skills |
| Suffix | GlobalSkillGemQualityMeleeLevel | 1 | 1–1 | (essence/special only) | +1 to Level of all Melee Skills / +(10-12)% to Quality of all Skills |
| Suffix | GloryOnKill | 2 | 45–75 | mace, sword, talisman | Generate 2 Glory when you kill an enemy |
| Suffix | GoldFoundIncrease | 3 | 1–1 | (essence/special only) | (26-30)% increased Quantity of Gold Dropped by Slain Enemies |
| Suffix | GrantsBirdAspect | 1 | 20–20 | (essence/special only) | Grants Level 20 Aspect of the Avian Skill |
| Suffix | GrantsCatAspect | 1 | 20–20 | (essence/special only) | Grants Level 20 Aspect of the Cat Skill |
| Suffix | GrantsCrabAspect | 1 | 20–20 | (essence/special only) | Grants Level 20 Aspect of the Crab Skill |
| Suffix | GrantsEssenceMinion | 1 | 63–63 | (essence/special only) | Triggers Level 20 Spectral Spirits when Equipped / +3 to maximum number of Spectral Spirits |
| Suffix | GrantsSpiderAspect | 1 | 20–20 | (essence/special only) | Grants Level 20 Aspect of the Spider Skill |
| Suffix | GrenadeCooldownUse | 3 | 65–81 | cannon, crossbow | Grenade Skills have +3 Cooldown Uses |
| Suffix | GrenadeProjectiles | 2 | 72–81 | cannon | Grenade Skills Fire 2 additional Projectiles |
| Suffix | GrenadeSkillCooldownSpeed | 6 | 4–81 | cannon | (33-40)% increased Cooldown Recovery Rate for Grenade Skills |
| Suffix | IgniteChanceIncrease | 5 | 15–75 | staff, wand | (91-100)% increased Flammability Magnitude |
| Suffix | ImmobiliseIncreasedDamageTaken | 1 | 1–1 | (essence/special only) | (26-35)% increased Damage against Immobilised Enemies |
| Suffix | IncreasedAilmentDuration | 2 | 1–1 | (essence/special only) | (23-37)% increased duration of Ailments on enemies |
| Suffix | IncreasedAttackAreaOfEffect | 9 | 1–45 | (essence/special only) | (10-15)% increased Area of Effect for Attacks |
| Suffix | IncreasedAttackSpeed | 4 | 1–60 | gloves, quiver | (14-16)% increased Attack Speed |
| Suffix | IncreasedAttackSpeedNoCastSpeed | 1 | 45–45 | (essence/special only) | (7-9)% increased Attack Speed |
| Suffix | IncreasedCastSpeed | 20 | 1–80 | amulet, focus, ring, staff, wand | (43-48)% increased Cast Speed |
| Suffix | IncreasedCastSpeedNoAttackSpeed | 1 | 45–45 | (essence/special only) | (9-12)% increased Cast Speed |
| Suffix | IncreasedChaosDamage | 3 | 58–82 | (essence/special only) | (31-34)% increased Chaos Damage |
| Suffix | IncreasedDamagePerCurse | 1 | 1–1 | (essence/special only) | (10-20)% increased Damage with Hits per Curse on Enemy |
| Suffix | IncreasedDecay | 2 | 45–75 | staff, wand | (41-57)% increased Decay inflicted |
| Suffix | IncreasedDexterityAndIntelligence | 1 | 1–1 | (essence/special only) | (7-9)% increased Dexterity and Intelligence |
| Suffix | IncreasedEvasionRatingWhileLeeching | 1 | 1–1 | (essence/special only) | (40-60)% increased Evasion while Leeching |
| Suffix | IncreasedLife | 1 | 1–1 | (essence/special only) | +(205-221) to maximum Life |
| Suffix | IncreasedLifeLeechAmountGloves | 1 | 45–45 | decay | (30-40)% increased amount of Life Leeched |
| Suffix | IncreasedLifeLeechRate | 1 | 63–63 | (essence/special only) | Leech Life 150% faster |
| Suffix | IncreasedShieldBlockPercentage | 4 | 42–82 | (essence/special only) | +(7-8)% Chance to Block |
| Suffix | IncreasedStrengthAndDexterity | 1 | 1–1 | (essence/special only) | (7-9)% increased Strength and Dexterity |
| Suffix | IncreasedStrengthAndIntelligence | 1 | 1–1 | (essence/special only) | (7-9)% increased Strength and Intelligence |
| Suffix | IncreasedStunThreshold | 3 | 58–82 | (essence/special only) | (46-60)% increased Stun Threshold |
| Suffix | Intelligence | 9 | 1–81 | amulet, dagger, dex_int_armour, flail, helmet, int_armour, ring, sceptre, staff, str_dex_int_armour, str_int_armour, talisman, trap, wand, warstaff | +(34-36) to Intelligence |
| Suffix | InvocationMaximumEnergy | 1 | 1–1 | (essence/special only) | Invocated skills have (25-35)% increased Maximum Energy |
| Suffix | ItemFoundRarityIncrease | 5 | 3–75 | amulet, boots, gloves, helmet, ring | (22-25)% increased Rarity of Items found |
| Suffix | LeechAndLeechSpeed | 2 | 45–45 | decay | Leech (8-12)% of Physical Attack Damage as Life / Leech Life (15-25)% slower |
| Suffix | LifeGainOnHitCursedEnemy | 1 | 1–1 | (essence/special only) | Gain (1-10) Life per Cursed Enemy Hit with Attacks |
| Suffix | LifeGainPerTarget | 4 | 8–40 | gloves | Gain 5 Life per Enemy Hit with Attacks |
| Suffix | LifeGainPerTargetLocal | 4 | 8–40 | weapon | Grants 5 Life per Enemy Hit |
| Suffix | LifeGainedFromEnemyDeath | 8 | 1–77 | gloves, quiver, ring, staff, wand, weapon | Gain (69-84) Life per enemy killed |
| Suffix | LifeLeechAndRate | 5 | 1–1 | (essence/special only) | Leech (14-15)% of Physical Attack Damage as Life / Leech Life (20-25)% slower |
| Suffix | LifeLeechLocalPermyriad | 5 | 1–65 | weapon | Leeches (9-9.9)% of Physical Damage as Life |
| Suffix | LifeLeechNotRemovedOnFullLife | 1 | 1–1 | (essence/special only) | Life Leech effects are not removed when Unreserved Life is Filled |
| Suffix | LifeLeechOvercapLife | 1 | 1–1 | (essence/special only) | Life Leech can Overflow maximum Life |
| Suffix | LifeLeechPermyriad | 6 | 1–65 | gloves, ring | Leech (9-9.9)% of Physical Attack Damage as Life |
| Suffix | LifeOnHitIfCritRecently | 4 | 1–1 | (essence/special only) | Gain (13-15) Life per Enemy Hit with Attacks if you have dealt a Critical Hit Recently |
| Suffix | LifeRegeneration | 11 | 1–81 | amulet, belt, body_armour, boots, helmet, ring | (33.1-36) Life Regeneration per second |
| Suffix | LifeRegenerationWhileFrozen | 1 | 1–1 | (essence/special only) | Regenerate (5-15)% of maximum Life per second while Frozen |
| Suffix | LightRadiusAndAccuracy | 3 | 8–30 | helmet | +(41-60) to Accuracy Rating / 15% increased Light Radius |
| Suffix | LightRadiusAndManaRegeneration | 3 | 8–30 | ring, sceptre, staff, wand | (18-22)% increased Mana Regeneration Rate / 15% increased Light Radius |
| Suffix | LightningAndChaosDamageResistance | 1 | 65–65 | soul | +(3-31)% to Lightning and Chaos Resistances |
| Suffix | LightningDamageCanIgnite | 1 | 65–65 | (essence/special only) | Lightning Damage from Hits also Contributes to Flammability and Ignite Magnitudes |
| Suffix | LightningResistance | 8 | 1–82 | amulet, armour, belt, ring | +(41-45)% to Lightning Resistance |
| Suffix | LightningResistanceAndMax | 8 | 1–1 | (essence/special only) | +3% to Maximum Lightning Resistance / +(36-40)% to Lightning Resistance |
| Suffix | LocalAdditionalChainChance | 1 | 45–45 | (essence/special only) | Projectile Attacks have (25-35)% chance to Chain |
| Suffix | LocalAttributeRequirements | 5 | 24–60 | body_armour, boots, focus, gloves, helmet, sceptre, shield, staff, wand, weapon | 35% reduced Attribute Requirements |
| Suffix | LocalBaseCriticalStrikeChance | 6 | 1–73 | (essence/special only) | +(4.41-5)% to Critical Hit Chance |
| Suffix | LocalCriticalStrikeChance | 6 | 1–73 | weapon | (57-66)% increased Critical Hit Chance |
| Suffix | LocalCriticalStrikeMultiplier | 6 | 8–73 | weapon | +(23-25)% to Critical Damage Bonus |
| Suffix | LocalIncreaseSocketedAuraLevel | 1 | 63–63 | (essence/special only) | +2 to Level of Socketed Aura Gems |
| Suffix | LocalIncreasedAttackSpeed | 8 | 1–77 | ranged, weapon | (26-28)% increased Attack Speed |
| Suffix | LocalLightRadiusAndAccuracy | 3 | 8–30 | weapon | +(41-60) to Accuracy Rating / 15% increased Light Radius |
| Suffix | LocalMeleeWeaponRange | 4 | 58–82 | (essence/special only) | +3 to Weapon Range |
| Suffix | LocalSocketItemsEffect | 2 | 1–65 | (essence/special only) | (20-30)% increased effect of Socketed Augment Items |
| Suffix | LocalStunDamageIncrease | 6 | 5–74 | weapon | Causes (71-80)% increased Stun Buildup |
| Suffix | LocalStunDuration | 6 | 5–71 | (essence/special only) | (27-30)% increased Stun Duration |
| Suffix | ManaCostEfficiency | 2 | 72–72 | (essence/special only) | (28-32)% increased Mana Cost Efficiency |
| Suffix | ManaGainOnHitCursedEnemy | 1 | 1–1 | (essence/special only) | Gain (1-10) Mana per Cursed Enemy Hit with Attacks |
| Suffix | ManaGainedFromEnemyDeath | 8 | 1–78 | gloves, quiver, ring, staff, wand, weapon | Gain (36-45) Mana per enemy killed |
| Suffix | ManaGainedOnBlock | 1 | 63–63 | (essence/special only) | Recover 5% of your maximum Mana when you Block |
| Suffix | ManaLeechAndRate | 5 | 1–1 | (essence/special only) | Leech (12-13)% of Physical Attack Damage as Mana / Leech Mana (20-25)% slower |
| Suffix | ManaLeechLocalPermyriad | 5 | 1–65 | weapon | Leeches (8-8.9)% of Physical Damage as Mana |
| Suffix | ManaLeechPermyriad | 5 | 1–65 | gloves, ring | Leech (8-8.9)% of Physical Attack Damage as Mana |
| Suffix | ManaRegeneration | 12 | 1–79 | amulet, focus, genesis_tree_caster, ring, sceptre, staff, wand | (90-104)% increased Mana Regeneration Rate |
| Suffix | ManaRegenerationWhileShocked | 1 | 63–63 | (essence/special only) | 70% increased Mana Regeneration Rate while Shocked |
| Suffix | ManaReservationEfficiency | 4 | 42–82 | (essence/special only) | (9-10)% increased Mana Reservation Efficiency of Skills |
| Suffix | MarkCastSpeed | 1 | 1–1 | (essence/special only) | Mark Skills have (15-25)% increased Use Speed |
| Suffix | MarkDuration | 2 | 45–75 | marksman | Mark Skills have (75-100)% increased Skill Effect Duration |
| Suffix | MarkEffect | 2 | 63–65 | (essence/special only) | (40-50)% increased Effect of your Mark Skills |
| Suffix | MarkSkillGemLevels | 2 | 45–65 | marksman | +(3-4) to Level of all Mark Skills |
| Suffix | MarkUseSpeed | 2 | 45–75 | marksman | Mark Skills have (24-39)% increased Use Speed |
| Suffix | MarkedEnemyTakesIncreasedDamage | 2 | 1–1 | (essence/special only) | Enemies you Mark take (6-10)% increased Damage |
| Suffix | MaximumChaosResistance | 3 | 68–81 | shield | +3% to Maximum Chaos Resistance |
| Suffix | MaximumColdResist | 3 | 68–81 | shield | +3% to Maximum Cold Resistance |
| Suffix | MaximumDarkness | 2 | 50–75 | dagger | +(7-10) to Maximum Darkness |
| Suffix | MaximumElementalInfusion | 4 | 1–79 | staff, wand | +2 to maximum number of Elemental Infusions |
| Suffix | MaximumElementalResistance | 2 | 75–81 | shield | +2% to all Maximum Elemental Resistances |
| Suffix | MaximumFireResist | 3 | 68–81 | shield | +3% to Maximum Fire Resistance |
| Suffix | MaximumLifeOnKillPercent | 8 | 1–1 | (essence/special only) | Recover 3% of maximum Life on Kill |
| Suffix | MaximumLightningResistance | 3 | 68–81 | shield | +3% to Maximum Lightning Resistance |
| Suffix | MaximumManaOnKillPercent | 8 | 1–1 | (essence/special only) | Recover 3% of maximum Mana on Kill |
| Suffix | MaximumPuppeteerStacks | 1 | 65–65 | (essence/special only) | +(3-4) maximum stacks of Puppet Master |
| Suffix | MaximumRage | 4 | 55–75 | mace, sword, talisman | +(13-18) to Maximum Rage |
| Suffix | MinionAdditionalProjectileChance | 1 | 1–1 | (essence/special only) | Minions have +(50-100)% Surpassing chance to fire an additional Projectile |
| Suffix | MinionAreaOfEffect | 5 | 23–73 | genesis_tree_minion | Minions have (21-24)% increased Area of Effect |
| Suffix | MinionAttackSpeedAndCastSpeed | 4 | 31–80 | genesis_tree_minion | Minions have (9-10)% increased Attack and Cast Speed |
| Suffix | MinionCommandSkillSpeed | 1 | 1–1 | (essence/special only) | Minions have (20-30)% increased Skill Speed with Command Skills |
| Suffix | MinionCooldownRecoveryRate | 1 | 1–1 | (essence/special only) | Minions have (21-29)% increased Cooldown Recovery Rate |
| Suffix | MinionCriticalStrikeChanceIncrease | 6 | 18–81 | genesis_tree_minion | Minions have (45-52)% increased Critical Hit Chance |
| Suffix | MinionCriticalStrikeMultiplier | 6 | 17–80 | genesis_tree_minion | Minions have (31-35)% increased Critical Damage Bonus |
| Suffix | MinionDamagingAilments | 1 | 45–45 | (essence/special only) | Minions have (40-49)% increased Magnitude of Damaging Ailments |
| Suffix | MinionDuration | 1 | 1–1 | (essence/special only) | (35-49)% increased Minion Duration |
| Suffix | MinionElementalResistance | 6 | 22–73 | genesis_tree_minion | Minions have +(23-25)% to all Elemental Resistances |
| Suffix | MinionImmobilisationBuildup | 6 | 16–74 | genesis_tree_minion | Minions have (50-55)% increased Immobilisation buildup |
| Suffix | MinionLife | 6 | 2–80 | sceptre | Minions have (46-50)% increased maximum Life |
| Suffix | MinionMeleeSplash | 1 | 1–1 | (essence/special only) | Minions' Strikes have Melee Splash |
| Suffix | MinionMovementSpeed | 4 | 27–77 | genesis_tree_minion | Minions have (14-16)% increased Movement Speed |
| Suffix | MinionReservationEfficiency | 1 | 1–1 | (essence/special only) | (7-10)% increased Reservation Efficiency of Minion Skills |
| Suffix | MovementSpeedDuringFlaskEffect | 1 | 63–63 | (essence/special only) | 10% increased Movement Speed during any Flask Effect |
| Suffix | MovementSpeedOnBurningChilledShockedGround | 1 | 63–63 | (essence/special only) | 12% increased Movement speed while on Burning, Chilled or Shocked ground |
| Suffix | MovementSpeedPerPoisonOnSelfAndReflectPoisonToSelf | 1 | 1–1 | (essence/special only) | (8-10)% increased Movement Speed for each Poison on you up to a maximum of 50% / Poison you inflict is Reflected to you |
| Suffix | MovementVelocityPenaltyWhilePerformingAction | 1 | 55–55 | bow, crossbow, spear | (10-20)% reduced Movement Speed Penalty from using Skills while moving |
| Suffix | NearbyEnemiesChilledOnBlock | 1 | 63–63 | (essence/special only) | Chill Nearby Enemies when you Block |
| Suffix | OfferingDuration | 5 | 15–79 | genesis_tree_minion | Offering Skills have (46-55)% increased Duration |
| Suffix | OnslaughtOnHitChance | 4 | 1–1 | (essence/special only) | (26-30)% chance to gain Onslaught for 4 seconds on Hit |
| Suffix | OnslaughtWhenHitChance | 1 | 63–63 | (essence/special only) | Gain Onslaught for 3 seconds when Hit |
| Suffix | OnslaughtWhenHitForDuration | 1 | 63–63 | (essence/special only) | You gain Onslaught for 6 seconds when Hit |
| Suffix | PercentDamageGoesToMana | 5 | 31–80 | amulet | (22-24)% of Damage taken Recouped as Mana |
| Suffix | PercentageDexterity | 1 | 72–72 | (essence/special only) | (7-10)% increased Dexterity |
| Suffix | PercentageIntelligence | 1 | 72–72 | (essence/special only) | (7-10)% increased Intelligence |
| Suffix | PercentageStrength | 1 | 72–72 | (essence/special only) | (7-10)% increased Strength |
| Suffix | PhysicalAddedAsFirePerRage | 1 | 1–1 | (essence/special only) | Gain 1% of Physical Damage as Extra Fire Damage per Rage |
| Suffix | PhysicalDamageOverTimeMultiplier | 2 | 68–80 | amulet_elder, gloves_elder | +(16-20)% to Physical Damage over Time Multiplier |
| Suffix | PoisonDuration | 2 | 30–60 | (essence/special only) | (13-18)% increased Poison Duration |
| Suffix | PoisonDurationChaosDamage | 1 | 1–1 | (essence/special only) | (26-30)% increased Chaos Damage / (13-18)% increased Poison Duration |
| Suffix | PoisonOnCrit | 1 | 1–1 | (essence/special only) | Critical Hits Poison the enemy |
| Suffix | PowerChargeOnBlock | 1 | 63–63 | (essence/special only) | 25% chance to gain a Power Charge when you Block |
| Suffix | PowerChargeOnCriticalStrikeChance | 1 | 1–1 | (essence/special only) | (5-10)% chance to gain a Power Charge on Critical Hit |
| Suffix | PowerChargeOnStun | 1 | 1–1 | (essence/special only) | (10-30)% chance to gain a Power Charge when you Stun |
| Suffix | PowerFrenzyOrEnduranceChargeOnKill | 1 | 63–63 | (essence/special only) | 16% chance to gain a Power, Frenzy, or Endurance Charge on kill |
| Suffix | PresenceRadius | 5 | 23–72 | sceptre | (66-80)% increased Presence Area of Effect |
| Suffix | ProjectileChanceToFork | 2 | 1–1 | (essence/special only) | Projectiles have (31-40)% chance to Fork |
| Suffix | ProjectileForkChanceIfMeleeRecently | 2 | 1–1 | (essence/special only) | Projectiles have (45-55)% chance to Fork if you've dealt a Melee Hit in the past eight seconds |
| Suffix | ProjectileSpeedModifiersApplyToProjectileDamageAndIncreasedProjectileSpeed | 3 | 1–1 | (essence/special only) | (17-23)% increased Projectile Speed / Increases and reductions to Projectile speed also apply to Projectile Damage |
| Suffix | RageLossDelay | 2 | 45–75 | berserking | Inherent Rage loss starts (3-5) seconds later |
| Suffix | RageOnHit | 1 | 1–1 | (essence/special only) | Gain (1-3) Rage on Melee Hit |
| Suffix | RecoverLifeOnWarcry | 2 | 45–75 | berserking | Recover (4-5)% of maximum Life when you use a Warcry |
| Suffix | ReducedBleedDuration | 5 | 21–76 | body_armour | (56-60)% reduced Duration of Bleeding on You |
| Suffix | ReducedBurnDuration | 5 | 21–76 | body_armour | (56-60)% reduced Ignite Duration on you |
| Suffix | ReducedChillDuration | 5 | 20–75 | boots | (56-60)% reduced Chill Duration on you |
| Suffix | ReducedCriticalStrikeDamageTaken | 4 | 1–65 | soul | Hits against you have (10-99)% reduced Critical Damage Bonus |
| Suffix | ReducedCurseEffect | 1 | 1–1 | (essence/special only) | (20-30)% reduced effect of Curses on you |
| Suffix | ReducedExtraDamageFromCrits | 5 | 33–81 | str_dex_shield | Hits against you have (48-54)% reduced Critical Damage Bonus |
| Suffix | ReducedFreezeDuration | 5 | 20–75 | boots | (56-60)% reduced Freeze Duration on you |
| Suffix | ReducedPhysicalDamageTaken | 5 | 32–77 | str_shield | 8% additional Physical Damage Reduction |
| Suffix | ReducedPoisonDuration | 6 | 1–76 | body_armour | (56-60)% reduced Poison Duration on you |
| Suffix | ReducedReservation | 4 | 42–82 | (essence/special only) | 10% increased Mana Reservation Efficiency of Skills |
| Suffix | ReducedShockChance | 6 | 10–82 | (essence/special only) | (56-60)% chance to Avoid being Shocked |
| Suffix | ReducedShockDuration | 5 | 20–75 | boots | (56-60)% reduced Shock duration on you |
| Suffix | ReflectDamageTaken | 1 | 63–63 | (essence/special only) | You and your Minions take 40% reduced Reflected Damage |
| Suffix | RemnantGrantEffectTwiceChance | 6 | 1–73 | genesis_tree_caster | (15-16)% chance for Remnants you pick up to count as picking up an additional Remnant |
| Suffix | RemnantPickupRadiusIncrease | 6 | 25–76 | genesis_tree_caster | Remnants can be collected from (44-51)% further away |
| Suffix | ReservationEfficiency | 1 | 1–1 | (essence/special only) | (6-10)% increased Reservation Efficiency of Skills |
| Suffix | SealGainFrequency | 1 | 1–1 | (essence/special only) | Sealed Skills have (21-35)% increased Seal gain frequency |
| Suffix | ShockChanceIncrease | 5 | 15–75 | staff, wand | (91-100)% increased chance to Shock |
| Suffix | SkillEffectDuration | 4 | 45–78 | chronomancy | (30-40)% increased Skill Effect Duration |
| Suffix | SlowPotency | 1 | 45–45 | (essence/special only) | (15-30)% reduced Slowing Potency of Debuffs on You |
| Suffix | SocketedGemsDealAdditionalFireDamage | 1 | 63–63 | (essence/special only) | Socketed Gems deal 175 to 225 Added Fire Damage |
| Suffix | SocketedGemsDealMoreElementalDamage | 1 | 63–63 | (essence/special only) | Socketed Gems deal 30% more Elemental Damage |
| Suffix | SocketedGemsHaveMoreAttackAndCastSpeed | 2 | 63–63 | (essence/special only) | Socketed Gems have 16% more Attack and Cast Speed |
| Suffix | SocketedGemsNonCurseAuraEffect | 1 | 63–63 | (essence/special only) | Socketed Non-Curse Aura Gems have 20% increased Aura Effect |
| Suffix | SocketedSkillsCriticalChance | 1 | 63–63 | (essence/special only) | Socketed Gems have +3.5% Critical Hit Chance |
| Suffix | SpellAreaOfEffectPercent | 4 | 23–69 | genesis_tree_caster | Spell Skills have (12-14)% increased Area of Effect |
| Suffix | SpellChanceToFireTwoAdditionalProjectiles | 2 | 45–78 | staff, wand | (16-20)% chance for Spell Skills to fire 2 additional Projectiles |
| Suffix | SpellCriticalStrikeChance | 18 | 11–81 | focus, genesis_tree_caster, staff, wand | (22-25)% increased Critical Hit Chance for Spells |
| Suffix | SpellCriticalStrikeMultiplier | 18 | 8–80 | focus, genesis_tree_caster, staff, wand | (26-29)% increased Critical Spell Damage Bonus |
| Suffix | SpellElementalAilmentMagnitude | 1 | 1–1 | (essence/special only) | (30-40)% increased Magnitude of Elemental Ailments you inflict with Spells |
| Suffix | SpellImpaleEffect | 1 | 1–1 | (essence/special only) | (20-30)% increased Magnitude of Impales inflicted with Spells |
| Suffix | SpiritPresenceAreaOfEffectHybrid | 1 | 65–65 | (essence/special only) | (8-12)% increased Spirit / (50-60)% increased Presence Area of Effect |
| Suffix | SpreadMarkOnConsume | 2 | 1–1 | (essence/special only) | When your Marks are Consumed, they have (20-29)% chance to Mark another Enemy within 3 metres |
| Suffix | Strength | 9 | 1–81 | amulet, axe, belt, crossbow, flail, mace, ring, sceptre, spear, str_armour, str_dex_armour, str_dex_int_armour, str_int_armour, sword, talisman | +(34-36) to Strength |
| Suffix | StunThreshold | 11 | 1–80 | belt, body_armour, boots, shield | +(305-352) to Stun Threshold |
| Suffix | SummonTotemCastSpeed | 5 | 42–82 | (essence/special only) | (36-45)% increased Totem Placement speed |
| Suffix | SupportDamageOverTime | 1 | 63–63 | (essence/special only) | Socketed Gems deal 30% more Damage over Time |
| Suffix | TemporaryMinionLimit | 2 | 1–25 | (essence/special only) | Temporary Minion Skills have +(1-2) to Limit of Minions summoned |
| Suffix | TrapCooldownRecoveryWeapon | 3 | 42–80 | trap | (32-38)% increased Cooldown Recovery Rate for throwing Traps |
| Suffix | TrapGlobalLimit | 2 | 50–70 | trap | +2 to Trap Limit |
| Suffix | WarcriesExertAnAdditionalAttack | 1 | 45–45 | mace, talisman | Warcries Empower an additional Attack |
| Suffix | WarcryAreaOfEffect | 2 | 45–75 | berserking | Warcry Skills have (30-50)% increased Area of Effect |
| Suffix | WarcryCooldownSpeed | 2 | 45–75 | berserking | (37-50)% increased Warcry Cooldown Recovery Rate |
| Suffix | WarcrySpeed | 2 | 45–75 | berserking | (37-50)% increased Warcry Speed |
| Suffix | WardOnBlock | 1 | 13–13 | (essence/special only) | Recover (10-15) Runic Ward when you Block |
| Suffix | WitheredEffect | 4 | 45–78 | decay, staff, wand | (31-37)% increased Withered Magnitude |
