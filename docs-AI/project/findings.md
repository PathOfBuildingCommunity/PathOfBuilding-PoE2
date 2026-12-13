# Findings & Observations

[← Back to index](../README.md)

Things noticed while analysing the repository (state as of 2026-12-12, branch `dev`, commit `868135ae4`). Each item says where to look.

## Data gaps

| Finding | Detail |
|---|---|
| **No uniques for several weapon classes** | `Data/Uniques/sword.lua`, `dagger.lua`, `axe.lua`, `claw.lua`, `flail.lua`, `traptool.lua`, `fishing.lua`, `coin.lua`, `incursionlimb.lua` contain only section comments. Sword's history shows it inherited PoE1 content and was later emptied. |
| **Orphan unique files** | `Data/Uniques/soulcore.lua` and `tincture.lua` exist (empty) but are not in `itemTypes` in `Modules/Data.lua`, so they are never loaded. `tincture` is a PoE1 leftover. |
| **Empty mod file** | `Data/ModIncursionLimb.lua` is 106 bytes with no mods, so Transcendent Limbs only have implicits. |
| **`Uniques/Special/New.lua` is empty** | Placeholder for announced-but-unreleased uniques. |

## Code / data quirks

| Finding | Detail |
|---|---|
| **`Warstaff` weapon type is unreachable** | Quarterstaves are `type = "Staff", subType = "Warstaff"`. `Item:BuildModListForSlotNum` sets `weaponData.type = base.type` (`"Staff"`), and ModParser maps "with Quarterstaves" to `ModFlag.Staff`. The `["Warstaff"]` entry in `data.weaponTypeInfo` and `ModFlag.Warstaff` (Global.lua) are not used by any base. Probably harmless, but could confuse contributors. |
| **`Thrusting One Hand Sword` legacy entry** | Still in `weaponTypeInfo`; no PoE2 base uses it. |
| **34 duplicate base display names** | e.g. *Golden Blade* (Demigod vs. normal), *Montante*, *Studded Boots*, and many Runeforged/Runemastered bases. Bases are keyed by GGG ID; `data.itemBasesByName` + `Item:ResolveBaseCandidate` pick one using the saved ID, level and attribute requirements. Pasting item text without a `Base Type Id` relies on this heuristic. |
| **Hidden bases are common** | 301 of 1,840 bases are `hidden` (unique-only, Runeforged, Demigod, test bases like *Energy Blade*, *Keyblade*). They are in the data but not offered in normal base lists. |
| **`liveTargetVersion = "0_1"`** | In `GameVersions.lua`, while `latestTreeVersion` is `1_0`. This is the *build format* target, not the tree version, but the naming is easy to mix up. |

## Documentation

| Finding | Detail |
|---|---|
| **`docs/rundown.md` is out of date** | Mentions PoE1 concepts (bandits, pantheon, Shaper/Elder, Necromantic Aegis, `New.lua` in `Data/`) and is missing newer files (CalcTriggers, Compare tab, Party tab, trade, PoEAPI, BuildExportPoE2, set services). |
| **Good existing docs** | `docs/modSyntax.md`, `docs/addingMods.md`, `docs/addingSkills.md`, `docs/calcOffence.md` are the best starting points. Some of their line-number links are stale (e.g. `modSyntax.md` points `createMod` at `ModTools.lua#L20-L46`; it is now at line 57). |

## Size & complexity hot spots

| File | Lines | Note |
|---|---|---|
| `Modules/ModParser.lua` | 7,496 | `specialModList` alone is ~4,200 lines of one-off patterns |
| `Modules/CalcOffence.lua` | 6,820 | `calcs.offence` is one very long function |
| `Classes/ItemsTab.lua` | 4,614 | UI + crafting + item set logic in one class |
| `Modules/CalcDefence.lua` | 4,364 | EHP simulation is the most intricate part |

## Healthy signs

- 62 busted spec files covering offence, defence, items, tree, import and UI; runnable in Docker.
- Clear separation between generated data (`src/Data`, never hand-edited) and templates (`src/Export`).
- Recent commits are small and focused (renames, crash fixes, import reporting).
- Only 17 `TODO`/`FIXME` markers across `Modules/` and `Classes/`.
