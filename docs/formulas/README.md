# Calculation formulas

Reference for the game-mechanics formulas implemented by Path of Building for Path of Exile 2. The Lua code under `src/` is the source of truth; every formula cites `file:line` so it can be checked. Line numbers refer to the files at the time of writing and drift as the code changes; search for the quoted identifiers if a citation is off.

## Contents

| File | Covers |
|---|---|
| [modifiers.md](modifiers.md) | Mod types, query matching, tag evaluation (`Multiplier`, `PerStat`, thresholds, conditions), global limits, `ScaleAddMod` |
| [attributes-and-pools.md](attributes-and-pools.md) | Attributes, requirements, life / mana / spirit / energy shield / ward pools, reservation, charges, misc buffs, action speed, buffs / auras / curses |
| [recovery.md](recovery.md) | Recovery rate, regeneration / degeneration, net regen, ES recharge, recoup, flask recovery, on-hit / on-block gains, leech |
| [defence.md](defence.md) | Hit / evade / deflect chance, armour, resistances, defence totals, block, suppression, damage reduction, avoidance, self-ailments, stun, darkness |
| [defence-ehp.md](defence-ehp.md) | Enemy damage estimate, damage-taken pipeline, pool depletion order, hits to die, EHP, max hit taken, DoT EHP |
| [offence.md](offence.md) | MainHand/OffHand passes, base damage, conversion and gain, `calcDamage`, double/triple damage, crit, enemy mitigation, average hit, leech, impale |
| [offence-speed-dps.md](offence-speed-dps.md) | Area of effect, accuracy and hit chance, attack/cast speed, crossbow reload, hit rate, dual wield, DPS multipliers, culling, skill DoT, combined DPS, self-hit, parry |
| [ailments.md](ailments.md) | Bleed, poison, ignite, skill DoT, decay, ground effects, `TotalDotDPS` |
| [ailments-non-damaging.md](ailments-non-damaging.md) | Shock, chill, freeze, buildups (freeze / electrocute / heavy stun / pin), stun, knockback, impale, exposure |
| [skills-and-triggers.md](skills-and-triggers.md) | Gem stat interpolation, supports, skill type stats, duration, cooldown, uptime, costs, crossbow ammo |
| [triggers.md](triggers.md) | Trigger rates, cooldown alignment, meta-gem energy (`CalcTriggers.lua`) |

Related docs: [calcOffence.md](../calcOffence.md) (MainHand/OffHand passes, `combineStat`), [modSyntax.md](../modSyntax.md) (how mods are written), [rundown.md](../rundown.md) (codebase layout).

## Notation

| Notation | Meaning | Source |
|---|---|---|
| `BASE`, `Sum("BASE", names...)` | sum of flat values of matching `BASE` mods | `src/Classes/ModDB.lua:137` |
| `INC`, `Sum("INC", names...)` | sum of increased (+) / reduced (-) percentages | same |
| `More(names...)` | product of `(1 + MORE/100)` over matching `MORE` mods (more/less) | `src/Classes/ModDB.lua:214` |
| `Override(names...)` | first matching `OVERRIDE` value, replaces the computed value when present | `src/Classes/ModDB.lua:344` |
| `Flag(names...)` | true if any matching `FLAG` mod is set | `src/Classes/ModDB.lua:297` |
| `List(names...)` | all values of matching `LIST` mods | `src/Classes/ModDB.lua:391` |
| `calcLib.mod(names...)` | `(1 + INC/100) * More` | `src/Modules/CalcTools.lua:16` |
| `calcLib.val(name)` | `BASE * (1 + INC/100) * More` | `src/Modules/CalcTools.lua:50` |
| `output.X` | a computed stat stored on the actor (`actor.output`) | |

The general shape of nearly every stat is:

```
Value = BASE * (1 + INC/100) * product(1 + MORE_i/100)
Value = Override if an OVERRIDE mod applies
```

- All `INC` mods for the queried names add together first; each `MORE` mod multiplies separately.
- Querying several names at once (e.g. `"Damage", "FireDamage"`) adds their `INC` together and multiplies all their `MORE`.
- Mods only apply when their `ModFlag` / `KeywordFlag` / tags match the query `cfg`. See [modifiers.md](modifiers.md).

## Rounding helpers

