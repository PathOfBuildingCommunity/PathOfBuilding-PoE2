# Body Armours

[← Back to index](../../README.md)


**Data file:** [`src/Data/Bases/body.lua`](../../../src/Data/Bases/body.lua)  
**Uniques file:** [`src/Data/Uniques/body.lua`](../../../src/Data/Uniques/body.lua)  
**Export source:** [`src/Export/Bases/body.txt`](../../../src/Export/Bases/body.txt)

## Summary

- **371** base types (295 normal, 76 hidden/special such as unique-only, Runeforged or Demigod bases).
- **72** uniques defined.
- Item types: `Body Armour` / `Armour/Evasion` ×61, `Body Armour` / `Evasion` ×59, `Body Armour` / `Energy Shield` ×59, `Body Armour` / `Armour/Energy Shield` ×59, `Body Armour` / `Armour` ×55, `Body Armour` / `Evasion/Energy Shield` ×54, `Body Armour` / `Armour/Evasion/Energy Shield` ×22, `Body Armour` ×2
- Base families (region tags): karui ×36, ezomyte ×30, maraketh ×30, vaal ×24, oriath ×12, thebeast ×6

## How PoB handles it

Body armours are split by `subType` (Armour, Evasion, Energy Shield and hybrids). Bases with a `MovementPenalty` slow the character.

## Base types

