# Helmets

[← Back to index](../../README.md)


**Data file:** [`src/Data/Bases/helmet.lua`](../../../src/Data/Bases/helmet.lua)  
**Uniques file:** [`src/Data/Uniques/helmet.lua`](../../../src/Data/Uniques/helmet.lua)  
**Export source:** [`src/Export/Bases/helmet.txt`](../../../src/Export/Bases/helmet.txt)

## Summary

- **262** base types (209 normal, 53 hidden/special such as unique-only, Runeforged or Demigod bases).
- **53** uniques defined.
- Item types: `Helmet` / `Evasion` ×47, `Helmet` / `Energy Shield` ×47, `Helmet` / `Armour` ×44, `Helmet` / `Armour/Energy Shield` ×41, `Helmet` / `Armour/Evasion` ×39, `Helmet` / `Evasion/Energy Shield` ×38, `Helmet` / `Armour/Evasion/Energy Shield` ×3, `Helmet` ×3
- Base families (region tags): karui ×30, ezomyte ×24, maraketh ×24, vaal ×18, thebeast ×8, oriath ×7

## How PoB handles it

Helmets follow the same armour/evasion/ES sub-type split as other armour pieces.

## Base types

| Name | Sub-type | Level | Requires | Armour | Evasion | ES | Block % | Move pen. | Implicit |
|---|---|---|---|---|---|---|---|---|---|
| Golden Visage | Helmet | 1 | — | — | — | — | — | — | — |
| Golden Visage | Helmet | 12 | — | — | — | — | — | — | +(8-16)% to all Elemental Resistances |
| Golden Wreath | Helmet | 12 | — | — | — | — | — | — | +(16-24) to all Attributes |
| Runeforged Rusted Greathelm | Armour | 1 | — | 29 | — | — | — | — | — |
| Rusted Greathelm | Armour | 1 | — | 29 | — | — | — | — | — |
| Runeforged Soldier Greathelm | Armour | 12 | 19 Str | 80 | — | — | — | — | — |
| Soldier Greathelm | Armour | 12 | 19 Str | 80 | — | — | — | — | — |
| Runeforged Wrapped Greathelm | Armour | 16 | 25 Str | 99 | — | — | — | — | — |
| Wrapped Greathelm | Armour | 16 | 25 Str | 99 | — | — | — | — | — |
| Runeforged Spired Greathelm | Armour | 27 | 40 Str | 149 | — | — | — | — | — |
| Spired Greathelm | Armour | 27 | 40 Str | 149 | — | — | — | — | — |
| Elite Greathelm | Armour | 33 | 48 Str | 177 | — | — | — | — | — |
| Runeforged Elite Greathelm | Armour | 33 | 48 Str | 177 | — | — | — | — | — |
| Runeforged Warrior Greathelm | Armour | 36 | 52 Str | 191 | — | — | — | — | — |
| Warrior Greathelm | Armour | 36 | 52 Str | 191 | — | — | — | — | — |
| Commander Greathelm | Armour | 45 | 64 Str | 233 | — | — | — | — | — |
| Corroded Greathelm | Armour | 45 | 64 Str | 233 | — | — | — | — | — |
| Runeforged Commander Greathelm | Armour | 45 | 64 Str | 233 | — | — | — | — | — |
| Mercenary Greathelm | Armour | 48 | 69 Str | 246 | — | — | — | — | — |
| Fierce Greathelm | Armour | 51 | 73 Str | 260 | — | — | — | — | — |
| Homeguard Greathelm | Armour | 51 | 73 Str | 260 | — | — | — | — | — |
| Runeforged Fierce Greathelm | Armour | 51 | 73 Str | 260 | — | — | — | — | — |
| Elegant Greathelm | Armour | 54 | 77 Str | 274 | — | — | — | — | — |
| Runeforged Elegant Greathelm | Armour | 54 | 77 Str | 252 | — | — | — | — | — |
| Runeforged Sentinel Greathelm | Armour | 54 | 77 Str | 274 | — | — | — | — | — |
| Sentinel Greathelm | Armour | 54 | 77 Str | 274 | — | — | — | — | — |
| Goliath Greathelm | Armour | 58 | 82 Str | 293 | — | — | — | — | — |
| Runeforged Goliath Greathelm | Armour | 58 | 82 Str | 263 | — | — | — | — | — |
| Noble Greathelm | Armour | 59 | 83 Str | 297 | — | — | — | — | — |
| Runeforged Noble Greathelm | Armour | 59 | 83 Str | 238 | — | — | — | — | — |
| Guardian Greathelm | Armour | 61 | 86 Str | 306 | — | — | — | — | — |
| Runeforged Guardian Greathelm | Armour | 61 | 86 Str | 245 | — | — | — | — | — |
| Runeforged Warmonger Greathelm | Armour | 65 | 91 Str | 305 | — | — | — | — | — |
| Warmonger Greathelm | Armour | 65 | 91 Str | 325 | — | — | — | — | — |
| Masked Greathelm | Armour | 70 | 99 Str | 341 | — | — | — | — | — |
| Runeforged Masked Greathelm | Armour | 70 | 99 Str | 279 | — | — | — | — | — |
| Paragon Greathelm | Armour | 75 | 107 Str | 357 | — | — | — | — | — |
| Runeforged Paragon Greathelm | Armour | 75 | 107 Str | 351 | — | — | — | — | — |
| Imperial Greathelm | Armour | 80 | 115 Str | 374 | — | — | — | — | — |
| Runeforged Imperial Greathelm | Armour | 80 | 115 Str | 169 | — | — | — | — | — |
| Iron Crown | Armour/Energy Shield | 5 | 7 Str/7 Int | 26 | — | 13 | — | — | — |
| Runeforged Iron Crown | Armour/Energy Shield | 5 | 7 Str/7 Int | 26 | — | 13 | — | — | — |
| Horned Crown | Armour/Energy Shield | 10 | 10 Str/10 Int | 39 | — | 16 | — | — | — |
| Runeforged Horned Crown | Armour/Energy Shield | 10 | 10 Str/10 Int | 39 | — | 16 | — | — | — |
| Cultist Crown | Armour/Energy Shield | 16 | 15 Str/15 Int | 54 | — | 19 | — | — | — |
| Runeforged Cultist Crown | Armour/Energy Shield | 16 | 15 Str/15 Int | 54 | — | 19 | — | — | — |
| Martyr Crown | Armour/Energy Shield | 28 | 23 Str/23 Int | 85 | — | 27 | — | — | — |
| Runeforged Martyr Crown | Armour/Energy Shield | 28 | 23 Str/23 Int | 85 | — | 27 | — | — | — |
| Heavy Crown | Armour/Energy Shield | 33 | 27 Str/27 Int | 97 | — | 30 | — | — | — |
| Runeforged Heavy Crown | Armour/Energy Shield | 33 | 27 Str/27 Int | 97 | — | 30 | — | — | — |
| Mailed Crown | Armour/Energy Shield | 45 | 36 Str/36 Int | 128 | — | 37 | — | — | — |
| Runeforged Spiritbone Crown | Armour/Energy Shield | 45 | 36 Str/36 Int | 128 | — | 37 | — | — | — |
| Spiritbone Crown | Armour/Energy Shield | 45 | 36 Str/36 Int | 128 | — | 37 | — | — | — |
| Forest Crown | Armour/Energy Shield | 48 | 38 Str/38 Int | 136 | — | 39 | — | — | — |
| Zealot Crown | Armour/Energy Shield | 51 | 40 Str/40 Int | 143 | — | 41 | — | — | — |
| Hallowed Crown | Armour/Energy Shield | 54 | 42 Str/42 Int | 151 | — | 43 | — | — | — |
| Lavish Crown | Armour/Energy Shield | 54 | 42 Str/42 Int | 151 | — | 43 | — | — | — |
| Runeforged Hallowed Crown | Armour/Energy Shield | 54 | 42 Str/42 Int | 127 | — | 36 | — | — | — |
| Runeforged Lavish Crown | Armour/Energy Shield | 54 | 42 Str/42 Int | 151 | — | 43 | — | — | — |
| Inquisitor Crown | Armour/Energy Shield | 59 | 46 Str/46 Int | 163 | — | 46 | — | — | — |
| Runeforged Inquisitor Crown | Armour/Energy Shield | 59 | 46 Str/46 Int | 157 | — | 44 | — | — | — |
| Archon Crown | Armour/Energy Shield | 61 | 48 Str/48 Int | 169 | — | 47 | — | — | — |
| Runeforged Archon Crown | Armour/Energy Shield | 61 | 48 Str/48 Int | 152 | — | 42 | — | — | — |
| Druidic Crown | Armour/Energy Shield | 65 | 50 Str/50 Int | 179 | — | 50 | — | — | — |
| Runeforged Druidic Crown | Armour/Energy Shield | 65 | 50 Str/50 Int | 168 | — | 47 | — | — | — |
| Runeforged Saintly Crown | Armour/Energy Shield | 70 | 54 Str/54 Int | 139 | — | 39 | — | — | — |
| Saintly Crown | Armour/Energy Shield | 70 | 54 Str/54 Int | 188 | — | 52 | — | — | — |
| Divine Crown | Armour/Energy Shield | 75 | 59 Str/59 Int | 197 | — | 55 | — | — | — |
| Runeforged Divine Crown | Armour/Energy Shield | 75 | 59 Str/59 Int | 186 | — | 52 | — | — | — |
| Cryptic Crown | Armour/Energy Shield | 80 | 63 Str/63 Int | 206 | — | 57 | — | — | — |
| Runeforged Cryptic Crown | Armour/Energy Shield | 80 | 63 Str/63 Int | 86 | — | 24 | — | — | — |
| Brimmed Helm | Armour/Evasion | 5 | 7 Str/7 Dex | 26 | 20 | — | — | — | — |
| Runeforged Brimmed Helm | Armour/Evasion | 5 | 7 Str/7 Dex | 26 | 20 | — | — | — | — |
| Guarded Helm | Armour/Evasion | 11 | 11 Str/11 Dex | 42 | 34 | — | — | — | — |
| Runeforged Guarded Helm | Armour/Evasion | 11 | 11 Str/11 Dex | 42 | 34 | — | — | — | — |
| Runeforged Visored Helm | Armour/Evasion | 16 | 15 Str/15 Dex | 54 | 46 | — | — | — | — |
| Visored Helm | Armour/Evasion | 16 | 15 Str/15 Dex | 54 | 46 | — | — | — | — |
| Cowled Helm | Armour/Evasion | 26 | 22 Str/22 Dex | 80 | 70 | — | — | — | — |
| Runeforged Cowled Helm | Armour/Evasion | 26 | 22 Str/22 Dex | 80 | 70 | — | — | — | — |
| Runeforged Shielded Helm | Armour/Evasion | 33 | 27 Str/27 Dex | 97 | 87 | — | — | — | — |
| Shielded Helm | Armour/Evasion | 33 | 27 Str/27 Dex | 97 | 87 | — | — | — | — |
| Closed Helm | Armour/Evasion | 45 | 36 Str/36 Dex | 128 | 115 | — | — | — | — |
| Domed Helm | Armour/Evasion | 45 | 36 Str/36 Dex | 128 | 115 | — | — | — | — |
| Runeforged Closed Helm | Armour/Evasion | 45 | 36 Str/36 Dex | 128 | 115 | — | — | — | — |
| Engraved Helm | Armour/Evasion | 48 | 38 Str/38 Dex | 136 | 122 | — | — | — | — |
| Soldier Helm | Armour/Evasion | 51 | 40 Str/40 Dex | 143 | 129 | — | — | — | — |
| Cabalist Helm | Armour/Evasion | 54 | 42 Str/42 Dex | 151 | 137 | — | — | — | — |
| Decorated Helm | Armour/Evasion | 54 | 42 Str/42 Dex | 151 | 137 | — | — | — | — |
| Runeforged Cabalist Helm | Armour/Evasion | 54 | 42 Str/42 Dex | 121 | 109 | — | — | — | — |
| Runeforged Decorated Helm | Armour/Evasion | 54 | 42 Str/42 Dex | 151 | 137 | — | — | — | — |
| Cassis Helm | Armour/Evasion | 59 | 46 Str/46 Dex | 163 | 149 | — | — | — | — |
| Runeforged Gladiatorial Helm | Armour/Evasion | 59 | 46 Str/46 Dex | 150 | 137 | — | — | — | — |
| Gallant Helm | Armour/Evasion | 61 | 48 Str/48 Dex | 169 | 153 | — | — | — | — |
| Runeforged Gallant Helm | Armour/Evasion | 61 | 48 Str/48 Dex | 152 | 138 | — | — | — | — |
| Runeforged Warded Helm | Armour/Evasion | 65 | 50 Str/50 Dex | 172 | 156 | — | — | — | — |
| Warded Helm | Armour/Evasion | 65 | 50 Str/50 Dex | 179 | 163 | — | — | — | — |
| Cryptic Helm | Armour/Evasion | 70 | 54 Str/54 Dex | 188 | 171 | — | — | — | — |
| Runeforged Cryptic Helm | Armour/Evasion | 70 | 54 Str/54 Dex | 154 | 140 | — | — | — | — |
| Champion Helm | Armour/Evasion | 75 | 59 Str/59 Dex | 197 | 179 | — | — | — | — |
| Runeforged Champion Helm | Armour/Evasion | 75 | 59 Str/59 Dex | 186 | 169 | — | — | — | — |
| Gladiatorial Helm | Armour/Evasion | 80 | 63 Str/63 Dex | 206 | 187 | — | — | — | — |
| Runeforged Gladiatorial Helm | Armour/Evasion | 80 | 63 Str/63 Dex | 86 | 78 | — | — | — | — |
| Grand Visage | Armour/Evasion/Energy Shield | 65 | 36 Str/36 Dex/36 Int | 119 | 109 | 33 | — | — | — |
| Runeforged Grand Visage | Armour/Evasion/Energy Shield | 65 | 36 Str/36 Dex/36 Int | 113 | 103 | 31 | — | — | — |
| Runeforged Twig Circlet | Energy Shield | 1 | — | — | — | 19 | — | — | — |
| Twig Circlet | Energy Shield | 1 | — | — | — | 19 | — | — | — |
| Runeforged Wicker Tiara | Energy Shield | 10 | 17 Int | — | — | 29 | — | — | — |
| Wicker Tiara | Energy Shield | 10 | 17 Int | — | — | 29 | — | — | — |
| Beaded Circlet | Energy Shield | 16 | 25 Int | — | — | 35 | — | — | — |
| Runeforged Beaded Circlet | Energy Shield | 16 | 25 Int | — | — | 35 | — | — | — |
| Chain Tiara | Energy Shield | 26 | 38 Int | — | — | 47 | — | — | — |
| Runeforged Chain Tiara | Energy Shield | 26 | 38 Int | — | — | 47 | — | — | — |
| Feathered Tiara | Energy Shield | 33 | 48 Int | — | — | 54 | — | — | — |
| Runeforged Feathered Tiara | Energy Shield | 33 | 48 Int | — | — | 54 | — | — | — |
| Gold Circlet | Energy Shield | 40 | 58 Int | — | — | 62 | — | — | — |
| Runeforged Gold Circlet | Energy Shield | 40 | 58 Int | — | — | 62 | — | — | — |
| Druidic Circlet | Energy Shield | 45 | 64 Int | — | — | 68 | — | — | — |
| Runeforged Vermeil Circlet | Energy Shield | 45 | 64 Int | — | — | 68 | — | — | — |
| Vermeil Circlet | Energy Shield | 45 | 64 Int | — | — | 68 | — | — | — |
| Avian Tiara | Energy Shield | 48 | 69 Int | — | — | 71 | — | — | — |
| Jade Tiara | Energy Shield | 50 | 71 Int | — | — | 73 | — | — | — |
| Runeforged Jade Tiara | Energy Shield | 50 | 71 Int | — | — | 73 | — | — | — |
| Desert Circlet | Energy Shield | 51 | 73 Int | — | — | 75 | — | — | — |
| Noble Circlet | Energy Shield | 54 | 77 Int | — | — | 78 | — | — | — |
| Runeforged Noble Circlet | Energy Shield | 54 | 77 Int | — | — | 78 | — | — | — |
| Runeforged Sandsworn Tiara | Energy Shield | 54 | 77 Int | — | — | 75 | — | — | — |
| Sandsworn Tiara | Energy Shield | 54 | 77 Int | — | — | 78 | — | — | — |
| Jungle Tiara | Energy Shield | 59 | 83 Int | — | — | 84 | — | — | — |
| Runeforged Jungle Tiara | Energy Shield | 59 | 83 Int | — | — | 67 | — | — | — |
| Runeforged Twilight Tiara | Energy Shield | 59 | 83 Int | — | — | 75 | — | — | — |
| Twilight Tiara | Energy Shield | 59 | 83 Int | — | — | 84 | — | — | — |
| Magus Tiara | Energy Shield | 61 | 86 Int | — | — | 86 | — | — | — |
| Runeforged Magus Tiara | Energy Shield | 61 | 86 Int | — | — | 69 | — | — | — |
| Runeforged Skycrown Tiara | Energy Shield | 65 | 91 Int | — | — | 85 | — | — | — |
| Skycrown Tiara | Energy Shield | 65 | 91 Int | — | — | 90 | — | — | — |
| Runeforged Sorcerous Tiara | Energy Shield | 70 | 99 Int | — | — | 70 | — | — | — |
| Sorcerous Tiara | Energy Shield | 70 | 99 Int | — | — | 97 | — | — | — |
| Kamasan Tiara | Energy Shield | 75 | 107 Int | — | — | 103 | — | — | — |
| Runeforged Kamasan Tiara | Energy Shield | 75 | 107 Int | — | — | 97 | — | — | — |
| Ancestral Tiara | Energy Shield | 80 | 115 Int | — | — | 109 | — | — | — |
| Runeforged Ancestral Tiara | Energy Shield | 80 | 115 Int | — | — | 47 | — | — | — |
| Runeforged Shabby Hood | Evasion | 1 | — | — | 19 | — | — | — | — |
| Shabby Hood | Evasion | 1 | — | — | 19 | — | — | — | — |
| Felt Cap | Evasion | 10 | 17 Dex | — | 58 | — | — | — | — |
| Runeforged Felt Cap | Evasion | 10 | 17 Dex | — | 58 | — | — | — | — |
| Lace Hood | Evasion | 16 | 25 Dex | — | 84 | — | — | — | — |
| Runeforged Lace Hood | Evasion | 16 | 25 Dex | — | 84 | — | — | — | — |
| Runeforged Swathed Cap | Evasion | 26 | 38 Dex | — | 127 | — | — | — | — |
| Swathed Cap | Evasion | 26 | 38 Dex | — | 127 | — | — | — | — |
| Hunter Hood | Evasion | 33 | 48 Dex | — | 158 | — | — | — | — |
| Runeforged Hunter Hood | Evasion | 33 | 48 Dex | — | 158 | — | — | — | — |
| Runeforged Viper Cap | Evasion | 38 | 54 Dex | — | 179 | — | — | — | — |
| Viper Cap | Evasion | 38 | 54 Dex | — | 179 | — | — | — | — |
| Corsair Cap | Evasion | 45 | 64 Dex | — | 210 | — | — | — | — |
| Rotted Hood | Evasion | 45 | 64 Dex | — | 210 | — | — | — | — |
| Runeforged Corsair Cap | Evasion | 45 | 64 Dex | — | 210 | — | — | — | — |
| Wool Cap | Evasion | 48 | 69 Dex | — | 222 | — | — | — | — |
| Leatherbound Hood | Evasion | 50 | 71 Dex | — | 231 | — | — | — | — |
| Runeforged Leatherbound Hood | Evasion | 50 | 71 Dex | — | 231 | — | — | — | — |
| Narrow Hood | Evasion | 51 | 73 Dex | — | 235 | — | — | — | — |
| Runeforged Velvet Cap | Evasion | 54 | 77 Dex | — | 248 | — | — | — | — |
| Runeforged Wrapped Cap | Evasion | 54 | 77 Dex | — | 219 | — | — | — | — |
| Velvet Cap | Evasion | 54 | 77 Dex | — | 248 | — | — | — | — |
| Wrapped Cap | Evasion | 54 | 77 Dex | — | 248 | — | — | — | — |
| Covert Hood | Evasion | 57 | 81 Dex | — | 261 | — | — | — | — |
| Runeforged Covert Hood | Evasion | 57 | 81 Dex | — | 235 | — | — | — | — |
| Deerstalker Hood | Evasion | 59 | 83 Dex | — | 270 | — | — | — | — |
| Runeforged Deerstalker Hood | Evasion | 59 | 83 Dex | — | 227 | — | — | — | — |
| Plumed Cap | Evasion | 61 | 86 Dex | — | 279 | — | — | — | — |
| Runeforged Plumed Cap | Evasion | 61 | 86 Dex | — | 223 | — | — | — | — |
| Runeforged Woven Cap | Evasion | 65 | 91 Dex | — | 290 | — | — | — | — |
| Woven Cap | Evasion | 65 | 91 Dex | — | 296 | — | — | — | — |
| Desert Cap | Evasion | 70 | 99 Dex | — | 311 | — | — | — | — |
| Runeforged Desert Cap | Evasion | 70 | 99 Dex | — | 243 | — | — | — | — |
| Runeforged Trapper Hood | Evasion | 75 | 107 Dex | — | 320 | — | — | — | — |
| Trapper Hood | Evasion | 75 | 107 Dex | — | 326 | — | — | — | — |
| Freebooter Cap | Evasion | 80 | 115 Dex | — | 340 | — | — | — | — |
| Runeforged Freebooter Cap | Evasion | 80 | 115 Dex | — | 154 | — | — | — | — |
| Hewn Mask | Evasion/Energy Shield | 5 | 7 Dex/7 Int | — | 20 | 13 | — | — | — |
| Runeforged Hewn Mask | Evasion/Energy Shield | 5 | 7 Dex/7 Int | — | 20 | 13 | — | — | — |
| Face Mask | Evasion/Energy Shield | 10 | 10 Dex/10 Int | — | 32 | 16 | — | — | — |
| Runeforged Face Mask | Evasion/Energy Shield | 10 | 10 Dex/10 Int | — | 32 | 16 | — | — | — |
| Hooded Mask | Evasion/Energy Shield | 16 | 15 Dex/15 Int | — | 46 | 19 | — | — | — |
| Runeforged Hooded Mask | Evasion/Energy Shield | 16 | 15 Dex/15 Int | — | 46 | 19 | — | — | — |
| Runeforged Veiled Mask | Evasion/Energy Shield | 28 | 23 Dex/23 Int | — | 75 | 27 | — | — | — |
| Veiled Mask | Evasion/Energy Shield | 28 | 23 Dex/23 Int | — | 75 | 27 | — | — | — |
| Runeforged Tribal Mask | Evasion/Energy Shield | 33 | 27 Dex/27 Int | — | 87 | 30 | — | — | — |
| Tribal Mask | Evasion/Energy Shield | 33 | 27 Dex/27 Int | — | 87 | 30 | — | — | — |
| Oak Mask | Evasion/Energy Shield | 45 | 36 Dex/36 Int | — | 115 | 37 | — | — | — |
| Runeforged Solid Mask | Evasion/Energy Shield | 45 | 36 Dex/36 Int | — | 115 | 37 | — | — | — |
| Solid Mask | Evasion/Energy Shield | 45 | 36 Dex/36 Int | — | 115 | 37 | — | — | — |
| Bandit Mask | Evasion/Energy Shield | 48 | 38 Dex/38 Int | — | 122 | 39 | — | — | — |
| Skulking Mask | Evasion/Energy Shield | 51 | 40 Dex/40 Int | — | 129 | 41 | — | — | — |
| Pariah Mask | Evasion/Energy Shield | 54 | 42 Dex/42 Int | — | 137 | 43 | — | — | — |
| Runeforged Pariah Mask | Evasion/Energy Shield | 54 | 42 Dex/42 Int | — | 126 | 39 | — | — | — |
| Runeforged Shaded Mask | Evasion/Energy Shield | 54 | 42 Dex/42 Int | — | 137 | 43 | — | — | — |
| Shaded Mask | Evasion/Energy Shield | 54 | 42 Dex/42 Int | — | 137 | 43 | — | — | — |
| Avian Mask | Evasion/Energy Shield | 59 | 46 Dex/46 Int | — | 149 | 46 | — | — | — |
| Runeforged Avian Mask | Evasion/Energy Shield | 59 | 46 Dex/46 Int | — | 125 | 39 | — | — | — |
| Death Mask | Evasion/Energy Shield | 61 | 48 Dex/48 Int | — | 153 | 47 | — | — | — |
| Runeforged Death Mask | Evasion/Energy Shield | 61 | 48 Dex/48 Int | — | 138 | 42 | — | — | — |
| Brigand Mask | Evasion/Energy Shield | 65 | 50 Dex/50 Int | — | 163 | 50 | — | — | — |
| Runeforged Brigand Mask | Evasion/Energy Shield | 65 | 50 Dex/50 Int | — | 160 | 49 | — | — | — |
| Faridun Mask | Evasion/Energy Shield | 70 | 54 Dex/54 Int | — | 171 | 52 | — | — | — |
| Runeforged Faridun Mask | Evasion/Energy Shield | 70 | 54 Dex/54 Int | — | 133 | 41 | — | — | — |
| Runeforged Soaring Mask | Evasion/Energy Shield | 75 | 59 Dex/59 Int | — | 169 | 52 | — | — | — |
| Soaring Mask | Evasion/Energy Shield | 75 | 59 Dex/59 Int | — | 179 | 55 | — | — | — |
| Grinning Mask | Evasion/Energy Shield | 80 | 63 Dex/63 Int | — | 187 | 57 | — | — | — |
| Runeforged Grinning Mask | Evasion/Energy Shield | 80 | 63 Dex/63 Int | — | 78 | 24 | — | — | — |

