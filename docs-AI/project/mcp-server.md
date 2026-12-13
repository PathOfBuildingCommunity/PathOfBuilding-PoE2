# MCP Server (AI build assistant)

[← Back to index](../README.md)

Lets Claude (or any MCP client) create, inspect and improve builds using **PoB's own calculation engine**, running headless in Docker. Builds are saved straight into your PoB `Builds` folder so you can open them in the desktop app.

## How it works

```
Claude Code ──MCP stdio──► docker run -i pob-mcp
                              python3 mcp/server.py      (stdlib only, mcp/minimcp.py)
                                │ JSON lines
                                ▼
                              luajit mcp/lua/bridge.lua  (loads src/HeadlessWrapper.lua once, ~8 s)
                                └─ real PoB: Build, CalcsTab, ItemsTab, SkillsTab, PassiveSpec
```

Every tool that changes the build returns `statChanges` (before → after for DPS, life, ES, resists, EHP, …).

## Setup

1. Start **Docker Desktop**.
2. Build the image (from the repo root):
   ```bash
   docker compose -f mcp/docker-compose.yml build
   ```
3. Check it works:
   ```bash
   docker compose -f mcp/docker-compose.yml run --rm selftest
   ```
   It should end with `SELFTEST PASSED`.
4. In Claude Code, open this repo. `.mcp.json` registers the `pob` server; approve it when asked (or run `/mcp`).

**Rebuild the image after updating the repo** (step 2), because the image contains a copy of `src/`.

### Builds folder

The default is `%USERPROFILE%\Documents\Path of Building (PoE2)\Builds`. If yours is elsewhere, set the environment variable `POB_BUILDS_DIR` to the full path. Both `.mcp.json` and `docker-compose.yml` use it.

New builds are saved to `Builds/AI Builds/`, and existing files are never overwritten unless you ask. To **view** a build, open PoB → the build list → `AI Builds` folder, or paste the returned `buildCode` into *Import/Export Build → Import*.

### HTTPS-scanning antivirus / proxy

If `docker build` fails with `certificate verify failed`, your antivirus or proxy is re-signing HTTPS traffic. On this machine that was Norton "Web/Mail Shield". Put its root certificate (PEM) in `mcp/certs/*.crt` and rebuild. Those files are git-ignored. To export it on Windows (PowerShell):

```powershell
$c = Get-ChildItem Cert:\LocalMachine\Root | ? Subject -like "*Norton*" | select -First 1
"-----BEGIN CERTIFICATE-----`n" + [Convert]::ToBase64String($c.RawData,'InsertLineBreaks') + "`n-----END CERTIFICATE-----" | Set-Content mcp\certs\norton-root.crt -Encoding ascii
```

## Tools

| Area | Tools |
|---|---|
| Build I/O | `load_build` (build code, pobb.in / poe.ninja / pastebin link, XML, or saved build name), `new_build`, `save_build`, `export_build_code`, `list_saved_builds` |
| Inspect | `build_info`, `get_stats`, `get_breakdown` |
| Character & tree | `set_class`, `set_level`, `search_passives`, `allocate_passives`, `deallocate_passives`, `rank_passives` |
| Items | `list_equipped_items`, `get_item_text`, `equip_item`, `unequip_item`, `list_item_slots`, `search_uniques`, `search_bases` |
| Skills | `add_skill_group`, `remove_skill_group`, `set_main_skill`, `edit_gem`, `rank_supports`, `search_gems` |
| Config | `list_config`, `set_config` |

## Files

| File | Purpose |
|---|---|
| [`mcp/lua/bridge.lua`](../../mcp/lua/bridge.lua) | JSON command loop inside headless PoB |
| [`mcp/server.py`](../../mcp/server.py) | MCP tools, build-code encode/decode, saving to the Builds folder |
| [`mcp/minimcp.py`](../../mcp/minimcp.py) | Minimal MCP stdio protocol (no pip dependencies, so no PyPI access needed) |
| [`mcp/selftest.py`](../../mcp/selftest.py) | End-to-end check without an MCP client |
| `mcp/Dockerfile`, `mcp/Dockerfile.dockerignore`, `mcp/docker-compose.yml` | Image based on the upstream test image (`pathofbuilding-tests`, Alpine + LuaJIT) |
| `mcp/certs/` | Optional extra CA certificates |

## Staying in sync with the community repo

The MCP server is fork-owned code and modifies no upstream file. Follow the sync procedure in the [Development Guide](development-guide.md#2-syncing-with-the-community-upstream), then rebuild the image (it contains a copy of `src/`) and run `selftest`.

The bridge only calls PoB's public-ish entry points: `HeadlessWrapper.lua` (`newBuild`, `loadBuildFromXML`), `build:SaveDB`, `calcsTab.mainOutput` / `GetMiscCalculator`, `itemsTab:CreateDisplayItemFromRaw` / `AddDisplayItem`, `skillsTab:ProcessSocketGroup`, `spec:AllocNode` / `SelectClass`, `configTab.input`. The upstream test suite uses the same functions, so they rarely change. If an upstream change does break one, `selftest` will show which tool failed.