| Name | Sub-type | Level | Requires | Armour | Evasion | ES | Block % | Move pen. | Implicit |
|---|---|---|---|---|---|---|---|---|---|
| Golden Plate | Body Armour | 1 | — | — | — | — | — | 0.05 | — |
| Golden Mantle | Body Armour | 20 | 7 Str/7 Dex/7 Int | 216 | 187 | 74 | — | — | +(15-25)% to all Elemental Resistances |
| Fur Plate | Armour | 1 | 10 Str | 66 | — | — | — | 0.05 | — |
| Runeforged Fur Plate | Armour | 1 | 10 Str | 66 | — | — | — | 0.05 | — |
| Runeforged Rusted Cuirass | Armour | 1 | — | 45 | — | — | — | 0.05 | — |
| Rusted Cuirass | Armour | 1 | — | 45 | — | — | — | 0.05 | — |
| Iron Cuirass | Armour | 11 | 21 Str | 115 | — | — | — | 0.05 | — |
| Runeforged Iron Cuirass | Armour | 11 | 21 Str | 115 | — | — | — | 0.05 | — |
| Raider Plate | Armour | 16 | 28 Str | 150 | — | — | — | 0.05 | — |
| Runeforged Raider Plate | Armour | 16 | 28 Str | 150 | — | — | — | 0.05 | — |
| Maraketh Cuirass | Armour | 20 | 34 Str | 178 | — | — | — | 0.05 | — |
| Runeforged Maraketh Cuirass | Armour | 20 | 34 Str | 178 | — | — | — | 0.05 | — |
| Runeforged Steel Plate | Armour | 27 | 45 Str | 228 | — | — | — | 0.05 | — |
| Steel Plate | Armour | 27 | 45 Str | 228 | — | — | — | 0.05 | — |
| Full Plate | Armour | 33 | 54 Str | 270 | — | — | — | 0.05 | — |
| Runeforged Full Plate | Armour | 33 | 54 Str | 270 | — | — | — | 0.05 | — |
| Runeforged Vaal Cuirass | Armour | 37 | 60 Str | 298 | — | — | — | 0.05 | — |
| Vaal Cuirass | Armour | 37 | 60 Str | 298 | — | — | — | 0.05 | — |
| Barbarian Plate | Armour | 45 | 72 Str | 355 | — | — | — | 0.05 | — |
| Juggernaut Plate | Armour | 45 | 72 Str | 355 | — | — | — | 0.05 | — |
| Runeforged Juggernaut Plate | Armour | 45 | 72 Str | 355 | — | — | — | 0.05 | — |
| Rugged Cuirass | Armour | 48 | 77 Str | 376 | — | — | — | 0.05 | — |
| Chieftain Cuirass | Armour | 50 | 80 Str | 390 | — | — | — | 0.05 | — |
| Runeforged Chieftain Cuirass | Armour | 50 | 80 Str | 390 | — | — | — | 0.05 | — |
| Sandsworn Cuirass | Armour | 51 | 82 Str | 397 | — | — | — | 0.05 | — |
| Colosseum Plate | Armour | 54 | 86 Str | 418 | — | — | — | 0.05 | Cannot be Light Stunned |
| Elegant Plate | Armour | 54 | 86 Str | 418 | — | — | — | 0.05 | — |
| Runeforged Colosseum Plate | Armour | 54 | 86 Str | 418 | — | — | — | 0.05 | Cannot be Light Stunned |
| Runeforged Elegant Plate | Armour | 54 | 86 Str | 401 | — | — | — | 0.05 | — |
| Champion Cuirass | Armour | 58 | 92 Str | 446 | — | — | — | 0.05 | Grants (10-15)% of this item's Armour to Allies in your Presence |
| Runeforged Champion Cuirass | Armour | 58 | 92 Str | 402 | — | — | — | 0.05 | Grants (10-15)% of this item's Armour to Allies in your Presence |
| Heavy Plate | Armour | 59 | 94 Str | 453 | — | — | — | 0.05 | — |
| Runeforged Heavy Plate | Armour | 59 | 94 Str | 363 | — | — | — | 0.05 | — |
| Glorious Plate | Armour | 61 | 113 Str | 467 | — | — | — | 0.05 | Skills generate (3-5) Glory when you Warcry |
| Runeforged Glorious Plate | Armour | 61 | 113 Str | 351 | — | — | — | 0.05 | Skills generate (3-5) Glory when you Warcry |
| Runeforged Stone Cuirass | Armour | 62 | 98 Str | 417 | — | — | — | 0.05 | — |
| Stone Cuirass | Armour | 62 | 98 Str | 474 | — | — | — | 0.05 | — |
| Runeforged Soldier Cuirass | Armour | 65 | 121 Str | 258 | — | — | — | 0.05 | — |
| Soldier Cuirass | Armour | 65 | 121 Str | 496 | — | — | — | 0.05 | — |
| Conqueror Plate | Armour | 67 | 121 Str | 496 | — | — | — | 0.05 | Intimidate enemies when they Hit you |
| Runeforged Conqueror Plate | Armour | 67 | 121 Str | 496 | — | — | — | 0.05 | Intimidate enemies when they Hit you |
| Ornate Plate | Armour | 70 | 121 Str | 496 | — | — | — | 0.05 | Regenerate (1.5-2.5)% of maximum Life per second |
| Runeforged Ornate Plate | Armour | 70 | 121 Str | 327 | — | — | — | 0.05 | Regenerate (1.5-2.5)% of maximum Life per second |
| Abyssal Cuirass | Armour | 73 | 121 Str | 570 | — | — | — | 0.05 | — |
| Runeforged Abyssal Cuirass | Armour | 73 | 121 Str | 248 | — | — | — | 0.05 | — |
| Runeforged Utzaal Cuirass | Armour | 75 | 121 Str | 446 | — | — | — | 0.05 | (30-40)% increased Stun Threshold |
| Utzaal Cuirass | Armour | 75 | 121 Str | 496 | — | — | — | 0.05 | (30-40)% increased Stun Threshold |
| Runeforged Warlord Cuirass | Armour | 80 | 121 Str | 466 | — | — | — | 0.05 | +(15-25)% of Armour also applies to Elemental Damage |
| Warlord Cuirass | Armour | 80 | 121 Str | 496 | — | — | — | 0.05 | +(15-25)% of Armour also applies to Elemental Damage |
| Pilgrim Vestments | Armour/Energy Shield | 1 | — | 25 | — | 16 | — | 0.04 | — |
| Runeforged Pilgrim Vestments | Armour/Energy Shield | 1 | — | 25 | — | 16 | — | 0.04 | — |
| Pelt Mantle | Armour/Energy Shield | 10 | 12 Str/12 Int | 59 | — | 24 | — | 0.04 | — |
| Runeforged Pelt Mantle | Armour/Energy Shield | 10 | 12 Str/12 Int | 59 | — | 24 | — | 0.04 | — |
| Mail Vestments | Armour/Energy Shield | 16 | 17 Str/17 Int | 83 | — | 30 | — | 0.04 | — |
| Runeforged Mail Vestments | Armour/Energy Shield | 16 | 17 Str/17 Int | 83 | — | 30 | — | 0.04 | — |
| Runeforged Shaman Mantle | Armour/Energy Shield | 28 | 26 Str/26 Int | 129 | — | 41 | — | 0.04 | — |
| Shaman Mantle | Armour/Energy Shield | 28 | 26 Str/26 Int | 129 | — | 41 | — | 0.04 | — |
| Ironclad Vestments | Armour/Energy Shield | 33 | 31 Str/31 Int | 149 | — | 46 | — | 0.04 | — |
| Runeforged Ironclad Vestments | Armour/Energy Shield | 33 | 31 Str/31 Int | 149 | — | 46 | — | 0.04 | — |
| Runeforged Sacrificial Mantle | Armour/Energy Shield | 36 | 33 Str/33 Int | 160 | — | 48 | — | 0.04 | — |
| Sacrificial Mantle | Armour/Energy Shield | 36 | 33 Str/33 Int | 160 | — | 48 | — | 0.04 | — |
| Cleric Vestments | Armour/Energy Shield | 45 | 41 Str/41 Int | 195 | — | 57 | — | 0.04 | — |
| Runeforged Cleric Vestments | Armour/Energy Shield | 45 | 41 Str/41 Int | 195 | — | 57 | — | 0.04 | — |
| Templar Vestments | Armour/Energy Shield | 45 | 41 Str/41 Int | 195 | — | 57 | — | 0.04 | — |
| Bearskin Mantle | Armour/Energy Shield | 48 | 43 Str/43 Int | 207 | — | 60 | — | 0.04 | — |
| Chain Vestments | Armour/Energy Shield | 51 | 45 Str/45 Int | 218 | — | 63 | — | 0.04 | — |
| Runeforged Tideseer Mantle | Armour/Energy Shield | 51 | 45 Str/45 Int | 218 | — | 63 | — | 0.04 | — |
| Tideseer Mantle | Armour/Energy Shield | 51 | 45 Str/45 Int | 218 | — | 63 | — | 0.04 | — |
| Gilded Vestments | Armour/Energy Shield | 54 | 48 Str/48 Int | 230 | — | 65 | — | 0.04 | — |
| Occultist Mantle | Armour/Energy Shield | 54 | 48 Str/48 Int | 230 | — | 65 | — | 0.04 | — |
| Runeforged Gilded Vestments | Armour/Energy Shield | 54 | 48 Str/48 Int | 230 | — | 65 | — | 0.04 | — |
| Runeforged Occultist Mantle | Armour/Energy Shield | 54 | 48 Str/48 Int | 193 | — | 55 | — | 0.04 | — |
| Venerated Mantle | Armour/Energy Shield | 57 | 50 Str/50 Int | 242 | — | 68 | — | 0.04 | — |
| Runeforged Venerated Mantle | Armour/Energy Shield | 58 | 51 Str/51 Int | 221 | — | 62 | — | 0.04 | — |
| Plated Vestments | Armour/Energy Shield | 59 | 52 Str/52 Int | 249 | — | 70 | — | 0.04 | — |
| Runeforged Plated Vestments | Armour/Energy Shield | 59 | 52 Str/52 Int | 199 | — | 56 | — | 0.04 | — |
| Revered Vestments | Armour/Energy Shield | 61 | 62 Str/62 Int | 257 | — | 72 | — | 0.04 | Immune to Curses |
| Runeforged Revered Vestments | Armour/Energy Shield | 61 | 62 Str/62 Int | 193 | — | 54 | — | 0.04 | Immune to Curses |
| Heartcarver Mantle | Armour/Energy Shield | 62 | 54 Str/54 Int | 261 | — | 73 | — | 0.04 | — |
| Runeforged Heartcarver Mantle | Armour/Energy Shield | 62 | 54 Str/54 Int | 230 | — | 64 | — | 0.04 | — |
| Runeforged Wolfskin Mantle | Armour/Energy Shield | 65 | 67 Str/67 Int | 114 | — | 32 | — | 0.04 | — |
| Wolfskin Mantle | Armour/Energy Shield | 65 | 67 Str/67 Int | 273 | — | 76 | — | 0.04 | — |
| Corvus Mantle | Armour/Energy Shield | 67 | 67 Str/67 Int | 273 | — | 76 | — | 0.04 | Temporary Minion Skills have +(1-2) to Limit of Minions summoned |
| Runeforged Corvus Mantle | Armour/Energy Shield | 67 | 67 Str/67 Int | 223 | — | 62 | — | 0.04 | Temporary Minion Skills have +(1-2) to Limit of Minions summoned |
| Conjurer Mantle | Armour/Energy Shield | 70 | 67 Str/67 Int | 273 | — | 76 | — | 0.04 | +(20-30) to Spirit |
| Runeforged Conjurer Mantle | Armour/Energy Shield | 70 | 67 Str/67 Int | 245 | — | 68 | — | 0.04 | +(20-30) to Spirit |
| Runeforged Zenith Vestments | Armour/Energy Shield | 73 | 67 Str/67 Int | 82 | — | 23 | — | 0.04 | — |
| Zenith Vestments | Armour/Energy Shield | 73 | 67 Str/67 Int | 313 | — | 87 | — | 0.04 | — |
| Death Mantle | Armour/Energy Shield | 75 | 67 Str/67 Int | 273 | — | 76 | — | 0.04 | +1% to all Maximum Elemental Resistances |
| Runeforged Death Mantle | Armour/Energy Shield | 75 | 67 Str/67 Int | 191 | — | 53 | — | 0.04 | +1% to all Maximum Elemental Resistances |
| Runeforged Seastorm Mantle | Armour/Energy Shield | 80 | 67 Str/67 Int | 112 | — | 31 | — | 0.04 | (8-14)% of Damage taken Recouped as Life |
| Seastorm Mantle | Armour/Energy Shield | 80 | 67 Str/67 Int | 273 | — | 76 | — | 0.04 | (8-14)% of Damage taken Recouped as Life |
| Chain Mail | Armour/Evasion | 1 | — | 25 | 16 | — | — | 0.04 | — |
| Runeforged Chain Mail | Armour/Evasion | 1 | — | 25 | 16 | — | — | 0.04 | — |
| Rogue Armour | Armour/Evasion | 11 | 13 Str/13 Dex | 63 | 53 | — | — | 0.04 | — |
| Runeforged Rogue Armour | Armour/Evasion | 11 | 13 Str/13 Dex | 63 | 53 | — | — | 0.04 | — |
| Runeforged Vagabond Armour | Armour/Evasion | 16 | 17 Str/17 Dex | 83 | 71 | — | — | 0.04 | — |
| Vagabond Armour | Armour/Evasion | 16 | 17 Str/17 Dex | 83 | 71 | — | — | 0.04 | — |
| Cloaked Mail | Armour/Evasion | 26 | 25 Str/25 Dex | 121 | 107 | — | — | 0.04 | — |
| Runeforged Cloaked Mail | Armour/Evasion | 26 | 25 Str/25 Dex | 121 | 107 | — | — | 0.04 | — |
| Explorer Armour | Armour/Evasion | 33 | 31 Str/31 Dex | 149 | 132 | — | — | 0.04 | — |
| Runeforged Explorer Armour | Armour/Evasion | 33 | 31 Str/31 Dex | 149 | 132 | — | — | 0.04 | — |
| Runeforged Scale Mail | Armour/Evasion | 37 | 34 Str/34 Dex | 164 | 147 | — | — | 0.04 | — |
| Scale Mail | Armour/Evasion | 37 | 34 Str/34 Dex | 164 | 147 | — | — | 0.04 | — |
| Knight Armour | Armour/Evasion | 45 | 41 Str/41 Dex | 195 | 176 | — | — | 0.04 | — |
| Ring Mail | Armour/Evasion | 45 | 41 Str/41 Dex | 195 | 176 | — | — | 0.04 | — |
| Runeforged Knight Armour | Armour/Evasion | 45 | 41 Str/41 Dex | 195 | 176 | — | — | 0.04 | — |
| Scoundrel Armour | Armour/Evasion | 48 | 43 Str/43 Dex | 207 | 187 | — | — | 0.04 | — |
| Ancestral Mail | Armour/Evasion | 50 | 44 Str/44 Dex | 214 | 194 | — | — | 0.04 | — |
| Runeforged Ancestral Mail | Armour/Evasion | 50 | 44 Str/44 Dex | 214 | 194 | — | — | 0.04 | — |
| Wanderer Armour | Armour/Evasion | 51 | 45 Str/45 Dex | 218 | 197 | — | — | 0.04 | — |
| Lamellar Mail | Armour/Evasion | 54 | 48 Str/48 Dex | 230 | 208 | — | — | 0.04 | (15-20)% increased Cooldown Recovery Rate |
| Mantled Mail | Armour/Evasion | 54 | 48 Str/48 Dex | 230 | 208 | — | — | 0.04 | — |
| Runeforged Lamellar Mail | Armour/Evasion | 54 | 48 Str/48 Dex | 230 | 208 | — | — | 0.04 | (15-20)% increased Cooldown Recovery Rate |
| Runeforged Mantled Mail | Armour/Evasion | 54 | 48 Str/48 Dex | 221 | 200 | — | — | 0.04 | — |
| Gladiator Armour | Armour/Evasion | 58 | 51 Str/51 Dex | 245 | 223 | — | — | 0.04 | Generate 1 Glory when Hit by an Enemy |
| Runeforged Gladiator Armour | Armour/Evasion | 58 | 51 Str/51 Dex | 221 | 201 | — | — | 0.04 | Generate 1 Glory when Hit by an Enemy |
| Runeforged Trailblazer Armour | Armour/Evasion | 59 | 52 Str/52 Dex | 199 | 181 | — | — | 0.04 | — |
| Trailblazer Armour | Armour/Evasion | 59 | 52 Str/52 Dex | 249 | 226 | — | — | 0.04 | — |
| Heroic Armour | Armour/Evasion | 61 | 62 Str/62 Dex | 257 | 234 | — | — | 0.04 | Banner Skills have (12-20)% increased Aura Magnitudes |
| Runeforged Heroic Armour | Armour/Evasion | 61 | 62 Str/62 Dex | 193 | 175 | — | — | 0.04 | Banner Skills have (12-20)% increased Aura Magnitudes |
| Golden Mail | Armour/Evasion | 62 | 54 Str/54 Dex | 261 | 237 | — | — | 0.04 | — |
| Runeforged Golden Mail | Armour/Evasion | 62 | 54 Str/54 Dex | 235 | 214 | — | — | 0.04 | — |
| Dastard Armour | Armour/Evasion | 65 | 67 Str/67 Dex | 303 | 276 | — | — | 0.04 | +(60-80) to maximum Life |
| Runeforged Dastard Armour | Armour/Evasion | 65 | 67 Str/67 Dex | 180 | 164 | — | — | 0.04 | +(60-80) to maximum Life |
| Runeforged Tournament Mail | Armour/Evasion | 67 | 67 Str/67 Dex | 232 | 211 | — | — | 0.04 | +(20-25)% to Fire Resistance |
| Runeforged Tournament Mail | Armour/Evasion | 67 | 67 Str/67 Dex | 232 | 211 | — | — | 0.04 | +(20-25)% to Cold Resistance |
| Runeforged Tournament Mail | Armour/Evasion | 67 | 67 Str/67 Dex | 232 | 211 | — | — | 0.04 | +(20-25)% to Lightning Resistance |
| Tournament Mail | Armour/Evasion | 67 | 67 Str/67 Dex | 273 | 248 | — | — | 0.04 | +(20-25)% to Fire Resistance |
| Tournament Mail | Armour/Evasion | 67 | 67 Str/67 Dex | 273 | 248 | — | — | 0.04 | +(20-25)% to Cold Resistance |
| Tournament Mail | Armour/Evasion | 67 | 67 Str/67 Dex | 273 | 248 | — | — | 0.04 | +(20-25)% to Lightning Resistance |
| Runeforged Shrouded Mail | Armour/Evasion | 70 | 67 Str/67 Dex | 245 | 223 | — | — | 0.04 | +(20-25)% to Fire Resistance |
| Runeforged Shrouded Mail | Armour/Evasion | 70 | 67 Str/67 Dex | 245 | 223 | — | — | 0.04 | +(20-25)% to Cold Resistance |
| Runeforged Shrouded Mail | Armour/Evasion | 70 | 67 Str/67 Dex | 245 | 223 | — | — | 0.04 | +(20-25)% to Lightning Resistance |
| Shrouded Mail | Armour/Evasion | 70 | 67 Str/67 Dex | 273 | 248 | — | — | 0.04 | +(20-25)% to Fire Resistance |
| Shrouded Mail | Armour/Evasion | 70 | 67 Str/67 Dex | 273 | 248 | — | — | 0.04 | +(20-25)% to Cold Resistance |
| Shrouded Mail | Armour/Evasion | 70 | 67 Str/67 Dex | 273 | 248 | — | — | 0.04 | +(20-25)% to Lightning Resistance |
| Overclad Armour | Armour/Evasion | 73 | 67 Str/67 Dex | 273 | 248 | — | — | 0.04 | Gain (5-8)% of Evasion Rating as extra Armour |
| Runeforged Overclad Armour | Armour/Evasion | 73 | 67 Str/67 Dex | 136 | 124 | — | — | 0.04 | Gain (5-8)% of Evasion Rating as extra Armour |
| Death Mail | Armour/Evasion | 75 | 67 Str/67 Dex | 313 | 285 | — | — | 0.04 | — |
| Runeforged Death Mail | Armour/Evasion | 75 | 67 Str/67 Dex | 120 | 109 | — | — | 0.04 | — |
| Runeforged Thane Mail | Armour/Evasion | 80 | 67 Str/67 Dex | 267 | 243 | — | — | 0.04 | Hits against you have (15-25)% reduced Critical Damage Bonus |
| Thane Mail | Armour/Evasion | 80 | 67 Str/67 Dex | 273 | 248 | — | — | 0.04 | Hits against you have (15-25)% reduced Critical Damage Bonus |
| Garment | Armour/Evasion/Energy Shield | 1 | — | — | — | — | — | — | — |
| Runeforged Garment | Armour/Evasion/Energy Shield | 1 | — | — | — | — | — | — | — |
| Grand Regalia | Armour/Evasion/Energy Shield | 65 | 41 Str/41 Dex/41 Int | 182 | 165 | 50 | — | 0.04 | — |
| Grasping Mail | Armour/Evasion/Energy Shield | 65 | 41 Str/41 Dex/41 Int | 182 | 165 | 50 | — | 0.04 | Can roll Ring Modifiers / Catalysts can be applied to this item |
| Runefather's Grasping Mail | Armour/Evasion/Energy Shield | 65 | 57 Str/57 Dex/57 Int | — | — | — | — | — | Can roll Ring Modifiers / Catalysts can be applied to this item |
| Runeforged Grand Regalia | Armour/Evasion/Energy Shield | 65 | 41 Str/41 Dex/41 Int | 182 | 165 | 50 | — | 0.04 | — |
| Runeforged Grasping Mail | Armour/Evasion/Energy Shield | 65 | 61 Str/61 Dex | 232 | 211 | — | — | 0.04 | Can roll Ring Modifiers / Catalysts can be applied to this item |
| Runeforged Grasping Mail | Armour/Evasion/Energy Shield | 65 | 61 Dex/61 Int | — | 211 | 64 | — | 0.03 | Can roll Ring Modifiers / Catalysts can be applied to this item |
| Runeforged Grasping Mail | Armour/Evasion/Energy Shield | 65 | 61 Str/61 Int | 232 | — | 64 | — | 0.04 | Can roll Ring Modifiers / Catalysts can be applied to this item |
| Runeforged Grasping Mail | Armour/Evasion/Energy Shield | 65 | 41 Str/41 Dex/41 Int | 136 | 124 | 38 | — | 0.04 | Can roll Ring Modifiers / Catalysts can be applied to this item |
| Runeforged Sacrificial Regalia | Armour/Evasion/Energy Shield | 65 | 72 Str/72 Dex/72 Int | 200 | 182 | 56 | — | 0.03 | +1 to Level of all Corrupted Skill Gems |
| Runeforged Sacrificial Regalia | Armour/Evasion/Energy Shield | 65 | 80 Str/80 Dex | 273 | 248 | — | — | 0.03 | +1 to Level of all Corrupted Skill Gems / 1% increased Maximum Life for each Corrupted Item Equipped |
| Runeforged Sacrificial Regalia | Armour/Evasion/Energy Shield | 65 | 80 Dex/80 Int | — | 248 | 76 | — | 0.03 | +1 to Level of all Corrupted Skill Gems / +1% to all Resistances for each Corrupted Item Equipped |
| Runeforged Sacrificial Regalia | Armour/Evasion/Energy Shield | 65 | 80 Str/80 Int | 273 | — | 76 | — | 0.03 | +1 to Level of all Corrupted Skill Gems / (2-4)% increased Chaos Damage for each Corrupted Item Equipped |
| Sacrificial Regalia | Armour/Evasion/Energy Shield | 65 | 72 Str/72 Dex/72 Int | 273 | 248 | 76 | — | 0.03 | +1 to Level of all Corrupted Skill Gems |
| Runeforged Tattered Robe | Energy Shield | 1 | — | — | — | 28 | — | 0.03 | — |
| Tattered Robe | Energy Shield | 1 | — | — | — | 28 | — | 0.03 | — |
| Feathered Robe | Energy Shield | 5 | 11 Int | — | — | 35 | — | 0.03 | — |
| Runeforged Feathered Robe | Energy Shield | 5 | 11 Int | — | — | 35 | — | 0.03 | — |
| Hexer's Robe | Energy Shield | 11 | 21 Int | — | — | 45 | — | 0.03 | — |
| Runeforged Hexer's Robe | Energy Shield | 11 | 21 Int | — | — | 45 | — | 0.03 | — |
| Bone Raiment | Energy Shield | 16 | 28 Int | — | — | 54 | — | 0.03 | — |
| Runeforged Bone Raiment | Energy Shield | 16 | 28 Int | — | — | 54 | — | 0.03 | — |
| Runeforged Silk Robe | Energy Shield | 22 | 37 Int | — | — | 64 | — | 0.03 | — |
| Silk Robe | Energy Shield | 22 | 37 Int | — | — | 64 | — | 0.03 | — |
| Keth Raiment | Energy Shield | 28 | 47 Int | — | — | 74 | — | 0.03 | — |
| Runeforged Keth Raiment | Energy Shield | 28 | 47 Int | — | — | 74 | — | 0.03 | — |
| Runeforged Votive Raiment | Energy Shield | 33 | 54 Int | — | — | 83 | — | 0.03 | — |
| Votive Raiment | Energy Shield | 33 | 54 Int | — | — | 83 | — | 0.03 | — |
| Altar Robe | Energy Shield | 40 | 65 Int | — | — | 95 | — | 0.03 | — |
| Runeforged Altar Robe | Energy Shield | 40 | 65 Int | — | — | 95 | — | 0.03 | — |
| Avian Robe | Energy Shield | 45 | 72 Int | — | — | 103 | — | 0.03 | — |
| Elementalist Robe | Energy Shield | 45 | 72 Int | — | — | 103 | — | 0.03 | — |
| Runeforged Elementalist Robe | Energy Shield | 45 | 72 Int | — | — | 103 | — | 0.03 | — |
| Cursespeaker's Robe | Energy Shield | 48 | 77 Int | — | — | 109 | — | 0.03 | — |
| Mystic Raiment | Energy Shield | 49 | 78 Int | — | — | 110 | — | 0.03 | — |
| Runeforged Mystic Raiment | Energy Shield | 49 | 78 Int | — | — | 110 | — | 0.03 | — |
| Luxurious Robe | Energy Shield | 51 | 82 Int | — | — | 114 | — | 0.03 | — |
| Imperial Robe | Energy Shield | 54 | 86 Int | — | — | 119 | — | 0.03 | — |
| River Raiment | Energy Shield | 54 | 86 Int | — | — | 119 | — | 0.03 | — |
| Runeforged Imperial Robe | Energy Shield | 54 | 86 Int | — | — | 119 | — | 0.03 | — |
| Runeforged River Raiment | Energy Shield | 54 | 86 Int | — | — | 114 | — | 0.03 | — |
| Runeforged Scholar's Raiment | Energy Shield | 58 | 92 Int | — | — | 113 | — | 0.03 | — |
| Scholar's Raiment | Energy Shield | 58 | 92 Int | — | — | 126 | — | 0.03 | — |
| Adherent's Raiment | Energy Shield | 59 | 94 Int | — | — | 127 | — | 0.03 | — |
| Runeforged Adherent's Raiment | Energy Shield | 59 | 94 Int | — | — | 107 | — | 0.03 | — |
| Havoc Raiment | Energy Shield | 61 | 113 Int | — | — | 131 | — | 0.03 | Offering Skills have (20-30)% increased Buff effect |
| Runeforged Havoc Raiment | Energy Shield | 61 | 113 Int | — | — | 88 | — | 0.03 | Offering Skills have (20-30)% increased Buff effect |
| Ceremonial Robe | Energy Shield | 62 | 98 Int | — | — | 132 | — | 0.03 | — |
| Runeforged Ceremonial Robe | Energy Shield | 62 | 98 Int | — | — | 117 | — | 0.03 | — |
| Runeforged Vile Robe | Energy Shield | 65 | 121 Int | — | — | 66 | — | 0.03 | — |
| Vile Robe | Energy Shield | 65 | 121 Int | — | — | 171 | — | 0.03 | — |
| Arcane Raiment | Energy Shield | 67 | 121 Int | — | — | 138 | — | 0.03 | +1 to maximum number of Elemental Infusions |
| Runeforged Arcane Raiment | Energy Shield | 67 | 121 Int | — | — | 113 | — | 0.03 | +1 to maximum number of Elemental Infusions |
| Flowing Raiment | Energy Shield | 70 | 121 Int | — | — | 153 | — | 0.03 | (40-50)% increased Mana Regeneration Rate |
| Runeforged Flowing Raiment | Energy Shield | 70 | 121 Int | — | — | 91 | — | 0.03 | (30-40)% increased Runic Ward Regeneration Rate |
| Enlightened Robe | Energy Shield | 73 | 121 Int | — | — | 138 | — | 0.03 | (25-35)% increased effect of Arcane Surge on you |
| Runeforged Enlightened Robe | Energy Shield | 73 | 121 Int | — | — | 62 | — | 0.03 | (25-35)% increased effect of Arcane Surge on you |
| Runeforged Sacramental Robe | Energy Shield | 75 | 121 Int | — | — | 142 | — | 0.03 | (20-25)% increased Energy Shield Recharge Rate |
| Sacramental Robe | Energy Shield | 75 | 121 Int | — | — | 153 | — | 0.03 | (20-25)% increased Energy Shield Recharge Rate |
| Feathered Raiment | Energy Shield | 80 | 121 Int | — | — | 153 | — | 0.03 | (5-10)% of Damage is taken from Mana before Life |
| Runeforged Feathered Raiment | Energy Shield | 80 | 121 Int | — | — | 132 | — | 0.03 | (5-10)% of Damage is taken from Mana before Life |
| Leather Vest | Evasion | 1 | — | — | 30 | — | — | 0.03 | — |
| Quilted Vest | Evasion | 1 | 10 Dex | — | 49 | — | — | 0.03 | — |
| Runeforged Leather Vest | Evasion | 1 | — | — | 30 | — | — | 0.03 | — |
| Runeforged Quilted Vest | Evasion | 1 | 10 Dex | — | 49 | — | — | 0.03 | — |
| Pathfinder Coat | Evasion | 11 | 21 Dex | — | 96 | — | — | 0.03 | — |
| Runeforged Pathfinder Coat | Evasion | 11 | 21 Dex | — | 96 | — | — | 0.03 | — |
| Runeforged Shrouded Vest | Evasion | 16 | 28 Dex | — | 128 | — | — | 0.03 | — |
| Shrouded Vest | Evasion | 16 | 28 Dex | — | 128 | — | — | 0.03 | — |
| Rhoahide Coat | Evasion | 22 | 37 Dex | — | 168 | — | — | 0.03 | — |
| Runeforged Rhoahide Coat | Evasion | 22 | 37 Dex | — | 168 | — | — | 0.03 | — |
| Runeforged Studded Vest | Evasion | 26 | 43 Dex | — | 194 | — | — | 0.03 | — |
| Studded Vest | Evasion | 26 | 43 Dex | — | 194 | — | — | 0.03 | — |
| Runeforged Scout's Vest | Evasion | 33 | 54 Dex | — | 240 | — | — | 0.03 | — |
| Scout's Vest | Evasion | 33 | 54 Dex | — | 240 | — | — | 0.03 | — |
| Runeforged Serpentscale Coat | Evasion | 36 | 59 Dex | — | 260 | — | — | 0.03 | — |
| Serpentscale Coat | Evasion | 36 | 59 Dex | — | 260 | — | — | 0.03 | — |
| Corsair Vest | Evasion | 45 | 72 Dex | — | 320 | — | — | 0.03 | — |
| Patchwork Vest | Evasion | 45 | 72 Dex | — | 320 | — | — | 0.03 | — |
| Runeforged Corsair Vest | Evasion | 45 | 72 Dex | — | 320 | — | — | 0.03 | — |
| Hunting Coat | Evasion | 48 | 77 Dex | — | 339 | — | — | 0.03 | — |
| Riding Coat | Evasion | 51 | 82 Dex | — | 359 | — | — | 0.03 | — |
| Runeforged Smuggler Coat | Evasion | 51 | 82 Dex | — | 359 | — | — | 0.03 | — |
| Smuggler Coat | Evasion | 51 | 82 Dex | — | 359 | — | — | 0.03 | — |
| Layered Vest | Evasion | 54 | 86 Dex | — | 379 | — | — | 0.03 | — |
| Runeforged Layered Vest | Evasion | 54 | 86 Dex | — | 364 | — | — | 0.03 | — |
| Runeforged Strider Vest | Evasion | 54 | 86 Dex | — | 379 | — | — | 0.03 | (15-20)% increased Effect of your Mark Skills |
| Strider Vest | Evasion | 54 | 86 Dex | — | 379 | — | — | 0.03 | (15-20)% increased Effect of your Mark Skills |
| Hardleather Coat | Evasion | 58 | 92 Dex | — | 405 | — | — | 0.03 | Gain Deflection Rating equal to (15-20)% of Evasion Rating |
| Runeforged Hardleather Coat | Evasion | 58 | 92 Dex | — | 365 | — | — | 0.03 | Gain Deflection Rating equal to (15-20)% of Evasion Rating |
| Runeforged Runner Vest | Evasion | 59 | 94 Dex | — | 362 | — | — | 0.03 | — |
| Runner Vest | Evasion | 59 | 94 Dex | — | 412 | — | — | 0.03 | — |
| Exquisite Vest | Evasion | 61 | 113 Dex | — | 425 | — | — | 0.03 | Ignore all Movement Penalties from Armour |
| Runeforged Exquisite Vest | Evasion | 61 | 80 Dex/80 Int | — | 187 | 58 | — | 0.03 | Ignore all Movement Penalties from Armour |
| Lizardscale Coat | Evasion | 62 | 98 Dex | — | 432 | — | — | 0.03 | — |
| Runeforged Lizardscale Coat | Evasion | 62 | 98 Dex | — | 345 | — | — | 0.03 | — |
| Runeforged Swiftstalker Coat | Evasion | 65 | 121 Dex | — | 442 | — | — | 0.03 | (20-30)% reduced Slowing Potency of Debuffs on You |
| Swiftstalker Coat | Evasion | 65 | 121 Dex | — | 451 | — | — | 0.03 | (20-30)% reduced Slowing Potency of Debuffs on You |
| Belted Coat | Evasion | 67 | 121 Dex | — | 451 | — | — | 0.03 | Charms applied to you have (15-25)% increased Effect |
| Runeforged Belted Coat | Evasion | 67 | 121 Dex | — | 316 | — | — | 0.03 | Charms applied to you have (15-25)% increased Effect |
| Runeforged Slipstrike Vest | Evasion | 70 | 121 Dex | — | 226 | — | — | 0.03 | — |
| Slipstrike Vest | Evasion | 70 | 121 Dex | — | 519 | — | — | 0.03 | — |
| Adorned Coat | Evasion | 73 | 121 Dex | — | 451 | — | — | 0.03 | You are Immune to Bleeding |
| Runeforged Adorned Coat | Evasion | 73 | 121 Dex | — | 203 | — | — | 0.03 | You are Immune to Bleeding |
| Runeforged Wyrmscale Coat | Evasion | 75 | 121 Dex | — | 298 | — | — | 0.03 | (30-40)% increased Elemental Ailment Threshold |
| Wyrmscale Coat | Evasion | 75 | 121 Dex | — | 451 | — | — | 0.03 | (30-40)% increased Elemental Ailment Threshold |
| Corsair Coat | Evasion | 80 | 121 Dex | — | 451 | — | — | 0.03 | 5% increased Movement Speed |
| Runeforged Corsair Coat | Evasion | 80 | 121 Dex | — | 406 | — | — | 0.03 | 5% increased Movement Speed |
| Hermit Garb | Evasion/Energy Shield | 1 | — | — | 16 | 16 | — | 0.03 | — |
| Runeforged Hermit Garb | Evasion/Energy Shield | 1 | — | — | 16 | 16 | — | 0.03 | — |
| Runeforged Waxed Jacket | Evasion/Energy Shield | 11 | 13 Dex/13 Int | — | 53 | 25 | — | 0.03 | — |
| Waxed Jacket | Evasion/Energy Shield | 11 | 13 Dex/13 Int | — | 53 | 25 | — | 0.03 | — |
| Marabout Garb | Evasion/Energy Shield | 16 | 17 Dex/17 Int | — | 71 | 30 | — | 0.03 | — |
| Runeforged Marabout Garb | Evasion/Energy Shield | 16 | 17 Dex/17 Int | — | 71 | 30 | — | 0.03 | — |
| Runeforged Wayfarer Jacket | Evasion/Energy Shield | 28 | 26 Dex/26 Int | — | 114 | 41 | — | 0.03 | — |
| Wayfarer Jacket | Evasion/Energy Shield | 28 | 26 Dex/26 Int | — | 114 | 41 | — | 0.03 | — |
| Anchorite Garb | Evasion/Energy Shield | 33 | 31 Dex/31 Int | — | 132 | 46 | — | 0.03 | — |
| Runeforged Anchorite Garb | Evasion/Energy Shield | 33 | 31 Dex/31 Int | — | 132 | 46 | — | 0.03 | — |
| Runeforged Scalper's Jacket | Evasion/Energy Shield | 39 | 35 Dex/35 Int | — | 154 | 51 | — | 0.03 | — |
| Scalper's Jacket | Evasion/Energy Shield | 39 | 35 Dex/35 Int | — | 154 | 51 | — | 0.03 | — |
| Ascetic Garb | Evasion/Energy Shield | 45 | 41 Dex/41 Int | — | 176 | 57 | — | 0.03 | — |
| Runeforged Scoundrel Jacket | Evasion/Energy Shield | 45 | 41 Dex/41 Int | — | 176 | 57 | — | 0.03 | — |
| Scoundrel Jacket | Evasion/Energy Shield | 45 | 41 Dex/41 Int | — | 176 | 57 | — | 0.03 | — |
| Oiled Jacket | Evasion/Energy Shield | 48 | 43 Dex/43 Int | — | 187 | 60 | — | 0.03 | — |
| Ascetic Garb | Evasion/Energy Shield | 51 | 45 Dex/45 Int | — | 197 | 63 | — | 0.03 | — |
| Evangelist Garb | Evasion/Energy Shield | 51 | 45 Dex/45 Int | — | 197 | 63 | — | 0.03 | — |
| Runeforged Ascetic Garb | Evasion/Energy Shield | 51 | 45 Dex/45 Int | — | 197 | 63 | — | 0.03 | — |
| Clandestine Jacket | Evasion/Energy Shield | 54 | 48 Dex/48 Int | — | 208 | 65 | — | 0.03 | — |
| Itinerant Jacket | Evasion/Energy Shield | 54 | 48 Dex/48 Int | — | 208 | 65 | — | 0.03 | — |
| Runeforged Clandestine Jacket | Evasion/Energy Shield | 54 | 48 Dex/48 Int | — | 208 | 65 | — | 0.03 | — |
| Runeforged Itinerant Jacket | Evasion/Energy Shield | 54 | 48 Dex/48 Int | — | 192 | 60 | — | 0.03 | — |
| Monastic Garb | Evasion/Energy Shield | 58 | 51 Dex/51 Int | — | 223 | 69 | — | 0.03 | — |
| Runeforged Monastic Garb | Evasion/Energy Shield | 58 | 51 Dex/51 Int | — | 201 | 62 | — | 0.03 | — |
| Hatungo Garb | Evasion/Energy Shield | 59 | 52 Dex/52 Int | — | 226 | 70 | — | 0.03 | — |
| Runeforged Hatungo Garb | Evasion/Energy Shield | 59 | 52 Dex/52 Int | — | 181 | 56 | — | 0.03 | — |
| Reckoner Jacket | Evasion/Energy Shield | 61 | 62 Dex/62 Int | — | 234 | 72 | — | 0.03 | Gain 1 Tailwind when you enter Stealth |
| Runeforged Reckoner Jacket | Evasion/Energy Shield | 61 | 62 Dex/62 Int | — | 199 | 61 | — | 0.03 | Gain 1 Tailwind when you enter Stealth |
| Hawker's Jacket | Evasion/Energy Shield | 62 | 54 Dex/54 Int | — | 237 | 73 | — | 0.03 | — |
| Runeforged Hawker's Jacket | Evasion/Energy Shield | 62 | 54 Dex/54 Int | — | 209 | 64 | — | 0.03 | — |
| Runeforged Sleek Jacket | Evasion/Energy Shield | 65 | 67 Dex/67 Int | — | 114 | 35 | — | 0.03 | — |
| Sleek Jacket | Evasion/Energy Shield | 65 | 67 Dex/67 Int | — | 248 | 76 | — | 0.03 | — |
| Runeforged Umbral Garb | Evasion/Energy Shield | 67 | 67 Dex/67 Int | — | 236 | 72 | — | 0.03 | Gain Accuracy Rating equal to your Intelligence |
| Umbral Garb | Evasion/Energy Shield | 67 | 67 Dex/67 Int | — | 248 | 76 | — | 0.03 | Gain Accuracy Rating equal to your Intelligence |
| Rambler Jacket | Evasion/Energy Shield | 70 | 67 Dex/67 Int | — | 248 | 76 | — | 0.03 | +(7-13)% to Chaos Resistance |
| Runeforged Rambler Jacket | Evasion/Energy Shield | 70 | 67 Dex/67 Int | — | 223 | 68 | — | 0.03 | +(7-13)% to Chaos Resistance |
| Assassin Garb | Evasion/Energy Shield | 73 | 67 Dex/67 Int | — | 285 | 87 | — | 0.03 | — |
| Runeforged Assassin Garb | Evasion/Energy Shield | 73 | 67 Dex/67 Int | — | 124 | 38 | — | 0.03 | — |
| Falconer's Jacket | Evasion/Energy Shield | 75 | 67 Dex/67 Int | — | 248 | 76 | — | 0.03 | 5% increased Movement Speed |
| Runeforged Falconer's Jacket | Evasion/Energy Shield | 75 | 67 Dex/67 Int | — | 186 | 57 | — | 0.03 | 5% increased Movement Speed |
| Austere Garb | Evasion/Energy Shield | 80 | 67 Dex/67 Int | — | 248 | 76 | — | 0.03 | (10-15)% reduced Elemental Ailment Duration on you |
| Runeforged Austere Garb | Evasion/Energy Shield | 80 | 67 Dex/67 Int | — | 246 | 75 | — | 0.03 | (10-15)% reduced Elemental Ailment Duration on you |

