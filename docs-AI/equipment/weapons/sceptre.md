# Sceptres

[← Back to index](../../README.md)


**Data file:** [`src/Data/Bases/sceptre.lua`](../../../src/Data/Bases/sceptre.lua)  
**Uniques file:** [`src/Data/Uniques/sceptre.lua`](../../../src/Data/Uniques/sceptre.lua)  
**Export source:** [`src/Export/Bases/sceptre.txt`](../../../src/Export/Bases/sceptre.txt)

## Summary

- **16** base types (15 normal, 1 hidden/special such as unique-only, Runeforged or Demigod bases).
- **9** uniques defined.
- Item types: `Sceptre` ×16

## How PoB handles it

Sceptres are one-handed caster items with no attack stats, so they never create `weaponData` and are absent from `weaponTypeInfo`. Each grants a persistent skill via its implicit (an aura such as Discipline, Malice, a Purity, or a Skeletal Warrior minion). `CalcSetup.lua` has special handling that links the **Lord of the Wilds** keystone, Talismans and non-unique Sceptres.

Skills granted by base implicits: **Level (1-20) Skeletal Warrior Minion** (7), **Level (1-20) Discipline** (1), **Level (1-20) Malice** (1), **Level (1-20) Purity of Fire** (1), **Level (1-20) Purity of Ice** (1), **Level (1-20) Purity of Lightning** (1), **Level (1-20) Heart of Ice** (1), **Level (1-20) Fulmination** (1), **Level (1-20) Transience** (1), **Level (1-20) Impurity** (1)

## Base types

| Name | Type | Level | Requires | Implicit |
|---|---|---|---|---|
| Rattling Sceptre | Sceptre | 1 | — | Grants Skill: Level (1-20) Skeletal Warrior Minion |
| Stoic Sceptre | Sceptre | 6 | 12 Int | Grants Skill: Level (1-20) Discipline |
| Lupine Sceptre | Sceptre | 12 | 24 Int | Grants Skill: Level (1-20) Skeletal Warrior Minion |
| Omen Sceptre | Sceptre | 16 | 12 Str/25 Int | Grants Skill: Level (1-20) Malice |
| Ochre Sceptre | Sceptre | 21 | 40 Int | Grants Skill: Level (1-20) Skeletal Warrior Minion |
| Shrine Sceptre | Sceptre | 26 | 17 Str/38 Int | Grants Skill: Level (1-20) Purity of Fire |
| Shrine Sceptre | Sceptre | 26 | 17 Str/38 Int | Grants Skill: Level (1-20) Purity of Ice |
| Shrine Sceptre | Sceptre | 26 | 17 Str/38 Int | Grants Skill: Level (1-20) Purity of Lightning |
| Devouring Sceptre | Sceptre | 33 | 60 Int | Grants Skill: Level (1-20) Skeletal Warrior Minion |
| Clasped Sceptre | Sceptre | 36 | 65 Int | Grants Skill: Level (1-20) Heart of Ice |
| Devotional Sceptre | Sceptre | 45 | 26 Str/63 Int | Grants Skill: Level (1-20) Skeletal Warrior Minion |
| Wrath Sceptre | Sceptre | 49 | 87 Int | Grants Skill: Level (1-20) Fulmination |
| Aromatic Sceptre | Sceptre | 54 | 96 Int | Grants Skill: Level (1-20) Skeletal Warrior Minion |
| Chronal Sceptre | Sceptre | 58 | 102 Int | Grants Skill: Level (1-20) Transience |
| Hallowed Sceptre | Sceptre | 61 | 108 Int | Grants Skill: Level (1-20) Skeletal Warrior Minion |

_Base pDPS = average base physical damage × attacks per second, before quality and modifiers._

<details><summary>Hidden / special bases (1)</summary>

| Name | Type | Level | Requires | Implicit |
|---|---|---|---|---|
| Shrine Sceptre | Sceptre | 26 | 17 Str/38 Int | Grants Skill: Level (1-20) Impurity |

</details>

## Craftable affixes (22 groups)

