# Modifier evaluation

How modifiers are stored, filtered, evaluated and combined into the numbers every other formula consumes. Back to [README](README.md). For how mods are written in `ModParser.lua` and skill data, see [modSyntax.md](../modSyntax.md).

- [Mod structure](#mod-structure)
- [Stores and parent chains](#stores-and-parent-chains)
- [Matching a query](#matching-a-query)
- [Combining by mod type](#combining-by-mod-type)
- [Tag evaluation (`EvalMod`)](#tag-evaluation-evalmod)
- [Conditions, multipliers and stats](#conditions-multipliers-and-stats)
- [Global limits](#global-limits)
- [Scaling mods (`ScaleAddMod`)](#scaling-mods-scaleaddmod)
- [`calcLib` helpers](#calclib-helpers)

## Mod structure

A mod is created by `modLib.createMod(name, type, value, source, flags, keywordFlags, tag...)` (`src/Modules/ModTools.lua:57`):

| Field | Meaning |
|---|---|
| `name` | Stat key, e.g. `Life`, `PhysicalDamage`, `Multiplier:RageStack`, `Condition:Onslaught` |
| `type` | `BASE`, `INC`, `MORE`, `OVERRIDE`, `FLAG`, `LIST`, `MAX` |
| `value` | number (numeric types), boolean (`FLAG`), any table (`LIST`) |
| `flags` | `ModFlag` bit mask (`src/Data/Global.lua:231`); default 0 |
| `keywordFlags` | `KeywordFlag` bit mask (`src/Data/Global.lua:270`); default 0 |
| `source` | string such as `Tree:1234`, `Item:...`, `Skill:...`, `Base`, `Config` |
| `[1..n]` | tags (`{ type = "Condition", var = "..." }`, etc.) |

## Stores and parent chains

| Class | Storage | Notes |
|---|---|---|
| `ModDB` (`src/Classes/ModDB.lua`) | `mods[name] = { mod, ... }` buckets | Used for actor databases: `env.modDB` (player), `env.enemyDB`, minion `modDB` (`src/Modules/CalcSetup.lua:890-894`) |
| `ModList` (`src/Classes/ModList.lua`) | flat array | Used for skill mod lists; `skillModList` has `actor.modDB` as parent (`src/Modules/CalcActiveSkill.lua:510`) |

- Every query walks the store, then recurses into `self.parent` and combines the parent's result (sum, product, first match, or appended list) (`src/Classes/ModDB.lua:157`, `:248`, `:314`, `:361`, `:408`).
- Tags are always evaluated against the *queried* store (`context:EvalMod`, `src/Classes/ModDB.lua:149`), so a player mod read through a skill's `skillModList` sees that skill's `cfg`.
- `ModList:MergeMod` adds the value into an existing mod with identical params for `BASE`/`INC`/`MORE` instead of appending (`src/Classes/ModList.lua:75`).

## Matching a query

A query is `store:Sum(type, cfg, name1, ..., name8)` (max 8 names, `src/Classes/ModDB.lua:182`). `cfg` carries `flags`, `keywordFlags`, `source`, `skillName`, `skillTypes`, `skillCond`, `skillDist`, `slotName`, etc. (`src/Modules/CalcActiveSkill.lua:692`). A mod participates when all of:

| Check | Rule | Source |
|---|---|---|
| type | `mod.type == type` | `src/Classes/ModDB.lua:144` |
| mod flags | `band(cfg.flags, mod.flags) == mod.flags` (every flag on the mod must be on the query) | same |
| keyword flags | `MatchKeywordFlags`: if the mod has `KeywordFlag.MatchAll`, all of the mod's keyword bits must be on the query; otherwise any one bit is enough, or the mod has none | `src/Data/Global.lua:317` |
| source | if `cfg.source` set: `mod.source` before the first `:` equals it (`Sum` on `ModDB` also accepts an exact match) | `src/Classes/ModDB.lua:144`, `:223` |
| tags | `EvalMod` must not return `nil` | `src/Classes/ModStore.lua:490` |

`ModFlagOr` and `KeywordFlagAnd` tags invert those defaults: "any of these mod flags" and "all of these keyword flags" (`src/Classes/ModStore.lua:1023`, `:1030`).

## Combining by mod type

| Type | Query | Result | Source |
|---|---|---|---|
| `BASE`, `INC` (any numeric type) | `Sum(type, ...)` | `sum(value)`; failed tags count as 0; no rounding | `src/Classes/ModDB.lua:137` |
| `MORE` | `More(...)` | product of `(1 + value/100)`, rounded per name (see below) | `src/Classes/ModDB.lua:214` |
| `OVERRIDE` | `Override(...)` | value of the first matching mod whose tags pass (store order, then parent); `nil` if none | `src/Classes/ModDB.lua:344` |
| `FLAG` | `Flag(...)` | `true` if any matching mod is truthy after tags | `src/Classes/ModDB.lua:297` |
| `LIST` | `List(...)` | array of all evaluated values (failed tags skipped) | `src/Classes/ModDB.lua:391` |
| `MAX` | `Max(...)` | largest evaluated value above 0, else `nil` | `src/Classes/ModStore.lua:369` |
| any | `Tabulate(type, ...)` | `{ value, mod }` rows; drops zero values unless `OVERRIDE` | `src/Classes/ModDB.lua:438`, `:454` |
| any | `SumPositiveValues` / `SumNegativeValues` | sum of only the positive / negative tabulated values (first name only) | `src/Classes/ModStore.lua:228`, `:247` |

`Combine(type, cfg, ...)` dispatches to the matching function (`src/Classes/ModStore.lua:182`).

### `MORE` rounding

Per store level and per mod name (`src/Classes/ModDB.lua:242-250`):

```
modResult = product over matching mods of (1 + value/100)
if any matching mod is in data.highPrecisionMods[name]["MORE"] with precision p:
    result = floor(result * modResult * 10^p) / 10^p
else:
    result = result * round(modResult, 2)
total = result * parent:More(...)
```

- Each store level (skill list, then actor DB) rounds its own product to 2 decimals before being multiplied together, so `More` is not always the exact product of all `(1 + x/100)`.
- In `MoreInternalMulti`, `modPrecision` is not reset between names, so once one name hits a high-precision entry the later names also use floor-to-precision (`src/Classes/ModDB.lua:256-289`).
- `data.highPrecisionMods` (`src/Modules/Data.lua:482`) only lists `BASE` entries today (e.g. `CritChance` 2, `LifeRegenPercent` 2, `LifeRegen` 1, `DamageLifeLeech` 2), so in practice `MORE` uses `round(x, 2)`.

## Tag evaluation (`EvalMod`)

`EvalMod(mod, cfg, globalLimits)` starts from `value = mod.value` and processes tags in order (`src/Classes/ModStore.lua:490`). A *gate* tag returns `nil` when not satisfied (the mod is ignored); a *scaling* tag changes `value`. When `value` is a table, scaling applies to `value.mod.value` (for `LIST` mods wrapping another mod, e.g. `MinionModifier`) or to `value.value`, on a copy.

### Scaling tags

| Tag | Formula | Source |
|---|---|---|
| `Multiplier` | `base = GetMultiplier(var)` (or the sum over `varList`); `div` may come from `divVar`; `mult = floor(base / div + 0.0001)`; if `limit` (or `limitVar`) and not `limitTotal`/`limitNegTotal`: `mult = min(mult, limit)`; if `invert` and `mult ~= 0`: `mult = 1 / mult`; `value = value * mult + base_tag`; then `limitTotal`: `value = min(value, limit)`; `limitNegTotal`: `value = max(value, limit)` | `src/Classes/ModStore.lua:496-573` |
| `PerStat` | `base = GetStat(stat)` (or sum over `statList`); `mult = floor(base / div + 0.0001)`; `limit` caps `mult`, or caps the result with `limitTotal`; `value = value * mult + base_tag` | `src/Classes/ModStore.lua:605-653` |
| `PercentStat` | `mult = GetStat(stat) * percent / 100` (`percent` or `percentVar`); `floor` option floors `mult`; `limit` caps `mult` (or result with `limitTotal`); `value = ceil(value * mult + base_tag)` | `src/Classes/ModStore.lua:654-703` |
| `DistanceRamp` | needs `cfg.skillDist` (only set in effective mode) else gate fails; `ramp = {{dist, mult}, ...}`; clamps to first/last point, linear interpolation between points: `value = value * (m_i + (m_{i+1} - m_i) * (dist - d_i) / (d_{i+1} - d_i))` | `src/Classes/ModStore.lua:722-738` |
| `Limit` | `value = min(value, limit)`, or `max(value, -limit)` with `neg` | `src/Classes/ModStore.lua:739-741` |

Notes:
- `base_tag` is the tag's `base` field (default 0), e.g. base life `12 * Level + 16` comes from `{ type = "Multiplier", var = "Level", base = 16 }` (`src/Modules/CalcSetup.lua:982`).
- The `+ 0.0001` guards against float error before flooring, e.g. "per 10 Strength" with 99.99999 Str.
- `actor` on `Multiplier`/`PerStat`/`PercentStat` reads the value from another actor (`enemy`, `parent`, `player`) via `getActor` (`src/Classes/ModStore.lua:73`). For `Multiplier`, a missing actor makes the mod fail; for `PerStat`/`PercentStat` it falls back to self. `limitActor` reads the `limitVar` from another actor.

### Gate tags

| Tag | Passes when | Source |
|---|---|---|
| `MultiplierThreshold` | `GetMultiplier(var)` (or `varList` sum) `>= threshold` (`threshold` or `thresholdVar`); with `upper`: `<= threshold`; with `equals`: `== threshold` | `src/Classes/ModStore.lua:574-604` |
| `StatThreshold` | `GetStat(stat)` `>= threshold` (`threshold` or `thresholdStat`, optionally times `thresholdPercent`/100); `upper`: `<=` | `src/Classes/ModStore.lua:704-721` |
| `Condition` | `GetCondition(var)` or `cfg.skillCond[var]` (any of `varList`); `neg` inverts. Special case for weapons flagged `countsAsAll1H` | `src/Classes/ModStore.lua:742-772` |
| `ActorCondition` | condition on another actor (`enemy`, `parent`, `player`); with only `actor` and no `var`, passes when `cfg.actor == tag.actor` | `src/Classes/ModStore.lua:773-799` |
| `ItemCondition` | item in `itemSlot` (or both / all slots) matches `searchCond` text, `rarityCond`, `corruptedCond`; Kalandra's Touch mirrors the other ring | `src/Classes/ModStore.lua:800-856` |
| `SocketedIn` | `cfg.slotName`, gem keyword, socket colour / socket count conditions | `src/Classes/ModStore.lua:857-891` |
| `SkillName` | `cfg.skillName` (or `summonSkillName`) equals / contains (`partialMatch`) the name; `includeTransfigured` compares game ids | `src/Classes/ModStore.lua:892-926` |
| `SkillId` | `cfg.skillGrantedEffect.id == skillId` | `src/Classes/ModStore.lua:927` |
| `SkillPart` | `cfg.skillPart` in `skillPart`/`skillPartList` | `src/Classes/ModStore.lua:931` |
| `SkillType` | `cfg.skillTypes` has any of `skillType`/`skillTypeList` | `src/Classes/ModStore.lua:952` |
| `GemTag` | `cfg.skillGem.tags` has the tag | `src/Classes/ModStore.lua:970` |
| `BaseFlag` | the gem's first stat set `baseFlags[baseFlag]` | `src/Classes/ModStore.lua:989` |
| `SlotName` | `cfg.slotName` in `slotName`/`slotNameList` | `src/Classes/ModStore.lua:1002` |
| `ModFlagOr` | `band(cfg.flags, modFlags) ~= 0` | `src/Classes/ModStore.lua:1023` |
| `KeywordFlagAnd` | all `keywordFlags` bits on `cfg.keywordFlags` | `src/Classes/ModStore.lua:1030` |
| `MonsterTag` | the actor is a minion whose `monsterTags` include the tag | `src/Classes/ModStore.lua:1037` |

All gate tags except `MultiplierThreshold`/`StatThreshold`/`SkillId`/`ModFlagOr`/`KeywordFlagAnd` accept `neg = true`.

Tags not handled by `EvalMod` (they are metadata for other code): `GlobalEffect` (buff/aura/curse grouping, read in `src/Modules/CalcActiveSkill.lua:73` and `src/Modules/CalcPerform.lua:2965`) and `IgnoreCond` (hides the condition from the Config tab scan, `src/Modules/Calcs.lua:641`).

## Conditions, multipliers and stats

| Function | Formula | Source |
|---|---|---|
| `GetCondition(var, cfg)` | `cfg.overrideCond[var]` if set; else `self.conditions[var]` or `parent:GetCondition(var)` or `Flag("Condition:"..var)` | `src/Classes/ModStore.lua:409-415` |
| `GetMultiplier(var, cfg)` | `Override("Multiplier:"..var)` if any; else `self.multipliers[var] + parent.multipliers[var] + Sum("BASE", "Multiplier:"..var)` | `src/Classes/ModStore.lua:421-423` |
| `GetStat(stat, cfg)` | `actor.output[stat]`, else `cfg.skillStats[stat]`, else 0 | `src/Classes/ModStore.lua:428-471` |

`GetStat` special cases:
- `ManaReservedPercent` / `LifeReservedPercent`: `min(floor(ReservedBase / Mana(or Life) * 100), 100)` for the aura/reserving skill named in `cfg.skillName`; 0 when the pool is 0 (`src/Classes/ModStore.lua:429-459`).
- `ManaUnreserved` returns `output.Mana` when the stored value is NaN (`src/Classes/ModStore.lua:461-463`).

Because `PerStat` reads `actor.output`, a mod that depends on a stat only sees the value already written to `output` at the time it is queried. The pipeline order in [README](README.md#calculation-pipeline) therefore matters (e.g. attributes are computed before anything that scales "per Strength").

## Global limits

Mods with `globalLimit` and `globalLimitKey` on any tag share a cap across all mods with the same key within one `Sum`/`More`/`Tabulate` call on a `ModDB` (`src/Classes/ModStore.lua:1071-1082`):

```
running = globalLimits[key] (starts at 0)
if running + value > globalLimit: value = globalLimit - running
globalLimits[key] = running + value
```

`ModList` sum/more queries do not pass a `globalLimits` table (`src/Classes/ModList.lua:125`, `:164`), so the cap only applies to mods summed from a `ModDB`.

## Scaling mods (`ScaleAddMod`)

`store:ScaleAddMod(mod, scale, roundToNearest)` adds a scaled copy of a mod (`src/Classes/ModStore.lua:82-119`). `ScaleAddList` does it for a list (`:127`). Used for buff/aura/curse effect, flask/charm effect, rune/soul core effect, jewel effect and similar (`src/Modules/CalcPerform.lua:1520`, `:1661`, `:2156`, `:2513`; `src/Classes/Item.lua:2934`).

1. If `scale == 1` or any tag has `unscalable = true`, the mod is added unchanged.
2. If the value is a table with `keyOfScaledMod` (e.g. "+1 to level of gems"): `level` keys use `floor(v * scale)`; other keys use `round(v * scale, 2)`.
3. For a numeric value (or `value.mod.value`):

| Case | New value |
|---|---|
| `data.highPrecisionMods[name][type] = p`, or the value is non-integer (uses `data.defaultHighPrecision = 1`) | `floor(v * scale * 10^p) / 10^p` |
| `roundToNearest` (curses: `src/Modules/CalcPerform.lua:2513`) | `roundSymmetric(v * scale)` (half away from zero) |
| otherwise | `modf(round(v * scale, 2))` (truncate toward zero after rounding to 2 dp) |

`data.highPrecisionMods` (`src/Modules/Data.lua:482`) entries (all `BASE`):

| Precision | Mods |
|---|---|
| 2 | `CritChance`, `SelfCritChance`, `LifeRegenPercent`, `ManaRegenPercent`, `EnergyShieldRegenPercent`, `WardRegenPercent`, `LifeDegenPercent`, `ManaDegenPercent`, `EnergyShieldDegenPercent`, `*DamageLifeLeech`, `*DamageManaLeech`, ... |
| 1 | `LifeRegen`, `ManaRegen`, `EnergyShieldRegen`, `WardRegen`, `RageRegen`, `LifeDegen`, `ManaDegen`, `EnergyShieldDegen`, ... |

See the file for the full list.

## `calcLib` helpers

| Helper | Formula | Source |
|---|---|---|
| `calcLib.mods(store, cfg, names...)` | returns `inc = 1 + Sum("INC", cfg, names...)/100` and `more = More(cfg, names...)` | `src/Modules/CalcTools.lua:26` |
| `calcLib.mod(store, cfg, names...)` | `inc * more` | `src/Modules/CalcTools.lua:16` |
| `calcLib.val(store, name, cfg)` | `Sum("BASE", cfg, name) * calcLib.mod(store, cfg, name)`; 0 when BASE is 0 | `src/Modules/CalcTools.lua:50` |

Querying several names at once sums their INC together (additive with each other) and multiplies their MORE products, which is how generic and specific mods stack, e.g. `calcLib.mod(modDB, cfg, "Damage", "PhysicalDamage")`.
