# Shields

[← Back to index](../../README.md)


**Data file:** [`src/Data/Bases/shield.lua`](../../../src/Data/Bases/shield.lua)  
**Uniques file:** [`src/Data/Uniques/shield.lua`](../../../src/Data/Uniques/shield.lua)  
**Export source:** [`src/Export/Bases/shield.txt`](../../../src/Export/Bases/shield.txt)

## Summary

- **202** base types (166 normal, 36 hidden/special such as unique-only, Runeforged or Demigod bases).
- **30** uniques defined.
- Item types: `Shield` / `Armour` ×58, `Shield` / `Evasion` ×51, `Shield` / `Armour/Evasion` ×46, `Shield` / `Armour/Energy Shield` ×45, `Shield` ×2
- Base families (region tags): karui ×24, ezomyte ×20, maraketh ×20, vaal ×16, oriath ×8, thebeast ×4

## How PoB handles it

Shields have `BlockChance` in their `armour` table. Armour-type shields grant **Raise Shield**, evasion bucklers grant **Parry**. Some gems require `Any Shield`, `Armoured Shield` or `Dagger & Parrying Shield`.

Skills granted by base implicits: **Raise Shield** (103), **Parry** (97)

## Base types

| Name | Sub-type | Level | Requires | Armour | Evasion | ES | Block % | Move pen. | Implicit |
|---|---|---|---|---|---|---|---|---|---|
| Golden Shield | Shield | 1 | — | — | — | — | 25 | 0.03 | — |
| Golden Flame | Shield | 15 | — | — | — | — | 25 | — | +(11-19)% to Chaos Resistance |
| Runeforged Splintered Tower Shield | Armour | 1 | — | 18 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Splintered Tower Shield | Armour | 1 | — | 18 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Painted Tower Shield | Armour | 6 | 11 Str | 33 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runeforged Painted Tower Shield | Armour | 6 | 11 Str | 33 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Braced Tower Shield | Armour | 12 | 19 Str | 50 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runeforged Braced Tower Shield | Armour | 12 | 19 Str | 50 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Barricade Tower Shield | Armour | 16 | 25 Str | 62 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runeforged Barricade Tower Shield | Armour | 16 | 25 Str | 62 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Effigial Tower Shield | Armour | 21 | 32 Str | 76 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runeforged Effigial Tower Shield | Armour | 21 | 32 Str | 76 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Rampart Tower Shield | Armour | 28 | 42 Str | 96 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runeforged Rampart Tower Shield | Armour | 28 | 42 Str | 96 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Heraldric Tower Shield | Armour | 33 | 48 Str | 111 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runeforged Heraldric Tower Shield | Armour | 33 | 48 Str | 111 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runeforged Stone Tower Shield | Armour | 36 | 52 Str | 119 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Stone Tower Shield | Armour | 36 | 52 Str | 119 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Aged Tower Shield | Armour | 45 | 64 Str | 145 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Crucible Tower Shield | Armour | 45 | 64 Str | 145 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runeforged Crucible Tower Shield | Armour | 45 | 64 Str | 145 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Metalworked Tower Shield | Armour | 48 | 69 Str | 154 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Ancestor Tower Shield | Armour | 50 | 71 Str | 160 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runeforged Ancestor Tower Shield | Armour | 50 | 71 Str | 160 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Cultist Tower Shield | Armour | 51 | 73 Str | 163 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Bulwark Tower Shield | Armour | 54 | 77 Str | 171 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Phalanx Tower Shield | Armour | 54 | 77 Str | 171 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runeforged Bulwark Tower Shield | Armour | 54 | 77 Str | 144 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runeforged Phalanx Tower Shield | Armour | 54 | 77 Str | 171 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Defiant Tower Shield | Armour | 58 | 82 Str | 183 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runeforged Defiant Tower Shield | Armour | 58 | 82 Str | 165 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Noble Tower Shield | Armour | 59 | 83 Str | 186 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runeforged Noble Tower Shield | Armour | 59 | 83 Str | 171 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Blacksteel Tower Shield | Armour | 61 | 86 Str | 192 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Goldworked Tower Shield | Armour | 61 | 86 Str | 192 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runeforged Blacksteel Tower Shield | Armour | 61 | 86 Str | 153 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runeforged Goldworked Tower Shield | Armour | 61 | 86 Str | 153 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Royal Tower Shield | Armour | 65 | 91 Str | 203 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runeforged Royal Tower Shield | Armour | 65 | 91 Str | 193 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Fortress Tower Shield | Armour | 70 | 99 Str | 223 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runeforged Fortress Tower Shield | Armour | 70 | 99 Str | 156 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runeforged Vaal Tower Shield | Armour | 75 | 107 Str | 221 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Vaal Tower Shield | Armour | 75 | 107 Str | 244 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runeforged Tawhoan Tower Shield | Armour | 80 | 115 Str | 112 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Tawhoan Tower Shield | Armour | 80 | 115 Str | 264 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Blazon Crest Shield | Armour/Energy Shield | 1 | — | 10 | — | 6 | 25 | 0.015 | Grants Skill: Raise Shield |
| Runeforged Blazon Crest Shield | Armour/Energy Shield | 1 | — | 10 | — | 6 | 25 | 0.015 | Grants Skill: Raise Shield |
| Runeforged Sigil Crest Shield | Armour/Energy Shield | 7 | 8 Str/8 Int | 20 | — | 9 | 25 | 0.015 | Grants Skill: Raise Shield |
| Sigil Crest Shield | Armour/Energy Shield | 7 | 8 Str/8 Int | 20 | — | 9 | 25 | 0.015 | Grants Skill: Raise Shield |
| Emblem Crest Shield | Armour/Energy Shield | 16 | 15 Str/15 Int | 34 | — | 12 | 25 | 0.015 | Grants Skill: Raise Shield |
| Runeforged Emblem Crest Shield | Armour/Energy Shield | 16 | 15 Str/15 Int | 34 | — | 12 | 25 | 0.015 | Grants Skill: Raise Shield |
| Jingling Crest Shield | Armour/Energy Shield | 28 | 23 Str/23 Int | 53 | — | 17 | 25 | 0.015 | Grants Skill: Raise Shield |
| Runeforged Jingling Crest Shield | Armour/Energy Shield | 28 | 23 Str/23 Int | 53 | — | 17 | 25 | 0.015 | Grants Skill: Raise Shield |
| Runeforged Sectarian Crest Shield | Armour/Energy Shield | 33 | 27 Str/27 Int | 61 | — | 19 | 25 | 0.015 | Grants Skill: Raise Shield |
| Sectarian Crest Shield | Armour/Energy Shield | 33 | 27 Str/27 Int | 61 | — | 19 | 25 | 0.015 | Grants Skill: Raise Shield |
| Omen Crest Shield | Armour/Energy Shield | 36 | 30 Str/30 Int | 66 | — | 20 | 25 | 0.015 | Grants Skill: Raise Shield |
| Runeforged Omen Crest Shield | Armour/Energy Shield | 36 | 30 Str/30 Int | 66 | — | 20 | 25 | 0.015 | Grants Skill: Raise Shield |
| Painted Crest Shield | Armour/Energy Shield | 45 | 36 Str/36 Int | 80 | — | 23 | 25 | 0.015 | Grants Skill: Raise Shield |
| Runeforged Wayward Crest Shield | Armour/Energy Shield | 45 | 36 Str/36 Int | 80 | — | 23 | 25 | 0.015 | Grants Skill: Raise Shield |
| Wayward Crest Shield | Armour/Energy Shield | 45 | 36 Str/36 Int | 80 | — | 23 | 25 | 0.015 | Grants Skill: Raise Shield |
| Engraved Crest Shield | Armour/Energy Shield | 48 | 38 Str/38 Int | 85 | — | 24 | 25 | 0.015 | Grants Skill: Raise Shield |
| Runeforged Seer Crest Shield | Armour/Energy Shield | 50 | 39 Str/39 Int | 88 | — | 25 | 25 | 0.015 | Grants Skill: Raise Shield |
| Seer Crest Shield | Armour/Energy Shield | 50 | 39 Str/39 Int | 88 | — | 25 | 25 | 0.015 | Grants Skill: Raise Shield |
| Descry Crest Shield | Armour/Energy Shield | 51 | 40 Str/40 Int | 89 | — | 26 | 25 | 0.015 | Grants Skill: Raise Shield |
| Dekharan Crest Shield | Armour/Energy Shield | 54 | 42 Str/42 Int | 94 | — | 27 | 25 | 0.015 | Grants Skill: Raise Shield |
| Runeforged Dekharan Crest Shield | Armour/Energy Shield | 54 | 42 Str/42 Int | 79 | — | 22 | 25 | 0.015 | Grants Skill: Raise Shield |
| Runeforged Stoic Crest Shield | Armour/Energy Shield | 54 | 42 Str/42 Int | 94 | — | 27 | 25 | 0.015 | Grants Skill: Raise Shield |
| Stoic Crest Shield | Armour/Energy Shield | 54 | 42 Str/42 Int | 94 | — | 27 | 25 | 0.015 | Grants Skill: Raise Shield |
| Empyreal Crest Shield | Armour/Energy Shield | 57 | 45 Str/45 Int | 99 | — | 28 | 25 | 0.015 | Grants Skill: Raise Shield |
| Runeforged Empyreal Crest Shield | Armour/Energy Shield | 57 | 45 Str/45 Int | 89 | — | 25 | 25 | 0.015 | Grants Skill: Raise Shield |
| Quartered Crest Shield | Armour/Energy Shield | 59 | 46 Str/46 Int | 102 | — | 29 | 25 | 0.015 | Grants Skill: Raise Shield |
| Runeforged Quartered Crest Shield | Armour/Energy Shield | 59 | 46 Str/46 Int | 94 | — | 26 | 25 | 0.015 | Grants Skill: Raise Shield |
| Deified Crest Shield | Armour/Energy Shield | 61 | 48 Str/48 Int | 105 | — | 29 | 25 | 0.015 | Grants Skill: Raise Shield |
| Runeforged Deified Crest Shield | Armour/Energy Shield | 61 | 48 Str/48 Int | 84 | — | 24 | 25 | 0.015 | Grants Skill: Raise Shield |
| Glowering Crest Shield | Armour/Energy Shield | 62 | 48 Str/48 Int | 107 | — | 30 | 25 | 0.015 | Grants Skill: Raise Shield |
| Runeforged Glowering Crest Shield | Armour/Energy Shield | 62 | 48 Str/48 Int | 86 | — | 24 | 25 | 0.015 | Grants Skill: Raise Shield |
| Intricate Crest Shield | Armour/Energy Shield | 65 | 50 Str/50 Int | 112 | — | 31 | 25 | 0.015 | Grants Skill: Raise Shield |
| Runeforged Intricate Crest Shield | Armour/Energy Shield | 65 | 50 Str/50 Int | 106 | — | 29 | 25 | 0.015 | Grants Skill: Raise Shield |
| Runeforged Sekheman Crest Shield | Armour/Energy Shield | 70 | 54 Str/54 Int | 86 | — | 24 | 25 | 0.015 | Grants Skill: Raise Shield |
| Sekheman Crest Shield | Armour/Energy Shield | 70 | 54 Str/54 Int | 123 | — | 34 | 25 | 0.015 | Grants Skill: Raise Shield |
| Runeforged Vaal Crest Shield | Armour/Energy Shield | 75 | 59 Str/59 Int | 126 | — | 35 | 25 | 0.015 | Grants Skill: Raise Shield |
| Vaal Crest Shield | Armour/Energy Shield | 75 | 59 Str/59 Int | 134 | — | 37 | 25 | 0.015 | Grants Skill: Raise Shield |
| Blacksteel Crest Shield | Armour/Energy Shield | 80 | 63 Str/63 Int | 145 | — | 40 | 25 | 0.015 | Grants Skill: Raise Shield |
| Runeforged Blacksteel Crest Shield | Armour/Energy Shield | 80 | 63 Str/63 Int | 52 | — | 15 | 25 | 0.015 | Grants Skill: Raise Shield |
| Hardwood Targe | Armour/Evasion | 1 | — | 10 | 7 | — | 25 | 0.015 | Grants Skill: Parry |
| Runeforged Hardwood Targe | Armour/Evasion | 1 | — | 10 | 7 | — | 25 | 0.015 | Grants Skill: Parry |
| Pelage Targe | Armour/Evasion | 8 | 9 Str/9 Dex | 21 | 17 | — | 25 | 0.015 | Grants Skill: Parry |
| Runeforged Pelage Targe | Armour/Evasion | 8 | 9 Str/9 Dex | 21 | 17 | — | 25 | 0.015 | Grants Skill: Parry |
| Runeforged Studded Targe | Armour/Evasion | 16 | 15 Str/15 Dex | 34 | 29 | — | 25 | 0.015 | Grants Skill: Parry |
| Studded Targe | Armour/Evasion | 16 | 15 Str/15 Dex | 34 | 29 | — | 25 | 0.015 | Grants Skill: Parry |
| Crescent Targe | Armour/Evasion | 26 | 22 Str/22 Dex | 50 | 44 | — | 25 | 0.015 | Grants Skill: Parry |
| Runeforged Crescent Targe | Armour/Evasion | 26 | 22 Str/22 Dex | 50 | 44 | — | 25 | 0.015 | Grants Skill: Parry |
| Chiseled Targe | Armour/Evasion | 33 | 27 Str/27 Dex | 61 | 54 | — | 25 | 0.015 | Grants Skill: Parry |
| Runeforged Chiseled Targe | Armour/Evasion | 33 | 27 Str/27 Dex | 61 | 54 | — | 25 | 0.015 | Grants Skill: Parry |
| Feathered Targe | Armour/Evasion | 37 | 30 Str/30 Dex | 67 | 60 | — | 25 | 0.015 | Grants Skill: Parry |
| Runeforged Feathered Targe | Armour/Evasion | 37 | 30 Str/30 Dex | 67 | 60 | — | 25 | 0.015 | Grants Skill: Parry |
| Ironwood Targe | Armour/Evasion | 45 | 36 Str/36 Dex | 80 | 72 | — | 25 | 0.015 | Grants Skill: Parry |
| Stratified Targe | Armour/Evasion | 45 | 36 Str/36 Dex | 80 | 72 | — | 25 | 0.015 | Grants Skill: Parry |
| Runeforged Stratified Targe | Armour/Evasion | 46 | 37 Str/37 Dex | 82 | 74 | — | 25 | 0.015 | Grants Skill: Parry |
| Fur-lined Targe | Armour/Evasion | 48 | 38 Str/38 Dex | 85 | 76 | — | 25 | 0.015 | Grants Skill: Parry |
| Carved Targe | Armour/Evasion | 51 | 40 Str/40 Dex | 89 | 81 | — | 25 | 0.015 | Grants Skill: Parry |
| Mercenary Targe | Armour/Evasion | 51 | 40 Str/40 Dex | 89 | 81 | — | 25 | 0.015 | Grants Skill: Parry |
| Runeforged Carved Targe | Armour/Evasion | 51 | 40 Str/40 Dex | 89 | 81 | — | 25 | 0.015 | Grants Skill: Parry |
| Mosaic Targe | Armour/Evasion | 54 | 42 Str/42 Dex | 94 | 85 | — | 25 | 0.015 | Grants Skill: Parry |
| Polished Targe | Armour/Evasion | 54 | 42 Str/42 Dex | 94 | 85 | — | 25 | 0.015 | Grants Skill: Parry |
| Runeforged Mosaic Targe | Armour/Evasion | 54 | 42 Str/42 Dex | 94 | 85 | — | 25 | 0.015 | Grants Skill: Parry |
| Runeforged Polished Targe | Armour/Evasion | 54 | 42 Str/42 Dex | 79 | 72 | — | 25 | 0.015 | Grants Skill: Parry |
| Aureate Targe | Armour/Evasion | 57 | 45 Str/45 Dex | 99 | 90 | — | 25 | 0.015 | Grants Skill: Parry |
| Runeforged Aureate Targe | Armour/Evasion | 57 | 45 Str/45 Dex | 89 | 81 | — | 25 | 0.015 | Grants Skill: Parry |
| Runeforged Stone Targe | Armour/Evasion | 59 | 46 Str/46 Dex | 94 | 85 | — | 25 | 0.015 | Grants Skill: Parry |
| Stone Targe | Armour/Evasion | 59 | 46 Str/46 Dex | 102 | 93 | — | 25 | 0.015 | Grants Skill: Parry |
| Grand Targe | Armour/Evasion | 61 | 48 Str/48 Dex | 105 | 96 | — | 25 | 0.015 | Grants Skill: Parry |
| Runeforged Grand Targe | Armour/Evasion | 61 | 48 Str/48 Dex | 84 | 77 | — | 25 | 0.015 | Grants Skill: Parry |
| Avian Targe | Armour/Evasion | 62 | 48 Str/48 Dex | 107 | 97 | — | 25 | 0.015 | Grants Skill: Parry |
| Runeforged Avian Targe | Armour/Evasion | 62 | 48 Str/48 Dex | 86 | 78 | — | 25 | 0.015 | Grants Skill: Parry |
| Mammoth Targe | Armour/Evasion | 65 | 50 Str/50 Dex | 112 | 102 | — | 25 | 0.015 | Grants Skill: Parry |
| Runeforged Mammoth Targe | Armour/Evasion | 65 | 50 Str/50 Dex | 106 | 97 | — | 25 | 0.015 | Grants Skill: Parry |
| Baroque Targe | Armour/Evasion | 70 | 54 Str/54 Dex | 123 | 112 | — | 25 | 0.015 | Grants Skill: Parry |
| Runeforged Baroque Targe | Armour/Evasion | 70 | 54 Str/54 Dex | 86 | 78 | — | 25 | 0.015 | Grants Skill: Parry |
| Runeforged Soaring Targe | Armour/Evasion | 75 | 59 Str/59 Dex | 113 | 103 | — | 25 | 0.015 | Grants Skill: Parry / Maintain Ready Stance when you Parry |
| Soaring Targe | Armour/Evasion | 75 | 59 Str/59 Dex | 134 | 122 | — | 25 | 0.015 | Grants Skill: Parry |
| Golden Targe | Armour/Evasion | 80 | 63 Str/63 Dex | 145 | 132 | — | 25 | 0.015 | Grants Skill: Parry |
| Runeforged Golden Targe | Armour/Evasion | 80 | 63 Str/63 Dex | 57 | 52 | — | 25 | 0.015 | Grants Skill: Parry |
| Leather Buckler | Evasion | 1 | — | — | 10 | — | 20 | — | Grants Skill: Parry |
| Runeforged Leather Buckler | Evasion | 1 | — | — | 10 | — | 20 | — | Grants Skill: Parry |
| Runeforged Wooden Buckler | Evasion | 5 | 10 Dex | — | 18 | — | 20 | — | Grants Skill: Parry |
| Wooden Buckler | Evasion | 5 | 10 Dex | — | 18 | — | 20 | — | Grants Skill: Parry |
| Plated Buckler | Evasion | 11 | 18 Dex | — | 31 | — | 20 | — | Grants Skill: Parry |
| Runeforged Plated Buckler | Evasion | 11 | 18 Dex | — | 31 | — | 20 | — | Grants Skill: Parry |
| Iron Buckler | Evasion | 16 | 25 Dex | — | 42 | — | 20 | — | Grants Skill: Parry |
| Runeforged Iron Buckler | Evasion | 16 | 25 Dex | — | 42 | — | 20 | — | Grants Skill: Parry |
| Ridged Buckler | Evasion | 22 | 33 Dex | — | 55 | — | 20 | — | Grants Skill: Parry |
| Runeforged Ridged Buckler | Evasion | 22 | 33 Dex | — | 55 | — | 20 | — | Grants Skill: Parry |
| Runeforged Spiked Buckler | Evasion | 26 | 38 Dex | — | 64 | — | 20 | — | Grants Skill: Parry |
| Spiked Buckler | Evasion | 26 | 38 Dex | — | 64 | — | 20 | — | Grants Skill: Parry |
| Ringed Buckler | Evasion | 33 | 48 Dex | — | 79 | — | 20 | — | Grants Skill: Parry |
| Runeforged Ringed Buckler | Evasion | 33 | 48 Dex | — | 79 | — | 20 | — | Grants Skill: Parry |
| Edged Buckler | Evasion | 39 | 56 Dex | — | 92 | — | 20 | — | Grants Skill: Parry |
| Runeforged Edged Buckler | Evasion | 39 | 56 Dex | — | 92 | — | 20 | — | Grants Skill: Parry |
| Laminate Buckler | Evasion | 45 | 64 Dex | — | 105 | — | 20 | — | Grants Skill: Parry |
| Oak Buckler | Evasion | 45 | 64 Dex | — | 105 | — | 20 | — | Grants Skill: Parry |
| Runeforged Laminate Buckler | Evasion | 45 | 64 Dex | — | 105 | — | 20 | — | Grants Skill: Parry |
| Painted Buckler | Evasion | 48 | 69 Dex | — | 111 | — | 20 | — | Grants Skill: Parry |
| Pearl Buckler | Evasion | 50 | 71 Dex | — | 116 | — | 20 | — | Grants Skill: Parry |
| Runeforged Pearl Buckler | Evasion | 50 | 71 Dex | — | 116 | — | 20 | — | Grants Skill: Parry |
| Coiled Buckler | Evasion | 51 | 73 Dex | — | 118 | — | 20 | — | Grants Skill: Parry |
| Ornate Buckler | Evasion | 54 | 77 Dex | — | 124 | — | 20 | — | Grants Skill: Parry |
| Runeforged Ornate Buckler | Evasion | 54 | 77 Dex | — | 124 | — | 20 | — | Grants Skill: Parry |
| Runeforged Spikeward Buckler | Evasion | 54 | 77 Dex | — | 104 | — | 20 | — | Grants Skill: Parry |
| Spikeward Buckler | Evasion | 54 | 77 Dex | — | 124 | — | 20 | — | Grants Skill: Parry |
| Array Buckler | Evasion | 59 | 83 Dex | — | 135 | — | 20 | — | Grants Skill: Parry |
| Jingling Buckler | Evasion | 59 | 83 Dex | — | 135 | — | 20 | — | Grants Skill: Parry |
| Runeforged Array Buckler | Evasion | 59 | 83 Dex | — | 122 | — | 20 | — | Grants Skill: Parry |
| Runeforged Jingling Buckler | Evasion | 59 | 83 Dex | — | 124 | — | 20 | — | Grants Skill: Parry |
| Aegis Buckler | Evasion | 61 | 86 Dex | — | 139 | — | 20 | — | Grants Skill: Parry |
| Bladeguard Buckler | Evasion | 61 | 86 Dex | — | 139 | — | 20 | — | Grants Skill: Parry |
| Runeforged Aegis Buckler | Evasion | 61 | 86 Dex | — | 111 | — | 20 | — | Grants Skill: Parry |
| Runeforged Bladeguard Buckler | Evasion | 61 | 86 Dex | — | 111 | — | 20 | — | Grants Skill: Parry |
| Ornate Buckler | Evasion | 65 | 91 Dex | — | 148 | — | 20 | — | Grants Skill: Parry |
| Runeforged Ornate Buckler | Evasion | 65 | 91 Dex | — | 141 | — | 20 | — | Grants Skill: Parry |
| Gutspike Buckler | Evasion | 70 | 99 Dex | — | 163 | — | 20 | — | Grants Skill: Parry |
| Runeforged Gutspike Buckler | Evasion | 70 | 99 Dex | — | 114 | — | 20 | — | Grants Skill: Parry |
| Ancient Buckler | Evasion | 75 | 107 Dex | — | 178 | — | 20 | — | Grants Skill: Parry |
| Runeforged Ancient Buckler | Evasion | 75 | 107 Dex | — | 155 | — | 20 | — | Grants Skill: Parry |
| Desert Buckler | Evasion | 80 | 115 Dex | — | 192 | — | 20 | — | Grants Skill: Parry |
| Runeforged Desert Buckler | Evasion | 80 | 115 Dex | — | 87 | — | 20 | — | Grants Skill: Parry |