<details><summary>Hidden / special bases (53)</summary>

| Name | Sub-type | Level | Requires | Armour | Evasion | ES | Block % | Move pen. | Implicit |
|---|---|---|---|---|---|---|---|---|---|
| Runemastered Rusted Greathelm | Armour | 38 | 54 Str | 360 | — | — | — | — | — |
| Runemastered Soldier Greathelm | Armour | 38 | 54 Str | 140 | — | — | — | — | — |
| Runemastered Wrapped Greathelm | Armour | 38 | 54 Str | 170 | — | — | — | — | — |
| Runemastered Spired Greathelm | Armour | 40 | 58 Str | 115 | — | — | — | — | — |
| Runemastered Elite Greathelm | Armour | 55 | 78 Str | 209 | — | — | — | — | — |
| Runemastered Fierce Greathelm | Armour | 55 | 78 Str | 334 | — | — | — | — | — |
| Runemastered Warrior Greathelm | Armour | 55 | 78 Str | 111 | — | — | — | — | — |
| Runemastered Cultist Crown | Armour/Energy Shield | 38 | 31 Str/31 Int | 165 | — | 50 | — | — | — |
| Runemastered Horned Crown | Armour/Energy Shield | 38 | 31 Str/31 Int | 83 | — | 25 | — | — | — |
| Runemastered Iron Crown | Armour/Energy Shield | 38 | 31 Str/31 Int | 72 | — | 21 | — | — | — |
| Runemastered Martyr Crown | Armour/Energy Shield | 40 | 32 Str/32 Int | 66 | — | 20 | — | — | — |
| Runemastered Heavy Crown | Armour/Energy Shield | 55 | 43 Str/43 Int | 77 | — | 22 | — | — | — |
| Runemastered Spiritbone Crown | Armour/Energy Shield | 65 | 50 Str/50 Int | 116 | — | 32 | — | — | Has 3 Sockets |
| Runemastered Spiritbone Crown | Armour/Energy Shield | 65 | 50 Str/50 Int | 116 | — | 32 | — | — | +250 Intelligence Requirement / 100% reduced Duration of Curses on you / (25-50)% increased Runic Ward Regeneration Rate |
| Runemastered Spiritbone Crown | Armour/Energy Shield | 65 | 50 Str/50 Int | 116 | — | 32 | — | — | Every 5 seconds, gain a Verisium Infusion |
| Runemastered Tenebrous Crown | Armour/Energy Shield | 65 | 59 Str/59 Int | 143 | — | 40 | — | — | — |
| Tenebrous Crown | Armour/Energy Shield | 65 | 59 Str/59 Int | 179 | — | 50 | — | — | — |
| Runemastered Brimmed Helm | Armour/Evasion | 38 | 31 Str/31 Dex | 44 | 39 | — | — | — | — |
| Runemastered Guarded Helm | Armour/Evasion | 38 | 31 Str/31 Dex | 275 | 247 | — | — | — | — |
| Runemastered Visored Helm | Armour/Evasion | 38 | 31 Str/31 Dex | 77 | 69 | — | — | — | — |
| Runemastered Cowled Helm | Armour/Evasion | 40 | 32 Str/32 Dex | 104 | 93 | — | — | — | — |
| Runemastered Shielded Helm | Armour/Evasion | 55 | 43 Str/43 Dex | 107 | 97 | — | — | — | — |
| Ancient Visor | Armour/Evasion | 65 | 59 Str/59 Dex | 179 | 163 | — | — | — | — |
| Runemastered Ancient Visor | Armour/Evasion | 65 | 59 Str/59 Dex | 168 | 153 | — | — | — | — |
| Runemastered Decorated Helm | Armour/Evasion | 65 | 50 Str/50 Dex | 161 | 146 | — | — | — | — |
| Runemastered Grand Visage | Armour/Evasion/Energy Shield | 65 | 36 Str/36 Dex/36 Int | 95 | 87 | 26 | — | — | — |
| Runemastered Beaded Circlet | Energy Shield | 38 | 54 Int | — | — | 24 | — | — | — |
| Runemastered Twig Circlet | Energy Shield | 38 | 54 Int | — | — | 48 | — | — | — |
| Runemastered Wicker Tiara | Energy Shield | 38 | 54 Int | — | — | 45 | — | — | — |
| Runemastered Chain Tiara | Energy Shield | 40 | 58 Int | — | — | 62 | — | — | — |
| Runemastered Feathered Tiara | Energy Shield | 55 | 78 Int | — | — | 32 | — | — | — |
| Runemastered Gold Circlet | Energy Shield | 55 | 78 Int | — | — | 16 | — | — | — |
| Runemastered Vermeil Circlet | Energy Shield | 55 | 78 Int | — | — | 67 | — | — | — |
| Runemastered Jade Tiara | Energy Shield | 65 | 91 Int | — | — | 45 | — | — | — |
| Runemastered Magus Tiara | Energy Shield | 65 | 91 Int | — | — | 68 | — | — | — |
| Runemastered Twilight Tiara | Energy Shield | 65 | 91 Int | — | — | 72 | — | — | — |
| Runemastered Felt Cap | Evasion | 38 | 54 Dex | — | 134 | — | — | — | — |
| Runemastered Lace Hood | Evasion | 38 | 54 Dex | — | 90 | — | — | — | — |
| Runemastered Shabby Hood | Evasion | 38 | 54 Dex | — | — | — | — | — | — |
| Runemastered Hunter Hood | Evasion | 40 | 58 Dex | — | 73 | — | — | — | — |
| Runemastered Corsair Cap | Evasion | 55 | 78 Dex | — | 202 | — | — | — | — |
| Runemastered Viper Cap | Evasion | 55 | 78 Dex | — | 139 | — | — | — | — |
| Runemastered Covert Hood | Evasion | 56 | 79 Dex | — | 129 | — | — | — | — |
| Runemastered Leatherbound Hood | Evasion | 65 | 91 Dex | — | 266 | — | — | — | — |
| Runemastered Plumed Cap | Evasion | 65 | 91 Dex | — | 178 | — | — | — | — |
| Runemastered Velvet Cap | Evasion | 65 | 91 Dex | — | 222 | — | — | — | — |
| Runemastered Face Mask | Evasion/Energy Shield | 38 | 31 Dex/31 Int | — | 118 | 40 | — | — | — |
| Runemastered Hewn Mask | Evasion/Energy Shield | 38 | 31 Dex/31 Int | — | 30 | 10 | — | — | — |
| Runemastered Hooded Mask | Evasion/Energy Shield | 38 | 31 Dex/31 Int | — | 69 | 23 | — | — | — |
| Runemastered Veiled Mask | Evasion/Energy Shield | 40 | 32 Dex/32 Int | — | 78 | 26 | — | — | — |
| Runemastered Tribal Mask | Evasion/Energy Shield | 52 | 41 Dex/41 Int | — | 105 | 33 | — | — | — |
| Runemastered Solid Mask | Evasion/Energy Shield | 55 | 43 Dex/43 Int | — | 125 | 39 | — | — | — |
| Runemastered Death Mask | Evasion/Energy Shield | 65 | 50 Dex/50 Int | — | 130 | 40 | — | — | — |

