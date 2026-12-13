# Rings

[← Back to index](../../README.md)


**Data file:** [`src/Data/Bases/ring.lua`](../../../src/Data/Bases/ring.lua)  
**Uniques file:** [`src/Data/Uniques/ring.lua`](../../../src/Data/Uniques/ring.lua)  
**Export source:** [`src/Export/Bases/ring.txt`](../../../src/Export/Bases/ring.txt)

## Summary

- **29** base types (29 normal, 0 hidden/special such as unique-only, Runeforged or Demigod bases).
- **38** uniques defined.
- Item types: `Ring` ×29

## How PoB handles it

Rings have implicits only. The build file supports a third ring slot (`Ring 3`) for special cases.

## Base types

| Name | Type | Level | Requires | Implicit |
|---|---|---|---|---|
| Abyssal Signet | Ring | 1 | — | Inflict Abyssal Wasting on Hit |
| Dusk Ring | Ring | 1 | — | +1 Prefix Modifier allowed / -1 Suffix Modifier allowed |
| Gloam Ring | Ring | 1 | — | -1 Prefix Modifier allowed / +1 Suffix Modifier allowed |
| Iron Ring | Ring | 1 | — | Adds 1 to 4 Physical Damage to Attacks |
| Lazuli Ring | Ring | 1 | — | +(20-30) to maximum Mana |
| Penumbra Ring | Ring | 1 | — | +2 Prefix Modifiers allowed / -2 Suffix Modifiers allowed |
| Ring | Ring | 1 | — | — |
| Tenebrous Ring | Ring | 1 | — | -2 Prefix Modifiers allowed / +2 Suffix Modifiers allowed |
| Two-Stone Ring | Ring | 1 | — | +(12-16)% to Fire and Cold Resistances |
| Two-Stone Ring | Ring | 1 | — | +(12-16)% to Fire and Lightning Resistances |
| Two-Stone Ring | Ring | 1 | — | +(12-16)% to Cold and Lightning Resistances |
| Ruby Ring | Ring | 8 | — | +(20-30)% to Fire Resistance |
| Golden Hoop | Ring | 12 | — | +(8-12) to all Attributes |
| Sapphire Ring | Ring | 12 | — | +(20-30)% to Cold Resistance |
| Topaz Ring | Ring | 16 | — | +(20-30)% to Lightning Resistance |
| Amethyst Ring | Ring | 20 | — | +(7-13)% to Chaos Resistance |
| Emerald Ring | Ring | 26 | — | +(120-160) to Accuracy Rating |
| Pearl Ring | Ring | 32 | — | (7-10)% increased Cast Speed |
| Prismatic Ring | Ring | 35 | — | +(7-10)% to all Elemental Resistances |
| Breach Ring | Ring | 40 | — | +20% to Maximum Quality |
| Gold Ring | Ring | 40 | — | (6-15)% increased Rarity of Items found |
| Grasping Ring | Ring | 40 | — | This item gains bonuses from Socketed Items as though it was Gloves |
| Kinetic Ring | Ring | 40 | — | Adds (6-9) to (11-15) Physical Damage to Attacks |
| Mnemonic Ring | Ring | 40 | — | (4-6)% increased maximum Mana |
| Refined Breach Ring | Ring | 40 | — | +25% to Maximum Quality |
| Vitalic Ring | Ring | 40 | — | (4-6)% increased maximum Life |
| Unset Ring | Ring | 44 | — | Grants 1 additional Skill Slot |
| Oneiric Ring | Ring | 47 | — | (11-23)% increased Chaos Damage |
| Biostatic Ring | Ring | 52 | — | +1% to all maximum Resistances |

## Craftable affixes (46 groups)

Computed from `ModItem.lua`: a mod is listed if, for at least one normal base in this category, the first `weightKey` matching the base's tags has a weight above 0 (the same rule the game uses). Essence-only or zero-weight mods are excluded.