| Helper | Behaviour | Source |
|---|---|---|
| `round(x)` | `floor(x + 0.5)` (half up, including negatives: `round(-2.5) = -2`) | `src/Modules/Common.lua:722` |
| `round(x, d)` | `floor(x * 10^d + 0.5) / 10^d` | same |
| `floor(x, d)` | `floor(x * 10^d + 0.0001) / 10^d` (tolerant floor) | `src/Modules/Common.lua:734` |
| `roundSymmetric(x, d)` | half away from zero | `src/Modules/Common.lua:744` |
| `floorSymmetric(x, d)` | truncate toward zero | `src/Modules/Common.lua:772` |
| `m_floor`, `m_ceil` | `math.floor`, `math.ceil` | |
| `m_modf(x)` | `math.modf`, integer part (truncates toward zero) | |

Rounding is applied where the game rounds (e.g. pool sizes, final displayed values) and is noted per formula in each file. `More` rounds each store's product to 2 decimals; see [modifiers.md](modifiers.md#more-rounding).

## Calculation pipeline

Entry point: `calcs.buildOutput(build, mode)` (`src/Modules/Calcs.lua:506`):

1. `calcs.initEnv` builds the environment (`src/Modules/CalcSetup.lua:862`).
2. `calcs.perform(env)` computes everything for the selected main skill (`src/Modules/CalcPerform.lua:1193`).
3. `calcs.calcFullDPS` re-runs `perform` for every skill flagged "Include in Full DPS" and sums them (`src/Modules/Calcs.lua:269`).

### 1. `calcs.initEnv` (`src/Modules/CalcSetup.lua:862`)

| Step | Source |
|---|---|
| Buff mode: `EFFECTIVE` (buffs + combat + effective), `COMBAT`, `BUFFED`, `UNBUFFED`; sets `Condition:Buffed`, `Condition:Combat`, `Condition:Effective` | `src/Modules/CalcSetup.lua:949-971`, `:114-116` |
| Create `env.modDB` (player), `env.enemyDB`, `env.itemModDB` | `src/Modules/CalcSetup.lua:890-894` |
| Player base mods: class attributes, `Multiplier:Level`, `calcs.initModDB` (max resists, charges, leech caps, ...), per-level life / mana / accuracy | `src/Modules/CalcSetup.lua:976-1046`, `:26` |
| Enemy base mods: `calcs.initModDB` plus `Accuracy = monsterAccuracyTable[enemyLevel]`; then Config tab and Party tab mods | `src/Modules/CalcSetup.lua:1049-1058` |
| Item mods, radius jewels | `src/Modules/CalcSetup.lua:1202` |
| Allocated passive nodes | `src/Modules/CalcSetup.lua:1821` |
| Active skills + supports (`calcs.createActiveSkill`), then skill mod lists (`calcs.buildActiveSkillModList`) | `src/Modules/CalcSetup.lua:2381`, `:2505`; `src/Modules/CalcActiveSkill.lua:144`, `:426` |

### 2. `calcs.perform` (`src/Modules/CalcPerform.lua:1193`)

| Order | Step | Source |
|---|---|---|
| 1 | Merge keystones; build minion skills | `src/Modules/CalcPerform.lua:1199`, `:1203` |
| 2 | Banners, flasks, charms (effect-scaled mods) | `src/Modules/CalcPerform.lua:1242`, `:1598`, `:1777` |
| 3 | Attributes and attribute conditions (`doActorAttribsConditions`), attribute requirements | `src/Modules/CalcPerform.lua:1862`, `:1884` |
| 4 | Collect buffs / debuffs / auras / curses from all active skills | `src/Modules/CalcPerform.lua:2028` |
| 5 | Charges (early pass), extra curses, curse limit and priority, guards | `src/Modules/CalcPerform.lua:2946`, `:2951`, `:3018`, `:3111` |
| 6 | Apply buff / debuff mods to player, minion, enemy; extra auras | `src/Modules/CalcPerform.lua:3136`, `:3187` |
| 7 | Charges and misc buffs (`doActorCharges`, `doActorMisc`) for player, minion | `src/Modules/CalcPerform.lua:3259-3264` |
| 8 | Strongest non-damaging ailments applied to the enemy; life pre-pass (`calcs.doActorLifeManaSpirit`) | `src/Modules/CalcPerform.lua:3267`, `:3314` |
| 9 | Enemy charges / misc; minion attributes and pools | `src/Modules/CalcPerform.lua:3376-3408` |
| 10 | `calcs.defence(env, player)` | `src/Modules/CalcPerform.lua:3451` |
| 11 | Exposure: strongest source per element lowers enemy resist (`m_floor((value + Extra) * (1 + effect/100) * ExposureEffectOnSelf)`) | `src/Modules/CalcPerform.lua:3473-3504` |
| 12 | `calcs.buildDefenceEstimations` (EHP, max hit), skipped when `skipEHP` | `src/Modules/CalcPerform.lua:3506` |
| 13 | `calcs.triggers(env, player)` then `calcs.offence(env, player, mainSkill)` | `src/Modules/CalcPerform.lua:3509-3510` |
| 14 | Same defence / estimations / triggers / offence for the minion | `src/Modules/CalcPerform.lua:3512-3518` |

