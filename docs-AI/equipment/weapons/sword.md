# Swords

[← Back to index](../../README.md)


**Data file:** [`src/Data/Bases/sword.lua`](../../../src/Data/Bases/sword.lua)  
**Uniques file:** [`src/Data/Uniques/sword.lua`](../../../src/Data/Uniques/sword.lua)  
**Export source:** [`src/Export/Bases/sword.txt`](../../../src/Export/Bases/sword.txt)

## Summary

- **64** base types (53 normal, 11 hidden/special such as unique-only, Runeforged or Demigod bases).
- **0** uniques defined.
- Item types: `Two Hand Sword` ×37, `One Hand Sword` ×27
- Base families (region tags): ezomyte ×8, karui ×8, maraketh ×7, oriath ×6, vaal ×4, thebeast ×4

## How PoB handles it

One- and two-handed swords share the `Sword` ModFlag, so "increased Damage with Swords" applies to both. `weaponTypeInfo` also has a `Thrusting One Hand Sword` entry (labelled One Hand Sword) that no current base uses. Most one-hand swords grant **Parry**.

Weapon type info from `data.weaponTypeInfo` in [Data.lua](../../../src/Modules/Data.lua):

| Type | One-handed | Melee | ModFlag |
|---|---|---|---|
| One Hand Sword | Yes | Yes | Sword |
| Two Hand Sword | No | Yes | Sword |

Skills granted by base implicits: **Parry** (25)

## Base types

