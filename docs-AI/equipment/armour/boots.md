# Boots

[← Back to index](../../README.md)


**Data file:** [`src/Data/Bases/boots.lua`](../../../src/Data/Bases/boots.lua)  
**Uniques file:** [`src/Data/Uniques/boots.lua`](../../../src/Data/Uniques/boots.lua)  
**Export source:** [`src/Export/Bases/boots.txt`](../../../src/Export/Bases/boots.txt)

## Summary

- **193** base types (166 normal, 27 hidden/special such as unique-only, Runeforged or Demigod bases).
- **25** uniques defined.
- Item types: `Boots` / `Evasion` ×36, `Boots` / `Armour` ×35, `Boots` / `Energy Shield` ×35, `Boots` / `Armour/Evasion` ×28, `Boots` / `Armour/Energy Shield` ×27, `Boots` / `Evasion/Energy Shield` ×27, `Boots` / `Armour/Evasion/Energy Shield` ×3, `Boots` ×2
- Base families (region tags): karui ×24, ezomyte ×18, maraketh ×18, vaal ×12, oriath ×6, thebeast ×6

## How PoB handles it

Boots follow the armour/evasion/ES sub-type split. Movement speed affixes live on boots.

## Base types

| Name | Sub-type | Level | Requires | Armour | Evasion | ES | Block % | Move pen. | Implicit |
|---|---|---|---|---|---|---|---|---|---|
| Golden Greaves | Boots | 1 | — | — | — | — | — | — | — |
| Golden Caligae | Boots | 12 | — | — | — | — | — | — | +(8-16)% to all Elemental Resistances |
| Rough Greaves | Armour | 1 | — | 22 | — | — | — | — | — |
| Runeforged Rough Greaves | Armour | 1 | — | 22 | — | — | — | — | — |
| Iron Greaves | Armour | 11 | 17 Str | 57 | — | — | — | — | — |
| Runeforged Iron Greaves | Armour | 11 | 17 Str | 57 | — | — | — | — | — |
| Bronze Greaves | Armour | 16 | 23 Str | 74 | — | — | — | — | — |
| Runeforged Bronze Greaves | Armour | 16 | 23 Str | 74 | — | — | — | — | — |
| Runeforged Trimmed Greaves | Armour | 27 | 38 Str | 112 | — | — | — | — | — |
| Trimmed Greaves | Armour | 27 | 38 Str | 112 | — | — | — | — | — |
| Runeforged Stone Greaves | Armour | 33 | 45 Str | 133 | — | — | — | — | — |
| Stone Greaves | Armour | 33 | 45 Str | 133 | — | — | — | — | — |
| Plated Greaves | Armour | 45 | 60 Str | 174 | — | — | — | — | — |
| Reefsteel Greaves | Armour | 45 | 60 Str | 174 | — | — | — | — | — |
| Runeforged Reefsteel Greaves | Armour | 45 | 60 Str | 174 | — | — | — | — | — |
| Lionheart Greaves | Armour | 51 | 68 Str | 195 | — | — | — | — | — |
| Elegant Greaves | Armour | 54 | 72 Str | 206 | — | — | — | — | — |
| Monument Greaves | Armour | 54 | 72 Str | 206 | — | — | — | — | — |
| Runeforged Elegant Greaves | Armour | 54 | 72 Str | 189 | — | — | — | — | — |
| Runeforged Monument Greaves | Armour | 54 | 72 Str | 206 | — | — | — | — | — |
| Carved Greaves | Armour | 59 | 78 Str | 223 | — | — | — | — | — |
| Runeforged Carved Greaves | Armour | 59 | 78 Str | 178 | — | — | — | — | — |
| Runeforged Totemic Greaves | Armour | 61 | 81 Str | 207 | — | — | — | — | — |
| Totemic Greaves | Armour | 61 | 81 Str | 230 | — | — | — | — | — |
| Bulwark Greaves | Armour | 65 | 86 Str | 244 | — | — | — | — | — |
| Runeforged Bulwark Greaves | Armour | 65 | 86 Str | 229 | — | — | — | — | — |
| Ornate Greaves | Armour | 70 | 93 Str | 256 | — | — | — | — | — |
| Runeforged Ornate Greaves | Armour | 70 | 93 Str | 161 | — | — | — | — | — |
| Runeforged Vaal Greaves | Armour | 75 | 101 Str | 253 | — | — | — | — | — |
| Vaal Greaves | Armour | 75 | 101 Str | 268 | — | — | — | — | — |
| Runeforged Tasalian Greaves | Armour | 80 | 108 Str | 127 | — | — | — | — | — |
| Tasalian Greaves | Armour | 80 | 108 Str | 280 | — | — | — | — | — |
| Padded Leggings | Armour/Energy Shield | 5 | 7 Str/7 Int | 20 | — | 10 | — | — | — |
| Runeforged Padded Leggings | Armour/Energy Shield | 5 | 7 Str/7 Int | 20 | — | 10 | — | — | — |
| Runeforged Secured Leggings | Armour/Energy Shield | 16 | 14 Str/14 Int | 41 | — | 15 | — | — | — |
| Secured Leggings | Armour/Energy Shield | 16 | 14 Str/14 Int | 41 | — | 15 | — | — | — |
| Pelt Leggings | Armour/Energy Shield | 33 | 26 Str/26 Int | 73 | — | 22 | — | — | — |
| Runeforged Pelt Leggings | Armour/Energy Shield | 33 | 26 Str/26 Int | 73 | — | 22 | — | — | — |
| Adherent Leggings | Armour/Energy Shield | 45 | 34 Str/34 Int | 96 | — | 28 | — | — | — |
| Runeforged Weaver Leggings | Armour/Energy Shield | 45 | 34 Str/34 Int | 96 | — | 28 | — | — | — |
| Weaver Leggings | Armour/Energy Shield | 45 | 34 Str/34 Int | 96 | — | 28 | — | — | — |
| Bound Leggings | Armour/Energy Shield | 51 | 38 Str/38 Int | 107 | — | 31 | — | — | — |
| Gilt Leggings | Armour/Energy Shield | 54 | 40 Str/40 Int | 113 | — | 32 | — | — | — |
| Runeforged Gilt Leggings | Armour/Energy Shield | 54 | 40 Str/40 Int | 113 | — | 32 | — | — | — |
| Runeforged Shamanistic Leggings | Armour/Energy Shield | 59 | 44 Str/44 Int | 113 | — | 32 | — | — | — |
| Shamanistic Leggings | Armour/Energy Shield | 59 | 44 Str/44 Int | 123 | — | 34 | — | — | — |
| Pious Leggings | Armour/Energy Shield | 61 | 45 Str/45 Int | 126 | — | 35 | — | — | — |
| Runeforged Pious Leggings | Armour/Energy Shield | 61 | 45 Str/45 Int | 114 | — | 32 | — | — | — |
| Faithful Leggings | Armour/Energy Shield | 65 | 47 Str/47 Int | 134 | — | 37 | — | — | — |
| Runeforged Faithful Leggings | Armour/Energy Shield | 65 | 47 Str/47 Int | 126 | — | 35 | — | — | — |
| Apostle Leggings | Armour/Energy Shield | 70 | 51 Str/51 Int | 134 | — | 37 | — | — | — |
| Runeforged Apostle Leggings | Armour/Energy Shield | 70 | 51 Str/51 Int | 88 | — | 25 | — | — | — |
| Runeforged Warlock Leggings | Armour/Energy Shield | 75 | 56 Str/56 Int | 139 | — | 39 | — | — | — |
| Warlock Leggings | Armour/Energy Shield | 75 | 56 Str/56 Int | 134 | — | 37 | — | — | — |
| Cryptic Leggings | Armour/Energy Shield | 80 | 59 Str/59 Int | 134 | — | 37 | — | — | — |
| Runeforged Cryptic Leggings | Armour/Energy Shield | 80 | 59 Str/59 Int | 59 | — | 16 | — | — | — |
| Mail Sabatons | Armour/Evasion | 6 | 7 Str/7 Dex | 22 | 17 | — | — | — | — |
| Runeforged Mail Sabatons | Armour/Evasion | 6 | 7 Str/7 Dex | 22 | 17 | — | — | — | — |
| Braced Sabatons | Armour/Evasion | 16 | 14 Str/14 Dex | 41 | 35 | — | — | — | — |
| Runeforged Braced Sabatons | Armour/Evasion | 16 | 14 Str/14 Dex | 41 | 35 | — | — | — | — |
| Runeforged Stacked Sabatons | Armour/Evasion | 33 | 26 Str/26 Dex | 73 | 65 | — | — | — | — |
| Stacked Sabatons | Armour/Evasion | 33 | 26 Str/26 Dex | 73 | 65 | — | — | — | — |
| Covered Sabatons | Armour/Evasion | 45 | 34 Str/34 Dex | 96 | 86 | — | — | — | — |
| Runeforged Covered Sabatons | Armour/Evasion | 45 | 34 Str/34 Dex | 96 | 86 | — | — | — | — |
| Soldiering Sabatons | Armour/Evasion | 45 | 34 Str/34 Dex | 96 | 86 | — | — | — | — |
| Goldwork Sabatons | Armour/Evasion | 51 | 38 Str/38 Dex | 107 | 97 | — | — | — | — |
| Flexile Sabatons | Armour/Evasion | 54 | 40 Str/40 Dex | 113 | 102 | — | — | — | — |
| Runeforged Flexile Sabatons | Armour/Evasion | 54 | 40 Str/40 Dex | 113 | 102 | — | — | — | — |
| Bastion Sabatons | Armour/Evasion | 59 | 44 Str/44 Dex | 123 | 111 | — | — | — | — |
| Runeforged Bastion Sabatons | Armour/Evasion | 59 | 44 Str/44 Dex | 118 | 107 | — | — | — | — |
| Bold Sabatons | Armour/Evasion | 61 | 45 Str/45 Dex | 126 | 115 | — | — | — | — |
| Runeforged Bold Sabatons | Armour/Evasion | 61 | 45 Str/45 Dex | 114 | 103 | — | — | — | — |
| Runeforged Veteran Sabatons | Armour/Evasion | 65 | 47 Str/47 Dex | 133 | 121 | — | — | — | — |
| Veteran Sabatons | Armour/Evasion | 65 | 47 Str/47 Dex | 134 | 122 | — | — | — | — |
| Noble Sabatons | Armour/Evasion | 70 | 51 Str/51 Dex | 141 | 128 | — | — | — | — |
| Runeforged Noble Sabatons | Armour/Evasion | 70 | 51 Str/51 Dex | 95 | 87 | — | — | — | — |
| Fortress Sabatons | Armour/Evasion | 75 | 56 Str/56 Dex | 147 | 134 | — | — | — | — |
| Runeforged Fortress Sabatons | Armour/Evasion | 75 | 56 Str/56 Dex | 129 | 117 | — | — | — | — |
| Blacksteel Sabatons | Armour/Evasion | 80 | 59 Str/59 Dex | 154 | 140 | — | — | — | — |
| Runeforged Blacksteel Sabatons | Armour/Evasion | 80 | 59 Str/59 Dex | 64 | 59 | — | — | — | — |
| Grand Cuisses | Armour/Evasion/Energy Shield | 65 | 34 Str/34 Dex/34 Int | 89 | 81 | 25 | — | — | — |
| Runeforged Grand Cuisses | Armour/Evasion/Energy Shield | 65 | 34 Str/34 Dex/34 Int | 67 | 61 | 19 | — | — | — |
| Runeforged Straw Sandals | Energy Shield | 1 | — | — | — | 14 | — | — | — |
| Straw Sandals | Energy Shield | 1 | — | — | — | 14 | — | — | — |
| Runeforged Wrapped Sandals | Energy Shield | 11 | 17 Int | — | — | 22 | — | — | — |
| Wrapped Sandals | Energy Shield | 11 | 17 Int | — | — | 22 | — | — | — |
| Lattice Sandals | Energy Shield | 16 | 23 Int | — | — | 27 | — | — | — |
| Runeforged Lattice Sandals | Energy Shield | 16 | 23 Int | — | — | 27 | — | — | — |
| Runeforged Silk Slippers | Energy Shield | 27 | 38 Int | — | — | 36 | — | — | — |
| Silk Slippers | Energy Shield | 27 | 38 Int | — | — | 36 | — | — | — |
| Feathered Sandals | Energy Shield | 33 | 45 Int | — | — | 41 | — | — | — |
| Runeforged Feathered Sandals | Energy Shield | 33 | 45 Int | — | — | 41 | — | — | — |
| Flax Sandals | Energy Shield | 45 | 60 Int | — | — | 51 | — | — | — |
| Laced Sandals | Energy Shield | 45 | 60 Int | — | — | 51 | — | — | — |
| Runeforged Flax Sandals | Energy Shield | 45 | 60 Int | — | — | 51 | — | — | — |
| Bangled Sandals | Energy Shield | 51 | 68 Int | — | — | 56 | — | — | — |
| Elegant Slippers | Energy Shield | 54 | 72 Int | — | — | 58 | — | — | — |
| Runeforged Elegant Slippers | Energy Shield | 54 | 72 Int | — | — | 51 | — | — | — |
| Runeforged Studded Sandals | Energy Shield | 54 | 72 Int | — | — | 58 | — | — | — |
| Studded Sandals | Energy Shield | 54 | 72 Int | — | — | 58 | — | — | — |
| Dunerunner Sandals | Energy Shield | 59 | 78 Int | — | — | 63 | — | — | — |
| Runeforged Dunerunner Sandals | Energy Shield | 59 | 78 Int | — | — | 58 | — | — | — |
| Elaborate Sandals | Energy Shield | 61 | 81 Int | — | — | 64 | — | — | — |
| Runeforged Elaborate Sandals | Energy Shield | 61 | 81 Int | — | — | 58 | — | — | — |
| Bound Sandals | Energy Shield | 65 | 86 Int | — | — | 68 | — | — | — |
| Runeforged Bound Sandals | Energy Shield | 65 | 86 Int | — | — | 64 | — | — | — |
| Luxurious Slippers | Energy Shield | 70 | 93 Int | — | — | 73 | — | — | — |
| Runeforged Luxurious Slippers | Energy Shield | 70 | 93 Int | — | — | 45 | — | — | — |
| Runeforged Sandsworn Sandals | Energy Shield | 75 | 101 Int | — | — | 69 | — | — | — |
| Sandsworn Sandals | Energy Shield | 75 | 101 Int | — | — | 78 | — | — | — |
| Runeforged Sekhema Sandals | Energy Shield | 80 | 108 Int | — | — | 34 | — | — | — |
| Sekhema Sandals | Energy Shield | 80 | 108 Int | — | — | 83 | — | — | — |
| Rawhide Boots | Evasion | 1 | — | — | 15 | — | — | — | — |
| Runeforged Rawhide Boots | Evasion | 1 | — | — | 15 | — | — | — | — |
| Laced Boots | Evasion | 11 | 17 Dex | — | 47 | — | — | — | — |
| Runeforged Laced Boots | Evasion | 11 | 17 Dex | — | 47 | — | — | — | — |
| Embossed Boots | Evasion | 16 | 23 Dex | — | 63 | — | — | — | — |
| Runeforged Embossed Boots | Evasion | 16 | 23 Dex | — | 63 | — | — | — | — |
| Runeforged Studded Boots | Evasion | 28 | 39 Dex | — | 102 | — | — | — | — |
| Studded Boots | Evasion | 28 | 39 Dex | — | 102 | — | — | — | — |
| Lizardscale Boots | Evasion | 33 | 45 Dex | — | 118 | — | — | — | — |
| Runeforged Lizardscale Boots | Evasion | 33 | 45 Dex | — | 118 | — | — | — | — |
| Bound Boots | Evasion | 45 | 60 Dex | — | 157 | — | — | — | — |
| Flared Boots | Evasion | 45 | 60 Dex | — | 157 | — | — | — | — |
| Runeforged Flared Boots | Evasion | 45 | 60 Dex | — | 157 | — | — | — | — |
| Sleek Boots | Evasion | 51 | 68 Dex | — | 177 | — | — | — | — |
| Leatherplate Boots | Evasion | 54 | 72 Dex | — | 186 | — | — | — | — |
| Runeforged Leatherplate Boots | Evasion | 54 | 72 Dex | — | 186 | — | — | — | — |
| Runeforged Studded Boots | Evasion | 54 | 72 Dex | — | 179 | — | — | — | — |
| Studded Boots | Evasion | 54 | 72 Dex | — | 186 | — | — | — | — |
| Runeforged Serpentscale Boots | Evasion | 59 | 78 Dex | — | 170 | — | — | — | — |
| Serpentscale Boots | Evasion | 59 | 78 Dex | — | 203 | — | — | — | — |
| Embroidered Boots | Evasion | 61 | 81 Dex | — | 209 | — | — | — | — |
| Runeforged Embroidered Boots | Evasion | 61 | 81 Dex | — | 188 | — | — | — | — |
| Cinched Boots | Evasion | 65 | 86 Dex | — | 222 | — | — | — | — |
| Runeforged Cinched Boots | Evasion | 65 | 86 Dex | — | 209 | — | — | — | — |
| Cavalry Boots | Evasion | 70 | 93 Dex | — | 233 | — | — | — | — |
| Runeforged Cavalry Boots | Evasion | 70 | 93 Dex | — | 146 | — | — | — | — |
| Dragonscale Boots | Evasion | 75 | 101 Dex | — | 244 | — | — | — | — |
| Runeforged Dragonscale Boots | Evasion | 75 | 101 Dex | — | 222 | — | — | — | — |
| Drakeskin Boots | Evasion | 80 | 108 Dex | — | 255 | — | — | — | — |
| Runeforged Drakeskin Boots | Evasion | 80 | 108 Dex | — | 124 | — | — | — | — |
| Frayed Shoes | Evasion/Energy Shield | 5 | 7 Dex/7 Int | — | 15 | 10 | — | — | — |
| Runeforged Frayed Shoes | Evasion/Energy Shield | 5 | 7 Dex/7 Int | — | 15 | 10 | — | — | — |
| Runeforged Threaded Shoes | Evasion/Energy Shield | 16 | 14 Dex/14 Int | — | 35 | 15 | — | — | — |
| Threaded Shoes | Evasion/Energy Shield | 16 | 14 Dex/14 Int | — | 35 | 15 | — | — | — |
| Hunting Shoes | Evasion/Energy Shield | 33 | 26 Dex/26 Int | — | 65 | 22 | — | — | — |
| Runeforged Hunting Shoes | Evasion/Energy Shield | 33 | 26 Dex/26 Int | — | 65 | 22 | — | — | — |
| Runeforged Steelpoint Shoes | Evasion/Energy Shield | 45 | 34 Dex/34 Int | — | 86 | 28 | — | — | — |
| Steelpoint Shoes | Evasion/Energy Shield | 45 | 34 Dex/34 Int | — | 86 | 28 | — | — | — |
| Wayfarer Shoes | Evasion/Energy Shield | 45 | 34 Dex/34 Int | — | 86 | 28 | — | — | — |
| Silverbuckled Shoes | Evasion/Energy Shield | 51 | 38 Dex/38 Int | — | 97 | 31 | — | — | — |
| Runeforged Velour Shoes | Evasion/Energy Shield | 54 | 40 Dex/40 Int | — | 102 | 32 | — | — | — |
| Velour Shoes | Evasion/Energy Shield | 54 | 40 Dex/40 Int | — | 102 | 32 | — | — | — |
| Runeforged Treerunner Shoes | Evasion/Energy Shield | 59 | 44 Dex/44 Int | — | 98 | 30 | — | — | — |
| Treerunner Shoes | Evasion/Energy Shield | 59 | 44 Dex/44 Int | — | 111 | 34 | — | — | — |
| Bladed Shoes | Evasion/Energy Shield | 61 | 45 Dex/45 Int | — | 115 | 35 | — | — | — |
| Runeforged Bladed Shoes | Evasion/Energy Shield | 61 | 45 Dex/45 Int | — | 103 | 32 | — | — | — |
| Runeforged Wanderer Shoes | Evasion/Energy Shield | 65 | 47 Dex/47 Int | — | 115 | 35 | — | — | — |
| Wanderer Shoes | Evasion/Energy Shield | 65 | 47 Dex/47 Int | — | 122 | 37 | — | — | — |
| Charmed Shoes | Evasion/Energy Shield | 70 | 51 Dex/51 Int | — | 128 | 39 | — | — | — |
| Runeforged Charmed Shoes | Evasion/Energy Shield | 70 | 51 Dex/51 Int | — | 81 | 25 | — | — | — |
| Quickslip Shoes | Evasion/Energy Shield | 75 | 56 Dex/56 Int | — | 134 | 41 | — | — | — |
| Runeforged Quickslip Shoes | Evasion/Energy Shield | 75 | 56 Dex/56 Int | — | 132 | 40 | — | — | — |
| Daggerfoot Shoes | Evasion/Energy Shield | 80 | 59 Dex/59 Int | — | 140 | 43 | — | — | — |
| Runeforged Daggerfoot Shoes | Evasion/Energy Shield | 80 | 59 Dex/59 Int | — | 56 | 17 | — | — | — |

