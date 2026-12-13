# Axes

[← Back to index](../../README.md)


**Data file:** [`src/Data/Bases/axe.lua`](../../../src/Data/Bases/axe.lua)  
**Uniques file:** [`src/Data/Uniques/axe.lua`](../../../src/Data/Uniques/axe.lua)  
**Export source:** [`src/Export/Bases/axe.txt`](../../../src/Export/Bases/axe.txt)

## Summary

- **26** base types (26 normal, 0 hidden/special such as unique-only, Runeforged or Demigod bases).
- **0** uniques defined.
- Item types: `One Hand Axe` ×13, `Two Hand Axe` ×13
- Base families (region tags): ezomyte ×6, maraketh ×6, vaal ×4, karui ×4, oriath ×4, thebeast ×2

## How PoB handles it

One- and two-hand axes share the `Axe` ModFlag. No skill gem in `Gems.lua` lists axes as a specific weapon requirement — axe skills use the generic "Any Martial Weapon" style requirements.

Weapon type info from `data.weaponTypeInfo` in [Data.lua](../../../src/Modules/Data.lua):

| Type | One-handed | Melee | ModFlag |
|---|---|---|---|
| One Hand Axe | Yes | Yes | Axe |
| Two Hand Axe | No | Yes | Axe |

## Base types

| Name | Type | Level | Requires | Physical | Elemental/Chaos | Crit | APS | Range | Base pDPS | Implicit |
|---|---|---|---|---|---|---|---|---|---|---|
| Dull Hatchet | One Hand Axe | 1 | — | 4–10 | — | 5% | 1.5 | 13 | 10.5 | — |
| Hook Axe | One Hand Axe | 1 | 9 Str | 5–14 | — | 5% | 1.45 | 13 | 13.8 | Grants 1 Rage on Hit |
| Bearded Axe | One Hand Axe | 10 | 17 Str/9 Dex | 8–21 | — | 5% | 1.45 | 13 | 21.0 | — |
| Extended Cleaver | One Hand Axe | 16 | 25 Str/12 Dex | 8–25 | — | 5% | 1.5 | 13 | 24.8 | Has no Accuracy Penalty from Range |
| Bandit Hatchet | One Hand Axe | 20 | 30 Str/14 Dex | 13–31 | — | 5% | 1.5 | 13 | 33.0 | — |
| Crescent Axe | One Hand Axe | 26 | 38 Str/17 Dex | 18–37 | — | 6.5% | 1.4 | 13 | 38.5 | — |
| Carving Hatchet | One Hand Axe | 33 | 47 Str/20 Dex | 19–44 | — | 5% | 1.5 | 13 | 47.2 | — |
| Sacrificial Axe | One Hand Axe | 37 | 52 Str/22 Dex | 20–42 | — | 5% | 1.5 | 13 | 46.5 | Gain (28-35) Mana per enemy killed |
| Boarding Hatchet | One Hand Axe | 45 | 63 Str/26 Dex | 24–55 | — | 5% | 1.55 | 13 | 61.2 | — |
| Fury Cleaver | One Hand Axe | 48 | 67 Str/27 Dex | 30–62 | — | 5% | 1.55 | 13 | 71.3 | 10% increased Damage taken |
| Battle Axe | One Hand Axe | 54 | 75 Str/30 Dex | 29–67 | — | 5% | 1.5 | 13 | 72.0 | — |
| Profane Cleaver | One Hand Axe | 57 | 79 Str/32 Dex | 28–73 | — | 5% | 1.5 | 13 | 75.8 | — |
| Dread Hatchet | One Hand Axe | 61 | 84 Str/34 Dex | 32–74 | — | 5% | 1.5 | 13 | 79.5 | — |
| Light Halberd | Two Hand Axe | 1 | 9 Str | 9–23 | — | 5% | 1.25 | 15 | 20.0 | — |
| Splitting Greataxe | Two Hand Axe | 1 | — | 8–18 | — | 5% | 1.2 | 15 | 15.6 | — |
| Executioner Greataxe | Two Hand Axe | 10 | 17 Str/9 Dex | 9–38 | — | 5% | 1.2 | 15 | 28.2 | Culling Strike |
| Arched Greataxe | Two Hand Axe | 16 | 25 Str/12 Dex | 16–54 | — | 5% | 1.15 | 15 | 40.2 | — |
| Elegant Glaive | Two Hand Axe | 20 | 30 Str/14 Dex | 17–59 | — | 5% | 1.2 | 15 | 45.6 | — |
| Savage Greataxe | Two Hand Axe | 27 | 39 Str/17 Dex | 21–64 | — | 5% | 1.2 | 15 | 51.0 | Gain (34-43) Life per enemy killed |
| Rending Halberd | Two Hand Axe | 33 | 47 Str/20 Dex | 24–83 | — | 6.5% | 1.2 | 15 | 64.2 | — |
| Jagged Greataxe | Two Hand Axe | 40 | 56 Str/23 Dex | 39–91 | — | 5% | 1.15 | 15 | 74.8 | (15-25)% chance to inflict Bleeding on Hit |
| Reaver Glaive | Two Hand Axe | 45 | 63 Str/26 Dex | 39–103 | — | 5% | 1.2 | 15 | 85.2 | — |
| Ember Greataxe | Two Hand Axe | 50 | 70 Str/28 Dex | — | 53–141 Fire | 5% | 1.2 | 15 | 0.0 | — |
| Ceremonial Halberd | Two Hand Axe | 54 | 75 Str/30 Dex | 50–116 | — | 5% | 1.2 | 15 | 99.6 | Cannot use Projectile Attacks |
| Monument Greataxe | Two Hand Axe | 58 | 80 Str/32 Dex | 44–133 | — | 5% | 1.2 | 15 | 106.2 | — |
| Vile Greataxe | Two Hand Axe | 61 | 84 Str/34 Dex | 51–134 | — | 5% | 1.2 | 15 | 111.0 | — |

_Base pDPS = average base physical damage × attacks per second, before quality and modifiers._

## Craftable affixes (22 groups)

Computed from `ModItem.lua`: a mod is listed if, for at least one normal base in this category, the first `weightKey` matching the base's tags has a weight above 0 (the same rule the game uses). Essence-only or zero-weight mods are excluded.

| Type | Group | Tiers | Level | Highest tier text |
|---|---|---|---|---|
| Prefix | IncreasedWeaponElementalDamagePercent | 12 | 4–81 | (120-139)% increased Elemental Damage with Attacks |
| Prefix | LocalAccuracyRating | 9 | 8–76 | +(451-550) to Accuracy Rating |
| Prefix | LocalColdDamage | 20 | 1–81 | Adds (102-114) to (154-173) Cold Damage |
| Prefix | LocalFireDamage | 20 | 1–81 | Adds (123-143) to (187-216) Fire Damage |
| Prefix | LocalIncreasedPhysicalDamagePercentAndAccuracyRating | 8 | 8–81 | (75-79)% increased Physical Damage / +(175-200) to Accuracy Rating |
| Prefix | LocalLightningDamage | 20 | 1–81 | Adds (1-18) to (283-328) Lightning Damage |
| Prefix | LocalPhysicalDamage | 18 | 1–75 | Adds (34-51) to (58-86) Physical Damage |
| Prefix | LocalPhysicalDamagePercent | 8 | 1–82 | (170-179)% increased Physical Damage |
| Suffix | GlobalIncreaseMeleeSkillGemLevel | 4 | 18–81 | +4 to Level of all Melee Skills |
| Suffix | GlobalIncreaseMeleeSkillGemLevelWeapon | 4 | 18–81 | +5 to Level of all Melee Skills |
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