<details><summary>Hidden / special bases (76)</summary>

| Name | Sub-type | Level | Requires | Armour | Evasion | ES | Block % | Move pen. | Implicit |
|---|---|---|---|---|---|---|---|---|---|
| Runeforged Fur Plate | Armour | 38 | 61 Str | 275 | — | — | — | 0.05 | — |
| Runemastered Iron Cuirass | Armour | 38 | 61 Str | 260 | — | — | — | 0.05 | — |
| Runemastered Maraketh Cuirass | Armour | 38 | 61 Str | 275 | — | — | — | 0.05 | — |
| Runemastered Raider Plate | Armour | 38 | 61 Str | 61 | — | — | — | 0.05 | — |
| Runemastered Rusted Cuirass | Armour | 38 | 61 Str | 244 | — | — | — | 0.05 | — |
| Runemastered Steel Plate | Armour | 40 | 65 Str | 271 | — | — | — | 0.05 | — |
| Runemastered Full Plate | Armour | 45 | 72 Str | 231 | — | — | — | 0.05 | — |
| Runemastered Vaal Cuirass | Armour | 55 | 87 Str | 340 | — | — | — | 0.05 | — |
| Runemastered Mail Vestments | Armour/Energy Shield | 38 | 35 Str/35 Int | 118 | — | 35 | — | 0.04 | — |
| Runemastered Pilgrim Vestments | Armour/Energy Shield | 38 | 35 Str/35 Int | 202 | — | 60 | — | 0.04 | — |
| Runemastered Shaman Mantle | Armour/Energy Shield | 38 | 35 Str/35 Int | 141 | — | 42 | — | 0.04 | — |
| Ornate Ringmail | Armour/Energy Shield | 43 | 45 Str/45 Int | 749 | — | 220 | — | 0.04 | — |
| Runemastered Cleric Vestments | Armour/Energy Shield | 55 | 49 Str/49 Int | 187 | — | 53 | — | 0.04 | — |
| Runemastered Ironclad Vestments | Armour/Energy Shield | 55 | 49 Str/49 Int | 210 | — | 60 | — | 0.04 | — |
| Runemastered Ornate Ringmail | Armour/Energy Shield | 55 | 57 Str/57 Int | 725 | — | 206 | — | 0.04 | — |
| Runemastered Sacrificial Mantle | Armour/Energy Shield | 55 | 49 Str/49 Int | 210 | — | 60 | — | 0.04 | — |
| Runemastered Gilded Vestments | Armour/Energy Shield | 65 | 57 Str/57 Int | 218 | — | 61 | — | 0.04 | — |
| Runemastered Tideseer Mantle | Armour/Energy Shield | 65 | 57 Str/57 Int | 55 | — | 15 | — | 0.04 | — |
| Ancient Mail | Armour/Energy Shield | 70 | 67 Str/67 Int | 273 | — | 76 | — | 0.04 | — |
| Runemastered Ancient Mail | Armour/Energy Shield | 70 | 67 Str/67 Int | 218 | — | 61 | — | 0.04 | — |
| Runemastered Corvus Mantle | Armour/Energy Shield | 70 | 67 Str/67 Int | 218 | — | 61 | — | 0.04 | +(20-30) to Spirit |
| Runemastered Revered Vestments | Armour/Energy Shield | 70 | 67 Str/67 Int | 232 | — | 64 | — | 0.04 | (30-50)% increased effect of Arcane Surge on you / Immune to Curses |
| Runemastered Revered Vestments | Armour/Energy Shield | 70 | 57 Str/85 Int | 199 | — | 88 | — | 0.04 | (10-15)% increased Energy Shield Recharge Rate / Immune to Curses |
| Runemastered Revered Vestments | Armour/Energy Shield | 70 | 67 Str/67 Int | 164 | — | 45 | — | 0.04 | Immune to Curses |
| Runemastered Chain Mail | Armour/Evasion | 38 | 35 Str/35 Dex | 151 | 135 | — | — | 0.04 | — |
| Runemastered Rogue Armour | Armour/Evasion | 38 | 35 Str/35 Dex | 118 | 105 | — | — | 0.04 | — |
| Runemastered Vagabond Armour | Armour/Evasion | 38 | 35 Str/35 Dex | 143 | 128 | — | — | 0.04 | — |
| Runemastered Cloaked Mail | Armour/Evasion | 40 | 36 Str/36 Dex | 114 | 102 | — | — | 0.04 | — |
| Runemastered Explorer Armour | Armour/Evasion | 55 | 49 Str/49 Dex | 199 | 180 | — | — | 0.04 | — |
| Runemastered Knight Armour | Armour/Evasion | 55 | 49 Str/49 Dex | 175 | 159 | — | — | 0.04 | — |
| Runemastered Scale Mail | Armour/Evasion | 55 | 49 Str/49 Dex | 187 | 170 | — | — | 0.04 | — |
| Maji Platemail | Armour/Evasion | 65 | 67 Str/67 Dex | 303 | 276 | — | — | 0.04 | — |
| Runemastered Ancestral Mail | Armour/Evasion | 65 | 57 Str/57 Dex | 191 | 174 | — | — | 0.04 | — |
| Runemastered Heroic Armour | Armour/Evasion | 65 | 67 Str/67 Dex | 136 | 124 | — | — | 0.04 | +(60-80) to maximum Life |
| Runemastered Garment | Armour/Evasion/Energy Shield | 38 | — | — | — | — | — | — | — |
| Runemastered Grand Regalia | Armour/Evasion/Energy Shield | 65 | 41 Str/41 Dex/41 Int | 145 | 132 | 40 | — | 0.04 | — |
| Runemastered Grasping Mail | Armour/Evasion/Energy Shield | 65 | 112 Str | 421 | — | — | — | 0.04 | Can roll Ring Modifiers / Catalysts can be applied to this item |
| Runemastered Grasping Mail | Armour/Evasion/Energy Shield | 65 | 112 Dex | — | 384 | — | — | 0.03 | Can roll Ring Modifiers / Catalysts can be applied to this item |
| Runemastered Grasping Mail | Armour/Evasion/Energy Shield | 65 | 112 Int | — | — | 117 | — | 0.04 | Can roll Ring Modifiers / Catalysts can be applied to this item |
| Runemastered Grasping Mail | Armour/Evasion/Energy Shield | 65 | 41 Str/41 Dex/41 Int | 136 | 124 | 38 | — | 0.04 | Can roll Ring Modifiers / Catalysts can be applied to this item |
| Runemastered Sacrificial Regalia | Armour/Evasion/Energy Shield | 65 | 72 Str/72 Dex/72 Int | 136 | 124 | 38 | — | 0.03 | +1 to Level of all Corrupted Skill Gems |
| Runemastered Bone Raiment | Energy Shield | 38 | 61 Int | — | — | 46 | — | 0.03 | — |
| Runemastered Feathered Robe | Energy Shield | 38 | 61 Int | — | — | 55 | — | 0.03 | — |
| Runemastered Hexer's Robe | Energy Shield | 38 | 61 Int | — | — | 64 | — | 0.03 | — |
| Runemastered Keth Raiment | Energy Shield | 38 | 61 Int | — | — | 73 | — | 0.03 | — |
| Runemastered Silk Robe | Energy Shield | 38 | 61 Int | — | — | 27 | — | 0.03 | — |
| Runemastered Tattered Robe | Energy Shield | 38 | 61 Int | — | — | 9 | — | 0.03 | — |
| Runemastered Altar Robe | Energy Shield | 55 | 87 Int | — | — | 72 | — | 0.03 | — |
| Runemastered Elementalist Robe | Energy Shield | 55 | 87 Int | — | — | 96 | — | 0.03 | — |
| Runemastered Votive Raiment | Energy Shield | 55 | 87 Int | — | — | 48 | — | 0.03 | — |
| Runemastered Scholar's Raiment | Energy Shield | 65 | 103 Int | — | — | 124 | — | 0.03 | — |
| Runemastered Havoc Raiment | Energy Shield | 70 | 121 Int | — | — | 96 | — | 0.03 | — |
| Runemastered Arcane Raiment | Energy Shield | 75 | 121 Int | — | — | 124 | — | 0.03 | (40-50)% increased Mana Regeneration Rate |
| Runemastered Leather Vest | Evasion | 38 | 61 Dex | — | 82 | — | — | 0.03 | — |
| Runemastered Pathfinder Coat | Evasion | 38 | 61 Dex | — | 219 | — | — | 0.03 | — |
| Runemastered Quilted Vest | Evasion | 38 | 61 Dex | — | 178 | — | — | 0.03 | — |
| Runemastered Rhoahide Coat | Evasion | 38 | 61 Dex | — | 219 | — | — | 0.03 | — |
| Runemastered Shrouded Vest | Evasion | 38 | 61 Dex | — | 164 | — | — | 0.03 | — |
| Runemastered Studded Vest | Evasion | 40 | 65 Dex | — | 301 | — | — | 0.03 | — |
| Runemastered Scout's Vest | Evasion | 55 | 87 Dex | — | 270 | — | — | 0.03 | — |
| Runemastered Serpentscale Coat | Evasion | 55 | 87 Dex | — | 385 | — | — | 0.03 | — |
| Runemastered Smuggler Coat | Evasion | 65 | 103 Dex | — | 406 | — | — | 0.03 | — |
| Runemastered Exquisite Vest | Evasion | 70 | 121 Dex | — | 338 | — | — | 0.03 | — |
| Runemastered Strider Vest | Evasion | 70 | 103 Dex | — | 384 | — | — | 0.03 | — |
| Runemastered Adorned Coat | Evasion | 80 | 121 Dex | — | 361 | — | — | 0.03 | (30-40)% increased Elemental Ailment Threshold |
| Runemastered Hermit Garb | Evasion/Energy Shield | 38 | 35 Dex/35 Int | — | 135 | 45 | — | 0.03 | — |
| Runemastered Marabout Garb | Evasion/Energy Shield | 38 | 35 Dex/35 Int | — | 90 | 30 | — | 0.03 | — |
| Runemastered Waxed Jacket | Evasion/Energy Shield | 38 | 35 Dex/35 Int | — | 113 | 38 | — | 0.03 | — |
| Runemastered Wayfarer Jacket | Evasion/Energy Shield | 40 | 36 Dex/36 Int | — | 134 | 44 | — | 0.03 | — |
| Runemastered Anchorite Garb | Evasion/Energy Shield | 55 | 49 Dex/49 Int | — | 138 | 43 | — | 0.03 | — |
| Runemastered Scalper's Jacket | Evasion/Energy Shield | 55 | 49 Dex/49 Int | — | 170 | 53 | — | 0.03 | — |
| Runemastered Torment Jacket | Evasion/Energy Shield | 65 | 67 Dex/67 Int | — | 223 | 68 | — | 0.03 | Gain 1 Tailwind when you enter Stealth |
| Primal Markings | Evasion/Energy Shield | 70 | 67 Dex/67 Int | — | 268 | 82 | — | 0.03 | — |
| Runeforged Primal Markings | Evasion/Energy Shield | 70 | 67 Dex/67 Int | — | 236 | 72 | — | 0.03 | — |
| Runemastered Assassin Garb | Evasion/Energy Shield | 73 | 67 Dex/67 Int | — | 223 | 68 | — | 0.03 | 5% increased Movement Speed |
| Runemastered Primal Markings | Evasion/Energy Shield | 80 | 67 Dex/67 Int | — | 223 | 68 | — | 0.03 | — |

