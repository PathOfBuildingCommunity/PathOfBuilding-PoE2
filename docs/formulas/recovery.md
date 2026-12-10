# Recovery: Regeneration, Recharge, Recoup and Leech

Scope: recovery rate modifiers, regeneration and degeneration, net regen, energy shield recharge, recoup, flask recovery, on-block/on-hit gains and leech. Pool sizes are in [attributes-and-pools.md](attributes-and-pools.md). Notation is defined in [README.md](README.md).

## Contents

- [Constants](#constants)
- [Base recovery mods](#base-recovery-mods)
- [Recovery rate modifiers](#recovery-rate-modifiers)
- [Regeneration and degeneration](#regeneration-and-degeneration)
- [Net regen](#net-regen)
- [Energy shield recharge](#energy-shield-recharge)
- [Recoup](#recoup)
- [Flask recovery](#flask-recovery)
- [Gain on block, suppress and hit](#gain-on-block-suppress-and-hit)
- [Leech](#leech)

## Constants

| Constant | Value | Source |
|---|---|---|
| `misc.ManaRegenBase` | `240 / 60 / 100 = 0.04` (4% of max mana per second) | `src/Modules/Data.lua:263` |
| `misc.EnergyShieldRechargeBase` | `750 / 60 / 100 = 0.125` (12.5% of max ES per second) | `src/Modules/Data.lua:264` |
| `misc.EnergyShieldRechargeDelay` | 4 (seconds) | `src/Modules/Data.lua:265` |
| `misc.LeechRateBase` | 0.02 (2% of pool per second per instance) | `src/Modules/Data.lua:268` |
| `misc.LowPoolThreshold` | 0.35 | `src/Modules/Data.lua:243` |
| `gameConstants["BaseWardRegenerationPercentPerMinute"]` | 300 (5% per second) | `src/Data/Misc.lua:129` |

## Base recovery mods

| Mod | Value | Source |
|---|---|---|
| `ManaRegen` BASE | `0.04` per point of `Mana` (`PerStat`, `floor(Mana)`); off with `Condition:NoInherentManaRegen` | `src/Modules/CalcSetup.lua:984` |
| `WardRegenPercent` BASE | `300 / 60 = 5` | `src/Modules/CalcSetup.lua:985` |
| `MaxLifeLeechRate` / `MaxManaLeechRate` | 20 / 20 (% of pool per second) | `src/Modules/CalcSetup.lua:52`-`53` |
| `MaxEnergyShieldLeechRate` | 10 | `src/Modules/CalcSetup.lua:58` |
| `MaxLifeLeechInstance` / `MaxManaLeechInstance` / `MaxEnergyShieldLeechInstance` | 10 / 10 / 10 (% of pool) | `src/Modules/CalcSetup.lua:59`-`61` |
| `ManaDegenPercent` / `LifeDegenPercent` | 1 per Mana Burn / Weeping Wounds stack | `src/Modules/CalcSetup.lua:1031`-`1032` |

Other regen sources added in `calcs.perform`:

- Consecrated Ground: `LifeRegenPercent BASE 5 * (1 + INC(ConsecratedGroundEffect)/100)` (`src/Modules/CalcPerform.lua:2005`).
- `ManaRegenAppliesToRageRegen`: every `ManaRegen` INC mod is copied as `RageRegen` INC (`src/Modules/CalcPerform.lua:2020`).
- Arcane Surge: `ManaRegen MORE (Max("ArcaneSurgeManaRegen") or 20) * a` (`LifeRegen` instead with `ArcaneSurgeLifeRegen`), cast `Speed INC (Max ArcaneSurgeCastSpeed or 15) * a`, spell `Damage MORE ArcaneSurgeDamage * a`, where `a = 1 + INC(ArcaneSurgeEffect, BuffEffectOnSelf)/100` (`src/Modules/CalcDefence.lua:1657`-`1668`).

## Recovery rate modifiers

`src/Modules/CalcDefence.lua:1670`-`1676`.

```
LifeRecoveryRateMod         = CannotRecoverLifeOutsideLeech ? 1 : calcLib.mod("LifeRecoveryRate")
ManaRecoveryRateMod         = calcLib.mod("ManaRecoveryRate")
EnergyShieldRecoveryRateMod = calcLib.mod("EnergyShieldRecoveryRate")
```

These multiply recharge, recoup, `<Pool>Recovery` mods and leech. Regeneration does not use them directly; it adds `<Pool>RecoveryRate` INC/MORE into its own INC/MORE (see below), which gives the same result.

## Regeneration and degeneration

`calcs.defence`, `src/Modules/CalcDefence.lua:1713`-`1791`. Resources are processed in this order: `Mana`, `Life`, `EnergyShield`, `Rage`, `Ward`. `pool = output[resource]`.

```
INC  = Sum("INC", R.."Regen", R.."RecoveryRate")
More = More(R.."Regen", R.."RecoveryRate")

if No<R>Regen or CannotGain<R>:
    <R>Regen = 0
else:
    baseRegen = Sum("BASE", R.."Regen") + pool * Sum("BASE", R.."RegenPercent") / 100
    regen     = baseRegen * (1 + INC/100) * More
    <R>Regen  = round(regen, 1)

baseDegen  = Sum("BASE", R.."Degen") + pool * Sum("BASE", R.."DegenPercent") / 100
<R>Degen   = baseDegen > 0 ? baseDegen * calcLib.mod(R.."Degen") : 0
<R>Recovery = Sum("BASE", R.."Recovery") * <R>RecoveryRateMod      -- 1 for Rage and Ward
overflow   = Sum("BASE", "Overflow"..R.."Recovery")

<R>RegenRecovery = (UnaffectedBy<R>Regen ? 0 : <R>Regen) - <R>Degen + <R>Recovery + overflow
<R>RegenPercent  = pool > 0 ? round(<R>RegenRecovery / pool * 100, 1) : 0
<R>RegenInc      = INC
```

Redirection flags (each one only targets a resource later in the order):

| Flag | Effect | Line |
|---|---|---|
| `<R>RegenTo<Later>Regen` | if `INC ~= 0`, adds `<Later>Regen INC = INC` and sets this resource's INC to 0 | 1729 |
| `<R>RegenerationRecovers<Later>` | if `regen ~= 0`, adds `<Later>Recovery BASE = regen` (unrounded) | 1739 |
| `ZealotsOath` (Life only) | if `LifeRegenRecovery > 0`: `OverflowEnergyShieldRecovery BASE = LifeRegenRecovery - LifeRecovery`, then `LifeRegenRecovery = 0` | 1755 |

`Condition:CanGain<R>` is set when `<R>RegenRecovery > 0` (`src/Modules/CalcDefence.lua:1759`).

Typical results: inherent mana regen is `0.04 * floor(Mana)` per second before INC/MORE; ward regen is `5% * Ward` per second.

## Net regen

Computed in `calcs.buildDefenceEstimations` (`src/Modules/CalcDefence.lua:3873`-`4021`).

### Self-inflicted degen

```
for each damage type T with Sum("BASE", T.."Degen") > 0:
    for each type U that T is taken as (damageOverTimeShiftTable[T][U] = pct):
        <U>BuildDegen += base * pct/100 * <U>TakenDotMult
TotalBuildDegen = sum of all <U>BuildDegen     -- nil if 0
```

### Pool split

For each type with `BuildDegen`, with `m = <T>MindOverMatter + sharedMindOverMatter` and `b = <T>EnergyShieldBypass`:

| Case | Life | Mana | ES |
|---|---|---|---|
| `EnergyShieldRegenRecovery > 0`, `EnergyShieldProtectsMana` | `D * (1 - m/100)` | `D * b/100 * m/100` | `D * (1 - b/100) * m/100` |
| `EnergyShieldRegenRecovery > 0`, otherwise | `D * b/100 * (1 - m/100)` | `D * b/100 * m/100` | `D * (1 - b/100)` |
| no positive ES regen | `D * (1 - m/100)` | `D * m/100` | 0 |

```
NetLifeRegen         = LifeRegenRecovery - lifeDegen
NetManaRegen         = ManaRegenRecovery - manaDegen
NetEnergyShieldRegen = EnergyShieldRegenRecovery - esDegen
NetWardRegen         = WardRegenRecovery
TotalNetRegen        = NetLifeRegen + NetManaRegen + NetEnergyShieldRegen + NetWardRegen
```

These outputs exist only when `TotalBuildDegen > 0`.

### Comprehensive net regen

`src/Modules/CalcDefence.lua:4038`-`4248`. `TotalDegen = TotalBuildDegen + enemy degen`, where enemy degen comes from the configured enemy DoT damage (when the damage category is "DamageOverTime") or from expected enemy Bleed/Ignite/Poison:

```
ailmentBase = sum(<source>TakenDamage) * misc.<Ailment>PercentBase * (enemyCritAilmentEffect / EnemyCritEffect) * Self<Ailment>Effect / 100
enemyCritAilmentEffect = 1 + EnemyCritChance/100 * 0.5 * (1 - CritExtraDamageReduction/100)
```

The same type split is applied to `BuildDegen + EnemyDegen`, then:

```
ComprehensiveNetLifeRegen = LifeRegenRecovery + LifeRecoupRecoveryAvg - lifeDegen - LifeLossLostAvg
ComprehensiveNetManaRegen = ManaRegenRecovery + ManaRecoupRecoveryAvg - manaDegen
ComprehensiveNetEnergyShieldRegen = EnergyShieldRegenRecovery + EnergyShieldRecoupRecoveryAvg - esDegen
ComprehensiveNetWardRegen = WardRegenRecovery
ComprehensiveTotalNetRegen = sum of the four
```

These outputs exist only when `TotalDegen ~= TotalBuildDegen`.

## Energy shield recharge

`src/Modules/CalcDefence.lua:1793`-`1850`.

```
EnergyShieldRechargeAppliesToLife = Flag(EnergyShieldRechargeAppliesToLife) and not CannotRecoverLifeOutsideLeech
EnergyShieldRechargeAppliesToEnergyShield = not (NoEnergyShieldRecharge or CannotGainEnergyShield or AppliesToLife)

recharge = pool * 0.125 * (1 + INC(EnergyShieldRecharge)/100) * More(EnergyShieldRecharge)
    -- pool = Life when recharge applies to life, else EnergyShield
LifeRecharge         = round(recharge * LifeRecoveryRateMod, 1)           -- applies to life
EnergyShieldRecharge = round(recharge * EnergyShieldRecoveryRateMod, 1)   -- otherwise

rechargeBase = Override("EnergyShieldRechargeBase") or (4 + Sum("BASE", "EnergyShieldRechargeFaster"))
EnergyShieldRechargeDelay = rechargeBase / (1 + Sum("INC", "EnergyShieldRechargeFaster") / 100)
```

If neither flag holds, `EnergyShieldRecharge = 0` and no delay is computed. Wyvern form adds `EnergyShieldRechargeFaster INC 50` (`src/Modules/CalcPerform.lua:414`).

## Recoup

### Recoup percentages (`calcRecoup`, `src/Modules/CalcDefence.lua:774`)

For `R` in `Life`, `Mana`, `EnergyShield`, first with no damage type and then per damage type `T` (`src/Modules/CalcDefence.lua:1855`-`1877`):

```
<T><R>Recoup = Sum("BASE", T..R.."Recoup") * <R>RecoveryRateMod       -- T = "" for the generic one
anyRecoup   += <T><R>Recoup
duration     = 4 seconds with 4Second<R>Recoup or 4SecondRecoup, else 8
```

`Add<R>RecoupToEnergyShieldRecoup` (Sacrosanctum) replaces `EnergyShieldRecoup` / `<T>EnergyShieldRecoup` with the `R` value.

### Pseudo recoup (`src/Modules/CalcDefence.lua:1879`-`1906`)

"% of physical damage prevented recovered", unless `No<R>Regen` / `CannotGain<R>`:

```
PhysicalDamageMitigated<R>PseudoRecoup = Sum BASE * (1 + INC(<R>Regen)/100) * More(<R>Regen) * <R>RecoveryRateMod
PhysicalDamageMitigated<R>PseudoRecoupDuration = Sum BASE, or 4 if 0
```

### Recoup as recovery per second (`src/Modules/CalcDefence.lua:3440`-`3476`)

Computed from the EHP simulation, skipped when the damage category is "DamageOverTime".

```
Total<R>RecoupRecovery = <R>Recoup/100 * totalDamage
                       + Elemental<R>Recoup/100 * totalElementalDamage
                       + sum over T: <T><R>Recoup/100 * <T>RecoupableDamageTaken
Total<R>PseudoRecoup   = PhysicalDamageMitigated<R>PseudoRecoup/100 * NumberOfMitigatedDamagingHits * (PhysicalTakenDamage - PhysicalTakenHit)
                         -- 0 with UnaffectedBy<R>Regen
<R>RecoupRecoveryMax = Total<R>RecoupRecovery / duration + Total<R>PseudoRecoup / pseudoDuration + extra
<R>RecoupRecoveryAvg = Total<R>RecoupRecovery / (EHPSurvivalTime + duration)
                     + Total<R>PseudoRecoup / (EHPSurvivalTime + pseudoDuration) + extraAvg
```

`extra` comes from `<R>RegenerationRecovers<Later>` (Pious Path): the later resource gets `Total<R>PseudoRecoup * <Later>RecoveryRateMod / <R>RecoveryRateMod` over the same duration.

## Flask recovery

Local `calcFlaskRecovery`, `src/Modules/CalcPerform.lua:1599`. Only for flasks whose effect is treated as always active (`flaskData.<type>EffectNotRemoved` or `Flag(<Type>FlaskEffectNotRemoved)`).

```
flaskTotal = base * (1 - instantPerc/100) * (1 + INC(Flask<T>Recovery)/100) * More(Flask<T>Recovery) * (1 + INC(FlaskDuration)/100)
flaskDur   = duration * (1 + INC(FlaskDuration)/100) / (1 + INC(FlaskRecoveryRate)/100) / (1 + INC(Flask<T>RecoveryRate)/100)
<T>Recovery BASE = flaskTotal / flaskDur
```

- Life flasks with `More(FlaskLifeRecoveryLowLife) = L > 1`: `flaskTotal *= (L - 1) / (1 + FlaskEffectINC/100) + 1`, so the low-life bonus is not scaled by flask effect.
- Also emitted as `EnergyShieldRecovery` (`<T>FlaskAppliesToEnergyShield`), `LifeRecovery` (`<T>FlaskAppliesToLife`), and `WardRecovery = rate * LifeFlaskRecoveryAppliesToWard / 100` for life flasks. `<T>FlaskDoesNotApply` suppresses the normal mod.
- The mod list is then scaled by flask effect `1 + (INC FlaskEffect + item effectInc)/100` and merged per base name, so only the strongest flask of each kind applies (`src/Modules/CalcPerform.lua:1645`, `mergeBuff`).
- The resulting `<T>Recovery` BASE enters the regen formula above multiplied by `<T>RecoveryRateMod`.

## Gain on block, suppress and hit

`src/Modules/CalcDefence.lua:1950`-`1964`: `LifeOnBlock`, `LifeOnSuppress` (0 with `CannotRecoverLifeOutsideLeech`), `ManaOnBlock`, `WardOnBlock`, `EnergyShieldOnBlock`, `EnergyShieldOnSpellBlock`, `EnergyShieldOnSuppress` are plain `Sum("BASE")`.

On hit (`src/Modules/CalcOffence.lua:4554`-`4566`):

```
LifeOnHit = Sum("BASE", "LifeOnHit") + enemy Sum("BASE", "SelfLifeOnHit")   -- 0 with CannotGainLife / CannotRecoverLifeOutsideLeech
ManaOnHit, EnergyShieldOnHit likewise (0 with CannotGainMana / CannotGainEnergyShield)
all are 0 for mines, traps, totems and fake hits
<R>OnHitRate = <R>OnHit * hitRate
hitRate = HitChance/100 * (HitSpeed or Speed) * DpsMultiplier      -- CalcOffence.lua:4087
```

## Leech

### Caps (defence side, `src/Modules/CalcDefence.lua:1678`-`1711`)

```
MaxLifeLeechInstance         = Life * calcLib.val("MaxLifeLeechInstance") / 100
MaxLifeLeechRatePercent      = calcLib.val("MaxLifeLeechRate")      -- parent's / party member's value with the matching flags
MaxLifeLeechRate             = Life * MaxLifeLeechRatePercent / 100
MaxEnergyShieldLeechInstance = EnergyShield * calcLib.val("MaxEnergyShieldLeechInstance") / 100
MaxEnergyShieldLeechRate     = EnergyShield * calcLib.val("MaxEnergyShieldLeechRate") / 100
MaxManaLeechInstance         = Mana * calcLib.val("MaxManaLeechInstance") / 100
MaxManaLeechRate             = Mana * calcLib.val("MaxManaLeechRate") / 100
```

With base values this is 20% of Life/Mana and 10% of ES per second, and 10% of the pool per leech instance.

### Leech percentage per damage type (`getBaseLeech`, `src/Modules/CalcOffence.lua:482`)

```
leech(R, T) = Sum("BASE", "Damage"..R.."Leech", T.."Damage"..R.."Leech", [elemental: "ElementalDamage"..R.."Leech"])
            + enemy Sum("BASE", "SelfDamage"..R.."Leech") / 100
```

- Returns 0 with `Condition:No<R>LeechFrom<T>Damage`, or for elemental `T` with `No<R>LeechFromElementalDamage`.
- `<R>LeechBasedOn<T>Damage` / `<R>LeechBasedOnElementalDamage`: all `PhysicalDamage<R>Leech` mods are copied under the `<T>Damage<R>Leech` / `ElementalDamage<R>Leech` name first.
- The `/ 100` applies only to the enemy `SelfDamage<R>Leech` term.

### Leech per hit (`src/Modules/CalcOffence.lua:4429`-`4492`)

For each of the two passes (crit, non-crit):

```
total<R> = sum over T: <T>HitAverage * leech(R, T) / 100
         + skillData.lifeLeechPerUse / manaLeechPerUse
total<R> = min(total<R>, Max<R>LeechInstance)
<R>Leech += total<R> * (crit pass ? CritChance/100 : 1 - CritChance/100)
```

- Mines, traps and totems: life leech percentage is `Sum("BASE", "DamageLifeLeechToPlayer")`; no ES or mana leech.
- Ghost Reaver: life leech percentage is added to ES leech and life leech becomes 0.

### Instant leech (`src/Modules/CalcOffence.lua:4527`-`4545`)

```
p = clamp(Sum("BASE", "Instant"..R.."Leech"), 0, 100) / 100
<R>LeechInstant = <R>Leech * p
<R>Leech        = <R>Leech * (1 - p)
```

With `ManaLeechRecoversEnergyShield`, the mana instant proportion is added to the ES proportion.

### Instances and rates (`src/Modules/CalcOffence.lua:3344`, `4547`-`4552`, `4932`-`4961`)

```
<R>LeechDuration  = <R>Leech / pool / 0.02            -- seconds; 0 if pool is 0
<R>LeechInstances = <R>LeechDuration * hitRate
<R>LeechInstantRate = <R>LeechInstant * hitRate

<R>LeechInstanceRate = pool * 0.02 * calcLib.mod(skillModList, "<R>LeechRate")
rawRate   = <R>LeechInstances * <R>LeechInstanceRate
rawPerHit = <R>LeechInstanceRate

<R>LeechRate   = <R>LeechInstantRate + min(rawRate, Max<R>LeechRate) * <R>RecoveryRateMod
<R>LeechPerHit = <R>LeechInstant + min(rawPerHit, Max<R>LeechRate) * <R>LeechDuration * <R>RecoveryRateMod
```

- `ImmortalAmbition`: life `rawRate` and `rawPerHit` are added to ES, and life is set to 0 before the caps are applied.
- `UnaffectedByNonInstantLifeLeech`: life `rawRate`, `rawPerHit` and `LifeLeechInstances` are 0, so only instant life leech remains.
- `skillFlags.leechLife` / `leechES` / `leechMana` are set when the final rate is above 0.
- Combined gains (`src/Modules/CalcOffence.lua:4965`): `<R>LeechGainPerHit = <R>LeechPerHit + <R>OnHit` for skills that show averages, otherwise `<R>LeechGainRate = <R>LeechRate + <R>OnHitRate`.
