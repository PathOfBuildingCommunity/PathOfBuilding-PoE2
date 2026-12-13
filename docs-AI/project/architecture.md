# Architecture

[← Back to index](../README.md)

## Startup flow

```
Host exe (SimpleGraphic)
  └─ src/Launch.lua            launch:OnInit()
       ├─ UpdateCheck.lua       (background update check against manifest.xml)
       └─ Modules/Main.lua      main:Init()
            ├─ GameVersions.lua      tree versions 0_1 … 1_0
            ├─ Modules/Common.lua    class system (newClass/new), utils, JSON, hashing
            ├─ Modules/Data.lua      loads ALL game data into the global `data` table
            ├─ Modules/ModTools.lua  modLib + ModParser (and Data/ModCache.lua)
            ├─ Modules/ItemTools.lua, CalcTools.lua, …
            └─ mode switch:  "LIST" → Modules/BuildList.lua
                             "BUILD" → Modules/Build.lua
```

`launch` is registered with `SetMainObject(launch)`; the host calls `OnFrame`, `OnKeyDown`, `OnChar`, etc. on it each frame, and `launch` forwards to `main`, which forwards to the active mode.

`src/HeadlessWrapper.lua` stubs the SimpleGraphic API so the same code runs without a window — this is what tests use.

## Class system

`Common.lua` provides `newClass(name, parents…, constructor)` and `new(name, …)`. Classes are files in `src/Classes/` loaded lazily by name. Controls inherit from `Control`; container screens from `ControlHost`.

## Build screen (Modules/Build.lua)

A build owns one instance of each tab. The same objects are also the **savers** for the build XML:

| XML section | Object | File |
|---|---|---|
| `Tree`, `TreeView` | `TreeTab` (+ `PassiveTreeView`) | `Classes/TreeTab.lua` |
| `Items` | `ItemsTab` | `Classes/ItemsTab.lua` |
| `Skills` | `SkillsTab` | `Classes/SkillsTab.lua` |
| `Config` | `ConfigTab` | `Classes/ConfigTab.lua` |
| `Calcs` | `CalcsTab` | `Classes/CalcsTab.lua` |
| `Import` | `ImportTab` | `Classes/ImportTab.lua` |
| `Notes` | `NotesTab` | `Classes/NotesTab.lua` |
| `Party` | `PartyTab` | `Classes/PartyTab.lua` |

There is also a `CompareTab` (compare two builds/items) and a `PowerReport` (ranks passive nodes / items by stat impact).

Whenever something changes, the build sets `buildFlag`, and on the next frame calls `calcs.buildOutput(build, "MAIN")` to refresh the sidebar and tabs.

## Module map

| Concern | Files |
|---|---|
| Data loading | `Modules/Data.lua` |
| Mod parsing | `Modules/ModParser.lua`, `Modules/ModTools.lua`, `Data/ModCache.lua` |
| Mod storage & queries | `Classes/ModStore.lua` (base), `Classes/ModDB.lua` (indexed by name), `Classes/ModList.lua` (flat list) |
| Calculation | `Modules/Calcs.lua`, `CalcSetup.lua`, `CalcPerform.lua`, `CalcActiveSkill.lua`, `CalcOffence.lua`, `CalcDefence.lua`, `CalcTriggers.lua`, `CalcTools.lua`, `CalcBreakdown.lua` |
| Calcs tab layout | `Modules/CalcSections.lua`, `Classes/CalcSectionControl.lua`, `CalcBreakdownControl.lua` |
| Items | `Classes/Item.lua`, `Modules/ItemTools.lua`, `Classes/ItemsTab.lua`, `ItemDBControl.lua`, `ItemSlotControl.lua` |
| Skills | `Classes/SkillsTab.lua`, `GemSelectControl.lua`, `GemTooltip.lua` |
| Passive tree | `Classes/PassiveTree.lua`, `PassiveSpec.lua`, `PassiveTreeView.lua`, `TreeTab.lua` |
| Config | `Modules/ConfigOptions.lua` (2,343 lines of options: buffs, conditions, enemy, map mods) |
| Import / online | `Classes/ImportTab.lua`, `PoEAPI.lua` (OAuth), `BuildSiteTools.lua`, `PoBArchivesProvider.lua` |
| Trade | `Classes/TradeQuery*.lua`, `TradeHelpers.lua`, `CompareBuySimilar.lua` |
| Export to game planner | `Modules/BuildExportPoE2.lua` |
| Sets/loadouts | `ItemSetService.lua`, `SkillsSetService.lua`, `ConfigSetService.lua`, `BuildSetService.lua` |

## Global `data` table (built by Data.lua)

| Key | Content |
|---|---|
| `data.itemBases` | Every base keyed by **GGG base type ID** (e.g. `Metadata/Items/Weapons/.../FourOneHandSword1`), loaded from `Data/Bases/*.lua` |
| `data.itemBasesByName` | Display name → list of bases sharing that name (non-hidden, lowest level first); `data.getItemBase(name)` returns the default |
| `data.itemBaseLists` | Bases grouped by type for dropdowns |
| `data.itemMods` | `Item`, `Flask`, `Charm`, `Jewel`, `Corruption`, `Runes`, `Exclusive`, `Desecrated`, … |
| `data.uniques` | Raw unique item text per category, plus `generated` and `new` |
| `data.rares` | Rare templates (`Data/Rares.lua`) |
| `data.gems` / `data.skills` | Gem items / skill definitions (`grantedEffect`s) |
| `data.minions`, `data.spectres` | Minion monster data |
| `data.weaponTypeInfo` | Per weapon type: one-handed?, melee?, ModFlag name |
| `data.unarmedWeaponData` | Unarmed stats per class |
| `data.jewelRadius` | Jewel radius rings per tree version |
| `data.characterConstants`, `data.gameConstants`, `data.monsterConstants` | Constants from `Data/Misc.lua` |
| `data.bosses`, `data.worldAreas`, `data.questRewards`, `data.essences`, `data.costs` | Misc game data |
