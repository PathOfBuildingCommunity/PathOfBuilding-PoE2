# Talismans

[← Back to index](../../README.md)


**Data file:** [`src/Data/Bases/talisman.lua`](../../../src/Data/Bases/talisman.lua)  
**Uniques file:** [`src/Data/Uniques/talisman.lua`](../../../src/Data/Uniques/talisman.lua)  
**Export source:** [`src/Export/Bases/talisman.txt`](../../../src/Export/Bases/talisman.txt)

## Summary

- **31** base types (29 normal, 2 hidden/special such as unique-only, Runeforged or Demigod bases).
- **6** uniques defined.
- Item types: `Talisman` ×31
- Base families (region tags): maraketh ×8, ezomyte ×7, vaal ×7, karui ×4, oriath ×2, thebeast ×1

## How PoB handles it

Talismans are two-handed melee weapons tied to the Druid shapeshifting kit. Their `Talisman` ModFlag is excluded by "non-Talisman" weapon requirements.

Weapon type info from `data.weaponTypeInfo` in [Data.lua](../../../src/Modules/Data.lua):

| Type | One-handed | Melee | ModFlag |
|---|---|---|---|
| Talisman | No | Yes | Talisman |

## Base types

| Name | Type | Level | Requires | Physical | Elemental/Chaos | Crit | APS | Range | Base pDPS | Implicit |
|---|---|---|---|---|---|---|---|---|---|---|
| Changeling Talisman | Talisman | 1 | — | 8–13 | — | 8% | 1.25 | 12 | 13.1 | — |
| Nettle Talisman | Talisman | 5 | 9 Str/8 Int | 12–20 | — | 11% | 1.25 | 12 | 20.0 | — |
| Cinderbark Talisman | Talisman | 10 | 15 Str/11 Int | 12–25 | 5–11 Fire | 8% | 1.2 | 12 | 22.2 | (50-80)% increased Flammability Magnitude |
| Familial Talisman | Talisman | 16 | 21 Str/16 Int | 22–37 | — | 8% | 1.2 | 12 | 35.4 | Minions deal (30-50)% increased Damage |
| Frenzied Talisman | Talisman | 22 | 28 Str/20 Int | 26–44 | — | 8% | 1.3 | 12 | 45.5 | — |
| Primal Talisman | Talisman | 28 | 34 Str/25 Int | 33–49 | — | 9% | 1.25 | 12 | 51.2 | +(14-18)% to Block chance |
| Rabid Talisman | Talisman | 34 | 40 Str/29 Int | 32–59 | — | 8% | 1.2 | 12 | 54.6 | +(7-10) to Maximum Rage |
| Runeforged Changeling Talisman | Talisman | 38 | 45 Str/32 Int | 83–138 | — | 8% | 1.25 | 12 | 138.1 | — |
| Runeforged Familial Talisman | Talisman | 38 | 45 Str/32 Int | 53–88 | — | 8% | 1.2 | 12 | 84.6 | Minions deal (30-50)% increased Damage |
| Runeforged Nettle Talisman | Talisman | 38 | 45 Str/32 Int | 47–78 | — | 11% | 1.25 | 12 | 78.1 | — |
| Vicious Talisman | Talisman | 40 | 47 Str/34 Int | 43–72 | — | 8% | 1.25 | 12 | 71.9 | — |
| Voltfang Talisman | Talisman | 45 | 52 Str/37 Int | 17–99 | 7–42 Lightning | 8% | 1.2 | 12 | 69.6 | (20-30)% increased Magnitude of Shock you inflict |
| Lumbering Talisman | Talisman | 52 | 60 Str/43 Int | 65–98 | — | 5% | 1.1 | 12 | 89.7 | — |
| Roaring Talisman | Talisman | 54 | 62 Str/44 Int | 55–92 | — | 8% | 1.2 | 12 | 88.2 | Warcries grant (1-2) Rage per 5 Power of Enemies in range |
| Howling Talisman | Talisman | 55 | 63 Str/45 Int | 55–83 | — | 9% | 1.25 | 12 | 86.2 | +(14-18)% to Block chance |
| Wingbeat Talisman | Talisman | 58 | 66 Str/47 Int | 50–93 | — | 7% | 1.25 | 12 | 89.4 | — |
| Fury Talisman | Talisman | 59 | 67 Str/48 Int | 53–98 | — | 8% | 1.2 | 12 | 90.6 | +(7-10) to Maximum Rage |
| Condemned Talisman | Talisman | 61 | 69 Str/49 Int | 63–106 | — | 9% | 1.15 | 12 | 97.2 | (10-20)% increased Effect of your Mark Skills |
| Cruel Talisman | Talisman | 63 | 72 Str/51 Int | 70–117 | — | 8% | 1.15 | 12 | 107.5 | — |
| Runeforged Vicious Talisman | Talisman | 65 | 74 Str/52 Int | 112–187 | — | 8% | 1.25 | 12 | 186.9 | — |
| Spiny Talisman | Talisman | 67 | 86 Str/65 Int | 61–101 | — | 11% | 1.25 | 12 | 101.2 | — |
| Wildwood Talisman | Talisman | 70 | 98 Str/72 Int | 68–114 | — | 8% | 1.25 | 12 | 113.8 | — |
| Ashbark Talisman | Talisman | 72 | 94 Str/67 Int | 51–107 | 22–45 Fire | 8% | 1.2 | 12 | 94.8 | (50-80)% increased Flammability Magnitude |
| Alpha Talisman | Talisman | 75 | 98 Str/72 Int | 71–107 | — | 9% | 1.25 | 12 | 111.2 | +(14-18)% to Block chance |
| Fang Talisman | Talisman | 77 | 89 Str/68 Int | 74–124 | — | 8% | 1.2 | 12 | 118.8 | Minions deal (30-50)% increased Damage |
| Thunder Talisman | Talisman | 77 | 102 Str/72 Int | 27–155 | 11–66 Lightning | 8% | 1.2 | 12 | 109.2 | (20-30)% increased Magnitude of Shock you inflict |
| Fungal Talisman | Talisman | 78 | 96 Str/70 Int | 70–117 | — | 8% | 1.3 | 12 | 121.5 | — |
| Jade Talisman | Talisman | 78 | 109 Str/65 Int | 92–138 | — | 5% | 1.1 | 12 | 126.5 | — |
| Maji Talisman | Talisman | 79 | 100 Str/67 Int | 62–115 | — | 8% | 1.2 | 12 | 106.2 | +(7-10) to Maximum Rage |