</details>

## Craftable affixes (80 groups)

Computed from `ModItem.lua`: a mod is listed if, for at least one normal base in this category, the first `weightKey` matching the base's tags has a weight above 0 (the same rule the game uses). Essence-only or zero-weight mods are excluded.

| Type | Group | Tiers | Level | Highest tier text |
|---|---|---|---|---|
| Prefix | ArcaneSurgeEffect | 4 | 24–79 | (33-39)% increased effect of Arcane Surge on you |
| Prefix | BaseSpirit | 8 | 16–78 | +(57-61) to Spirit |
| Prefix | ColdDamage | 9 | 1–75 | Adds (21-24) to (32-37) Cold damage to Attacks |
| Prefix | ColdDamagePercentage | 6 | 8–75 | (35-40)% increased Cold Damage |
| Prefix | CurseEffectiveness | 4 | 31–77 | (10-12)% increased Curse Magnitudes |
| Prefix | FireDamage | 9 | 1–75 | Adds (25-29) to (37-45) Fire damage to Attacks |
| Prefix | FireDamagePercentage | 6 | 8–75 | (35-40)% increased Fire Damage |
| Prefix | IncreasedAccuracy | 8 | 1–67 | +(347-450) to Accuracy Rating |
| Prefix | IncreasedChaosDamage | 6 | 8–75 | (35-40)% increased Chaos Damage |
| Prefix | IncreasedLife | 13 | 1–80 | +(225-250) to maximum Life |
| Prefix | IncreasedMana | 12 | 1–75 | +(165-179) to maximum Mana |
| Prefix | ItemFoundRarityIncreasePrefix | 3 | 10–47 | (16-19)% increased Rarity of Items found |
| Prefix | LightningDamage | 9 | 1–75 | Adds (1-4) to (60-71) Lightning damage to Attacks |
| Prefix | LightningDamagePercentage | 6 | 8–75 | (35-40)% increased Lightning Damage |
| Prefix | LocalArmourAndEnergyShield | 8 | 2–75 | (101-110)% increased Armour and Energy Shield |
| Prefix | LocalArmourAndEvasion | 8 | 2–75 | (101-110)% increased Armour and Evasion |
| Prefix | LocalArmourAndEvasionAndEnergyShield | 8 | 2–75 | (101-110)% increased Armour, Evasion and Energy Shield |
| Prefix | LocalBaseArmourAndEnergyShield | 8 | 1–75 | +(150-170) to Armour / +(43-48) to maximum Energy Shield |
| Prefix | LocalBaseArmourAndEvasionRating | 8 | 1–75 | +(150-170) to Armour / +(142-161) to Evasion Rating |
| Prefix | LocalBaseEvasionRatingAndEnergyShield | 8 | 1–75 | +(142-161) to Evasion Rating / +(43-48) to maximum Energy Shield |
| Prefix | LocalEnergyShield | 11 | 1–79 | +(91-96) to maximum Energy Shield |
| Prefix | LocalEnergyShieldPercent | 8 | 2–75 | (101-110)% increased Energy Shield |
| Prefix | LocalEvasionAndEnergyShield | 8 | 2–75 | (101-110)% increased Evasion and Energy Shield |
| Prefix | LocalEvasionRating | 11 | 1–79 | +(262-300) to Evasion Rating |
| Prefix | LocalEvasionRatingIncreasePercent | 8 | 2–75 | (101-110)% increased Evasion Rating |
| Prefix | LocalIncreasedArmourAndBase | 6 | 8–78 | +(76-95) to Armour / (39-42)% increased Armour |
| Prefix | LocalIncreasedArmourAndEnergyShieldAndBase | 6 | 8–78 | +(42-52) to Armour / +(13-15) to maximum Energy Shield / (39-42)% increased Armour and Energy Shield |
| Prefix | LocalIncreasedArmourAndEnergyShieldAndLife | 6 | 8–78 | (39-42)% increased Armour and Energy Shield / +(42-49) to maximum Life |
| Prefix | LocalIncreasedArmourAndEvasionAndBase | 6 | 8–78 | +(42-52) to Armour / +(40-50) to Evasion Rating / (39-42)% increased Armour and Evasion |
| Prefix | LocalIncreasedArmourAndEvasionAndLife | 6 | 8–78 | (39-42)% increased Armour and Evasion / +(42-49) to maximum Life |
| Prefix | LocalIncreasedArmourAndLife | 6 | 8–78 | (39-42)% increased Armour / +(42-49) to maximum Life |
| Prefix | LocalIncreasedEnergyShieldAndBase | 6 | 8–78 | +(26-30) to maximum Energy Shield / (39-42)% increased Energy Shield |
| Prefix | LocalIncreasedEnergyShieldAndLife | 6 | 8–78 | (39-42)% increased Energy Shield / +(42-49) to maximum Life |
| Prefix | LocalIncreasedEvasionAndBase | 6 | 8–78 | +(71-90) to Evasion Rating / (39-42)% increased Evasion Rating |
| Prefix | LocalIncreasedEvasionAndEnergyShieldAndBase | 6 | 8–78 | +(40-50) to Evasion Rating / +(13-15) to maximum Energy Shield / (39-42)% increased Evasion and Energy Shield |
| Prefix | LocalIncreasedEvasionAndEnergyShieldAndLife | 6 | 8–78 | (39-42)% increased Evasion and Energy Shield / +(42-49) to maximum Life |
| Prefix | LocalIncreasedEvasionAndLife | 6 | 8–78 | (39-42)% increased Evasion Rating / +(42-49) to maximum Life |
| Prefix | LocalPhysicalDamageReductionRating | 11 | 1–79 | +(278-310) to Armour |
| Prefix | LocalPhysicalDamageReductionRatingPercent | 8 | 2–75 | (101-110)% increased Armour |
| Prefix | MinionDamage | 8 | 13–82 | Minions deal (28-31)% increased Damage |
| Prefix | MinionLife | 6 | 18–75 | Minions have (27-30)% increased maximum Life |
| Prefix | PhysicalDamage | 9 | 1–75 | Adds (12-19) to (22-32) Physical Damage to Attacks |
| Prefix | SpellDamage | 8 | 9–82 | (35-39)% increased Spell Damage |
| Prefix | SpellManaCostEfficiency | 6 | 12–77 | (23-26)% increased Mana Cost Efficiency of Spells |
| Prefix | ThornsPhysicalDamage | 7 | 1–74 | (101-151) to (152-220) Physical Thorns damage |
| Suffix | AllAttributes | 4 | 1–33 | +(11-13) to all Attributes |
| Suffix | AllResistances | 5 | 12–68 | +(15-16)% to all Elemental Resistances |
| Suffix | ArmourAppliesToElementalDamage | 6 | 1–81 | +(44-50)% of Armour also applies to Elemental Damage |
| Suffix | ChaosResistance | 6 | 16–81 | +(24-27)% to Chaos Resistance |
| Suffix | ColdResistance | 8 | 1–82 | +(41-45)% to Cold Resistance |
| Suffix | Dexterity | 8 | 1–74 | +(31-33) to Dexterity |
| Suffix | EnergyShieldRegeneration | 3 | 48–81 | (24-27)% increased Energy Shield Recharge Rate |
| Suffix | EvasionAppliesToDeflection | 6 | 1–81 | Gain Deflection Rating equal to (24-26)% of Evasion Rating |
| Suffix | FireResistance | 8 | 1–82 | +(41-45)% to Fire Resistance |
| Suffix | GlobalIncreaseSpellSkillGemLevel | 1 | 45–45 | +1 to Level of all Spell Skills |
| Suffix | IncreasedCastSpeed | 5 | 1–60 | (19-20)% increased Cast Speed |
| Suffix | Intelligence | 8 | 1–74 | +(31-33) to Intelligence |
| Suffix | ItemFoundRarityIncrease | 3 | 3–40 | (15-18)% increased Rarity of Items found |
| Suffix | LifeGainedFromEnemyDeath | 6 | 1–55 | Gain (41-53) Life per enemy killed |
| Suffix | LifeLeechPermyriad | 2 | 21–38 | Leech (7-7.9)% of Physical Attack Damage as Life |
| Suffix | LifeRegeneration | 11 | 1–81 | (33.1-36) Life Regeneration per second |
| Suffix | LightRadiusAndManaRegeneration | 3 | 8–30 | (18-22)% increased Mana Regeneration Rate / 15% increased Light Radius |
| Suffix | LightningResistance | 8 | 1–82 | +(41-45)% to Lightning Resistance |
| Suffix | LocalAttributeRequirements | 5 | 24–60 | 35% reduced Attribute Requirements |
| Suffix | ManaGainedFromEnemyDeath | 6 | 1–56 | Gain (21-27) Mana per enemy killed |
| Suffix | ManaLeechPermyriad | 2 | 21–38 | Leech (6-6.9)% of Physical Attack Damage as Mana |
| Suffix | ManaRegeneration | 6 | 1–79 | (60-69)% increased Mana Regeneration Rate |
| Suffix | MinionAttackSpeedAndCastSpeed | 4 | 31–80 | Minions have (9-10)% increased Attack and Cast Speed |
| Suffix | MinionCriticalStrikeChanceIncrease | 6 | 18–81 | Minions have (45-52)% increased Critical Hit Chance |
| Suffix | MinionCriticalStrikeMultiplier | 6 | 17–80 | Minions have (31-35)% increased Critical Damage Bonus |
| Suffix | MinionElementalResistance | 6 | 22–73 | Minions have +(23-25)% to all Elemental Resistances |
| Suffix | ReducedBleedDuration | 5 | 21–76 | (56-60)% reduced Duration of Bleeding on You |
| Suffix | ReducedBurnDuration | 5 | 21–76 | (56-60)% reduced Ignite Duration on you |
| Suffix | ReducedPoisonDuration | 5 | 21–76 | (56-60)% reduced Poison Duration on you |
| Suffix | RemnantPickupRadiusIncrease | 5 | 26–76 | Remnants can be collected from (44-51)% further away |
| Suffix | SpellAreaOfEffectPercent | 3 | 23–69 | Spell Skills have (12-14)% increased Area of Effect |
| Suffix | SpellCriticalStrikeChance | 6 | 18–81 | (22-25)% increased Critical Hit Chance for Spells |
| Suffix | SpellCriticalStrikeMultiplier | 6 | 17–80 | (26-29)% increased Critical Spell Damage Bonus |
| Suffix | Strength | 8 | 1–74 | +(31-33) to Strength |
| Suffix | StunThreshold | 10 | 1–72 | +(254-304) to Stun Threshold |

