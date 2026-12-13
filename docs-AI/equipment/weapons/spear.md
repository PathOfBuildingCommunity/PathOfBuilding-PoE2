# Spears

[← Back to index](../../README.md)


**Data file:** [`src/Data/Bases/spear.lua`](../../../src/Data/Bases/spear.lua)  
**Uniques file:** [`src/Data/Uniques/spear.lua`](../../../src/Data/Uniques/spear.lua)  
**Export source:** [`src/Export/Bases/spear.txt`](../../../src/Export/Bases/spear.txt)

## Summary

- **37** base types (36 normal, 1 hidden/special such as unique-only, Runeforged or Demigod bases).
- **10** uniques defined.
- Item types: `Spear` ×37
- Base families (region tags): maraketh ×9, ezomyte ×8, vaal ×5, karui ×4, oriath ×3, thebeast ×1

## How PoB handles it

Spears are one-handed and count as melee, but many spear skills are thrown projectiles. Every spear base grants the **Spear Throw** skill.

Weapon type info from `data.weaponTypeInfo` in [Data.lua](../../../src/Modules/Data.lua):

| Type | One-handed | Melee | ModFlag |
|---|---|---|---|
| Spear | Yes | Yes | Spear |

Skills granted by base implicits: **Spear Throw** (37)

## Base types