_Base pDPS = average base physical damage × attacks per second, before quality and modifiers._

<details><summary>Hidden / special bases (2)</summary>

| Name | Type | Level | Requires | Physical | Elemental/Chaos | Crit | APS | Range | Base pDPS | Implicit |
|---|---|---|---|---|---|---|---|---|---|---|
| Runemastered Familial Talisman | Talisman | 55 | 63 Str/45 Int | 71–118 | — | 8% | 1.2 | 12 | 113.4 | Minions deal (51-100)% increased Damage |
| Runemastered Nettle Talisman | Talisman | 55 | 63 Str/45 Int | 62–104 | — | 11% | 1.25 | 12 | 103.8 | — |

</details>

## Skill gems that require this weapon (21)

Matched on the `weaponRequirements` field in `Gems.lua`. Gems with generic requirements ("Any Martial Weapon" etc.) are not listed. See [Gems](../../gems/README.md).

| Gem | Type | Weapon requirement | Tags |
|---|---|---|---|
| Arctic Howl | Warcry | Talisman | Shapeshift, Buff, Werewolf, AoE, Cold, Duration, Nova |
| Cross Slash | Attack | Talisman | Shapeshift, Werewolf, Melee, AoE |
| Devour | Attack | Talisman | Shapeshift, Wyvern, Melee, Slam, AoE |
| Feral Invocation | Buff | Talisman | Persistent, Invocation, Meta |
| Ferocious Roar | Warcry | Talisman | Shapeshift, Bear, AoE, Nova, Meta |
| Flame Breath | Attack | Talisman | Shapeshift, Wyvern, AoE, Sustained, Fire, Duration, Channelling, Detonator |
| Furious Slam | Attack | Talisman | Shapeshift, Bear, Melee, Slam, AoE, Duration |
| Fury of the Mountain | Attack | Talisman | Shapeshift, Bear, Melee, Slam, AoE, Sustained, Fire, Duration, Channelling |
| Lunar Assault | Attack | Talisman | Shapeshift, Werewolf, Melee, Strike, AoE, Cold |
| Lunar Blessing | Warcry | Talisman | Attack, Shapeshift, Buff, Werewolf, Trigger, AoE, Cold, Duration |
| Maul | Attack | Talisman | Shapeshift, Bear, Melee, Strike, AoE |
| Molten Crash | Attack | Talisman | Shapeshift, Bear, Melee, Slam, AoE, Fire, Duration, Travel |
| Oil Barrage | Attack | Talisman | Shapeshift, Wyvern, Projectile, AoE, Sustained, Duration, Channelling |
| Pounce | Attack | Talisman | Minion, Shapeshift, Werewolf, Trigger, Melee, Slam, AoE, Mark, Duration, Travel, Meta |
| Rampage | Attack | Talisman | Shapeshift, Bear, Melee, Slam, AoE, Sustained, Channelling, Travel |
| Rend | Attack | Talisman | Shapeshift, Wyvern, Melee, Strike, AoE, Duration |
| Rolling Magma | Attack | Talisman | Shapeshift, Wyvern, Projectile, AoE, Fire, Detonator |
| Shred | Attack | Talisman | Shapeshift, Werewolf, Trigger, Melee, Strike, Projectile, AoE, Cold, Payoff, Fragment |
| Stormhunt | Attack | Talisman | Werewolf, Trigger, Melee, Strike, AoE, Sustained, Lightning, Duration, Channelling, Storm |
| Walking Calamity | Attack | Talisman | Shapeshift, Buff, Bear, Trigger, AoE, Fire, Duration, Conditional |
| Wing Blast | Attack | Talisman | Shapeshift, Wyvern, Melee, AoE, Wind |