| Type | Group | Tiers | Level | Highest tier text |
|---|---|---|---|---|
| Prefix | ArcaneSurgeEffect | 4 | 24–79 | (33-39)% increased effect of Arcane Surge on you |
| Prefix | ColdDamage | 9 | 1–75 | Adds (21-24) to (32-37) Cold damage to Attacks |
| Prefix | ColdDamagePercentage | 6 | 8–75 | (35-40)% increased Cold Damage |
| Prefix | CurseEffectiveness | 4 | 31–77 | (10-12)% increased Curse Magnitudes |
| Prefix | EvasionRating | 9 | 1–70 | +(203-233) to Evasion Rating |
| Prefix | FireDamage | 9 | 1–75 | Adds (25-29) to (37-45) Fire damage to Attacks |
| Prefix | FireDamagePercentage | 6 | 8–75 | (35-40)% increased Fire Damage |
| Prefix | IncreasedAccuracy | 8 | 1–67 | +(347-450) to Accuracy Rating |
| Prefix | IncreasedChaosDamage | 6 | 8–75 | (35-40)% increased Chaos Damage |
| Prefix | IncreasedLife | 8 | 1–54 | +(120-139) to maximum Life |
| Prefix | IncreasedMana | 12 | 1–75 | +(165-179) to maximum Mana |
| Prefix | ItemFoundRarityIncreasePrefix | 3 | 10–47 | (16-19)% increased Rarity of Items found |
| Prefix | LightningDamage | 9 | 1–75 | Adds (1-4) to (60-71) Lightning damage to Attacks |
| Prefix | LightningDamagePercentage | 6 | 8–75 | (35-40)% increased Lightning Damage |
| Prefix | MinionDamage | 8 | 13–82 | Minions deal (28-31)% increased Damage |
| Prefix | MinionLife | 6 | 18–75 | Minions have (27-30)% increased maximum Life |
| Prefix | PhysicalDamage | 9 | 1–75 | Adds (12-19) to (22-32) Physical Damage to Attacks |
| Prefix | SpellDamage | 8 | 9–82 | (35-39)% increased Spell Damage |
| Prefix | SpellManaCostEfficiency | 6 | 12–77 | (23-26)% increased Mana Cost Efficiency of Spells |
| Suffix | AllAttributes | 4 | 1–33 | +(11-13) to all Attributes |
| Suffix | AllResistances | 5 | 12–68 | +(15-16)% to all Elemental Resistances |
| Suffix | ChaosResistance | 6 | 16–81 | +(24-27)% to Chaos Resistance |
| Suffix | ColdResistance | 8 | 1–82 | +(41-45)% to Cold Resistance |
| Suffix | Dexterity | 8 | 1–74 | +(31-33) to Dexterity |
| Suffix | FireResistance | 8 | 1–82 | +(41-45)% to Fire Resistance |
| Suffix | GlobalIncreaseSpellSkillGemLevel | 1 | 45–45 | +1 to Level of all Spell Skills |
| Suffix | IncreasedCastSpeed | 5 | 1–60 | (19-20)% increased Cast Speed |
| Suffix | Intelligence | 8 | 1–74 | +(31-33) to Intelligence |
| Suffix | ItemFoundRarityIncrease | 3 | 3–40 | (15-18)% increased Rarity of Items found |
| Suffix | LifeGainedFromEnemyDeath | 6 | 1–55 | Gain (41-53) Life per enemy killed |
| Suffix | LifeLeechPermyriad | 2 | 21–38 | Leech (7-7.9)% of Physical Attack Damage as Life |
| Suffix | LifeRegeneration | 7 | 1–47 | (13.1-18) Life Regeneration per second |
| Suffix | LightRadiusAndManaRegeneration | 3 | 8–30 | (18-22)% increased Mana Regeneration Rate / 15% increased Light Radius |
| Suffix | LightningResistance | 8 | 1–82 | +(41-45)% to Lightning Resistance |
| Suffix | ManaGainedFromEnemyDeath | 6 | 1–56 | Gain (21-27) Mana per enemy killed |
| Suffix | ManaLeechPermyriad | 2 | 21–38 | Leech (6-6.9)% of Physical Attack Damage as Mana |
| Suffix | ManaRegeneration | 6 | 1–79 | (60-69)% increased Mana Regeneration Rate |
| Suffix | MinionAttackSpeedAndCastSpeed | 4 | 31–80 | Minions have (9-10)% increased Attack and Cast Speed |
| Suffix | MinionCriticalStrikeChanceIncrease | 6 | 18–81 | Minions have (45-52)% increased Critical Hit Chance |
| Suffix | MinionCriticalStrikeMultiplier | 6 | 17–80 | Minions have (31-35)% increased Critical Damage Bonus |
| Suffix | MinionElementalResistance | 6 | 22–73 | Minions have +(23-25)% to all Elemental Resistances |
| Suffix | RemnantPickupRadiusIncrease | 5 | 26–76 | Remnants can be collected from (44-51)% further away |
| Suffix | SpellAreaOfEffectPercent | 3 | 23–69 | Spell Skills have (12-14)% increased Area of Effect |
| Suffix | SpellCriticalStrikeChance | 6 | 18–81 | (22-25)% increased Critical Hit Chance for Spells |
| Suffix | SpellCriticalStrikeMultiplier | 6 | 17–80 | (26-29)% increased Critical Spell Damage Bonus |
| Suffix | Strength | 8 | 1–74 | +(31-33) to Strength |

