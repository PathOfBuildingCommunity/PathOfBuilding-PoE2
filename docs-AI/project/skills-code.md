# Skills & Gems (code)

[← Back to index](../README.md) · Data pages: [Gems](../gems/README.md)

## Two layers of data

| Layer | File | Keyed by | Contains |
|---|---|---|---|
| **Gem item** | [`Data/Gems.lua`](../../src/Data/Gems.lua) | gem metadata path | name, `gemType`, tags, attribute req (`reqStr/Dex/Int`), `Tier`, `naturalMaxLevel`, `weaponRequirements`, `gemFamily`, and `grantedEffectId` (+ `additionalStatSet1/2…`) |
| **Granted effect (skill)** | [`Data/Skills/*.lua`](../../src/Data/Skills/) | `grantedEffectId` (e.g. `IceNovaPlayer`) | `skillTypes`, `weaponTypes`, `castTime`, quality stats, per-level `levels[n]` (cost, level req, …) and **`statSets`** |

Skill files: `act_str/dex/int` (active gems by attribute), `sup_str/dex/int` (supports), `minion.lua` (minion skills), `spectre.lua` (monster skills used by spectres), `other.lua` (skills granted by items, passives and ascendancies).

## Stat sets

A PoE2 skill can have several **stat sets** (`statSets[1]`, `[2]`, …). Each has its own `label`, `baseFlags` (`attack`, `area`, `projectile`, …), `constantStats`, per-level `stats`, and `statDescriptionScope`. Example: *Ancestral Cry* has a "Warcry" set; many attacks have a main hit set plus an explosion/secondary set. PoB lets the user pick the displayed set; `CALCS` mode can show a different set from the sidebar (`statSetCalcs`).

## From gem to active skill

```
SkillsTab socket group  ──►  calcs.initEnv (CalcSetup.lua)
  gem list                     for each gem: data.gems[id] → grantedEffect
                               supports → addBestSupport (one per gemFamily)
                               ──► calcs.createActiveSkill(activeEffect, supportList, …)   CalcActiveSkill.lua
                               ──► calcs.buildActiveSkillModList(env, activeSkill)
                                     • skill types & weapon checks (CalcTools)
                                     • stats → mods via SkillStatMap.lua
                                     • support effects merged in
                                     • skillCfg {flags, keywordFlags, skillName, …}
```

- **Support compatibility**: `calcLib.canGrantedEffectSupportActiveSkill` checks `requireSkillTypes` / `excludeSkillTypes` against the active skill's `skillTypes` (enum `SkillType` in `Data/Global.lua`).
- **Gem families**: numbered ranks (e.g. *Compressed Duration I/II/III*) share `gemFamily`; only the best one applies.
- **Granted skill levels**: `getGrantedSkillLevel` in CalcSetup scales item-granted skills by character level.
- **Weapon restrictions**: `weaponTypes` on the granted effect + `data.weaponTypeInfo`.
- **Minions**: `calcs.createMinionSkills` builds a separate actor using `Data/Minions.lua` / `Data/Spectres.lua`.
- **Triggers**: `CalcTriggers.lua` computes trigger rates (Cast on X, Meta gems, etc.).

## Adding a skill

See [`docs/addingSkills.md`](../../docs/addingSkills.md). Skill data is generated from `src/Export/Skills/*.txt` templates by `Export/Scripts/skills.lua`; hand-written logic goes in the templates (between `#skill` / `#mods` directives), not the generated Lua.
