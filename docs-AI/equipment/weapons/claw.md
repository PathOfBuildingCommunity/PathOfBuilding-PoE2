# Claws

[← Back to index](../../README.md)


**Data file:** [`src/Data/Bases/claw.lua`](../../../src/Data/Bases/claw.lua)  
**Uniques file:** [`src/Data/Uniques/claw.lua`](../../../src/Data/Uniques/claw.lua)  
**Export source:** [`src/Export/Bases/claw.txt`](../../../src/Export/Bases/claw.txt)

## Summary

- **13** base types (13 normal, 0 hidden/special such as unique-only, Runeforged or Demigod bases).
- **0** uniques defined.
- Item types: `Claw` ×13
- Base families (region tags): ezomyte ×3, maraketh ×3, vaal ×2

## How PoB handles it

Claws are one-handed melee weapons. No skill gem lists Claw as its specific requirement.

Weapon type info from `data.weaponTypeInfo` in [Data.lua](../../../src/Modules/Data.lua):

| Type | One-handed | Melee | ModFlag |
|---|---|---|---|
| Claw | Yes | Yes | Claw |

## Base types

| Name | Type | Level | Requires | Physical | Elemental/Chaos | Crit | APS | Range | Base pDPS | Implicit |
|---|---|---|---|---|---|---|---|---|---|---|
| Crude Claw | Claw | 1 | — | 4–10 | — | 5% | 1.65 | 11 | 11.5 | — |
| Pict Claw | Claw | 6 | 14 Dex | 4–16 | — | 5% | 1.7 | 11 | 17.0 | — |
| Wolfbone Claw | Claw | 12 | 24 Dex | 7–23 | — | 5% | 1.6 | 11 | 24.0 | Grants 8 Life per Enemy Hit |
| Forked Claw | Claw | 16 | 31 Dex | 10–26 | — | 5% | 1.55 | 11 | 27.9 | — |
| Plated Claw | Claw | 22 | 41 Dex | 13–31 | — | 5% | 1.6 | 11 | 35.2 | — |
| Edged Claw | Claw | 28 | 52 Dex | 11–38 | — | 5% | 1.7 | 11 | 41.6 | (15-25)% chance to Blind Enemies on hit |
| Arced Claw | Claw | 33 | 60 Dex | 12–46 | — | 5% | 1.65 | 11 | 47.8 | — |
| Hooked Claw | Claw | 36 | 65 Dex | 16–49 | — | 5% | 1.55 | 11 | 50.4 | — |
| Razorglass Claw | Claw | 45 | 80 Dex | 23–54 | — | 5% | 1.6 | 11 | 61.6 | — |
| Sharktooth Claw | Claw | 49 | 87 Dex | 25–52 | — | 5% | 1.7 | 11 | 65.5 | — |
| Armoured Claw | Claw | 52 | 92 Dex | 27–63 | — | 5% | 1.55 | 11 | 69.8 | — |
| Piercing Claw | Claw | 55 | 97 Dex | 23–68 | — | 5% | 1.6 | 11 | 72.8 | — |
| Talon Claw | Claw | 65 | 114 Dex | 23–79 | — | 5% | 1.65 | 11 | 84.1 | — |

_Base pDPS = average base physical damage × attacks per second, before quality and modifiers._

## Craftable affixes (21 groups)

Computed from `ModItem.lua`: a mod is listed if, for at least one normal base in this category, the first `weightKey` matching the base's tags has a weight above 0 (the same rule the game uses). Essence-only or zero-weight mods are excluded.

| Type | Group | Tiers | Level | Highest tier text |
|---|---|---|---|---|
| Prefix | IncreasedWeaponElementalDamagePercent | 6 | 4–81 | (87-100)% increased Elemental Damage with Attacks |
| Prefix | LocalAccuracyRating | 9 | 8–76 | +(451-550) to Accuracy Rating |
| Prefix | LocalColdDamage | 10 | 1–81 | Adds (72-81) to (110-123) Cold Damage |
| Prefix | LocalFireDamage | 10 | 1–81 | Adds (88-101) to (133-154) Fire Damage |
| Prefix | LocalIncreasedPhysicalDamagePercentAndAccuracyRating | 8 | 8–81 | (75-79)% increased Physical Damage / +(175-200) to Accuracy Rating |
| Prefix | LocalLightningDamage | 10 | 1–81 | Adds (1-12) to (202-234) Lightning Damage |
| Prefix | LocalPhysicalDamage | 9 | 1–75 | Adds (26-39) to (44-66) Physical Damage |
| Prefix | LocalPhysicalDamagePercent | 8 | 1–82 | (170-179)% increased Physical Damage |
| Suffix | Dexterity | 8 | 1–74 | +(31-33) to Dexterity |
| Suffix | GlobalIncreaseMeleeSkillGemLevel | 4 | 18–81 | +4 to Level of all Melee Skills |
| Suffix | LifeGainPerTargetLocal | 4 | 8–40 | Grants 5 Life per Enemy Hit |
| Suffix | LifeGainedFromEnemyDeath | 8 | 1–77 | Gain (69-84) Life per enemy killed |
| Suffix | LifeLeechLocalPermyriad | 4 | 21–65 | Leeches (9-9.9)% of Physical Damage as Life |
| Suffix | LocalAttributeRequirements | 5 | 24–60 | 35% reduced Attribute Requirements |
| Suffix | LocalCriticalStrikeChance | 6 | 1–73 | (57-66)% increased Critical Hit Chance |
| Suffix | LocalCriticalStrikeMultiplier | 6 | 8–73 | +(23-25)% to Critical Damage Bonus |
| Suffix | LocalIncreasedAttackSpeed | 8 | 1–77 | (26-28)% increased Attack Speed |
| Suffix | LocalLightRadiusAndAccuracy | 3 | 8–30 | +(41-60) to Accuracy Rating / 15% increased Light Radius |
| Suffix | LocalStunDamageIncrease | 6 | 5–74 | Causes (71-80)% increased Stun Buildup |
| Suffix | ManaGainedFromEnemyDeath | 8 | 1–78 | Gain (36-45) Mana per enemy killed |
| Suffix | ManaLeechLocalPermyriad | 4 | 21–65 | Leeches (8-8.9)% of Physical Damage as Mana |

## Uniques (0)

_No uniques are currently defined in this category's uniques file._
