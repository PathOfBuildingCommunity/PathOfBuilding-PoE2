# data/

The game data the Rust crates load at runtime (`pob_data::GameData`, `pob_tree::PassiveTree`,
`pob-trade`, the GUI). At runtime this folder is the **data root**; see
`docs/standalone-layout.md` for how it is found.

## Generated files

Everything except the two files listed under [Source of truth](#source-of-truth) is generated
from the Lua data modules by `pob-export json` (a pure-Rust evaluator, no Lua runtime):

```powershell
cargo run -p pob-export --release -- json            # reads target/export-out/rust, then src/
cargo run -p pob-export --release -- json --from src # only the committed modules
```

| Output | Module (relative to `src/`) |
| --- | --- |
| `misc`, `mod_scalability`, `essences`, `liquid_emotions`, `costs`, `inventory_slots`, `bosses`, `boss_skills`, `gems`, `character_melee_skills`, `assets`, `verisium_crafts`, `rares`, `quest_rewards`, `flavour_text`, `cluster_jewels`, `pantheons`, `query_mods`, `trade_site_stats`, `currency_names` | `Data/<Name>.lua` |
| `mods/<kind>` | `Data/Mod<Kind>.lua` (including the hand-written `ModMap.lua`) |
| `skill_stat_map` | `Data/SkillStatMap.lua`, called with the `mod`/`flag`/`skill` makers |
| `skill_assets` | `Data/Skills/SkillAssets.lua` |
| `skills/<file>` | `Data/Skills/<file>.lua`, called with a table and the makers |
| `minions`, `spectres` | `Data/Minions.lua`, `Data/Spectres.lua`, called with the makers |
| `world_areas`, `bases/<type>` | `Data/WorldAreas.lua`, `Data/Bases/<type>.lua`, called with a table |
| `uniques/<type>`, `uniques_race` | `Data/Uniques/<type>.lua`, `Data/Uniques/Special/race.lua` |
| `stat_descriptions/...` | `Data/StatDescriptions/**/*.lua` |
| `timeless_jewels/<name>` | `Data/TimelessJewelData/<name>.lua` |
| `tree/legion` | `TreeData/legion/tree-legion.lua` |
| `tree/<version>` | `TreeData/<version>/tree.lua` |

The encoding is the one `crates/pob-oracle/lua/dump_data.lua` defines (arrays for `1..n`
tables, sorted object keys, `"[]"` for the positional part of mixed tables, `{"$fn": "<file>:<line>"}`
for functions), except `tree/<version>.json`, which is the compact form of
`pob_core::lua_literal::parse_return`. `crates/pob-export/tests/json_parity.rs` checks that
converting `src/` reproduces every generated file byte for byte, so the JSON and the
modules cannot drift apart.

## Source of truth

These have no data module to convert from; edit the JSON itself:

- `constants.json`: the literal constants defined inline in `src/Modules/Data.lua`
  (`data.misc`, `keystones`, `weaponTypeInfo`, `powerStatList`, ...).
- `uniques_generated.json`: the uniques `src/Data/Uniques/Special/Generated.lua` builds with
  code at load time.

The `ModFlag`, `KeywordFlag` and `SkillType` constants of `src/Data/Global.lua` live in
`crates/pob-core` as Rust code.

`cargo run -p pob-oracle --release --bin dump-data` (which boots the Lua application) is a
migration and oracle tool only: it rewrites every file except `tree/<version>.json` from
the Lua project, including the two above, and its output for the generated files is what
`pob-export json` matches.
