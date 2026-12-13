# Wands

[← Back to index](../../README.md)


**Data file:** [`src/Data/Bases/wand.lua`](../../../src/Data/Bases/wand.lua)  
**Uniques file:** [`src/Data/Uniques/wand.lua`](../../../src/Data/Uniques/wand.lua)  
**Export source:** [`src/Export/Bases/wand.txt`](../../../src/Export/Bases/wand.txt)

## Summary

- **19** base types (14 normal, 5 hidden/special such as unique-only, Runeforged or Demigod bases).
- **8** uniques defined.
- Item types: `Wand` ×19

## How PoB handles it

Wands are one-handed and **not** melee. Most wands grant a spell via their implicit (`Grants Skill: ...`).

Weapon type info from `data.weaponTypeInfo` in [Data.lua](../../../src/Modules/Data.lua):

| Type | One-handed | Melee | ModFlag |
|---|---|---|---|
| Wand | Yes | No | Wand |

Skills granted by base implicits: **Level (1-20) Chaos Bolt** (3), **Level (1-20) Bone Blast** (1), **Level (1-20) Mana Drain** (1), **Level (1-20) Power Siphon** (1), **Level (1-20) Volatile Dead** (1), **Level (1-20) Galvanic Field** (1), **Level (1-20) Decompose** (1), **Level (1-20) Exsanguinate** (1), **Level (1-20) Shard of Winter** (1), **Level (1-20) Burning Effigy** (1), **Level (1-20) Wither** (1), **Level (1-20) Spellslinger** (1), **Level (1-20) Coiling Bolts** (1)

## Base types

| Name | Type | Level | Requires | Implicit |
|---|---|---|---|---|
| Attuned Wand | Wand | 1 | — | Grants Skill: Level (1-20) Mana Drain |
| Bone Wand | Wand | 1 | — | Grants Skill: Level (1-20) Bone Blast |
| Withered Wand | Wand | 1 | — | Grants Skill: Level (1-20) Chaos Bolt |
| Siphoning Wand | Wand | 11 | 23 Int | Grants Skill: Level (1-20) Power Siphon |
| Volatile Wand | Wand | 16 | 31 Int | Grants Skill: Level (1-20) Volatile Dead |
| Galvanic Wand | Wand | 25 | 46 Int | Grants Skill: Level (1-20) Galvanic Field |
| Acrid Wand | Wand | 33 | 60 Int | Grants Skill: Level (1-20) Decompose |
| Offering Wand | Wand | 38 | 68 Int | Grants Skill: Level (1-20) Exsanguinate |
| Frigid Wand | Wand | 45 | 80 Int | Grants Skill: Level (1-20) Shard of Winter |
| Searing Wand | Wand | 45 | 80 Int | Grants Skill: Level (1-20) Burning Effigy |
| Torture Wand | Wand | 49 | 87 Int | Grants Skill: Level (1-20) Chaos Bolt |
| Critical Wand | Wand | 54 | 96 Int | Grants Skill: Level (1-20) Chaos Bolt |
| Primordial Wand | Wand | 57 | 101 Int | Grants Skill: Level (1-20) Wither |
| Dueling Wand | Wand | 61 | 108 Int | Grants Skill: Level (1-20) Spellslinger |

_Base pDPS = average base physical damage × attacks per second, before quality and modifiers._

<details><summary>Hidden / special bases (5)</summary>

| Name | Type | Level | Requires | Implicit |
|---|---|---|---|---|
| Runemastered Runic Fork | Wand | 65 | 114 Int | (30-50)% chance for Spell Skills to fire 2 additional Projectiles |
| Runemastered Runic Fork | Wand | 65 | 114 Int | (30-50)% increased Mana Regeneration Rate |
| Runemastered Runic Fork | Wand | 65 | 114 Int | +300 to maximum Runic Ward |
| Runic Fork | Wand | 65 | 114 Int | — |
| Twisted Wand | Wand | 65 | 114 Int | Grants Skill: Level (1-20) Coiling Bolts |

</details>

## Craftable affixes (31 groups)

Computed from `ModItem.lua`: a mod is listed if, for at least one normal base in this category, the first `weightKey` matching the base's tags has a weight above 0 (the same rule the game uses). Essence-only or zero-weight mods are excluded.

