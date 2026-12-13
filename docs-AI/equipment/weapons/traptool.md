# Trap Tools

[← Back to index](../../README.md)


**Data file:** [`src/Data/Bases/traptool.lua`](../../../src/Data/Bases/traptool.lua)  
**Uniques file:** [`src/Data/Uniques/traptool.lua`](../../../src/Data/Uniques/traptool.lua)  
**Export source:** [`src/Export/Bases/traptool.txt`](../../../src/Export/Bases/traptool.txt)

## Summary

- **22** base types (22 normal, 0 hidden/special such as unique-only, Runeforged or Demigod bases).
- **0** uniques defined.
- Item types: `Trap` ×22
- Base families (region tags): maraketh ×6, ezomyte ×4, karui ×4, vaal ×3, oriath ×3, thebeast ×2

## How PoB handles it

Trap tools have type `Trap` and the `Trap` ModFlag; they are two-handed and not melee. Every trap tool grants **Shrapnel Trap**.

Weapon type info from `data.weaponTypeInfo` in [Data.lua](../../../src/Modules/Data.lua):

| Type | One-handed | Melee | ModFlag |
|---|---|---|---|
| Trap | No | No | Trap |

Skills granted by base implicits: **Shrapnel Trap** (22), **Level (1-20) Release Toxins** (2), **Level (1-20) Conduit** (2)

## Base types

| Name | Type | Level | Requires | Physical | Elemental/Chaos | Crit | APS | Range | Base pDPS | Implicit |
|---|---|---|---|---|---|---|---|---|---|---|
| Basket Trap | Trap | 1 | — | 6–9 | — | 10% | 1.8 | 120 | 13.5 | Grants Skill: Shrapnel Trap |
| Clay Trap | Trap | 5 | 9 Dex/9 Int | 8–14 | — | 10% | 1.75 | 120 | 19.2 | Grants Skill: Shrapnel Trap |
| Clamping Trap | Trap | 11 | 14 Dex/14 Int | 11–20 | — | 10% | 1.7 | 120 | 26.3 | Grants Skill: Shrapnel Trap / Physical Damage is Pinning |
| Urn Trap | Trap | 16 | 19 Dex/19 Int | 13–20 | — | 10% | 1.75 | 120 | 28.9 | Grants Skill: Shrapnel Trap / Grants Skill: Level (1-20) Release Toxins |
| Brazier Trap | Trap | 21 | 23 Dex/23 Int | 14–24 | 7–12 Fire | 10% | 1.65 | 120 | 31.3 | Grants Skill: Shrapnel Trap / Ignites you inflict spread to other Enemies that / stay within 1.5 metres for 0.5 seconds |
| Bladed Trap | Trap | 26 | 28 Dex/28 Int | 18–33 | — | 14% | 1.75 | 120 | 44.6 | Grants Skill: Shrapnel Trap |
| Spike Trap | Trap | 33 | 34 Dex/34 Int | 21–43 | — | 10% | 1.7 | 120 | 54.4 | Grants Skill: Shrapnel Trap / Impaling Hits with this Weapon Impale +1 time |
| Conduit Trap | Trap | 38 | 39 Dex/39 Int | 15–44 | 5–14 Lightning | 10% | 1.75 | 120 | 51.6 | Grants Skill: Shrapnel Trap / Grants Skill: Level (1-20) Conduit |
| Snare Trap | Trap | 45 | 45 Dex/45 Int | 28–47 | — | 10% | 1.7 | 120 | 63.8 | Grants Skill: Shrapnel Trap / Snares targets Hit |
| Lead Trap | Trap | 48 | 48 Dex/48 Int | 40–61 | — | 10% | 1.5 | 120 | 75.8 | Grants Skill: Shrapnel Trap / Trap Rearm time is 4 seconds / Traps have 100% Surpassing Chance to Rearm |
| Medallion Trap | Trap | 54 | 53 Dex/53 Int | 34–56 | — | 12% | 1.7 | 120 | 76.5 | Grants Skill: Shrapnel Trap |
| Clockwork Trap | Trap | 57 | 56 Dex/56 Int | 31–58 | — | 10% | 1.8 | 120 | 80.1 | Grants Skill: Shrapnel Trap / Skills which Throw Traps have +1 Cooldown Use |
| Refined Trap | Trap | 61 | 54 Dex/64 Int | 36–59 | — | 10% | 1.7 | 120 | 80.8 | Grants Skill: Shrapnel Trap / +1 to Trap Limit |
| Jaw Trap | Trap | 67 | 67 Dex/67 Int | 39–73 | — | 10% | 1.7 | 120 | 95.2 | Grants Skill: Shrapnel Trap / Physical Damage is Pinning |
| Amphora Trap | Trap | 72 | 79 Dex/79 Int | 46–69 | — | 10% | 1.75 | 120 | 100.6 | Grants Skill: Shrapnel Trap / Grants Skill: Level (1-20) Release Toxins |
| Lethal Trap | Trap | 74 | 83 Dex/83 Int | 36–67 | — | 14% | 1.75 | 120 | 90.1 | Grants Skill: Shrapnel Trap |
| Arsonist's Trap | Trap | 75 | 85 Dex/85 Int | 38–63 | 20–34 Fire | 10% | 1.65 | 120 | 83.3 | Grants Skill: Shrapnel Trap / Ignites you inflict spread to other Enemies that / stay within 1.5 metres for 0.5 seconds |
| Hook Trap | Trap | 76 | 87 Dex/87 Int | 40–67 | — | 10% | 1.7 | 120 | 91.0 | Grants Skill: Shrapnel Trap / Snares targets Hit |
| Heavy Trap | Trap | 77 | 89 Dex/89 Int | 59–88 | — | 10% | 1.5 | 120 | 110.2 | Grants Skill: Shrapnel Trap / Trap Rearm time is 4 seconds / Traps have 100% Surpassing Chance to Rearm |
| Masterwork Trap | Trap | 78 | 86 Dex/100 Int | 43–71 | — | 10% | 1.7 | 120 | 96.9 | Grants Skill: Shrapnel Trap / +1 to Trap Limit |
| Voltaic Trap | Trap | 78 | 91 Dex/91 Int | 25–76 | 8–25 Lightning | 10% | 1.75 | 120 | 88.4 | Grants Skill: Shrapnel Trap / Grants Skill: Level (1-20) Conduit |
| Mechanised Trap | Trap | 79 | 93 Dex/93 Int | 41–75 | — | 10% | 1.75 | 120 | 101.5 | Grants Skill: Shrapnel Trap / Skills which Throw Traps have +1 Cooldown Use |

