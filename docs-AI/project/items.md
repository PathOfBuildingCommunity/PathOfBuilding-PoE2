# Items (code)

[← Back to index](../README.md) · Data pages: [Equipment](../equipment/README.md)

## The Item class

[`Classes/Item.lua`](../../src/Classes/Item.lua) (~3,100 lines) is both the parser and the model for every item.

| Method | Role |
|---|---|
| `Item(raw, rarity, highQuality)` | Constructor; calls `ParseRaw` when text is given |
| `ParseRaw(raw, …)` | Parses item text (copied from the game, from the uniques DB, or from the build XML) |
| `ResolveBaseCandidate(...)` | Picks the right base when several share a display name (uses saved base ID, level requirement, attribute requirement, weapon stats) |
| `SetBase(base)` | Binds the item to a base from `data.itemBases` |
| `BuildRaw()` / `BuildAndParseRaw()` | Serialises the item back to text |
| `UpdateRunes()` | Applies socketed runes / soul cores / idols from `data.itemMods.Runes` |
| `Craft()` | Rebuilds affixes for items crafted in the UI (rare crafting) |
| `BuildModList()` | Parses all mod lines into mods; computes local weapon/armour stats |
| `BuildModListForSlotNum(…)` | Per-slot mod list (needed for weapon sets and slot-dependent mods) |
| `GetPrimarySlot()` | Default slot for the item's type |
| variant helpers | `HasVariantGroups`, `GetVariantGroupOptions`, `NormaliseVariantSelections` — uniques with several versions |

## Item text format

PoB stores items as text, the same way the game copies them, with extra directives:

```
Rarity: UNIQUE
Atziri's Splendour
Sacrificial Regalia
Variant: Armour
Variant: Evasion
Selected Variant: 1
Sockets: S S S S
Implicits: 1
+1 to Level of all Corrupted Skill Gems
{variant:1}(200-300)% increased Armour
+(10-20)% to all Elemental Resistances
```

- `{variant:1,2}` — line exists only for listed variants; `{group:N}` — independent variant groups
- `{tags:…}`, `{range:0.5}` — tags and roll position for ranged values `(min-max)`
- `{crafted}`, `{fractured}`, `{enchant}`, `{rune}`, `{desecrated}` — mod origin
- `Source:`, `League:`, `Has Alt Variant:` — DB metadata

## Rarities

`NORMAL`, `MAGIC`, `RARE`, `UNIQUE`, `RELIC` (colours in `colorCodes`, `Data/Global.lua`).

## Local vs global stats

Lines like `Adds 10 to 20 Physical Damage` on a weapon, or `+50 to Armour` on armour, are **local**: `BuildModList` folds them into the item's own `weaponData` / `armourData` (via `GetArmourDataValue`) instead of the player's mod DB. The calc engine then reads `actor.weaponData1/2` (`addWeaponBaseStats` in CalcPerform).

## Slots

From [`Data/InventorySlots.lua`](../../src/Data/InventorySlots.lua):

| Slot | Notes |
|---|---|
| Weapon 1 / Weapon 2 | Weapon set 1 |
| Weapon 1 Swap / Weapon 2 Swap | Weapon set 2 (PoE2 weapon swap) |
| Weapon 1 Set 3 / Weapon 2 Set 3 | Extra set |
| Helmet, Body Armour, Gloves, Boots, Belt, Amulet | |
| Ring 1, Ring 2, Ring 3 | Ring 3 for special effects |
| Flask 1, Flask 2 | Life/mana flasks |
| Charm 1–3 | Charms (count depends on belt) |
| Trinket | Prospero's Coin |

Passive skills can be assigned to a weapon set (`weaponSet` attribute), so items and passives are evaluated per set.

## Sockets & socketables

PoE2 items have rune sockets (`socketLimit` on the base; some bases add `+1 to maximum Sockets`). Socketables are **Runes**, **Soul Cores**, **Idols**, **Abyssal Eyes** and **Congealed Mist**; each has a different effect per slot category (weapon / caster / armour / helmet / …). See [Runes, Soul Cores & Idols](../mods/runes-and-soul-cores.md).

## Affix spawning

`Item:GetModSpawnWeight(mod, includeTags, excludeTags)` implements the game's rule: walk `mod.weightKey` in order; the first key present in the base's `tags` gives the weight. This drives the crafting UI and the per-category affix tables in this documentation.

## Uniques DB & rare templates

- Uniques: `src/Data/Uniques/*.lua` (see [Uniques](../uniques/README.md))
- Rare templates for the "Craft item" list: [`Data/Rares.lua`](../../src/Data/Rares.lua) (e.g. *Runeforged Imperial Greathelm* with fixed prefixes)
- Runeforging (Verisium) crafts: [`Data/VerisiumCrafts.lua`](../../src/Data/VerisiumCrafts.lua)
- Renamed bases for 1.0 migration: [`Data/RenamedBases_1_0.lua`](../../src/Data/RenamedBases_1_0.lua)