</details>

## Craftable affixes (45 groups)

Computed from `ModItem.lua`: a mod is listed if, for at least one normal base in this category, the first `weightKey` matching the base's tags has a weight above 0 (the same rule the game uses). Essence-only or zero-weight mods are excluded.

| Type | Group | Tiers | Level | Highest tier text |
|---|---|---|---|---|
| Prefix | IncreasedAccuracy | 9 | 1–76 | +(451-550) to Accuracy Rating |
| Prefix | IncreasedLife | 10 | 1–65 | +(160-179) to maximum Life |
| Prefix | IncreasedMana | 10 | 1–65 | +(125-149) to maximum Mana |
| Prefix | ItemFoundRarityIncreasePrefix | 3 | 10–47 | (16-19)% increased Rarity of Items found |
| Prefix | LocalArmourAndEnergyShield | 7 | 2–65 | (92-100)% increased Armour and Energy Shield |
| Prefix | LocalArmourAndEvasion | 7 | 2–65 | (92-100)% increased Armour and Evasion |
| Prefix | LocalArmourAndEvasionAndEnergyShield | 8 | 2–75 | (101-110)% increased Armour, Evasion and Energy Shield |
| Prefix | LocalBaseArmourAndEnergyShield | 5 | 1–54 | +(86-102) to Armour / +(26-29) to maximum Energy Shield |
| Prefix | LocalBaseArmourAndEvasionRating | 5 | 1–54 | +(86-102) to Armour / +(79-94) to Evasion Rating |
| Prefix | LocalBaseEvasionRatingAndEnergyShield | 5 | 1–54 | +(79-94) to Evasion Rating / +(26-29) to maximum Energy Shield |
| Prefix | LocalEnergyShield | 8 | 1–60 | +(61-73) to maximum Energy Shield |
| Prefix | LocalEnergyShieldPercent | 7 | 2–65 | (92-100)% increased Energy Shield |
| Prefix | LocalEvasionAndEnergyShield | 7 | 2–65 | (92-100)% increased Evasion and Energy Shield |
| Prefix | LocalEvasionRating | 8 | 1–60 | +(177-207) to Evasion Rating |
| Prefix | LocalEvasionRatingIncreasePercent | 7 | 2–65 | (92-100)% increased Evasion Rating |
| Prefix | LocalIncreasedArmourAndEnergyShieldAndLife | 6 | 8–78 | (39-42)% increased Armour and Energy Shield / +(42-49) to maximum Life |
| Prefix | LocalIncreasedArmourAndEnergyShieldAndMana | 6 | 8–78 | (39-42)% increased Armour and Energy Shield / +(33-39) to maximum Mana |
| Prefix | LocalIncreasedArmourAndEvasionAndLife | 6 | 8–78 | (39-42)% increased Armour and Evasion / +(42-49) to maximum Life |
| Prefix | LocalIncreasedArmourAndEvasionAndMana | 6 | 8–78 | (39-42)% increased Armour and Evasion / +(33-39) to maximum Mana |
| Prefix | LocalIncreasedArmourAndLife | 6 | 8–78 | (39-42)% increased Armour / +(42-49) to maximum Life |
| Prefix | LocalIncreasedArmourAndMana | 6 | 8–78 | (39-42)% increased Armour / +(33-39) to maximum Mana |
| Prefix | LocalIncreasedEnergyShieldAndLife | 6 | 8–78 | (39-42)% increased Energy Shield / +(42-49) to maximum Life |
| Prefix | LocalIncreasedEnergyShieldAndMana | 6 | 8–78 | (39-42)% increased Energy Shield / +(33-39) to maximum Mana |
| Prefix | LocalIncreasedEvasionAndEnergyShieldAndLife | 6 | 8–78 | (39-42)% increased Evasion and Energy Shield / +(42-49) to maximum Life |
| Prefix | LocalIncreasedEvasionAndEnergyShieldAndMana | 6 | 8–78 | (39-42)% increased Evasion and Energy Shield / +(33-39) to maximum Mana |
| Prefix | LocalIncreasedEvasionAndLife | 6 | 8–78 | (39-42)% increased Evasion Rating / +(42-49) to maximum Life |
| Prefix | LocalIncreasedEvasionAndMana | 6 | 8–78 | (39-42)% increased Evasion Rating / +(33-39) to maximum Mana |
| Prefix | LocalPhysicalDamageReductionRating | 8 | 1–60 | +(191-221) to Armour |
| Prefix | LocalPhysicalDamageReductionRatingPercent | 7 | 2–65 | (92-100)% increased Armour |
| Suffix | ArmourAppliesToElementalDamage | 5 | 1–66 | +(38-43)% of Armour also applies to Elemental Damage |
| Suffix | ChaosResistance | 6 | 16–81 | +(24-27)% to Chaos Resistance |
| Suffix | ColdResistance | 8 | 1–82 | +(41-45)% to Cold Resistance |
| Suffix | CriticalStrikeChance | 5 | 5–58 | (30-34)% increased Critical Hit Chance |
| Suffix | Dexterity | 8 | 1–74 | +(31-33) to Dexterity |
| Suffix | EnergyShieldRegeneration | 1 | 48–48 | (16-19)% increased Energy Shield Recharge Rate |
| Suffix | EvasionAppliesToDeflection | 5 | 1–66 | Gain Deflection Rating equal to (21-23)% of Evasion Rating |
| Suffix | FireResistance | 8 | 1–82 | +(41-45)% to Fire Resistance |
| Suffix | GlobalIncreaseMinionSpellSkillGemLevel | 2 | 5–41 | +2 to Level of all Minion Skills |
| Suffix | Intelligence | 9 | 1–81 | +(34-36) to Intelligence |
| Suffix | ItemFoundRarityIncrease | 3 | 3–40 | (15-18)% increased Rarity of Items found |
| Suffix | LifeRegeneration | 8 | 1–58 | (18.1-23) Life Regeneration per second |
| Suffix | LightRadiusAndAccuracy | 3 | 8–30 | +(41-60) to Accuracy Rating / 15% increased Light Radius |
| Suffix | LightningResistance | 8 | 1–82 | +(41-45)% to Lightning Resistance |
| Suffix | LocalAttributeRequirements | 5 | 24–60 | 35% reduced Attribute Requirements |
| Suffix | Strength | 8 | 1–74 | +(31-33) to Strength |