<details><summary>Hidden / special bases (27)</summary>

| Name | Sub-type | Level | Requires | Armour | Evasion | ES | Block % | Move pen. | Implicit |
|---|---|---|---|---|---|---|---|---|---|
| Runemastered Bronze Greaves | Armour | 38 | 51 Str | 135 | — | — | — | — | 5% increased Movement Speed |
| Runemastered Iron Greaves | Armour | 38 | 51 Str | 120 | — | — | — | — | 5% increased Movement Speed |
| Runemastered Rough Greaves | Armour | 38 | 51 Str | 150 | — | — | — | — | 10% increased Movement Speed |
| Runemastered Trimmed Greaves | Armour | 40 | 54 Str | 79 | — | — | — | — | 5% increased Movement Speed |
| Runemastered Stone Greaves | Armour | 55 | 73 Str | 157 | — | — | — | — | — |
| Runemastered Secured Leggings | Armour/Energy Shield | 38 | 29 Str/29 Int | 58 | — | 17 | — | — | 5% increased Movement Speed |
| Ancient Leggings | Armour/Energy Shield | 65 | 56 Str/56 Int | 134 | — | 37 | — | — | — |
| Runemastered Ancient Leggings | Armour/Energy Shield | 65 | 56 Str/56 Int | 107 | — | 30 | — | — | — |
| Runemastered Braced Sabatons | Armour/Evasion | 38 | 29 Str/29 Dex | 66 | 59 | — | — | — | 5% increased Movement Speed |
| Runemastered Mail Sabatons | Armour/Evasion | 38 | 29 Str/29 Dex | 50 | 44 | — | — | — | 5% increased Movement Speed |
| Runemastered Stacked Sabatons | Armour/Evasion | 40 | 30 Str/30 Dex | 173 | 155 | — | — | — | 10% increased Movement Speed |
| Runemastered Covered Sabatons | Armour/Evasion | 55 | 41 Str/41 Dex | 69 | 63 | — | — | — | — |
| Runemastered Grand Cuisses | Armour/Evasion/Energy Shield | 65 | 34 Str/34 Dex/34 Int | 67 | 61 | 19 | — | — | — |
| Runemastered Lattice Sandals | Energy Shield | 38 | 51 Int | — | — | 34 | — | — | 5% increased Movement Speed |
| Runemastered Silk Slippers | Energy Shield | 38 | 51 Int | — | — | 36 | — | — | — |
| Runemastered Straw Sandals | Energy Shield | 38 | 51 Int | — | — | 45 | — | — | 5% increased Movement Speed |
| Runemastered Wrapped Sandals | Energy Shield | 38 | 51 Int | — | — | 41 | — | — | 5% increased Movement Speed |
| Runemastered Feathered Sandals | Energy Shield | 40 | 54 Int | — | — | 33 | — | — | — |
| Featherweight Boots | Evasion | 1 | — | — | — | — | — | — | — |
| Runemastered Embossed Boots | Evasion | 38 | 51 Dex | — | 94 | — | — | — | 5% increased Movement Speed |
| Runemastered Laced Boots | Evasion | 38 | 51 Dex | — | 54 | — | — | — | 5% increased Movement Speed |
| Runemastered Lizardscale Boots | Evasion | 40 | 54 Dex | — | 99 | — | — | — | — |
| Runemastered Studded Boots | Evasion | 40 | 54 Dex | — | 113 | — | — | — | — |
| Runemastered Cinched Boots | Evasion | 65 | 86 Dex | — | 178 | — | — | — | — |
| Runemastered Threaded Shoes | Evasion/Energy Shield | 38 | 29 Dex/29 Int | — | 55 | 19 | — | — | 5% increased Movement Speed |
| Runemastered Hunting Shoes | Evasion/Energy Shield | 40 | 30 Dex/30 Int | — | 70 | 23 | — | — | — |
| Runemastered Velour Shoes | Evasion/Energy Shield | 65 | 47 Dex/47 Int | — | 85 | 26 | — | — | — |

