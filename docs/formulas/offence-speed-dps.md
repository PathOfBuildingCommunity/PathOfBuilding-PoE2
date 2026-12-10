# Offence: Area, Accuracy, Speed and DPS

Scope: the non-damage half of `calcs.offence` (`src/Modules/CalcOffence.lua`): area of effect, accuracy and chance to hit, attack/cast speed, crossbow reload, hit rate, dual wielding, DPS multipliers, culling, combined DPS, plus skill DoT components, self-hit and parry summaries. Per-hit damage is in [offence.md](offence.md).

Back to [README.md](README.md) for shared notation. MH/OH passes and `combineStat` modes: [offence.md, section 1](offence.md#1-passes-and-output-tables) and [../calcOffence.md](../calcOffence.md).

Contents

1. [Modifier redirection before the passes](#1-modifier-redirection-before-the-passes)
2. [Area of effect](#2-area-of-effect)
3. [Accuracy, chance to hit and block](#3-accuracy-chance-to-hit-and-block)
4. [Attack and cast speed](#4-attack-and-cast-speed)
5. [Crossbow bolts and reload](#5-crossbow-bolts-and-reload)
6. [Hit time and hit rate](#6-hit-time-and-hit-rate)
7. [Dual wielding](#7-dual-wielding)
8. [DPS multipliers](#8-dps-multipliers)
9. [TotalDPS and burst damage](#9-totaldps-and-burst-damage)
10. [Culling strike and reservation DPS](#10-culling-strike-and-reservation-dps)
11. [Skill DoT components](#11-skill-dot-components)
12. [Combined DPS](#12-combined-dps)
13. [Self-hit damage](#13-self-hit-damage)
14. [Parry](#14-parry)
15. [Constants](#15-constants)
16. [Code quirks worth knowing](#16-code-quirks-worth-knowing)

Not covered here: costs (`:2194-2406`), skill duration / cooldown / trap / mine / totem placement (`:410-465`, `:1737-1995`) -> [skills-and-triggers.md](skills-and-triggers.md); ailments and debuffs (`:4993-5980`) -> [ailments.md](ailments.md).

---

## 1. Modifier redirection before the passes

Before any pass runs, `calcs.offence` copies existing modifiers onto other stats when a flag is present (`:748-1114`). Each copy keeps the mod's tags and source; the multiplier `m` is `Max("Improved...") / 100` (default 1).

| Flag | Copies | Lines |
|---|---|---|
| `TransfigurationOfBody/Mind/Soul` | `Damage INC floor(INC Life/Mana/EnergyShield * 0.3)` (attack / all / spell) | `:748-756` |
| `MinionDamageAppliesToPlayer` | minion `Damage INC` * m | `:875-885` |
| `CompanionDamageAppliesToPlayer` | companion-only minion `Damage INC` | `:886-896` |
| `MinionAttackSpeedAppliesToPlayer` | minion attack `Speed INC` * m -> attack `Speed` | `:897-907` |
| `SpellDamageAppliesToAttacks` | spell `Damage INC` * m -> attack (Strength's phys bonus zeroed) | `:908-922` |
| `ThornsDamageApplyToAttackDamage` | every `Damage INC` with `ModFlag.Thorns` -> same value with Thorns removed and `ModFlag.Attack` added | `:925-930` |
| `CastSpeedAppliesToAttacks` | cast `Speed INC` * m -> attack `Speed` | `:932-944` |
| `ProjectileSpeedAppliesToBowDamage` / `...ToProjectileDamage` | `ProjectileSpeed INC` -> `Damage` | `:954-960`, `:998-1004` |
| `WarcryDamageAppliesToSkill` | warcry `Damage` INC and MORE, Warcry keyword removed | `:961-975` |
| `PinBuildupInsteadOfHeavyStunBuildup`, `FreezeBuildupInsteadOfStunBuildup` | `EnemyHeavyStunBuildup` INC/MORE -> `EnemyPinBuildup` / `EnemyFreezeBuildup` | `:976-997` |
| `Claw*AppliesToUnarmed`, `Claw*AppliesToMinions` | claw damage / speed / crit mods -> unarmed or minion | `:1005-1049` |
| `CritChanceIncreasedBy(Uncapped/Overcapped)LightningRes` | `CritChance INC = LightningResistTotal / LightningResist / LightningResistOverCap` | `:1050-1070` |
| `LightRadiusAppliesToAccuracy / AreaOfEffect / Damage` | `LightRadius INC` -> `Accuracy` / `AreaOfEffect` (`floor(value / 2)`) / `Damage` | `:1078-1098` |
| `skillData.arrowSpeedAppliesToAreaOfEffect` | bow `ProjectileSpeed INC` -> `AreaOfEffect INC` | `:1108-1114` |

There is no separate thorns damage calculation in `CalcOffence.lua`; thorns only enters via the redirection above.

## 2. Area of effect

`calcAreaOfEffect` (`:567-685`), run when `skillFlags.area`, `skillData.radius`, or a mine aura (`:1542-1544`); re-run after effects that change area (Seismic Cry `:3620`, ancestral boost `:3383`, `:3798`).

```
incArea, moreArea = calcLib.mods(skillModList, skillCfg, "AreaOfEffect", "AreaOfEffectPrimary")   (incArea = 1 + INC/100)
output.AreaOfEffectMod = calcAreaMod(incArea, moreArea)
radiusMod = calcLib.mod(skillModList, skillCfg, "AreaOfEffectRadius")
baseRadius = skillData.radius + (skillData.radiusExtra or 0) + Sum("BASE", skillCfg, "AreaOfEffect")
output.AreaOfEffectRadius = calcRadius(baseRadius, AreaOfEffectMod, radiusMod)
output.AreaOfEffectRadiusMetres = AreaOfEffectRadius / 10
```

`calcAreaMod` (`:229-235`), mimicking the client's integer stages:

```
basePct  = roundSymmetric(incArea * 100)
finalPct = roundSymmetric(max(0, moreArea) * 100)
pct      = basePct * finalPct / 100, truncated toward zero
AreaMod  = max(0, pct) / 100
```

`calcRadius` (`:242-247`):

```
radiusPct = floor(100 * sqrt(AreaMod))
radiusPct = floor(radiusPct * (radiusMod or 1))
radius    = floor(baseRadius * radiusPct / 100)
```

| Variant | Formula | Lines |
|---|---|---|
| `radiusIsWeaponRange` | `skillData.radius = max(weaponRange1, weaponRange2) + 2` | `:571-580` |
| Secondary radius | same with `AreaOfEffectSecondary`, base `radiusSecondary + radiusExtra` | `:590-603` |
| Tertiary radius | same with `AreaOfEffectTertiary` | `:604-673` |
| Molten Strike tertiary (`projectileSpeedAppliesToMSAreaOfEffect`) | `s = round(round(incSpd * moreSpd, 10), 2)`; `dist = floor((sqrt(R^2 a - r^2 (a - 1)) - r) * s + r)` with `R` = tertiary base, `r` = `radiusSecondary` (deadzone), `a` = tertiary AreaMod | `:254-259`, `:608-617` |
| Random base radius (`radiusTertiaryBaseMargin` = M%) | for deviations `1 - M/100 .. 1 + M/100` step 0.01: `base_i = floor(baseRadius * dev)`; radius = mean of `calcRadius(base_i, ...)` over `2M + 1` samples | `:618-664` |
| Breakpoints (breakdown only) | smallest whole-percent INC / MORE change that changes `calcRadius` (`calcRadiusBreakpoints`) | `:267-293` |

Melee weapon range (`:1515-1541`): `weaponRange = weaponData.range + Sum("BASE", "MeleeWeaponRange") + 10 * Sum("BASE", "MeleeWeaponRangeMetre")`, unarmed `6 + UnarmedRange + 10 * UnarmedRangeMetre`; single-target melee `WeaponRange = min(range MH, range OH, 100) + 2`.

## 3. Accuracy, chance to hit and block

Per pass (`:2708-2826`); `cfg` is the pass cfg.

```
base       = Sum("BASE", cfg, "Accuracy");  baseVsEnemy = Sum("BASE", cfg, "Accuracy", "AccuracyVsEnemy")
inc        = Sum("INC",  cfg, "Accuracy");  incVsEnemy  = Sum("INC",  cfg, "Accuracy", "AccuracyVsEnemy")
more       = More("MORE", cfg, "Accuracy"); moreVsEnemy = More("MORE", cfg, "Accuracy", "AccuracyVsEnemy")   (quirk Q1)
output.Accuracy = max(0, floor(base * (1 + inc/100) * more))                                  (:2726)
accuracyVsEnemy = max(0, floor(baseVsEnemy * (1 + incVsEnemy/100) * moreVsEnemy))             (:2727)
```

Distance penalty (`:2716-2732`), skipped with `modDB:Flag(cfg, "NoAccuracyDistancePenalty")`:

```
enemyDistance = Sum("BASE", nil, "Multiplier:enemyDistance") / 10                  (metres)
d        = clamp(enemyDistance * 10, AccuracyFalloffStart, AccuracyFalloffEnd)      (20 .. 90 units)
modValue = floor(MaxAccuracyRangePenalty * calcLib.mod(skillModList, cfg, "AccuracyPenalty"))   (90 * mod)
penalty  = 1 - (d - 20) / (90 - 20) * modValue / 100
accuracyVsEnemy = floor(accuracyVsEnemy * penalty)
```

At the default modifier, accuracy against the enemy is unchanged at 2 m and multiplied by 0.1 at 9 m or more. With `Condition:OffHandAccuracyIsMainHandAccuracy` the off-hand pass reuses the main-hand values (`:2753-2764`).

Chance to hit from accuracy (`:2766-2779`):

| Case | `output.AccuracyHitChance` |
|---|---|
| Not an attack, or `skillFlags.fakeHit` | 100 |
| `CannotBeEvaded` flag, `skillData.cannotBeEvaded`, or enemy `CannotEvade` (effective mode) | 100 |
| Otherwise | `calcs.hitChance(enemyEvasion, accuracyVsEnemy) * calcLib.mod(skillModList, cfg, "HitChance")` |

```
enemyEvasion = max(round(calcLib.val(enemyDB, "Evasion")), 0)
calcs.hitChance(E, A) = 5                                                  if A < 0
                      = clamp(round(A * 1.25 / (A + E * 0.3) * 100), 5, 100)   (uncapped: max(.., 5))
                                                                           (src/Modules/CalcDefence.lua:33-39)
```

Enemy evasion defaults to the config placeholder `data.monsterEvasionTable[enemyLevel]` (`src/Modules/ConfigOptions.lua:2022`). With `Condition:HitChanceCanExceed100` (and >= 100% at 2 m), `AccuracyHitChanceUncapped` uses the uncapped `hitChance`, and `Multiplier:ExcessHitChance = round(uncapped - 100, 2)` is added for the hand (`:2774-2779`).

Enemy block (`:2820-2829`):

```
enemyBlockChance = max(min(enemyDB:Sum("BASE", cfg, "BlockChance"), 100) - Sum("BASE", cfg, "reduceEnemyBlock"), 0)
                 = 0 if (enemy CannotBlockAttacks and attack) or fakeHit
output.HitChance = AccuracyHitChance * (1 - enemyBlockChance / 100)
```

Also per pass: `skillModList.conditions["<Hand>AccRatingHigherThanMaxLife"] = Accuracy > player Life` (Precise Technique, `:2846-2847`). Attacks combine `AccuracyHitChance`, `HitChance`, `AccuracyHitChanceUncapped` with `AVERAGE` (`:3178-3180`). Crit confirmation uses `AccuracyHitChance` ([offence.md, 8.1](offence.md#81-crit-chance)).

## 4. Attack and cast speed

Per pass (`:2849-3134`). First matching row wins:

| Condition | `output.Time` / `output.Speed` |
|---|---|
| `castTime == 0`, no `castTimeOverride`, not triggered | `Time = 0`, `Speed = 0` |
| `skillData.timeOverride` | `Time = timeOverride`, `Speed = 1 / Time` |
| `skillData.fixedCastTime` | `Time = castTime` |
| triggered with `skillData.triggerTime` | `Time = triggerTime / (1 + INC CooldownRecovery / 100) * max(ActiveSkillsLinkedToTrigger, 1)`; `TriggerTime = Time` |
| triggered with `skillData.triggerRate` | `Speed = triggerRate`; `showAverage = false` |
| otherwise | formula below |

```
attack:  AttackRate *= 1 + skillData.attackSpeedMultiplier / 100           (mutates the pass source, :2876-2878)
         baseTime = castTime / (1 + source.AttackSpeedInc / 100)           if castTimeOverridesAttackTime
                  = (1 / AttackRate + Sum("BASE", cfg, "Speed")) * calcLib.mod(skillCfg, "SkillAttackTime")   if that mod > 0
                  = 1 / AttackRate + Sum("BASE", cfg, "Speed")
other:   baseTime = (castTimeOverride or castTime or 1) + Sum("BASE", cfg, "Speed")
inc  = Sum("INC", cfg, "Speed");  more = More(cfg, "Speed")
Speed = 1 / (baseTime / round((1 + inc/100) * more, 2)
             + Sum("BASE", cfg, "TotalAttackTime") + Sum("BASE", cfg, "TotalCastTime"))   (:2982)
warcry: Speed = 1 / WarcryCastTime
CastRate = Speed
```

Post-adjustments, in order:

| Step | Formula | Lines |
|---|---|---|
| Self-cast (`skillFlags.selfCast`: not totem/trap/mine, not Triggered) | `Speed *= ActionSpeedMod` | `:2986-2990` |
| Channel time | `ChannelTime = max(channelTimeMultiplier / Speed (or * channelTimeOverride), minChannelTime)` | `:2991-2999` |
| Totem | `Speed *= 1 + modDB:Sum("INC", "TotemActionSpeed") / 100` | `:3000-3006` |
| Cooldown (unless `CooldownDoesNotLimitSkillSpeed`) | `Speed = min(Speed, Repeats / Cooldown)` | `:3007-3012` |
| Server tick cap (not Channel) | `Speed = min(Speed, ServerTickRate * Repeats)` | `:3018-3020` |
| Crossbow reload | section 5 | `:3022-3050` |
| Time | `Time = 1 / Speed` (0 if Speed is 0) | `:3051-3055` |

`ActionSpeedMod` (`src/Modules/CalcPerform.lua:1021-1041`): `1 + (max(-TemporalChainsEffectCap, INC TemporalChainsActionSpeed) + INC ActionSpeed) / 100`, floored at `MinimumActionSpeed / 100` and capped by `MaximumActionSpeedReduction`.

`output.Repeats = 1 + Sum("BASE", "RepeatCount")` when the skill is an Attack or Spell and not Instant / Channel / Triggered / Retaliation / NonRepeatable and not `CannotRepeat` (`:1130-1139`).

Trauma (sustainable stacks, `:2894-2976`), with `rate0 = 1/baseTime * ActionSpeedMod * more`:

```
traumaRate = (1 + min(ExtraTrauma, 100)/100) * HitChance/100 * rate0 / Repeats
trauma     = traumaRate * (1 + inc/100) / (1/duration - traumaRate * INC SpeedPerTrauma / 100)
invalid (trauma < 0, or INC SpeedPerTrauma * trauma pushes the rate past ServerTickRate * Repeats)
    -> trauma = (1 + min(ExtraTrauma, 100)/100) * HitChance/100 * ServerTickRate * duration
dual wield: trauma / 2
```

`inc` here excludes the config-set trauma stacks' own speed. The resulting `Multiplier:SustainableTraumaStacks` seeds `Multiplier:TraumaStacks` when not configured.

## 5. Crossbow bolts and reload

Bolt skills (`CrossbowSkill`, not Grenade / CrossbowAmmoSkill) inherit cost, `CrossbowBoltCount` and `ReloadSpeed` from the matching ammo skill of the same gem (`calcCrossbowAmmoStats`, `:381-408`, applied `:1275-1280`); bolt count is at least 1.

```
reloadTime = weaponData1.ReloadTime / calcLib.mod(skillModList, skillCfg, "ReloadSpeed", "Speed")      (:368-376)
FiringRate = Speed (from section 4)
EffectiveBoltCount = BoltCount / (1 - ChanceToNotConsumeAmmo/100)     (infinite at >= 100)
ChanceToReloadInstantly = min(Sum("BASE", "InstantReloadChance"), 100)
TotalFiringTime     = EffectiveBoltCount / FiringRate                  (0 at >= 100% not consume)
EffectiveReloadTime = reloadTime * (1 - ChanceToReloadInstantly/100)
Speed = FiringRate                                                     if ChanceToNotConsumeAmmo >= 100
      = EffectiveBoltCount / (TotalFiringTime + EffectiveReloadTime)   otherwise           (:3022-3039)
Multiplier:BoltsReloadedPast{Six,Eight}Seconds = BoltCount * {6,8} / (TotalFiringTime + EffectiveReloadTime)   (:3042-3049)
```

Attack-speed modifiers therefore also speed up reloading (`"Speed"` in `calcLib.mod`). Crossbow stats combine with `AVERAGE` (`:4786-4820`) and crossbow skills always show DPS, not average damage.

## 6. Hit time and hit rate

Per pass (`:3135-3160`), and again for attacks after combining (`:3250-3267`):

| Condition | `HitTime` | `HitSpeed` |
|---|---|---|
| `hitTimeOverride` (not `triggeredOnDeath`) or `maxHitRatePerEnemy` | `max(hitTimeOverride, maxHitRatePerEnemy)` | `1 / HitTime` |
| `hitTimeMultiplier` and `Time` | `Time * hitTimeMultiplier`, floored at `minChannelTime` for channel-release skills | triggered with cooldown: `1 / max(HitTime, Cooldown)`; cooldown (not channel-release): `1 / (HitTime + Cooldown)`; else `1 / HitTime` (attack combine: `min(1/HitTime, ServerTickRate)`) |

Brands: `BrandTicks = floor(Duration * HitSpeed)` unless `UnlimitedBrandDuration` (`:3145-3147`). Wherever a rate is needed below, `rate = HitSpeed or Speed` (the global output's value).

```
hitRate = HitChance / 100 * rate * DpsMultiplier          (:4087; used for culling, leech, on-hit gains)
```

## 7. Dual wielding

| Stat | Combination | Lines |
|---|---|---|
| `Speed` | `HARMONICMEAN`: `2 / (1/MH + 1/OH)`; `UseOffhandAttackSpeed` takes OH only | `:3181`, `:3194-3202` |
| `HitSpeed`, `HitTime`, `TriggerTime` | `OR` | `:3182-3184` |
| `AverageDamage`, `TotalDPS`, `DpsMultiplier`, leech / on-hit stats | `DPS`: `MH + OH`, halved unless `combinesHitsWhenDualWielding` | `:4753-4784` |

- `skillData.doubleHitsWhenDualWielding` with both weapons: `DPS MORE 100` (x2) (`:1288-1290`), so after the halving in `DPS` mode the result equals `MH + OH`.
- `combinesHitsWhenDualWielding`: no halving; crit chance combines with `CRIT` mode (`MH + OH - MH*OH/100`).
- Otherwise the skill alternates weapons: average of both hands.

## 8. DPS multipliers

```
output.DpsMultiplier = (skillData.dpsMultiplier or 1) * calcLib.mod(skillModList, skillCfg, "DPS")    (:4073)
if skillData.triggerOverlapsDuration and triggerRate and Duration:
    TriggerOverlaps = triggerRate * Duration;  DpsMultiplier *= TriggerOverlaps                     (:4075-4085)
quantityMultiplier = max(Sum("BASE", skillCfg, "QuantityMultiplier"), 1)                           (:3313-3316)
```

Sources of `DPS` MORE mods added inside `calcs.offence`:

| Source | Value added | Lines |
|---|---|---|
| Barrage, `BarrageRepeats > 0` | `DPS MORE (1 + BarrageRepeats) * calcLib.mod("BarrageRepeatDamage")` | `:1117-1119` |
| Sequential projectiles (Barrageable + `SequentialProjectiles`) | `extra = (ProjectileCount + 2*TwoAdditionalProjectilesChance/100 + SurpassingProjectileChance/100 - 1) * More("ProjectileCount")`; if > 0: `SkillAttackTime MORE = penalty * extra` (penalty `BarrageAttackTimePenalty`, default 100) and `DPS MORE = ProjectileCount + 2*TwoAdditionalProjectilesChance/100 + SurpassingProjectileChance/100` | `:1120-1128` |
| Trap/mine with repeats | `DPS MORE (Repeats - 1) * 100` | `:1230-1232` |
| Grenade | `DPS MORE min(GrenadeActivateTwice, 100)` (added to `modDB`) | `:1282-1285` |
| Dual-wield double hits | `DPS MORE 100` | `:1288-1290` |
| Damage seals, max unleash | `DPS MORE SealMax * calcLib.mod("SealRepeatPenalty") * 100`; `hitTimeOverride = max(TimeMaxSeals, totalCastSpeed * 1.1)` | `:1304-1310` |
| Damage seals, average | `DPS MORE round(1 / SealCooldown / (totalCastSpeed * 1.1) * calcLib.mod("SealRepeatPenalty") * 100, 2)` | `:1311-1313` |
| Only final repeat (`repeatMode FINAL` or `OnlyFinalRepeat`) | `DPS MORE -100 / Repeats` | `:3163-3165` |
| Ruthless, mode `MAX` | `DPS MORE -100 + 100 / RuthlessBlowMaxCount` | `:3681-3686` |

Seal values: `totalCastSpeed = calcLib.mod("Speed") / castTime`; `SealCooldown = castTime * Sum("BASE", "SealGainFrequency") / calcLib.mod("SealGainFrequency") / 100`; `SealMax = Sum("BASE", "SealCount")`; `TimeMaxSeals = SealCooldown * SealMax` (`:1294-1297`). Area seals add `AreaOfEffect INC` instead (`:1315-1324`).

Repeat modifiers (`:1140-1234`, skipped when `repeatMode == "NONE"`). `R = Repeats`; values are converted into ordinary `AreaOfEffect` INC / `Damage` MORE / `DoubleDamageChance` BASE mods:

| Mod | `AVERAGE` mode | other modes |
|---|---|---|
| `RepeatAreaOfEffect` INC | `v * (R - 1) / R` | `v` |
| `RepeatFinalAreaOfEffect` INC | `v / R` | `v` |
| `RepeatPerRepeatAreaOfEffect` INC | `v * (R - 1) / 2` | `v * (R - 1)` |
| `RepeatFinalDoubleDamageChance` BASE | `v / R` | `v` |
| `RepeatFinalDamage` MORE | `v / R` (unless `OnlyFinalRepeat`) | `v` |
| `RepeatPerRepeatDamage` MORE | `v*(R-1)/2`, or with final-damage mods `((100 + v(R-2)/2)(R-1) + (100 + v(R-1)) * F) / (R + ΣFinal/100) - 100` | `v * (R - 1)` |
| `Repeat{One,Two,Three}Damage` MORE | one combined mod `(Σv / R + 100) / (1 + ΣFinal / R / 100) - 100` | applied when that repeat number equals `R` |

`F` is the product of `(1 + RepeatFinalDamage/100)`. `FinalRepeatSumsDamage` adds `Damage MORE (100R + ΣFinal) / (1 + ΣFinal/100) - 100` (`:1225-1229`).

Not DPS multipliers in this file: `output.TotemsSummoned` (`:1939`) and minion counts are not multiplied into `TotalDPS`; minion DPS is computed on the minion actor. `skillData.summonSpeed = SummonedMinionsPerCast * rate * DpsMultiplier` (`:4928-4930`), with `SummonedMinionsPerCast = max(floor(calcLib.val("MinionPerCastCount")), 1)` (`:1423-1426`).

## 9. TotalDPS and burst damage

Per pass (`:4596-4601`), then combined with `DPS` mode for attacks:

```
output.AverageDamage = AverageHit * HitChance / 100
output.TotalDPS      = AverageDamage * rate * DpsMultiplier * quantityMultiplier
AverageBurstHits     = skillData.averageBurstHits or Repeats (if > 1) or SealMax (damage seal) or 1   (:2702-2706, :1300)
repeatPenalty        = calcLib.mod("SealRepeatPenalty") for damage seals (not NoRepeatBonuses), else 1
AverageBurstDamage   = AverageDamage + AverageDamage * (AverageBurstHits - 1) * repeatPenalty           (:4598-4599)
ShowBurst            = AverageBurstHits > 1
```

`skillData.showAverage` switches the headline to `AverageDamage` (`DisplayDamage`, `:4876-4882`). Showing average is disabled when the skill has a self-cast cooldown, `maxHitRatePerEnemy` or `hitTimeOverride` (`:3013-3017`), for `triggerRate` triggers, and for crossbow skills.

## 10. Culling strike and reservation DPS

`:4089-4123`. Enemy rarity is `Unique` (enemy `Condition:Unique`), `Rare` (`Condition:RareOrUnique`), else `Normal`.

```
criticalCull = Override(cfg, "CriticalCullPercent") or (Flag CritCanCull ? CullingStrike<rarity>Threshold : 0)
if criticalCull > 0: criticalCull = min(criticalCull, criticalCull * (1 - (1 - c)^hitRate))
regularCull  = Override(cfg, "CullPercent") or (Flag CanCull ? CullingStrike<rarity>Threshold : 0)
CullPercent  = max(criticalCull, regularCull) * (1 + Sum("INC", cfg, "CullPercent") / 100)    (0 for fakeHit)
CullMultiplier = 100 / (100 - CullPercent)
ReservationDpsMultiplier = 100 / (100 - enemyDB:Sum("BASE", nil, "LifeReservationPercent"))
```

## 11. Skill DoT components

`:6078-6220` (ailment DoTs are in [ailments.md](ailments.md)). `dotCfg` = skill cfg with `ModFlag.Dot`, the Hit keyword removed, and Area / Projectile / Spell / Attack / Hit flags removed unless `skillData.dotIs<X>`; `dotTakenCfg` additionally drops Spell.

```
base  = skillData.<T>Dot (0 if not canDeal)
inc   = Sum("INC", dotTypeCfg, "Damage", "<T>Damage", [ele] "ElementalDamage")
more  = More(dotTypeCfg, same names)
mult  = Override(dotTypeCfg, "DotMultiplier") or Sum("BASE", "DotMultiplier") + Sum("BASE", "<T>DotMultiplier")
aura  = calcLib.mod("AuraEffect") * calcLib.mod("Magnitude")      (Aura skills that are not RemoteMined)
effMult [effective] = (1 - resist/100) * (1 + takenInc/100) * takenMore
    resist: Physical = clamp(PhysicalDamageReduction, 0, EnemyPhysicalDamageReductionCap); else calcResistForType
    taken: DamageTaken, DamageTakenOverTime, <T>DamageTaken, <T>DamageTakenOverTime (+ ElementalDamageTaken)
output.<T>Dot = base * (1 + inc/100) * more * (1 + mult/100) * (aura or 1) * effMult
TotalDotInstance = min(Σ <T>Dot, DotDpsCap)
TotalDot = min(TotalDotInstance * speed * Duration * DpsMultiplier * quantityMultiplier, DotDpsCap)   if DotCanStack
         = 0 (value moved to BurningGroundDPS / CausticGroundDPS / CorruptingBloodDPS)               if dotIs<Ground>
         = TotalDotInstance                                                                           otherwise
```

`speed` is `MineLayingSpeed` / `TrapThrowingSpeed` for mine/trap keyword DoTs, else `Speed`. `DropsBurningGround` (`:6050-6076`) uses the player `modDB` with Fire DoT names in the same shape.

## 12. Combined DPS

`:6303-6331`, `:6396-6472`:

```
baseDPS = showAverage ? AverageDamage : TotalDPS
CombinedDPS = CombinedAvg = baseDPS
WithDotDPS = baseDPS + TotalDot                                           (if skillFlags.dot)
With<Ailment>DPS = baseDPS + Total<Ailment>DPS / <Ailment>DPS / <Ailment>Damage   (Bleed, Poison, Ignite)
CombinedDPS += ImpaleDPS                                                  (dormant, see offence.md 13)
TotalDotDPS = min(TotalDot + (TotalPoisonDPS or PoisonDPS) + CausticGroundDPS + (TotalIgniteDPS or IgniteDPS)
                  + BurningGroundDPS + (TotalBleedDPS or BleedDPS) + CorruptingBloodDPS + DecayDPS, DotDpsCap)
if not showAverage: CombinedDPS += TotalDotDPS
bestCull       = max(1, CullMultiplier)
CullingDPS     = CombinedDPS * (bestCull - 1)
ReservationDPS = CombinedDPS * (ReservationDpsMultiplier - 1)
CombinedDPS    = CombinedDPS * bestCull * ReservationDpsMultiplier
```

`CombinedAvg` (average-damage skills) adds the ailment `Damage` values instead. Monster explosions report `CombinedAvgToMonsterLife = CombinedAvg / monsterLife * 100` and `AverageHitToMonsterLifePercentage` (`:4590-4595`, `:6329-6331`). A disabled skill sets `CombinedDPS = 0` and returns early (`:551-555`).

## 13. Self-hit damage

`:105-139`, `:6267-6301`. `output.SelfHitDamage` sums the `selfHitHandlers` results; each passes its raw damage to `calcs.applyDmgTakenConversion` (`src/Modules/CalcDefence.lua:367`, see [defence.md](defence.md)).

| Handler | Raw damage | Result |
|---|---|---|
| Heartbound Loop (only for Summon Skeletons) | `Σ HeartboundLoopSelfDamage.baseDamage` (damage type of the last entry) | taken * `SummonedMinionsPerCast` |
| Trauma (`HasTrauma`) | Physical `TraumaSelfDamageTakenLife * max(Multiplier:TraumaStacks, 1)` | taken |

## 14. Parry

`:6332-6395`. Breakdown values only; the debuff's damage effect is applied in `CalcPerform`.

```
ParryDebuffMagnitudeMod = calcLib.mod(skillCfg, "ParryDebuffMagnitude")     (output only when base magnitude exists and mod ~= 1)
ParryDebuffDuration     = skillData.parryDebuffDuration * calcLib.mod("ParryDebuffDuration") * calcBuffExpirationMult(enemyDB)
calcBuffExpirationMult  = 1 / max(BuffExpirationSlowCap, calcLib.mod(enemyDB, cfg, "BuffExpireFaster"))   (:448-450)
ParryRangeNonProj = skillData.parryRangeNonProj * calcLib.mod("ParryRangeNonProj")
ParryRangeProj    = skillData.parryRangeProj    * calcLib.mod("ParryRangeProj")
```

## 15. Constants

| Name | Value | Source |
|---|---|---|
| `data.misc.ServerTickRate` | `1 / 0.033` (about 30.3 actions/s) | `src/Modules/Data.lua:241` |
| `data.misc.AccuracyFalloffStart` / `End` | 20 / 90 (units of 0.1 m) | `src/Modules/Data.lua:258-259` |
| `data.misc.MaxAccuracyRangePenalty` | 90 (`-accuracy_rating_+%_final_at_max_distance_scaled`, -90) | `src/Modules/Data.lua:260`, `src/Data/Misc.lua:205` |
| `calcs.hitChance` | `A * 1.25 / (A + 0.3 E)`, clamp 5..100 | `src/Modules/CalcDefence.lua:37-38` |
| `data.misc.DotDpsCap` | 35791394 (`(2^31 - 1) / 60`) | `src/Modules/Data.lua:269` |
| `data.misc.BuffExpirationSlowCap` | 0.25 | `src/Modules/Data.lua:245` |
| `CullingStrike{Normal,Magic,Rare,Unique}Threshold` | 35 / 20 / 10 / 5 (Magic unused by the rarity lookup) | `src/Data/Misc.lua:105-108` |
| Unarmed weapon | `AttackRate = 1.65`, `PhysicalMin = 2`, `PhysicalMax` 5-8 by class | `src/Modules/Data.lua:626-634` |
| `data.misc.TemporalChainsEffectCap` | 75 | `src/Modules/Data.lua:244` |

## 16. Code quirks worth knowing

| # | Location | Behaviour |
|---|---|---|
| Q1 | `:2713-2714` | `More("MORE", cfg, "Accuracy")` passes `"MORE"` as the cfg, so MORE accuracy is evaluated with flags 0 and no pass cfg (also see [offence.md](offence.md#15-code-quirks-worth-knowing)). |
| Q2 | `:2716` | `Sum(...) / 10 or 25`: `Sum` always returns a number, so the 25 m fallback is never used (default distance comes from the config multiplier). |
| Q3 | `:1119`, `:1126` | Barrage `DPS MORE` values are counts/multipliers (`(1 + repeats) * mod`, `projectiles`) passed where `More` expects a percentage. |
| Q4 | `:1310`, `:1320` | Seal max-unleash `hitTimeOverride = max(TimeMaxSeals, totalCastSpeed * 1.1)` compares a time with a rate. |
| Q5 | `:3205-3210` | Breakdown text for `combinesHitsWhenDualWielding` shows `1 / (1/MH + 1/OH)`, but `Speed` is the harmonic mean `2 / (1/MH + 1/OH)`. |
| Q6 | `:6285` | Forbidden Rite self-hit loop uses `ipairs` over a string-keyed table, so `FRDamageTaken` is never added to `SelfHitDamage`. |
