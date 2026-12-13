# Daggers

[← Back to index](../../README.md)


**Data file:** [`src/Data/Bases/dagger.lua`](../../../src/Data/Bases/dagger.lua)  
**Uniques file:** [`src/Data/Uniques/dagger.lua`](../../../src/Data/Uniques/dagger.lua)  
**Export source:** [`src/Export/Bases/dagger.txt`](../../../src/Export/Bases/dagger.txt)

## Summary

- **24** base types (23 normal, 1 hidden/special such as unique-only, Runeforged or Demigod bases).
- **0** uniques defined.
- Item types: `Dagger` ×24
- Base families (region tags): ezomyte ×5, maraketh ×5, vaal ×4, karui ×4, oriath ×3, thebeast ×1

## How PoB handles it

Daggers are one-handed melee weapons with high base crit. Several skill gems require `Dual Daggers` or `Dagger & Parrying Shield`.

Weapon type info from `data.weaponTypeInfo` in [Data.lua](../../../src/Modules/Data.lua):

| Type | One-handed | Melee | ModFlag |
|---|---|---|---|
| Dagger | Yes | Yes | Dagger |

Skills granted by base implicits: **Parry** (1)

## Base types

| Name | Type | Level | Requires | Physical | Elemental/Chaos | Crit | APS | Range | Base pDPS | Implicit |
|---|---|---|---|---|---|---|---|---|---|---|
| Ethereal Blade | Dagger | 1 | — | 5–10 | — | 6% | 1.5 | 14 | 11.2 | — |
| Glass Shank | Dagger | 1 | — | 4–7 | — | 15% | 1.85 | 14 | 10.2 | — |
| Crone Knife | Dagger | 5 | 9 Dex/8 Int | 4–9 | 1–3 Cold | 17% | 1.8 | 14 | 11.7 | — |
| Simple Dagger | Dagger | 10 | 15 Dex/11 Int | 6–14 | — | 15% | 1.9 | 14 | 19.0 | — |
| Skinning Knife | Dagger | 16 | 21 Dex/16 Int | 8–21 | — | 14% | 1.7 | 14 | 24.6 | Gain (8-12) Life per enemy killed |
| Moon Dagger | Dagger | 20 | 25 Dex/19 Int | 9–20 | — | 15% | 1.8 | 14 | 26.1 | Ambushing Strikes are Lunaris Boosted |
| Engraved Knife | Dagger | 27 | 33 Dex/24 Int | 8–33 | — | 15% | 1.6 | 14 | 32.8 | Damage of Ambushing Hits with this weapon is Lucky |
| Obsidian Dagger | Dagger | 33 | 39 Dex/29 Int | 10–29 | — | 16% | 1.8 | 14 | 35.1 | Ambushing Hits with this weapon inflict Bleeding |
| Bloodletting Dagger | Dagger | 39 | 46 Dex/33 Int | 13–34 | — | 15% | 1.7 | 14 | 39.9 | Ambushing Hits with this Weapon inflict Corrupted Blood on / Hit equal to (21-37)% of Damage dealt |
| Mail Breaker | Dagger | 45 | 52 Dex/37 Int | 17–35 | — | 15% | 1.8 | 14 | 46.8 | Ambushing Hits with this weapon Break (400-500) Armour |
| Phantom Kris | Dagger | 49 | 57 Dex/40 Int | 14–43 | — | 15% | 1.75 | 14 | 49.9 | +(5-7) to Maximum Darkness |
| Parrying Dagger | Dagger | 54 | 62 Dex/44 Int | 14–49 | — | 15% | 1.8 | 14 | 56.7 | Grants Skill: Parry |
| Charged Dirk | Dagger | 58 | 66 Dex/47 Int | 9–49 | 3–21 Lightning | 15% | 1.7 | 14 | 49.3 | Impales inflicted with this Weapon are Electrified |
| Cinquedea | Dagger | 61 | 69 Dex/49 Int | 15–45 | — | 15% | 1.75 | 14 | 52.5 | Extracts an additional Impale on Hit |
| Hexed Blade | Dagger | 67 | 78 Dex/57 Int | 20–42 | 6–14 Cold | 17.5% | 1.8 | 14 | 55.8 | — |
| Honed Dagger | Dagger | 72 | 88 Dex/67 Int | 22–51 | — | 15% | 1.9 | 14 | 69.3 | — |
| Midnight Dirk | Dagger | 74 | 92 Dex/72 Int | 16–49 | — | 17% | 1.8 | 14 | 58.5 | Ambushing Hits with this weapon inflict Bleeding |
| Plate Piercer | Dagger | 75 | 94 Dex/74 Int | 24–50 | — | 15% | 1.8 | 14 | 66.6 | Ambushing Hits with this weapon Break (1500-2000) Armour |
| Spectral Kris | Dagger | 76 | 96 Dex/76 Int | 18–55 | — | 15% | 1.75 | 14 | 63.9 | +(5-7) to Maximum Darkness |
| Ornate Knife | Dagger | 77 | 98 Dex/78 Int | 17–68 | — | 15% | 1.6 | 14 | 68.0 | Damage of Ambushing Hits with this weapon is Lucky |
| Storm Dagger | Dagger | 77 | 98 Dex/78 Int | 10–60 | 4–25 Lightning | 15% | 1.7 | 14 | 59.5 | Impales inflicted with this Weapon are Electrified |
| Ritual Dagger | Dagger | 78 | 100 Dex/80 Int | 20–53 | — | 16% | 1.7 | 14 | 62.0 | Ambushing Hits with this Weapon inflict Corrupted Blood on / Hit equal to (21-37)% of Damage dealt |
| Crescent Dagger | Dagger | 79 | 102 Dex/82 Int | 22–50 | — | 15% | 1.8 | 14 | 64.8 | Ambushing Strikes are Lunaris Boosted |