<details><summary>Hidden / special bases (36)</summary>

| Name | Sub-type | Level | Requires | Armour | Evasion | ES | Block % | Move pen. | Implicit |
|---|---|---|---|---|---|---|---|---|---|
| Runemastered Barricade Tower Shield | Armour | 38 | 54 Str | 94 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runemastered Braced Tower Shield | Armour | 38 | 54 Str | 88 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runemastered Effigial Tower Shield | Armour | 38 | 54 Str | — | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runemastered Painted Tower Shield | Armour | 38 | 54 Str | 63 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runemastered Splintered Tower Shield | Armour | 38 | 54 Str | 100 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runemastered Rampart Tower Shield | Armour | 40 | 58 Str | 98 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runemastered Heraldric Tower Shield | Armour | 50 | 71 Str | 200 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runemastered Blacksteel Tower Shield | Armour | 65 | 91 Str | 102 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runemastered Crucible Tower Shield | Armour | 65 | 91 Str | — | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runemastered Crucible Tower Shield | Armour | 65 | 91 Str | 100 | — | — | 26 | 0.03 | Grants Skill: Raise Shield / Recover (15-25) Runic Ward when you Block |
| Runemastered Crucible Tower Shield | Armour | 65 | 91 Dex | — | 148 | — | 26 | 0.03 | Grants Skill: Parry |
| Runemastered Crucible Tower Shield | Armour | 65 | 91 Str | 162 | — | — | 26 | 0.03 | Grants Skill: Raise Shield / (15-25)% of Damage is taken from Mana before Life |
| Glacial Fortress | Armour | 70 | 99 Str | 223 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runemastered Glacial Fortress | Armour | 70 | 99 Str | 203 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runemastered Vaal Tower Shield | Armour | 75 | 107 Str | 203 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runemastered Emblem Crest Shield | Armour/Energy Shield | 38 | 31 Str/31 Int | 48 | — | 14 | 25 | 0.015 | Grants Skill: Raise Shield |
| Runemastered Jingling Crest Shield | Armour/Energy Shield | 38 | 31 Str/31 Int | 41 | — | 12 | 25 | 0.015 | Grants Skill: Raise Shield |
| Runemastered Blazon Crest Shield | Armour/Energy Shield | 40 | 32 Str/32 Int | 43 | — | 13 | 25 | 0.015 | Grants Skill: Raise Shield |
| Runemastered Sigil Crest Shield | Armour/Energy Shield | 40 | 32 Str/32 Int | 65 | — | 19 | 25 | 0.015 | Grants Skill: Raise Shield |
| Runemastered Omen Crest Shield | Armour/Energy Shield | 48 | 38 Str/38 Int | 42 | — | 12 | 25 | 0.015 | Grants Skill: Raise Shield |
| Runemastered Intricate Crest Shield | Armour/Energy Shield | 65 | 50 Str/50 Int | 78 | — | 22 | 25 | 0.015 | Grants Skill: Raise Shield |
| Runemastered Crescent Targe | Armour/Evasion | 38 | 31 Str/31 Dex | 52 | 46 | — | 25 | 0.015 | Grants Skill: Parry |
| Runemastered Hardwood Targe | Armour/Evasion | 38 | 31 Str/31 Dex | 55 | 49 | — | 25 | 0.015 | Grants Skill: Parry |
| Venerable Defender | Armour/Evasion | 62 | 64 Str/64 Dex | 107 | 97 | — | 28 | 0.015 | Grants Skill: Parry |
| Runemastered Venerable Defender | Armour/Evasion | 65 | 107 Str | 203 | — | — | 26 | 0.03 | Grants Skill: Raise Shield |
| Runemastered Venerable Defender | Armour/Evasion | 65 | 107 Int | — | — | 135 | 25 | — | Grants Skill: Parry |
| Runemastered Venerable Defender | Armour/Evasion | 65 | 107 Dex | — | 185 | — | 20 | — | Grants Skill: Parry |
| Runemastered Venerable Defender | Armour/Evasion | 65 | 67 Str/67 Dex | 112 | 102 | — | 25 | 0.015 | Grants Skill: Parry |
| Runemastered Iron Buckler | Evasion | 38 | 54 Dex | — | 45 | — | 20 | — | Grants Skill: Parry |
| Runemastered Leather Buckler | Evasion | 38 | 54 Dex | — | 108 | — | 20 | — | Grants Skill: Parry |
| Runemastered Plated Buckler | Evasion | 38 | 54 Dex | — | 67 | — | 20 | — | Grants Skill: Parry |
| Runemastered Wooden Buckler | Evasion | 38 | 54 Dex | — | 90 | — | 20 | — | Grants Skill: Parry |
| Runemastered Ridged Buckler | Evasion | 40 | 58 Dex | — | 66 | — | 20 | — | Grants Skill: Parry |
| Runemastered Spiked Buckler | Evasion | 40 | 58 Dex | — | 61 | — | 20 | — | Grants Skill: Parry |
| Runemastered Ornate Buckler | Evasion | 55 | 78 Dex | — | 114 | — | 20 | — | Grants Skill: Parry |
| Runemastered Array Buckler | Evasion | 60 | 85 Dex | — | 103 | — | 20 | — | Grants Skill: Parry |