</details>

## Craftable affixes (39 groups)

Computed from `ModItem.lua`: a mod is listed if, for at least one normal base in this category, the first `weightKey` matching the base's tags has a weight above 0 (the same rule the game uses). Essence-only or zero-weight mods are excluded.

| Type | Group | Tiers | Level | Highest tier text |
|---|---|---|---|---|
| Prefix | IncreasedLife | 9 | 1–60 | +(140-159) to maximum Life |
| Prefix | IncreasedMana | 9 | 1–60 | +(105-124) to maximum Mana |
| Prefix | LocalArmourAndEnergyShield | 7 | 2–65 | (92-100)% increased Armour and Energy Shield |
| Prefix | LocalArmourAndEnergyShieldAndStunThreshold | 6 | 10–74 | (39-42)% increased Armour and Energy Shield / +(95-136) to Stun Threshold |
| Prefix | LocalArmourAndEvasion | 7 | 2–65 | (92-100)% increased Armour and Evasion |
| Prefix | LocalArmourAndEvasionAndEnergyShield | 8 | 2–75 | (101-110)% increased Armour, Evasion and Energy Shield |
| Prefix | LocalArmourAndEvasionAndStunThreshold | 6 | 10–74 | (39-42)% increased Armour and Evasion / +(95-136) to Stun Threshold |
| Prefix | LocalArmourAndStunThreshold | 6 | 10–74 | (39-42)% increased Armour / +(95-136) to Stun Threshold |
| Prefix | LocalBaseArmourAndEnergyShield | 4 | 1–46 | +(72-85) to Armour / +(22-25) to maximum Energy Shield |
| Prefix | LocalBaseArmourAndEvasionRating | 4 | 1–46 | +(72-85) to Armour / +(65-78) to Evasion Rating |
| Prefix | LocalBaseEvasionRatingAndEnergyShield | 4 | 1–46 | +(65-78) to Evasion Rating / +(22-25) to maximum Energy Shield |
| Prefix | LocalEnergyShield | 7 | 1–54 | +(48-60) to maximum Energy Shield |
| Prefix | LocalEnergyShieldAndStunThreshold | 6 | 10–74 | (39-42)% increased Energy Shield / +(95-136) to Stun Threshold |
| Prefix | LocalEnergyShieldPercent | 7 | 2–65 | (92-100)% increased Energy Shield |
| Prefix | LocalEvasionAndEnergyShield | 7 | 2–65 | (92-100)% increased Evasion and Energy Shield |
| Prefix | LocalEvasionAndEnergyShieldAndStunThreshold | 6 | 10–74 | (39-42)% increased Evasion and Energy Shield / +(95-136) to Stun Threshold |
| Prefix | LocalEvasionAndStunThreshold | 6 | 10–74 | (39-42)% increased Evasion Rating / +(95-136) to Stun Threshold |
| Prefix | LocalEvasionRating | 7 | 1–54 | +(147-176) to Evasion Rating |
| Prefix | LocalEvasionRatingIncreasePercent | 7 | 2–65 | (92-100)% increased Evasion Rating |
| Prefix | LocalPhysicalDamageReductionRating | 7 | 1–54 | +(160-190) to Armour |
| Prefix | LocalPhysicalDamageReductionRatingPercent | 7 | 2–65 | (92-100)% increased Armour |
| Prefix | MovementVelocity | 6 | 1–82 | 35% increased Movement Speed |
| Suffix | ArmourAppliesToElementalDamage | 5 | 1–66 | +(38-43)% of Armour also applies to Elemental Damage |
| Suffix | ChaosResistance | 6 | 16–81 | +(24-27)% to Chaos Resistance |
| Suffix | ColdResistance | 8 | 1–82 | +(41-45)% to Cold Resistance |
| Suffix | Dexterity | 8 | 1–74 | +(31-33) to Dexterity |
| Suffix | EnergyShieldRegeneration | 1 | 48–48 | (16-19)% increased Energy Shield Recharge Rate |
| Suffix | EvasionAppliesToDeflection | 5 | 1–66 | Gain Deflection Rating equal to (21-23)% of Evasion Rating |
| Suffix | FireResistance | 8 | 1–82 | +(41-45)% to Fire Resistance |
| Suffix | Intelligence | 8 | 1–74 | +(31-33) to Intelligence |
| Suffix | ItemFoundRarityIncrease | 3 | 3–40 | (15-18)% increased Rarity of Items found |
| Suffix | LifeRegeneration | 8 | 1–58 | (18.1-23) Life Regeneration per second |
| Suffix | LightningResistance | 8 | 1–82 | +(41-45)% to Lightning Resistance |
| Suffix | LocalAttributeRequirements | 5 | 24–60 | 35% reduced Attribute Requirements |
| Suffix | ReducedChillDuration | 5 | 20–75 | (56-60)% reduced Chill Duration on you |
| Suffix | ReducedFreezeDuration | 5 | 20–75 | (56-60)% reduced Freeze Duration on you |
| Suffix | ReducedShockDuration | 5 | 20–75 | (56-60)% reduced Shock duration on you |
| Suffix | Strength | 8 | 1–74 | +(31-33) to Strength |
| Suffix | StunThreshold | 11 | 1–80 | +(305-352) to Stun Threshold |