_Base pDPS = average base physical damage × attacks per second, before quality and modifiers._

## Craftable affixes (23 groups)

Computed from `ModItem.lua`: a mod is listed if, for at least one normal base in this category, the first `weightKey` matching the base's tags has a weight above 0 (the same rule the game uses). Essence-only or zero-weight mods are excluded.

| Type | Group | Tiers | Level | Highest tier text |
|---|---|---|---|---|
| Prefix | IncreasedWeaponElementalDamagePercent | 6 | 4–81 | (120-139)% increased Elemental Damage with Attacks |
| Prefix | LocalAccuracyRating | 10 | 8–82 | +(551-650) to Accuracy Rating |
| Prefix | LocalColdDamage | 10 | 1–81 | Adds (102-114) to (154-173) Cold Damage |
| Prefix | LocalFireDamage | 10 | 1–81 | Adds (123-143) to (187-216) Fire Damage |
| Prefix | LocalIncreasedPhysicalDamagePercentAndAccuracyRating | 8 | 8–81 | (75-79)% increased Physical Damage / +(175-200) to Accuracy Rating |
| Prefix | LocalLightningDamage | 10 | 1–81 | Adds (1-18) to (283-328) Lightning Damage |
| Prefix | LocalPhysicalDamage | 9 | 1–75 | Adds (34-51) to (58-86) Physical Damage |
| Prefix | LocalPhysicalDamagePercent | 8 | 1–82 | (170-179)% increased Physical Damage |
| Suffix | Dexterity | 8 | 1–74 | +(31-33) to Dexterity |
| Suffix | GlobalIncreaseTrapSkillGemLevelWeapon | 4 | 18–81 | +5 to Level of all Trap Skills |
| Suffix | Intelligence | 8 | 1–74 | +(31-33) to Intelligence |
| Suffix | LifeGainPerTargetLocal | 4 | 8–40 | Grants 5 Life per Enemy Hit |
| Suffix | LifeGainedFromEnemyDeath | 8 | 1–77 | Gain (69-84) Life per enemy killed |
| Suffix | LifeLeechLocalPermyriad | 4 | 21–65 | Leeches (9-9.9)% of Physical Damage as Life |
| Suffix | LocalAttributeRequirements | 5 | 24–60 | 35% reduced Attribute Requirements |
| Suffix | LocalCriticalStrikeChance | 6 | 1–73 | (57-66)% increased Critical Hit Chance |
| Suffix | LocalCriticalStrikeMultiplier | 6 | 8–73 | +(23-25)% to Critical Damage Bonus |
| Suffix | LocalIncreasedAttackSpeed | 5 | 1–37 | (17-19)% increased Attack Speed |
| Suffix | LocalLightRadiusAndAccuracy | 3 | 8–30 | +(41-60) to Accuracy Rating / 15% increased Light Radius |
| Suffix | ManaGainedFromEnemyDeath | 8 | 1–78 | Gain (36-45) Mana per enemy killed |
| Suffix | ManaLeechLocalPermyriad | 4 | 21–65 | Leeches (8-8.9)% of Physical Damage as Mana |
| Suffix | TrapCooldownRecoveryWeapon | 3 | 42–80 | (32-38)% increased Cooldown Recovery Rate for throwing Traps |
| Suffix | TrapGlobalLimit | 2 | 50–70 | +2 to Trap Limit |

## Uniques (0)

_No uniques are currently defined in this category's uniques file._
