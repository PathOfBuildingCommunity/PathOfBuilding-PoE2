# Development Guide (fork conventions)

[← Back to index](../README.md)

This repository is a **fork** of the community project [PathOfBuildingCommunity/PathOfBuilding-PoE2](https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2). The community keeps updating it, so this fork follows one overriding rule: **our work lives beside the community code and never inside it.**

---

## 1. Ownership: community files vs fork files

| Owner | Paths | Rule |
|---|---|---|
| **Community (upstream)** | Everything that exists in `upstream/dev`: `src/`, `spec/`, `runtime/`, `docs/`, `tests/`, `.github/`, root files (`Dockerfile`, `docker-compose.yml`, `.busted`, `manifest.xml`, `README.md`, `CONTRIBUTING.md`, `CHANGELOG.md`, …) | **Read-only.** Never edit, move, rename, reformat or delete. Updates come only by merging upstream. |
| **Fork** | `docs-AI/`, `mcp/`, `CLAUDE.md`, `.mcp.json` | Free to change, following the standards below. |

New fork work goes in one of the fork folders. A new, independent feature gets a **new top-level folder** with its own README page under `docs-AI/project/`, linked from the [index](../README.md). Then add the folder to the fork list in this table, in `CLAUDE.md`, and in the check below.

### Checking that no community file was touched

```bash
# Must print nothing. Lists tracked files that differ from the community version.
git diff --name-only upstream/dev -- . ':(exclude)docs-AI' ':(exclude)mcp' ':(exclude)CLAUDE.md' ':(exclude).mcp.json'
```

Run it before every commit and PR. If it prints a path, revert that change (`git checkout upstream/dev -- <path>`) and re-implement it from a fork folder.

### How to change behaviour without editing community files

| Need | Do this instead of patching `src/` |
|---|---|
| Call PoB logic | Use it from the outside, as `mcp/lua/bridge.lua` does: load `src/HeadlessWrapper.lua`, then call public methods (`build:SaveDB`, `itemsTab:CreateDisplayItemFromRaw`, `spec:AllocNode`, `calcsTab:GetMiscCalculator`, …). |
| Add or adjust behaviour | Write an adapter/wrapper in fork code that composes PoB objects. Prefer composition over monkey-patching. If a runtime override is unavoidable, keep it in one clearly named fork module, document it in docs-AI, and cover it with a test. |
| Fix a bug in PoB itself | Fix it **upstream**: open a PR to the community repo, then merge it back via the normal sync. Don't carry a local patch. |
| Need data PoB doesn't expose | Read `src/Data` / `TreeData` read-only (as `docs-AI/_generator/extract.py` does). |

## 2. Syncing with the community (upstream)

Remotes: `origin` = this fork, `upstream` = community repo. Add `upstream` once if it's missing:

```bash
git remote add upstream https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2.git
```

Sync routine:

```bash
git fetch upstream
git checkout dev && git merge --ff-only upstream/dev    # dev mirrors the community exactly
git push origin dev
git checkout <your-branch> && git merge dev             # bring updates into fork work
python docs-AI/_generator/generate.py                   # refresh data pages
docker compose -f mcp/docker-compose.yml build          # refresh engine copy in the image
docker compose -f mcp/docker-compose.yml run --rm selftest
```

Because fork code only adds files, these merges should never conflict. If `--ff-only` fails, someone committed to `dev` directly. Move that work to a branch and reset `dev` to `upstream/dev`.

Branches: `dev` is a pure mirror of upstream. All fork work happens on `feature/*` / `fix/*` / `docs/*` branches, merged via PR.

## 3. docs-AI is the source of truth

- Any change to fork code, workflows or conventions **must update the relevant docs-AI page in the same commit/PR**. A PR is not done until docs-AI is accurate.
- Data pages (equipment, gems, mods, uniques, classes) are **generated**: never hand-edit them. Change `docs-AI/_generator/render.py` and run `python docs-AI/_generator/generate.py`.
- Hand-written pages (`docs-AI/README.md`, `project/*.md`, and the `README.md` overviews of `equipment/`, `gems/` and `mods/`) are edited directly.
- Each page is one topic and is reachable from the [table of contents](../README.md). Use relative links and verify them.
- State facts you have checked against the code. When the code changes, the page changes.
- Other READMEs (e.g. `mcp/README.md`) are short pointers into docs-AI, not copies.

## 4. Engineering standards

### SOLID, applied here

| Principle | In this codebase |
|---|---|
| **S**ingle Responsibility | One reason to change per module: protocol (`minimcp.py`), tool surface and I/O (`server.py`), PoB access (`bridge.lua`). Split a file when it starts mixing concerns, e.g. separate bridge modules per domain (tree, items, skills, config). |
| **O**pen/Closed | Extend by adding: register a new tool or bridge command rather than editing a switch in many places. Treat PoB itself as closed: extend it from the outside, never modify it. |
| **L**iskov Substitution | Implementations of an interface (e.g. a build source: code, URL, file, XML) must be interchangeable behind the same function contract and error behaviour. |
| **I**nterface Segregation | Small, focused tools with explicit parameters (`allocate_passives`, `equip_item`) instead of one "do everything" tool. Bridge commands take only the arguments they need. |
| **D**ependency Inversion | High-level code depends on abstractions/config, not concrete locations: paths, executables and folders come from environment variables (`POB_SRC_DIR`, `POB_BUILDS_DIR`, …), and the engine is reached through the bridge protocol, not imported directly. |

### General practice

- **Small, reviewable changes** on a feature branch; PR with a description of what changed, why, and how it was tested. Use [Conventional Commits](https://www.conventionalcommits.org/) (`feat(mcp): add rank_jewels tool`).
- **Tests are required.** New MCP tools or bridge commands extend `mcp/selftest.py` (or a test module beside it). New generator logic must reproduce existing pages unless the change is intended. Never weaken a test to make it pass.
- **Fail loudly and clearly.** Validate inputs at the boundary, return actionable error messages (see `set_class`'s list of valid classes), and never swallow exceptions silently.
- **No hard-coded machine paths or secrets.** Use environment variables with sensible defaults. Machine-specific files (e.g. `mcp/certs/*.crt`) are git-ignored.
- **Minimal dependencies.** Prefer the standard library. Every new dependency needs a reason, a pinned version, and a note in docs-AI. The MCP server deliberately uses no PyPI packages.
- **Style:** Python follows PEP 8 with type hints and docstrings on public functions. Lua follows the community's style (tabs, `local` everything, `camelCase`) so fork Lua reads like PoB code.
- **Reproducible builds:** Docker images are built from the repo with `mcp/docker-compose.yml`. Don't rely on state outside the repo.
- **Security:** don't log or commit tokens, account data or other people's builds. Treat downloaded build codes as untrusted input.

## 5. Everyday commands

| Task | Command |
|---|---|
| Regenerate docs-AI data pages | `python docs-AI/_generator/generate.py` |
| Build MCP image | `docker compose -f mcp/docker-compose.yml build` |
| MCP self-test | `docker compose -f mcp/docker-compose.yml run --rm selftest` |
| Community test suite (read-only, unchanged) | `docker compose up` (root compose file, runs busted) |
| Check community files untouched | see [section 1](#checking-that-no-community-file-was-touched) |
