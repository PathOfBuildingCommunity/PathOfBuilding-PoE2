# Bows

[← Back to index](../../README.md)


**Data file:** [`src/Data/Bases/bow.lua`](../../../src/Data/Bases/bow.lua)  
**Uniques file:** [`src/Data/Uniques/bow.lua`](../../../src/Data/Uniques/bow.lua)  
**Export source:** [`src/Export/Bases/bow.txt`](../../../src/Export/Bases/bow.txt)

## Summary

- **37** base types (36 normal, 1 hidden/special such as unique-only, Runeforged or Demigod bases).
- **11** uniques defined.
- Item types: `Bow` ×37
- Base families (region tags): ezomyte ×7, maraketh ×6, karui ×4, vaal ×3, oriath ×3

## How PoB handles it

Bows are two-handed ranged weapons (`melee = false`). They pair with quivers in the off-hand.

Weapon type info from `data.weaponTypeInfo` in [Data.lua](../../../src/Modules/Data.lua):

| Type | One-handed | Melee | ModFlag |
|---|---|---|---|
| Bow | No | No | Bow |

## Base types

| Name | Type | Level | Requires | Physical | Elemental/Chaos | Crit | APS | Range | Base pDPS | Implicit |
|---|---|---|---|---|---|---|---|---|---|---|
| Crude Bow | Bow | 1 | — | 6–9 | — | 5% | 1.2 | 120 | 9.0 | — |
| Shortbow | Bow | 5 | 12 Dex | 7–14 | — | 5% | 1.25 | 120 | 13.1 | — |
| Warden Bow | Bow | 11 | 23 Dex | 12–20 | — | 5% | 1.15 | 120 | 18.4 | Projectile Attacks have (25-35)% chance to Chain |
| Recurve Bow | Bow | 16 | 31 Dex | 15–31 | — | 5% | 1.1 | 120 | 25.3 | — |
| Composite Bow | Bow | 22 | 41 Dex | 19–31 | — | 5% | 1.2 | 120 | 30.0 | — |
| Dualstring Bow | Bow | 28 | 52 Dex | 19–35 | — | 5% | 1.15 | 120 | 31.0 | Bow Attacks have +50% Surpassing chance to fire an additional Projectile |
| Cultist Bow | Bow | 33 | 60 Dex | 22–37 | 7–19 Chaos | 6.5% | 1.2 | 120 | 35.4 | — |
| Runeforged Shortbow | Bow | 38 | 68 Dex | 30–56 | — | 5% | 1.25 | 120 | 53.8 | — |
| Zealot Bow | Bow | 39 | 70 Dex | 31–47 | — | 5% | 1.2 | 120 | 46.8 | — |
| Runeforged Recurve Bow | Bow | 40 | 72 Dex | 41–84 | — | 5% | 1.1 | 120 | 68.8 | — |
| Runeforged Warden Bow | Bow | 40 | 72 Dex | 38–63 | — | 5% | 1.15 | 120 | 58.1 | Projectile Attacks have (25-35)% chance to Chain |
| Artillery Bow | Bow | 45 | 80 Dex | 31–57 | — | 5% | 1.15 | 120 | 50.6 | Bow Rain Skills fire 50% increased number of Projectiles |
| Snakewood Shortbow | Bow | 45 | 80 Dex | 29–54 | — | 5% | 1.25 | 120 | 51.9 | — |
| Protector Bow | Bow | 48 | 86 Dex | 35–53 | — | 5% | 1.15 | 120 | 50.6 | Projectile Attacks have (25-35)% chance to Chain |
| Tribal Bow | Bow | 50 | 89 Dex | 37–55 | — | 5% | 1.15 | 120 | 52.9 | Targets can be affected by +1 of your Poisons at the same time |
| Rider Bow | Bow | 51 | 91 Dex | 36–61 | — | 5% | 1.2 | 120 | 58.2 | — |
| Double Limb Bow | Bow | 54 | 96 Dex | 37–55 | — | 5% | 1.15 | 120 | 52.9 | Repeatable Attacks have (20-25)% chance to Repeat an additional time |
| Twin Bow | Bow | 54 | 96 Dex | 32–60 | — | 5% | 1.15 | 120 | 52.9 | Bow Attacks have +50% Surpassing chance to fire an additional Projectile |
| Runeforged Composite Bow | Bow | 55 | 97 Dex | 53–88 | — | 5% | 1.2 | 120 | 84.6 | — |
| Runeforged Crude Bow | Bow | 55 | 97 Dex | — | 42–62 Chaos | 5% | 1.2 | 120 | 0.0 | — |
| Runeforged Dualstring Bow | Bow | 55 | 97 Dex | 45–83 | — | 6.5% | 1.15 | 120 | 73.6 | Bow Attacks have +50% Surpassing chance to fire an additional Projectile |
| Runeforged Shortbow | Bow | 55 | 97 Dex | 44–81 | — | 5% | 1.4 | 120 | 87.5 | Projectiles have 50% chance for an additional Projectile when Forking |
| Runeforged Zealot Bow | Bow | 55 | 97 Dex | 44–67 | 7–19 Chaos | 10% | 1.2 | 120 | 66.6 | — |
| Greatbow | Bow | 58 | 66 Str/66 Dex | 33–68 | — | 6.5% | 1.1 | 120 | 55.6 | +20% to Maximum Quality / 50% reduced Projectile Range |
| Adherent Bow | Bow | 59 | 104 Dex | 35–59 | 14–32 Chaos | 5% | 1.2 | 120 | 56.4 | — |
| Heavy Bow | Bow | 61 | 108 Dex | 45–75 | — | 5% | 1.15 | 120 | 69.0 | Mark Skills have +1 to Limit |
| Militant Bow | Bow | 62 | 109 Dex | 46–69 | — | 5% | 1.2 | 120 | 69.0 | — |
| Ironwood Shortbow | Bow | 67 | 134 Dex | 41–76 | — | 5% | 1.25 | 120 | 73.1 | — |
| Cavalry Bow | Bow | 72 | 149 Dex | 49–82 | — | 5% | 1.2 | 120 | 78.6 | — |
| Warbow | Bow | 75 | 41 Str/153 Dex | 46–77 | — | 5% | 1.1 | 120 | 67.7 | +20% to Maximum Quality / 50% reduced Projectile Range |
| Chieftain Bow | Bow | 76 | 163 Dex | 38–79 | — | 5% | 1.15 | 120 | 67.3 | Targets can be affected by +1 of your Poisons at the same time |
| Guardian Bow | Bow | 77 | 163 Dex | 53–88 | — | 5% | 1.15 | 120 | 81.1 | Projectile Attacks have (25-35)% chance to Chain |
| Warmonger Bow | Bow | 77 | 163 Dex | 56–84 | — | 5% | 1.2 | 120 | 84.0 | — |
| Gemini Bow | Bow | 78 | 163 Dex | 39–72 | — | 5% | 1.15 | 120 | 63.8 | Bow Attacks have +50% Surpassing chance to fire an additional Projectile |
| Obliterator Bow | Bow | 78 | 163 Dex | 49–91 | — | 5% | 1.15 | 120 | 80.5 | Bow Rain Skills fire 50% increased number of Projectiles |
| Fanatic Bow | Bow | 79 | 163 Dex | 45–75 | 28–64 Chaos | 6.5% | 1.2 | 120 | 72.0 | — |

