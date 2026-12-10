# CalcSections generator

`crates/pob-app/src/tabs/calcs/sections/*.rs` is generated from `src/Modules/CalcSections.lua`.

1. Run `dump.lua` inside the PoB Lua environment (e.g. through `pob-oracle`); it returns the sections table. Serialize that table to JSON.
2. `python gen.py <sections.json>` rewrites the Rust section files.

The closures in CalcSections.lua (format functions, conditions) are not data; they are ported by hand in `crates/pob-app/src/tabs/calcs/`.