</details>

## Skill gems that require this weapon (8)

Matched on the `weaponRequirements` field in `Gems.lua`. Gems with generic requirements ("Any Martial Weapon" etc.) are not listed. See [Gems](../../gems/README.md).

| Gem | Type | Weapon requirement | Tags |
|---|---|---|---|
| Duplicity | Attack | Dagger & Parrying Shield, Dual Daggers | Trigger, Melee, AoE, Duration, Channelling, Remnant |
| Fortifying Cry | Warcry | Armoured Shield | Attack, Trigger, Melee, AoE, Physical, Duration, Nova |
| Magma Barrier | Buff | Any Shield | Attack, Persistent, Trigger, Melee, AoE, Fire |
| Raise Shield | Blocking | Armoured Shield | Attack, Melee, AoE, Physical, Channelling |
| Resonating Shield | Blocking | Armoured Shield | Attack, Melee, AoE, Sustained, Physical, Channelling |
| Shield Charge | Blocking | Armoured Shield | Attack, Melee, AoE, Physical, Channelling, Travel |
| Shield Wall | Attack | Armoured Shield | Melee, AoE, Physical, Duration |
| Soaring Midnight | Attack | Any Shield | Melee, Slam, Projectile, AoE, Physical, Cold, Travel |

## Craftable affixes (37 groups)

