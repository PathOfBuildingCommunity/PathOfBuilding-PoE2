# Modifiers (data)

[← Back to index](../README.md) · Code: [Modifier System](../project/mod-system.md)

Loaded into `data.itemMods` by `Modules/Data.lua`:

| `data.itemMods` key | File | Entries | Page |
|---|---|---|---|
| `Item` | `ModItem.lua` | 2,672 | [Item affixes](item-affixes.md) (also per category on each [equipment](../equipment/README.md) page) |
| `Flask` | `ModFlask.lua` | 78 | [Flasks & Charms](../equipment/other/flask.md) |
| `Charm` | `ModCharm.lua` | 51 | [Flasks & Charms](../equipment/other/flask.md) |
| `Jewel` | `ModJewel.lua` | 398 | [Jewel mods](jewel-mods.md) |
| `Corruption` | `ModCorrupted.lua` | 127 | [Corruption implicits](corruption-implicits.md) |
| `Desecrated` | `ModVeiled.lua` | 443 | [Desecrated mods](desecrated-mods.md) |
| `Runes` | `ModRunes.lua` | 318 socketables | [Runes, Soul Cores & Idols](runes-and-soul-cores.md) |
| `Prospero's Coin` | `ModAssassinCoin.lua` | 319 | [Prospero's Coin](../equipment/other/coin.md) |
| `IncursionLimb` | `ModIncursionLimb.lua` | 0 | — |
| `Exclusive` | `ModItemExclusive.lua` | 6,427 | Unique-item mods; used by `Uniques/Special/Generated.lua` |

Other mod data:

| File | Purpose |
|---|---|
| `ModCache.lua` (1.7 MB) | Cached `parseMod` results for every known line |
| `ModScalability.lua` | Per stat-text template, whether the value can be scaled (`isScalable`) by effect multipliers |
| `ModMap.lua` | Map/waystone mods for the enemy config |
| `Essence.lua` | Essence → guaranteed mod per item class |
| `TradeSiteStats.lua`, `QueryMods.lua` | Mapping to trade site stat IDs |
| `StatDescriptions/` | Game stat description files (stat ID → text) |

## Affix entry

```lua
["Strength1"] = { type = "Suffix", affix = "of the Brute", "+(5-8) to Strength",
    statOrder = { 1157 }, level = 1, group = "Strength",
    weightKey = { "ring", "amulet", "belt", "str_armour", …, "default" },
    weightVal = { 1, 1, 1, 1, …, 0 },
    modTags = { "attribute" }, tradeHashes = { … } },
```

- **level** — minimum item level for this tier
- **group** — only one mod per group can be on an item; tiers of the same stat share a group
- **weightKey/weightVal** — the first key that matches a base tag decides the spawn weight; `default = 0` at the end blocks all other bases
