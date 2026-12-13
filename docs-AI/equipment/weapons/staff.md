# Staves & Quarterstaves

[← Back to index](../../README.md)


**Data file:** [`src/Data/Bases/staff.lua`](../../../src/Data/Bases/staff.lua)  
**Uniques file:** [`src/Data/Uniques/staff.lua`](../../../src/Data/Uniques/staff.lua)  
**Export source:** [`src/Export/Bases/staff.txt`](../../../src/Export/Bases/staff.txt)

## Summary

- **57** base types (47 normal, 10 hidden/special such as unique-only, Runeforged or Demigod bases).
- **17** uniques defined.
- Item types: `Staff` / `Warstaff` ×39, `Staff` ×18
- Base families (region tags): ezomyte ×6, maraketh ×5, karui ×4, oriath ×3, vaal ×2, thebeast ×1

## How PoB handles it

The `Staff` item type holds two sub-families: plain **Staves** (caster weapons with no `weapon` stats, most grant a spell) and **Quarterstaves** (`subType = "Warstaff"`, melee attack weapons). Because `Item:BuildModListForSlotNum` sets `weaponData.type = base.type`, quarterstaves are calculated as type `Staff` with the `Staff` ModFlag (shown with the label *Quarterstaff*); ModParser maps "with Quarterstaves" to `ModFlag.Staff`. The separate `Warstaff` entry in `weaponTypeInfo` and `ModFlag.Warstaff` are not reached by any base.

Weapon type info from `data.weaponTypeInfo` in [Data.lua](../../../src/Modules/Data.lua):

| Type | One-handed | Melee | ModFlag |
|---|---|---|---|
| Staff | No | Yes | Staff (displayed as "Quarterstaff") |

Skills granted by base implicits: **Level (1-20) Firebolt** (2), **Level (1-20) Freezing Shards** (1), **Level (1-20) Lightning Bolt** (1), **Level (1-20) Crushing Earth** (1), **Level (1-20) Solar Orb** (1), **Level (1-20) Sigil of Power** (1), **Level (1-20) Soulrend** (1), **Level (1-20) Reap** (1), **Level (1-20) Unleash** (1), **Level (1-20) Enervating Nova** (1), **Level (1-20) Consecrate** (1), **Level (1-20) Dark Pact** (1), **Level (1-20) Feast of Flesh** (1), **Level (1-20) Heart of Ice** (1), **Level (1-20) Mirror of Refraction** (1), **Level (1-20) Spiralling Conspiracy** (1), **Level (1-20) Abyssal Pact** (1)

## Base types