Computed from `ModItem.lua`: a mod is listed if, for at least one normal base in this category, the first `weightKey` matching the base's tags has a weight above 0 (the same rule the game uses). Essence-only or zero-weight mods are excluded.

| Type | Group | Tiers | Level | Highest tier text |
|---|---|---|---|---|
| Prefix | IncreasedLife | 11 | 1–70 | +(180-199) to maximum Life |
| Prefix | LocalArmourAndEnergyShield | 8 | 2–75 | (101-110)% increased Armour and Energy Shield |
| Prefix | LocalArmourAndEnergyShieldAndStunThreshold | 6 | 10–74 | (39-42)% increased Armour and Energy Shield / +(95-136) to Stun Threshold |
| Prefix | LocalArmourAndEvasion | 8 | 2–75 | (101-110)% increased Armour and Evasion |
| Prefix | LocalArmourAndEvasionAndStunThreshold | 6 | 10–74 | (39-42)% increased Armour and Evasion / +(95-136) to Stun Threshold |
| Prefix | LocalArmourAndStunThreshold | 6 | 10–74 | (39-42)% increased Armour / +(95-136) to Stun Threshold |
| Prefix | LocalBaseArmourAndEnergyShield | 7 | 1–65 | +(128-149) to Armour / +(37-42) to maximum Energy Shield |
| Prefix | LocalBaseArmourAndEvasionRating | 7 | 1–65 | +(128-149) to Armour / +(120-141) to Evasion Rating |
| Prefix | LocalEnergyShieldPercent | 1 | 75–75 | (101-110)% increased Energy Shield |
| Prefix | LocalEvasionAndEnergyShield | 1 | 75–75 | (101-110)% increased Evasion and Energy Shield |
| Prefix | LocalEvasionAndStunThreshold | 6 | 10–74 | (39-42)% increased Evasion Rating / +(95-136) to Stun Threshold |
| Prefix | LocalEvasionRating | 10 | 1–75 | +(235-261) to Evasion Rating |
| Prefix | LocalEvasionRatingIncreasePercent | 8 | 2–75 | (101-110)% increased Evasion Rating |
| Prefix | LocalIncreasedBlockPercentage | 3 | 1–65 | (25-30)% increased Block chance |
| Prefix | LocalPhysicalDamageReductionRating | 10 | 1–75 | +(249-277) to Armour |
| Prefix | LocalPhysicalDamageReductionRatingPercent | 8 | 2–75 | (101-110)% increased Armour |
| Prefix | ThornsPhysicalDamage | 7 | 1–74 | (101-151) to (152-220) Physical Thorns damage |
| Suffix | AllResistances | 6 | 12–80 | +(17-18)% to all Elemental Resistances |
| Suffix | ArmourAppliesToElementalDamage | 6 | 1–81 | +(44-50)% of Armour also applies to Elemental Damage |
| Suffix | ChaosResistance | 6 | 16–81 | +(24-27)% to Chaos Resistance |
| Suffix | ColdResistance | 8 | 1–82 | +(41-45)% to Cold Resistance |
| Suffix | Dexterity | 8 | 1–74 | +(31-33) to Dexterity |
| Suffix | EnergyShieldRegeneration | 3 | 48–81 | (24-27)% increased Energy Shield Recharge Rate |
| Suffix | EvasionAppliesToDeflection | 6 | 1–81 | Gain Deflection Rating equal to (24-26)% of Evasion Rating |
| Suffix | FireResistance | 8 | 1–82 | +(41-45)% to Fire Resistance |
| Suffix | Intelligence | 8 | 1–74 | +(31-33) to Intelligence |
| Suffix | LightningResistance | 8 | 1–82 | +(41-45)% to Lightning Resistance |
| Suffix | LocalAttributeRequirements | 5 | 24–60 | 35% reduced Attribute Requirements |
| Suffix | MaximumChaosResistance | 3 | 68–81 | +3% to Maximum Chaos Resistance |
| Suffix | MaximumColdResist | 3 | 68–81 | +3% to Maximum Cold Resistance |
| Suffix | MaximumElementalResistance | 2 | 75–81 | +2% to all Maximum Elemental Resistances |
| Suffix | MaximumFireResist | 3 | 68–81 | +3% to Maximum Fire Resistance |
| Suffix | MaximumLightningResistance | 3 | 68–81 | +3% to Maximum Lightning Resistance |
| Suffix | ReducedExtraDamageFromCrits | 5 | 33–81 | Hits against you have (48-54)% reduced Critical Damage Bonus |
| Suffix | ReducedPhysicalDamageTaken | 5 | 32–77 | 8% additional Physical Damage Reduction |
| Suffix | Strength | 8 | 1–74 | +(31-33) to Strength |
| Suffix | StunThreshold | 10 | 1–72 | +(254-304) to Stun Threshold |

