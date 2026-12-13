# Fishing Rods

[← Back to index](../../README.md)


**Data file:** [`src/Data/Bases/fishing.lua`](../../../src/Data/Bases/fishing.lua)  
**Uniques file:** [`src/Data/Uniques/fishing.lua`](../../../src/Data/Uniques/fishing.lua)  
**Export source:** [`src/Export/Bases/fishing.txt`](../../../src/Export/Bases/fishing.txt)

## Summary

- **1** base types (1 normal, 0 hidden/special such as unique-only, Runeforged or Demigod bases).
- **0** uniques defined.
- Item types: `Fishing Rod` ×1

## How PoB handles it

One fishing rod base exists. It is two-handed with the `Fishing` ModFlag.

Weapon type info from `data.weaponTypeInfo` in [Data.lua](../../../src/Modules/Data.lua):

| Type | One-handed | Melee | ModFlag |
|---|---|---|---|
| Fishing Rod | No | Yes | Fishing |

## Base types

| Name | Type | Level | Requires | Physical | Elemental/Chaos | Crit | APS | Range | Base pDPS | Implicit |
|---|---|---|---|---|---|---|---|---|---|---|
| Fishing Rod | Fishing Rod | 1 | — | 9–17 | — | 5% | 1.2 | 13 | 15.6 | — |

_Base pDPS = average base physical damage × attacks per second, before quality and modifiers._

## Craftable affixes (7 groups)

Computed from `ModItem.lua`: a mod is listed if, for at least one normal base in this category, the first `weightKey` matching the base's tags has a weight above 0 (the same rule the game uses). Essence-only or zero-weight mods are excluded.

| Type | Group | Tiers | Level | Highest tier text |
|---|---|---|---|---|
| Prefix | FishingLineStrength | 1 | 1–1 | (20-40)% increased Fishing Line Strength |
| Prefix | FishingLureType | 1 | 1–1 | Rhoa Feather Lure |
| Prefix | FishingPoolConsumption | 1 | 1–1 | (15-30)% reduced Fishing Pool Consumption |
| Suffix | FishingCastDistance | 1 | 1–1 | (30-50)% increased Fishing Range |
| Suffix | FishingHookType | 1 | 1–1 | Karui Stone Hook |
| Suffix | FishingQuantity | 1 | 1–1 | (15-20)% increased Quantity of Fish Caught |
| Suffix | FishingRarity | 1 | 1–1 | (25-40)% increased Rarity of Fish Caught |

## Uniques (0)

_No uniques are currently defined in this category's uniques file._