| Name | Type | Level | Requires | Physical | Elemental/Chaos | Crit | APS | Range | Base pDPS | Implicit |
|---|---|---|---|---|---|---|---|---|---|---|
| Golden Blade | One Hand Sword | 1 | — | 3–28 | — | 5% | 1.1 | 13 | 17.1 | +(16-24) to all Attributes |
| Golden Blade | One Hand Sword | 1 | — | 6–9 | — | 5% | 1.55 | 13 | 11.6 | — |
| Shortsword | One Hand Sword | 1 | — | 6–9 | — | 5% | 1.55 | 13 | 11.6 | Grants Skill: Parry |
| Broadsword | One Hand Sword | 5 | 8 Str/9 Dex | 9–12 | — | 5% | 1.5 | 13 | 15.8 | Grants Skill: Parry |
| Sanctuary Sword | One Hand Sword | 10 | 11 Str/15 Dex | 10–17 | — | 5% | 1.45 | 13 | 19.6 | Grants Skill: Parry / Parried Debuff lasts for an additional +1 second |
| Scimitar | One Hand Sword | 16 | 16 Str/21 Dex | 14–23 | — | 5% | 1.55 | 13 | 28.7 | Grants Skill: Parry |
| Charred Shortsword | One Hand Sword | 22 | 20 Str/28 Dex | 15–28 | 6–12 Fire | 5% | 1.45 | 13 | 31.2 | Grants Skill: Parry / Ignites you inflict deal Damage (15-25)% faster |
| Sickle Sword | One Hand Sword | 27 | 24 Str/33 Dex | 17–36 | — | 7% | 1.4 | 13 | 37.1 | Grants Skill: Parry / 25% increased Melee Strike Range with this weapon |
| Slaughter Blade | One Hand Sword | 33 | 29 Str/39 Dex | 29–43 | — | 5% | 1.35 | 13 | 48.6 | Grants Skill: Parry |
| Treasured Blade | One Hand Sword | 37 | 32 Str/44 Dex | 29–39 | — | 5% | 1.45 | 13 | 49.3 | Grants Skill: Parry / (15-20)% increased Rarity of Items found |
| Cutlass | One Hand Sword | 45 | 37 Str/52 Dex | 33–49 | — | 5% | 1.5 | 13 | 61.5 | Grants Skill: Parry / Ready Stance has 25% less Movement Speed Penalty |
| Runic Shortsword | One Hand Sword | 48 | 40 Str/55 Dex | 25–51 | — | 6% | 1.5 | 13 | 57.0 | Grants Skill: Parry / +1 to maximum Sockets |
| Kopis | One Hand Sword | 51 | 42 Str/59 Dex | 30–56 | — | 8% | 1.4 | 13 | 60.2 | Grants Skill: Parry |
| Commander Sword | One Hand Sword | 54 | 44 Str/62 Dex | 40–54 | — | 5% | 1.45 | 13 | 68.1 | Grants Skill: Parry / Rallies for (10-12)% of Weapon Damage |
| Falchion | One Hand Sword | 57 | 46 Str/65 Dex | 40–67 | — | 5% | 1.4 | 13 | 74.9 | Grants Skill: Parry |
| Gothic Sword | One Hand Sword | 61 | 49 Str/69 Dex | 35–53 | — | 5% | 1.45 | 13 | 63.8 | Grants Skill: Parry / Your Strikes are Vampirically Boosted once every 6 seconds |
| Dark Blade | One Hand Sword | 63 | 51 Str/72 Dex | 33–69 | — | 5% | 1.45 | 13 | 74.0 | Grants Skill: Parry / Grants (2-3) Rage on Hit / Gains 1 to 2 Added Chaos damage per Rage |
| Mortuary Sword | One Hand Sword | 67 | 57 Str/78 Dex | 40–67 | — | 5% | 1.45 | 13 | 77.6 | Grants Skill: Parry / Parried Debuff lasts for an additional +1 second |
| Sabre | One Hand Sword | 71 | 67 Str/88 Dex | 42–70 | — | 5% | 1.55 | 13 | 86.8 | Grants Skill: Parry |
| Kalguuran Shortsword | One Hand Sword | 73 | 76 Str/92 Dex | 35–74 | — | 6% | 1.5 | 13 | 81.8 | Grants Skill: Parry / +1 to maximum Sockets |
| Machete | One Hand Sword | 75 | 74 Str/94 Dex | 58–87 | — | 5% | 1.35 | 13 | 97.9 | Grants Skill: Parry |
| Vampiric Sword | One Hand Sword | 76 | 84 Str/96 Dex | 43–64 | — | 5% | 1.45 | 13 | 77.6 | Grants Skill: Parry / Your Strikes are Vampirically Boosted once every 6 seconds |
| Messer | One Hand Sword | 77 | 78 Str/98 Dex | 52–78 | — | 5% | 1.5 | 13 | 97.5 | Grants Skill: Parry / Ready Stance has 25% less Movement Speed Penalty |
| Imperial Sword | One Hand Sword | 78 | 80 Str/100 Dex | 55–74 | — | 5% | 1.45 | 13 | 93.5 | Grants Skill: Parry / Rallies for (10-12)% of Weapon Damage |
| Molten Shortsword | One Hand Sword | 79 | 82 Str/102 Dex | 43–79 | 18–34 Fire | 5% | 1.45 | 13 | 88.5 | Grants Skill: Parry / Ignites you inflict deal Damage (15-25)% faster |
| Corroded Longsword | Two Hand Sword | 1 | — | 9–14 | — | 5% | 1.3 | 16 | 15.0 | — |
| Bastard Sword | Two Hand Sword | 5 | 9 Str/8 Dex | 12–22 | — | 5% | 1.25 | 16 | 21.2 | — |
| Vampiric Longsword | Two Hand Sword | 9 | 14 Str/11 Dex | 15–25 | — | 5% | 1.25 | 16 | 25.0 | Leeches (8-12)% of Physical Damage as Life |
| Rippled Longsword | Two Hand Sword | 16 | 21 Str/16 Dex | 18–38 | — | 8% | 1.25 | 16 | 35.0 | Hits have (10-15)% chance to refresh Bleeding Duration |
| Ritual Sword | Two Hand Sword | 23 | 29 Str/21 Dex | 26–49 | — | 5% | 1.2 | 16 | 45.0 | Breaks (10-15) Armour on Hit |
| Arced Blade | Two Hand Sword | 27 | 33 Str/24 Dex | 30–55 | — | 5% | 1.3 | 16 | 55.2 | — |
| Flourished Longsword | Two Hand Sword | 33 | 39 Str/29 Dex | 45–60 | — | 5% | 1.2 | 16 | 63.0 | Grants Skill: Parry |
| Saw Blade | Two Hand Sword | 37 | 44 Str/32 Dex | 49–73 | — | 5% | 1.15 | 16 | 70.1 | Skills used while Readied have (20-25)% increased Area of Effect |
| Arming Longsword | Two Hand Sword | 45 | 52 Str/37 Dex | 46–96 | — | 5% | 1.2 | 16 | 85.2 | — |
| Runeforged Bastard Sword | Two Hand Sword | 46 | 53 Str/38 Dex | 52–96 | — | 5% | 1.35 | 16 | 99.9 | — |
| Chieftain Sword | Two Hand Sword | 47 | 54 Str/39 Dex | 39–72 | — | 5% | 1.25 | 16 | 69.4 | Buried Blades are Ancestrally Boosted |
| Runeforged Arced Blade | Two Hand Sword | 48 | 55 Str/40 Dex | 46–86 | — | 5% | 1.4 | 16 | 92.4 | — |
| Claymore | Two Hand Sword | 51 | 59 Str/42 Dex | 67–91 | — | 5% | 1.2 | 16 | 94.8 | Culling Strike against Unique Enemies |
| Twilight Longsword | Two Hand Sword | 54 | 62 Str/44 Dex | 48–101 | — | 5% | 1.25 | 16 | 93.1 | Bejewelled |
| Montante | Two Hand Sword | 56 | 64 Str/46 Dex | 67–100 | — | 6.5% | 1.15 | 16 | 96.0 | (15-20)% increased Area of Effect for Attacks |
| Montante | Two Hand Sword | 56 | 64 Str/46 Dex | 67–100 | — | 6.5% | 1.15 | 16 | 96.0 | Bejewelled |
| Regalia Longsword | Two Hand Sword | 58 | 68 Str/48 Dex | 63–104 | — | 5% | 1.25 | 16 | 104.4 | Purifies on Killing Blow |
| Dread Longsword | Two Hand Sword | 61 | 75 Str/53 Dex | 54–112 | — | 5% | 1.2 | 16 | 99.6 | Intimidate enemies in your Presence on kill |
| Hungering Longsword | Two Hand Sword | 67 | 78 Str/56 Dex | 64–107 | — | 5% | 1.25 | 16 | 106.9 | Leeches (10-15)% of Physical Damage as Life |
| Flamberge | Two Hand Sword | 71 | 87 Str/62 Dex | 57–118 | — | 8% | 1.25 | 16 | 109.4 | Hits have (10-15)% chance to refresh Bleeding Duration |
| Lithe Blade | Two Hand Sword | 72 | 89 Str/63 Dex | 64–118 | — | 5% | 1.3 | 16 | 118.3 | — |
| Greatsword | Two Hand Sword | 73 | 114 Str/41 Dex | 81–190 | — | 7.5% | 1 | 16 | 135.5 | 25% increased Melee Strike Range with this weapon |
| Ornate Longsword | Two Hand Sword | 74 | 93 Str/66 Dex | 64–133 | — | 5% | 1.25 | 16 | 123.1 | Bejewelled |
| Holy Longsword | Two Hand Sword | 75 | 95 Str/67 Dex | 79–131 | — | 5% | 1.25 | 16 | 131.2 | Purifies on Killing Blow |
| Ancestral Sword | Two Hand Sword | 76 | 98 Str/70 Dex | 59–110 | — | 5% | 1.25 | 16 | 105.6 | Buried Blades are Ancestrally Boosted |
| Khanda | Two Hand Sword | 77 | 100 Str/71 Dex | 72–133 | — | 5% | 1.2 | 16 | 123.0 | Breaks (100-150) Armour on Hit |
| Tyrant Blade | Two Hand Sword | 78 | 102 Str/73 Dex | 66–138 | — | 5% | 1.2 | 16 | 122.4 | Intimidate enemies in your Presence on kill |
| Balanced Longsword | Two Hand Sword | 79 | 104 Str/74 Dex | 92–124 | — | 5% | 1.2 | 16 | 129.6 | Grants Skill: Parry |

