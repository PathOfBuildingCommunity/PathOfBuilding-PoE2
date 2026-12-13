# Crossbows

[← Back to index](../../README.md)


**Data file:** [`src/Data/Bases/crossbow.lua`](../../../src/Data/Bases/crossbow.lua)  
**Uniques file:** [`src/Data/Uniques/crossbow.lua`](../../../src/Data/Uniques/crossbow.lua)  
**Export source:** [`src/Export/Bases/crossbow.txt`](../../../src/Export/Bases/crossbow.txt)

## Summary

- **38** base types (35 normal, 3 hidden/special such as unique-only, Runeforged or Demigod bases).
- **5** uniques defined.
- Item types: `Crossbow` ×38
- Base families (region tags): ezomyte ×6, maraketh ×5, karui ×4, vaal ×3, oriath ×2, thebeast ×2

## How PoB handles it

Crossbows are two-handed ranged weapons. Crossbow skills use ammunition/bolts that the skill data models through stat sets.

Weapon type info from `data.weaponTypeInfo` in [Data.lua](../../../src/Modules/Data.lua):

| Type | One-handed | Melee | ModFlag |
|---|---|---|---|
| Crossbow | No | No | Crossbow |

## Base types

| Name | Type | Level | Requires | Physical | Elemental/Chaos | Crit | APS | Reload | Base pDPS | Implicit |
|---|---|---|---|---|---|---|---|---|---|---|
| Makeshift Crossbow | Crossbow | 1 | — | 6–11 | — | 5% | 1.6 | 0.8 | 13.6 | — |
| Tense Crossbow | Crossbow | 5 | 9 Str/9 Dex | 9–16 | — | 5% | 1.6 | 0.85 | 20.0 | (20-30)% increased Bolt Speed |
| Sturdy Crossbow | Crossbow | 10 | 13 Str/13 Dex | 11–25 | — | 5% | 1.45 | 0.75 | 26.1 | — |
| Varnished Crossbow | Crossbow | 16 | 19 Str/19 Dex | 9–28 | — | 5% | 1.6 | 0.6 | 29.6 | Loads an additional bolt |
| Dyad Crossbow | Crossbow | 20 | 22 Str/22 Dex | 10–39 | — | 5% | 1.55 | 0.8 | 38.0 | Rain Skills fire an additional Projectile |
| Alloy Crossbow | Crossbow | 26 | 28 Str/28 Dex | 13–45 | — | 5% | 1.65 | 0.7 | 47.8 | (10-15)% reduced Movement Speed Penalty from using Skills while moving |
| Bombard Crossbow | Crossbow | 33 | 34 Str/34 Dex | 12–55 | — | 5% | 1.55 | 0.75 | 51.9 | Grenade Skills Fire an additional Projectile |
| Construct Crossbow | Crossbow | 38 | 39 Str/39 Dex | 16–63 | — | 5% | 1.55 | 1 | 61.2 | (15-25)% increased Cooldown Recovery Rate |
| Runeforged Makeshift Crossbow | Crossbow | 38 | 39 Str/39 Dex | 37–70 | 31–57 Cold | 5% | 1.6 | 0.8 | 85.6 | — |
| Runeforged Sturdy Crossbow | Crossbow | 38 | 39 Str/39 Dex | 4–40 | 25–67 Lightning | 5% | 1.5 | 0.75 | 33.0 | — |
| Runeforged Tense Crossbow | Crossbow | 38 | 39 Str/39 Dex | 41–75 | — | 5% | 1.6 | 0.85 | 92.8 | (20-30)% increased Bolt Speed |
| Runeforged Dyad Crossbow | Crossbow | 40 | 40 Str/40 Dex | 27–109 | — | 7% | 1.55 | 0.8 | 105.4 | Rain Skills fire an additional Projectile |
| Blackfire Crossbow | Crossbow | 45 | 45 Str/45 Dex | 11–66 | 6–36 Fire | 5% | 1.5 | 0.85 | 57.8 | 20% more Ignite duration |
| Taut Crossbow | Crossbow | 45 | 45 Str/45 Dex | 16–75 | — | 5% | 1.6 | 0.85 | 72.8 | (20-30)% increased Bolt Speed |
| Robust Crossbow | Crossbow | 48 | 48 Str/48 Dex | 22–86 | — | 5% | 1.45 | 0.75 | 78.3 | — |
| Piercing Crossbow | Crossbow | 50 | 49 Str/49 Dex | 17–78 | — | 8.5% | 1.55 | 0.85 | 73.6 | Bolts Pierce 1 additional target |
| Painted Crossbow | Crossbow | 51 | 50 Str/50 Dex | 28–73 | — | 5% | 1.6 | 0.6 | 80.8 | — |
| Cumbrous Crossbow | Crossbow | 54 | 53 Str/53 Dex | 23–90 | — | 5% | 1.5 | 0.9 | 84.8 | +1 to Ballista Totem Limit |
| Twin Crossbow | Crossbow | 54 | 53 Str/53 Dex | 22–86 | — | 5% | 1.55 | 0.8 | 83.7 | Rain Skills fire an additional Projectile |
| Runeforged Bombard Crossbow | Crossbow | 55 | 54 Str/54 Dex | 20–94 | — | 5% | 1.55 | 0.75 | 88.4 | Grenade Skills Fire an additional Projectile |
| Dedalian Crossbow | Crossbow | 57 | 56 Str/56 Dex | 23–93 | — | 7% | 1.3 | 0.85 | 75.4 | Aimed Shot |
| Cannonade Crossbow | Crossbow | 59 | 58 Str/58 Dex | 19–90 | — | 5% | 1.55 | 0.75 | 84.5 | Grenade Skills Fire an additional Projectile |
| Esoteric Crossbow | Crossbow | 61 | 60 Str/60 Dex | 29–87 | — | 5% | 1.45 | 0.95 | 84.1 | (15-20)% chance to double Projectiles of Merging Skills |
| Bleak Crossbow | Crossbow | 62 | 60 Str/60 Dex | 24–95 | — | 5% | 1.55 | 1 | 92.2 | Loads an additional bolt |
| Trarthan Cannon | Crossbow | 65 | 104 Str/52 Dex | 53–123 | — | 5% | 1.4 | — | 123.2 | (25-35)% increased Cooldown Recovery Rate for Grenade Skills / Cannot load or fire Ammunition |
| Flexed Crossbow | Crossbow | 67 | 74 Str/74 Dex | 24–111 | — | 5% | 1.6 | 0.85 | 108.0 | (20-30)% increased Bolt Speed |
| Stout Crossbow | Crossbow | 67 | 74 Str/74 Dex | 30–121 | — | 5% | 1.45 | 0.75 | 109.5 | — |
| Engraved Crossbow | Crossbow | 70 | 79 Str/79 Dex | 30–90 | — | 5% | 1.6 | 0.6 | 96.0 | Loads an additional bolt |
| Intricate Crossbow | Crossbow | 73 | 84 Str/84 Dex | 29–101 | — | 5% | 1.65 | 0.7 | 107.2 | (10-15)% reduced Movement Speed Penalty from using Skills while moving |
| Desolate Crossbow | Crossbow | 75 | 89 Str/89 Dex | 28–113 | — | 5% | 1.55 | 1 | 109.3 | (15-25)% increased Cooldown Recovery Rate |
| Infernal Crossbow | Crossbow | 77 | 89 Str/89 Dex | 18–106 | 10–57 Fire | 5% | 1.5 | 0.85 | 93.0 | 20% more Ignite duration |
| Elegant Crossbow | Crossbow | 78 | 89 Str/89 Dex | 24–111 | — | 8.5% | 1.55 | 0.85 | 104.6 | Bolts Pierce 1 additional target |
| Gemini Crossbow | Crossbow | 78 | 89 Str/89 Dex | 29–118 | — | 5% | 1.55 | 0.8 | 113.9 | Rain Skills fire an additional Projectile |
| Extravagant Crossbow | Crossbow | 79 | 79 Str/89 Dex/41 Int | 37–111 | — | 5% | 1.4 | 0.95 | 103.6 | (15-20)% chance to double Projectiles of Merging Skills |
| Siege Crossbow | Crossbow | 79 | 89 Str/89 Dex | 24–114 | — | 5% | 1.55 | 0.75 | 107.0 | Grenade Skills Fire an additional Projectile |