| Name | Type | Level | Requires | Physical | Elemental/Chaos | Crit | APS | Range | Base pDPS | Implicit |
|---|---|---|---|---|---|---|---|---|---|---|
| Long Quarterstaff | Staff | 1 | 9 Dex | 8–17 | — | 10% | 1.35 | 14 | 16.9 | 16% increased Melee Strike Range with this weapon |
| Wrapped Quarterstaff | Staff | 1 | — | 7–12 | — | 10% | 1.4 | 14 | 13.3 | — |
| Gothic Quarterstaff | Staff | 11 | 18 Dex/9 Int | 16–26 | — | 13% | 1.3 | 14 | 27.3 | — |
| Crackling Quarterstaff | Staff | 16 | 25 Dex/12 Int | 6–23 | 1–35 Lightning | 10% | 1.35 | 14 | 19.6 | — |
| Crescent Quarterstaff | Staff | 20 | 30 Dex/14 Int | 18–38 | — | 10% | 1.4 | 14 | 39.2 | Freeze you inflict can be Consumed +1 times before being removed |
| Steelpoint Quarterstaff | Staff | 28 | 41 Dex/18 Int | 27–49 | — | 10% | 1.35 | 14 | 51.3 | — |
| Slicing Quarterstaff | Staff | 33 | 47 Dex/20 Int | 28–58 | — | 10% | 1.35 | 14 | 58.1 | Fissures Branch an additional time |
| Barrier Quarterstaff | Staff | 37 | 52 Dex/22 Int | 37–62 | — | 10% | 1.3 | 14 | 64.4 | +(12-18)% to Block chance |
| Runeforged Gothic Quarterstaff | Staff | 38 | 54 Dex/23 Int | — | 72–120 Fire | 13% | 1.4 | 14 | 0.0 | — |
| Runeforged Long Quarterstaff | Staff | 38 | 54 Dex/23 Int | 20–42 | — | 10% | 1.35 | 14 | 41.9 | 16% increased Melee Strike Range with this weapon |
| Runeforged Wrapped Quarterstaff | Staff | 38 | 54 Dex/23 Int | 85–141 | — | 10% | 1.4 | 14 | 158.2 | 50% increased Magnitude of Bleeding you inflict |
| Runeforged Crescent Quarterstaff | Staff | 40 | 56 Dex/23 Int | — | 38–79 Cold, 38–79 Lightning | 10% | 1.4 | 14 | 0.0 | — |
| Runeforged Steelpoint Quarterstaff | Staff | 40 | 56 Dex/23 Int | 87–161 | — | 10% | 1.35 | 14 | 167.4 | — |
| Hefty Quarterstaff | Staff | 45 | 63 Dex/26 Int | 37–78 | — | 10% | 1.25 | 14 | 71.9 | (20-50)% chance to Daze on Hit |
| Reaching Quarterstaff | Staff | 45 | 63 Dex/26 Int | 34–70 | — | 10% | 1.35 | 14 | 70.2 | 16% increased Melee Strike Range with this weapon |
| Barbarous Quarterstaff | Staff | 48 | 67 Dex/27 Int | 42–70 | — | 13% | 1.3 | 14 | 72.8 | — |
| Smooth Quarterstaff | Staff | 49 | 68 Dex/28 Int | 57–78 | — | 0% | 1.4 | 14 | 94.5 | 50% increased Broken Stance Magnitude |
| Arcing Quarterstaff | Staff | 51 | 71 Dex/29 Int | 13–53 | 1–75 Lightning | 10% | 1.35 | 14 | 44.6 | — |
| Anima Quarterstaff | Staff | 54 | 75 Dex/30 Int | 47–79 | — | 10% | 1.3 | 14 | 81.9 | (10-12)% increased Spirit |
| Waxing Quarterstaff | Staff | 54 | 75 Dex/30 Int | 39–80 | — | 10% | 1.4 | 14 | 83.3 | — |
| Graceful Quarterstaff | Staff | 58 | 80 Dex/32 Int | 42–78 | — | 12% | 1.35 | 14 | 81.0 | Gain 1 Tailwind after expending a total of 10 Combo |
| Bladed Quarterstaff | Staff | 59 | 81 Dex/33 Int | 44–91 | — | 10% | 1.35 | 14 | 91.1 | — |
| Aeonic Quarterstaff | Staff | 61 | 84 Dex/34 Int | 49–82 | — | 10% | 1.3 | 14 | 85.2 | You can apply an additional Curse |
| Guardian Quarterstaff | Staff | 62 | 85 Dex/34 Int | 55–92 | — | 10% | 1.3 | 14 | 95.5 | +(12-18)% to Block chance |
| Sinister Quarterstaff | Staff | 67 | 104 Dex/41 Int | 54–90 | — | 13% | 1.3 | 14 | 93.6 | — |
| Lunar Quarterstaff | Staff | 72 | 115 Dex/46 Int | 44–91 | — | 10% | 1.4 | 14 | 94.5 | Freeze you inflict can be Consumed +1 times before being removed |
| Skullcrusher Quarterstaff | Staff | 75 | 127 Dex/50 Int | 57–118 | — | 10% | 1.25 | 14 | 109.4 | (20-50)% chance to Daze on Hit |
| Pious Quarterstaff | Staff | 76 | 112 Dex/68 Int | 59–98 | — | 10% | 1.3 | 14 | 102.0 | (10-12)% increased Spirit |
| Razor Quarterstaff | Staff | 77 | 127 Dex/50 Int | 62–104 | — | 10% | 1.35 | 14 | 112.1 | Fissures Branch an additional time |
| Striking Quarterstaff | Staff | 77 | 127 Dex/50 Int | 51–107 | — | 10% | 1.35 | 14 | 106.7 | 16% increased Melee Strike Range with this weapon |
| Bolting Quarterstaff | Staff | 78 | 127 Dex/50 Int | 23–93 | 1–100 Lightning | 10% | 1.35 | 14 | 78.3 | — |
| Dreaming Quarterstaff | Staff | 78 | 127 Dex/50 Int | 97–131 | — | 0% | 1.4 | 14 | 159.6 | 50% increased Broken Stance Magnitude |
| Aegis Quarterstaff | Staff | 79 | 127 Dex/50 Int | 63–104 | — | 10% | 1.3 | 14 | 108.5 | +(12-18)% to Block chance |