## Uniques (30)

| Unique | Base | Source | League |
|---|---|---|---|
| Alkem Eira | Blazon Crest Shield | — | — |
| Arvil's Wheel | Hardwood Targe | — | — |
| Bloodbarrier | Iron Buckler | — | Dawn of the Hunt |
| Calgyra's Arc | Ornate Buckler | — | Dawn of the Hunt |
| Chernobog's Pillar | Blacksteel Tower Shield | — | Dawn of the Hunt |
| Crest of Ardura | Jingling Crest Shield | — | — |
| Dionadair | Splintered Tower Shield | — | — |
| Doomgate | Braced Tower Shield | — | — |
| Dunkelhalt | Leather Buckler | — | Dawn of the Hunt |
| Eyes of the Runefather | Venerable Defender | — | Runes of Aldur |
| Feathered Fortress | Crescent Targe | — | — |
| Kaltenhalt | Ridged Buckler | — | Rise of the Abyssal |
| Lycosidae | Rampart Tower Shield | — | — |
| Mahuxotl's Machination | Omen Crest Shield | Drops from Trialmaster in The Trial of Chaos | — |
| Merit of Service | Pelage Targe | No longer obtainable | — |
| Nightfall | Fortress Tower Shield | — | Runes of Aldur |
| Nocturne | Wooden Buckler | — | Dawn of the Hunt |
| Oaksworn | Variant: Pre 0.2.0 | — | — |
| Prism Guardian | Sectarian Crest Shield | — | Dawn of the Hunt |
| Redblade Banner | Heraldric Tower Shield | — | Dawn of the Hunt |
| Rise of the Phoenix | Omen Crest Shield | — | — |
| Rondel de Ezo | Plated Buckler | — | Dawn of the Hunt |
| Saffell's Frame | Emblem Crest Shield | — | — |
| Silverthorne | Spiked Buckler | — | Dawn of the Hunt |
| Sunsplinter | Array Buckler | — | Dawn of the Hunt |
| Svalinn | Crucible Tower Shield | Drops from Olroth, Origin of the Fall | — |
| The Surrender | {variant:1}Stone Tower Shield | — | — |
| The Wailing Wall | Effigial Tower Shield | No longer obtainable | — |
| Window to Paradise | Barricade Tower Shield | — | Dawn of the Hunt |
| Wulfsbane | Painted Tower Shield | — | — |