_Base pDPS = average base physical damage × attacks per second, before quality and modifiers._

<details><summary>Hidden / special bases (1)</summary>

| Name | Type | Level | Requires | Physical | Elemental/Chaos | Crit | APS | Range | Base pDPS | Implicit |
|---|---|---|---|---|---|---|---|---|---|---|
| Heartwood Shortbow | Bow | 67 | 134 Dex | 41–76 | — | 5% | 1.25 | 120 | 73.1 | — |

</details>

## Skill gems that require this weapon (27)

Matched on the `weaponRequirements` field in `Gems.lua`. Gems with generic requirements ("Any Martial Weapon" etc.) are not listed. See [Gems](../../gems/README.md).

| Gem | Type | Weapon requirement | Tags |
|---|---|---|---|
| Barrage | Spell | Spear, Bow | Buff |
| Blazing Vortex | Attack | Bow | Projectile, AoE, Physical, Duration, Repeatable, Wind |
| Bow Shot | Attack | Bow | Projectile, Repeatable |
| Detonating Arrow | Attack | Bow | Projectile, AoE, Fire, Channelling, Detonator, Staged, Repeatable |
| Electrocuting Arrow | Attack | Bow | Projectile, AoE, Lightning, Duration, Repeatable |
| Escape Shot | Attack | Bow | Trigger, Projectile, AoE, Cold, Fragment |
| Freezing Salvo | Attack | Bow | Projectile, AoE, Cold, Repeatable |
| Gas Arrow | Attack | Bow | Projectile, AoE, Fire, Chaos, Duration, Repeatable |
| Ice Shot | Attack | Bow | Projectile, Cold, Repeatable |
| Ice-Tipped Arrows | Spell | Spear, Bow | Attack, Buff, Trigger, Projectile, AoE, Cold, Duration, Fragment |
| Lightning Arrow | Attack | Bow | Projectile, AoE, Lightning, Chaining, Repeatable |
| Lightning Rod | Attack | Bow | Projectile, AoE, Sustained, Lightning, Duration, Repeatable |
| Magnetic Salvo | Attack | Bow | Projectile, AoE, Lightning |
| Mirage Deadeye | Buff | Spear, Bow, Crossbow | Persistent, Trigger, Duration, Meta |
| Perfect Squall | Attack | Bow | Projectile, AoE, Sustained, Duration, Channelling, Repeatable, Wind |
| Phantasmal Arrow | Attack | Bow | Projectile, AoE, Fire, Duration, Repeatable |
| Poisonburst Arrow | Attack | Bow | Projectile, AoE, Chaos, Duration, Repeatable |
| Projected Mirage | Buff | Spear, Bow, Crossbow | Persistent, Trigger, Duration, Meta |
| Rain of Arrows | Attack | Bow | Projectile, AoE, Sustained |
| Shockchain Arrow | Attack | Bow | Projectile, AoE, Lightning, Duration, Chaining, Payoff, Repeatable |
| Snipe | Attack | Bow | Projectile, AoE, Cold, Channelling, Payoff, Repeatable |
| Spiral Volley | Attack | Bow | Projectile, Sustained |
| Stormcaller Arrow | Attack | Bow | Projectile, AoE, Lightning, Duration, Repeatable |
| Tornado Shot | Attack | Bow | Projectile, AoE, Physical, Duration, Repeatable, Wind |
| Toxic Domain | Buff | Spear, Bow, Crossbow | Attack, AoE, Physical, Chaos, Duration, Plant |
| Toxic Growth | Attack | Bow | Projectile, AoE, Chaos, Repeatable, Plant |
| Vine Arrow | Attack | Bow | Projectile, AoE, Chaos, Duration, Repeatable, Plant |