**Caster bases (no attack stats):**

| Name | Type | Level | Requires | Implicit |
|---|---|---|---|---|
| Ashen Staff | Staff | 1 | — | Grants Skill: Level (1-20) Firebolt |
| Gelid Staff | Staff | 1 | — | Grants Skill: Level (1-20) Freezing Shards |
| Voltaic Staff | Staff | 1 | — | Grants Skill: Level (1-20) Lightning Bolt |
| Druidic Staff | Staff | 11 | 23 Int | Grants Skill: Level (1-20) Crushing Earth |
| Pyrophyte Staff | Staff | 16 | 31 Int | Grants Skill: Level (1-20) Solar Orb |
| Chiming Staff | Staff | 25 | 46 Int | Grants Skill: Level (1-20) Sigil of Power |
| Rending Staff | Staff | 33 | 60 Int | Grants Skill: Level (1-20) Soulrend |
| Reaping Staff | Staff | 38 | 68 Int | Grants Skill: Level (1-20) Reap |
| Icicle Staff | Staff | 45 | 80 Int | Grants Skill: Level (1-20) Firebolt |
| Roaring Staff | Staff | 49 | 87 Int | Grants Skill: Level (1-20) Unleash |
| Paralysing Staff | Staff | 54 | 96 Int | Grants Skill: Level (1-20) Enervating Nova |
| Sanctified Staff | Staff | 58 | 102 Int | Grants Skill: Level (1-20) Consecrate |
| Dark Staff | Staff | 61 | 108 Int | Grants Skill: Level (1-20) Dark Pact |
| Ravenous Staff | Staff | 65 | 114 Int | Grants Skill: Level (1-20) Feast of Flesh |

_Base pDPS = average base physical damage × attacks per second, before quality and modifiers._

<details><summary>Hidden / special bases (10)</summary>

| Name | Type | Level | Requires | Physical | Elemental/Chaos | Crit | APS | Range | Base pDPS | Implicit |
|---|---|---|---|---|---|---|---|---|---|---|
| Runemastered Gothic Quarterstaff | Staff | 55 | 76 Dex/31 Int | — | 98–163 Fire | 13% | 1.5 | 14 | 0.0 | Ignites you inflict deal Damage (30-40)% faster |
| Runemastered Long Quarterstaff | Staff | 55 | 76 Dex/31 Int | — | 37–76 Cold | 10% | 1.5 | 14 | 0.0 | 16% increased Melee Strike Range with this weapon |
| Runemastered Warding Quarterstaff | Staff | 65 | 127 Dex/50 Int | 47–78 | — | 10% | 1.6 | 14 | 100.0 | +(30-50) to maximum Runic Ward |
| Runemastered Warding Quarterstaff | Staff | 65 | 127 Dex/50 Int | 47–78 | — | 15% | 1.4 | 14 | 87.5 | +(30-50) to maximum Runic Ward |
| Runemastered Warding Quarterstaff | Staff | 65 | 127 Dex/50 Int | 78–129 | — | 10% | 1.4 | 14 | 144.9 | +(30-50) to maximum Runic Ward |
| Warding Quarterstaff | Staff | 65 | 127 Dex/50 Int | 47–78 | — | 10% | 1.4 | 14 | 87.5 | +(30-50) to maximum Runic Ward |

