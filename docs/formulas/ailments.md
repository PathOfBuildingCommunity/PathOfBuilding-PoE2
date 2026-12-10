# Ailments: Damaging Ailments and Damage over Time

Scope: enemy ailment threshold, shared ailment helpers, Bleed / Poison / Ignite (chance, duration, stacking, DPS), dual-wield combination, skill DoT, Decay, burning/caustic ground, and the `TotalDotDPS` / `CombinedDPS` roll-up in `src/Modules/CalcOffence.lua`.

Back to [README.md](README.md) for shared notation (`Sum`, `INC`, `More`, `calcLib.mod`, `Override`, `Flag`). Hit damage, crit, and enemy resistance/penetration are in [offence.md](offence.md). Shock, Chill, Freeze, buildup (Electrocute, Heavy Stun, Pin), stun, knockback and exposure are in [ailments-non-damaging.md](ailments-non-damaging.md).

## Contents

- [Constants](#constants)
- [Ailment lists and damage-type tables](#ailment-lists-and-damage-type-tables)
- [Enemy ailment threshold](#enemy-ailment-threshold)
- [Pass structure](#pass-structure)
- [Shared helpers](#shared-helpers)
- [Chance to inflict](#chance-to-inflict)
- [Damaging ailment outputs](#damaging-ailment-outputs)
- [Dual-wield combination](#dual-wield-combination)
- [Decay and Burning Ground from mods](#decay-and-burning-ground-from-mods)
- [Skill DoT components](#skill-dot-components)
- [Totals: TotalDotDPS and CombinedDPS](#totals-totaldotdps-and-combineddps)
- [Code quirks](#code-quirks)

## Constants

`data.misc` (`src/Modules/Data.lua:240-276`) and `data.gameConstants` (`src/Data/Misc.lua:20+`, generated from GameConstants.dat).

| Name | Definition | Value |
|---|---|---|
| `BleedPercentBase` | `BleedingHitDamagePercentPerMinute / 60 / 100` (`Data.lua:270`) | 900/60/100 = `0.15` |
| `PoisonPercentBase` | `PoisonHitDamagePercentPerMinute / 60 / 100` (`Data.lua:272`) | 1200/60/100 = `0.2` |
| `IgnitePercentBase` | `IgniteHitDamagePercentPerMinute / 60 / 100` (`Data.lua:274`) | 1200/60/100 = `0.2` |
| `BleedDurationBase` | `BaseBleedingDuration` (`Data.lua:271`) | `5` s |
| `PoisonDurationBase` | `BasePoisonDuration` (`Data.lua:273`) | `2` s |
| `IgniteDurationBase` | `BaseIgniteDuration` (`Data.lua:275`) | `4` s |
| `DotDpsCap` | `(2^31 - 1) / 60` (`Data.lua:269`) | `35791394` |
| `BuffExpirationSlowCap` | `Data.lua:245` | `0.25` |
| `IgniteChanceMultiplier` | `Misc.lua:73` | `20` |
| `ShockChanceMultiplier` | `Misc.lua:72` | `25` |
| `BaseFlammabilityDuration` | `Misc.lua:114` | `8` s |

`*PercentBase` is the fraction of the source hit dealt per second by one ailment instance.

## Ailment lists and damage-type tables

- `ailmentTypeList = data.ailmentTypeList` and `elementalAilmentTypeList` are aliased at `src/Modules/CalcOffence.lua:48-51`.
- `dmgTypeList = { "Physical", "Lightning", "Cold", "Fire", "Chaos" }` (conversion order) at `src/Modules/CalcOffence.lua:35`. `isElemental` = Fire/Cold/Lightning at `:32`.

`src/Modules/Data.lua:409-412`:

| List | Members |
|---|---|
| `data.ailmentTypeList` | Bleed, Poison, Ignite, Chill, Freeze, Shock |
| `data.elementalAilmentTypeList` | Ignite, Chill, Freeze, Shock |
| `data.nonDamagingAilmentTypeList` | Chill, Freeze, Shock |
| `data.nonElementalAilmentTypeList` | Bleed, Poison |

`data.defaultAilmentDamageTypes` (`src/Modules/Data.lua:445-477`):

| Ailment | `ScalesFrom` (source hit types) | `DamageType` (DoT type) |
|---|---|---|
| Bleed | Physical | Physical |
| Poison | Physical, Chaos | Chaos |
| Ignite | Fire | Fire |
| Shock | Lightning | - |
| Chill | Cold | - |

`data.nonDamagingAilment[...].associatedType` (`Data.lua:414-418`) also counts as a default source type: Chill/Freeze = Cold, Shock = Lightning.

## Enemy ailment threshold

`src/Modules/CalcOffence.lua:4994-4995`:

```
EnemyAilmentThreshold = data.monsterAilmentThresholdTable[enemyLevel] * calcLib.mod(enemyDB, nil, "EnemyAilmentThreshold")
```

No rounding. `data.monsterAilmentThresholdTable` (`src/Data/Misc.lua:13`, 100 entries indexed by enemy level, from DefaultMonsterStats.dat). Sample values:

| Level | 1 | 20 | 45 | 60 | 65 | 70 | 75 | 80 | 83 | 84 | 85 | 90 | 100 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Threshold | 15 | 275 | 2384 | 6959 | 9649 | 18272 | 34602 | 65527 | 74191 | 77079 | 79967 | 94407 | 123287 |

Used by Ignite/Shock chance, Chill application, and Shock/Chill effect tables. Buildup ailments use a separate poise table (see [ailments-non-damaging.md](ailments-non-damaging.md#poise-buildup-freeze-electrocute-heavy-stun-pin)). Player-side `AilmentThreshold` is `calcLib.val(modDB, "AilmentThreshold")` at `src/Modules/CalcDefence.lua:2001` (see `defence.md`).

## Pass structure

- `skillFlags.<ailment>` is reset to false for every entry in `ailmentTypeList` before the ailment loop (`src/Modules/CalcOffence.lua:4987-4991`).
- The ailment block runs once per entry of `passList` (`:4999`). `output` is the pass output (`MainHand`/`OffHand` for attacks); `globalOutput` is the skill-level output.
- Legacy PoE1 chances are zeroed each pass: `ImpaleChance`, `ImpaleChanceOnCrit`, `ScorchChance`, `BrittleChance`, `SappedChance`, `ChaosPoisonChance` (`:5009-5014`).
- `checkWeapon1HFlags(targetCfg)` ORs the `Weapon1H` bit of the pass cfg into an ailment cfg (`:5019-5021`).
- `debuffDurationMult = 1 / max(BuffExpirationSlowCap, calcLib.mod(enemyDB, skillCfg, "BuffExpireFaster"))` in effective mode, else `1` (`:1996-1999`).

Order inside a pass: Bleed/Poison chance (`:5560`), Chill application (`:5579`), buildup (`:5598`), Ignite/Shock chance (`:5643`), exposure flags (`:5681`), CRIT-mode zeroing (`:5688`), damaging ailments (`:5696`), non-damaging ailments (`:5710`), knockback, stun, impale.

## Shared helpers

All are closures inside the pass loop.

### `canDoAilment(ailmentType, damageType, defaultDamageTypes)`

`src/Modules/CalcOffence.lua:5024-5041`. Decides whether hit damage of `damageType` feeds the ailment:

1. `false` if `canDeal[damageType]` is false.
2. If `damageType` is in `defaultDamageTypes` or equals `nonDamagingAilment[ailmentType].associatedType`: `true` unless `Flag(<damageType>Cannot<ailment>)` or `Flag(Cannot<ailment>)`.
3. Otherwise `true` if `Flag(<damageType>Can<ailment>)` or `Flag(Can<ailment>)` (e.g. `LightningCanFreeze`, `ChaosCanIgnite`).

### Source damage helpers

| Helper | Line | Per qualifying type adds | Returns |
|---|---|---|---|
| `calcAverageUnmitigatedSourceDamage(ailment, types)` | `:5047-5059` | `output[<type>HitAverage]`, `output[<type>CritAverage]` | `hit, crit` averages |
| `calcMinMaxUnmitigatedAilmentSourceDamage(ailment, types, afterMitigation)` | `:5066-5088` | `(Override(<ailment><type>HitDamage) or <type>StoredHitMin/Max) * more`; crit uses `<ailment><type>CritDamage` / `<type>StoredCritMin/Max` | `hitMin, hitMax, critMin, critMax` |
| `calcMinMaxPoiseSourceDamage` | `:5094-5128` | see [ailments-non-damaging.md](ailments-non-damaging.md#poise-buildup-freeze-electrocute-heavy-stun-pin) | |

- `more = More(cfg, <type><ailment>Buildup)`, times `output[<type>EffMult]` when `afterMitigation` is true (`:5073`).
- `<type>StoredHitMin/Max` and `<type>StoredCritMin/Max` are hit damage before resistances/armour/penetration (`:4294-4305`). `<type>HitAverage` / `<type>CritAverage` are stored after the effective multiplier is applied (`:4412-4414`, `:4464`, `:4473`), so `calcAverageUnmitigatedSourceDamage` uses mitigated damage in effective mode despite its name.
- `Flag(AilmentsAreNeverFromCrit)` makes the crit sums `0` (`:5048`, `:5067`).
- Side outputs: `output[<ailment><type>Min]`, `output[<ailment><type>Max]` (`:5078-5079`).

### `calcAilmentDamage(ailment, sourceCritChance, sourceHitDmg, sourceCritDmg)`

`src/Modules/CalcOffence.lua:5137-5215`. Weights hit and crit source damage by the share of instances each creates:

```
chanceFromHit  = <ailment>ChanceOnHit  * (1 - sourceCritChance/100)
chanceFromCrit = <ailment>ChanceOnCrit * sourceCritChance/100
<ailment>Chance = chanceFromHit + chanceFromCrit
baseVal = sourceHitDmg  * chanceFromHit  / (chanceFromHit + chanceFromCrit)
        + sourceCritDmg * chanceFromCrit / (chanceFromHit + chanceFromCrit)
```

Writes `output[<ailment>Chance]` as a side effect on every call. Returns `baseVal`; `More(cfg, <ailment>AsThoughDealing)` is computed (`:5148`) but used only in the breakdown here; callers that need it multiply it themselves.

## Chance to inflict

### Bleed and Poison (flat chance)

`src/Modules/CalcOffence.lua:5560-5577`. If `skillFlags.hit` is false or `Flag(Cannot<ailment>)`: both chances `0`, `skillFlags.inflict<ailment> = false`. Otherwise, for `OnHit` and `OnCrit` (cfg copy with `skillCond.CriticalStrike` forced to `false`/`true`):

```
base = Sum("BASE", critCfg, "<A>Chance", "AilmentChance") + enemyDB:Sum("BASE", nil, "Self<A>Chance")
inc  = Sum("INC",  critCfg, "<A>Chance", "AilmentChance")
more = More(critCfg, "<A>Chance", "AilmentChance")
<A>ChanceOn{Hit,Crit} = min(100, Override(critCfg, "<A>Chance") or base * (1 + inc/100) * more)
```

### Ignite (Flammability)

`src/Modules/CalcOffence.lua:5643-5678`, loop over `{ "Ignite", "Shock" }`.

```
hitMin, hitMax, critMin, critMax = calcMinMaxUnmitigatedAilmentSourceDamage("Ignite", ScalesFrom, false)   -- pre-mitigation
hitAvg  = hitMin + (hitMax - hitMin)/2
critAvg = critMin + (critMax - critMin)/2
base = Sum("BASE", cfg, "EnemyIgniteChance", "AilmentChance") + enemyDB:Sum("BASE", nil, "SelfIgniteChance")
inc  = Sum("INC",  cfg, "EnemyIgniteChance", "AilmentChance") + enemyDB:Sum("INC", nil, "SelfIgniteChance")
more = More(cfg, "EnemyIgniteChance", "AilmentChance") * enemyDB:More(nil, "SelfIgniteChance")
hitChance  = (hitAvg  / EnemyAilmentThreshold * IgniteChanceMultiplier + base) * (1 + inc/100) * more
critChance = (critAvg / EnemyAilmentThreshold * IgniteChanceMultiplier + base) * (1 + inc/100) * more
```

Flammability accumulation from other hits within `BaseFlammabilityDuration` (`:5656-5664`):

```
hitRate             = HitChance/100 * (HitSpeed or Speed) * DpsMultiplier
averageFlammability = hitChance * (1 - CritChance/100) + critChance * CritChance/100
otherFlammability   = averageFlammability * max(hitRate * 8 - 1, 0)
hitChance  += otherFlammability
critChance += otherFlammability
```

Then `IgniteChanceOnHit = min(100, hitChance)`, `IgniteChanceOnCrit = min(100, critChance)` if `skillFlags.hit` and not `Flag(CannotIgnite)`, else `0` (`:5666-5672`). `skillFlags.inflictIgnite` is set if `ChanceOnHit + ChanceOnCrit > 0` (crit part ignored with `Flag(NeverCrit)`) (`:5674-5677`). Shock uses the same block; see [ailments-non-damaging.md](ailments-non-damaging.md#shock).

### Ailment calculation mode

`env.configInput.ailmentMode` (`AVERAGE` default, or `CRIT`, `src/Modules/ConfigOptions.lua:182`). With `CRIT`, `<ailment>ChanceOnHit = 0` for every entry of `ailmentTypeList` (`src/Modules/CalcOffence.lua:5688-5693`), so only crits create instances.

## Damaging ailment outputs

### Dispatch

`src/Modules/CalcOffence.lua:5696-5707`. For each of Bleed, Poison, Ignite with `DamageType = defaultAilmentDamageTypes[A].DamageType`:

- If `canDeal[DamageType]`: `calcDamagingAilmentOutputs(A, DamageType, ScalesFrom)`.
- Otherwise, for each type in `dmgTypeList` with `Flag(skillCfg, <type>Can<A>)`, run it with that type as the ailment damage type (e.g. `FireCanBleed`). The ailment damage type selects resistance and `<type>Dot` keyword.

### `calcDamagingAilmentOutputs(ailment, ailmentDamageType, defaultDamageTypes)`

`src/Modules/CalcOffence.lua:5222-5549`. Returns early if `canDeal[ailmentDamageType]` is false or `ChanceOnHit + ChanceOnCrit + (output[<type><A>Chance] or 0) <= 0` (`:5224-5230`).

**Ailment cfg** (`activeSkill.<a>Cfg`, or `OH<a>Cfg` for the off-hand pass, `:5232-5245`):

- `flags = Dot | Ailment | (cfg.flags & WeaponMask) | (MeleeHit if cfg has Melee)`
- `keywordFlags = (cfg.keywordFlags & ~Hit) | KeywordFlag[A] | Ailment | KeywordFlag[<type>Dot]`
- `skillCond.CriticalStrike = true`, other conditions fall through to `skillCfg`/`cfg` via a metatable (`:5217`, `:5240`).

**Chance per hit** (`:5252`): `globalOutput.<A>ChancePerHit = ChanceOnHit * (1 - CritChance/100) + ChanceOnCrit * CritChance/100`.

#### Max stacks

`src/Modules/CalcOffence.lua:5255-5260`:

```
maxStacks = 1
if Flag(skillCfg, "<A>CanStack"):
    maxStacks = Override(cfg, "<A>Stacks") or (1 + Sum("BASE", cfg, "<A>Stacks")) * More(cfg, "<A>Stacks")
<A>StacksMax = maxStacks
```

Without `<A>CanStack`, only one (the strongest) instance counts. Sources of `<A>CanStack`: e.g. `ModParser.lua:3262`, `:3927-3929` (`PoisonCanStack`, `IgniteCanStack`).

#### Duration and rate

`src/Modules/CalcOffence.lua:5263-5274`. `typeMod = "Elemental"` for Fire/Cold/Lightning, else the damage type itself.

```
rateMod = (calcLib.mod(skillModList, cfg, "<A>Faster") + enemyDB:Sum("INC", nil, "Self<A>Faster")/100)
          / calcLib.mod(skillModList, cfg, "<A>Slower")
durationBase = skillData.duration                 if skillData.<a>DurationIsSkillDuration
             = Override(nil, "<A>DurationBase") or data.misc.<A>DurationBase   otherwise
durationMod = max(calcLib.mod(skillModList, dotCfg, "Enemy<A>Duration", "EnemyAilmentDuration",
                              "Enemy<typeMod>AilmentDuration", "DamagingAilmentDuration",
                              ["Duration" if <a>DurationIsSkillDuration])
                * calcLib.mod(enemyDB, nil, "Self<A>Duration", "SelfAilmentDuration", "Self<typeMod>AilmentDuration"), 0)
<A>Duration = durationBase * durationMod / rateMod * debuffDurationMult
```

`Faster` shortens duration and (below) raises DPS by the same factor; `Slower` does the reverse, so total damage per instance is unchanged by `rateMod`.

#### Average active instances and stack potential

`src/Modules/CalcOffence.lua:5277-5304`:

```
ailmentChance = ChanceOnHit/100 * (1 - CritChance/100) + ChanceOnCrit/100 * CritChance/100
ailmentStacks = HitChance/100 * ailmentChance * DpsMultiplier
if not skillData.triggeredOnDeath:
    if Cooldown:              ailmentStacks *= <A>Duration / max(Cooldown, HitTime or Time)
    elif (HitSpeed or Speed) > 0: ailmentStacks *= <A>Duration * (HitSpeed or Speed)
    if skillFlags.totem:      ailmentStacks *= activeTotems
    if configStacks > 0:      ailmentStacks = configStacks
    if ailmentStacks <= 1:    add FLAG "Condition:Single<A>"
<A>StackPotential        = ailmentStacks / maxStacks
<A>StackPotentialPercent = <A>StackPotential * 100
```

- `activeTotems = Override(TotemsSummoned) or Sum("BASE", skillCfg, "ActiveTotemLimit", "ActiveBallistaLimit") * calcLib.mod(skillCfg, "ActiveTotemLimit")` (`:5290`).
- `configStacks = enemyDB:Sum("BASE", nil, "Multiplier:<A>Stacks")`, set by the "# of Bleeds/Poisons/Ignites on enemy" config (`ConfigOptions.lua:1723`, `:1738`, `:1798`).

#### Roll average (strongest-instance weighting)

`src/Modules/CalcOffence.lua:5331-5339`:

```
<A>RollAverage = (ailmentStacks - (maxStacks - 1)/2) / (ailmentStacks + 1) * 100   if StackPotential > 1
               = 50                                                             otherwise
```

With more applications than slots, only the top rolls survive, so the expected roll moves toward the maximum of the hit range.

#### Source damage and crit weighting

`src/Modules/CalcOffence.lua:5358-5385`:

```
hitMin, hitMax, critMin, critMax = calcMinMaxUnmitigatedAilmentSourceDamage(A, ScalesFrom)   -- pre-mitigation, no EffMult
hitAvg  = hitMin  + (hitMax  - hitMin)  * RollAverage/100
critAvg = critMin + (critMax - critMin) * RollAverage/100
ailmentCritChance = 100 * (1 - (1 - CritChance/100) ^ max(StackPotential, 1))
<A>MagnitudeEffect = calcLib.mod(skillModList, dotCfg, "AilmentMagnitude")
ailmentPercentBase = data.misc.<A>PercentBase * <A>MagnitudeEffect

applicationVal = calcAilmentDamage(A, CritChance,        (hitMin+hitMax)/2, (critMin+critMax)/2) * ailmentPercentBase
baseMinVal     = calcAilmentDamage(A, ailmentCritChance, hitMin, 0)                             * ailmentPercentBase
baseMaxVal     = calcAilmentDamage(A, 100,               hitMax, critMax)                       * ailmentPercentBase
baseVal        = calcAilmentDamage(A, ailmentCritChance, hitAvg, critAvg)                       * ailmentPercentBase
```

- `ailmentCritChance` models that over-stacking raises the chance the strongest instance came from a crit.
- Because `baseVal` is computed last, the final `output.<A>Chance` uses `ailmentCritChance`, not `CritChance`.
- Source types per ailment: Bleed = Physical; Poison = Physical + Chaos; Ignite = Fire; plus any `<type>Can<A>`.

#### Effective DPS multiplier (enemy resistance and DoT taken)

`src/Modules/CalcOffence.lua:5389-5424`, only when `env.mode_effective`, otherwise `effMult = 1`. `resist = calcResistForType(type, dotCfg)` (`:687-700`, see [offence.md](offence.md)).

| Condition | `type` used | Taken mods (`INC` summed, `MORE` multiplied) |
|---|---|---|
| `Flag(<A>ToChaos)` | Chaos | `DamageTaken`, `DamageTakenOverTime`, `ChaosDamageTaken`, `ChaosDamageTakenOverTime` |
| `Flag(<A>ToFire)` | Fire | same with Fire |
| otherwise | `ailmentDamageType` | same with that type, plus `ElementalDamageTaken` if elemental |

```
<A>EffMult = (1 - resist/100) * (1 + takenInc/100) * takenMore
```

For Bleed the Physical "resist" comes from `calcResistForType("Physical")` (`PhysicalResist` mods), not armour or `PhysicalDamageReduction`.

#### DPS and damage

`src/Modules/CalcOffence.lua:5426-5476`:

```
effectMod      = calcLib.mod(skillModList, dotCfg, "AilmentEffect")
activeAilments = min(ailmentStacks, maxStacks)
<A>DPS         = min(baseVal    * effectMod * rateMod * activeAilments * effMult, DotDpsCap)
min / max DPS  = same with baseMinVal / baseMaxVal (breakdown only)
<A>UnmitigatedDamage = applicationVal * effectMod * rateMod * <A>Duration          -- single application, no effMult
<A>Damage      = <A>DPS * <A>Duration                                              -- global output
```

If `<A>CanStack`: the pass output also gets `<A>Damage`, `<A>StacksMax = maxStacks`, and `Total<A>DPS = <A>DPS` (`:5472-5476`). `skillFlags.<a> = true` once `baseVal > 0` (`:5388`).

Worked shape for a non-stacking Bleed: `BleedDPS = sourcePhys * 0.15 * calcLib.mod(AilmentMagnitude) * calcLib.mod(AilmentEffect) * rateMod * min(ailmentStacks, 1) * BleedEffMult`.

#### Ground effects from ailments

| Ailment | Stat | Output | Line |
|---|---|---|---|
| Ignite | `groundMult = max(skillModList:Max("IgniteDpsAsBurningGround"), enemyDB:Max(...))` | `BurningGroundDPS`, `BurningGroundFromIgnite = true` | `:5437-5452` |
| Poison | `groundMult = max(skillModList:Max("PoisonDpsAsCausticGround"), enemyDB:Max(...))` | `CausticGroundDPS`, `CausticGroundFromPoison = true` | `:5453-5469` |

```
GroundDPS = min(baseVal * effectMod * rateMod * effMult * groundMult/100, DotDpsCap)   -- one instance, no activeAilments
```

## Dual-wield combination

`src/Modules/CalcOffence.lua:5981-6003`, attacks only. `combineStat` is defined at `:2601-2688`; when the skill is not `bothWeaponAttack`, every mode falls back to `MainHand[stat] or OffHand[stat]`.

| Stat | Mode | Formula |
|---|---|---|
| `<A>Chance` | `AVERAGE` | `(MH + OH) / 2` |
| `<A>DPS` | `CHANCE_AILMENT` | see below |
| `<A>Damage` (if CanStack) | `CHANCE` | `MH * mainPortion + OH * offPortion`, `portion = <A>Chance * HitChance` normalised |
| `Total<A>DPS`, `<A>StacksMax` (if CanStack) | `DPS` | `MH + OH`, halved unless `skillData.combinesHitsWhenDualWielding` |
| `ChillEffectMod`, `ChillDuration`, `ShockChance`, `ShockDuration`, `ShockEffectMod`, `FreezeChance`, `FreezeDurationMod`, `ImpaleChance`, `ImpaleStoredDamage` | `AVERAGE` | `(MH + OH) / 2` |
| `ImpaleModifier` | `CHANCE` | weighted by `ImpaleChance` |

`CHANCE_AILMENT` (`:2647-2681`):

```
w = min(1, (globalOutput.<A>Stacks or 1) / (globalOutput.<A>StacksMax or 1))
<A>DPS = max(MH, OH) * w + min(MH, OH) * (1 - w)
```

`<A>Stacks` is never written in `CalcOffence.lua`, so `w = 1 / <A>StacksMax`; for non-stacking ailments `<A>DPS` is the stronger hand.

## Decay and Burning Ground from mods

### Decay

`src/Modules/CalcOffence.lua:6005-6048`, when `skillData.decay` and `canDeal.Chaos`. `decayCfg`: `flags = Dot`, `keywordFlags = (skillCfg.keywordFlags & ~Hit) | ChaosDot`.

```
DecayEffMult = (1 - chaosResist/100) * (1 + takenInc/100) * takenMore    -- effective mode; taken mods queried with nil cfg
inc  = Sum("INC", decayCfg, "Damage", "ChaosDamage")
more = More(decayCfg, "Damage", "ChaosDamage")
mult = Override("DotMultiplier") or Sum("BASE", "DotMultiplier") + Sum("BASE", "ChaosDotMultiplier")
DecayDPS      = skillData.decay * (1 + inc/100) * more * (1 + mult/100) * DecayEffMult
DecayDuration = 8 * debuffDurationMult
```

### Burning Ground from `DropsBurningGround`

`src/Modules/CalcOffence.lua:6050-6076`. Uses the actor `modDB` (not the skill list), only if `canDeal.Fire`. Cfg: `flags = Dot`, plus `FireDot` keyword.

```
total = Sum("BASE", "DropsBurningGround") * (1 + INC(Damage, FireDamage, ElementalDamage)/100)
        * More(Damage, FireDamage, ElementalDamage) * (1 + (DotMultiplier + FireDotMultiplier)/100) * effMult
BurningGroundDPS = total   if larger than the Ignite-derived value (BurningGroundFromIgnite = false)
```

`effMult` uses fire resist and `DamageTaken`, `DamageTakenOverTime`, `FireDamageTaken`, `FireDamageTakenOverTime`, `ElementalDamageTaken`.

## Skill DoT components

### DoT cfg

`src/Modules/CalcOffence.lua:6079-6110`. `dotCfg.flags = Dot | skillCfg.flags`, `keywordFlags = skillCfg.keywordFlags & ~Hit`. These flags are then stripped unless the matching skill data is set:

| Flag removed | Kept when |
|---|---|
| `Area` | `skillData.dotIsArea` |
| `Projectile` | `skillData.dotIsProjectile` (stat `projectile_damage_modifiers_apply_to_skill_dot`) |
| `Spell` | `skillData.dotIsSpell` (stat `spell_damage_modifiers_apply_to_skill_dot`, `src/Data/SkillStatMap.lua:154-156`) |
| `Attack` | `skillData.dotIsAttack` |
| `Hit` | `skillData.dotIsHit` |

`dotTakenCfg` is a copy of `dotCfg` with `Spell` removed again when `dotIsSpell`, so spell modifiers scale the DoT but enemy "damage taken from spells" mods do not apply (`:6104-6108`). `runSkillFunc("preDotFunc")` runs before the per-type loop (`:6113`).

### Per damage type

`src/Modules/CalcOffence.lua:6116-6166`, for each type in `dmgTypeList` with `dotTypeCfg = dotCfg + <type>Dot keyword`:

```
baseVal = canDeal[type] and (skillData.<type>Dot or 0) or 0
-- computed if baseVal > 0 or output.<type>Dot > 0; sets skillFlags.dot
resist = max(0, min(enemy PhysicalDamageReduction, EnemyPhysicalDamageReductionCap))   for Physical
       = calcResistForType(type, dotTypeCfg)                                          otherwise
takenInc  = enemyDB:Sum("INC", dotTakenCfg, "DamageTaken", "DamageTakenOverTime", "<type>DamageTaken", "<type>DamageTakenOverTime")
            + (elemental ? enemyDB:Sum("INC", dotTakenCfg, "ElementalDamageTaken") : 0)
takenMore = enemyDB:More(same names) * (elemental ? More("ElementalDamageTaken") : 1)
<type>DotEffMult = (1 - resist/100) * (1 + takenInc/100) * takenMore          -- effective mode only

inc  = Sum("INC", dotTypeCfg, "Damage", "<type>Damage", ["ElementalDamage"])
       - (Flag("dotIsHeraldOfAsh") ? Sum("INC", skillCfg, same names) : 0)
more = More(dotTypeCfg, "Damage", "<type>Damage", ["ElementalDamage"])
mult = Override(dotTypeCfg, "DotMultiplier") or Sum("BASE", "DotMultiplier") + Sum("BASE", "<type>DotMultiplier")
aura = calcLib.mod(dotTypeCfg, "AuraEffect") * calcLib.mod(skillCfg, "Magnitude")    -- Aura skills not RemoteMined, else 1
total = baseVal * (1 + inc/100) * more * (1 + mult/100) * aura * <type>DotEffMult
```

Accumulation (`:6155-6160`):

- If `output.<type>Dot` is unset or `0`: `output.<type>Dot = total`; `TotalDotInstance = min(TotalDotInstance + total, DotDpsCap)`.
- Else (pre-filled by `preDotFunc`): `TotalDotInstance = min(TotalDotInstance + total + output.<type>Dot, DotDpsCap)`.

### DoT DPS (`TotalDot`)

`src/Modules/CalcOffence.lua:6168-6220`:

| Case | `TotalDot` | Other output |
|---|---|---|
| `Flag(DotCanStack)` | `min(TotalDotInstance * speed * Duration * DpsMultiplier * quantityMultiplier, DotDpsCap)`; `speed` = `MineLayingSpeed` / `TrapThrowingSpeed` for mine/trap keywords, else `Speed` | `skillFlags.DotCanStack` |
| `Flag(dotIsBurningGround)` | `0` | `BurningGroundDPS = max(existing, TotalDotInstance)`, `BurningGroundFromIgnite = false` |
| `Flag(dotIsCausticGround)` | `0` | `CausticGroundDPS = max(existing, TotalDotInstance)`, `CausticGroundFromPoison = false` |
| `Flag(dotIsCorruptingBlood)` | `0` | `CorruptingBloodDPS = max(existing, TotalDotInstance)` |
| otherwise | `TotalDotInstance` | `DotCanStackAsTotems` + totem sets `skillFlags.DotCanStack` |

`TotalDotCalcSection` mirrors `TotalDot` (stacking) or `TotalDotInstance` (others). `quantityMultiplier = max(Sum("BASE", "QuantityMultiplier"), 1)` (`:3313`).

## Totals: TotalDotDPS and CombinedDPS

### With-ailment DPS

`src/Modules/CalcOffence.lua:6303-6328`. `baseDPS = AverageDamage` if `skillData.showAverage`, else `TotalDPS`.

- `WithDotDPS = baseDPS + TotalDot` if `skillFlags.dot`.
- For each of Bleed, Poison, Ignite:

| State | Result |
|---|---|
| ailment not inflicted | `With<A>DPS = baseDPS` |
| CanStack, `showAverage` | `CombinedAvg = CombinedDPS + <A>Damage` (overwrites, not accumulates) |
| CanStack, DPS mode | `With<A>DPS = baseDPS + Total<A>DPS` |
| not stacking, `showAverage` | `With<A>DPS = baseDPS + <A>Damage`; `CombinedAvg += <A>Damage` |
| not stacking, DPS mode | `With<A>DPS = baseDPS + <A>DPS` |

### TotalDotDPS

`src/Modules/CalcOffence.lua:6451-6472`:

```
TotalDotDPS = min( TotalDot
                 + (TotalPoisonDPS or PoisonDPS) + CausticGroundDPS
                 + (TotalIgniteDPS or IgniteDPS) + BurningGroundDPS
                 + (TotalBleedDPS  or BleedDPS)  + CorruptingBloodDPS
                 + DecayDPS, DotDpsCap)
showTotalDotDPS = true if the cap was hit
CombinedDPS = baseDPS + ImpaleDPS + (showAverage ? 0 : TotalDotDPS)
CullingDPS      = CombinedDPS * (bestCull - 1)                  -- bestCull = max(1, CullMultiplier)
ReservationDPS  = CombinedDPS * (ReservationDpsMultiplier - 1)
CombinedDPS     = CombinedDPS * bestCull * ReservationDpsMultiplier
```

`ImpaleDPS` is added at `:6417`; impale chance is forced to `0` in PoE2 (see [ailments-non-damaging.md](ailments-non-damaging.md#impale-legacy)).

## Code quirks

- `src/Modules/CalcOffence.lua:5052-5054`: `calcAverageUnmitigatedSourceDamage` reads `HitAverage`/`CritAverage`, which already include enemy mitigation in effective mode.
- `src/Modules/CalcOffence.lua:5383`: `baseMinVal` passes `0` as crit source damage while still weighting by `ailmentCritChance`, so the min DPS shown in the breakdown drops the crit share entirely.
- `src/Modules/CalcOffence.lua:2656`: `CHANCE_AILMENT` reads `globalOutput.<A>Stacks`, which is never set; the weight is always `1 / <A>StacksMax`.
- `src/Modules/CalcOffence.lua:6032`: the Decay `DotMultiplier` lookup uses `dotTypeCfg`, which is not defined in that scope (`nil` cfg), so `DotMultiplier`/`ChaosDotMultiplier` mods are matched without the decay cfg.
- `src/Modules/CalcOffence.lua:6315`: with `showAverage`, a stacking ailment sets `CombinedAvg = CombinedDPS + <A>Damage`, discarding earlier ailment additions.
