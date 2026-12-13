# Flails

[← Back to index](../../README.md)


**Data file:** [`src/Data/Bases/flail.lua`](../../../src/Data/Bases/flail.lua)  
**Uniques file:** [`src/Data/Uniques/flail.lua`](../../../src/Data/Uniques/flail.lua)  
**Export source:** [`src/Export/Bases/flail.txt`](../../../src/Export/Bases/flail.txt)

## Summary

- **13** base types (13 normal, 0 hidden/special such as unique-only, Runeforged or Demigod bases).
- **0** uniques defined.
- Item types: `Flail` ×13
- Base families (region tags): ezomyte ×3, maraketh ×3, vaal ×2, karui ×2, oriath ×2, thebeast ×1

## How PoB handles it

Flails are one-handed melee weapons with their own `Flail` ModFlag.

Weapon type info from `data.weaponTypeInfo` in [Data.lua](../../../src/Modules/Data.lua):

| Type | One-handed | Melee | ModFlag |
|---|---|---|---|
| Flail | Yes | Yes | Flail |

## Base types

| Name | Type | Level | Requires | Physical | Elemental/Chaos | Crit | APS | Range | Base pDPS | Implicit |
|---|---|---|---|---|---|---|---|---|---|---|
| Splintered Flail | Flail | 1 | — | 6–9 | — | 10% | 1.45 | 13 | 10.9 | — |
| Chain Flail | Flail | 6 | 12 Str | 8–14 | — | 10% | 1.45 | 13 | 15.9 | — |
| Holy Flail | Flail | 11 | 18 Str/9 Int | 10–17 | — | 10% | 1.45 | 13 | 19.6 | — |
| Iron Flail | Flail | 16 | 25 Str/12 Int | 14–23 | — | 10% | 1.45 | 13 | 26.8 | — |
| Twin Flail | Flail | 20 | 30 Str/14 Int | 8–18 | — | 10% | 1.4 | 13 | 18.2 | Bifurcates Critical Hits |
| Slender Flail | Flail | 26 | 38 Str/17 Int | 19–32 | — | 8% | 1.5 | 13 | 38.2 | — |
| Stone Flail | Flail | 33 | 47 Str/20 Int | 23–38 | — | 10% | 1.45 | 13 | 44.2 | Unblockable |
| Ring Flail | Flail | 38 | 54 Str/23 Int | 23–44 | — | 10% | 1.45 | 13 | 48.6 | — |
| Guarded Flail | Flail | 45 | 63 Str/26 Int | 31–57 | — | 10% | 1.4 | 13 | 61.6 | — |
| Icicle Flail | Flail | 47 | 66 Str/27 Int | — | 24–55 Cold | 10% | 1.45 | 13 | 0.0 | — |
| Tearing Flail | Flail | 54 | 75 Str/30 Int | 28–58 | — | 12.5% | 1.4 | 13 | 60.2 | — |
| Great Flail | Flail | 57 | 79 Str/32 Int | 35–58 | — | 10% | 1.45 | 13 | 67.4 | — |
| Abyssal Flail | Flail | 61 | 84 Str/34 Int | 34–63 | — | 10% | 1.45 | 13 | 70.3 | — |

_Base pDPS = average base physical damage × attacks per second, before quality and modifiers._

## Craftable affixes (22 groups)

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
| Suffix | GlobalIncreaseMeleeSkillGemLevel | 4 | 18–81 | +4 to Level of all Melee Skills |
| Suffix | Intelligence | 8 | 1–74 | +(31-33) to Intelligence |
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
| Suffix | Strength | 8 | 1–74 | +(31-33) to Strength |

## Uniques (0)

_No uniques are currently defined in this category's uniques file._