## Uniques (72)

| Unique | Base | Source | League |
|---|---|---|---|
| Apron of Emiran | Hermit Garb | — | — |
| Ashrend | Pathfinder Coat | — | — |
| Atziri's Splendour | Sacrificial Regalia | Drops from Atziri's Vault in Vaal Temple | Fate of the Vaal |
| Belly of the Beast | Explorer Armour | — | — |
| Bitterbloom | Feathered Robe | — | — |
| Blackbraid | Fur Plate | — | — |
| Bramblejack | Rusted Cuirass | — | — |
| Briskwrap | Rhoahide Coat | — | — |
| Bristleboar | Leather Vest | — | — |
| Cloak of Defiance | Havoc Raiment | — | Dawn of the Hunt |
| Cloak of Flame | Silk Robe | — | — |
| Coat of Red | Chain Mail | — | — |
| Cospri's Will | Assassin Garb | — | Rise of the Abyssal |
| Couture of Crimson | Gilded Vestments | — | — |
| Decree of Loyalty | Ancient Mail | — | Runes of Aldur |
| Doryani's Prototype | Scale Mail | — | — |
| Dustbloom | Studded Vest | — | — |
| Edyrn's Tusks | Iron Cuirass | — | — |
| Enfolding Dawn | Pilgrim Vestments | — | — |
| Forgotten Warden | Primal Markings | — | Runes of Aldur |
| Foxshade | Quilted Vest | — | — |
| Geofri's Sanctuary | Revered Vestments | — | Runes of Aldur |
| Ghostwrithe | Tattered Robe | — | — |
| Gloamgown | Elementalist Robe | — | Dawn of the Hunt |
| Gloomform | Waxed Jacket | — | — |
| Greed's Embrace | Vaal Cuirass | — | — |
| Hyrri's Ire | Adorned Coat | — | Dawn of the Hunt |
| Icetomb | Mail Vestments | — | — |
| Irongrasp | Vagabond Armour | — | — |
| Kaom's Heart | Conqueror Plate | — | — |
| Kingsguard | Full Plate | — | — |
| Lightning Coil | Ancestral Mail | — | Rise of the Abyssal |
| Morior Invictus | Grand Regalia | Drops from Arbiter of Ash in The Burning Monolith | — |
| Necromantle | Bone Raiment | — | — |
| Pariah's Embrace | Cloaked Mail | — | — |
| Perfidy | Knight Armour | Drops from Kosis, The Revelation | — |
| Pragmatism | Explorer Armour | Drops from The King in the Mists in Crux of Nothingness | — |
| Prayers for Rain | Keth Raiment | — | — |
| Quatl's Molt | Serpentscale Coat | — | — |
| Queen of the Forest | Smuggler Coat | — | — |
| Redflare Conduit | Anchorite Garb | — | — |
| Reverie | Shaman Mantle | — | — |
| Sacrosanctum | Corvus Mantle | — | Dawn of the Hunt |
| Sands of Silk | Shrouded Vest | — | Dawn of the Hunt |
| Sierran Inheritance | Marabout Garb | — | — |
| Silks of Veneration | Enlightened Robe | — | Dawn of the Hunt |
| Skin of the Loyal | Garment | Drops from Xesht, We That Are One in Twisted Domain | — |
| Soul Mantle | Sacrificial Mantle | — | Dawn of the Hunt |
| Tabula Rasa | Garment | — | Dawn of the Hunt |
| Temporalis | Silk Robe | Drops from Zarokh, the Temporal | — |
| Tetzlapokal's Desire | Votive Raiment | — | — |
| The Auspex | Exquisite Vest | — | Runes of Aldur |
| The Barrow Dweller | Rogue Armour | — | — |
| The Black Doubt | Hexer's Robe | — | — |
| The Brass Dome | Champion Cuirass | — | — |
| The Coming Calamity | Heroic Armour | — | Dawn of the Hunt |
| The Covenant | Altar Robe | — | — |
| The Dancing Mirage | Wayfarer Jacket | — | — |
| The Fallen Formation | Lamellar Mail | No longer obtainable | Dawn of the Hunt |
| The Mutable Star | Cleric Vestments | — | Dawn of the Hunt |
| The Rat Cage | Scout's Vest | — | — |
| The Road Warrior | Raider Plate | No longer obtainable | — |
| The Sunken Vessel | Knight Armour | — | Runes of Aldur |
| The Unleashed | Revered Vestments | — | Runes of Aldur |
| Titanrot Cataphract | Maraketh Cuirass | — | — |
| Vis Mortis | Scholar's Raiment | — | Dawn of the Hunt |
| Voll's Protector | {variant:1}Ironclad Vestments | — | — |
| Wandering Reliquary | Steel Plate | — | — |
| Waveshaper | Tideseer Mantle | — | Dawn of the Hunt |
| Widow's Reign | Knight Armour | — | Dawn of the Hunt |
| Yriel's Fostering | Strider Vest | — | Dawn of the Hunt |
| Zerphi's Serape | Scalper's Jacket | — | Dawn of the Hunt |
