# CLAUDE.md

Guidance for Claude Code (and humans) working in this repository.

## What this is

A **fork** of the community project [Path of Building for PoE2](https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2), an offline build planner written in Lua/LuaJIT. The fork adds:

- **`docs-AI/`**: the project's documentation and **source of truth**
- **`mcp/`**: a Dockerised MCP server that runs PoB headless so Claude can create and improve builds
- **`CLAUDE.md`**, **`.mcp.json`**: agent configuration

## Rule 1: Never modify community files

Every file that exists in the community repo (`upstream/dev`) is **read-only**: `src/`, `spec/`, `runtime/`, `docs/`, `tests/`, `.github/` and all upstream root files (`Dockerfile`, `docker-compose.yml`, `README.md`, `manifest.xml`, …). The community updates them, and we take those updates by merging. Do not edit, reformat, move or delete them, even for a "small fix".

- Fork work goes only in **`docs-AI/`, `mcp/`, `CLAUDE.md`, `.mcp.json`**, or a **new** top-level folder registered in the [Development Guide](docs-AI/project/development-guide.md).
- To change behaviour, wrap or compose PoB from fork code (see `mcp/lua/bridge.lua`). Don't patch `src/`.
- A real PoB bug gets fixed upstream through a PR to the community repo, not as a local patch.
- Before committing, this must print nothing:
  ```bash
  git diff --name-only upstream/dev -- . ':(exclude)docs-AI' ':(exclude)mcp' ':(exclude)CLAUDE.md' ':(exclude).mcp.json'
  ```
- If `upstream` is missing: `git remote add upstream https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2.git`
- `dev` mirrors `upstream/dev` exactly (fast-forward only). Do all work on feature branches.

## Rule 2: docs-AI is the source of truth

- **Read docs-AI first.** Start at [`docs-AI/README.md`](docs-AI/README.md), the table of contents for architecture, calculation engine, mods, items, skills, tree, the MCP server, and per-category data pages (swords, daggers, gems, …).
- **Keep it true.** Every change to fork code, workflows or conventions updates the relevant docs-AI page in the same change. Work is not done until docs-AI matches the code.
- Generated data pages (equipment, gems, mods, uniques, classes) are never hand-edited. Change `docs-AI/_generator/render.py` and run `python docs-AI/_generator/generate.py`.
- Other READMEs (e.g. `mcp/README.md`) only point into docs-AI. Don't duplicate content.
- If docs-AI and the code disagree, verify against the code, fix docs-AI, and mention it.

## Rule 3: Engineering standards

Follow industry practice and **SOLID**. Details and examples are in the [Development Guide](docs-AI/project/development-guide.md#4-engineering-standards).

- **S**: one responsibility per module (protocol / tool surface / PoB access are separate).
- **O**: extend by adding modules or tools, not by editing many call sites. PoB itself is closed for modification.
- **L**: interchangeable implementations honour the same contract and errors.
- **I**: small, focused tools and commands with explicit parameters.
- **D**: depend on configuration and abstractions (env vars like `POB_SRC_DIR`, `POB_BUILDS_DIR`; the bridge protocol), not concrete paths.
- Small PRs on `feature/*` branches with Conventional Commit messages.
- Tests for every new tool or command (extend `mcp/selftest.py`). Never weaken a test to pass.
- Validate inputs at boundaries and return clear, actionable errors. Never swallow exceptions.
- No hard-coded machine paths or secrets. Machine-specific files (e.g. `mcp/certs/*.crt`) stay git-ignored.
- Minimal dependencies: prefer the standard library. The MCP server intentionally needs no PyPI packages.
- Style: Python = PEP 8 + type hints + docstrings. Lua = the community's style (tabs, `local`, `camelCase`).

## Commands

| Task | Command |
|---|---|
| Regenerate docs-AI data pages | `python docs-AI/_generator/generate.py` |
| Build the MCP image | `docker compose -f mcp/docker-compose.yml build` |
| MCP end-to-end self-test | `docker compose -f mcp/docker-compose.yml run --rm selftest` |
| Community test suite (unchanged) | `docker compose up` |
| Sync with community | see [Development Guide §2](docs-AI/project/development-guide.md#2-syncing-with-the-community-upstream) |

Docker Desktop must be running. If image builds fail with `certificate verify failed`, an antivirus or proxy is intercepting HTTPS. See [MCP server → HTTPS-scanning antivirus](docs-AI/project/mcp-server.md).

## Using the MCP server (helping with builds)

`.mcp.json` registers the `pob` server (`docker run -i --rm pob-mcp:latest`, mounting the user's PoB `Builds` folder at `/builds`). It exposes tools to load builds (code, pobb.in / poe.ninja link, saved file), edit class, tree, items, gems and config, read stats and breakdowns, and rank passives and supports. Every change reports before/after stat deltas.

- Save results with `save_build`. They go to `Builds/AI Builds/`, which the user opens in the PoB desktop app. Never overwrite a user's build unless they ask.
- Base recommendations on the engine's numbers (`rank_passives`, `rank_supports`, `statChanges`), not memory. Items with `[UNSUPPORTED]` lines aren't fully modelled by PoB, so say so.
- Full tool list and architecture: [docs-AI/project/mcp-server.md](docs-AI/project/mcp-server.md).