**Caster bases (no attack stats):**

| Name | Type | Level | Requires | Implicit |
|---|---|---|---|---|
| Perching Staff | Staff | 65 | 114 Int | Grants Skill: Level (1-20) Spiralling Conspiracy |
| Rotwood Oar | Staff | 65 | 114 Int | Grants Skill: Level (1-20) Abyssal Pact |
| Reflecting Staff | Staff | 70 | 114 Int | Grants Skill: Level (1-20) Mirror of Refraction |
| Permafrost Staff | Staff | 75 | 114 Int | Grants Skill: Level (1-20) Heart of Ice |

</details>

## Skill gems that require this weapon (23)

Matched on the `weaponRequirements` field in `Gems.lua`. Gems with generic requirements ("Any Martial Weapon" etc.) are not listed. See [Gems](../../gems/README.md).

| Gem | Type | Weapon requirement | Tags |
|---|---|---|---|
| Charged Staff | Spell | Quarterstaff | Attack, Buff, AoE, Lightning, Duration, Conditional |
| Crushing Fear | Attack | Quarterstaff | Melee, Strike, AoE, Physical, Chaos |
| Falling Thunder | Attack | Quarterstaff | Melee, Slam, Projectile, AoE, Lightning |
| Flicker Strike | Attack | Quarterstaff | Melee, Strike, AoE |
| Frozen Locus | Attack | Quarterstaff | Melee, AoE, Cold, Duration |
| Gathering Storm | Attack | Quarterstaff | Melee, AoE, Lightning, Duration, Channelling, Travel |
| Glacial Cascade | Attack | Quarterstaff | Melee, AoE, Cold, Payoff |
| Hand of Chayula | Attack | Quarterstaff | Melee, Strike, AoE, Chaos, Meta |
| Ice Strike | Attack | Quarterstaff | Melee, Strike, AoE, Cold |
| Killing Palm | Attack | Quarterstaff | Melee, Strike, AoE, Physical |
| Mantra of Destruction | Spell | Quarterstaff | Buff, Chaos, Conditional |
| Quarterstaff Strike | Attack | Quarterstaff | Melee, Strike, AoE |
| Redirection | Blocking | Quarterstaff | Attack, Melee, AoE, Physical, Duration, Channelling |
| Shattering Palm | Attack | Quarterstaff | Trigger, Melee, Strike, AoE, Cold |
| Siphoning Strike | Attack | Quarterstaff | Melee, Strike, AoE, Lightning, Payoff |
| Staggering Palm | Attack | Quarterstaff | Buff, Melee, Strike, Projectile, AoE, Physical, Duration, Wind |
| Storm Wave | Attack | Quarterstaff | Melee, AoE, Lightning |
| Tempest Bell | Attack | Quarterstaff | Melee, AoE, Sustained, Duration, Conditional |
| Tempest Flurry | Attack | Quarterstaff | Melee, Strike, AoE, Lightning |
| Vaulting Impact | Attack | Quarterstaff | Melee, Slam, AoE, Physical, Duration, Travel, Payoff |
| Wave of Frost | Attack | Quarterstaff | Melee, AoE, Cold |
| Whirling Assault | Attack | Quarterstaff | Melee, Strike, AoE |
| Wind Blast | Attack | Quarterstaff | Melee, AoE, Wind |

## Craftable affixes (49 groups)

Computed from `ModItem.lua`: a mod is listed if, for at least one normal base in this category, the first `weightKey` matching the base's tags has a weight above 0 (the same rule the game uses). Essence-only or zero-weight mods are excluded.