## Uniques (53)

| Unique | Base | Source | League |
|---|---|---|---|
| Alpha's Howl | Plumed Cap | — | — |
| Assailum | Closed Helm | Drops from Kosis, The Revelation | — |
| Atsak's Sight | Veiled Mask | — | — |
| Atziri's Disdain | Gold Circlet | — | — |
| Black Sun Crest | Wrapped Greathelm | — | — |
| Blood Price | Fierce Greathelm | — | Dawn of the Hunt |
| Bronzebeard | Horned Crown | — | — |
| Constricting Command | Viper Cap | — | Dawn of the Hunt |
| Cornathaum | Heavy Crown | — | — |
| Corona of the Red Sun | Warrior Greathelm | — | — |
| Crown of Eyes | Vermeil Circlet | — | Dawn of the Hunt |
| Crown of Thorns | Twig Circlet | — | — |
| Crown of the Pale King | Cultist Crown | — | — |
| Crown of the Victor | Iron Crown | — | — |
| Decree of Acuity | Ancient Visor | — | Runes of Aldur |
| Deidbell | Elite Greathelm | — | — |
| Elevore | Hunter Hood | — | — |
| Erian's Cobble | Guarded Helm | — | — |
| Ezomyte Peak | Soldier Greathelm | — | — |
| Forbidden Gaze | Chain Tiara | No longer obtainable | — |
| Glimpse of Chaos | Tribal Mask | Drops from Trialmaster in The Trial of Chaos | — |
| Goldrim | Felt Cap | — | — |
| Greymake | Brimmed Helm | — | — |
| Heatshiver | Velvet Cap | — | Dawn of the Hunt |
| Horns of Bynden | Rusted Greathelm | — | — |
| Indigon | Magus Tiara | — | Dawn of the Hunt |
| Innsmouth | Shabby Hood | — | — |
| Ironride | Visored Helm | — | — |
| Keeper of the Arc | Spiritbone Crown | Drops from Olroth, Origin of the Fall | — |
| Leer Cast | Hooded Mask | — | — |
| Mask of the Sanguimancer | Face Mask | — | — |
| Mask of the Stitched Demon | Feathered Tiara | — | — |
| Mind of the Council | Death Mask | — | Dawn of the Hunt |
| Myris Uxor | Covert Hood | — | — |
| Radiant Grief | Lace Hood | — | — |
| Sandstorm Visage | Chain Tiara | Drops from Zarokh, the Temporal | — |
| Scold's Bridle | Jade Tiara | — | Dawn of the Hunt |
| Solus Ipse | Grand Visage | Drops from Arbiter of Ash in The Burning Monolith | — |
| Starkonja's Head | Leatherbound Hood | — | Dawn of the Hunt |
| The Black Insignia | Corsair Cap | — | Dawn of the Hunt |
| The Bringer of Rain | Decorated Helm | — | Dawn of the Hunt |
| The Deepest Tower | Spiritbone Crown | No longer obtainable | Dawn of the Hunt |
| The Devouring Diadem | Wicker Tiara | — | — |
| The Hollow Mask | Hewn Mask | — | — |
| The Smiling Knight | Cowled Helm | — | — |
| The Three Dragons | Solid Mask | — | — |
| The Vertex | Tribal Mask | — | — |
| The Vile Knight | Shielded Helm | — | — |
| Thrillsteel | Spired Greathelm | — | — |
| Veil of the Night | Martyr Crown | — | — |
| Vestige of Darkness | Tenebrous Crown | — | Runes of Aldur |
| Visage of Ayah | Beaded Circlet | — | — |
| Wings of Caelyn | Rusted Greathelm | — | — |