## Craftable affixes (28 groups)

Computed from `ModItem.lua`: a mod is listed if, for at least one normal base in this category, the first `weightKey` matching the base's tags has a weight above 0 (the same rule the game uses). Essence-only or zero-weight mods are excluded.

| Type | Group | Tiers | Level | Highest tier text |
|---|---|---|---|---|
| Prefix | IncreasedWeaponElementalDamagePercent | 6 | 4–81 | (120-139)% increased Elemental Damage with Attacks |
| Prefix | LocalAccuracyRating | 9 | 8–76 | +(451-550) to Accuracy Rating |
| Prefix | LocalColdDamage | 10 | 1–81 | Adds (102-114) to (154-173) Cold Damage |
| Prefix | LocalFireDamage | 10 | 1–81 | Adds (123-143) to (187-216) Fire Damage |
| Prefix | LocalIncreasedPhysicalDamagePercentAndAccuracyRating | 8 | 8–81 | (75-79)% increased Physical Damage / +(175-200) to Accuracy Rating |
| Prefix | LocalLightningDamage | 10 | 1–81 | Adds (1-18) to (283-328) Lightning Damage |
| Prefix | LocalPhysicalDamage | 9 | 1–75 | Adds (34-51) to (58-86) Physical Damage |
| Prefix | LocalPhysicalDamagePercent | 8 | 1–82 | (170-179)% increased Physical Damage |
| Suffix | AdditionalEnduranceChargeChance | 1 | 50–50 | (30-50)% chance when you gain an Endurance Charge to gain an additional Endurance Charge |
| Suffix | AdditionalPowerChargeChance | 1 | 50–50 | (30-50)% chance when you gain a Power Charge to gain an additional Power Charge |
| Suffix | DruidShapeshiftEffect | 2 | 55–75 | (20-30)% increased bonuses gained from Shapeshifting forms |
| Suffix | GlobalIncreaseMeleeSkillGemLevelWeapon | 4 | 18–81 | +5 to Level of all Melee Skills |
| Suffix | GloryOnKill | 2 | 45–75 | Generate 2 Glory when you kill an enemy |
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
| Suffix | MaximumRage | 2 | 55–75 | +(13-18) to Maximum Rage |
| Suffix | Strength | 8 | 1–74 | +(31-33) to Strength |
| Suffix | WarcriesExertAnAdditionalAttack | 1 | 45–45 | Warcries Empower an additional Attack |

## Uniques (6)

| Unique | Base | Source | League |
|---|---|---|---|
| Amor Mandragora | Changeling Talisman | — | Fate of the Vaal |
| Fury of the King | Ashbark Talisman | — | Fate of the Vaal |
| Hysseg's Claw | Familial Talisman | — | Fate of the Vaal |
| Spiteful Floret | Nettle Talisman | — | Runes of Aldur |
| Surge of the Tide | Lumbering Talisman | — | Runes of Aldur |
| The Flesh Poppet | Vicious Talisman | — | Fate of the Vaal |
