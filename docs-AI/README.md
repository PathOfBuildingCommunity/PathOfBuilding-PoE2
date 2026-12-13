# Path of Building (PoE2) — AI Project Analysis

**docs-AI is the source of truth for this fork.** It documents the **Path of Building Community Fork for Path of Exile 2** codebase (version `0.25.0` in `manifest.xml`, tree data up to `1_0`) and everything this fork adds on top. Each section below is its own file.

> **Generated pages:** equipment, gems, mods, uniques and classes pages are generated from `src/Data/` by [`_generator/generate.py`](_generator/generate.py). Don't edit them by hand. Re-run `python docs-AI/_generator/generate.py` after syncing with the community repo.

---

## Table of Contents

### 0. Working on this fork (start here)
| Page | What it covers |
|---|---|
| [Development Guide](project/development-guide.md) | Community vs fork files, upstream sync, SOLID & engineering standards, everyday commands |
| [MCP server (AI build assistant)](project/mcp-server.md) | Dockerised headless PoB with tools to create and improve builds |

### 1. Project
| Page | What it covers |
|---|---|
| [Overview](project/overview.md) | What PoB is, tech stack, repo layout, key numbers |
| [Architecture](project/architecture.md) | Startup flow, UI tabs, class system, module map |
| [Calculation Engine](project/calculation-engine.md) | `initEnv` → `perform` → `offence`/`defence`, actors, Full DPS |
| [Modifier System](project/mod-system.md) | Mod structure, ModParser, ModDB/ModList, flags and tags |
| [Items (code)](project/items.md) | `Item` class, parsing item text, bases, sockets, runes, slots |
| [Skills & Gems (code)](project/skills-code.md) | Gem → granted effect → stat sets → active skill |
| [Passive Tree](project/passive-tree.md) | Tree versions, `PassiveTree` / `PassiveSpec`, jewels |
| [Build Files, Import & Trade](project/build-io.md) | Build XML, character import, build codes, trade queries |
| [Data Export Pipeline](project/data-export.md) | How `src/Data` is generated from the game files |
| [Testing](project/testing.md) | Busted specs, headless wrapper, Docker |
| [Findings & Observations](project/findings.md) | Data gaps, quirks, risks and suggestions |
### 2. Equipment — [overview](equipment/README.md)
| Weapons | Armour | Jewellery | Other |
|---|---|---|---|
| [Sword](equipment/weapons/sword.md) | [Body Armour](equipment/armour/body.md) | [Amulet](equipment/jewellery/amulet.md) | [Flasks & Charms](equipment/other/flask.md) |
| [Dagger](equipment/weapons/dagger.md) | [Helmet](equipment/armour/helmet.md) | [Ring](equipment/jewellery/ring.md) | [Jewels](equipment/other/jewel.md) |
| [Axe](equipment/weapons/axe.md) | [Gloves](equipment/armour/gloves.md) | [Belt](equipment/jewellery/belt.md) | [Transcendent Limbs](equipment/other/incursionlimb.md) |
| [Mace](equipment/weapons/mace.md) | [Boots](equipment/armour/boots.md) | | [Prospero's Coin](equipment/other/coin.md) |
| [Claw](equipment/weapons/claw.md) | [Shield](equipment/armour/shield.md) | | |
| [Flail](equipment/weapons/flail.md) | [Focus](equipment/armour/focus.md) | | |
| [Spear](equipment/weapons/spear.md) | [Quiver](equipment/armour/quiver.md) | | |
| [Staff / Quarterstaff](equipment/weapons/staff.md) | | | |
| [Bow](equipment/weapons/bow.md) | | | |
| [Crossbow](equipment/weapons/crossbow.md) | | | |
| [Wand](equipment/weapons/wand.md) | | | |
| [Sceptre](equipment/weapons/sceptre.md) | | | |
| [Talisman](equipment/weapons/talisman.md) | | | |
| [Trap Tool](equipment/weapons/traptool.md) | | | |
| [Fishing Rod](equipment/weapons/fishing.md) | | | |

### 3. Gems — [overview](gems/README.md)
| Page | Count |
|---|---|
| [Attack gems](gems/attack.md) | 243 |
| [Spell gems](gems/spell.md) | 135 |
| [Buff / persistent gems](gems/buff.md) | 126 |
| [Minion gems](gems/minion.md) | 41 |
| [Other active gems](gems/other-active.md) (Warcry, Blocking, Totem, Mark, Banner, …) | 42 |
| [Support gems](gems/support.md) | 661 |

### 4. Modifiers — [overview](mods/README.md)
| Page | What it covers |
|---|---|
| [Item affixes](mods/item-affixes.md) | All prefix/suffix groups in `ModItem.lua` |
| [Runes, Soul Cores & Idols](mods/runes-and-soul-cores.md) | Socketables in `ModRunes.lua` |
| [Corruption implicits](mods/corruption-implicits.md) | `ModCorrupted.lua` |
| [Desecrated mods](mods/desecrated-mods.md) | `ModVeiled.lua` |
| [Jewel mods](mods/jewel-mods.md) | `ModJewel.lua` |

### 5. Uniques & Characters
| Page | What it covers |
|---|---|
| [Uniques](uniques/README.md) | All 435 uniques, by category |
| [Classes & Ascendancies](classes/README.md) | 10 classes, 27 ascendancies, keystones |
