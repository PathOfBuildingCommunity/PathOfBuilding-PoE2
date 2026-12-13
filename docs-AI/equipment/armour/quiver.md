# Quivers

[← Back to index](../../README.md)


**Data file:** [`src/Data/Bases/quiver.lua`](../../../src/Data/Bases/quiver.lua)  
**Uniques file:** [`src/Data/Uniques/quiver.lua`](../../../src/Data/Uniques/quiver.lua)  
**Export source:** [`src/Export/Bases/quiver.txt`](../../../src/Export/Bases/quiver.txt)

## Summary

- **11** base types (11 normal, 0 hidden/special such as unique-only, Runeforged or Demigod bases).
- **8** uniques defined.
- Item types: `Quiver` ×11

## How PoB handles it

Quivers are off-hand items for bow users. They have implicits but no defences.

## Base types

| Name | Sub-type | Level | Requires | Armour | Evasion | ES | Block % | Move pen. | Implicit |
|---|---|---|---|---|---|---|---|---|---|
| Broadhead Quiver | Quiver | 1 | — | Adds 1 to 3 Physical Damage to Attacks |
| Fire Quiver | Quiver | 8 | — | Adds 3 to 5 Fire damage to Attacks |
| Sacral Quiver | Quiver | 16 | — | Gain (2-3) Life per Enemy Hit with Attacks |
| Two-Point Quiver | Quiver | 24 | — | (20-30)% increased Accuracy Rating |
| Blunt Quiver | Quiver | 32 | — | (25-40)% increased Stun Buildup |
| Toxic Quiver | Quiver | 39 | — | (15-25)% increased Magnitude of Poison you inflict |
| Serrated Quiver | Quiver | 44 | — | Attacks have (15-20)% chance to Maim on Hit |
| Primed Quiver | Quiver | 51 | — | (7-10)% increased Attack Speed |
| Penetrating Quiver | Quiver | 55 | — | +100% Surpassing chance to Pierce a target |
| Volant Quiver | Quiver | 60 | — | (20-30)% increased Arrow Speed |
| Visceral Quiver | Quiver | 64 | — | (20-30)% increased Critical Hit Chance for Attacks |

## Craftable affixes (16 groups)

Computed from `ModItem.lua`: a mod is listed if, for at least one normal base in this category, the first `weightKey` matching the base's tags has a weight above 0 (the same rule the game uses). Essence-only or zero-weight mods are excluded.

| Type | Group | Tiers | Level | Highest tier text |
|---|---|---|---|---|
| Prefix | ColdDamage | 8 | 1–65 | Adds (16-20) to (25-31) Cold damage to Attacks |
| Prefix | DamageWithBowSkills | 6 | 1–81 | (41-45)% increased Damage with Bow Skills |
| Prefix | FireDamage | 8 | 1–65 | Adds (20-24) to (33-36) Fire damage to Attacks |
| Prefix | IncreasedAccuracy | 9 | 1–76 | +(451-550) to Accuracy Rating |
| Prefix | LightningDamage | 8 | 1–65 | Adds (1-3) to (48-59) Lightning damage to Attacks |
| Prefix | PhysicalDamage | 9 | 1–75 | Adds (12-19) to (22-32) Physical Damage to Attacks |
| Prefix | ProjectileSpeed | 5 | 14–82 | (36-40)% increased Projectile Speed |
| Suffix | AdditionalArrowChanceCanExceed100% | 2 | 46–80 | Bow Attacks have +(41-60)% Surpassing chance to fire an additional Projectile |
| Suffix | AttackCriticalStrikeChance | 6 | 5–72 | (35-38)% increased Critical Hit Chance for Attacks |
| Suffix | AttackCriticalStrikeMultiplier | 6 | 8–74 | (35-39)% increased Critical Damage Bonus for Attack Damage |
| Suffix | ChanceToPierce | 5 | 11–77 | +(24-26)% Surpassing chance to Pierce a target |
| Suffix | Dexterity | 8 | 1–74 | +(31-33) to Dexterity |
| Suffix | GlobalIncreaseProjectileSkillGemLevel | 1 | 5–5 | +1 to Level of all Projectile Skills |
| Suffix | IncreasedAttackSpeed | 4 | 1–60 | (14-16)% increased Attack Speed |
| Suffix | LifeGainedFromEnemyDeath | 6 | 1–55 | Gain (41-53) Life per enemy killed |
| Suffix | ManaGainedFromEnemyDeath | 6 | 1–56 | Gain (21-27) Mana per enemy killed |

## Uniques (8)

| Unique | Base | Source | League |
|---|---|---|---|
| Asphyxia's Wrath | Broadhead Quiver | — | — |
| Beyond Reach | Visceral Quiver | Drops from Xesht, We That Are One in Twisted Domain | — |
| Blackgleam | Fire Quiver | — | — |
| Cadiro's Gambit | Primed Quiver | — | Dawn of the Hunt |
| Drillneck | Penetrating Quiver | Drops from Atziri's Vault in Vaal Temple | Fate of the Vaal |
| Murkshaft | Toxic Quiver | — | Dawn of the Hunt |
| Rearguard | Blunt Quiver | — | Dawn of the Hunt |
| The Lethal Draw | Sacral Quiver | — | Dawn of the Hunt |
