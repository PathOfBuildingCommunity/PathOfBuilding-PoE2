# Passive Tree

[← Back to index](../README.md) · Data page: [Classes & Ascendancies](../classes/README.md)

## Versions

[`src/GameVersions.lua`](../../src/GameVersions.lua) lists tree versions `0_1`, `0_2`, `0_3`, `0_4`, `0_5`, `1_0` (`latestTreeVersion = "1_0"`). Each has a folder in `src/TreeData/<version>/` with `tree.lua` (~2.9 MB for 1_0) and art (`.webp`/`.png` backgrounds, orbit sprites). `src/TreeData/legion/` holds timeless jewel lookup data.

A build can hold several **specs** (tree loadouts), each pinned to a tree version; old builds can be converted to the latest version.

## Classes

| Class | File | Role |
|---|---|---|
| `PassiveTree` | [`Classes/PassiveTree.lua`](../../src/Classes/PassiveTree.lua) | Loads `tree.lua` once per version: nodes, groups/orbits, classes, ascendancies, jewel slots, sprites; parses each node's stat text into mods |
| `PassiveSpec` | [`Classes/PassiveSpec.lua`](../../src/Classes/PassiveSpec.lua) | One allocation state: class, ascendancy (+ secondary), allocated nodes, weapon-set assignment, jewels, attribute choices. Pathing (`GetAllocationPath`, `AllocNode`, `DeallocNode`), URL encode/decode, import (`ImportFromNodeList`) |
| `PassiveTreeView` | [`Classes/PassiveTreeView.lua`](../../src/Classes/PassiveTreeView.lua) | Rendering, zoom/pan, search highlight, jewel radius rings, tooltips |
| `TreeTab` | [`Classes/TreeTab.lua`](../../src/Classes/TreeTab.lua) | Tab UI: spec list, version conversion, power report |

## PoE2-specific behaviour

- **Weapon-set passives**: nodes can be allocated to weapon set 1 or 2 and only apply while that set is active.
- **Attribute nodes**: small attribute nodes let the player choose Str/Dex/Int (`hashOverrides`).
- **Secondary ascendancy**: `SelectSecondaryAscendClass` supports a second ascendancy source.
- **Granted passives**: items/effects can grant nodes (`ResolveGrantedPassiveNodes`, `addGrantedPassiveNode`).

## Jewels in the tree

Jewel sockets are tree nodes (`isJewelSocket`). Radius jewels use `data.jewelRadius` (picked per tree version by `data.setJewelRadiiGlobally`). In `CalcSetup.lua`, `runRadiusJewelFunc` lets a jewel alter every node in its radius before node mod lists are merged (`buildModListForNode`). Timeless jewels use the `legion` lookup tables (`DataLegionLookUpTableHelper.lua`).

## Calculation

`calcs.buildModListForNodeList` merges allocated node mods into the player's `modDB`; keystones are merged later in `calcs.perform` (`mergeKeystones`). The power report runs the calculator once per candidate node to rank them.