_Base pDPS = average base physical damage × attacks per second, before quality and modifiers._

<details><summary>Hidden / special bases (3)</summary>

| Name | Type | Level | Requires | Physical | Elemental/Chaos | Crit | APS | Reload | Base pDPS | Implicit |
|---|---|---|---|---|---|---|---|---|---|---|
| Runemastered Tense Crossbow | Crossbow | 55 | 54 Str/54 Dex | 57–105 | — | 5% | 1.6 | 0.6 | 129.6 | (20-30)% increased Bolt Speed |
| Conscripted Instrument | Crossbow | 65 | 89 Str/89 Dex | 28–96 | — | 5% | 1.65 | 0.7 | 102.3 | — |
| Runemastered Dyad Crossbow | Crossbow | 65 | 63 Str/63 Dex | 35–142 | — | 10% | 1.55 | 0.5 | 137.2 | Rain Skills fire an additional Projectile |

</details>

## Skill gems that require this weapon (35)

Matched on the `weaponRequirements` field in `Gems.lua`. Gems with generic requirements ("Any Martial Weapon" etc.) are not listed. See [Gems](../../gems/README.md).

| Gem | Type | Weapon requirement | Tags |
|---|---|---|---|
| Armour Piercing Rounds | Attack | Crossbow | Ammunition, Projectile, Physical |
| Artillery Ballista | Attack | Crossbow | Totem, Projectile, AoE, Sustained, Duration |
| Cluster Grenade | Attack | Crossbow | Projectile, AoE, Grenade, Fire |
| Crossbow Shot | Attack | Crossbow | Ammunition, Projectile |
| Emergency Reload | Buff | Crossbow |  |
| Explosive Grenade | Attack | Crossbow | Projectile, AoE, Grenade, Fire, Detonator |
| Explosive Shot | Attack | Crossbow | Ammunition, Projectile, AoE, Fire, Detonator |
| Flash Grenade | Attack | Crossbow | Projectile, AoE, Grenade |
| Fragmentation Rounds | Attack | Crossbow | Ammunition, Projectile, AoE, Payoff, Merging |
| Galvanic Rounds | Attack | Crossbow | Ammunition, Projectile, AoE, Lightning |
| Gas Grenade | Attack | Crossbow | Projectile, AoE, Grenade, Fire, Chaos, Duration |
| Glacial Bolt | Attack | Crossbow | Ammunition, Projectile, AoE, Cold, Duration |
| Graven Stakes | Attack | Crossbow | Ammunition, Projectile, AoE, Physical |
| Grenade | Attack | Crossbow | Projectile, AoE, Grenade, Physical, Duration |
| Hailstorm Rounds | Attack | Crossbow | Ammunition, Projectile, AoE, Sustained, Cold |
| High Velocity Rounds | Attack | Crossbow | Ammunition, Projectile, Physical, Duration, Payoff |
| Ice Shards | Attack | Crossbow | Ammunition, Projectile, AoE, Sustained, Cold, Duration, Hazard |
| Incendiary Shot | Attack | Crossbow | Ammunition, Projectile, AoE, Fire, Merging |
| Kinetic Overload | Attack | Crossbow | Melee, AoE, Physical, Channelling |
| Mirage Deadeye | Buff | Spear, Bow, Crossbow | Persistent, Trigger, Duration, Meta |
| Mortar Cannon | Totem | Crossbow | Grenade, Duration, Meta |
| Oil Grenade | Attack | Crossbow | Projectile, AoE, Grenade, Fire, Duration |
| Permafrost Bolts | Attack | Crossbow | Ammunition, Projectile, AoE, Cold, Merging |
| Plasma Blast | Attack | Crossbow | Ammunition, Projectile, AoE, Lightning, Channelling |
| Projected Mirage | Buff | Spear, Bow, Crossbow | Persistent, Trigger, Duration, Meta |
| Rapid Shot | Attack | Crossbow | Ammunition, Projectile, Fire |
| Requiem | Attack | Crossbow | Ammunition, Projectile, AoE, Cold, Conditional |
| Shard Scavenger | Buff | Crossbow | Persistent, Physical, Lightning, Cold, Fire, Duration |
| Shockburst Shards | Attack | Crossbow | Ammunition, Projectile, Lightning, Chaining, Payoff, Merging |
| Siege Ballista | Attack | Crossbow | Totem, Projectile, AoE, Sustained, Fire, Duration, Repeatable |
| Siege Cascade | Attack | Crossbow | Ammunition, Projectile, AoE, Sustained |
| Stormblast Bolts | Attack | Crossbow | Ammunition, Projectile, AoE, Lightning, Duration |
| Sulphite Grenade | Attack | Crossbow | Projectile, AoE, Grenade, Lightning, Duration |
| Toxic Domain | Buff | Spear, Bow, Crossbow | Attack, AoE, Physical, Chaos, Duration, Plant |
| Voltaic Grenade | Attack | Crossbow | Projectile, AoE, Grenade, Lightning, Duration |