Because `PerStat` tags read `actor.output`, a stat is only visible to mods once the step that writes it has run.

### 3. Full DPS (`src/Modules/Calcs.lua:269`)

| Stat | Combination | Source |
|---|---|---|
| Hit / skill DPS | `combinedDPS += output.TotalDPS * count` per included skill (`count` from `calcs.getActiveSkillCount`) | `src/Modules/Calcs.lua:172-177` |
| `BleedDPS`, `IgniteDPS`, `PoisonDPS`, `CorruptingBloodDPS`, `BurningGroundDPS`, `CausticGroundDPS` | best single value across skills (`max`) | `src/Modules/Calcs.lua:159-169` |
| `ImpaleDPS` | summed, scaled by skill count | same |
| `DecayDPS` | summed | same |
| `TotalDot` | summed, times skill count only when `DotCanStack` | `src/Modules/Calcs.lua:196-198` |
| `TotalDotDPS` | sum of the above DoT terms, capped at `DotDpsCap = 35791394` ((2^31 - 1) / 60) | `src/Modules/Calcs.lua:465` |
| Culling | `cullingDPS = combinedDPS * (max CullMultiplier - 1)` | `src/Modules/Calcs.lua:468` |

```
FullDPS = sum(TotalDPS * count) + ImpaleDPS + min(TotalDotDPS, DotDpsCap) + cullingDPS
```

## Constants (`data.misc`)

Defined in `src/Modules/Data.lua:239`; values resolved from `src/Data/Misc.lua` (`data.gameConstants` `:20`, `data.characterConstants` `:144`, `data.monsterConstants` `:247`).

