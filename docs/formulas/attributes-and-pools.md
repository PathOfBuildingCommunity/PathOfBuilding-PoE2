# Attributes, Pools, Charges and Buffs

Scope: attributes, base character stats, Life/Mana/Spirit/Energy Shield/Ward pool sizing, reservation, charges, self-buffs, action speed, and buff/aura/curse application. Regeneration, recharge, recoup and leech are in [recovery.md](recovery.md). Notation is defined in [README.md](README.md).

## Contents

- [Evaluation order](#evaluation-order)
- [Rounding helpers](#rounding-helpers)
- [Constants](#constants)
- [Base character stats](#base-character-stats)
- [Attributes](#attributes)
- [Attribute requirements](#attribute-requirements)
- [Life, Mana and Spirit](#life-mana-and-spirit)
- [Energy Shield and Ward pool sizing](#energy-shield-and-ward-pool-sizing)
- [Reservation](#reservation)
- [Recoverable pools](#recoverable-pools)
- [Charges](#charges)
- [Self-buffs and conditions (doActorMisc)](#self-buffs-and-conditions-doactormisc)
- [Action speed](#action-speed)
- [Buffs, auras and curses](#buffs-auras-and-curses)

## Evaluation order

`calcs.perform` (`src/Modules/CalcPerform.lua:1193`) runs these steps in order. Later steps see mods added by earlier ones.

| Step | Code | Line |
|---|---|---|
| Merge keystones | `mergeKeystones` | `CalcPerform.lua:1201` |
| Merge flask / charm buffs (combat mode) | `mergeFlasks(..., false, true)`, `mergeCharms` | `CalcPerform.lua:1855` |
| Attributes, conditions, attribute bonuses | `doActorAttribsConditions` | `CalcPerform.lua:1863` |
| Attribute requirements | inline | `CalcPerform.lua:1884` |
| Collect buffs/auras/debuffs/curses | buff loop | `CalcPerform.lua:2028` |
| Flask recovery mods | `mergeFlasks(..., true, ...)` | `CalcPerform.lua:2942` |
| Early charge pass | `doActorCharges` | `CalcPerform.lua:2946` |
| Curse slots, guards, apply buffs | inline | `CalcPerform.lua:3018`-`3175` |
| Charges and misc buffs (player, minion) | `doActorCharges`, `doActorMisc` | `CalcPerform.lua:3260` |
| Pre-compute Life/Mana/Spirit | `calcs.doActorLifeManaSpirit` | `CalcPerform.lua:3314` |
| Enemy charges/misc | `doActorCharges`, `doActorMisc` | `CalcPerform.lua:3376` |
| Defence (pools, reservation, regen, recharge) | `calcs.defence` | `CalcPerform.lua:3451` |
| EHP estimations, then offence | `calcs.buildDefenceEstimations`, `calcs.offence` | `CalcPerform.lua:3506`, `3510` |

`calcs.doActorLifeManaSpirit` is called several times (`CalcDefence.lua:1000`, `1203`, `1648`); the last call (`1648`) produces the final pools after ES/Ward conversion has added `ExtraLife`/`LifeTotal` mods.

## Rounding helpers

| Helper | Definition | Source |
|---|---|---|
| `round(x)` | `floor(x + 0.5)` | `src/Modules/Common.lua:722` |
| `round(x, d)` | `floor(x * 10^d + 0.5) / 10^d` | `src/Modules/Common.lua:722` |
| `floor(x, d)` | `floor(x * 10^d + 0.0001) / 10^d` | `src/Modules/Common.lua:734` |
| `m_modf(x)` | truncation toward zero | Lua `math.modf` |
| `calcLib.val(db, name)` | `BASE * calcLib.mod(name)` if `BASE ~= 0`, else `0` | `src/Modules/CalcTools.lua:50` |

`Multiplier` and `PerStat` tags compute `floor(value / div + 0.0001)` then `modValue * mult + base` (`src/Classes/ModStore.lua:530`, `549`, `625`).

## Constants

From `data.misc` (`src/Modules/Data.lua:239`), `data.characterConstants` (`src/Data/Misc.lua:144`) and `data.gameConstants` (`src/Data/Misc.lua`).

| Constant | Value | Meaning |
|---|---|---|
| `characterConstants["life_per_level"]` | 12 | Life per level |
| `characterConstants["mana_per_level"]` | 4 | Mana per level |
| `characterConstants["accuracy_rating_per_level"]` | 6 | Accuracy per level |
| `characterConstants["base_evasion_rating"]` | 7 | Flat base evasion |
| `characterConstants["max_power_charges"]` / frenzy / endurance | 3 / 3 / 3 | Base max charges |
| `characterConstants["base_max_fortification"]` | 20 | Base max Fortification |
| `characterConstants["base_presence_radius"]` | 40 | Presence radius (units of 0.1 m) |
| `gameConstants["BaseMaximumRage"]` | 30 | Base max Rage |
| `misc.AccuracyPerDexBase` | 6 | Accuracy per Dexterity |
| `misc.LowPoolThreshold` | 0.35 | "Low Life/Mana/ES" fraction |
| `misc.TemporalChainsEffectCap` | 75 | Cap on negative `TemporalChainsActionSpeed` |
| `misc.SurroundedRadiusBase` | 30 | Surrounded radius |
| `nonDamagingAilment.Chill.default` / `.max` | 30 / 50 (`ChillMaxEffect`) | Self-chill magnitude |

Recovery-related constants (mana regen, ES recharge, leech) are listed in [recovery.md](recovery.md#constants).

## Base character stats

Added once per player modDB in `calcs.initEnv` / `calcs.initModDB` (`src/Modules/CalcSetup.lua`). `Level` multiplier = `clamp(characterLevel, 1, 100)` (`CalcSetup.lua:980`).

| Stat | Formula / value | Source |
|---|---|---|
| `Str`, `Dex`, `Int` BASE | class `base_str` / `base_dex` / `base_int` from tree data | `CalcSetup.lua:977` |
| `Life` BASE | `12 * Level + 16` | `CalcSetup.lua:982` |
| `Mana` BASE | `4 * Level + 30` | `CalcSetup.lua:983` |
| `Spirit` BASE | 0 (plus item `spiritValue`, `CalcSetup.lua:1720`) | `CalcSetup.lua:986` |
| `Evasion` BASE | 7 | `CalcSetup.lua:989` |
| `Accuracy` BASE | `6 * Level - 6` | `CalcSetup.lua:990` |
| `PowerChargesMax`, `FrenzyChargesMax`, `EnduranceChargesMax` | 3 each | `CalcSetup.lua:39`-`41` |
| `ChargeDuration` | 15 (seconds) | `CalcSetup.lua:38` |
| `InspirationChargesMax` / `BloodChargesMax` | 5 / 5 | `CalcSetup.lua:46`, `51` |
| `MaximumRage` | 30 | `CalcSetup.lua:42` |
| `MaximumFortification` | 20 | `CalcSetup.lua:1001` |
| `EnemyCurseLimit` / `EnemyMarkLimit` / `SocketedCursesHexLimitValue` | 1 / 1 / 1 | `CalcSetup.lua:1015`-`1017` |
| `CharmLimit` | 0 (final limit capped at 3, `CalcPerform.lua:1775`) | `CalcSetup.lua:1030` |
| `ManaDegenPercent` | 1 per `EffectiveManaBurnStacks` | `CalcSetup.lua:1031` |
| `LifeDegenPercent` | 1 per `WeepingWoundsStacks` | `CalcSetup.lua:1032` |
| `PresenceRadius` / `SurroundedRadius` | 40 / 30 | `CalcSetup.lua:111`-`112` |

Leech caps, inherent mana regen and ward regen base mods are in [recovery.md](recovery.md#base-recovery-mods).

Minion base life: `Life BASE = floor(lifeTable[level] * minionData.life)` (times `mapLevelLifeMult` if hostile); `minionData.energyShield` becomes `LifeConvertToEnergyShield BASE = energyShield * 100` (`CalcPerform.lua:1060`-`1067`).

## Attributes

### Totals (`calculateAttributes`, `CalcPerform.lua:233`)

Evaluated twice, because conditions like `StrHigherThanInt` can feed back into attribute mods.

```
Str = max(round(calcLib.val(modDB, "Str")), 0)      -- same for Dex, Int
LowestAttribute = min(Str, Dex, Int)
TotalAttr = Str + Dex + Int                          -- CalcPerform.lua:489
```

Conditions set: `TwoHighestAttributesEqual`, `<A>HigherThan<B>` for all six pairs (strict `>`), `<A>HighestAttribute` (`>=` both others), `IntSingleHighestAttribute` / `DexSingleHighestAttribute` (strict). `Devotion` and `Tribute` outputs are plain `Sum("BASE")` (`CalcPerform.lua:492`).

The calc modules have no Omniscience or attribute-to-attribute conversion; "all attributes" mods are split into `Str`/`Dex`/`Int` at parse time.

### Inherent attribute bonuses (`CalcPerform.lua:495`)

`k = 2` if `Flag("DoubledInherentAttributeBonuses")`, else 1. Skipped entirely with `NoAttributeBonuses`.

| Attribute | Grants | Blocked by |
|---|---|---|
| Str | `Life BASE = Str * 2 * k` (`Str * 1 * k` with `HalvesLifeFromStrength`) | `NoStrengthAttributeBonuses`, `NoStrBonusToLife` |
| Dex | `Accuracy BASE = Dex * (Override("DexAccBonusOverride") or 6) * k` | `NoDexterityAttributeBonuses`, `NoDexBonusToAccuracy` |
| Int | `Mana BASE = Int * 2 * k` | `NoIntelligenceAttributeBonuses`, `NoIntBonusToMana` |

The code grants no evasion from Dex and no energy shield from Int.

### Other effects computed with attributes

- Shrines, before pools are sized (`CalcPerform.lua:449`): `shrineEffect = 1 + INC(BuffEffectOnSelf, ShrineBuffEffect)/100`. `MassiveShrine` gives `Life INC` and `AreaOfEffect INC` `floor(40 * shrineEffect)`; `LesserMassiveShrine` gives `floor(20 * shrineEffect)`. `Gigantic` gives `Life MORE 20` and `Damage MORE 20`.
- Shapeshift forms (`CalcPerform.lua:398`-`417`): Wyvern form adds `EnergyShieldRechargeFaster INC 50`.
- Presence / Surrounded radius (`calcBuffRadius`, `CalcPerform.lua:203`):
  `r = Override or BASE * (1 + INC_radius/100) * More_radius`, `area = Override or pi*r^2 * (1 + INC_area/100) * More_area`, `<Key>Radius = floor(sqrt(area / pi))`. `EnemyInPresence` is `PresenceRadius >= enemyDistance`; `Surrounded` additionally needs `SurroundedMinimum == 1`.

## Attribute requirements

`CalcPerform.lua:1884`-`1986`.

```
reqMultItem   = calcLib.mod(GlobalAttributeRequirements, GlobalItemAttributeRequirements)
reqMultWeapon = calcLib.mod(GlobalAttributeRequirements, GlobalItemAttributeRequirements, GlobalWeaponAttributeRequirements)
reqMultGem    = calcLib.mod(GlobalAttributeRequirements, GlobalGemAttributeRequirements)
req = floor(baseReq * mult)          -- "Support Gems" source: floor(baseReq), no multiplier
Req<Attr> = max req over all sources
```

- `IgnoreAttributeRequirements` sets the requirement to 0.
- `StrengthSatisfiesMeleeWeaponsAndSkills`: for melee weapons/gems, a Dex/Int requirement is compared against `max(attr, Str)`.
- `GemAttributeRequirementsSatisfiedByHighestAttribute`: gem requirements are compared against the highest of Str/Dex/Int.

## Life, Mana and Spirit

`calcs.doActorLifeManaSpirit`, `src/Modules/CalcDefence.lua:74`. For each `res` in `Life`, `Mana`, `Spirit`:

```
base  = Sum("BASE", res)
extra = Sum("BASE", "Extra" .. res)        -- from pool conversion, CalcDefence.lua:1455
total = Sum("BASE", res .. "Total")        -- from conversion of "Total" bases
conv  = min(Sum("BASE", res.."ConvertToEnergyShield", res.."ConvertToArmour", res.."ConvertToEvasion"), 100)
output[res] = Override(res) or max(round((base * (1 - conv/100) + extra) * (1 + INC/100) * More + total), 1)
```

(`CalcDefence.lua:87`-`96`.) Notes:

- Converted-away base is removed before scaling; base converted in from other pools (`extra`) is scaled by this pool's INC/MORE; `total` is added after scaling.
- Chaos Inoculation: `Life = 1`, condition `FullLife` (`CalcDefence.lua:124`).
- `LowLifePercentage = 100 * (Sum("BASE", "LowLifePercentage") or 0.35)`; `FullLifePercentage = 100 * (Sum("BASE", "FullLifePercentage") or 1.0)` (`CalcDefence.lua:80`-`83`).
- `LowestOfMaximumLifeAndMaximumMana = min(Life, Mana)` (`CalcDefence.lua:128`).
- `ConvertArmourESToLife` adds each armour slot's base ES as `Life BASE` (`CalcPerform.lua:1467`).

### Darkness

`calcs.doActorDarkness` (`CalcDefence.lua:134`):

```
Darkness = Sum("BASE", "Darkness") * (1 + INC/100)        -- no MORE, no rounding
ReservedDarkness = min(Sum("BASE", "ReservedDarkness"), Darkness)
UnreservedDarkness = Darkness - ReservedDarkness
```

## Energy Shield and Ward pool sizing

Inside `calcs.defence`, block "Primary defences" (`CalcDefence.lua:1199`-`1487`). Armour/Evasion use the same machinery but are documented in [defence.md](defence.md).

### Bases

- Per armour slot (`Helmet`, `Gloves`, `Boots`, `Body Armour`, `Weapon 2`, `Weapon 3`): `item:GetArmourDataValue("EnergyShield" | "Ward", level)`. Body Armour value doubled with `DoubleBodyArmourDefence`.
- Global base: `Sum("BASE", mods...)`, or `Override(mods...)` if present.
- `ConvertBodyArmourArmourEvasionToWard`: adds `Ward BASE = (bodyArmour + bodyEvasion) * BodyArmourArmourEvasionToWardPercent / 100` (`CalcPerform.lua:1533`) and reduces the body armour's Armour/Evasion bases by the same percentage.

### Conversion between pools

`resourceList` (`CalcDefence.lua:1356`) contains `Armour`, `Evasion`, `EnergyShield`, `Life`, `Mana`, `Ward`.

| Pool | Scaling mods | "Total" mod |
|---|---|---|
| `EnergyShield` | `EnergyShield`, `Defences` | `EnergyShieldTotal` |
| `Ward` | `Ward`, `Defences` (+ INC `EnergyShield` with `EnergyShieldToWard`) | `WardTotal` |
| `Life` / `Mana` | handled by `doActorLifeManaSpirit` | `LifeTotal` / `ManaTotal` |

For each source pool:

```
rate[target] = CannotBeConverted ? 0 : min(Sum("BASE", src.."ConvertTo"..target), 100)
totalConversion = min(sum of rate[target], 100)
effective rate = rate[target] + Sum("BASE", src.."GainAs"..target)
```

- Defence source (Armour/Evasion/ES/Ward): each slot base contributes `slotBase * rate / 100` to the target's same slot (defence target) or to the target's global base (Life/Mana target); the source slot base is then multiplied by `(100 - totalConversion) / 100`. The global and "Total" bases move the same way (`CalcDefence.lua:1398`-`1422`, `1440`-`1443`).
- Life/Mana source: `targetBase = round(globalBase * rate / 100)` and `round(totalBase * rate / 100)` (`CalcDefence.lua:1428`). The source's own reduction is applied by `conv` in `doActorLifeManaSpirit`.
- Life/Mana targets receive `Extra<Pool>` and `<Pool>Total` BASE mods (`CalcDefence.lua:1455`).

### Final values

```
EnergyShield = sum over slots(slotBase * INC_slot * More_slot) + globalBase * INC * More + totalBase
             -- INC/More via calcLib.mods(modDB, {slotName = slot}, mods...)
MaximumEnergyShield = Override("EnergyShield") or max(round(EnergyShield), 0)
EnergyShield = MaximumEnergyShield, or 0 with CannotHaveES
Ward = max(round(Ward), 0)
```

(`CalcDefence.lua:1444`-`1475`.) `Gear:EnergyShield` / `Gear:Ward` are the summed slot bases.

### Energy shield recovery cap

`CalcDefence.lua:1480`-`1487`:

- `CappingES` is true if `ArmourESRecoveryCap` and `Armour < EnergyShield`, or `EvasionESRecoveryCap` and `Evasion < EnergyShield`, or the `conditionLowEnergyShield` config is set.
- When capping: `EnergyShieldRecoveryCap` = `min(Armour, Evasion)` (both flags), `Armour`, `Evasion`, or `EnergyShield`; with low-ES config it is further `min(EnergyShield * 0.35, cap)`.
- Otherwise `EnergyShieldRecoveryCap = EnergyShield`.

## Reservation

`calcs.doActorLifeManaSpiritReservation`, `CalcDefence.lua:177`.

### Which skills reserve

A skill reserves if it is active in the actor's weapon set (or `reservesInAllWeaponSets`) and either has `SkillType.HasReservation` (or `SupportedByAutoexertion`) without `ReservationBecomesCost`, or is a totem skill with `AncestralBond`.

### Base reservation per skill

| Field | Source |
|---|---|
| `Mana/Spirit/Life` flat | `skillData.<pool>ReservationFlat` or `grantedEffectLevel.<pool>ReservationFlat` |
| `Mana/Spirit/Life` percent | `skillData.<pool>ReservationPercent` or `grantedEffectLevel.<pool>ReservationPercent` |
| Spirit flat | `+ Sum("BASE", "ExtraSpirit")` |
| `ManaCostGainAsReservation` | Spirit flat = `Sum("BASE", "ManaCostBase") + cost.Mana` |
| `LifeCostGainAsReservation` | Life flat = `Sum("BASE", "LifeCostBase") + cost.Life` |
| Blasphemy | each pool flat `+= blasphemyReservationFlat<pool> * (number of supported curses)` |
| Companions / Spectres | spirit percent / flat from `minionData.companionReservation` / `spectreReservation` |
| `BloodMagicReserved` | Mana flat and percent move to Life |
| `LifeReservePercentPerSpirit = r` | Life percent `+= SpiritFlat * r + SpiritPercent * r`; Spirit zeroed |

(`CalcDefence.lua:203`-`256`.)

### Scaling (`CalcDefence.lua:257`-`297`)

```
mult   = floor(More("ReservationMultiplier"), 4)
more   = More(<pool>Reserved, Reserved)
inc    = Sum("INC", <pool>Reserved, Reserved)
eff    = max(Sum("INC", <pool>ReservationEfficiency, ReservationEfficiency), -100)
effMore = More(<pool>ReservationEfficiency, ReservationEfficiency)

reservedFlat    = max(round(baseFlat * mult * (100 + inc)/100 * more / (1 + eff/100) / effMore, 0), 0)
reservedPercent = max(round(basePercent * mult * (100 + inc)/100 * more / (1 + eff/100) / effMore, 2), 0)
```

- Both are 0 unless `more > 0`, `inc > -100` and the base is non-zero.
- `skillData.<pool>ReservationFlatForced` / `PercentForced` override the computed value.
- Then multiplied by `activeMineCount` (mines), by `(activeStageCount + 1)` for Blood Sacrament, and, for `SkillType.MultipleReservation` or Ancestral Bond totems, the flat part only by `max(count - Sum("BASE", "MinionFreeSpiritCount"), 0)`.
- Per skill, `skillData.<pool>ReservedBase = reservedFlat + ceil(maxPool * reservedPercent / 100)` when the percent is non-zero.

### Pool totals (`CalcDefence.lua:338`)

```
reserved = sum(reservedFlat) + ceil(maxPool * sum(reservedPercent) / 100)
<Pool>Reserved          = min(reserved, maxPool)
<Pool>Unreserved        = maxPool - reserved               -- can be negative
<Pool>ReservedPercent   = min(reserved / maxPool * 100, 100)
<Pool>UnreservedPercent = (maxPool - reserved) / maxPool * 100
```

- `ExtraLifeReserved` (BASE, percent) seeds the Life percent total; `Extra<Pool>Reserved` and `HasUncancellableReservation` percents add to the uncancellable total. `<Pool>CancellableReservation = 100 - uncancellable`; `<Pool>UncancellableReservation = min(uncancellable, 0)`.
- Condition `Low<Pool>` if `(maxPool - reserved) / maxPool <= (Sum("BASE", "Low<Pool>Percentage") or 0.35)`.
- `GrantReserved<Pool>AsAura`: adds `ExtraAura` with value `floor(modValue * min(reserved, maxPool))`.

## Recoverable pools

- `LifeRecoverable = LifeUnreserved`; with the `conditionLowLife` config, `min(Life * LowLifePercentage / 100, LifeUnreserved)` and `CappingLife = true`. With `DamageInsteadReservesLife`: `LifeCancellableReservation / 100 * Life`. Final `max(LifeRecoverable, 1)` (`CalcDefence.lua:2864`-`2878`).
- ES equivalent: `EnergyShieldRecoveryCap` (see above).

## Charges

`doActorCharges`, `CalcPerform.lua:862`. Runs for player, minion and enemy.

### Limits and durations

```
PowerChargesMax     = Override or max(Sum("BASE", "PowerChargesMax"), 0)
FrenzyChargesMax    = Override or max(<MaximumFrenzyChargesIsMaximumPowerCharges ? PowerChargesMax : Sum BASE>, 0)
EnduranceChargesMax = max(Override or <party member's value> or <MaximumEnduranceChargesIsMaximumFrenzyCharges ? FrenzyChargesMax : Sum BASE>, 0)
<X>ChargesMin       = max(Sum("BASE", "<X>ChargesMin"), 0)
<X>ChargesDuration  = floor(Sum("BASE", "ChargeDuration") * calcLib.mod(<X>ChargesDuration, ChargeDuration))
```

(`CalcPerform.lua:868`-`889`.) Other maxima (`SiphoningChargesMax`, `ChallengerChargesMax`, `BlitzChargesMax`, `InspirationChargesMax`, `CrabBarriersMax`, `BloodChargesMax`, `SpiritChargesMax`) are `max(Sum("BASE"), 0)`. Brutal / Absorption / Affliction max and min mirror Endurance / Power / Frenzy when the matching `...EqualsMaximum...` / `...EqualsMinimum...` flags are set (`CalcPerform.lua:894`-`899`).

### Current counts (`CalcPerform.lua:919`-`993`)

```
if Condition:Use<X>Charges: <X>Charges = Override(<X>Charges) or <X>ChargesMax
<X>Charges = max(<X>Charges, min(<X>ChargesMax, <X>ChargesMin))
Removable<X>Charges = max(<X>Charges - <X>ChargesMin, 0)
RemovablePowerCharges += Multiplier:ExtraConsumablePowerCharges   (only if removable > 0)
```

- `Minimum<X>ChargesIsMaximum<X>Charges` sets min to max first.
- `PowerChargesConvertToAbsorptionCharges` (and Frenzy -> Affliction, Endurance -> Brutal): the converted charge count is `max(<X>Charges, min(altMax, altMin))` and `<X>Charges = 0`.
- `HaveMaximum<X>Charges` forces count to max.
- Inspiration = `Override or max` for the player; Ghost Shrouds = `Override or 3`; `BloodCharges = min(Override or max, max)`; `SpiritCharges = min(Override or 0, max)`.
- `TotalCharges = Power + Frenzy + Endurance`.

Counts are exported as multipliers (`PowerCharge`, `PowerChargeMax`, `FrenzyCharge`, `EnduranceCharge`, `Removable...`, `TotalCharges`, etc., `CalcPerform.lua:996`). The calc modules grant no inherent per-charge bonuses; every charge effect comes from mods tagged `Multiplier:PowerCharge` etc.

## Self-buffs and conditions (doActorMisc)

`doActorMisc`, `CalcPerform.lua:584`, combat mode only. `e = 1 + Sum("INC", "BuffEffectOnSelf")/100` unless stated otherwise.

| Effect | Formula | Line |
|---|---|---|
| Cruelty | `Multiplier:Cruelty = Override or 40` | 593 |
| Minimum Rage | `Multiplier:Rage = max(Rage, Sum BASE MinimumRage)` | 596 |
| Fortification | `max = Override or Sum BASE MaximumFortification`; `stacks = Override(FortificationStacks) or alliedFortify or min(MinimumFortification, max) or max`; `DamageTakenWhenHit MORE -floor(e * stacks)` (skipped with `Condition:NoFortificationMitigation`); `HaveMaximumFortification` if `stacks >= max`; `BuffOnSelf +1` | 605 |
| Onslaught | `effect = floor(10 * (1 + flaskInc + INC(OnslaughtEffect, BuffEffectOnSelf)/100))`; `flaskInc` = best Silver Flask `(item effectInc + INC FlaskEffect [+ MagicUtilityFlaskEffect])/100`, only if a Silver Flask is active. Attack and cast `Speed INC 2*effect`, `WarcrySpeed INC 2*effect`, `MovementSpeed INC effect` | 621 |
| Fanaticism (main skill self-cast) | `f = floor(75 * e)`: cast `Speed MORE f`, `Cost INC -f`, `AreaOfEffect INC f` | 653 |
| Unholy Might | `DamageGainAsChaos BASE 0.3 * e` per `Multiplier:UnholyMightMagnitude` (100) | 659 |
| Chaotic Might | `PhysicalDamageGainAsChaos BASE floor(30 * e)` | 664 |
| Adrenaline | `Damage INC floor(100e)`, attack/cast `Speed INC floor(25e)`, `MovementSpeed INC floor(25e)`, `PhysicalDamageReduction BASE floor(10e)` | 668 |
| Convergence | `ElementalDamage MORE floor(30e)` | 676 |
| Elusive | `mod = ((1 + inc/100) * More(ElusiveEffect, BuffEffectOnSelf) * 100 + (Override ElusiveEffectMinThreshold or 0)) / 2`, `inc` = INC(ElusiveEffect, BuffEffectOnSelf) + max skill `ElusiveEffect` (+ Nightblade); `Override(ElusiveEffect)` caps it. `AvoidAllDamageFromHitsChance BASE floor(15 * mod/100)`, `MovementSpeed INC floor(30 * mod/100)` | 694 |
| Blind | `Accuracy` and `Evasion MORE floor(-20 * b)` (`+20` if reversed), `b = 1 + INC(BlindEffect, BuffEffectOnSelf)/100`, capped by `Override(BlindEffect)/100` | 744 |
| Chill (self) | `min(max(floor(chillVal * (calcLib.mod(SelfChillEffect) + chillSelf)), 0), Override ChillMax or 50)` as `ActionSpeed INC -x`; `chillVal = Override ChillVal or 30` | 756 |
| Freeze (self) | `ActionSpeed INC -max(floor(70 * calcLib.mod(SelfChillEffect)), 0)` | 767 |
| Leeching on full pool | `CanLeechLifeOnFullLife` (not Ghost Reaver) sets `Leeching`, `LeechingLife`; ES version likewise | 776 |
| Rage | see below | 784 |
| Mana Burn | `stacks = min(config, MaxManaBurnStacks or 9999) + EffectiveManaBurnStacks`; goes to `Multiplier:EffectiveManaBurnStacks` (or `WeepingWoundsStacks`), which drives `ManaDegenPercent`/`LifeDegenPercent` | 805 |
| Covered in Ash / Frost | enemy `Fire/ColdDamageTaken INC min(effect, 20)` | 819 |

Rage (`CalcPerform.lua:784`-`804`):

```
MaximumRage = Sum("BASE", "MaximumRage") * calcLib.mod("MaximumRage")
Rage        = max(min(Multiplier:RageStack, MaximumRage), MinimumRage)
RageEffect  = Override or floor(Rage * calcLib.mod("RageEffect"))
Damage MORE RageEffect   (attacks; spells with Condition:RageSpellDamage)
InherentRageLossDelay = 2 + Sum("BASE", "InherentRageLossDelay")
InherentRageLoss      = 10 * (1 + INC(InherentRageLoss)/100)    -- 0 with InherentRageLossIsPrevented
```

Rage regeneration goes through the shared regen loop, see [recovery.md](recovery.md#regeneration-and-degeneration).

Other `calcs.perform` self-effects: Alchemist's Genius `FlaskEffect INC floor(10e)`, `FlaskChargesGained INC floor(20e)` (`CalcPerform.lua:1234`); Consecrated Ground `LifeRegenPercent BASE 5 * g`, `CurseEffectOnSelf INC -50 * g`, `g = 1 + INC(ConsecratedGroundEffect)/100` (`CalcPerform.lua:2005`).

Non-player actors get `Condition:Slowed` if any negative `ActionSpeed`, `MovementSpeed` or `TemporalChainsActionSpeed` INC exists, unless `UnaffectedBySlows` (`CalcPerform.lua:849`).

## Action speed

`calcs.actionSpeedMod`, `CalcPerform.lua:1021`. Stored as `ActionSpeedMod` in `calcs.defence` (`CalcDefence.lua:802`).

```
AS = Sum("INC", "ActionSpeed")                 -- positive values only with UnaffectedBySlows
TC = Sum("INC", "TemporalChainsActionSpeed")   -- positive values only with UnaffectedBySlows
ActionSpeedMod = 1 + (max(-75, TC) + AS) / 100
ActionSpeedMod = max(Max("MinimumActionSpeed") / 100, ActionSpeedMod)
if Max("MaximumActionSpeedReduction"): ActionSpeedMod = min((100 - it) / 100, ActionSpeedMod)
```

Used by `EffectiveMovementSpeedMod = round(MovementSpeedMod * ActionSpeedMod, 3)` (`CalcDefence.lua:1932`) and the enemy skill time (`CalcDefence.lua:1632`).

## Buffs, auras and curses

Collected in the buff loop starting at `CalcPerform.lua:2028`. `modStore` is the skill's mod list for `activeSkillBuff` buffs, otherwise the player modDB. `Mag = calcLib.mod(modStore, skillCfg, "Magnitude")`.

### Same-name merging

`mergeBuff` (`CalcPerform.lua:42`): buffs with the same name do not stack. For each mod with identical parameters, the larger numeric value is kept. Each merged buff list (except `notBuff`) adds 1 to `Multiplier:BuffOnSelf` (`CalcPerform.lua:3140`).

### Scaling by buff type

| Type | Scale applied to the buff's mod list | Line |
|---|---|---|
| `Buff` (self) | `(1 + (INC(BuffEffect, BuffEffectOnSelf, BuffEffectOnPlayer) + INC(<Name>Effect))/100) * More(BuffEffect, BuffEffectOnSelf) * Mag` | 2146 |
| `Buff` (minion) | `INC = skill BuffEffect + minion BuffEffectOnSelf`; `More = skill More(BuffEffect) * minion More(BuffEffectOnSelf) * Mag` | 2162 |
| `Guard` | as `Buff` without `<Name>Effect`; only one non-Vaal guard is applied (Vaal Molten Shell replaces all) | 2178, 3111 |
| `Warcry` | `(1 + INC/100) * More * Mag * warcryPowerBonus * uptime` (see below) | 2191 |
| `Aura` (self) | `(1 + INC(AuraEffect, BuffEffect, BuffEffectOnSelf, AuraEffectOnSelf, AuraBuffEffect, SkillAuraEffectOnSelf)/100) * More(same) * Mag` | 2300 |
| `Aura` (minion) | skill `AuraEffect, BuffEffect` + minion `BuffEffectOnSelf, AuraEffectOnSelf` | 2317 |
| `Aura` (totem copy) | `max((1 + INC(AuraEffect, BuffEffect, AuraBuffEffect)/100) * More * Mag, 0)`; only ES/Armour/Evasion/Resist mods, renamed `Totem...`, integer values become `m_modf(round(v * scale, 2))` | 2348 |
| `Debuff` | `(1 + INC(DebuffEffect)/100) * More(DebuffEffect) * Mag * calcLib.mod(<Name>Magnitude)`, times `stackCount` | 2472 |
| `AuraDebuff` | `(1 + INC(AuraEffect, BuffEffect, DebuffEffect)/100) * More(same) * Mag`, times `stackCount` | 2435 |
| `Curse` | see below | 2485 |
| `Link` (minion) | `(1 + (INC(LinkEffect, BuffEffect) + minion INC(BuffEffectOnSelf, LinkEffectOnSelf))/100) * More(...) * minion More(...) * Mag`; one link only | 2535 |
| Extra auras (`ExtraAura` mods) | `(1 + INC(BuffEffectOnSelf, AuraEffectOnSelf)/100) * More(same)` | 3187 |

- An aura from a party member with a higher `effectMult` blocks the same-name aura from yourself (unless `AlliesAurasCannotAffectSelf`).
- `ExtraAuraEffect` mods are summed per parameter and scaled with each aura.
- `Debuff` stack count = `Multiplier:<stackVar>` capped by `stackLimit` / `Multiplier:<stackLimitVar>`, else `skillData.stackCount or 1`.

### Warcries (`CalcPerform.lua:2191`-`2280`)

```
warcryPower = Override or max(Sum BASE WarcryPower * (1 + INC WarcryPower/100), Sum BASE MinimumWarcryPower)
baseEmpowers = floor(min(warcryPower, WarcryPowerCap) / WarcryPowerPer) + <Name>EmpoweredAttacks
Num<Name>Empowers = (baseEmpowers + ExtraEmpoweredAttacks) * More(ExtraEmpoweredAttacks)
warcryPowerBonus (per mod with div) = floor(min(warcryPower, limit) / div)
uptime = 1 with Condition:WarcryMaxHit, else min(duration / cooldown, 1)
```

### Curse effect (`CalcPerform.lua:2485`-`2532`)

```
inc  = skill INC(CurseEffect) + enemy INC(CurseEffectOnSelf) [+ skill INC(AuraEffect) if aura skill]
more = skill More(CurseEffect) * Mag [* enemy More(CurseEffectOnSelf) for non-marks]
mult = (1 + inc/100) * more         -- 0 for aura curses with SelfAurasOnlyAffectYou
```

- Applied only in effective mode and if the enemy is not `Hexproof` (unless `CursesIgnoreHexproof` or the skill ignores the curse limit / hexproof). Marks always apply.
- `CurseBuff` (curses that buff you): the curse-scaled list is scaled again by `(1 + INC BuffEffectOnSelf/100) * More(BuffEffectOnSelf)`.
- Curses on the player from `ExtraCurse` with `applyToPlayer`: `max((1 + (INC CurseEffectOnSelf + gem INC CurseEffectAgainstPlayer)/100) * More(...), 0)`, skipped if `AvoidCurse >= 100` (`CalcPerform.lua:2971`).
- `CurseEffectOnSelf` output = `max(More * (100 + INC), 0)` (`CalcDefence.lua:2017`).

### Curse limit and slotting (`CalcPerform.lua:3018`-`3110`)

```
EnemyCurseLimit = CurseLimitIsMaximumPowerCharges ? PowerChargesMax : Sum("BASE", "EnemyCurseLimit")   -- base 1
EnemyMarkLimit  = Sum("BASE", "EnemyMarkLimit")                                                         -- base 1
```

- Curses and marks have separate slot lists. Sources are processed in order: player curses, minion curses, ally curses.
- For each curse, slots `1..limit` are scanned: an empty slot is taken; a same-name slot is replaced only if the new priority is higher (otherwise the curse is dropped); otherwise the last slot holding a lower priority curse is replaced.
- Curses with `ignoreCurseLimit` are appended afterwards (same name: replace if higher priority). Socketed-curse-limit curses are appended unless the slot index reaches `SocketedCursesHexLimitValue`.
- `Multiplier:CurseOnEnemy` = number of non-mark curses in slots (`CalcPerform.lua:3160`).

### Curse priority (`determineCursePriority`, `CalcPerform.lua:531`)

```
priority = cursePriority[name] + socketIndex * 100 + slotPriority + sourcePriority
```

| Term | Values (`data.cursePriority`, `src/Modules/Data.lua:341`) |
|---|---|
| `cursePriority[name]` | Temporal Chains 1, Enfeeble 2, Vulnerability 3, Elemental Weakness 4, Flammability 5, Frostbite 6, Conductivity 7, Despair 8, Punishment 9, marks 10-13; others 0 |
| `socketIndex` | gem position in its socket group, capped at 8; 1 if not found |
| `slotPriority` | Weapon 1 1000, Amulet 2000, Helmet 3000, Weapon 2 4000, Body Armour 5000, Gloves 6000, Boots 7000, Ring 1 8000, Ring 2 9000, Ring 3 10000; item-sourced curses in Ring 2/3 use the Ring 1 value |
| `sourcePriority` | 20000 if the skill is an Aura, else 11000 if it comes from an item (`source ~= ""`), else 0 |