_Base pDPS = average base physical damage × attacks per second, before quality and modifiers._

<details><summary>Hidden / special bases (11)</summary>

| Name | Type | Level | Requires | Physical | Elemental/Chaos | Crit | APS | Range | Base pDPS | Implicit |
|---|---|---|---|---|---|---|---|---|---|---|
| Energy Blade One Handed | One Hand Sword | 1 | — | — | — | 7% | 1.7 | 13 | 0.0 | — |
| Temporal Blade | One Hand Sword | 76 | — | 47–78 | — | 7% | 1.4 | 13 | 87.5 | (8-12)% increased Skill Speed |
| Energy Blade Two Handed | Two Hand Sword | 1 | — | — | — | 7% | 1.6 | 16 | 0.0 | — |
| Keyblade | Two Hand Sword | 1 | — | 1–1 | — | 5% | 1.2 | 16 | 1.2 | — |
| Covetous Blade | Two Hand Sword | 65 | 84 Str/59 Dex | 62–104 | — | 5% | 1.25 | 16 | 103.8 | Leeches (15-20)% of Physical Damage as Life |
| Cursed Blade | Two Hand Sword | 65 | 79 Str/57 Dex | 62–104 | — | 5% | 1.25 | 16 | 103.8 | (10-20)% increased Parried Debuff Magnitude |
| Runemastered Vampiric Longsword | Two Hand Sword | 65 | 94 Str/52 Dex | — | 91–152 Cold | 7.5% | 1.25 | 16 | 0.0 | Leeches (8-12)% of Physical Damage as Life |
| Runemastered Vampiric Longsword | Two Hand Sword | 65 | 94 Str/52 Dex | 45–75 | — | 5% | 1.25 | 16 | 75.0 | Leeches (8-12)% of Physical Damage as Life / Cold Damage also Contributes to Bleeding Magnitude / Fangs of Agnar inflicts Bleeding |
| Runemastered Vampiric Longsword | Two Hand Sword | 65 | 94 Str/52 Dex | 55–92 | — | 5% | 1.25 | 16 | 91.9 | Leeches (8-12)% of Physical Damage as Life / Your Sand Disks deal (25-35)% more Damage against Frozen enemies |
| Runemastered Vampiric Longsword | Two Hand Sword | 65 | 94 Str/52 Dex | 28–47 | — | 5% | 1.45 | 16 | 54.4 | Leeches (8-12)% of Physical Damage as Life |
| Primordial Blade | Two Hand Sword | 90 | 84 Str/84 Dex | 64–119 | — | 7% | 1.25 | 16 | 114.4 | Bejewelled |