| Constant | Value | Used for |
|---|---|---|
| `ServerTickTime` / `ServerTickRate` | 0.033 s / 1 / 0.033 | cooldown and duration rounding |
| `AccuracyPerDexBase` | 6 | |
| `LowPoolThreshold` | 0.35 | "low life/mana" |
| `TemporalChainsEffectCap` | 75 | |
| `BuffExpirationSlowCap` | 0.25 | |
| `DamageReductionCap` | 90 (`maximum_physical_damage_reduction_%`, player) | |
| `EnemyPhysicalDamageReductionCap` | 75 (monster) | |
| `ResistFloor` | -200 | |
| `MaxResistCap` | 90 | |
| `EvadeChanceCap` | 95 (`DefaultMaxEvadeChancePercent`) | |
| `DeflectionChanceCap` | 95 | |
| `DodgeChanceCap` | 75 | |
| `BlockChanceCap` | 90 | |
| `SuppressionChanceCap` / `SuppressionEffect` | 100 / 50 | |
| `DeflectEffect` | 40 (`BasePercentDamageDeflected`) | |
| `AvoidChanceCap` | 75 | |
| `AccuracyFalloffStart` / `AccuracyFalloffEnd` | 20 / 90 | accuracy distance penalty |
| `MaxAccuracyRangePenalty` | 90 (`-accuracy_rating_+%_final_at_max_distance_scaled`) | |
| `ArmourRatio` | 10 | |
| `NegArmourDmgBonusCap` | 100 | |
| `ManaRegenBase` | 240 / 60 / 100 = 0.04 (4% of mana per second) | |
| `EnergyShieldRechargeBase` | 750 / 60 / 100 = 0.125 (12.5% of ES per second) | |
| `EnergyShieldRechargeDelay` | 4 s | |
| `Transfiguration` | 0.3 | |
| `EnemyMaxResist` | 75 | |
| `LeechRateBase` | 0.02 | |
| `DotDpsCap` | 35791394 | |
| `BleedPercentBase` | 900 / 60 / 100 = 0.15 per second | |
| `BleedDurationBase` | 5 s | |
| `PoisonPercentBase` | 1200 / 60 / 100 = 0.2 per second | |
| `PoisonDurationBase` | 2 s | |
| `IgnitePercentBase` | 1200 / 60 / 100 = 0.2 per second | |
| `IgniteDurationBase` | 4 s | |
| `ImpaleStoredDamageBase` | 0.1 | |
| `TrapTriggerRadiusBase` / `MineDetonationRadiusBase` / `MineAuraRadiusBase` | 10 / 60 / 35 | |
| `SurroundedRadiusBase` | 30 | |
| `MinionRevivalTimeBase` | 7.5 s | |
| `BrandAttachmentRangeBase` | 30 | |
| `ProjectileDistanceCap` | 150 | |
| `MinStunChanceNeeded` / `StunBaseMult` | 20 / 200 | |
| `StunBaseDuration` | 0.5 s | |
| `MinionBaseStunDuration` | (500 + 500) / 1000 = 1 s | |
| `MeleeStunMult` / `PhysicalStunMult` | 0.33 / 1.0 (monster) | |
| `PlayerMovementSpeed` | 37 | |
| `MaxEnemyLevel` | 85 | |
| `normalEnemyDPSMult` / `stdBossDPSMult` / `pinnacleBossDPSMult` / `uberBossDPSMult` | 1/4.40, 4/4.40, 8/4.40, 10/4.25 | EHP enemy damage presets |
| `pinnacleBossPen` / `uberBossPen` | 15/5, 40/5 | |
| `ehpCalcSpeedUp` / `ehpCalcMaxDamage` / `ehpCalcMaxIterationsToCalc` / `maxHitSmoothingPasses` | 8 / 1e8 / 50 / 8 | EHP solver |
| `PvpElemental1` / `PvpElemental2` / `PvpNonElemental1` / `PvpNonElemental2` | 0.55 / 150 / 0.57 / 90 | |
| `SpectreBeastDamageFixup` | 1.25 | |

Other character constants set as base mods in `calcs.initModDB` (`src/Modules/CalcSetup.lua:26`) and `initEnv` (`src/Modules/CalcSetup.lua:976+`):

| Mod | Value |
|---|---|
| `FireResistMax`, `ColdResistMax`, `LightningResistMax`, `ChaosResistMax` | 75 |
| `BaseBlockChanceMax`, `BaseSpellBlockChanceMax` | 50 |
| `PowerChargesMax`, `FrenzyChargesMax`, `EnduranceChargesMax` | 3 |
| `MaximumRage` | 30 |
| `MaxLifeLeechRate`, `MaxManaLeechRate` | 20 (% of pool per second) |
| `MaxEnergyShieldLeechRate` | 10 |
| `MaxLifeLeechInstance`, `MaxManaLeechInstance`, `MaxEnergyShieldLeechInstance` | 10 |
| `IgniteStacksMax`, `BleedStacksMax`, `PoisonStacksMax`, `ShockStacksMax`, `ChillStacksMax` | 1 |
| `ImpaleStacksMax` | 5 |
| `AilmentThreshold`, `PoiseThreshold` | 50% of `Life` (`PercentStat`) |
| `ShockBase` | 20 (`BaseShockMagnitude`) |
| `ChillBase` | 30 |
| `CritChanceCap` | 100 |
| `PresenceRadius` | 40 |
| `Life` | `12 * Level + 16` |
| `Mana` | `4 * Level + 30` |
| `Evasion` | 7 |
| `Accuracy` | `6 * Level - 6` |
| `CritMultiplier` | 100 (`base_critical_hit_damage_bonus`) |
| `MonsterPower` | 20 |
| `WarcryCastTime` / `TotemPlacementTime` / `TrapThrowingTime` / `MineLayingTime` | 0.8 / 0.6 / 0.6 / 0.3 s |

Monster lookup tables (`src/Data/Misc.lua:6-14`), indexed by enemy level: `monsterEvasionTable`, `monsterAccuracyTable`, `monsterLifeTable`, `monsterAllyLifeTable`, `monsterDamageTable`, `monsterAllyDamageTable`, `monsterArmourTable`, `monsterAilmentThresholdTable`, `monsterPoiseThresholdTable`.