Computed from `ModItem.lua`: a mod is listed if, for at least one normal base in this category, the first `weightKey` matching the base's tags has a weight above 0 (the same rule the game uses). Essence-only or zero-weight mods are excluded.

| Type | Group | Tiers | Level | Highest tier text |
|---|---|---|---|---|
| Prefix | AlliesInPresenceAddedColdDamage | 9 | 1–75 | Allies in your Presence deal (21-24) to (32-37) added Attack Cold Damage |
| Prefix | AlliesInPresenceAddedFireDamage | 9 | 1–75 | Allies in your Presence deal (25-29) to (39-45) added Attack Fire Damage |
| Prefix | AlliesInPresenceAddedLightningDamage | 9 | 1–75 | Allies in your Presence deal (1-4) to (60-71) added Attack Lightning Damage |
| Prefix | AlliesInPresenceAddedPhysicalDamage | 9 | 1–75 | Allies in your Presence deal (12-19) to (22-32) added Attack Physical Damage |
| Prefix | AlliesInPresenceAllDamage | 8 | 1–82 | Allies in your Presence deal (105-119)% increased Damage |
| Prefix | GlobalIncreaseMinionSpellSkillGemLevelWeapon | 4 | 2–78 | +4 to Level of all Minion Skills |
| Prefix | IncreasedMana | 11 | 1–70 | +(150-164) to maximum Mana |
| Prefix | LocalIncreasedSpiritAndMana | 7 | 2–70 | (35-38)% increased Spirit / +(42-45) to maximum Mana |
| Prefix | LocalIncreasedSpiritPercent | 8 | 1–82 | (61-65)% increased Spirit |
| Suffix | AlliesInPresenceAllResistances | 6 | 12–80 | Allies in your Presence have +(17-18)% to all Elemental Resistances |
| Suffix | AlliesInPresenceCriticalStrikeChance | 6 | 11–76 | Allies in your Presence have (35-38)% increased Critical Hit Chance |
| Suffix | AlliesInPresenceCriticalStrikeMultiplier | 6 | 8–73 | Allies in your Presence have (35-39)% increased Critical Damage Bonus |
| Suffix | AlliesInPresenceIncreasedAttackSpeed | 4 | 5–55 | Allies in your Presence have (14-16)% increased Attack Speed |
| Suffix | AlliesInPresenceIncreasedCastSpeed | 4 | 6–56 | Allies in your Presence have (17-20)% increased Cast Speed |
| Suffix | AlliesInPresenceLifeRegeneration | 10 | 1–75 | Allies in your Presence Regenerate (29.1-33) Life per second |
| Suffix | Intelligence | 8 | 1–74 | +(31-33) to Intelligence |
| Suffix | LightRadiusAndManaRegeneration | 3 | 8–30 | (18-22)% increased Mana Regeneration Rate / 15% increased Light Radius |
| Suffix | LocalAttributeRequirements | 5 | 24–60 | 35% reduced Attribute Requirements |
| Suffix | ManaRegeneration | 6 | 1–79 | (60-69)% increased Mana Regeneration Rate |
| Suffix | MinionLife | 6 | 2–80 | Minions have (46-50)% increased maximum Life |
| Suffix | PresenceRadius | 4 | 23–72 | (66-80)% increased Presence Area of Effect |
| Suffix | Strength | 8 | 1–74 | +(31-33) to Strength |

## Uniques (9)

| Unique | Base | Source | League |
|---|---|---|---|
| Font of Power | Omen Sceptre | — | — |
| Guiding Palm | Shrine Sceptre | — | — |
| Guiding Palm of the Eye | Shrine Sceptre | — | Dawn of the Hunt |
| Guiding Palm of the Heart | Shrine Sceptre | — | Dawn of the Hunt |
| Guiding Palm of the Mind | Shrine Sceptre | — | Dawn of the Hunt |
| Palm of the Dreamer | Shrine Sceptre | — | Dawn of the Hunt |
| Sacred Flame | Shrine Sceptre | Drops from Arbiter of Ash in The Burning Monolith | — |
| Sylvan's Effigy | Stoic Sceptre | — | Runes of Aldur |
| The Dark Defiler | Rattling Sceptre | — | — |