| Type | Group | Tiers | Level | Highest tier text |
|---|---|---|---|---|
| Prefix | DamageGainedAsCold | 6 | 5–80 | Gain (55-60)% of Damage as Extra Cold Damage |
| Prefix | DamageGainedAsFire | 6 | 5–80 | Gain (55-60)% of Damage as Extra Fire Damage |
| Prefix | DamageGainedAsLightning | 6 | 5–80 | Gain (55-60)% of Damage as Extra Lightning Damage |
| Prefix | GlobalIncreaseChaosSpellSkillGemLevelWeapon | 5 | 2–78 | +5 to Level of all Chaos Spell Skills |
| Prefix | GlobalIncreaseColdSpellSkillGemLevelWeapon | 5 | 2–78 | +5 to Level of all Cold Spell Skills |
| Prefix | GlobalIncreaseFireSpellSkillGemLevelWeapon | 5 | 2–78 | +5 to Level of all Fire Spell Skills |
| Prefix | GlobalIncreaseLightningSpellSkillGemLevelWeapon | 5 | 2–78 | +5 to Level of all Lightning Spell Skills |
| Prefix | GlobalIncreasePhysicalSpellSkillGemLevelWeapon | 5 | 2–78 | +5 to Level of all Physical Spell Skills |
| Prefix | GlobalIncreaseSpellSkillGemLevelWeapon | 4 | 5–78 | +4 to Level of all Spell Skills |
| Prefix | IncreasedMana | 11 | 1–70 | +(299-328) to maximum Mana |
| Prefix | IncreasedWeaponElementalDamagePercent | 6 | 4–81 | (120-139)% increased Elemental Damage with Attacks |
| Prefix | LocalAccuracyRating | 9 | 8–76 | +(451-550) to Accuracy Rating |
| Prefix | LocalColdDamage | 10 | 1–81 | Adds (102-114) to (154-173) Cold Damage |
| Prefix | LocalFireDamage | 10 | 1–81 | Adds (123-143) to (187-216) Fire Damage |
| Prefix | LocalIncreasedPhysicalDamagePercentAndAccuracyRating | 8 | 8–81 | (75-79)% increased Physical Damage / +(175-200) to Accuracy Rating |
| Prefix | LocalLightningDamage | 10 | 1–81 | Adds (1-18) to (283-328) Lightning Damage |
| Prefix | LocalPhysicalDamage | 9 | 1–75 | Adds (34-51) to (58-86) Physical Damage |
| Prefix | LocalPhysicalDamagePercent | 8 | 1–82 | (170-179)% increased Physical Damage |
| Prefix | StaffMoreSpellDamage | 8 | 1–80 | (88-99)% more Spell Damage |
| Prefix | StaffMoreSpellDamageManaHybrid | 7 | 2–79 | (35-40)% more Spell Damage / +(83-90) to maximum Mana |
| Suffix | AdditionalPowerChargeChance | 1 | 50–50 | (30-50)% chance when you gain a Power Charge to gain an additional Power Charge |
| Suffix | CurseEffectiveness | 2 | 45–75 | (19-25)% increased Curse Magnitudes |
| Suffix | Dexterity | 8 | 1–74 | +(31-33) to Dexterity |
| Suffix | ElementalExposureEffect | 2 | 40–70 | (41-55)% increased Exposure Effect |
| Suffix | FreezeDamageIncrease | 5 | 15–75 | (71-80)% increased Freeze Buildup |
| Suffix | GlobalIncreaseMeleeSkillGemLevelWeapon | 4 | 18–81 | +5 to Level of all Melee Skills |
| Suffix | IgniteChanceIncrease | 5 | 15–75 | (91-100)% increased Flammability Magnitude |
| Suffix | IncreasedCastSpeed | 7 | 1–80 | (43-48)% increased Cast Speed |
| Suffix | IncreasedDecay | 2 | 45–75 | (41-57)% increased Decay inflicted |
| Suffix | Intelligence | 8 | 1–74 | +(31-33) to Intelligence |
| Suffix | LifeGainPerTargetLocal | 4 | 8–40 | Grants 5 Life per Enemy Hit |
| Suffix | LifeGainedFromEnemyDeath | 8 | 1–77 | Gain (69-84) Life per enemy killed |
| Suffix | LifeLeechLocalPermyriad | 4 | 21–65 | Leeches (9-9.9)% of Physical Damage as Life |
| Suffix | LightRadiusAndManaRegeneration | 3 | 8–30 | (18-22)% increased Mana Regeneration Rate / 15% increased Light Radius |
| Suffix | LocalAttributeRequirements | 5 | 24–60 | 35% reduced Attribute Requirements |
| Suffix | LocalCriticalStrikeChance | 6 | 1–73 | (57-66)% increased Critical Hit Chance |
| Suffix | LocalCriticalStrikeMultiplier | 6 | 8–73 | +(23-25)% to Critical Damage Bonus |
| Suffix | LocalIncreasedAttackSpeed | 8 | 1–77 | (26-28)% increased Attack Speed |
| Suffix | LocalLightRadiusAndAccuracy | 3 | 8–30 | +(41-60) to Accuracy Rating / 15% increased Light Radius |
| Suffix | LocalStunDamageIncrease | 6 | 5–74 | Causes (71-80)% increased Stun Buildup |
| Suffix | ManaGainedFromEnemyDeath | 8 | 1–78 | Gain (36-45) Mana per enemy killed |
| Suffix | ManaLeechLocalPermyriad | 4 | 21–65 | Leeches (8-8.9)% of Physical Damage as Mana |
| Suffix | ManaRegeneration | 6 | 1–79 | (90-104)% increased Mana Regeneration Rate |
| Suffix | MaximumElementalInfusion | 2 | 65–79 | +2 to maximum number of Elemental Infusions |
| Suffix | ShockChanceIncrease | 5 | 15–75 | (91-100)% increased chance to Shock |
| Suffix | SpellChanceToFireTwoAdditionalProjectiles | 2 | 45–78 | (16-20)% chance for Spell Skills to fire 2 additional Projectiles |
| Suffix | SpellCriticalStrikeChance | 6 | 11–76 | (90-109)% increased Critical Hit Chance for Spells |
| Suffix | SpellCriticalStrikeMultiplier | 6 | 8–73 | (53-59)% increased Critical Spell Damage Bonus |
| Suffix | WitheredEffect | 2 | 50–78 | (31-37)% increased Withered Magnitude |