## Craftable affixes (24 groups)

Computed from `ModItem.lua`: a mod is listed if, for at least one normal base in this category, the first `weightKey` matching the base's tags has a weight above 0 (the same rule the game uses). Essence-only or zero-weight mods are excluded.

| Type | Group | Tiers | Level | Highest tier text |
|---|---|---|---|---|
| Prefix | IncreasedWeaponElementalDamagePercent | 6 | 4–81 | (87-100)% increased Elemental Damage with Attacks |
| Prefix | LocalAccuracyRating | 10 | 8–82 | +(551-650) to Accuracy Rating |
| Prefix | LocalColdDamage | 10 | 1–81 | Adds (72-81) to (110-123) Cold Damage |
| Prefix | LocalFireDamage | 10 | 1–81 | Adds (88-101) to (133-154) Fire Damage |
| Prefix | LocalIncreasedPhysicalDamagePercentAndAccuracyRating | 8 | 8–81 | (75-79)% increased Physical Damage / +(175-200) to Accuracy Rating |
| Prefix | LocalLightningDamage | 10 | 1–81 | Adds (1-12) to (202-234) Lightning Damage |
| Prefix | LocalPhysicalDamage | 9 | 1–75 | Adds (26-39) to (44-66) Physical Damage |
| Prefix | LocalPhysicalDamagePercent | 8 | 1–82 | (170-179)% increased Physical Damage |
| Suffix | AdditionalArrowChanceCanExceed100% | 4 | 46–82 | Bow Attacks have +(175-200)% Surpassing chance to fire an additional Projectile |
| Suffix | AdditionalFrenzyChargeChance | 1 | 50–50 | (30-50)% chance when you gain a Frenzy Charge to gain an additional Frenzy Charge |
| Suffix | DamagingAilmentEffect | 2 | 55–70 | (31-45)% increased Magnitude of Damaging Ailments you inflict |
| Suffix | Dexterity | 8 | 1–74 | +(31-33) to Dexterity |
| Suffix | GlobalIncreaseProjectileSkillGemLevelWeapon | 4 | 18–81 | +4 to Level of all Projectile Skills |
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
| Suffix | MovementVelocityPenaltyWhilePerformingAction | 1 | 55–55 | (10-20)% reduced Movement Speed Penalty from using Skills while moving |

## Uniques (11)

| Unique | Base | Source | League |
|---|---|---|---|
| Death's Harp | Dualstring Bow | — | — |
| Doomfletch | Composite Bow | — | Dawn of the Hunt |
| Fairgraves' Curse | Artillery Bow | — | Rise of the Abyssal |
| Ironbound | Warden Bow | — | Runes of Aldur |
| Lioneye's Glare | Heavy Bow | — | Dawn of the Hunt |
| Periphery | Heartwood Shortbow | — | Runes of Aldur |
| Quill Rain | Shortbow | — | — |
| Slivertongue | Zealot Bow | — | Dawn of the Hunt |
| Splinterheart | Recurve Bow | — | — |
| Voltaxic Rift | Fanatic Bow | — | Dawn of the Hunt |
| Widowhail | Crude Bow | — | — |
