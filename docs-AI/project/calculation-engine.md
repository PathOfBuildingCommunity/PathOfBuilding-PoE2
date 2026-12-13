# Calculation Engine

[← Back to index](../README.md)

The engine turns a build (tree + items + gems + config) into numbers. Entry point: [`Modules/Calcs.lua`](../../src/Modules/Calcs.lua).

## Pipeline

```
calcs.buildOutput(build, mode)                Calcs.lua
 ├─ calcs.initEnv(build, mode)                CalcSetup.lua
 │    1. create actors: player, enemy (and minion later)
 │    2. calcs.initModDB(): base stats & conditions common to all actors
 │    3. add item mods per slot (Item:BuildModList), weapon data, flasks/charms
 │    4. radius jewels → modify passive node mod lists (runRadiusJewelFunc)
 │    5. merge allocated passive nodes (buildModListForNodeList)
 │    6. build socket groups → active skills + supports (calcs.createActiveSkill)
 │    7. build each active skill's mod list (calcs.buildActiveSkillModList)
 └─ calcs.perform(env)                        CalcPerform.lua
      1. merge keystones
      2. build minion skills
      3. init main-skill minion
      4. merge flask/charm effects
      5. attributes & conditions (doActorAttribsConditions)
      6. buffs, auras, curses, debuffs (calcs.getSkillBuffs, …)
      7. charges & misc (doActorCharges, doActorMisc)
      8. calcs.defence(player)                CalcDefence.lua
         calcs.buildDefenceEstimations()      (EHP, max hit)
         calcs.triggers(player)               CalcTriggers.lua
         calcs.offence(player, mainSkill)     CalcOffence.lua
         … same for minion
```

## Environment & actors

`env` holds `mode`, `build`, `modDB` (player), `enemyDB`, `player`, `enemy`, `minion`, the list of active skills and caches. Each **actor** has `modDB`, `output`, `breakdown`, `mainSkill`, `weaponData1/2`, `itemList`.

Modes:

| Mode | Used for |
|---|---|
| `MAIN` | Sidebar / normal display |
| `CALCS` | Calcs tab (uses `statSetCalcs` — can show a different stat set) |
| `CALCULATOR` | `getMiscCalculator` — fast "what if" passes for tooltips & power report |
| `CACHE` | Full DPS per-skill caching |

## Offence (CalcOffence.lua)

`calcs.offence(env, actor, activeSkill)` for the main skill computes, per **pass** (main hand / off hand for attacks, or one pass for spells):

- base damage per type (weapon damage for attacks, skill base damage for spells), conversion and gain-as
- increased/more multipliers via `skillModList:Sum("INC", cfg, …)` / `:More(cfg, …)`
- hit chance (`calcs.hitChance(evasion, accuracy)`), crit chance/multiplier
- attack/cast speed, repeats, projectiles, area
- ailments (bleed, poison, ignite, …) and damage over time
- final `TotalDPS`, `CombinedDPS`, `AverageHit` and their breakdowns

PoE2-specific concepts present in the code: weapon sets (`weaponSet`), **stat sets** (one skill can have several, each with its own flags/stats), Spirit reservation, Glory, Rage, Parry/Deflection (`calcs.deflectChance`), armour break, Nightguard.

## Defence (CalcDefence.lua)

`calcs.defence` computes life/mana/ES/spirit pools and reservation (`doActorLifeManaSpiritReservation`), resistances, armour (`calcs.armourReduction`), evasion, deflection, block, recovery and regen. `calcs.buildDefenceEstimations` then simulates incoming hits to produce **EHP** and **max hit** per damage type.

## Full DPS & caching

`calcs.calcFullDPS` runs every enabled skill (those marked "include in Full DPS") through its own env and sums the results. It reuses cached mod DBs and an "accelerate" table to skip unchanged work. `GlobalCache` (in `Data/Global.lua`) stores per-skill outputs between passes.

## Breakdowns

Every output can carry a breakdown (`breakdown[stat]`) listing sources. `CalcBreakdown.lua` and `CalcsTab` render them; `modLib.formatSourceMod` describes a mod's source (Tree, Item, Skill, …).

## Related docs

- Existing contributor doc: [`docs/calcOffence.md`](../../docs/calcOffence.md)
- [Modifier System](mod-system.md)
