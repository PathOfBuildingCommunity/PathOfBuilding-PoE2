# Defence: damage taken, EHP and maximum hit

Scope: enemy damage estimation, damage-taken pipeline, pool depletion, effective hit pool (EHP), maximum hit taken, DoT EHP and degens, from `calcs.buildDefenceEstimations` and helpers in `src/Modules/CalcDefence.lua`. Per-stat defences (resistances, armour, evasion, block, etc.) are in [defence.md](defence.md); pool sizes, regen, recharge and recoup are in [attributes-and-pools.md](attributes-and-pools.md).

Back to [README.md](README.md) for shared notation.

## Contents

1. [Call order](#call-order)
2. [Chance not to be hit](#chance-not-to-be-hit)
3. [Enemy damage estimation](#enemy-damage-estimation)
4. [Damage taken as (shift tables)](#damage-taken-as-shift-tables)
5. [Damage taken multipliers](#damage-taken-multipliers)
6. [Incoming hit mitigation per damage type](#incoming-hit-mitigation-per-damage-type)
7. [Reusable damage helpers](#reusable-damage-helpers)
8. [Pools used by EHP](#pools-used-by-ehp)
9. [Pool depletion order (`calcs.reducePoolsByDamage`)](#pool-depletion-order-calcsreducepoolsbydamage)
10. [Hits to die (`numberOfHitsToDie`)](#hits-to-die-numberofhitstodie)
11. [Mitigated hits and EHP](#mitigated-hits-and-ehp)
12. [Maximum hit taken](#maximum-hit-taken)
13. [DoT EHP and degens](#dot-ehp-and-degens)
14. [Life loss over time and PvP](#life-loss-over-time-and-pvp)

Damage types iterate in `dmgTypeList` order `Physical, Lightning, Cold, Fire, Chaos` (`CalcDefence.lua:28`). `<T>` = source type, `<C>` = type it is taken as. "Elemental" extras (e.g. `ElementalDamageTaken`) apply only to Fire/Cold/Lightning.

---

## Call order

`calcs.defence(env, actor)` then `calcs.buildDefenceEstimations(env, actor)` for the player (`CalcPerform.lua:3451`, `:3506`) and for the minion (`:3513`, `:3515`). `env.configInput.enemyDamageType` (default `"Average"`) selects the hit category: `Melee`, `Projectile`, `Spell`, `SpellProjectile`, `Untyped`, `Average`, or `DamageOverTime` (`CalcDefence.lua:2234`).

Enemy attack/cast time (`CalcDefence.lua:1632`):

```
enemySkillTime = (configInput.enemySpeed or placeholder or 700) / (1 + enemy INC(Speed)/100) / 1000 / calcs.actionSpeedMod(enemy)     -- seconds
```

---

## Chance not to be hit

`CalcDefence.lua:2236-2257`, skipped for `DamageOverTime`. All values in percent.

| Output | Formula |
|---|---|
| `MeleeNotHitChance` | `100 - (1 - MeleeEvadeChance/100) * (1 - EffectiveAttackDodgeChance/100) * (1 - AvoidAllDamageFromHitsChance/100) * 100` |
| `ProjectileNotHitChance` | as Melee with `ProjectileEvadeChance`, times `(1 - AvoidProjectilesChance/100)` (that factor is 0 when `specificTypeAvoidance`) |
| `SpellNotHitChance` | `SpellEvadeChance`, `EffectiveSpellDodgeChance`, `AvoidAllDamageFromHitsChance` |
| `SpellProjectileNotHitChance` | as Spell with `SpellProjectileEvadeChance`, times the projectile-avoid factor |
| `UntypedNotHitChance` | `AvoidAllDamageFromHitsChance` |
| `AverageNotHitChance` | mean of Melee, Projectile, Spell, SpellProjectile |
| `AverageEvadeChance` | `(MeleeEvadeChance + ProjectileEvadeChance + SpellNotHitChance + SpellProjectileNotHitChance) / 4` (mixes NotHit values, as coded) |
| `ConfiguredNotHitChance` | `output[<category>.."NotHitChance"]` |
| `ConfiguredEvadeChance` | `output[<category>.."EvadeChance"] or 0` |

`EHPUnluckyWorstOf` 2: both configured values `p -> p * p / 100`; 4: applied twice.

---

## Enemy damage estimation

`CalcDefence.lua:2259-2388`.

### Defaults

Placeholder enemy damage per type (`ConfigOptions.lua:2008-2014`, other presets at `:2049`, `:2091`, `:2132`):

```
default<T>Damage = round(data.monsterDamageTable[enemyLevel] * 1.5 * DPSMult)     -- Physical, Lightning, Cold, Fire
defaultChaosDamage = round(default<T>Damage / 2.5)
```

| Preset | `DPSMult` (`Data.lua:295-300`) |
|---|---|
| normal enemy | `normalEnemyDPSMult` = 1 / 4.40 |
| standard boss | `stdBossDPSMult` = 4 / 4.40 |
| pinnacle boss | `pinnacleBossDPSMult` = 8 / 4.40 |
| uber boss | `uberBossDPSMult` = 10 / 4.25 |

`data.monsterDamageTable` is in `src/Data/Misc.lua:10` (e.g. level 82 = 353.67, level 90 = 443.79). Enemy crit placeholder 5%, crit damage placeholder `monsterConstants["base_critical_hit_damage_bonus"]` = 30 (`ConfigOptions.lua:1992-1993`, `Misc.lua:254`).

### Crit

```
enemyCritChance = NeverCrit ? 0 : AlwaysCrit ? 100 :
    clamp((Override(enemyCritChance) or config or placeholder or 0)
          * (1 + player INC(EnemyCritChance)/100 + enemy INC(CritChance)/100)
          * (1 - ConfiguredEvadeChance/100), 0, 100)
if EnemyUnluckyCrit: enemyCritChance = enemyCritChance^2 / 100
enemyCritDamage = max(((config or placeholder) + enemy Sum(BASE, CritMultiplier)) * (1 + enemy INC(CritMultiplier, Hit)/100), 0)
EnemyCritEffect = 1 + enemyCritChance/100 * enemyCritDamage/100 * (1 - CritExtraDamageReduction/100)
```

### Per-type damage

```
enemyDamage   = (config enemy<T>Damage or placeholder or 0) + (enemy Sum(BASE, <T>Min) + Sum(BASE, <T>Max)) / 2      -- keywordFlags match-all
enemyDamageMult = calcLib.mod(enemyDB, Damage, <T>Damage [, ElementalDamage])
<T>EnemyPen   = config enemy<T>Pen or placeholder or 0
<T>EnemyOverwhelm = (config enemy<T>Overwhelm or 0) + enemy Sum(BASE, PhysicalOverwhelm) + player Sum(BASE, EnemyPhysicalOverwhelm)
```

The physical-overwhelm sums are added to every type's `EnemyOverwhelm`, and the placeholder lookup key is `"enemy"..T.."enemyOverwhelm"` (`:2308`), which never matches, so only config input or mods contribute.

Enemy conversion (Physical source only, `:2316-2349`):

- `skill[To] = Sum(BASE, PhysicalDamageSkillConvertTo<To>)`, `conv[To] = Sum(BASE, PhysicalDamageConvertTo<To>)`.
- If `Σskill > 100`: scale skill to 100, zero `conv`. Else if `Σskill + Σconv > 100`: scale `conv` by `(100 - Σskill) / Σconv`.
- `conversionTotal = Σconv + Σskill`.
- `gained[To][Physical] = enemyDamage * (Sum(BASE, PhysicalDamageGainAs<To>, DamageGainAs<To>) + skill[To] + conv[To]) / 100`.

```
<T>EnemyDamage = enemyDamage * (1 - conversionTotal/100) * enemyDamageMult * EnemyCritEffect
               + Σ_from gained[T][from] * calcLib.mod(enemyDB, Damage, <T>Damage, <from>Damage [, ElementalDamage...]) * EnemyCritEffect
totalEnemyDamageIn = Σ enemyDamage           -- raw config value + min/max mods, before multipliers
totalEnemyDamage   = Σ <T>EnemyDamage
```

`DamageOverTime` mode instead sets `<T>EnemyPen = 0`, `<T>EnemyOverwhelm = 0`, `<T>EnemyDamage = 0`, keeps `<T>EnemyDamageMult` (`:2262-2268`).

---

## Damage taken as (shift tables)

`CalcDefence.lua:2390-2466`. Per source `<T>` and destination `<D> ≠ <T>`:

```
dotShift[T][D] = Sum(BASE, <T>DamageTakenAs<D> [, ElementalDamageTakenAs<D>])
hitShift[T][D] = dotShift[T][D] + Sum(BASE, <T>DamageFromHitsTakenAs<D> [, ElementalDamageFromHitsTakenAs<D>])
dotShift[T][T] = max(100 - Σ_D dotShift[T][D], 0)
hitShift[T][T] = max(100 - Σ_D hitShift[T][D], 0)
```

Stored as `actor.damageOverTimeShiftTable` and `actor.damageShiftTable`. Destinations are not rescaled when they exceed 100.

```
<C>TakenDamage   = Σ_T <T>EnemyDamage * hitShift[T][C] / 100
totalTakenDamage = Σ_C <C>TakenDamage
```

---

## Damage taken multipliers

`CalcDefence.lua:2468-2528`.

```
baseInc  = INC(DamageTaken, <T>DamageTaken [, ElementalDamageTaken])
baseMore = More(DamageTaken, <T>DamageTaken [, ElementalDamageTaken])
```

| Output | Formula |
|---|---|
| `<T>TakenHitMult` (pre-mitigation, overwritten later) | `max((1 + (baseInc + INC(DamageTakenWhenHit, <T>DamageTakenWhenHit [, Elemental...]))/100) * baseMore * More(same), 0)` |
| `<T>AttackTakenHitMult`, `<T>SpellTakenHitMult` | the hit mult with extra `INC/More(AttackDamageTaken)` or `(SpellDamageTaken)` |
| `<T>TakenReflect` | hit mult plus `ReflectedDamageTaken`, `<T>ReflectedDamageTaken` [, `ElementalReflectedDamageTaken`]. `AnyTakenReflect` is always false. |
| `<T>TakenDotMult` | `max((1 - resist/100) * (1 - reduction/100) * (1 + inc/100) * more, 0)` where `inc/more` add `DamageTakenOverTime`, `<T>DamageTakenOverTime` [, `ElementalDamageTakenOverTime`]; `resist = <T>ResistOverTime or <T>Resist` (0 with `SelfIgnore<T>Resistance`); `reduction = Base<T>DamageReduction` (0 with `SelfIgnoreBase<T>DamageReduction`) |

---

## Incoming hit mitigation per damage type

`CalcDefence.lua:2530-2665`. For each taken-as type `<T>` with `damage = <T>TakenDamage`:

| Term | Formula |
|---|---|
| `resist` | `<T>ResistWhenHit or <T>Resist`; 0 with `SelfIgnore<T>Resistance` |
| `reduction` | `Base<T>DamageReductionWhenHit or Base<T>DamageReduction`; 0 with `SelfIgnoreBase<T>DamageReduction` |
| `enemyPen` | `<T>EnemyPen`; 0 with `SelfIgnore<T>Resistance` or `EnemyCannotPen<T>Resistance` |
| `enemyOverwhelm` | `<T>EnemyOverwhelm`; 0 with `SelfIgnore<T>DamageReduction` |
| `resMult` (`<T>ResistTakenHitMulti`) | `1 - (resist > 0 ? max(resist - enemyPen, 0) : resist) / 100` (penetration never lowers resistance below 0 and does not affect negative resistance) |
| armour % applied | `pA = Sum(BASE, ArmourAppliesTo<T>DamageTaken)` (0 with `ArmourDoesNotApplyTo<T>DamageTaken`) `+ Sum(BASE, ArmourAppliesToElementalDamageTaken)` for elemental unless `ArmourDoesNotApplyToElementalDamageTaken`. Physical has a built-in 100 (`:1912`). |
| `<T>EffectiveAppliedArmour` | `Armour * pA/100 * (1 + ArmourDefense) + max(Evasion * Sum(BASE, EvasionAppliesTo<T>DamageTaken)/100, 0) + max(EnergyShield * Sum(BASE, EnergyShieldAppliesTo<T>DamageTaken)/100, 0)` (each "DoesNotApply" flag zeroes its part) |
| `armourReduct` | if applied armour > 0: `min(<T>DamageReductionMax, calcs.armourReduction(appliedArmour, damage))` (integer percent) |
| `reductMult` | `1 - max(min(DRMax, min(DRMax, armourReduct + reduction) - enemyOverwhelm), 0) / 100` |
| `<T>DamageReduction` | `100 - reductMult * 100` |
| `takenFlat` (`<T>takenFlat`) | `Sum(BASE, DamageTaken, <T>DamageTaken, DamageTakenWhenHit, <T>DamageTakenWhenHit)` + category term below |
| `takenMult` | Melee/Projectile: `<T>AttackTakenHitMult`; Spell/SpellProjectile: `<T>SpellTakenHitMult`; Average: mean of both; Untyped: `<T>TakenHitMult` |
| `spellSuppressMult` | only when `EffectiveSpellSuppressionChance == 100`: Spell/SpellProjectile `1 - SpellSuppressionEffect/100`, Average `1 - SpellSuppressionEffect/200`; else 1 |
| `deflectMulti` | `DeflectChance == 100 ? 1 - DeflectEffect/100 : 1` |
| `<T>AfterReductionTakenHitMulti` | `takenMult * spellSuppressMult * deflectMulti` |
| `<T>BaseTakenHitMult` | `resMult * reductMult * AfterReductionTakenHitMulti` |

Category flat-taken term (`:2587-2593`):

| Category | Added to `takenFlat` |
|---|---|
| Melee / Projectile | `Sum(DamageTakenFromAttacks, <T>DamageTakenFromAttacks, <T>DamageTakenFrom<Melee|Projectile>Attacks)` |
| Spell / SpellProjectile | `Sum(DamageTakenFromSpells, <T>DamageTakenFromSpells, <T>DamageTakenFromSpellProjectiles)` |
| Average | `Sum(DamageTakenFromAttacks, <T>...)/2 + Sum(<T>DamageTakenFromProjectileAttacks)/4 + Sum(DamageTakenFromSpells, <T>...)/2 + Sum(DamageTakenFromSpellProjectiles, <T>...)/4` |

Enemy impale (Physical only, `:2544`, `:2552`, `:2598-2608`):

```
enemyImpaleChance = enemy Sum(BASE, ImpaleChance; Attack flag for Melee/Projectile/Average) * (Average ? 0.5 : 1) * (1 - ImpaleAvoidChance)
impaleDamage = damage * ImpaleStoredDamageBase (0.1)
impaleDamage = impaleDamage * resMult * (1 - max(min(DRMax, min(DRMax, impaleArmourReduct + reduction) - overwhelm), 0)/100)
               * enemyImpaleChance/100 * 5 * <T>TakenReflect
```

`impaleArmourReduct` uses `calcs.armourReduction(appliedArmour, impaleDamage)`. `ImpaleAvoidChance` is a 0-100 percentage but is used as `(1 - ImpaleAvoidChance)`.

Final hit taken:

```
<T>TakenHit     = max(damage * resMult * reductMult + takenFlat, 0) * AfterReductionTakenHitMulti + impaleDamage
<T>TakenHitMult = damage > 0 ? <T>TakenHit / damage : 0
totalTakenHit   = Σ <T>TakenHit
```

Block, non-100% suppression, non-100% deflection and avoidance are not in `TakenHit`; they are applied in [Mitigated hits and EHP](#mitigated-hits-and-ehp).

---

## Reusable damage helpers

### `damageMitigationMultiplierForType(output, modDB, damageType, damage, type)` (`CalcDefence.lua:427-436`)

```
armourDR = calcs.armourReductionF(<type>EffectiveAppliedArmour, damage)                  -- float, not rounded
flatDR   = Base<type>DamageReductionWhenHit or Base<type>DamageReduction               -- 0 with SelfIgnoreBase<type>DamageReduction
totalDR  = min(<damageType>DamageReductionMax, armourDR + flatDR)
DRMulti  = 1 - max(min(<damageType>DamageReductionMax, totalDR - <type>EnemyOverwhelm), 0) / 100
return <type>ResistTakenHitMulti * DRMulti
```

The cap is the source `damageType`'s, not the converted `type`'s.

### `calcs.takenHitFromDamage(rawDamage, damageType, actor)` (`:443-460`)

For each `<C>` in `actor.damageShiftTable[damageType]` with `pct > 0` or `<C>takenFlat ≠ 0`:

```
converted   = rawDamage * pct / 100
vaalArctic  = min(-Sum(MORE, VaalArcticArmourMitigation) / 100, 1)
reduced<C>  = round(max(converted * damageMitigationMultiplierForType(..., damageType, converted, C) + <C>takenFlat, 0) * <C>AfterReductionTakenHitMulti) * (1 - vaalArctic)
```

Returns `Σ reduced<C>` and the per-type table. `rawDamage` is after enemy damage multipliers.

### `calcs.applyDmgTakenConversion(activeSkill, output, breakdown, sourceType, baseDmg)` (`:367-426`)

Self-damage from your own skills (called at `CalcOffence.lua:116`, `:132`); reads `activeSkill.skillModList`.

```
shift[t]      = Sum(BASE, <src>DamageTakenAs<t>, <src>DamageFromHitsTakenAs<t> [, ElementalDamageTakenAs<t>, ElementalDamageFromHitsTakenAs<t> if src elemental])
takenAs[t]    = (t == src) ? max(1 - Σshift/100, 0) : shift[t]/100
damage        = baseDmg * takenAs[t]
takenMods     = max((1 + INC(DamageTaken, <t>DamageTaken, DamageTakenWhenHit, <t>DamageTakenWhenHit [, Elemental...])/100) * More(same), 0)
reduction     = Base<t>DamageReductionWhenHit or Base<t>DamageReduction        -- 0 with SelfIgnoreBase<t>DamageReduction
resist        = <t>ResistWhenHit or <t>Resist                                  -- 0 with SelfIgnore<t>Resistance
effArmour     = Armour * pA/100 * (1 + ArmourDefense) + Evasion * pE/100 + EnergyShield * pES/100    -- only if any % > 0
armourReduct  = min(<t>DamageReductionMax, round(armourReductionF(effArmour, damage)))
final[t]      = damage * (1 - resist/100) * (1 - max(min(<t>DamageReductionMax, armourReduct + reduction), 0)/100) * takenMods
```

No penetration, overwhelm or flat damage taken. Returns breakdown lines and `Σ final[t]`.

---

## Pools used by EHP

### Life

| Output | Formula | Source |
|---|---|---|
| `LifeRecoverable` | `LifeUnreserved`; config low life: `min(Life * LowLifePercentage/100, LifeUnreserved)` (sets `CappingLife`); `DamageInsteadReservesLife`: `LifeCancellableReservation/100 * Life`; finally `max(., 1)` | `:2864-2878` |
| `preventedLifeLoss` | `min(Sum(BASE, LifeLossPrevented), 100)` | `:2883` |
| `preventedLifeLossBelowHalf` | `(1 - preventedLifeLoss/100) * Sum(BASE, LifeLossBelowHalfPrevented)` | `:2886` |
| `preventedLifeLossTotal` | `preventedLifeLoss + preventedLifeLossBelowHalf * portion`, `portion = 1` on low life config, else `min(Life * 0.5 / LifeRecoverable, 1)` | `:2887-2894` |
| `LifeHitPool` | `calcLifeHitPoolWithLossPrevention(LifeRecoverable, Life, preventedLifeLoss, Sum(LifeLossBelowHalfPrevented))` | `:2895` |

`calcLifeHitPoolWithLossPrevention(life, maxLife, p, pBelowHalf)` (`:462-466`):

```
half = maxLife * 0.5
pool = max(life - half, 0) / (1 - p/100) + min(life, half) / (1 - pBelowHalf/100) / (1 - p/100)
```

### Energy shield bypass (`:2928-2943`)

`<T>EnergyShieldBypass = clamp(UnblockedDamageDoesBypassES ? 100 : (Override or Sum(BASE, <T>EnergyShieldBypass)), 0, 100)`. `MinimumBypass` = min over types; `AnyBypass` if any non-zero.

### Mind over Matter (`:2946-3040`)

```
sharedMindOverMatter = min(Sum(BASE, DamageTakenFromManaBeforeLife), 100)
<T>MindOverMatter    = min(Sum(BASE, <T>DamageTakenFromManaBeforeLife), 100 - sharedMindOverMatter)
MoM                  = shared (shared pass) or shared + <T>MindOverMatter (per-type pass)
src                  = max(ManaUnreserved, 0)
```

With `EnergyShieldProtectsMana` and bypass `b` (shared: `MinimumBypass/100`; per type: `<T>EnergyShieldBypass/100`) `< 1`:

- `b = 0`: `src += EnergyShieldRecoveryCap`.
- `b > 0`: `manaProtected = min(src/b - src, ESRecoveryCap)` (shared) or `ESRecoveryCap / (1 - b) * b` (per type); `src = max(src - manaProtected, -LifeRecoverable) + min(src + LifeRecoverable, manaProtected) / b` (hit-pool variant uses `LifeHitPool`).

```
protected = src / (MoM/100) * (1 - MoM/100)
<X>ManaEffectiveLife = MoM >= 100 ? LifeRecoverable + src : max(LifeRecoverable - protected, 0) + min(LifeRecoverable, protected) / (1 - MoM/100)
<X>MoMHitPool        = same with LifeHitPool
```

`<X>` is `shared` or `<T>`; types without specific MoM copy the shared values.

### Guard, Aegis, allies, Vaal Arctic Armour

| Output | Formula | Source |
|---|---|---|
| `sharedGuardAbsorbRate`, `<T>GuardAbsorbRate` | `min(Sum(BASE, [<T>]GuardAbsorbRate), 100)` | `:3044`, `:3060` |
| `sharedGuardAbsorb`, `<T>GuardAbsorb` | `calcLib.val([<T>]GuardAbsorbLimit)` | `:3047`, `:3065` |
| `sharedAegis`, `sharedElementalAegis`, `<T>Aegis` | `Max(AegisValue)`, `Max(ElementalAegisValue)`, `Max(<T>AegisValue)` (or 0) | `:3081-3098` |
| `FrostShieldLife`, `FrostShieldDamageMitigation` | `Sum(FrostGlobeHealth)`, `Sum(FrostGlobeDamageMitigation)` | `:3107-3108` |
| `SpectreAllyDamageMitigation`, `TotalSpectreLife` | `Sum(TakenFromSpectresBeforeYou)`; `Override or Sum(TotalSpectreLife)` | `:3122-3124` |
| `TotemAllyDamageMitigation`, `TotalTotemLife` | `Sum(TakenFromTotemsBeforeYou)`; `Sum(TotalTotemLife)` | `:3138-3140` |
| `VaalRejuvenationTotemAllyDamageMitigation` | `Sum(takenFromVaalRejuvenationTotemsBeforeYou) + TotemAllyDamageMitigation` | `:3144-3146` |
| `RadianceSentinelAllyDamageMitigation` | `Sum(takenFromRadianceSentinelBeforeYou)`; life `Sum(TotalRadianceSentinelLife)` | `:3150-3152` |
| `CompanionAllyDamageMitigation` | `Sum(TakenFromCompanionBeforeYou) + Sum(TakenFromCompanionBeforeYouFromDeflected) * DeflectChance/100`; life `Override or Sum(TotalCompanionLife)` | `:3156-3160` |
| `SoulLinkMitigation`, `AlliedEnergyShield` | `Sum(TakenFromParentESBeforeYou)` with parent's `EnergyShieldRecoveryCap`, else `Sum(TakenFromPartyMemberESBeforeYou)` with party member's | `:3181-3189` |
| `VaalArcticArmourLife`, `VaalArcticArmourMitigation` | `Sum(VaalArcticArmourMaxHits)`; `min(-Sum(MORE, VaalArcticArmourMitigation)/100, 1)` | `:3194-3195` |

### Total pools (`:3198-3238`)

```
ward = (Sum(BASE, WardBypass) == 0) ? Ward : 0
esMult = (T == Chaos and not ChaosNotDoubleESDamage) ? 2 : 1          -- ES takes double chaos damage
b = <T>EnergyShieldBypass / 100
pool = <T>ManaEffectiveLife;  hitPool = <T>MoMHitPool
EternalLife:   pool += EnergyShieldRecoveryCap / (1 - b) / esMult      (same for hitPool)
elif b == 0:   pool += EnergyShieldRecoveryCap / esMult
elif b < 1:    pp = EnergyShieldRecoveryCap / (1 - b) * b / esMult
               pool = max(pool - pp, 0) + min(pool, pp) / b
<T>TotalPool    = pool + ward
<T>TotalHitPool = hitPool          -- ward, aegis, guard and allies are added in the max-hit section
```

---

## Pool depletion order (`calcs.reducePoolsByDamage`)

`calcs.reducePoolsByDamage(poolTable, damageTable, actor)`, `CalcDefence.lua:473-699`. `poolTable` values default to `output` (`Ward`, `EnergyShieldRecoveryCap`, `ManaUnreserved`, `LifeRecoverable`, aegis, guard, ally pools).

**Phase 1**, per type in `Physical, Lightning, Cold, Fire, Chaos` order (`:539-586`):

| # | Pool | Amount taken |
|---|---|---|
| 1 | allies taken before you (frost shield, spectres, totems, Vaal rejuvenation totems, sentinel of radiance, companion, soul link; `pairs` order) | `min(dmg * percent, ally.remaining)` each |
| - | `damageTakenThatCanBeRecouped[T] += dmg` (after allies) | |
| 2 | `<T>Aegis` | `min(dmg, aegis[T])` |
| 3 | `sharedElementalAegis` (elemental only) | `min(dmg, ...)` |
| 4 | `sharedAegis` | `min(dmg, ...)` |
| 5 | `<T>GuardAbsorb` | `min(dmg * <T>GuardAbsorbRate/100, guard[T])` |
| 6 | `sharedGuardAbsorb` | `min(dmg * sharedGuardAbsorbRate/100, guard.shared)` |

**Phase 2**, per type in reverse order `Chaos, Fire, Cold, Lightning, Physical` (`:588-680`). Per type:

```
esMult       = Chaos and not ChaosNotDoubleESDamage ? 2 : 1
b            = <T>EnergyShieldBypass / 100
lifeHitPool  = calcLifeHitPoolWithLossPrevention(life, Life, preventedLifeLoss, Sum(LifeLossBelowHalfPrevented))
MoMEffect    = min(sharedMindOverMatter + <T>MindOverMatter, 100) / 100
MoMPool      = MoMEffect < 1 ? min(lifeHitPool / (1 - MoMEffect) - lifeHitPool, mana) : mana
```

| # | Pool | Rule |
|---|---|---|
| 7a | ES with `EternalLife` | `t = min(dmg, ES / (1 - b) / esMult)`; `ES -= t * (1 - b) * esMult`; `dmg -= t` (bypassed part is prevented, not passed on) |
| 7b | ES otherwise (`b < 1`) | `cap = b > 0 ? min((MoMPool + lifeHitPool) / b * esMult - (MoMPool + lifeHitPool), ES) : ES`; `t = min(dmg * (1 - b), cap / esMult)`; `ES -= t * esMult`; `dmg -= t` |
| 8 | mana (MoM) | if `MoMEffect > 0` and `mana > 0`: `t = min(dmg * MoMEffect, MoMPool)` |
| 9 | life loss prevention | if `preventedLifeLossTotal > 0`, see below |
| 10 | life down to 1 (steps 10-12 only while `life > 0`) | `t = min(dmg, life - 1)` |
| 11 | ward (if `WardBypass == 0`) | `t = min(dmg, ward)` |
| 12 | remaining life | `t = min(dmg, life)` |
| 13 | overkill | `OverkillDamage += dmg` |

Life loss prevention (`:622-658`), `p = preventedLifeLoss/100`, `pBH = Sum(LifeLossBelowHalfPrevented)/100`, `half = Life * 0.5`:

```
poolAboveLow = max(life - half, 0) / (1 - p)
canTake      = poolAboveLow + max(min(life, half), 0) / (1 - pBH) / (1 - p)
if canTake < dmg: OverkillDamage += dmg - canTake; dmg = canTake
if preventedLifeLossBelowHalf ≠ 0:
    split = min(dmg, poolAboveLow); life -= split * (1 - p); LifeLossLostOverTime += split * p; dmg -= split
    if life <= half: LifeLossLostOverTime += dmg * p; dmg *= (1 - p); LifeBelowHalfLossLostOverTime += dmg * pBH; dmg *= (1 - pBH)
else:
    LifeLossLostOverTime += dmg * p; dmg *= (1 - p)
```

Return value includes the reduced pools, `OverkillDamage`, `resourcesLostToTypeDamage`, and

```
hitPoolRemaining = m_floor(calcLifeHitPoolWithLossPrevention(life, ...) + MoMPoolRemaining + esPoolRemaining + (wardApplies ? ward : 0))
```

(`MoMPoolRemaining` / `esPoolRemaining` are the minimum remaining MoM / ES headroom across types, 0 if MoM did not apply.)

---

## Hits to die (`numberOfHitsToDie`)

`numberOfHitsToDie(output, actor, DamageIn)`, `CalcDefence.lua:2056-2222`. Iteratively feeds `DamageIn[<T>]` (post-mitigation per-hit damage) into `reducePoolsByDamage` until `Life <= 0`.

| Constant | Value (`Data.lua`) |
|---|---|
| `ehpCalcSpeedUp` | 8 (`:302`); 4 if `DamageIn.LimitEHPSpeedup` |
| `ehpCalcMaxDamage` | 100000000 (`:304`) |
| `ehpCalcMaxIterationsToCalc` | 50 (`:306`) |

Algorithm:

1. Return `m_huge` if all `DamageIn` types are 0.
2. Initial pools from `output` (`EnergyShieldRecoveryCap`, `ManaUnreserved`, `LifeRecoverable`, aegis, guard, allies). Ward is 0 and Vaal Arctic Armour hits are 0 when `cycles > 1` (batched hits).
3. Loop while `Life > 0` and `iterations < 50`:
   - `vaaMult = hitsLeft > 0 ? 1 - VaalArcticArmourMitigation * min(hitsLeft / iterationMultiplier, 1) : 1`; `Damage[T] = DamageIn[T] * iterationMultiplier * vaaMult`.
   - With `GainWhenHit` and batching (`iterationMultiplier > 1` or `cycles > 1`): pools `+= <Pool>WhenHit * (gainMult - 1)`, capped at `gainMult * maxPool`, `gainMult = iterationMultiplier * cycles`.
   - `reducePoolsByDamage`. If still alive and one hit's total damage `>= 1e8`, return `m_huge`.
   - With `GainWhenHit` and alive: pools `+= <Pool>WhenHit`, capped at max.
   - First pass only: recurse with `DamageIn * speedUp` and `cycles * speedUp`; `iterationMultiplier = max((recursiveHits - 1) * speedUp - 1, 1)`; `m_huge` propagates.
   - `numHits += iterationMultiplier`.
4. If `Life == 0` and `cycles == 1`: `numHits -= OverkillDamage / damagePerHit` (fractional last hit).
5. Return `m_huge` if alive with `DamageIn total * numHits >= 1e8`; 0 if NaN; else `max(numHits, 0)`.
6. With `TrackRecoupable` / `TrackLifeLossOverTime` (only `cycles == 1`), accumulates `<T>RecoupableDamageTaken`, `LifeLossLostOverTime`, `LifeBelowHalfLossLostOverTime` into `output`.

---

## Mitigated hits and EHP

`CalcDefence.lua:3240-3438` (skipped for `DamageOverTime`).

```
NumberOfDamagingHits = numberOfHitsToDie(DamageIn[T] = <T>TakenHit, LimitEHPSpeedup = preventedLifeLossTotal > 0)
```

Probabilistic mitigation for the configured category:

| Term | Formula |
|---|---|
| `BlockChance` | `EffectiveBlockChance/100` for Melee/Untyped; else `Effective<category>BlockChance/100` (Average uses `EffectiveAverageBlockChance`) |
| `blockEffect` | `1 - BlockChance * BlockEffect/100` |
| `suppressChance` | `EffectiveSpellSuppressionChance/100` for Spell/SpellProjectile/Average (halved for Average), else 0 |
| `suppressionEffect` | `1 - suppressChance * SpellSuppressionEffect/100` when `suppressChance < 1`; 1 when 100% (already in `TakenHit`) |
| `effectiveDeflectMulti` | `DeflectChance < 100 ? 1 - DeflectChance * DeflectEffect / 10000 : 1` |
| `ExtraAvoidChance` | `AvoidProjectilesChance` for Projectile/SpellProjectile, half for Average |
| `AvoidChance[T]` (only if `specificTypeAvoidance`) | `min(Avoid<T>DamageChance + ExtraAvoidChance, 75)`, squared/100 per `EHPUnluckyWorstOf` step |

Gains when hit (unless `DisableEHPGainOnBlock`): `LifeWhenHit = LifeOnBlock * BlockChance + LifeOnSuppress * s`, `ManaWhenHit = ManaOnBlock * BlockChance`, `EnergyShieldWhenHit = EnergyShieldOnBlock * BlockChance (+ EnergyShieldOnSpellBlock * BlockChance, halved for Average, for spell categories) + EnergyShieldOnSuppress * s`, `WardWhenHit = WardOnBlock * BlockChance`, where `s = suppressChance` (or 1 / 0.5 when suppression is 100%).

```
DamageIn[T] = <T>TakenHit * blockEffect * suppressionEffect * effectiveDeflectMulti * (1 - AvoidChance[T]/100)
ConfiguredDamageChance = 100 * blockEffect * suppressionEffect * effectiveDeflectMulti * (1 - ΣAvoidChance/5/100)
NumberOfMitigatedDamagingHits = numberOfHitsToDie(DamageIn)            -- or NumberOfDamagingHits if nothing changes
TotalNumberOfHits = NumberOfMitigatedDamagingHits / (1 - ConfiguredNotHitChance/100)
TotalEHP          = TotalNumberOfHits * totalEnemyDamageIn
EHPSurvivalTime   = TotalNumberOfHits * enemySkillTime
```

`DamageIn.LimitEHPSpeedup` is set when tracking recoup, life loss over time or gains. `BlockedDamageDoesntBypassES` writes `DamageIn[<T>EnergyShieldBypass] = bypass * (1 - BlockChance)` (`:3310-3312`), but `reducePoolsByDamage` reads bypass from `output`, so it has no effect on the result.

`TotalEHP` multiplies by `totalEnemyDamageIn` (raw configured damage), not `totalEnemyDamage`.

---

## Maximum hit taken

`CalcDefence.lua:3634-3858`. Answers "largest single raw enemy hit of type `<T>` (before enemy damage multipliers) that does not kill".

### Hit pool per taken-as type (`:3637-3693`)

Starting from `<C>TotalHitPool`:

1. `+ Ward` if `WardBypass == 0`.
2. `+ max(<C>Aegis, sharedAegis, elemental ? <C>AegisDisplay : 0)`.
3. Guard: `rate = sharedGuardAbsorbRate`, `absorb = sharedGuardAbsorb` (the expression `a or 0 + b or 0` at `:3645`/`:3647` evaluates to the shared value only). If `rate >= 100`: `pool += absorb`; else protected-pool formula below.
4. Frost shield, spectres, totems, Vaal rejuvenation totems, sentinel of radiance, companions (`>= 100%` adds life directly), soul link, each with the protected-pool formula.

Protected-pool formula (rate `r`% taken by a buffer of size `L`):

```
pp   = L / (r/100) * (1 - r/100)
pool = max(pool - pp, 0) + min(pool, pp) / (1 - r/100)
```

### Per-part solve (`:3695-3756`)

For source `<T>` and each `<C>` with `pct = hitShift[T][C] > 0` or `<C>takenFlat ≠ 0`; `dcm = pct/100`, `H = <C>TotalHitPool`, `M = <C>AfterReductionTakenHitMulti * (1 - VaalArcticArmourMitigation)`, `R = <C>ResistTakenHitMulti`, `A = <C>EffectiveAppliedArmour`, `F = <C>takenFlat`:

| Case | `hitTaken` |
|---|---|
| `pct <= 0` | `max(F, 0) * M >= H ? 0 : m_huge` |
| `A == 0` and `pct == 100` | `max(H / dcm / (R * (1 - <C>DamageReduction/100)) - F, 0) / M` |
| otherwise | quadratic below |

Quadratic (armour DR depends on raw damage), with `flatDR = Base<C>DamageReduction[WhenHit]/100`, `ow = <C>EnemyOverwhelm`, `k = 1 - flatDR + ow/100`, `P = (H/M - F) / (dcm * R)`:

```
a = ArmourRatio * dcm * k
b = A * k - A - P * ArmourRatio * dcm
c = -P * A
RAW = a ≠ 0 ? (sqrt(max(b^2 - 4ac, 0)) - b) / (2a) : m_huge

noDRMaxHit  = H / dcm / R / M * (1 - F * M / H)
maxDRMaxHit = noDRMaxHit / (1 - (<T>DamageReductionMax - ow)/100)
hitTaken    = m_floor(max(min(RAW, maxDRMaxHit), noDRMaxHit))
```

`partMin = min over <C> of hitTaken`. Conversion smoothing is enabled when any solved part has `pct ≠ 100`.

### Smoothing and result (`:3758-3798`)

- `partMin == m_huge` -> `m_huge`.
- No smoothing: `<T>MaximumHitTaken = round(partMin / <T>EnemyDamageMult)`.
- Smoothing, up to `maxHitSmoothingPasses` = 8 (`Data.lua:308`), starting at `x = partMin`:

```
_, parts   = calcs.takenHitFromDamage(x, T, actor)
pools      = calcs.reducePoolsByDamage(nil, parts, actor)
over       = pools.OverkillDamage - pools.hitPoolRemaining
ratio      = max over part types of (over + <part>TotalHitPool) / <part>TotalHitPool   (1 if <= 0)
step       = (n > 1 and prev valid) ? min(|(over - prev) / prev|, 2) : 1
adjust     = step > 1 ? -over / step : (n > 1 ? -over * step : 0)
x          = (x + adjust) / sqrt(ratio);   stop when |over| < 1
<T>MaximumHitTaken = round(x / <T>EnemyDamageMult)
```

Enemy crit (`EnemyCritEffect`) is not divided out. `SecondMinimalMaximumHitTaken` = second-smallest of the five `<T>MaximumHitTaken` values (`:3848-3858`).

---

## DoT EHP and degens

### DoT EHP (`:3861-3871`)

`<T>DotEHP = <T>TotalPool / <T>TakenDotMult`.

### Self-inflicted degen (`:3873-3925`)

```
for each source T with base = Sum(BASE, <T>Degen) > 0, for each C in dotShift[T]:
    <C>BuildDegen += base * dotShift[T][C]/100 * <C>TakenDotMult
TotalBuildDegen = Σ   (nil if 0)
```

### Splitting degen across pools (`:3962-4003`, same rule at `:4206-4228`)

`m = (<T>MindOverMatter + sharedMindOverMatter)/100`, `b = <T>EnergyShieldBypass/100`, `d` = degen of type `<T>`:

| Condition | life | ES | mana |
|---|---|---|---|
| `EnergyShieldRegenRecovery > 0`, `EnergyShieldProtectsMana` | `d * (1 - m)` | `d * (1 - b) * m` | `d * b * m` |
| `EnergyShieldRegenRecovery > 0`, otherwise | `d * b * (1 - m)` | `d * (1 - b)` | `d * b * m` |
| no ES regen | `d * (1 - m)` | 0 | `d * m` |

`Net<Pool>Regen = <Pool>RegenRecovery - Σ<pool degen>`; `TotalNetRegen` sums life, mana, ES and ward.

### Enemy DoT and enemy ailments (`:4024-4169`)

- `DamageOverTime` category: each type's configured damage (or placeholder) is spread through `dotShift` and multiplied by `<C>TakenDotMult` into `<C>EnemyDegen`.
- Otherwise, ailments from enemy hits:

```
enemyCritAilmentEffect = 1 + EnemyCritChance/100 * 0.5 * (1 - CritExtraDamageReduction/100)
igniteChance (if SelfIgniteEffect ≠ 0, IgniteAvoidChance < 100, SelfIgniteDuration ≠ 0):
    base = enemy Sum(BASE, IgniteChance, ElementalAilmentChance, AilmentChance)
    crit = CritsOnYouDontAlwaysApplyElementalAilments ? 0 : ((EnemyCritChance > 10.1 or base > 0) ? EnemyCritChance : 0)
    igniteChance = (crit + (1 - crit/100) * base) * (1 - IgniteAvoidChance/100)
poisonChance = enemy Sum(BASE, PoisonChance) * (1 - PoisonAvoidChance/100)        -- same gating on Poison
bleedChance  = 0
```

For each ailment with chance > 0 (the chance only gates inclusion, it does not scale the result):

```
base = Σ_{src} <src>TakenDamage * <A>PercentBase * (enemyCritAilmentEffect / EnemyCritEffect) * Self<A>Effect / 100
<C>EnemyDegen += base * dotShift[<A type>][C]/100 * <C>TakenDotMult
```

| Ailment | Sources | Degen type | `<A>PercentBase` |
|---|---|---|---|
| Ignite | Fire (all types if enemy `AllDamageIgnites`) | Fire | 1200/60/100 = 0.2 per s |
| Poison | Physical, Chaos | Chaos | 1200/60/100 = 0.2 per s |
| Bleed | Physical | Physical | 900/60/100 = 0.15 per s (never active) |

`PercentBase` values: `Data.lua:270-274`, `Misc.lua:87-89`. `TotalDegen = TotalBuildDegen + ΣEnemyDegen`; when it differs from `TotalBuildDegen`, `ComprehensiveNet<Pool>Regen = <Pool>RegenRecovery + <Pool>RecoupRecoveryAvg - pool share of all degen` (life also subtracts `LifeLossLostAvg`) (`:4170-4248`).

---

## Life loss over time and PvP

### Life loss prevention payback (`:3529-3563`)

```
lost = LifeLossLostOverTime * Sum(LifeLossLost)/100 + LifeBelowHalfLossLostOverTime * Sum(LifeLossBelowHalfLost)/100
LifeLossLostMax = lost / 4
LifeLossLostAvg = lost / (EHPSurvivalTime + 4)
netLifeRecoupAndLossLostOverTime{Max,Avg} = LifeRecoupRecovery{Max,Avg} - LifeLossLost{Max,Avg}
```

Recoup totals (`:3440-3527`) are recovery mechanics; see [attributes-and-pools.md](attributes-and-pools.md).

### PvP scaling (`:3586-3632`, only with `configInput.PvpScaling`)

```
T  = enemySkillTime;  Mult = (enemyMultiplierPvpDamage or 100)/100
pN = (PhysicalTakenHit + ChaosTakenHit) / totalTakenHit
nonEle = (totalTakenHit / T / 90)^0.57  * T * 90  * pN          -- PvpNonElemental2 = 90, PvpNonElemental1 = 0.57
ele    = (totalTakenHit / T / 150)^0.55 * T * 150 * (1 - pN)    -- PvpElemental2 = 150, PvpElemental1 = 0.55
PvPTotalTakenHit = (nonEle + ele) * Mult
```

Constants: `Data.lua:312-315`.
