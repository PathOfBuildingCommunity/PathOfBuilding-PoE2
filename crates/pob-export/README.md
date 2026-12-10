# pob-export

Rust port of the Lua data exporter in `src/Export`. It reads the game's files and
regenerates the Lua data under `src/Data` (and `src/TreeData`, `src/Export/Skills`,
`src/Export/Minions`) exactly as the Lua scripts do, then converts those modules into the
JSON under `data/` that the Rust crates load. No step needs a Lua runtime.

Every run writes to a scratch tree that mirrors `src/` (default
`target/export-out/rust`). Files a script generates shadow `src/` for later
scripts in the same run, so nothing under `src/` is touched until you copy the
output over yourself.

## Workflow

All paths are relative to the repository root.

```powershell
# 1. Extract the tables, item/object templates and stat descriptions (~160 MB).
cargo run -p pob-export -- extract            # --game <PoE2 dir>, --data target/export-data

# 2. Regenerate every data file in the GUI's "Run All" order.
cargo run -p pob-export -- run all            # --out target/export-out/rust

# 3. Review against the committed data.
cargo run -p pob-export -- compare target/export-out/rust src --prefix Data
git diff --no-index src/Data target/export-out/rust/Data

# 4. Convert the export (over src/) into the JSON the Rust crates load (data/, see data/README.md).
cargo run -p pob-export --release -- json         # --from target/export-out/rust --from src, --out data

# 5. Optionally accept the Lua modules too (Lua writes CRLF; git normalises line endings on commit).
robocopy target\export-out\rust src /E
```

`json` reads each module from the first `--from` folder holding it, so it works on a fresh
export without copying it into `src/` first. Its evaluator (`src/luadata`) covers the Lua the
data modules are written in (table constructors, locals, assignments, `SkillType.X` style
constants, `OR64`/`bit.bor`, the `mod`/`flag`/`skill` makers, `return function(...) ... end`
modules); a function stored in the data becomes `{"$fn": "<file>:<line>"}`, as in
`dump-data`. `tests/json_parity.rs` checks that converting `src/` reproduces `data/` byte for
byte. `pob-oracle`'s `dump-data` (the Lua application serialising its modules) remains only
as a migration and oracle tool.

## Commands

| Command | Replaces |
| --- | --- |
| `extract [--game DIR] [--data DIR] [--bun EXE] [--clean]` | Ctrl+F5 re-export in the GUI (`GGPKData:ExtractFiles`; `--clean` first deletes the old `Data` / `Metadata`, as `CleanDir`) |
| `run <script>...\|all [--out DIR]` | the script list and "Run All" button |
| `browse [--settings FILE] [--table T] [--filter EXPR] ...` | the dat view and spec editor window (see below) |
| `dat [<table>] [--rows 1-20] [--col Name]...` | the table browser as text: lists tables, or dumps one as tab-separated text |
| `images info\|compare\|orbits ...` | DDS/PNG checks: header facts, pixel comparison of two image trees, orbit line PNGs against their sources |
| `lua-ref <script>...\|all [--out DIR]` | runs the original Lua scripts headlessly, for parity checks (needs `--features lua-ref`) |
| `compare <left> <right> [--prefix P] [--all]` | per-file identical / order-only / differs report |
| `json [--from DIR]... [--out DIR]` | `dump-data`: the Lua data modules as `data/*.json` |
| `scripts` | lists the generators |

### Extraction

`extract` shells out to `src/Export/ggpk/bun_extract_file.exe` (or `--bun`) with
the same manifest the Lua tool passes. When that binary is absent it reads the
Steam install's `Bundles2` natively (index + Oodle decompression through the
pure-Rust `oozextract` crate). The native reader does not open standalone
`Content.ggpk` installs; use `--bun` for those.

The four enum tables (`ModDomains`, `ModGenerationTypes`, `PassiveSkillTypes`,
`PassiveNodeTypes`) do not exist in the game files; like `Scripts/enums.lua`,
every `run`/`dat` writes them into the extraction folder before loading.

### Schema

Columns come from `src/Export/spec.lua`, parsed at startup (no conversion step,
so the schema the GUI edits stays the single source).

### Browse window

`pob-export browse` (the default `gui` feature; `--no-default-features` builds without egui)
is the Lua tool's dat view: the data sources with their spec files ("Edit Sources..."; kept
in `target/export-browse/settings.json` instead of `src/Export/Settings.xml`), the league the
data is from, the table list with its name search (Ctrl+F; a typed letter jumps to the next
table), and the row grid. Header clicks sort, ALT shows raw hex, a trailing column shows the
bytes the spec does not cover, and the filter box takes a Lua expression evaluated per row
by `src/luadata` with the row as its environment (`Id:match("Fire") and Level > 50`). "Edit >>"
opens the spec editor: name, type, list, refTo, width, enumBase, Add, delete ("x" or Delete
key) and drag to reorder. The spec is written in `writeLuaTable`'s format by "Save spec" and
on exit when edited (`tests/browse.rs` checks it against Lua's writer). Re-extract (Ctrl+F5)
deletes the source's extracted files and extracts them again.

`--table`, `--filter`, `--sort`, `--edit-spec`, `--col`, `--raw` and `--sources` preset the
view; `--smoke-test` / `--screenshot FILE` render for `--settle` seconds, optionally save
the frame as a PNG, and close without saving anything.

### Images

`assets` and `passivetree` write the sprite sheets (`Data/Skills/gem-*`,
`Assets/monster-categories_*`, `TreeData/<ver>/*_<w>_<h>_<fmt>.dds.zst`) by stacking the
extracted textures' blocks as `StackTextures` does (no re-encoding), with gli's DX10 header
and zstd. `passivetree` also converts the orbit line DDS files to PNG next to the extracted
files, the conversion `export_lines.bat` hands to nvtt in the Lua tool. `images compare <left> <right>` decodes both
trees and reports pixel similarity; `images orbits` compares the committed
`TreeData/<ver>/orbit*.png` with the converted PNGs they are cut from.

## Parity with the Lua exporter

`lua-ref` hosts PoB's patched LuaJIT (`runtime/lua51.dll`, via `pob-oracle`, enabled by the
`lua-ref` feature; the default build links no Lua) with a small harness (`lua/harness.lua`) that stands in for the SimpleGraphic GUI and
routes file access through the same output overlay. To check a change:

```powershell
cargo run -p pob-export --features lua-ref -- lua-ref all --out target/export-out/lua
cargo run -p pob-export -- run all --out target/export-out/rust
cargo run -p pob-export -- compare target/export-out/rust target/export-out/lua
```

Things that make byte parity work:

- Output is written in text mode like Lua on Windows (`\n` becomes `\r\n`).
- Lua patterns go through `pob-lua-pattern`, numbers through LuaJIT's `%.14g`
  formatting, `string.format` through `pob-core`'s port.
- `pairs` over number-keyed tables follows LuaJIT's table layout
  (`src/lj_table.rs`, tested against the real DLL in `tests/lj_table.rs`).
- `pairs` over string-keyed tables is randomised per process by LuaJIT's string
  hash seed, so the Lua tool itself is not reproducible where output depends on
  it; the Rust port uses a fixed order there and `compare` reports such files as
  `order-only`.