</details>

## Skill gems that require this weapon (35)

Matched on the `weaponRequirements` field in `Gems.lua`. Gems with generic requirements ("Any Martial Weapon" etc.) are not listed. See [Gems](../../gems/README.md).

| Gem | Type | Weapon requirement | Tags |
|---|---|---|---|
| Arctic Cyclone | Attack | Two Hand Sword | Sword, Melee, Strike, AoE, Sustained, Duration, Channelling, Wind |
| Blade Conduit | Attack | One Hand Sword, Two Hand Sword | Sword, AoE, Lightning, Duration, Nova |
| Blade Plunge | Attack | Two Hand Sword | Sword, Trigger, Melee, AoE, Sustained, Physical, Duration, Channelling |
| Bloodied Blade | Attack | One Hand Sword, Two Hand Sword | Sword, Melee, Strike, AoE, Physical, Channelling |
| Charged Slash | Attack | One Hand Sword, Two Hand Sword | Sword, Melee, Strike, Projectile, AoE, Lightning |
| Cyclone | Attack | Dual Swords, Two Hand Sword | Sword, Melee, Strike, AoE, Sustained, Duration, Channelling, Wind |
| Earthrend | Attack | One Hand Sword, Two Hand Sword | Sword, Trigger, Melee, AoE, Sustained, Duration |
| Echoing Strikes | Spell | One Hand Sword, Two Hand Sword | Buff, Sword, Conditional |
| Engage | Attack | One Hand Sword, Two Hand Sword | Sword, Melee, Strike, AoE, Payoff |
| Eviscerate | Attack | One Hand Sword, Two Hand Sword | Sword, Melee, Strike, AoE, Physical, Conditional |
| Fangs of Agnar | Attack | Two Hand Sword | Sword, Melee, Slam, AoE, Cold, Duration |
| Gladiator's Prowess | Attack | Dual Swords | Sword, Melee, Strike, AoE, Sustained, Physical, Duration, Channelling |
| Haemorrhage | Attack | One Hand Sword, Two Hand Sword | Sword, Melee, Strike, AoE, Physical, Payoff |
| Infernal Step | Attack | Two Hand Sword | Sword, Melee, Strike, AoE, Fire |
| Parry | Blocking | One Hand Sword, Two Hand Sword | Attack, Sword, Melee, AoE, Physical, Duration, Channelling |
| Parry | Blocking | One Hand Sword, Two Hand Sword | Attack, Sword, Melee, AoE, Physical, Duration, Channelling |
| Perfect Draw | Attack | One Hand Sword, Two Hand Sword | Sword, Melee, AoE, Chaos, Channelling, Travel |
| Perforate | Attack | One Hand Sword, Two Hand Sword | Sword, Melee, Strike, AoE, Sustained, Physical, Duration |
| Rain of Steel | Attack | One Hand Sword, Two Hand Sword | Sword, Trigger, Melee, Projectile, AoE, Sustained, Duration, Conditional |
| Reflection | Spell | One Hand Sword, Two Hand Sword | Sword |
| Rending Dash | Attack | One Hand Sword, Two Hand Sword | Sword, Melee, AoE, Physical, Travel, Payoff |
| Sand Scour | Attack | One Hand Sword, Two Hand Sword | Sword, Melee, Strike, AoE, Sustained, Duration, Channelling |
| Sandblast | Attack | One Hand Sword, Two Hand Sword | Sword, Melee, Strike, AoE, Sustained, Physical, Duration, Conditional |
| Seething Metal | Attack | One Hand Sword, Two Hand Sword | Buff, Sword, Persistent, Trigger, Projectile, AoE, Duration |
| Shock and Awe | Spell | One Hand Sword, Two Hand Sword | Attack, Buff, Sword, Projectile, Lightning, Duration, Conditional |
| Siege of Sands | Attack | One Hand Sword, Two Hand Sword | Sword, Melee, AoE, Channelling, Staged |
| Siege of Time | Spell | One Hand Sword, Two Hand Sword | Attack, Sword, Trigger, Melee, AoE, Duration, Channelling, Staged |
| Skewer | Attack | One Hand Sword, Two Hand Sword | Sword, Melee, Strike, Physical, Travel |
| Slicing Winds | Spell | One Hand Sword, Two Hand Sword | Attack, Buff, Sword, AoE, Physical, Duration, Conditional |
| Sword Slash | Attack | One Hand Sword | Sword, Melee, Strike, AoE, Sustained, Duration |
| Sword Slash | Attack | One Hand Sword | Sword, Melee, Strike, AoE, Sustained, Duration |
| Sword Slash | Attack | One Hand Sword, Two Hand Sword | Sword, Melee, Strike, AoE, Sustained, Duration |
| Sword Slash | Attack | Two Hand Sword | Sword, Melee, Strike, AoE, Sustained, Duration |
| Tear Through Reality | Attack | One Hand Sword, Two Hand Sword | Sword, Melee, AoE, Fire, Chaos, Duration |
| Worldcutter | Attack | Two Hand Sword | Sword, Melee, Strike, AoE, Duration, Channelling, Staged |

## Craftable affixes (28 groups)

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
| Suffix | AdditionalFrenzyChargeChance | 1 | 50–50 | (30-50)% chance when you gain a Frenzy Charge to gain an additional Frenzy Charge |
| Suffix | ArmourBreak | 2 | 55–70 | Break (76-100)% increased Armour |
| Suffix | DamagingAilmentEffect | 2 | 55–70 | (31-45)% increased Magnitude of Damaging Ailments you inflict |
| Suffix | Dexterity | 8 | 1–74 | +(31-33) to Dexterity |
| Suffix | GlobalIncreaseMeleeSkillGemLevel | 4 | 18–81 | +4 to Level of all Melee Skills |
| Suffix | GlobalIncreaseMeleeSkillGemLevelWeapon | 4 | 18–81 | +5 to Level of all Melee Skills |
| Suffix | GloryOnKill | 2 | 45–75 | Generate 2 Glory when you kill an enemy |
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
| Suffix | MaximumRage | 4 | 55–75 | +(13-18) to Maximum Rage |
| Suffix | Strength | 8 | 1–74 | +(31-33) to Strength |

## Uniques (0)

_No uniques are currently defined in this category's uniques file._
