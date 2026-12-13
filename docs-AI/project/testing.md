# Testing

[← Back to index](../README.md)

## Framework

- **busted** test framework running under **LuaJIT**.
- Tests live in [`spec/System/`](../../spec/System/) — 62 `Test*_spec.lua` files.
- [`src/HeadlessWrapper.lua`](../../src/HeadlessWrapper.lua) stubs the SimpleGraphic API (screen size, callbacks, `require("lcurl.safe")`, …) so `Main` and a `Build` can be created without a window. Specs then use helpers to create a new build, paste items, allocate nodes and read `build.calcsTab.mainOutput`.

## Running

```bash
docker compose up        # image ghcr.io/pathofbuildingcommunity/pathofbuilding-tests:latest, runs: busted --lua=luajit
```

The repo is mounted read-only at `/workdir`.

## What is covered

| Area | Example specs |
|---|---|
| Offence | `TestAttacks_spec`, `TestOffence_spec`, `TestAilments_spec`, `TestLeech_spec`, `TestDecay_spec`, `TestFacebreaker_spec` |
| Defence | `TestDefence_spec`, `TestDebuffs_spec`, `TestBirthedReservation_spec` |
| Items | `TestItemParse_spec`, `TestItemMods_spec`, `TestItemVariants_spec`, `TestItemTools_spec`, `TestItemsTab_spec`, `TestItemDBControl_spec` |
| Passive tree | `TestPassiveSpec_spec`, `TestPassiveScaling_spec`, `TestPassiveConditions_spec`, `TestPassiveWording_spec`, `TestBaryanicLeylines_spec`, `TestIdolatry_spec` |
| Skills | `TestGemGroupCount_spec`, `TestGemSelectControl_spec`, `TestMinionRage_spec` |
| Import/export | `TestImportTab_spec`, `TestImportReimport_spec`, `TestBuildExportPoE2_spec`, `TestPoEAPIAuth_spec` |
| UI / tools | `TestCompare*`, `TestPowerReport_spec`, `TestConfigTab_spec`, `TestSearchHost_spec`, `TestLoadouts_spec`, `TestFullDPSCache_spec` |

Python: `tests/test_fix_ascendancy_positions.py` for the tree fix-up script.

## Fork tests

The community suite above is read-only for this fork. Fork code is tested separately:

| What | Command |
|---|---|
| MCP server end-to-end (engine boot, skills, ranking, build-code round trip) | `docker compose -f mcp/docker-compose.yml run --rm selftest` |
| docs-AI generator (output should only change when intended) | `python docs-AI/_generator/generate.py && git diff --stat -- docs-AI` |