## Uniques (25)

| Unique | Base | Source | League |
|---|---|---|---|
| Ab Aeterno | Grand Cuisses | Drops from Arbiter of Ash in The Burning Monolith | — |
| Atziri's Step | Cinched Boots | Drops from Atziri's Vault in Vaal Temple | Fate of the Vaal |
| Beetlebite | Velour Shoes | Drops from The King in the Mists in Crux of Nothingness | — |
| Birth of Fury | Stone Greaves | — | — |
| Bones of Ullr | Lattice Sandals | — | — |
| Briarpatch | Laced Boots | — | — |
| Bushwhack | Lizardscale Boots | — | — |
| Corpsewade | Iron Greaves | — | — |
| Darkray Vectors | Braced Sabatons | — | — |
| Decree of Flight | Ancient Leggings | — | Runes of Aldur |
| Gamblesprint | Embossed Boots | — | — |
| Ghostmarch | Threaded Shoes | — | — |
| Legionstride | Rough Greaves | — | — |
| Luminous Pace | Straw Sandals | — | — |
| Obern's Bastion | Stacked Sabatons | — | — |
| Powertread | Hunting Shoes | — | — |
| Shankgonne | Covered Sabatons | — | Rise of the Abyssal |
| The Infinite Pursuit | Bronze Greaves | — | — |
| The Knight-errant | Mail Sabatons | — | — |
| Thunderstep | Studded Boots | No longer obtainable | — |
| Trampletoe | Trimmed Greaves | — | — |
| Wake of Destruction | Secured Leggings | — | — |
| Wanderlust | Wrapped Sandals | — | — |
| Windscream | Feathered Sandals | — | — |
| Wondertrap | Silk Slippers | — | — |