## Uniques (17)

| Unique | Base | Source | League |
|---|---|---|---|
| Atziri's Rule | Reflecting Staff | Drops from Atziri's Vault in Vaal Temple | Fate of the Vaal |
| Collapsing Horizon | Aeonic Quarterstaff | Drops from Kosis, The Revelation | — |
| Duality | Warding Quarterstaff | — | Runes of Aldur |
| Dusk Vigil | Ashen Staff | — | — |
| Earthbound | Voltaic Staff | — | — |
| Matsya | Crescent Quarterstaff | — | — |
| Nazir's Judgement | Steelpoint Quarterstaff | — | — |
| Pillar of the Caged God | Variant: Pre 0.2.0 | — | — |
| Sire of Shards | Chiming Staff | — | Dawn of the Hunt |
| Taryn's Shiver | Gelid Staff | — | — |
| The Blood Thorn | Wrapped Quarterstaff | — | — |
| The Burden of Shadows | Chiming Staff | Drops from The King in the Mists in Crux of Nothingness | — |
| The Raven's Flock | Perching Staff | — | Runes of Aldur |
| The Searing Touch | Pyrophyte Staff | — | — |
| The Sentry | Gothic Quarterstaff | — | — |
| The Unborn Lich | Ravenous Staff | — | Rise of the Abyssal |
| The Whispering Ice | Permafrost Staff | — | Dawn of the Hunt |