## Craftable affixes (27 groups)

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
| Suffix | AdditionalAmmo | 2 | 55–82 | Loads 2 additional bolts |
| Suffix | DamagingAilmentEffect | 2 | 55–70 | (31-45)% increased Magnitude of Damaging Ailments you inflict |
| Suffix | Dexterity | 8 | 1–74 | +(31-33) to Dexterity |
| Suffix | GlobalIncreaseProjectileSkillGemLevelWeapon | 4 | 18–81 | +5 to Level of all Projectile Skills |
| Suffix | GrenadeCooldownUse | 3 | 65–81 | Grenade Skills have +3 Cooldown Uses |
| Suffix | GrenadeProjectiles | 2 | 72–81 | Grenade Skills Fire 2 additional Projectiles |
| Suffix | GrenadeSkillCooldownSpeed | 6 | 4–81 | (33-40)% increased Cooldown Recovery Rate for Grenade Skills |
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
| Suffix | Strength | 8 | 1–74 | +(31-33) to Strength |

## Uniques (5)

| Unique | Base | Source | League |
|---|---|---|---|
| Double Vision | Dyad Crossbow | — | Rise of the Abyssal |
| Mist Whisper | Makeshift Crossbow | — | — |
| Rampart Raptor | Tense Crossbow | — | — |
| Redemption | Trarthan Cannon | — | Runes of Aldur |
| The Last Lament | Desolate Crossbow | — | Dawn of the Hunt |
