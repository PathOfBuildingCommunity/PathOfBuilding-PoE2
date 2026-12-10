# Triggers and Meta-Gem Energy

How `src/Modules/CalcTriggers.lua` picks a trigger source and computes `SkillTriggerRate` for triggered skills and Energy-based meta gems.

Back to [README.md](README.md) for shared notation. Cooldown, duration and costs are in [skills-and-triggers.md](skills-and-triggers.md).

## Contents

- [Entry point](#entry-point)
- [Constants](#constants)
- [Shared helpers](#shared-helpers)
- [Meta gems (Energy)](#meta-gems-energy)
  - [Maximum Energy](#maximum-energy)
  - [Energy per event](#energy-per-event)
  - [Hit sources](#hit-sources)
  - [Elemental Ailment sources](#elemental-ailment-sources)
  - [Freeze rate simulation](#freeze-rate-simulation)
  - [Block, dodge roll and charm sources](#block-dodge-roll-and-charm-sources)
  - [Trigger rate](#trigger-rate)
- [Skill-based triggers (defaultTriggerHandler)](#skill-based-triggers-defaulttriggerhandler)
  - [Source selection](#source-selection)
  - [Cooldown cap](#cooldown-cap)
  - [Chance to trigger](#chance-to-trigger)
  - [Cooldown alignment](#cooldown-alignment)
- [How the trigger rate is consumed](#how-the-trigger-rate-is-consumed)

## Entry point

`calcs.triggers(env, actor)` (`src/Modules/CalcTriggers.lua:986`), called for the player and the minion before `calcs.offence` (`src/Modules/CalcPerform.lua:3509`, `:3517`):

1. Skip if the main skill is disabled.
2. Main skill id in `configTable` (`:938`) -> `defaultTriggerHandler`.
3. Else, if the skill has a `triggeredBy` support and `skillData.energyPerCastTimeMs` -> look up `metaGemConfigs[triggeredBy.grantedEffect.id]` (`:383`) and the meta gem in the same socket group (`findMetaGemSkill`, `:68`) -> `metaGemTriggerHandler`.
4. Meta gem not configured -> "not supported yet", assume self-cast.

"Assume self-cast" (`assumeSelfCast`, `:423`) clears `skillData.triggered` so the skill is calculated at its own cast rate.

`calcs.hasTriggerConfig(skill)` (`:980`) marks `configTable` skills as uncacheable on their own mods.

## Constants

| Name | Value | Source |
|---|---|---|
| `data.misc.ServerTickTime` / `ServerTickRate` | `0.033` s / `1 / 0.033` | `src/Modules/Data.lua:240-241` |
| `data.gameConstants.FreezeDuration` | `4` s | `src/Data/Misc.lua:57` |
| `data.gameConstants.FreezeThresholdModifier` | `500` (%) | `src/Data/Misc.lua:59` |
| `data.gameConstants.FreezeModifierDuration` | `14` s | `src/Data/Misc.lua:60` |
| `MonsterPower` default | BASE `20` (a Unique enemy) | `src/Modules/CalcSetup.lua:64` |
| `MonsterPower` config | OVERRIDE from "Monster Power" | `src/Modules/ConfigOptions.lua:727-729` |
| `DodgeRollDistance` / `DodgeRollTime` base | `4.6` m / `1` s | `src/Modules/CalcSetup.lua:62-63` |
| Freeze simulation sample | 32 skipped + 32 measured Freezes | `src/Modules/CalcTriggers.lua:189` |

Meta gem `centienergy` stats are divided by 100 when mapped to `skillData` (`src/Data/SkillStatMap.lua:228-275`):

| `skillData` key | Stat | Meaning |
|---|---|---|
| `maxEnergy` | `generic_ongoing_trigger_maximum_energy` | fixed maximum Energy / Invocation storage |
| `maxEnergyFromSocketedSkills` | `generic_ongoing_trigger_maximum_energy_is_total_of_socketed_skills` | add socketed skill costs to maximum |
| `energyPerCastTimeMs` | `generic_ongoing_trigger_1_maximum_energy_per_Xms_total_cast_time` | on each socketed skill |
| `energyPerPowerOnCrit`, `energyPerPowerOnMeleeHit`, `energyPerPowerOnShock`, `energyPerPowerOnIgnite`, `energyPerPowerOnFreeze` | `cast_on_*_gain_X_centienergy_per_monster_power_*` | Energy per Monster Power |
| `energyOnBlock`, `energyPerMetreDodgeRolling`, `energyPerCharmCharge` | `cast_on_block_*`, `cast_on_dodge_roll_*`, `cast_on_using_charm_*` | flat Energy per event |

Mods: `EnergyGenerated` (INC, on the meta gem), `EnergyGeneratedFromSkill` (MORE, on the source skill), `MaximumEnergy` (INC), `EnergyRefundChance` (BASE %), `EnergyConsumeHalfChance` (BASE %).

## Shared helpers

| Helper | Behaviour | Source |
|---|---|---|
| `isTriggered(skill)` | any of `skillData.triggeredByUnique`, `skillData.triggered`, type `InbuiltTrigger`/`Triggered`, `grantedEffect.triggered`, `srcInstance.triggered` | `:32` |
| `isHitSource(env, skill, cond, allowFakeHit, allowTriggered)` | type `Attack` or `Damage`; not `fakeHit` unless allowed; not triggered unless allowed; used by the player (not `OtherThingUsesSkill`, `UsedByProxy`, totem, trap, mine); in the active weapon set; not disabled; not in `env.limitedSkills`; passes `cond` | `:278-286` |
| `getSourceData(env, skill)` | builds/caches the source skill's full calc output (`calcs.buildActiveSkill`), per-pass cache in `env.triggerSourceCache` | `:292-306` |
| `getMonsterPower(env)` | `Override("MonsterPower") or Sum("BASE","MonsterPower")` | `:138-140` |
| `unmitigatedDamage(output, kind, skillData)` | sum of `<Type>StoredCritAvg` or `<Type>StoredCombinedAvg` over Physical/Lightning/Cold/Fire/Chaos; dual wield: `(MH + OH) / 2` if both > 0 and not `combinesHitsWhenDualWielding`, else `MH + OH` | `:111-134` |
| `roundEnergy(energy, mult)` | `floor(energy * mult * 100 + 1e-9) / 100` (down to 0.01) | `:312-314` |
| `addTriggerSkillMods` | copies the trigger skill's `TriggeredSkillMod` mods onto the triggered skill | `:24-30` |

## Meta gems (Energy)

`metaGemConfigs` (`src/Modules/CalcTriggers.lua:383-419`):

| Hidden support id | Event | Energy function |
|---|---|---|
| `SupportMetaCastOnCritPlayer` | Critical Hit | `hitEnergy`, `energyPerPowerOnCrit`, `onCrit` |
| `SupportMetaCastFireSpellOnHitPlayer`, `SupportMetaCastLightningSpellOnHitPlayer` | melee Hit | `hitEnergy`, `energyPerPowerOnMeleeHit`, melee attacks only |
| `SupportMetaCastOnElementalAilmentPlayer`, `SupportElementalInvocationPlayer` | Elemental Ailment | `hitEnergy` with `calcAilmentEnergy`, fake hits allowed |
| `SupportMetaCastOnBlockPlayer`, `SupportMetaCastCurseOnBlockPlayer` | Block | `blockEnergy` |
| `SupportMetaCastOnDodgePlayer` | dodge roll metre | inline (`:391-415`) |
| `SupportMetaCastOnCharmUsePlayer` | Charm Charge | inline (`:416-418`) |

### Maximum Energy

Energy cost of one socketed skill (`calcSocketedSkillEnergy`, `:57-62`):

```
energyPerSecond = 1000 / energyPerCastTimeMs
SkillEnergy     = baseCastTime * energyPerSecond + Sum("BASE", "TotalCastTime") * energyPerSecond * 2
```

`baseCastTime` is `grantedEffect.castTime` (0 if absent). Added total cast time counts double.

`calcMaxEnergy` (`:84-101`), over skills in the meta gem's socket group with `energyPerCastTimeMs` that are not disabled:

```
MaxEnergy = (Invocation ? 0 : skillData.maxEnergy)
          + Σ SkillEnergy      -- only if maxEnergyFromSocketedSkills or Invocation
```

- `MaxEnergy <= 0` -> assume self-cast (`:444-447`).
- Invocations (`:449-456`): `capacity = round(skillData.maxEnergy * calcLib.mod("MaximumEnergy"))`; `MaxEnergy` is then "Energy per trigger"; `MaxEnergy > capacity` -> assume self-cast. `MaximumEnergy` is not applied to non-Invocation meta gems.

### Energy per event

```
energyMult  = calcLib.mod(metaSkill, "EnergyGenerated")                         (:457)
sourceMult  = More(sourceSkill, "EnergyGeneratedFromSkill")    -- hit sources only, else 1   (:325)
EnergyPerEvent = roundEnergy(baseEnergyPerEvent, sourceMult * energyMult)       (:466)
EnergyPerSecond = EnergyPerEvent * eventRate                                     (:518)
```

If `EnergyPerEvent * eventRate <= 0`: with a source skill, `SkillTriggerRate = 0`; without one, assume self-cast (`:467-483`).

### Hit sources

`hitEnergy` (`:318-340`) evaluates every `isHitSource` skill (with the config's `sourceCond`/`allowFakeHit`) and keeps the one with the highest trigger rate:

```
maxAward    = capacity / (sourceMult * energyMult)      -- Invocations only
energyPerHit = roundEnergy(energy, sourceMult * energyMult)
triggerRate = rate / ceil(MaxEnergy / energyPerHit - 1e-9)     -- 0 if energyPerHit <= 0
```

The first valid source is kept even at trigger rate 0. `energy, rate` come from `config.sourceEnergy` (ailments) or `calcHitEnergy` (`:163-176`), using the source skill's cached output:

```
rate   = (HitSpeed or Speed) * DpsMultiplier * (onCrit ? CritChance : HitChance) / 100
damage = unmitigatedDamage(onCrit ? StoredCritAvg : StoredCombinedAvg)
power  = getMonsterPower()
energy = min(energyStat * power * damage / EnemyAilmentThreshold, power, maxAward)
```

Base Energy per hit is capped at Monster Power. Crit chance already accounts for missing, so it replaces hit chance. `EnemyAilmentThreshold`: see [ailments.md](ailments.md).

### Elemental Ailment sources

`calcAilmentEnergy` (`:227-270`), on the source skill's output:

```
hitRate    = (HitSpeed or Speed) * DpsMultiplier * HitChance / 100      -- returns nothing if <= 0
shockRate  = hitRate * ShockChance / 100
igniteRate = hitRate * IgniteChancePerHit / 100
frozenTime = FreezeDuration * FreezeDurationMod
freezeRate = calcFreezeRate(hitRate, FreezeBuildupAvg, frozenTime)     -- 0 if FreezeBuildupAvg <= 0
rate       = shockRate + igniteRate + freezeRate                         -- returns nothing if <= 0

shockEnergy  = min(energyPerPowerOnShock * power, maxAward)
igniteEnergy = min(energyPerPowerOnIgnite * power * IgniteUnmitigatedDamage / EnemyAilmentThreshold, power, maxAward)
freezeEnergy = min(energyPerPowerOnFreeze * power, maxAward)

energy = (shockRate * shockEnergy + igniteRate * igniteEnergy + freezeRate * freezeEnergy) / rate
```

### Freeze rate simulation

`calcFreezeRate(hitRate, buildup, frozenTime)` (`:184-216`) simulates evenly spaced hits (hit `i` at time `i / hitRate`):

- `penalty = FreezeThresholdModifier / 100 = 5`; each Freeze adds a penalty lasting `FreezeModifierDuration = 14` s from the freezing hit.
- After a Freeze, `max(ceil(frozenTime * hitRate - 1e-9), 1)` hits land on the frozen target and build nothing; buildup resets.
- Per-hit buildup: `buildup / (1 + 5 * activePenalties)` (percent of threshold). The next Freeze needs `ceil((100 - total) / perHit - 1e-9)` hits; when a penalty expires before that, accumulated buildup carries over and the per-hit value is recomputed.
- Runs 64 Freezes; the first 32 are discarded so the penalty stack reaches steady state.

```
FreezeRate = 32 * hitRate / (hits elapsed over the last 32 Freezes)
```

### Block, dodge roll and charm sources

| Source | Energy per event | Events per second | Source |
|---|---|---|---|
| Block | `energyOnBlock` | `(Σ over hit types of (1 - Evade/100) * (1 - Dodge/100) * Block/100) / hitTypes / enemySkillTime`; `0` if `enemySkillTime <= 0` | `:343-372` |
| Dodge roll | `energyPerMetreDodgeRolling` | `floor(distance + 1e-9) / rollTime` (continuous rolling); `0` with `Condition:CannotDodgeRoll` or `rollSpeed <= 0` | `:391-415` |
| Charm | `energyPerCharmCharge` | `Sum("BASE","Multiplier:CharmChargesUsedPerSecond")` (config) | `:416-418` |

Block hit types (`:343-349`): config `enemyDamageType` selects one; `Average` averages Melee, Projectile, Spell, SpellProjectile (not Untyped). Evade/dodge/block outputs per type:

| Type | Evade | Dodge | Block |
|---|---|---|---|
| Melee | `MeleeEvadeChance` | `EffectiveAttackDodgeChance` | `EffectiveBlockChance` |
| Projectile | `ProjectileEvadeChance` | `EffectiveAttackDodgeChance` | `EffectiveProjectileBlockChance` |
| Spell | `SpellEvadeChance` | `EffectiveSpellDodgeChance` | `EffectiveSpellBlockChance` |
| SpellProjectile | `SpellProjectileEvadeChance` | `EffectiveSpellDodgeChance` | `EffectiveSpellProjectileBlockChance` |
| Untyped | - | - | `EffectiveBlockChance` |

`enemySkillTime = enemySpeed_ms (default 700) / (1 + enemy INC Speed / 100) / 1000 / actionSpeedMod(enemy)` (`src/Modules/CalcDefence.lua:1632`).

Dodge roll, with `cfg.skillCond.DodgeRolledRecently = true`:

```
movementSpeed = MovementSpeedMod
rollSpeed     = calcLib.mod("DodgeRollSpeed") * movementSpeed
distance      = floor(calcLib.val("DodgeRollDistance") * sqrt(movementSpeed) * 10 + 1e-9) / 10     -- truncated to 0.1 m
rollTime      = calcLib.val("DodgeRollTime") / sqrt(rollSpeed) / ActionSpeedMod
```

### Trigger rate

`metaGemTriggerHandler` (`:434-626`).

Energy savings distribution (`:486-508`), with `r = min(Sum("BASE","EnergyRefundChance"), 100) / 100` and `h = min(Sum("BASE","EnergyConsumeHalfChance"), 100) / 100`, rolled per triggered skill with cost `c = SkillEnergy`:

| Saved | Probability |
|---|---|
| `0` | `(1 - h) * (1 - r)` |
| `c / 2` | `h * (1 - r) + (1 - h) * r` |
| `3c / 4` | `h * r` |

Outcomes are convolved across all triggered skills into a distribution `P(refund)`.

```
keepExcess  = config.keepExcessEnergy or Invocation
events      = Σ P(refund) * (keepExcess ? (MaxEnergy - refund) / EnergyPerEvent
                                        : ceil((MaxEnergy - refund) / EnergyPerEvent - 1e-9))
averageCost = Σ P(refund) * (MaxEnergy - refund)
```

Without excess carry-over each trigger needs a whole number of events (`:509-517`).

Rate cap (`:521-549`):

```
TriggerRateCap = 1 / calcSkillCooldown(triggered skill)          -- if cooldown > 0 (tick-rounded unless stored uses)
Invocation:
  triggersPerUse = floor(capacity / averageCost + 1e-9)
  TriggerRateCap = min(TriggerRateCap, triggersPerUse / calcSkillCooldown(meta skill))   -- if that cooldown > 0

SkillTriggerRate = min(eventRate / events, TriggerRateCap)                                  (:551)
```

Outputs: `SkillTriggerRate`, `EnergyPerSecond`, `MaxEnergy`, `TriggerRateCap`; sets `skillData.triggered`, `skillData.triggerRate`, `skillData.triggerSourceUUID`.

## Skill-based triggers (defaultTriggerHandler)

`configTable` (`src/Modules/CalcTriggers.lua:938-975`):

| Triggered skill id | Comparer | Source condition | Flags |
|---|---|---|---|
| `ElementalExpressionTriggeredPlayer` | crit | melee attack | `allowTriggered`, `rateMult` by attribute |
| `ElementalStormPlayer` | elemental crit | spell | `triggerOverlapsDuration`, `allowTriggered` |
| `HollowResonancePlayer` | crit | any hit | `allowTriggered` |
| `RainOfBladesTriggeredPlayer` | fastest | projectile attack | `allowTriggered` |
| `TriggeredManaFlarePlayer` | crit | supported by the gem | `fromSupport` |
| `TriggeredVolcanicEruptionPlayer` | fastest | supported by the gem | `fromSupport`, `chanceFromMods` |
| `TriggeredFanTheFlamesPlayer`, `...PlayerTwo` | fastest | supported by the gem | `fromSupport`, `chanceFromMods`, `allowTriggered` |
| `TriggeredBrambleslamPlayer`, `TriggeredCraterPlayer` | fastest | supported by the gem | `fromSupport`, `triggerOnUse`, `allowTriggered` |

### Source selection

`defaultTriggerHandler` (`:714-919`) loops over the player's skills (excluding itself) that pass `isHitSource` and, with `fromSupport`, `isSupportedBy` (the candidate's effect list contains the triggered skill's source gem instance, and the candidate is not granted by that gem, `:698-709`). `findTriggerSkill` (`:662`) keeps a candidate if the comparer prefers it:

| Comparer | Picks the higher | Source |
|---|---|---|
| `defaultComparer` | `HitSpeed or Speed` | `:631-637` |
| `critComparer` | `(HitSpeed or Speed) * CritChance` | `:640-649` |
| `elementalCritComparer` | same as crit, only if `FireHitAverage + ColdHitAverage + LightningHitAverage > 0` | `:654-657` |

No source -> assume self-cast. `trigRate = HitSpeed or Speed` of the source; `Speed` with `triggerOnUse` (`:736-740`). `EffectiveSourceRate = trigRate` (`:810`).

### Cooldown cap

```
cooldown, rounded, _, noCooldownChance, unrounded = calcSkillCooldown(triggered skill)   (:747)
ignoresTickRate = skillData.ignoresTickRate or not rounded
cooldown        = unrounded                                  if ignoresTickRate
noConsumeChance = noCooldownChance if config cooldownMode == "AVERAGE" else 0
TriggerRateCap  = 1 / (cooldown * (1 - noConsumeChance))     if cooldown ~= 0, else infinity   (:755-758)
```

Breakdown-only "next breakpoint" hint (`:786-791`):

```
unmodified       = baseCooldown + addedCooldown + temporalisCooldown
timeOverBreakpoint = unrounded - (cooldown - ServerTickTime)
divNeeded        = unmodified / (unmodified - timeOverBreakpoint - (unmodified - unrounded))
extraICDRNeeded  = ceil((divNeeded - 1) * 100) - (icdr - 1) * 100       -- icdr = calcLib.mod("CooldownRecovery")
```

### Chance to trigger

`:820-856`, starting at `triggerChance = 100` (%):

1. `chanceToTrigger = srcInstance.triggerChance`; with `chanceFromMods`, `Sum("BASE","TriggerChance")`.
2. If the source is `Melee` or `Attack`, or `skillData.triggerOnCrit`, and not `triggerOnUse`: `triggerChance *= chance / 100`, where `chance` = source `CritChance` if `triggerOnCrit` else `HitChance`. With both weapons equipped and source `doubleHitsWhenDualWielding`: `chance = 100 - (100 - MH) * (100 - OH) / 100`. On-crit triggers fall back to `chanceToTriggerOnCrit` for `chanceToTrigger`.
3. `triggerChance *= chanceToTrigger / 100` if set and not 100.

### Cooldown alignment

| Case | `SkillTriggerRate` | Source |
|---|---|---|
| `trigRate == 0` | `0` | `:906-913` |
| `triggerChance <= 0` | `0` | `:858-866` |
| `ignoresTickRate` | `min(TriggerRateCap, trigRate * triggerChance / 100)` | `:868-875` |
| otherwise | `calcCooldownAlignmentImpact(trigRate, cooldown, triggerChance, noConsumeChance)` | `:876-877` |

`calcCooldownAlignmentImpact` (`:678-682`): source events during the cooldown are wasted, so the cooldown rounds up to a whole number of source intervals; the chance adds the expected wait of a geometric distribution.

```
interval = 1 / sourceRate
n        = max(ceil(cooldown / interval - 1e-9), 1)
rate     = 1 / ((n - 1) * interval * (1 - noConsumeChance) + interval / chance * 100)
```

With `cooldown = 0` this reduces to `sourceRate * chance / 100`.

Then, if `config.rateMult` returns a value other than 1, `SkillTriggerRate *= rateMult` (`:895-905`). Elemental Expression (`:946-955`): `rateMult = output[attr] / (Str + Dex + Int)` for the selected stat set (`Fiery Explosion` = Str, `Icy Wave` = Int, `Arcing Bolt` = Dex), `1/3` if total attributes are 0.

Finally `skillData.triggerRate = output.Speed = SkillTriggerRate` (`:914-915`).

## How the trigger rate is consumed

| Effect | Formula | Source |
|---|---|---|
| Triggered skill speed | `Time = 1 / skillData.triggerRate`, `Speed = triggerRate` when `skillData.triggered` | `src/Modules/CalcOffence.lua:2868-2872` |
| Overlapping triggers (`triggerOverlapsDuration`) | `TriggerOverlaps = triggerRate * Duration`; `DpsMultiplier *= TriggerOverlaps` | `src/Modules/CalcOffence.lua:4075-4077` |
| Triggered skill with cooldown and `hitTimeMultiplier` | `HitSpeed = 1 / max(HitTime, Cooldown)` | `src/Modules/CalcOffence.lua:3153-3154` |