| Name | Type | Level | Requires | Physical | Elemental/Chaos | Crit | APS | Range | Base pDPS | Implicit |
|---|---|---|---|---|---|---|---|---|---|---|
| Hardwood Spear | Spear | 1 | — | 5–9 | — | 5% | 1.6 | 15 | 11.2 | Grants Skill: Spear Throw |
| Ironhead Spear | Spear | 5 | 10 Dex | 9–12 | — | 5% | 1.6 | 15 | 16.8 | Grants Skill: Spear Throw |
| Hunting Spear | Spear | 10 | 9 Str/17 Dex | 10–17 | — | 5% | 1.55 | 15 | 20.9 | Grants Skill: Spear Throw / (15-25)% chance to Maim on Hit |
| Winged Spear | Spear | 16 | 12 Str/25 Dex | 12–23 | — | 5% | 1.6 | 15 | 28.0 | Grants Skill: Spear Throw |
| War Spear | Spear | 21 | 14 Str/31 Dex | 16–27 | — | 5% | 1.55 | 15 | 33.3 | Grants Skill: Spear Throw / (25-35)% increased Projectile Speed with this Weapon |
| Forked Spear | Spear | 26 | 17 Str/38 Dex | 12–35 | — | 5% | 1.55 | 15 | 36.4 | Grants Skill: Spear Throw / Final Strikes can be performed twice in succession |
| Barbed Spear | Spear | 33 | 20 Str/47 Dex | 20–38 | — | 6% | 1.5 | 15 | 43.5 | Grants Skill: Spear Throw / Bleeding you inflict deals damage (10-20)% faster |
| Runeforged Hunting Spear | Spear | 38 | 23 Str/54 Dex | 65–108 | — | 5% | 1.55 | 15 | 134.1 | Grants Skill: Spear Throw / (15-25)% chance to Maim on Hit |
| Runeforged Ironhead Spear | Spear | 38 | 23 Str/54 Dex | 40–54 | — | 5% | 1.6 | 15 | 75.2 | Grants Skill: Spear Throw |
| Broad Spear | Spear | 40 | 26 Str/55 Dex | 32–48 | — | 5% | 1.4 | 15 | 56.0 | Grants Skill: Spear Throw / 25% increased Melee Strike Range with this weapon |
| Runeforged Hardwood Spear | Spear | 40 | 23 Str/56 Dex | 24–45 | — | 5% | 1.6 | 15 | 55.2 | Grants Skill: Spear Throw |
| Runeforged War Spear | Spear | 40 | 23 Str/56 Dex | 61–101 | — | 5% | 1.55 | 15 | 125.5 | Grants Skill: Spear Throw / (25-35)% increased Projectile Speed with this Weapon |
| Runeforged Winged Spear | Spear | 40 | 23 Str/56 Dex | — | 0–133 Lightning | 5% | 1.6 | 15 | 0.0 | Grants Skill: Spear Throw |
| Crossblade Spear | Spear | 45 | 26 Str/63 Dex | 26–53 | — | 5% | 1.55 | 15 | 61.2 | Grants Skill: Spear Throw / Prevent +(3-7)% of Damage from Deflected Hits |
| Steelhead Spear | Spear | 45 | 26 Str/63 Dex | 33–44 | — | 5% | 1.6 | 15 | 61.6 | Grants Skill: Spear Throw |
| Coursing Spear | Spear | 48 | 27 Str/67 Dex | 31–52 | — | 5% | 1.55 | 15 | 64.3 | Grants Skill: Spear Throw / (15-25)% chance to Maim on Hit |
| Seaglass Spear | Spear | 51 | 29 Str/71 Dex/50 Int | 26–49 | — | 7.5% | 1.55 | 15 | 58.1 | Grants Skill: Spear Throw / Strikes are Ancestrally Boosted, no more than once every 6 seconds |
| Swift Spear | Spear | 51 | 29 Str/71 Dex | 33–55 | — | 5% | 1.55 | 15 | 68.2 | Grants Skill: Spear Throw / (25-35)% increased Projectile Speed with this Weapon |
| Bladed Spear | Spear | 54 | 30 Str/75 Dex | 33–62 | — | 5% | 1.5 | 15 | 71.2 | Grants Skill: Spear Throw / (15-20)% of Blood Loss on enemies Leeched as Life on Killing Blow |
| Branched Spear | Spear | 54 | 30 Str/75 Dex | 23–69 | — | 5% | 1.55 | 15 | 71.3 | Grants Skill: Spear Throw |
| Runeforged Barbed Spear | Spear | 55 | 31 Str/76 Dex | 26–49 | 51–95 Fire | 6% | 1.5 | 15 | 56.2 | Grants Skill: Spear Throw / Bleeding you inflict deals damage (10-20)% faster |
| Runeforged Forked Spear | Spear | 55 | 31 Str/76 Dex | 8–57 | — | 7% | 1.6 | 15 | 52.0 | Grants Skill: Spear Throw |
| Striking Spear | Spear | 58 | 32 Str/80 Dex | 13–53 | 13–53 Lightning | 5% | 1.55 | 15 | 51.1 | Grants Skill: Spear Throw / +20 to Spirit |
| Jagged Spear | Spear | 59 | 33 Str/81 Dex | 33–61 | — | 6% | 1.5 | 15 | 70.5 | Grants Skill: Spear Throw / Bleeding you inflict deals damage (10-20)% faster |
| Helix Spear | Spear | 61 | 34 Str/84 Dex | 38–71 | — | 5% | 1.45 | 15 | 79.0 | Grants Skill: Spear Throw / Physical Damage with Hits is Lucky |
| Massive Spear | Spear | 62 | 40 Str/80 Dex | 46–69 | — | 5% | 1.4 | 15 | 80.5 | Grants Skill: Spear Throw / 25% increased Melee Strike Range with this weapon |
| Orichalcum Spear | Spear | 67 | 41 Str/104 Dex | 46–62 | — | 5% | 1.6 | 15 | 86.4 | Grants Skill: Spear Throw |
| Soaring Spear | Spear | 70 | 41 Str/115 Dex | 37–69 | — | 5% | 1.6 | 15 | 84.8 | Grants Skill: Spear Throw |
| Pronged Spear | Spear | 72 | 46 Str/115 Dex | 24–71 | — | 5% | 1.55 | 15 | 73.6 | Grants Skill: Spear Throw / Final Strikes can be performed twice in succession |
| Guardian Spear | Spear | 75 | 50 Str/127 Dex | 38–79 | — | 5% | 1.55 | 15 | 90.7 | Grants Skill: Spear Throw / Prevent +(3-7)% of Damage from Deflected Hits |
| Temple Spear | Spear | 76 | 44 Str/124 Dex/50 Int | 17–67 | 17–67 Lightning | 5% | 1.55 | 15 | 65.1 | Grants Skill: Spear Throw / +20 to Spirit |
| Spiked Spear | Spear | 77 | 50 Str/127 Dex | 41–77 | — | 6% | 1.5 | 15 | 88.5 | Grants Skill: Spear Throw / Bleeding you inflict deals damage (10-20)% faster |
| Stalking Spear | Spear | 77 | 50 Str/127 Dex | 47–79 | — | 5% | 1.55 | 15 | 97.7 | Grants Skill: Spear Throw / (15-25)% chance to Maim on Hit |
| Akoyan Spear | Spear | 78 | 50 Str/127 Dex/90 Int | 37–69 | — | 7.5% | 1.55 | 15 | 82.2 | Grants Skill: Spear Throw / Strikes are Ancestrally Boosted, no more than once every 6 seconds |
| Flying Spear | Spear | 78 | 50 Str/127 Dex | 47–79 | — | 5% | 1.55 | 15 | 97.7 | Grants Skill: Spear Throw / (25-35)% increased Projectile Speed with this Weapon |
| Grand Spear | Spear | 79 | 68 Str/109 Dex | 56–84 | — | 5% | 1.4 | 15 | 98.0 | Grants Skill: Spear Throw / 25% increased Melee Strike Range with this weapon |

_Base pDPS = average base physical damage × attacks per second, before quality and modifiers._

<details><summary>Hidden / special bases (1)</summary>

| Name | Type | Level | Requires | Physical | Elemental/Chaos | Crit | APS | Range | Base pDPS | Implicit |
|---|---|---|---|---|---|---|---|---|---|---|
| Runemastered Ironhead Spear | Spear | 55 | 31 Str/76 Dex | 94–127 | — | 5% | 1.25 | 15 | 138.1 | Grants Skill: Spear Throw |

</details>

## Skill gems that require this weapon (29)