## Uniques (38)

| Unique | Base | Source | League |
|---|---|---|---|
| Andvarius | Gold Ring | — | — |
| Berek's Grip | Two-Stone Ring | — | Runes of Aldur |
| Berek's Pass | Two-Stone Ring | — | Runes of Aldur |
| Berek's Respite | Two-Stone Ring | — | Runes of Aldur |
| Blackflame | Amethyst Ring | — | — |
| Blackheart | Iron Ring | — | — |
| Blistering Bond | Ruby Ring | — | — |
| Bursting Decay | Unset Ring | — | Dawn of the Hunt |
| Call of the Brotherhood | Topaz Ring | — | — |
| Cracklecreep | Ruby Ring | — | — |
| Death Rush | Emerald Ring | — | — |
| Doedre's Damning | Lazuli Ring | — | — |
| Dream Fragments | Sapphire Ring | — | — |
| Eshtera's Path | Ring | Drops from Zarokh, the Temporal | — |
| Evergrasping Ring | Pearl Ring | — | Dawn of the Hunt |
| Gifts from Above | Prismatic Ring | — | Dawn of the Hunt |
| Glowswarm | Lazuli Ring | — | — |
| Heartbound Loop | Pearl Ring | — | — |
| Icefang Orbit | Iron Ring | — | Dawn of the Hunt |
| Kalandra's Touch | Ring | — | — |
| Levinstone | Topaz Ring | — | — |
| Ming's Heart | Amethyst Ring | — | — |
| Original Sin | Amethyst Ring | — | — |
| Perandus Seal | Gold Ring | — | — |
| Polcirkeln | Sapphire Ring | — | — |
| Prized Pain | Iron Ring | — | Dawn of the Hunt |
| Safrin's Resolve | Ring | Drops from Zarokh, the Temporal | — |
| Seed of Cataclysm | Lazuli Ring | — | — |
| Snakepit | Pearl Ring | — | — |
| The Burrower | Topaz Ring | — | — |
| The Taming | Prismatic Ring | — | Runes of Aldur |
| Thief's Torment | Emerald Ring | — | — |
| Veilpiercer | Amethyst Ring | — | Runes of Aldur |
| Venopuncture | Iron Ring | — | Dawn of the Hunt |
| Ventor's Gamble | Gold Ring | — | — |
| Vigilant View | Emerald Ring | — | Dawn of the Hunt |
| Whisper of the Brotherhood | Sapphire Ring | — | — |
| Zaida's Longevity | Ring | Drops from Zarokh, the Temporal | — |