_Base pDPS = average base physical damage × attacks per second, before quality and modifiers._

<details><summary>Hidden / special bases (1)</summary>

| Name | Type | Level | Requires | Physical | Elemental/Chaos | Crit | APS | Range | Base pDPS | Implicit |
|---|---|---|---|---|---|---|---|---|---|---|
| Winged Dagger | Dagger | 61 | 69 Dex/49 Int | 23–69 | — | 15% | 1.4 | 14 | 64.4 | Projectile Attacks Chain an additional time |

</details>

## Skill gems that require this weapon (17)

Matched on the `weaponRequirements` field in `Gems.lua`. Gems with generic requirements ("Any Martial Weapon" etc.) are not listed. See [Gems](../../gems/README.md).

| Gem | Type | Weapon requirement | Tags |
|---|---|---|---|
| Batwing Brume | Attack | Dagger | Melee, AoE, Sustained, Physical, Duration, Storm |
| Blade Vortex | Attack | Dagger | AoE, Sustained, Physical, Duration, Channelling |
| Blade of Night | Attack | Dagger | Trigger, Melee, Strike, AoE, Duration, Remnant |
| Cobra Lash | Attack | Dagger | Projectile, Chaos |
| Dagger Stab | Attack | Dagger | Melee, Strike, AoE |
| Dagger Stab | Attack | Dagger | Melee, Strike, AoE |
| Duplicity | Attack | Dagger & Parrying Shield, Dual Daggers | Trigger, Melee, AoE, Duration, Channelling, Remnant |
| Ethereal Knives | Attack | Dagger | Projectile, Physical, Chaos |
| Nightmare | Attack | Dagger | Melee, Strike, AoE, Duration, Conditional |
| Parry | Blocking | Dagger | Attack, Melee, AoE, Physical, Duration, Channelling |
| Pestilent Volley | Attack | Dagger | Projectile, AoE, Chaos, Duration, Payoff |
| Shadow Assault | Attack | Dagger | Melee, Strike, AoE, Duration |
| Shadow Extraction | Attack | Dagger | Melee, Strike, AoE, Duration |
| Shroud | Attack | Dagger | Melee, AoE, Duration, Travel |
| Viper Strike | Attack | Dagger | Trigger, Melee, Strike, AoE, Chaos |
| Viper's Bite | Attack | Dagger | Melee, Strike, AoE, Chaos |
| Whirling Blades | Attack | Dagger | Projectile, Physical |

## Craftable affixes (25 groups)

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
| Suffix | AdditionalShadeLimit | 1 | 55–55 | +1 to Shade Limit |
| Suffix | DamagingAilmentEffect | 2 | 55–70 | (31-45)% increased Magnitude of Damaging Ailments you inflict |
| Suffix | Dexterity | 8 | 1–74 | +(31-33) to Dexterity |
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
| Suffix | MaximumDarkness | 2 | 50–75 | +(7-10) to Maximum Darkness |

## Uniques (0)

_No uniques are currently defined in this category's uniques file._