| Type | Group | Tiers | Level | Highest tier text |
|---|---|---|---|---|
| Prefix | DamageGainedAsCold | 6 | 5–80 | Gain (28-30)% of Damage as Extra Cold Damage |
| Prefix | DamageGainedAsFire | 6 | 5–80 | Gain (28-30)% of Damage as Extra Fire Damage |
| Prefix | DamageGainedAsLightning | 6 | 5–80 | Gain (28-30)% of Damage as Extra Lightning Damage |
| Prefix | GlobalIncreaseChaosSpellSkillGemLevelWeapon | 4 | 2–75 | +4 to Level of all Chaos Spell Skills |
| Prefix | GlobalIncreaseColdSpellSkillGemLevelWeapon | 4 | 2–75 | +4 to Level of all Cold Spell Skills |
| Prefix | GlobalIncreaseFireSpellSkillGemLevelWeapon | 4 | 2–75 | +4 to Level of all Fire Spell Skills |
| Prefix | GlobalIncreaseLightningSpellSkillGemLevelWeapon | 4 | 2–75 | +4 to Level of all Lightning Spell Skills |
| Prefix | GlobalIncreasePhysicalSpellSkillGemLevelWeapon | 4 | 2–75 | +4 to Level of all Physical Spell Skills |
| Prefix | GlobalIncreaseSpellSkillGemLevelWeapon | 3 | 5–60 | +3 to Level of all Spell Skills |
| Prefix | IncreasedMana | 11 | 1–70 | +(150-164) to maximum Mana |
| Prefix | WandMoreSpellDamage | 8 | 1–80 | (52-57)% more Spell Damage |
| Prefix | WandMoreSpellDamageManaHybrid | 7 | 2–80 | (25-28)% more Spell Damage / +(42-45) to maximum Mana |
| Suffix | AdditionalPowerChargeChance | 1 | 50–50 | (30-50)% chance when you gain a Power Charge to gain an additional Power Charge |
| Suffix | CurseEffectiveness | 2 | 45–75 | (19-25)% increased Curse Magnitudes |
| Suffix | ElementalExposureEffect | 2 | 40–70 | (41-55)% increased Exposure Effect |
| Suffix | FreezeDamageIncrease | 5 | 15–75 | (71-80)% increased Freeze Buildup |
| Suffix | IgniteChanceIncrease | 5 | 15–75 | (91-100)% increased Flammability Magnitude |
| Suffix | IncreasedCastSpeed | 7 | 1–80 | (28-30)% increased Cast Speed |
| Suffix | IncreasedDecay | 2 | 45–75 | (41-57)% increased Decay inflicted |
| Suffix | Intelligence | 8 | 1–74 | +(31-33) to Intelligence |
| Suffix | LifeGainedFromEnemyDeath | 8 | 1–77 | Gain (69-84) Life per enemy killed |
| Suffix | LightRadiusAndManaRegeneration | 3 | 8–30 | (18-22)% increased Mana Regeneration Rate / 15% increased Light Radius |
| Suffix | LocalAttributeRequirements | 5 | 24–60 | 35% reduced Attribute Requirements |
| Suffix | ManaGainedFromEnemyDeath | 8 | 1–78 | Gain (36-45) Mana per enemy killed |
| Suffix | ManaRegeneration | 6 | 1–79 | (60-69)% increased Mana Regeneration Rate |
| Suffix | MaximumElementalInfusion | 2 | 65–79 | +2 to maximum number of Elemental Infusions |
| Suffix | ShockChanceIncrease | 5 | 15–75 | (91-100)% increased chance to Shock |
| Suffix | SpellChanceToFireTwoAdditionalProjectiles | 2 | 45–78 | (16-20)% chance for Spell Skills to fire 2 additional Projectiles |
| Suffix | SpellCriticalStrikeChance | 6 | 11–76 | (60-73)% increased Critical Hit Chance for Spells |
| Suffix | SpellCriticalStrikeMultiplier | 6 | 8–73 | (35-39)% increased Critical Spell Damage Bonus |
| Suffix | WitheredEffect | 2 | 50–78 | (31-37)% increased Withered Magnitude |

## Uniques (8)

| Unique | Base | Source | League |
|---|---|---|---|
| Adonia's Ego | Siphoning Wand | — | Dawn of the Hunt |
| Cursecarver | Acrid Wand | — | Dawn of the Hunt |
| Enezun's Charge | Volatile Wand | — | — |
| Lifesprig | Attuned Wand | — | — |
| Liminal Coil | Twisted Wand | — | Runes of Aldur |
| Runeseeker's Call | Runic Fork | — | Runes of Aldur |
| Sanguine Diviner | Bone Wand | — | — |
| The Wicked Quill | Withered Wand | — | Dawn of the Hunt |