Matched on the `weaponRequirements` field in `Gems.lua`. Gems with generic requirements ("Any Martial Weapon" etc.) are not listed. See [Gems](../../gems/README.md).

| Gem | Type | Weapon requirement | Tags |
|---|---|---|---|
| Barrage | Spell | Spear, Bow | Buff |
| Blood Hunt | Attack | Spear | Melee, Strike, AoE, Physical, Payoff |
| Cull The Weak | Attack | Spear | Melee, Strike, AoE |
| Disengage | Attack | Spear | Melee, Strike, AoE, Travel |
| Elemental Sundering | Attack | Spear | Melee, AoE, Lightning, Cold, Fire, Nova, Payoff |
| Explosive Spear | Attack | Spear | Projectile, AoE, Fire, Duration, Detonator, Repeatable |
| Fangs of Frost | Attack | Spear | Melee, Strike, AoE, Cold, Duration |
| Glacial Lance | Attack | Spear | Projectile, AoE, Cold, Duration, Repeatable |
| Ice-Tipped Arrows | Spell | Spear, Bow | Attack, Buff, Trigger, Projectile, AoE, Cold, Duration, Fragment |
| Lightning Spear | Attack | Spear | Projectile, AoE, Lightning, Repeatable |
| Mirage Deadeye | Buff | Spear, Bow, Crossbow | Persistent, Trigger, Duration, Meta |
| Primal Strikes | Attack | Spear | Melee, Strike, AoE, Lightning, Payoff |
| Projected Mirage | Buff | Spear, Bow, Crossbow | Persistent, Trigger, Duration, Meta |
| Rake | Attack | Spear | Melee, Strike, AoE, Physical |
| Rapid Assault | Attack | Spear | Melee, Strike, AoE, Physical, Duration |
| Shattering Spite | Attack | Spear | AoE, Physical, Lightning, Fire |
| Spear Stab | Attack | Spear | Melee, Strike, AoE |
| Spear Stab | Attack | Spear | Melee, Strike, AoE |
| Spear Throw | Attack | Spear | Projectile, AoE, Repeatable |
| Spear of Solaris | Attack | Spear | Projectile, AoE, Sustained, Fire, Conditional |
| Spearfield | Attack | Spear | Melee, AoE, Sustained, Duration, Hazard |
| Storm Lance | Attack | Spear | Projectile, AoE, Sustained, Lightning, Duration, Repeatable |
| Tasalio's Charge | Attack | Spear | Melee, Strike, AoE, Physical, Cold, Payoff |
| Thunderous Leap | Attack | Spear | Melee, Slam, AoE, Lightning, Detonator, Travel |
| Toxic Domain | Buff | Spear, Bow, Crossbow | Attack, AoE, Physical, Chaos, Duration, Plant |
| Twister | Attack | Spear | Projectile, AoE, Duration, Repeatable, Wind |
| Whirling Slash | Attack | Spear | Melee, Strike, AoE, Staged, Wind |
| Whirlwind Lance | Attack | Spear | Projectile, AoE, Duration, Repeatable, Wind |
| Wind Serpent's Fury | Attack | Spear | Melee, AoE, Sustained, Conditional, Wind |

## Craftable affixes (26 groups)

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
| Suffix | AdditionalFrenzyChargeChance | 1 | 50–50 | (30-50)% chance when you gain a Frenzy Charge to gain an additional Frenzy Charge |
| Suffix | DamagingAilmentEffect | 2 | 55–70 | (31-45)% increased Magnitude of Damaging Ailments you inflict |
| Suffix | Dexterity | 8 | 1–74 | +(31-33) to Dexterity |
| Suffix | GlobalIncreaseMeleeSkillGemLevel | 4 | 18–81 | +4 to Level of all Melee Skills |
| Suffix | GlobalIncreaseProjectileSkillGemLevelWeapon | 4 | 18–81 | +4 to Level of all Projectile Skills |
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
| Suffix | MovementVelocityPenaltyWhilePerformingAction | 1 | 55–55 | (10-20)% reduced Movement Speed Penalty from using Skills while moving |
| Suffix | Strength | 8 | 1–74 | +(31-33) to Strength |

## Uniques (10)

| Unique | Base | Source | League |
|---|---|---|---|
| Atziri's Contempt | Pronged Spear | Drops from Atziri's Vault in Vaal Temple | Fate of the Vaal |
| Chainsting | Hunting Spear | — | Dawn of the Hunt |
| Daevata's Wind | War Spear | — | Dawn of the Hunt |
| Saitha's Spear | Barbed Spear | — | Dawn of the Hunt |
| Skysliver | Winged Spear | — | Dawn of the Hunt |
| Spire of Ire | Helix Spear | — | Dawn of the Hunt |
| Splinter of Lorrata | Hardwood Spear | — | Dawn of the Hunt |
| Tangletongue | Forked Spear | — | Dawn of the Hunt |
| The Ordained | Grand Spear | — | Runes of Aldur |
| Tyranny's Grip | Ironhead Spear | — | Dawn of the Hunt |
