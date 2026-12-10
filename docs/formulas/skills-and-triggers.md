# Skills: Stats, Duration, Cooldown, Costs

How an active skill is assembled (gem level/quality stats, supports, flags, minions) and how its duration, cooldown, uptime and resource costs are computed.

Back to [README.md](README.md) for shared notation (`Sum`, `INC`, `More`, `calcLib.mod`, `Override`, `Flag`). Trigger rates and meta-gem Energy live in [triggers.md](triggers.md).

## Contents

- [Constants](#constants)
- [Numeric helpers](#numeric-helpers)
- [Building an active skill](#building-an-active-skill)
  - [Gem stats from level and quality](#gem-stats-from-level-and-quality)
  - [Stat to mod mapping](#stat-to-mod-mapping)
  - [Supports](#supports)
  - [Skill flags and keyword flags](#skill-flags-and-keyword-flags)
  - [Level data copied into the skill](#level-data-copied-into-the-skill)
  - [Base damage multiplier](#base-damage-multiplier)
  - [Minions](#minions)
- [Skill type stats](#skill-type-stats)
- [Cooldown](#cooldown)
- [Duration](#duration)
- [Uptime](#uptime)
- [Warcries](#warcries)
- [Traps and mines](#traps-and-mines)
- [Costs](#costs)
- [Crossbow ammo](#crossbow-ammo)

## Constants

| Name | Value | Source |
|---|---|---|
| `data.misc.ServerTickTime` | `0.033` s | `src/Modules/Data.lua:240` |
| `data.misc.ServerTickRate` | `1 / 0.033` = 30.30 ticks/s | `src/Modules/Data.lua:241` |
| `data.misc.BuffExpirationSlowCap` | `0.25` | `src/Modules/Data.lua:245` |
| `data.misc.TemporalChainsEffectCap` | `75` | `src/Modules/Data.lua:244` |
| `data.misc.MinionRevivalTimeBase` | `global_resummon_time_ms / 1000` | `src/Modules/Data.lua:281` |
| `data.misc.SpectreBeastDamageFixup` | `1.25` | `src/Modules/Data.lua:316` |
| `data.gameConstants.SkillDamageBaseEffectiveness` | `3.885209` | `src/Data/Misc.lua:34` |
| `data.minionLevelTable` | `{2, 4, 6, ..., 80}` (gem level N -> 2N) | `src/Data/Misc.lua:17` |
| Base `WarcryCastTime` | `0.8` s | `src/Modules/CalcSetup.lua:67` |
| Cost `Divisor` | `1` for flat/percent costs, `60` for `*PerMinute` costs | `src/Data/Costs.lua` |

"Rounded to server tick" below always means `x = ceil(x * ServerTickRate) / ServerTickRate`.

## Numeric helpers

| Helper | Formula | Source |
|---|---|---|
| `calcLib.mods(store, cfg, names...)` | returns `inc = 1 + Sum("INC", names)/100`, `more = More(names)` | `src/Modules/CalcTools.lua:26` |
| `calcLib.mod(store, cfg, names...)` | `inc * more` | `src/Modules/CalcTools.lua:16` |
| `calcLib.val(store, name, cfg)` | `Sum("BASE", name) * calcLib.mod(name)`; `0` if the BASE sum is `0` | `src/Modules/CalcTools.lua:50` |
| `round(x, dec)` | `floor(x * 10^dec + 0.5) / 10^dec` (half up) | `src/Modules/Common.lua:722` |
| `floor(x, dec)` | `floor(x * 10^dec + 0.0001) / 10^dec` (epsilon-tolerant truncate) | `src/Modules/Common.lua:734` |
| `calcLib.getGemStatRequirement(level, multi, isSupport)` | `0` if support or `multi == 0`; else `req = round((5 + (level - 3) * 1.7) * (multi/100)^0.9) + 4`, and `0` if `req < 8` | `src/Modules/CalcTools.lua:152` |
| `calcLib.validateGemLevel(gem)` | clamp level to `[1, #levels]`, else `naturalMaxLevel`, else any existing level | `src/Modules/CalcTools.lua:60` |
| `calcLib.doesTypeExpressionMatch(check, types, minionTypes)` | evaluates a postfix expression of `SkillType`s with `AND`/`OR`/`NOT`; true if any stack entry is true | `src/Modules/CalcTools.lua:81` |
| `calcLib.getConvertedModTags(mod, mult, minionMods)` | copies tags; `limitTotal` tags get `limit * mult`; parent `ActorCondition` becomes `Condition` for minion mods | `src/Modules/CalcTools.lua:238` |

### Support compatibility

`calcLib.canGrantedEffectSupportActiveSkill(support, skill)` (`src/Modules/CalcTools.lua:108`) returns false if any of these hold, in order:

1. the active skill has `cannotBeSupported`;
2. support has `supportGemsOnly` and the active skill is not from a gem;
3. support and active skill both come from items;
4. `excludeSkillTypes` matches the skill's types (summoner's types for minion skills);
5. support `isTrigger` and the actor is not the player.

Otherwise true if `requireSkillTypes` is empty or matches the skill types (plus minion skill types unless `ignoreMinionTypes`).

## Building an active skill

### Gem stats from level and quality

`calcLib.buildSkillInstanceStats(skillInstance, grantedEffect, statSet, includeAltQualityStats)` (`src/Modules/CalcTools.lua:161`):

- Quality (`:163-176`): for each `qualityStats` entry `{stat, perQuality}`:
  `stats[stat] += modf(perQuality * quality)` (truncated toward zero). `altQualityStats` are added the same way only when `env.useAltGemQualityStats`.
- Per-level stats (`:181-224`), by `statInterpolation[index]` of the stat set level:

| Interpolation | Value |
|---|---|
| none / `1` | the stored level value; `1` if missing |
| `3` (effectiveness) | `round(E * levelValue)` |
| `2` (linear) | `round(prev + (next - prev) * (actorLevel - prevReq) / (nextReq - prevReq))` between the current and next gem level entries (code comment: "just guessing how this works") |

Effectiveness `E` (`:189-192`), computed once per call:

```
E = SkillDamageBaseEffectiveness * baseEffectiveness
    * (1 + incrementalEffectiveness * (actorLevel - 1))
    * (1 + damageIncrementalEffectiveness) ^ (actorLevel - 1)
```

`baseEffectiveness` defaults to `1`, the two incrementals to `0`. `actorLevel` is the stat set level's `actorLevel`, except when the stat set has fewer than 5 levels it uses `skillInstance.actorLevel` (the minion level for minion skills) if set (`:188`). Linear interpolation uses `actorLevel = skillInstance.actorLevel or levelRequirement or 1` (`:180`).

- `constantStats` are added unchanged (`:225-229`).

### Stat to mod mapping

`mergeStatSet` (`src/Modules/CalcActiveSkill.lua:80`) turns each stat into mods through the stat map:

```
modValue = map.value or statValue * (map.mult or 1) * scalar / (map.div or 1) + (map.base or 0)
scalar   = 1 + Sum("BASE", "Multiplier:<scalar>") / 100      -- only if the map declares a scalar
```

Sources: `src/Modules/CalcActiveSkill.lua:101`, `:106`, scalar `:54-67`. With a selected stat set, other stat sets only contribute mods tagged `GlobalEffect` (`:128-139`).

### Supports

`calcs.createActiveSkill` (`src/Modules/CalcActiveSkill.lua:144`):

- Pass 1 adds `addSkillTypes` from compatible supports; rejected supports are retried until no new one becomes compatible (`:185-211`), so support order does not matter.
- Pass 2 attaches every compatible support and its `addFlags` (`:213-231`).

Per-support level data merged in `calcs.buildActiveSkillModList` (`src/Modules/CalcActiveSkill.lua:745-789`):

| Support level field | Effect |
|---|---|
| `manaMultiplier` | `SupportManaMultiplier` MORE |
| `reservationMultiplier` | `ReservationMultiplier` MORE |
| `spiritReservationFlat` | `ExtraSpirit` BASE |
| `cooldown` | `CooldownRecovery` BASE (added cooldown seconds) |
| `storedUses` | `skillData.storedUses` |
| `PvPDamageMultiplier` | `PvpDamageMultiplier` MORE |
| non-hidden support | `Multiplier:SupportCount` +1 |
| a second `isTrigger` support | skill disabled ("supported by more than one trigger") |

Then: `GemLevel` BASE = gem level (or inherited level), `GemQuality` BASE = quality, `GemCorruptionLevel` for corrupted gems (`:792-802`). Skills granted by a support gem inherit the level of the active skill that support is applied to (`:440-461`).

### Skill flags and keyword flags

`src/Modules/CalcActiveSkill.lua:581-663`. Mod flags (`skillCfg.flags`) = skill flags OR weapon flags (`:693`).

| Condition | `ModFlag` | Condition | `KeywordFlag` |
|---|---|---|---|
| `hit` | `Hit` | `hit` | `Hit` |
| `attack` or `nonWeaponAttack` | `Attack` | type `Aura`/`AppliesCurse`/`Warcry`/`Movement`/`Vaal` | same name |
| else `thorns` | `Thorns` | type `Lightning`/`Cold`/`Fire`/`Chaos`/`Physical` | same name |
| else | `Cast` (+ `Spell` if `spell`) | main hand is a bow | `Bow` |
| `melee` | `Melee` | `brand` / `arrow` | `Brand` / `Arrow` |
| else `projectile` | `Projectile` (also sets `chaining`) | `totem` / else `trap` / else `mine` | `Totem` / `Trap` / `Mine` |
| `area` | `Area` | type `Attack` | `Attack` |
| | | type `Spell` and not `cast` flag | `Spell` |

`hit` is set from base flags or skill types `Attack`/`Damage`/`Projectile` (`src/Modules/CalcActiveSkill.lua:179`). If none of totem/trap/mine and not `Triggered`, `selfCast = true` (`:655-657`).

### Level data copied into the skill

From the active gem's `grantedEffectLevel` (`src/Modules/CalcActiveSkill.lua:836-861`):

| Field | Effect |
|---|---|
| `reservationMultiplier` | `ReservationMultiplier` MORE |
| `critChance` | `skillData.CritChance` |
| `damageMultiplier` | `Damage` MORE with `ModFlag.Attack` |
| `attackTime`, `attackSpeedMultiplier`, `cooldown`, `storedUses`, `soulPreventionDuration` | copied into `skillData` |

`noReservation` gem instances zero `mana/life/spirit` `ReservationFlat`/`ReservationPercent` (`:827-832`). Mods tagged `GlobalEffect` are moved out of the skill mod list into buffs; BASE/INC mods with the same parameters are summed into one (`:1059-1132`).

### Base damage multiplier

Hit base damage per type (`src/Modules/CalcOffence.lua:4154-4159`):

```
baseMultiplier = grantedEffectLevel.baseMultiplier or skillData.baseMultiplier or 1
addedMult      = calcLib.mod("Added<Type>Damage", "AddedDamage")
BaseMin        = (source<Type>Min + skillData.<Type>BonusMin + addedMin * addedMult) * baseMultiplier
```

`skillData.baseMultiplier` comes from stat `active_skill_has_%_standard_scaling_attack_damage` / 100 (`src/Data/SkillStatMap.lua:2281`). Added-damage effectiveness is the `AddedDamage` MORE mod (stats `added_damage_+%_final`, `active_skill_added_damage_+%_final`, `src/Data/SkillStatMap.lua:1115-1120`). See [offence.md](offence.md) for the rest of the hit pipeline.

### Minions

`src/Modules/CalcActiveSkill.lua:949-1048`, `calcs.createMinionSkills` `:1141`.

- Minion level, first that applies (`:974-979`), then clamped to `[1, 100]`:
  1. `minionLevelIsEnemyLevel` -> enemy level;
  2. `minionLevelIsTriggeredSkillLevel` -> `minionLevelTable[supported skill level]`;
  3. `minionLevelIsPlayerLevel` -> `min(characterLevel, minionLevelIsPlayerLevel)`;
  4. `skillData.minionLevel`;
  5. `minionLevelTable[gem level]`, else `1`.
- Default minion weapon (`:988-1023`):
  ```
  damage      = floor(damageTable[level]) * minionData.damage   (* attackTime unless baseDamageIgnoresAttackSpeed)
  PhysicalMin = floor(damage * (1 - damageSpread))
  PhysicalMax = floor(damage * (1 + damageSpread))
  AttackRate  = 1 / attackTime
  ```
  `damageTable` is the monster table for Spectre/Companion/hostile minions, else the ally table.
- Spectre/Companion `hiddenDamageFixup = round(allyTable[level] / damageTable[level] * SpectreBeastDamageFixup, 2) - 1` (`:990`).
- Minion skill actor mods (`:718-725`): with `damageFixup`, `Damage` MORE `-100 * damageFixup` and `Speed` MORE `+100 * damageFixup` (attacks); otherwise if `minionData.damage ~= 1`, `AddedDamage` MORE `(damage - 1) * 100` on attacks, with a negated Spectre/Companion skill-name tag.
- Minion skill gem level = highest level whose `levelRequirement <= minion level`; quality 0 (`:1165-1184`).
- `minionSkill.skillData.damageEffectiveness = 1 + minionDamageEffectiveness / 100` (`:1196`). No calc module reads `damageEffectiveness` in this tree.

## Skill type stats

`src/Modules/CalcOffence.lua:1418-1660`. `Proj = Sum("BASE","ProjectileCount") + 2 * Sum("BASE","TwoAdditionalProjectilesChance")/100 + Sum("BASE","SurpassingProjectileChance")/100`.

| Output | Formula | Source |
|---|---|---|
| `ActiveMinionLimit` | `floor(Override(limit) or calcLib.val(<minion limit stat>) + calcLib.val("ActiveMinionLimit"))` | `:1421` |
| `SummonedMinionsPerCast` | `floor(calcLib.val("MinionPerCastCount"))`, `1` if `0` | `:1423` |
| `ChainMax` | `(Sum("BASE","ChainCountMax"[, "BeamChainCountMax"]) + Sum("BASE","ChainChance")/100) * More(same)`; `+ (Proj - 1) * More("ProjectileCount")` with `AdditionalProjectilesAddChainsInstead` | `:1432-1436` |
| `TerrainChain` | `min(Sum("BASE","TerrainChainChance"), 100)` | `:1433` |
| `Chain`, `ChainRemaining` | `min(ChainMax, Sum("BASE","ChainCount"))`, `max(0, ChainMax - Chain)` | `:1438-1439` |
| `ProjectileCount` | `1` with `NoAdditionalProjectiles`, else `Proj * More("ProjectileCount")` | `:1447-1454` |
| `BounceCount` | `(Proj + Sum("BASE","BounceCount") - 1) * More("ProjectileCount")` with `AdditionalProjectilesAddBouncesInstead` | `:1456-1459` |
| `SplitCount` | `Sum("BASE","SplitCount") + enemy Sum("BASE","SelfSplitCount")`, `+ (Proj - 1) * More("ProjectileCount")`, `+ ChainCountMax` with the respective "instead" flags | `:1469-1476` |
| `ForkCountMax` | `min(Sum("BASE","ForkCountMax"), 2 if ForkTwice else 1)` when `ForkOnce` | `:1480-1486` |
| `PierceCount` | `100` with `PierceAllTargets`; else `Sum("BASE","PierceCount") + Sum("BASE","PierceChance")/100` | `:1495-1502` |
| `ProjectileSpeedMod` | `calcLib.mod("ProjectileSpeed")` | `:1509` |
| `WeaponRange` | `min(100, weapon ranges) + 2` for `MeleeSingleTarget`; weapon range = `range + MeleeWeaponRange + 10 * MeleeWeaponRangeMetre`, unarmed `6 + UnarmedRange + 10 * UnarmedRangeMetre` | `:1517-1531` |
| `StrikeTargets` | `1 + Sum("BASE","AdditionalStrikeTarget")` | `:1539` |
| `AuraEffectMod` | `calcLib.mod("AuraEffect"[, "SkillAuraEffectOnSelf"]) * calcLib.mod("Magnitude")` | `:1546` |
| `SpiritReservedMod` | `calcLib.mod("SpiritReserved","Reserved") * floor(calcLib.mod("ReservationMultiplier"), 4) / max(0, calcLib.mod("SpiritReservationEfficiency","ReservationEfficiency"))` (0 unless both mods > 0) | `:1555` |
| `CurseDelay` | `((skillData.curseDelay or 0) + Sum("BASE","CurseDelayBase")) / calcLib.mod("CurseActivation") * calcLib.mod("CurseDelay")`, rounded to server tick | `:1579-1581` |
| `PerfectTiming` | `Sum("BASE","PerfectTimingBase") * calcLib.mod("PerfectTiming")` | `:1605` |
| `MinionRevivalSpeed` | `(Override("BaseReviveTime") or MinionRevivalTimeBase) / calcLib.mod("MinionRevivalSpeed")` | `:1618` |
| `HazardRearmChance` | `min(Sum("BASE","HazardRearmChance"), 100)`, also added as `DPS` MORE | `:1649-1650` |
| `DetonationTime` | `Sum("BASE","DetonationTime") * calcLib.mod("DetonationTime")` | `:2182` |

Area of effect (`calcAreaOfEffect`) is documented in [offence.md](offence.md). Full Spirit reservation is in [attributes-and-pools.md](attributes-and-pools.md).

## Cooldown

`calcSkillCooldown(skillModList, skillCfg, skillData)` (`src/Modules/CalcOffence.lua:410`):

```
cooldownBase = (skillData.cooldown or 0) + Sum("BASE", "CooldownRecovery")
             + Sum("BASE", "CooldownRecoveryFromTemporalis")     -- only if skillData.cooldown exists
cooldown     = Override("CooldownRecovery") or cooldownBase / max(0, calcLib.mod("CooldownRecovery"))
cooldown     = max(cooldown, 0.1)                                -- only if base cooldown and Temporalis mod ~= 0
```

- BASE `CooldownRecovery` is added seconds (support `cooldown` level field adds it, `src/Modules/CalcActiveSkill.lua:767`); INC/MORE `CooldownRecovery` is recovery rate.
- Server tick: if `storedUses > 1`, `VaalStoredUses > 1` or `Sum("BASE","AdditionalCooldownUses") > 0`, the cooldown is **not** rounded; otherwise `cooldown = ceil(cooldown * ServerTickRate) / ServerTickRate` (`:425-432`).
- Returns `cooldown, rounded, addedCooldown, noCooldownChance, unroundedCooldown`. `noCooldownChance = Sum("BASE","CooldownChanceNotConsume")`, stored as a fraction (`src/Modules/ModParser.lua:3441` divides by 100).

Outputs (`src/Modules/CalcOffence.lua:1808-1837`), when not a trap and `skillData.cooldown` or BASE `CooldownRecovery > 0`:

```
Cooldown          = calcSkillCooldown(...)
EffectiveCooldown = Cooldown * (1 - noCooldownChance)   if config cooldownMode == "AVERAGE" and chance > 0
                  = Cooldown                             otherwise
StoredUses        = skillData.storedUses + Sum("BASE", "AdditionalCooldownUses")      (:1842)
```

Cooldown limits cast rate: `Speed = min(Speed, Repeats / Cooldown)` unless `CooldownDoesNotLimitSkillSpeed` (`src/Modules/CalcOffence.lua:3007-3011`). Trigger rate caps from cooldown are in [triggers.md](triggers.md).

## Duration

`src/Modules/CalcOffence.lua:1995-2144`. Shared debuff factor (`:1996-1999`, same as `calcBuffExpirationMult` `:448`):

```
debuffDurationMult = 1 / max(BuffExpirationSlowCap, calcLib.mod(enemyDB, "BuffExpireFaster"))   -- effective mode only, else 1
```

Every duration is floored at modifier `0` (`max(mod, 0)`) and rounded up to server tick.

| Output | Base | Modifier | Debuff mult if | Source |
|---|---|---|---|---|
| `Duration` | `skillData.duration + Sum("BASE","Duration","PrimaryDuration")` | `DurationMod = calcLib.mod("Duration","PrimaryDuration","DamagingAilmentDuration"[,"MineDuration"])` | `skillData.debuff` | `:2001-2015` |
| `DurationSecondary` | `durationSecondary + Sum("BASE","Duration","SecondaryDuration")` | `calcLib.mod("Duration","SecondaryDuration","DamagingAilmentDuration"[,"MineDuration"])` | `debuffSecondary` | `:2030-2038` |
| `DurationTertiary` | `durationTertiary + Sum("BASE","Duration","TertiaryDuration")` | `calcLib.mod("Duration","TertiaryDuration","DamagingAilmentDuration"[,"MineDuration"])` | `debuffTertiary` | `:2057-2065` |
| `AuraDuration` | `skillData.auraDuration` | `calcLib.mod("Duration","DamagingAilmentDuration")` | no | `:2084-2089` |
| `ReserveDuration` | `skillData.reserveDuration` | same as aura | no | `:2099-2104` |
| `SoulGainPreventionDuration` | `soulPreventionDuration` | `calcLib.mod("SoulGainPreventionDuration", "Duration" or "DamagingAilmentDuration"[, "MineDuration"])` | no; minimum 1 tick: `max(ceil(x * tickRate), 1) / tickRate` | `:2114-2119` |
| `TotemDuration` | `Sum("BASE","TotemDuration")` | `TotemDurationMod = max(calcLib.mod("TotemDuration"), 0)` | no | `:2129-2132` |

```
Duration = ceil(base * mod * debuffMultIfDebuff * ServerTickRate) / ServerTickRate
```

- `MineDuration` joins the list only when `skillData.mineDurationAppliesToSkill`.
- `Duration` is skipped when `base <= 0` or the minion has `<MinionType>PermanentDuration` (`:2010`).
- `calcSkillDuration` (`:452`) is the unrounded helper (`base * max(mod, 0)`, times debuff mult if `debuff`); used by warcries.

## Uptime

`src/Modules/CalcOffence.lua:2146-2177`, skipped for `Vaal` skills. For each of `Duration`, `DurationSecondary`, `DurationTertiary`, `AuraDuration`, `reserveDuration` with both duration and `output.Cooldown` non-zero:

```
<type>Uptime = 100 * min(1, duration / (cooldown + duration))   if Flag("NoCooldownRecoveryInDuration")
             = 100 * min(1, duration / cooldown)                otherwise
```

The list uses lowercase `reserveDuration` while the output key is `ReserveDuration` (`:2150` vs `:2104`), so reserve uptime never computes.

## Warcries

| Output | Formula | Source |
|---|---|---|
| `WarcryCastTime` | `speed = min(calcLib.mod("WarcrySpeed") * actionSpeedMod / Sum("BASE","WarcryCastTime"), ServerTickRate)`; `time = 1 / speed`; `0` with `InstantWarcry` or `SupportedByAutoexertion` | `src/Modules/CalcOffence.lua:436-445` |
| `WarcryEffectMod` | `calcLib.mod("WarcryEffect","BuffEffect") * uptime`, `uptime = 1` with `Condition:WarcryMaxHit`, else `min(calcSkillDuration / calcSkillCooldown, 1)` | `:1629-1633` |

`actionSpeedMod` is `calcs.actionSpeedMod(actor)` (`src/Modules/CalcPerform.lua:1021`), see [attributes-and-pools.md](attributes-and-pools.md):
`1 + (max(-TemporalChainsEffectCap, INC TemporalChainsActionSpeed) + INC ActionSpeed) / 100`, floored at `MinimumActionSpeed/100`, capped at `(100 - MaximumActionSpeedReduction)/100`; only positive INC counted with `UnaffectedBySlows`.

## Traps and mines

`src/Modules/CalcOffence.lua:1742-1900`.

```
TrapThrowingSpeed = min(1 / Sum("BASE","TrapThrowingTime") / timeMod * calcLib.mod("TrapThrowingSpeed") * ActionSpeedMod, ServerTickRate)
  timeMod = calcLib.mod("SkillTrapThrowingTime")    -- applied only if > 0
TrapThrowCount    = Override or calcLib.val("TrapThrowCount"), forced 1 if the skill has a cooldown
timeOverride      = (1 / TrapThrowingSpeed) / TrapThrowCount
TrapCooldown      = ceil((trapCooldown or cooldown + Temporalis) / calcLib.mod("CooldownRecovery") * tickRate) / tickRate
                    (min 0.1 s with Temporalis; calcSkillCooldown if the trap has no base cooldown)

MineLayingSpeed   = min(1 / Sum("BASE","MineLayingTime") / timeMod * calcLib.mod("MineLayingSpeed") * ActionSpeedMod
                        / (1 + (MineThrowCount - 1) * 0.1), ServerTickRate)
timeOverride      = (1 / MineLayingSpeed) / MineThrowCount [/ TrapThrowCount if also a trap]
```

## Costs

`src/Modules/CalcOffence.lua:2193-2406`. Skipped entirely with `Flag("HasNoCost")`.

Resources (`costs.order`, `:2196`): `Mana, Life, ES, Ward, Soul, Rage, ManaPercent, LifePercent, WardPercent, ManaPerMinute, LifePerMinute, WardPerMinute, ManaPercentPerMinute, LifePercentPerMinute, ESPerMinute, ESPercentPerMinute`. The first 9 are upfront; `*PerMinute` resources are reported as `*PerSecondCost`. Only `Soul` is `unaffectedByGenericCostMults`.

### Pass 1: base cost

```
mult          = floor(More("SupportManaMultiplier"), 4)                              (:2218)
baseCost      = round((Override("Base<R>CostOverride") or grantedEffectLevel.cost[R] or 0) / Divisor, 2)   (:2227-2228)
baseCost     += Sum("BASE", "<R>CostBase")                                          -- upfront only
totalCost     = Sum("BASE", "<R>Cost", "Cost")                                       -- upfront only, flat add after all mults
baseCostNoMult = Sum("BASE", "<R>CostNoMult")
finalBaseCost = floor(baseCost * mult + baseCostNoMult + divineBlessingCorrection)   (:2245-2246)
```

- `ReservationBecomesCost` skills (flat Mana only, `:2234-2241`): `baseCost += ReservationFlat + floor(pool * ReservationPercent / 100)`; `divineBlessingCorrection = round(pool * pct/100 * mult) - floor(pool * pct/100 * mult)`.
- `ManaCostRaw` is tracked only for `Mana` (`baseCostRaw` starts non-nil only there): `baseCost * mult + baseCostNoMult + correction`.

Cost conversions (`:2219-2301`):

| Mod | Value | Effect on target resource |
|---|---|---|
| `BaseManaCostAsLifeCost` | `additionalLifeCost = Sum/100` | Life: `finalBaseCost = round(lifeRaw + round(manaFinal * hybrid) + floor(manaBase * mult) * additionalLifeCost)` (`:2263-2265`) |
| `HybridManaAndLifeCost_Life` | `hybridLifeCost = min(Sum, 100)/100` | same Life formula; upfront Life `totalCost += round(max(0, Sum("BASE","ManaCost")) * hybrid)`; Mana final `ManaCost = floor((1 - hybrid) * ManaCost)` (`:2340-2342`) |
| `ManaCostAsEnergyShieldCost` | `additionalESCost = Sum/100` | ES: `finalBaseCost = round(esRaw + round(manaFinal * additionalESCost))` (`:2273-2275`) |
| `WardCostAsPercentOfManaCost`, `WardCostAsPercentOfLifeCost` | `/100` | Ward `baseCost` and `finalBaseCost += round(ManaFinal * pct) + round(LifeFinal * pct)` (`:2277-2287`) |
| `Flag("CostLifeInsteadOfMana")` | | moves all Mana base/final/total costs onto Life and zeroes Mana (`:2250-2262`) |
| `Flag("CostRageInsteadOfSouls")` | | Rage takes Soul base cost, `mult` set to 1, Soul zeroed (`:2290-2299`) |

In the Life/ES conversion rows, `lifeRaw`/`esRaw` is that resource's own `baseCost * mult + baseCostNoMult`, and `manaFinal` is the Mana `finalBaseCost` from pass 1.

### Pass 2: modifiers, efficiency, rounding

For resources affected by generic multipliers (`:2309-2344`), with `T` = the resource type (`Mana`, `Life`, `ES`, `Ward`, `Rage`):

```
inc            = Sum("INC", "<T>Cost", "Cost")
moreType       = More("<T>Cost")
moreCost       = More("Cost")
costEfficiency = calcLib.mod("<T>CostEfficiency", "CostEfficiency")

C = finalBaseCost
C = max(0, ceil (C * (1 + inc/100)))   if inc < 0       else floor
C = max(0, ceil (C * moreType))        if moreType < 1  else floor
C = max(0, ceil (C * moreCost))        if moreCost < 1  else floor
C = max(0, C / costEfficiency)
C = round(C)                                              -- upfront, non-percent only
<R>Cost = max(0, C + totalCost)
<R>CostRaw = max(0, max(0, (1 + inc/100) * baseCostRaw * moreType * moreCost / costEfficiency) + totalCost)
```

Each step rounds toward the base (reductions round up, increases round down). `ManaCost` INC/MORE is just this with `T = Mana`.

`Soul` (`:2345-2358`): `C = floor(baseCost + baseCostNoMult) * (1 + Sum("INC","SoulCost")/100) * More("SoulCost") / costEfficiency`, then `round` and `+ totalCost`. No `SupportManaMultiplier`, no generic `Cost` mods, no intermediate rounding.

Also set: `<R>HasCost = baseCost > 0 or totalCost > 0 or baseCostNoMult > 0 or finalBaseCost > 0` (`:2304-2305`).

### After costs

| Effect | Formula | Source |
|---|---|---|
| `ManaCostPayablePool` (Eldritch Battery) | `ManaUnreserved + (EnergyShield if Flag("EnergyShieldProtectsMana") else 0)` | `src/Modules/CalcOffence.lua:2398` |
| Sacrificial Zeal | with `Condition:SacrificialZeal` and `ManaHasCost`: `PhysicalMin` and `PhysicalMax` BASE `+= floor(ManaCost * 0.25)` for spells | `:2402-2406` |

## Crossbow ammo

`calcCrossbowAmmoStats` (`src/Modules/CalcOffence.lua:381`) copies `CrossbowBoltCount` and `ReloadSpeed` mods from the matching ammo skill and takes the ammo skill's level `cost`. Bolt count is `Sum("BASE","CrossbowBoltCount")`, minimum 1 without an ammo skill. Reload time `= weaponData.ReloadTime / calcLib.mod("ReloadSpeed","Speed")` (`:368-377`). Its effect on attack rate is in [offence.md](offence.md).
