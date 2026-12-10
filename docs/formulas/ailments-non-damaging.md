# Ailments: Non-Damaging Ailments, Buildup, Stun and Debuffs

Scope: Shock, Chill, Freeze, poise buildup (Freeze, Electrocute, Heavy Stun, Pin), enemy stun threshold/duration, knockback, legacy Impale, exposure, and the enemy-side application of Shock/Chill and related debuffs in `src/Modules/CalcOffence.lua` and `src/Modules/CalcPerform.lua`.

Back to [README.md](README.md) for shared notation. Damaging ailments, the enemy ailment threshold, the shared helpers (`canDoAilment`, `calcAilmentDamage`, source-damage helpers) and ailment calculation mode are in [ailments.md](ailments.md). Hit damage and resistances are in [offence.md](offence.md).

## Contents

- [Constants](#constants)
- [Shock](#shock)
- [Chill](#chill)
- [Freeze](#freeze)
- [Poise buildup: Freeze, Electrocute, Heavy Stun, Pin](#poise-buildup-freeze-electrocute-heavy-stun-pin)
- [Enemy stun threshold and duration](#enemy-stun-threshold-and-duration)
- [Knockback](#knockback)
- [Impale (legacy)](#impale-legacy)
- [Applying Shock and Chill to the enemy](#applying-shock-and-chill-to-the-enemy)
- [Exposure](#exposure)
- [Other enemy debuffs in CalcPerform](#other-enemy-debuffs-in-calcperform)
- [Code quirks](#code-quirks)

## Constants

`data.nonDamagingAilment` (`src/Modules/Data.lua:414-418`):

| Ailment | `associatedType` | `default` | `min` | `max` | `precision` | `duration` (s) |
|---|---|---|---|---|---|---|
| Chill | Cold | 30 | 30 | `ChillMaxEffect` = 50 | 0 | `BaseChillDuration` = 8 |
| Freeze | Cold | nil | 0.3 | 3 | 2 | `FreezeDuration` = 4 |
| Shock | Lightning | `BaseShockMagnitude` = 20 | 20 | 100 | 0 | `BaseShockDuration` = 8 |

`data.gameConstants` (`src/Data/Misc.lua:20+`):

| Constant | Value | Line |
|---|---|---|
| `ShockChanceMultiplier` | 25 | `:72` |
| `ChillEffectMultiplier` | 100 | `:77` |
| `HeavyStunDamageScale` | 0.58 | `:49` |
| `FreezeDamageScale` | 2.1 | `:55` |
| `ElectrocuteDamageScale` | 1.7 | `:61` |
| `PinDamageScale` | 4.2 | `:66` |

`data.buildupTypes[...].ScalesFrom` (`src/Modules/Data.lua:420-443`): Freeze = Cold; HeavyStun = Physical, Fire, Cold, Lightning, Chaos; Electrocute = none; Pin = none.

`data.monsterPoiseThresholdTable` (`src/Data/Misc.lua:14`, indexed by enemy level):

| Level | 1 | 20 | 45 | 60 | 65 | 70 | 75 | 80 | 83 | 84 | 85 | 90 | 100 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Poise | 30 | 542 | 3150 | 8386 | 26703 | 53405 | 106973 | 213635 | 248540 | 260175 | 271810 | 329985 | 446335 |

Boss config adds `PoiseThreshold` MORE mods (e.g. +500 Unique and +213 Map Boss, or +838 for Pinnacle/Uber) in `src/Modules/ConfigOptions.lua:2031-2115`.

## Shock

### Chance

`src/Modules/CalcOffence.lua:5643-5678` (same loop as Ignite, see [ailments.md](ailments.md#ignite-flammability)). Differences from Ignite:

- Source damage is after mitigation: `calcMinMaxUnmitigatedAilmentSourceDamage("Shock", {Lightning}, true)` multiplies each type by `output[<type>EffMult]` (`:5645`, `:5073`).
- Multiplier `ShockChanceMultiplier = 25`; no flammability accumulation.

```
hitAvg  = hitMin  + (hitMax  - hitMin)/2
critAvg = critMin + (critMax - critMin)/2
base = Sum("BASE", cfg, "EnemyShockChance", "AilmentChance") + enemyDB:Sum("BASE", nil, "SelfShockChance")
inc  = Sum("INC",  cfg, "EnemyShockChance", "AilmentChance") + enemyDB:Sum("INC",  nil, "SelfShockChance")
more = More(cfg, "EnemyShockChance", "AilmentChance") * enemyDB:More(nil, "SelfShockChance")
ShockChanceOnHit  = min(100, (hitAvg  / EnemyAilmentThreshold * 25 + base) * (1 + inc/100) * more)
ShockChanceOnCrit = min(100, (critAvg / EnemyAilmentThreshold * 25 + base) * (1 + inc/100) * more)
```

Both are `0` if not `skillFlags.hit`, if `skillFlags.fakeHit`, or `Flag(CannotShock)` (`:5666-5672`). `CRIT` ailment mode zeroes `ShockChanceOnHit` (`:5688-5693`).

### Effect, duration, chance output

Non-damaging loop, `src/Modules/CalcOffence.lua:5757-5844`, entered when `ChanceOnHit + ChanceOnCrit > 0`:

```
damage = calcAilmentDamage("Shock", CritChance, calcAverageUnmitigatedSourceDamage("Shock", {Lightning}))
         * More(cfg, "ShockAsThoughDealing")                                         -- also writes ShockChance
incDur  = Sum("INC", cfg, "EnemyShockDuration", "EnemyElementalAilmentDuration", "EnemyAilmentDuration")
          + enemyDB:Sum("INC", nil, "SelfShockDuration", "SelfElementalAilmentDuration", "SelfAilmentDuration")
moreDur = More(cfg, same) * enemyDB:More(nil, same Self names)
ShockDuration  = 8 * (1 + incDur/100) * moreDur * debuffDurationMult
ShockEffectMod = calcLib.mod(skillModList, cfg, "EnemyShockMagnitude", "AilmentMagnitude")
               * calcLib.mod(enemyDB, cfg, "SelfShockMagnitude", "AilmentMagnitude")
```

`skillFlags.shock = true` when `damage > 0`.

Shock magnitude vs. threshold is only produced as a breakdown table (`nonDamagingAilmentsConfig`, `:5717-5722`), not stored as an output:

```
effect(damage)          = 50 * (damage / EnemyAilmentThreshold) ^ 0.4 * ShockEffectMod
thresh(damage, value)   = damage * (50 * ShockEffectMod / value) ^ 2.5        -- threshold at which `value`% shock results
```

Rows: `{10, 20, 40}` plus `min` (20), the computed effect, `Maximum<A>` (or `max` 100), the enemy's `CurrentShock`, and `DesiredShockVal` (if no current). Values are floored to `precision` decimals: `m_floor(value * 10^p) / 10^p` (`:5801`). The actual shock applied to the enemy comes from CalcPerform (see [Applying Shock and Chill](#applying-shock-and-chill-to-the-enemy)).

## Chill

### Application from hits

`src/Modules/CalcOffence.lua:5579-5590`:

```
unmitigatedColdDamage = first return of calcAverageUnmitigatedSourceDamage("Chill", {Cold})   -- non-crit average only
chillMinimumThreshold = EnemyAilmentThreshold / ChillEffectMultiplier
ChillChanceOnHit = ChillChanceOnCrit = 100   if unmitigatedColdDamage > chillMinimumThreshold
                                     = 0     otherwise
```

Output `chillMinimumThreshold`; sets `skillFlags.inflictChill`.

### Effect and duration from hits

Same non-damaging loop as Shock (`:5757-5844`) with `Chill` names: `ChillDuration = 8 * (1 + incDur/100) * moreDur * debuffDurationMult`, `ChillEffectMod = calcLib.mod(EnemyChillMagnitude, AilmentMagnitude) * calcLib.mod(enemyDB, SelfChillMagnitude, AilmentMagnitude)`.

Breakdown-only table (`:5711-5716`):

```
effect(damage)        = 100 * (damage / EnemyAilmentThreshold) * ChillEffectMod
thresh(damage, value) = damage * (100 * ChillEffectMod / value)
```

Rows: `{10, 20}` plus `min` (30), computed effect, maximum (50), current, desired.

### Chilling areas / non-hit chill

`src/Modules/CalcOffence.lua:5724-5741`, when the skill has `SkillType.ChillingArea` or `SkillType.NonHitChill`:

```
ChillEffectMod    = (1 + Sum("INC", cfg, "EnemyChillMagnitude", "AilmentMagnitude")/100) * More(cfg, "EnemyChillMagnitude")
ChillDurationMod  = 1 + Sum("INC", cfg, "EnemyChillDuration", "EnemyAilmentDuration", "EnemyElementalAilmentDuration")/100
ChillSourceEffect = min(Override(nil, "ChillMax") or 50, m_floor(30 * ChillEffectMod))
```

## Freeze

- `FreezeChanceOnHit` and `FreezeChanceOnCrit` are set to `0` and `skillFlags.inflictFreeze = false` unconditionally (`src/Modules/CalcOffence.lua:5592-5594`). PoE2 freeze is modelled by buildup (next section).
- `FreezeDurationMod` (`:5742`):

```
FreezeDurationMod = 1 + Sum("INC", cfg, "EnemyFreezeDuration", "EnemyAilmentDuration", "EnemyElementalAilmentDuration")/100
                      + enemyDB:Sum("INC", nil, "SelfFreezeDuration", "SelfElementalAilmentDuration", "SelfAilmentDuration", "HoarfrostFreezeDuration")/100
```

- The freeze-threshold block (`:5743-5756`, `baseVal * 20 * FreezeDurationMod`) only runs when freeze chance is above zero, which the code above prevents.

## Poise buildup: Freeze, Electrocute, Heavy Stun, Pin

`src/Modules/CalcOffence.lua:5598-5639`, loop over `{ "Freeze", "Electrocute", "HeavyStun", "Pin" }`.

### Enemy poise threshold

```
enemyPoiseThreshold = m_floor(monsterPoiseThresholdTable[enemyLevel]
                              * calcLib.mod(enemyDB, nil, "PoiseThreshold", "<A>Threshold",
                                            ["EnemyStunThreshold" for HeavyStun],
                                            ["EnemyAilmentThreshold" for Freeze, Electrocute]))
```

### Source damage

`calcMinMaxPoiseSourceDamage(A, buildupTypes[A].ScalesFrom)` (`:5094-5128`). For each type accepted by `canDoAilment` (also `associatedType` Cold for Freeze; any type with `<type>Can<A>` / `Can<A>`):

```
more    = More(cfg, "<type><A>Buildup")
effMult = output.<type>EffMult or 1
hitMin/Max += (Override(<A><type>HitDamage) or <type>StoredHitMin/Max) * more * effMult
hitAvg     += (Override(<A><type>HitDamage) or <type>HitAverage) * more
critMin/Max/Avg: same with Crit names                          -- 0 with Flag(AilmentsAreNeverFromCrit)
poiseAvg = hitAvg * (1 - CritChance/100) + critAvg * CritChance/100    -- hitAvg if crits excluded
```

`<type>HitAverage` / `<type>CritAverage` are already post-mitigation (see [ailments.md](ailments.md#source-damage-helpers)).

### Buildup per hit

```
inc  = Sum("INC", cfg, ["Enemy<A>Buildup" unless Flag("PinBuildupInsteadOf<A>Buildup")], "EnemyImmobilisationBuildup")
more = More(cfg, "Enemy<A>Buildup", "EnemyImmobilisationBuildup")
       * calcLib.mod(enemyDB, nil, "<A>Buildup", "ImmobilisationBuildup", ["StunBuildup" for HeavyStun])
poiseBuildup = <A>DamageScale / enemyPoiseThreshold * (1 + inc/100) * more * 100
<A>BuildupAvg = poiseAvg * poiseBuildup        -- % of poise threshold per hit
```

`<A>BuildupAvg = 0` unless `skillFlags.hit`, not `skillFlags.fakeHit`, and not `Flag(Cannot<A>)` (`:5613-5617`). Min/max/crit variants appear only in `breakdown.<A>Buildup`.

| Buildup | `DamageScale` | Default source types |
|---|---|---|
| Freeze | 2.1 | Cold |
| Electrocute | 1.7 | none (needs `<type>CanElectrocute` / `CanElectrocute`) |
| HeavyStun | 0.58 | all five |
| Pin | 4.2 | none (needs `<type>CanPin` / `CanPin`) |

Dazed: `HeavyStunBuildup` MORE 50 while enemy `Condition:Dazed` (`src/Modules/CalcSetup.lua:106`); this enters `more` via the enemy `calcLib.mod` above. Pinned/Electrocuted/Heavy Stunned are otherwise config conditions only (`src/Modules/ConfigOptions.lua:1709-1719`, `:1771-1775`, `:1869-1872`).

## Enemy stun threshold and duration

`src/Modules/CalcOffence.lua:5857-5925`.

### `EnemyStunThresholdMod`

```
red = -Sum("INC", cfg, "EnemyStunThreshold")
EnemyStunThresholdMod = 1 - (75 + (red - 75) * 25 / (red - 50)) / 100    if red > 75
                      = 1 - red/100                                     otherwise
```

### `EnemyStunDuration`

```
base       = skillData.baseStunDuration or 0.35
incDur     = Sum("INC", cfg, "EnemyStunDuration");  incDurCrit = Sum("INC", cfg, "EnemyStunDurationOnCrit")
moreDur    = More(cfg, "EnemyStunDuration")
chanceToDouble = min(Sum("BASE", cfg, "DoubleEnemyStunDurationChance") + enemyDB:Sum("BASE", cfg, "SelfDoubleStunDurationChance"), 100)
incRecov   = enemyDB:Sum("INC", nil, "StunRecovery")
d0 = base * moreDur / (1 + incRecov/100)
EnemyStunDuration = d0 * (1 + (incDur + incDurCrit * CritChance/100)/100)    -- incDurCrit term only if both nonzero
EnemyStunDuration *= (1 + chanceToDouble/100)                                 -- if chanceToDouble != 0
```

Minimum/maximum durations (crit vs. non-crit, doubled or not) are tracked for the breakdown only. Enemy action speed (`calcs.actionSpeedMod(actor.enemy)`) divides the duration in the breakdown text only (`:5916-5923`).

## Knockback

`src/Modules/CalcOffence.lua:5552-5557`, `:5847-5855`:

```
KnockbackChanceOnHit = KnockbackChanceOnCrit = 100 if Flag(cfg, "Knockback") else 0
KnockbackChance   = min(100, OnHit * (1 - CritChance/100) + OnCrit * CritChance/100 + enemyDB:Sum("BASE", nil, "SelfKnockbackChance"))
KnockbackDistance = round(4 * calcLib.mod(skillModList, cfg, "EnemyKnockbackDistance"))     -- if chance > 0
```

## Impale (legacy)

`src/Modules/CalcOffence.lua:5927-5978`. Runs only if `canDeal.Physical` and `ImpaleChance + ImpaleChanceOnCrit > 0`; both are reset to `0` each pass (`:5009-5010`) and nothing in this region raises them, so the block is inert. Formula as coded:

```
impaleChance = min(ImpaleChance/100, 1) * (1 - c) + min(ImpaleChanceOnCrit/100, 1) * c        -- c = CritChance/100
maxStacks    = Sum("BASE", "ImpaleStacksMax") * (1 + Sum("BASE", "ImpaleAdditionalDurationChance")/100)
impaleStacks = min(maxStacks, enemyDB:Sum("BASE", cfg, "Multiplier:ImpaleStacks"))
storedInc    = (Sum("INC", "ImpaleEffect") + Sum("INC", "ImpaleEffectOnBleed") * Sum("BASE", "BleedChance")/100) / 100
storedMore   = round(More("ImpaleEffect"), 2)
impaleStoredDamage = 0.1 * (1 + storedInc) * storedMore                                       -- ImpaleStoredDamageBase
impaleResist = clamp(enemy PhysicalDamageReduction + EnemyImpalePhysicalDamageReduction
                     + armourReductionF(enemyArmour, impaleStoredDamage * impaleStacks * PhysicalStoredCombinedAvg), 0, EnemyPhysicalDamageReductionCap)
               (0 with Flag IgnoreEnemyImpalePhysicalDamageReduction)
impaleTaken  = (1 + INC(DamageTaken, PhysicalDamageTaken, ReflectedDamageTaken)/100) * More(same)   -- Hit cfg
ImpaleStoredDamage = impaleStoredDamage * 100
ImpaleModifier     = 1 + impaleStoredDamage * impaleStacks * (1 - impaleResist/100) * impaleChance * impaleTaken
```

`EnemyPhysicalDamageReductionCap = 75` (`src/Data/Misc.lua:251`). `ImpaleDPS` is derived from `ImpaleModifier` at `:6396-6417`.

## Applying Shock and Chill to the enemy

`src/Modules/CalcPerform.lua:3267-3374`, before `calcs.offence`. For each of Chill/Shock, unless enemy `Condition:AlreadyChilled`/`AlreadyShocked`:

```
for each modDB BASE mod named <A>Base, <A>Override, <A>Minimum:
    <A>Override mod   -> enemy Condition:<Chilled|Shocked>
    <A>Base/<A>Minimum -> effect = value * calcLib.mod(mainSkill, "Enemy<A>Magnitude", "AilmentMagnitude")
                                         * calcLib.mod(enemyDB, "Self<A>Magnitude", "AilmentMagnitude")
                          re-added as <A>Override; <A>Minimum effects are summed into `minimum`
    override = max(override, effect, minimum)
Maximum<A> = Override(<A>Max) or max over active skills (nonDamagingAilment[A].max + baseSkillModList BASE <A>Max)
Current<A> = m_floor(min(max(override, enemyDB:Sum("BASE", "<A>Val")), Maximum<A>) * 10^precision) / 10^precision
```

`<A>Val` is the config value (`ShockVal` / `ChillVal`, `src/Modules/ConfigOptions.lua:1824`, `:1864`). Mods added to the enemy from `Current<A>` (`num`):

| Ailment | Mod | Condition |
|---|---|---|
| Chill | `ActionSpeed` INC `-num` | `Chilled` |
| Chill | `ColdDamageTaken` INC `num` (Bonechill) | `HasBonechill` and guaranteed bonechill or `ChillVal > 0` |
| Chill | `DamageTaken` INC `num` | `Flag(ChillEffectIncDamageTaken)` |
| Chill (`ChillCanStack`) | `CurrentChill = num * min(Multiplier:ChillStacks, ChillStacksMax)` | |
| Shock | `DamageTaken` INC `num` | `Shocked` |
| Shock (`ShockCanStack`) | `DamageTaken` INC `num` per `Multiplier:ShockStacks` (limit `ShockStacksMax`); `CurrentShock = num * min(stacks, max)`; `ShockStackCount` | `Shocked` |

Afterwards `Multiplier:ChillEffect` and `Multiplier:ShockEffect` on the enemy are raised to `CurrentChill` / `CurrentShock` (`:3367-3374`).

Other shock/chill sources in CalcPerform:

| Source | Formula | Line |
|---|---|---|
| Shocked Ground | `ShockOverride = ShockedGroundEffect * (1 + INC(EnemyShockMagnitude)/100)` (enemy on shocked ground) | `:1317-1321` |
| Skitterbots-style | `ShockOverride = 20 * (1 + INC(EnemyShockMagnitude)/100)`; `ChillOverride = 30 * (1 + INC(EnemyChillMagnitude)/100)` | `:1326-1334` |
| Chilling area / non-hit chill | `ChillOverride = 30 * calcLib.mod(EnemyChillMagnitude)`; enemy `Condition:Chilled` | `:1339-1342` |
| `ManaAppliesToShockEffect` | each INC `Mana` mod -> `EnemyShockMagnitude` INC `m_floor(value * mult)`, `mult = (Max(ImprovedManaAppliesToShockEffect) or 100)/100` | `:2011-2018` |

## Exposure

- Offence only flags it: `skillFlags.apply<El>Exposure = true` if `Sum("BASE", cfg, "<El>ExposureChance") > 0` or `Flag(InflictExposure)` (`src/Modules/CalcOffence.lua:5680-5685`).
- In effective mode, `Condition:CanApply<El>Exposure` is set from any exposure source on the player or any active skill (`src/Modules/CalcPerform.lua:182-196`, `:472-485`).
- Magnitude (`src/Modules/CalcPerform.lua:3473-3504`), per element, skipped under Elemental Equilibrium when the enemy was hit by that element:

```
extra       = Sum("BASE", "ExtraExposure", "Extra<El>Exposure")
globalEff   = Sum("INC", "<El>ExposureEffect")
onSelf      = enemyDB:More("ExposureEffectOnSelf")
for each enemy BASE "<El>Exposure" mod:
    skillEff = max INC <El>ExposureEffect (source = Skill) of the skill that created it (any exposure-capable skill for Config)
    value    = m_floor((mod.value + extra) * ((globalEff + skillEff)/100 + 1) * onSelf)
magnitude = max(value);  magnitude = max(magnitude, Override("ExposureMin")) if set
enemy <El>Resist BASE -magnitude; enemy Condition:Has<El>Exposure, HasExposure; player Condition:AppliedExposureRecently
```

## Other enemy debuffs in CalcPerform

| Debuff | Effect | Line |
|---|---|---|
| Withered | enemy `DamageTakenOverTime` INC `Max(WitherEffectStack)` per `Multiplier:WitheredStack` (limit 10); stack effect `m_floor(5 * (1 + INC(WitherEffect)/100))` | `src/Modules/CalcPerform.lua:714-718`, `:2582-2584` |
| Incision | enemy `SelfBleedChance` BASE `10 * (1 + INC(IncisionEffect)/100)` per `Multiplier:IncisionStack` (limit 10) | `:719-722` |
| Fully Broken Armour | enemy `PhysicalDamageTaken` INC `25 * (1 + INC(FullyBrokenArmourEffect)/100)` (Hit); also Cold/Fire/Lightning with `ArmourBreak<El>DamageTaken` flags; all damage with `FullyBrokenArmourIncreasesAllDamageFromHits` | `:727-743` |
| Covered in Ash / Frost | enemy `FireDamageTaken` / `ColdDamageTaken` INC `min(effect, 20)` | `:819-826` |
| Combustion | enemy `FireResist` BASE `CombustionFireResist` while Ignited (once) | `:2592-2603` |

## Code quirks

- `src/Modules/CalcOffence.lua:5592-5594`: Freeze chance is forced to `0`, so the freeze block at `:5743-5756` (and its `breakdown.FreezeDPS` line) never runs; only `FreezeDurationMod` and `FreezeBuildupAvg` are produced.
- `src/Modules/CalcOffence.lua:5113`: `output[<A><type>Max]` is overwritten with the average buildup source (`ailmentAverage * more`) right after being set to the max.
- `src/Modules/Data.lua:421-424`, `:439-442`: Electrocute and Pin have empty `ScalesFrom` and no `nonDamagingAilment` entry, so their buildup is `0` unless a `<type>Can<A>` / `Can<A>` flag is present.
- `src/Modules/CalcOffence.lua:5717-5722`, `:5779`: Shock/Chill effect from hit damage is computed only for the breakdown table; no output stores it, and the enemy's applied value comes from CalcPerform overrides/config.
- `src/Modules/CalcOffence.lua:5580-5582`: Chill application compares only the non-crit average (first return value) against `threshold / 100`.
- `src/Modules/CalcPerform.lua:3322-3323`: `enemyDB:Sum(...) > 0 or modDB:Sum(...)` is always truthy in Lua (`0` is truthy), so the Shock/Chill block runs unless `Already<cond>` is set; with no sources `Current<A>` is `0`.
- `src/Modules/CalcPerform.lua:3338-3342`: both branches of the `ChecksHighestDamage` check compute the same magnitude.
- `src/Modules/CalcPerform.lua:3278`: the Chill-stack breakdown mod uses `Multiplier:ShockStacks` / `ShockStacksMax`.
