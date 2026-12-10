# Offence: Hit Damage

Scope: how `calcs.offence` (`src/Modules/CalcOffence.lua`) turns base damage into per-hit damage against the enemy: base damage sources, conversion and gain, damage modifiers, critical hits, average hit, and enemy mitigation (resistance, penetration, exposure, armour, damage taken). Speed, accuracy, hit rate and DPS combination are in [offence-speed-dps.md](offence-speed-dps.md).

Back to [README.md](README.md) for shared notation (`Sum`, `INC`, `More`, `calcLib.mod`, `Override`, `Flag`).

Contents

1. [Passes and output tables](#1-passes-and-output-tables)
2. [Damage types and order](#2-damage-types-and-order)
3. [Base damage sources](#3-base-damage-sources)
4. [Conversion and gain tables](#4-conversion-and-gain-tables)
5. [Summed base damage per type](#5-summed-base-damage-per-type)
6. [calcDamage: applying INC / MORE](#6-calcdamage-applying-inc--more)
7. [Hit multipliers (double/triple damage, exerts)](#7-hit-multipliers-doubletriple-damage-exerts)
8. [Critical hits](#8-critical-hits)
9. [Average per-type hit and lucky damage](#9-average-per-type-hit-and-lucky-damage)
10. [Enemy mitigation](#10-enemy-mitigation)
11. [Average hit](#11-average-hit)
12. [Leech and gain on hit (from hit damage)](#12-leech-and-gain-on-hit-from-hit-damage)
13. [Impale](#13-impale)
14. [Constants](#14-constants)
15. [Code quirks worth knowing](#15-code-quirks-worth-knowing)

Rounding helpers used below (`src/Modules/Common.lua`): `round(x) = floor(x + 0.5)`, `round(x, d)` rounds to `d` decimals, `roundSymmetric` rounds half away from zero, `floor(x, d)` floors to `d` decimals (with a `+0.0001` epsilon).

---

## 1. Passes and output tables

The full contributor explanation is in [../calcOffence.md](../calcOffence.md). Summary of what the formulas below rely on:

| Skill kind | Passes (`passList`, `src/Modules/CalcOffence.lua:2516-2599`) | `source` of base damage / crit / attack rate | Per-pass `output` |
|---|---|---|---|
| Attack | `Main Hand` if `skillFlags.weapon1Attack`, `Off Hand` if `skillFlags.weapon2Attack` | copy of `actor.weaponData1` / `actor.weaponData2` (unarmed: `data.unarmedWeaponData[classId]`, `:2529-2531`, `:2559-2561`) | `output.MainHand`, `output.OffHand` |
| Everything else | single `Skill` pass | `skillData` | `output` (global) |

- Per-pass overrides of the weapon copy: `WeaponBaseCritChance` override (`:2521`, `:2538-2540`), `skillData.CritChance` (`:2541-2543`), Facebreaker one-hand-mace damage (`:2532-2537`), `skillData.setOffHand*Min/Max` (`:2568-2579`), `skillData.attackTime` -> `AttackRate = 1000 / attackTime` (`:2580-2582`).
- After each pass loop, `combineStat(stat, mode)` (`:2601-2688`) merges MH/OH into the global output:

| Mode | Result (only when both weapons attack; otherwise `MH or OH`) |
|---|---|
| `OR` | `MH or OH` |
| `ADD` | `MH + OH` |
| `AVERAGE` | `(MH + OH) / 2` |
| `CRIT` | `combinesHitsWhenDualWielding`: `MH + OH - MH * OH / 100`; else `(MH + OH) / 2` |
| `HARMONICMEAN` | `2 / (1/MH + 1/OH)`, `0` if either is 0 |
| `CHANCE` | weighted by `stat_chance * HitChance` of each hand |
| `CHANCE_AILMENT` | max/min instance weighted by stack fraction (see [ailments.md](ailments.md)) |
| `DPS` | `MH + OH`, then `/ 2` unless `skillData.combinesHitsWhenDualWielding` |

## 2. Damage types and order

- `dmgTypeList = {"Physical", "Lightning", "Cold", "Fire", "Chaos"}` (`:35`). Every per-type loop (conversion, base damage, hit damage) iterates in this order. The code does not restrict conversion direction; the order only fixes iteration.
- `isElemental = {Fire, Cold, Lightning}` (`:32`).
- Bit flags (`:36-46`): Physical `0x01`, Lightning `0x02`, Cold `0x04`, Fire `0x08`, Elemental `0x0E`, Chaos `0x10`.
- `canDeal[type] = not Flag(skillCfg, "DealNo"..type, "DealNoDamage")` (`:2427-2430`). A type that cannot be dealt produces 0 hit damage (`:4237`).

## 3. Base damage sources

Per pass, per type (`:4151-4181`):

```
baseMultiplier = grantedEffectLevel.baseMultiplier or skillData.baseMultiplier or 1
addedMin  = Sum("BASE", cfg, "<T>Min") + enemyDB:Sum("BASE", cfg, "Self<T>Min")
addedMax  = Sum("BASE", cfg, "<T>Max") + enemyDB:Sum("BASE", cfg, "Self<T>Max")
addedMult = calcLib.mod(skillModList, cfg, "Added<T>Damage", "AddedDamage")
output.<T>MinBase = (source.<T>Min + source.<T>BonusMin + addedMin * addedMult) * baseMultiplier
output.<T>MaxBase = (source.<T>Max + source.<T>BonusMax + addedMax * addedMult) * baseMultiplier
```

No rounding at this step.

| Term | Where it comes from |
|---|---|
| `source.<T>Min/Max` | Attacks: weapon damage (`weaponData`). Spells/other: `skillData.<T>Min/Max`, set by gem stats such as `spell_minimum_base_fire_damage` -> `skill("FireMin")` (`src/Data/SkillStatMap.lua:59`). |
| `source.<T>BonusMin/Max` | Corpse/self explosions: `monsterLife * (corpseExplosionLifeMultiplier or selfFireExplosionLifeMultiplier)` (`:2411-2416`), `monsterLife = skillData.corpseLife or data.monsterLifeTable[enemyLevel] or 100`. `monsterExplode` skills instead set `skillData.<T>Min = Max = EffectiveExplodePercentage * monsterLife / 100` (`:2417-2424`). |
| `addedMin/Max` | Flat added damage mods (`<T>Min`/`<T>Max` BASE). Added damage "per stat" is the same mod with a `PerStat` tag (`src/Modules/ModParser.lua:1591-1594`), so it sums identically. |
| `addedMult` | Added-damage effectiveness. Fed by `AddedDamage` MORE (`added_damage_+%_final`, `active_skill_added_damage_+%_final`, `src/Data/SkillStatMap.lua:1115-1120`) and per-type `Added<T>Damage`. `skillData.damageEffectiveness` is not read by `CalcOffence.lua`. |
| `baseMultiplier` | Attack skill "base damage" multiplier (`skill("baseMultiplier")`, `src/Data/SkillStatMap.lua:2282`). |

Extra base damage injected as `<T>Min`/`<T>Max` BASE mods before the passes (all `m_floor`ed, flagged `ModFlag.Spell`):

| Mechanic | Value per type | Lines |
|---|---|---|
| Battlemage | `floor(weaponData1.<T> * (Max("MainHandWeaponDamageAppliesToSpells") or 100) / 100)` | `:794-801` |
| Spellblade | `floor(weaponData<n>.<T> * OneHandWeaponDamageAppliesToSpells / 100 * (0.6 if off-hand weapon exists else 1))` for MH and OH; requires one-handed melee MH | `:806-819` |
| Spellslinger (`gainPercentBaseWandDamageToSpells`) | `floor(avg(wand MH, wand OH) * pct / 100)` (or the single wand) | `:1235-1253` |
| Dagger detonation (`gainPercentBaseDaggerDamageToSpells`) | same shape with daggers | `:1254-1272` |
| Sacrificial Zeal | `floor(ManaCost * multiplier)` Physical | `:2402-2406` |
| Energy Blade | replaces weapon `<T>Min/Max` with base item damage + `floor(Sum("BASE", "EnergyBladeMin<T>") * calcLib.mod("EnergyBladeDamage"))`; `AttackRate *= calcLib.mod("EnergyBladeAttackSpeed")` | `:775-790` |
| Parent main-hand damage ("Watch How I Do It") | `PercentStat` mod of parent `<T>MinOnWeapon 1` | `:821-835` |

## 4. Conversion and gain tables

### 4.1 `processDamageConversion` (`:70-103`)

For one source type `from`, for every `to` in `dmgTypeList`:

| Call | Mod names summed (`Sum("BASE", skillCfg, ...)`, clamped `>= 0`) |
|---|---|
| skill conversion (`skill = true`) | `SkillDamageConvertTo<to>`, `Skill<from>DamageConvertTo<to>` |
| global conversion | `DamageConvertTo<to>`, `<from>DamageConvertTo<to>`, `ElementalDamageConvertTo<to>` (if `from` elemental), `NonChaosDamageConvertTo<to>` (if `from` ~= Chaos) |

```
conv[to] = value / 100;  total = sum of values
if total > 100: conv[to] *= 100 / total; total = 100      (:94-100)
```

### 4.2 Building `activeSkill.conversionTable` (`:2433-2513`)

1. Initialise `conversionTable[from][to] = 0` (`:2437-2443`).
2. Skill conversion (`:2446-2452`): `conversionTable[from][to] = skillConv[to]`, `conversionTable[from].mult = 1 - min(skillTotal / 100, 1)` (unconverted fraction).
3. Global conversion (`:2455-2500`), applied simultaneously per `from`:
   - Unconverted remainder: if `mult > 0` and global total `G > 0`: `mult' = mult * (1 - G/100)`, and `+ mult * globalConv[to]` into each `to`.
   - Skill-converted portions: for each `to` with skill amount `a > 0`, the global conversion of type `to` (total `G_to`) applies: `conversionTable[from][to] = a * (1 - G_to/100)`, and `+ a * globalConv_to[to2]` into each `to2`.
4. Whole-percent rounding (`:2502-2511`): every destination becomes `round(amount * 100) / 100`; `mult = 1 - min(sum of rounded / 100, 1)`.

Only one skill step and one global step exist; damage moved by global conversion is not converted again.

### 4.3 Gain table (`:4125-4148`, rebuilt inside each damage pass)

```
globalGain = max(Sum("BASE", skillCfg, "DamageAs<to>", "DamageGainAs<to>",
                 "<from>DamageAs<to>", "<from>DamageGainAs<to>",
                 [elemental] "ElementalDamageAs<to>", "ElementalDamageGainAs<to>",
                 [non-chaos] "NonChaosDamageAs<to>", "NonChaosDamageGainAs<to>"), 0)
skillGain  = max(Sum("BASE", skillCfg, "SkillDamageGainAs<to>", "Skill<from>DamageGainAs<to>",
                 [elemental] "SkillElementalDamageGainAs<to>", [non-chaos] "SkillNonChaosDamageGainAs<to>"), 0)
gainTable[from][to] += (globalGain + skillGain) / 100
```

- No cap on gains.
- `Flag(skillCfg, "DamageGainIsOnlyCold")`: every gain is redirected into `gainTable[from].Cold`.
- Random-element gains/conversions (`DamageGainAsRandom`, `PhysicalDamageGainAsRandom`, `PhysicalDamageConvertToRandom`, `PhysicalDamageGainAsColdOrLightning`) are expanded beforehand (`:1338-1398`) by config `physMode`: `AVERAGE` splits the value `/3` across Fire/Cold/Lightning (`/2` across Cold/Lightning for the ColdOrLightning mod); `FIRE`/`COLD`/`LIGHTNING` put the full value on that element.
- Uptime-scaled Infernal Cry adds `DamageGainAsFire = InfernalExtraFireDamage * uptime / 100` for melee (`:3507-3511`).

## 5. Summed base damage per type

`:4183-4213`, using the helpers at `:141-175`:

```
converted<T> = Σ_other output.<other>MinBase * conversionTable[other][T]                    (calcConvertedDamage, :141)
gained<T>    = Σ_other (output.<other>MinBase * conversionTable[other].mult + converted<other>)
                       * gainTable[other][T]                                                (calcGainedDamage, :158)
output.<T>SummedMinBase = <T>MinBase * conversionTable[T].mult + converted<T> + gained<T>
```

(same for Max). Gain is taken from the source type's post-conversion amount (its unconverted remainder plus what was converted into it), and gained damage is not gained again.

## 6. `calcDamage`: applying INC / MORE

`calcDamage(activeSkill, output, cfg, breakdown, damageType, typeFlags, convDst)` (`:178-223`), called once per type and crit pass with `typeFlags = 0` (`:4238`).

```
typeFlags = typeFlags | flag(T)                                   (:181)
if SummedMinBase == 0 and SummedMaxBase == 0: return 0, 0         (:189-200)
modNames  = damageStatsForTypes[typeFlags]                        (:203, table built at :54-64)
inc  = 1 + Sum("INC", cfg, modNames...) / 100
more = More(cfg, modNames...)
min  = round(SummedMinBase * inc * more * More(cfg, "Min<T>Damage"))   (:221)
max  = round(SummedMaxBase * inc * more * More(cfg, "Max<T>Damage"))   (:222)
```

`damageStatsForTypes[flags]` = `"Damage"` plus `"<X>Damage"` for every entry of `order = {Physical, Lightning, Cold, Fire, Elemental, Chaos}` whose flag overlaps `flags`. With `typeFlags = 0` the sets are:

| Type | Modifier names |
|---|---|
| Physical | `Damage`, `PhysicalDamage` |
| Lightning / Cold / Fire | `Damage`, `<T>Damage`, `ElementalDamage` |
| Chaos | `Damage`, `ChaosDamage` |

Converted or gained damage is therefore scaled only by modifiers of its final type; the inherited-source-type mechanism (non-zero `typeFlags`) and `convDst` are unused by the current call site. `addMin`/`addMax` inside `calcDamage` are always 0.

`cfg.skillCond["CriticalStrike"]` is `true` during the crit pass (`:4228`), so conditional "on crit" damage mods enter here.

## 7. Hit multipliers (double/triple damage, exerts)

Per pass (`:4050-4071`, `:4270-4281`):

```
TripleDamageChanceOnCrit = min(Sum("BASE", "TripleDamageChanceOnCrit"), 100)
TripleDamageChance       = min(Sum("BASE", "TripleDamageChance"), 100)              (see quirk Q2)
TripleDamageEffect       = 2 * TripleDamageChance / 100
DoubleDamageChanceOnCrit = min(Sum("BASE", "DoubleDamageChanceOnCrit"), 100)
DoubleDamageChance = min(Sum("BASE", "DoubleDamageChance")
                         + [effective] enemyDB:Sum("BASE", "SelfDoubleDamageChance")
                         + DoubleDamageChanceOnCrit * CritChance / 100, 100)
  + Intimidating Cry uptime (or 100 with Condition:WarcryMaxHit)                     (:4060-4064)
if TripleDamageChance > 0: DoubleDamageChance = max(DD - TD * DD / 100, 0)          (:4067-4069)
DoubleDamageEffect = DoubleDamageChance / 100
ScaledDamageEffect = 1 + DoubleDamageEffect + TripleDamageEffect

allMult = ScaledDamageEffect * FistOfWarDamageEffect * AncestralCallDamageEffect
        * AncestralEmpowermentDamageEffect * AncestralEmpowermentCombinedDamageEffect
        * (MaxOffensiveWarcryEffect if Condition:WarcryMaxHit else OffensiveWarcryEffect)
crit pass: allMult *= CritMultiplier
hitMin = calcDamage_min * allMult;  hitMax = calcDamage_max * allMult
```

Warcry / ancestral-boost effects (`:3447-3811`, only with `env.mode_buffs` / `env.mode_combat`):

| Output | Formula |
|---|---|
| `<Cry>UpTimeRatio` | `min(100, min((exerts / Speed) / (cooldown + castTime), 1) * 100 * storedUses)` (`:3468-3470`, same shape for each cry) |
| `RallyingAvgDmg` | `min(Multiplier:NearbyAlly, 5) * RallyingExertMoreDamagePerAlly / 100` (`:3580`) |
| `RallyingHitEffect` | `1 + RallyingAvgDmg * RallyingUpTimeRatio / 100`; feeds `OffensiveWarcryEffect` (`:3589-3599`) |
| `IntimidatingAvgDmg` | `2 * (1 - ddChance / 100)`; feeds only the theoretical effects (`:3535-3556`) |
| `<Boost>DamageEffect` (Fist of War, Ancestral Call, Ancestral Empowerment) | avg: `1 + AncestralBoostMoreDamage/100 * UptimeRatio/100`; max: `1 + AncestralBoostMoreDamage/100`; uptime `min((1/Speed) / Cooldown, 1) * 100` (Empowerment fixed 50) (`:3354-3386`) |
| Empowered / boosted attacks | `Damage INC = EmpoweredIncrease * ExertedAttackUptimeRatio / 100` and `AncestralBoostDamage`/`AncestralBoostAreaOfEffect` INC scaled by `BoostedAttackUptimeRatio` (`:3753-3811`) |

Uptime and cooldown/cast-time helpers (`calcSkillCooldown`, `calcWarcryCastTime`, `calcSkillDuration`) are documented in [skills-and-triggers.md](skills-and-triggers.md).

## 8. Critical hits

Per pass, `:3819-4048`.

### 8.1 Crit chance

| Case | Result |
|---|---|
| `Flag(cfg, "NeverCrit")` | `CritChance = 0`, `CritMultiplier = 0`, `CritEffect = 1` (`:3821-3826`) |
| `SpellSkillsCannotDealCriticalStrikesExceptOnFinalRepeat` | 0 without repeats; with `...AlwaysDealCriticalStrikesOnFinalRepeat`: `100 / Repeats` (repeatMode `AVERAGE`), `100` (`FINAL`), `0` (`None`) (`:3827-3853`) |
| `Override(cfg, "CritChance") == 100` | 100 (`:3875-3878`) |

Otherwise:

```
critOverride = Override(cfg, "CritChance")   (or parent / party-member MH crit, :3857-3861)
baseCrit = Override(cfg, "CritChanceBase")
        or weaponData1.CritChance             if Flag BaseCritFromMainHand
        or parent.weaponData1.CritChance      if Flag AttackCritIsEqualToParentMainHand
        or critOverride or source.CritChance or 0                       (:3862-3873)
if not critOverride:
    base  = Sum("BASE", cfg, "CritChance")
    inc   = Sum("INC", cfg, "CritChance") + [effective] enemyDB:Sum("INC", nil, "SelfCritChance")
    more  = More(cfg, "CritChance")
    enemy = [effective] enemyDB:Sum("BASE", nil, "SelfCritChance")
else base, inc, more, enemy = 0, 0, 1, 0
CritChance = round(((baseCrit + base) * (1 + inc/100) * more + enemy) * 100) / 100    (:3891, 0.01% steps)
CritChance = min(CritChance, Override(nil, "CritChanceCap") or Sum("BASE", cfg, "CritChanceCap"))  (:3893)
if baseCrit + base > 0: CritChance = max(CritChance, 0)                              (:3894-3896)
PreEffectiveCritChance = CritChance
```

Effective mode only (`env.mode_effective`), in this order:

| Step | Formula | Lines |
|---|---|---|
| Crit confirmation roll | `CritChance *= AccuracyHitChance / 100` | `:3899-3903` |
| Lucky (`CritChanceLucky`) | `c = 1 - (1 - c)^2` | `:3905-3907` |
| Bifurcate (`BifurcateCrit`) | `PreBifurcateCritChance = c`; `c = 1 - (1 - c)^2` | `:3908-3912` |
| Inevitable (`InevitableCriticalHits`, c > 0) | `k = c + 0.7(1-c)c + 0.4(1-c)^2 c + 0.1(1-c)^3 c`; with Bifurcate `k *= 2 * PreBifurcate / c`; adds `CritMultiplier MORE round((1 - k) * -100)`; `CritChance = 100` | `:3914-3939` |

`CritChanceCap` base is 100 (`src/Modules/CalcSetup.lua:110`). Unarmed base crit = `unarmed_base_critical_strike_chance / 100 = 5` (`src/Modules/Data.lua:627`, `src/Data/Misc.lua:159`).

### 8.2 Crit damage bonus (`CritMultiplier`)

`:3987-4037`:

```
if Flag(cfg, "NoCritMultiplier"): CritMultiplier = 1
else
  extra = Sum("BASE", cfg, "CritMultiplier") / 100
        * (1 + Sum("INC", cfg, "CritMultiplier") / 100)
        * More("MORE", cfg, "CritMultiplier")                 (quirk Q1)
  if Override(skillCfg, "CritMultiplier"): extra = override / 100
  PreEffectiveCritMultiplier = 1 + extra
  [effective, BifurcateCrit, not inevitable]:
      p = PreBifurcateCritChance^2 / 100 / CritChance          (chance of 2nd crit given >= 1 crit)
      CritBifurcates = 1 + p;  extra = extra + p * extra
      also adds CritMultiplier MORE floor(p * 100, 2) "Bifurcated Crit Damage Bonus"   (:4021)
  [effective]:
      extra = round((extra + enemyDB:Sum("BASE", nil, "SelfCritMultiplier") / 100)
                    * (1 + enemyDB:Sum("INC", nil, "SelfCritMultiplier") / 100), 2)    (:4024-4035)
  CritMultiplier = 1 + max(0, extra)
CritEffect = 1 - c + c * CritMultiplier            (c = CritChance / 100, :4039)
BonusCritDotMultiplier = (Sum("BASE", "CritMultiplier") - 50) * Sum("BASE", "CritMultiplierAppliesToDegen") / 10000   (:4040)
```

Base `CritMultiplier` BASE (the crit damage bonus, in percent):

| Actor | Value | Source |
|---|---|---|
| Player | 100 | `characterConstants.base_critical_hit_damage_bonus`, `src/Modules/CalcSetup.lua:991`, `src/Data/Misc.lua:160` |
| Player minion | 30 + 70 = 100 | `src/Modules/CalcPerform.lua:1078`, `src/Data/Misc.lua:254`, `:286` |

Dual wield (`:4748-4752`): `PreEffectiveCritChance`, `CritMultiplier`, `PreEffectiveCritMultiplier`, `CritBifurcates` -> `AVERAGE`; `CritChance` -> `CRIT`.

## 9. Average per-type hit and lucky damage

Per type, per crit pass (`:4282-4305`):

```
luckyChance = 1 if Flag(skillCfg, "LuckyHits")
                 or (non-crit pass and T == Lightning and Flag "LightningNoCritLucky")
                 or (crit pass and Flag "CritLucky")
                 or (T elemental and Flag "ElementalLuckHits")
              else min(Sum("BASE", skillCfg, "<T>LuckyHitsChance", "LuckyHitsChance"), 100) / 100
avgNotLucky = hitMin / 2 + hitMax / 2
avgLucky    = hitMin / 3 + 2 * hitMax / 3
avg = avgNotLucky * (1 - luckyChance) + avgLucky * luckyChance
```

Pre-mitigation values stored for ailments ([ailments.md](ailments.md)): `<T>StoredCritAvg/Min/Max` (crit pass), `<T>StoredHitAvg/Min/Max` (non-crit pass), `<T>StoredCombinedAvg = Σ avg * portion` where portion is `c` or `1 - c`.

## 10. Enemy mitigation

Applied only when `env.mode_effective` and the type's hit is non-zero (`:4307-4424`). The multiplier `effMult` scales `hitMin`, `hitMax` and `avg` and is stored as `output.<T>EffMult` (`:4412-4415`).

### 10.1 Damage taken

```
takenInc  = enemyDB:Sum("INC", cfg, "DamageTaken", "<T>DamageTaken")
          + [elemental] enemyDB:Sum("INC", cfg, "ElementalDamageTaken")
          + [projectile] Sum("INC", nil, "ProjectileDamageTaken")
          + [projectile attack] Sum("INC", nil, "ProjectileAttackDamageTaken")
          + [trap or mine] Sum("INC", nil, "TrapMineDamageTaken")
takenMore = enemyDB:More(cfg, "DamageTaken", "<T>DamageTaken")
effMult   = (1 + takenInc / 100) * takenMore                                 (:4313-4314, :4379, :4387-4396)
```

`ElementalDamageTaken` MORE is not included in `takenMore`. Damage-taken conversion (`TakenAs`) applies only to damage the player takes ([defence.md](defence.md)); it is not used for outgoing hits.

### 10.2 Elemental and chaos resistance

`calcResistForType(T, cfg)` (`:687-700`):

```
maxResist = EnemyMaxResist                                        if enemyDB Flag DoNotChangeMaxResFromConfig
          = min(max(configInput.enemy<T>Resist or EnemyMaxResist, EnemyMaxResist), MaxResistCap)   otherwise
resist = enemyDB:Override(cfg, "<T>Resist")
      or player <T>Resist                                         if Flag Enemy<T>ResistEqualToYours (player or party)
      or enemyDB:Sum("BASE", cfg, "<T>Resist", [ele] "ElementalResist")
         * max(calcLib.mod(enemyDB, cfg, "<T>Resist", [ele] "ElementalResist"), 0)
return clamp(resist, ResistFloor, maxResist)
```

Exposure is applied before offence, in `src/Modules/CalcPerform.lua:3473-3504`, as a negative `<T>Resist` BASE mod on the enemy:

```
per exposure source: value = floor((mod.value + Sum("BASE", "ExtraExposure", "Extra<T>Exposure"))
                                   * ((INC <T>ExposureEffect + skill INC <T>ExposureEffect) / 100 + 1)
                                   * enemyDB:More("ExposureEffectOnSelf"))
magnitude = max over sources; magnitude = max(magnitude, Override("ExposureMin")) if set
enemy <T>Resist BASE -= magnitude
```

Skipped for an element under Elemental Equilibrium when the enemy was hit by that element (`:3474-3477`).

Penetration per type (`:4370-4381`):

| Type | `pen` | `minPen` |
|---|---|---|
| Fire / Cold / Lightning | `Sum("BASE", cfg, "<T>Penetration", "ElementalPenetration")` | `Sum("BASE", cfg, "<T>PenetrationMinimum", "ElementalPenetrationMinimum")` |
| Chaos | `Sum("BASE", cfg, "ChaosPenetration")` | 0 |

Lowest/highest resistance (`:4343-4375`): with `ChaosDamageUsesLowestResistance` / `ChaosDamageUsesHighestResistance` (chaos) or `ElementalDamageUsesLowestResistance` (elemental), the code compares against every other elemental resistance that `useThisResist` allows and uses the lowest (or highest) one; pen/minPen are then taken from the element actually used. Elemental damage in this path also adds `ElementalDamageTaken` INC.

Resistance after penetration (`:467-476`):

```
calcPenResist(r, minPen, pen) = r > minPen ? max(r - pen, minPen) : r
calcHitResist(r, minPen, pen, cannotElePenIgnore, ignoreNonNegativeEleRes):
    if not cannotElePenIgnore and ignoreNonNegativeEleRes and r >= 0: return 0
    return cannotElePenIgnore ? r : calcPenResist(r, minPen, pen)
```

- `cannotElePenIgnore = elemental and Flag(cfg, "CannotElePenIgnore")`; `ignoreNonNegativeEleRes = elemental and modDB:Flag(cfg, "IgnoreNonNegativeEleRes")` (`:4399-4400`).
- `useThisResist(cfg, T) = not Flag(cfg, "Ignore<T>Resistance", [ele] "IgnoreElementalResistances") and not enemyDB:Flag("SelfIgnore<T>Resistance")` (`:3434-3436`).
- Invert chance (elemental only): `p = clamp(Sum("CHANCE", cfg, "HitsInvertEleResChance"), 0, 1)`; `effectiveResist = calcHitResist(r) * (1 - p) + calcHitResist(-r) * p` (`:4385`, `:4401-4409`).
- If `cannotElePenIgnore or useThisResist`: `effMult *= (1 - effectiveResist / 100)` (`:4403-4411`).

### 10.3 Physical: armour and physical damage reduction

`:4316-4340`:

```
enemyArmourMin = -enemyDB:Sum("BASE", {source="Config"}, "Armour")   if player condition CanArmourBreakBelowZero, else 0
enemyArmour = enemyDB:Override(nil, "Armour") or max(calcLib.val(enemyDB, "Armour"), enemyArmourMin)
ignore = Flag(cfg, "IgnoreEnemyArmour") ? enemyArmour : calcLib.val(enemyDB, "IgnoreArmour")
if ignore and enemyArmour > 0: enemyArmour = max(enemyArmour - ignore, 0)
armourReduction = armourReductionF(enemyArmour, avg * More(cfg, "CalcArmourAsThoughDealing"))
chanceIgnoreArmour = min(Sum("BASE", cfg, "ChanceToIgnoreEnemyArmour") / 100, 1)
pIgnorePDR = min(Sum("BASE", cfg, "ChanceToIgnoreEnemyPhysicalDamageReduction"), 100)
             (forced to 100 / 0 by config ChanceToIgnoreEnemyPhysicalDamageReductionMode = MAX / MIN)
if Flag(cfg, "IgnoreEnemyPhysicalDamageReduction") or pIgnorePDR >= 100: resist = 0
else
  resist = clamp(enemyDB:Sum("BASE", nil, "PhysicalDamageReduction")
                 + Sum("BASE", cfg, "EnemyPhysicalDamageReduction")
                 + armourReduction * (1 - chanceIgnoreArmour),
                 -NegArmourDmgBonusCap, EnemyPhysicalDamageReductionCap)
  if resist > 0: resist *= 1 - (Sum("BASE", nil, "PartialIgnoreEnemyPhysicalDamageReduction") / 100 + pIgnorePDR / 100)
```

`armourReductionF` (`src/Modules/CalcDefence.lua:57-65`), unrounded:

```
armourReductionF(A, raw) = A / (A + raw * ArmourRatio) * 100           (A >= 0)
                         = -(|A| / (|A| + raw * ArmourRatio) * 100)     (A < 0, broken below zero)
```

`raw` is the per-type average hit after `allMult` (including the crit multiplier on the crit pass) and lucky averaging, so crits face less armour reduction than non-crits. The physical `resist` then goes through `calcHitResist` with `pen = minPen = 0` (no change) and `effMult *= (1 - resist/100)` unless `IgnorePhysicalResistance` / `SelfIgnorePhysicalResistance`.

Armour break: `output.ArmourBreakPerHit = calcLib.val(skillModList, "ArmourBreakPerHit", skillCfg)` (`:558`) is display-only here. The break itself enters as enemy `Armour` mods from the configuration (`src/Modules/ConfigOptions.lua:1694-1704`): fully broken = `Armour OVERRIDE 0`, partial = `Armour BASE -1 per Multiplier:ArmourBreakStack`, and "below zero max" sets `Armour OVERRIDE = -configArmour` (`:4318-4321`).

Enemy base armour/evasion defaults: config placeholders `data.monsterArmourTable[level]` / `data.monsterEvasionTable[level]` (`src/Modules/ConfigOptions.lua:2021-2022`; Pinnacle/Uber scale evasion by `data.bossStats.*EvasionMean / 100`, `:2103`, `:2144`).

## 11. Average hit

Totals over types per crit pass (`:4463-4497`): `totalHitAvg/Min/Max` (non-crit) and `totalCritAvg/Min/Max` (crit). `output.<T>HitAverage`, `output.<T>CritAverage`; in `CALCS` mode also `output.<T>Min/Max`. `output.TotalMin/TotalMax` are the non-crit totals.

```
output.AverageHit    = totalHitAvg * (1 - c) + totalCritAvg * c        (:4585)
output.AverageHit    = 0 if skillFlags.fakeHit                          (:4587-4589)
output.AverageDamage = AverageHit * HitChance / 100                      (:4596)
```

`HitChance` is defined in [offence-speed-dps.md](offence-speed-dps.md#3-accuracy-chance-to-hit-and-block). Also set here: `Condition:<T>HasDamage` for every type with `HitAverage > 0` and `Condition:<T>IsHighestDamageType` for the largest one (`:4509-4523`); Elemental Equilibrium hit conditions (`:4499-4504`).

PvP (`configInput.PvpScaling`, `:4656-4743`):

```
T = override/1000 or skill cooldown or mine/trap time / ActionSpeedMod
    or 1 / ((HitSpeed or Speed) / ActionSpeedMod) * More("PvpTvalueMultiplier")
pNonEle = (PhysicalHitAverage + ChaosHitAverage) / (TotalMin + TotalMax) * 2
part(E, M, p) = (AverageHit / T / M)^E * T * M * p
PvpAverageHit = (part(0.57, 90, pNonEle) + part(0.55, 150, 1 - pNonEle)) * More("PvpDamageMultiplier")
```

## 12. Leech and gain on hit (from hit damage)

Per type and crit pass (`:4429-4494`):

```
leech% = Sum("BASE", cfg, "Damage<R>Leech", "<T>Damage<R>Leech", [ele] "ElementalDamage<R>Leech")
         + enemyDB:Sum("BASE", cfg, "SelfDamage<R>Leech") / 100        (getBaseLeech, :482-523)
       (mine/trap/totem: Life only, Sum("BASE", "DamageLifeLeechToPlayer"))
<R>LeechTotal += avg(after mitigation) * leech% / 100
<R>LeechTotal  = min(<R>LeechTotal (+ skillData.<r>LeechPerUse), Max<R>LeechInstance)
output.<R>Leech += <R>LeechTotal * (c on crit pass, 1 - c otherwise)
```

Ghost Reaver moves life leech to ES (`:4442-4445`). Instant proportion, `LeechRateBase = 0.02`, leech durations/rates and the `Max<R>LeechRate` caps (`:4527-4552`, `:4933-4973`) are covered in [attributes-and-pools.md](attributes-and-pools.md). `<R>OnHit = Sum("BASE", "<R>OnHit") + enemy Self<R>OnHit` (0 for mine/trap/totem/fake hits); `<R>OnHitRate = <R>OnHit * hitRate`; `<R>OnKill = floor(Sum("BASE", "<R>OnKill"))` (`:4555-4577`).

## 13. Impale

Code present at `:5927-5978` and `:6396-6449`, but `output.ImpaleChance` and `ImpaleChanceOnCrit` are forced to 0 at the start of each ailment pass (`:5009-5010`, "Legacy PoE1 ailments"), so the block never runs in the current code. For reference, when active:

```
impaleChance = min(ImpaleChance/100, 1) * (1 - c) + min(ImpaleChanceOnCrit/100, 1) * c
stacks  = min(Sum("BASE", "ImpaleStacksMax") * (1 + Sum("BASE", "ImpaleAdditionalDurationChance")/100),
              enemyDB:Sum("BASE", "Multiplier:ImpaleStacks"))
stored  = ImpaleStoredDamageBase * (1 + (INC ImpaleEffect + INC ImpaleEffectOnBleed * BleedChance/100) / 100)
          * round(More("ImpaleEffect"), 2)
hitMod  = stored * stacks
res     = clamp(PhysicalDamageReduction + EnemyImpalePhysicalDamageReduction
                + armourReductionF(max(armour, 0), hitMod * PhysicalStoredCombinedAvg), 0, EnemyPhysicalDamageReductionCap)
taken   = (1 + enemy INC(DamageTaken, PhysicalDamageTaken, ReflectedDamageTaken)/100) * enemy More(same)   (cfg flags = Hit)
ImpaleModifier = 1 + hitMod * (1 - res/100) * impaleChance * taken
ImpaleDPS = PhysicalStoredCombinedAvg * (ImpaleModifier - 1) * HitChance/100 * DpsMultiplier
            [* (HitSpeed or Speed) unless showAverage] [* quantityMultiplier]
```

## 14. Constants

| Name | Value | Source |
|---|---|---|
| `data.misc.EnemyMaxResist` | 75 | `src/Modules/Data.lua:267` <- `monsterConstants.base_maximum_all_resistances_%` (`src/Data/Misc.lua:252`) |
| `data.misc.MaxResistCap` | 90 | `src/Modules/Data.lua:249` |
| `data.misc.ResistFloor` | -200 | `src/Modules/Data.lua:248` |
| `data.misc.EnemyPhysicalDamageReductionCap` | 75 | `src/Modules/Data.lua:247` <- `src/Data/Misc.lua:251` |
| `data.misc.NegArmourDmgBonusCap` | 100 | `src/Modules/Data.lua:262` |
| `data.misc.ArmourRatio` | 10 | `src/Modules/Data.lua:261` |
| `data.misc.ImpaleStoredDamageBase` | 0.1 | `src/Modules/Data.lua:276` |
| `data.misc.LeechRateBase` | 0.02 | `src/Modules/Data.lua:268` |
| `data.misc.Transfiguration` | 0.3 (`Damage INC = floor(INC Life/Mana/ES * 0.3)`, `:748-756`) | `src/Modules/Data.lua:266` |
| PvP exponents / multipliers | `PvpElemental1 = 0.55`, `PvpElemental2 = 150`, `PvpNonElemental1 = 0.57`, `PvpNonElemental2 = 90` | `src/Modules/Data.lua:312-315` |
| Base crit damage bonus | 100 (player), 30 (monster) + 70 (player minion) | `src/Data/Misc.lua:160`, `:254`, `:286` |
| Unarmed base crit | 5% | `src/Data/Misc.lua:159` (500 / 100) |

## 15. Code quirks worth knowing

| # | Location | Behaviour |
|---|---|---|
| Q1 | `:2713`, `:2714`, `:3089`, `:3993` | `More("MORE", cfg, name)` passes the string `"MORE"` as the cfg (signature is `More(cfg, ...)`, `src/Classes/ModStore.lua:261`). The lookup therefore runs with flags/keywordFlags 0 and no skill cfg; the real `cfg` is treated as an extra (non-matching) mod name. Affects MORE accuracy and MORE crit damage bonus. |
| Q2 | `:4054` | `Sum("BASE", cfg, "TripleDamageChance") or 0 + enemy + onCrit`: Lua precedence makes everything after `or` unreachable, so `SelfTripleDamageChance` and `TripleDamageChanceOnCrit * CritChance` are never added. |
| Q3 | `:4238` | `calcDamage` is called with `typeFlags = 0`, so converted damage never inherits modifiers of its source type. |
| Q4 | `:6400-6401` | Dual-wield impale combine reads `output.MainHand.impaleStoredHitAvg`, which is never assigned (dormant, since impale chance is 0). |
