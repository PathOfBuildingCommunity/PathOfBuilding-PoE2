# Defence

Scope: per-stat defensive mechanics computed in `src/Modules/CalcDefence.lua` (resistances, armour/evasion/ES/ward totals, hit/evade/deflect/block/suppression/dodge chances, damage reduction, avoidance, stun, self-ailment modifiers). Damage-taken estimation, EHP and maximum hit are in [defence-ehp.md](defence-ehp.md); life/mana/spirit/ES pool sizing, reservation, regen, recharge, recoup and leech are in [attributes-and-pools.md](attributes-and-pools.md).

Back to [README.md](README.md) for shared notation (`Sum`, `INC`, `More`, `calcLib.mod`, `Override`, `Flag`).

## Contents

1. [Constants](#constants)
2. [Primitive formulas](#primitive-formulas)
3. [Resistances](#resistances)
4. [Armour, evasion, energy shield and ward totals](#armour-evasion-energy-shield-and-ward-totals)
5. [Evade chance](#evade-chance)
6. [Deflection](#deflection)
7. [Block](#block)
8. [Spell suppression and dodge](#spell-suppression-and-dodge)
9. [Damage reduction caps and flat reduction](#damage-reduction-caps-and-flat-reduction)
10. [Avoidance, immunities and self-ailment modifiers](#avoidance-immunities-and-self-ailment-modifiers)
11. [Stun](#stun)
12. [Darkness](#darkness)

---

## Constants

`data.misc` is defined in `src/Modules/Data.lua:239-317`; game/character/monster constants come from `src/Data/Misc.lua` (`data.gameConstants` line 20, `data.characterConstants` line 144, `data.monsterConstants` line 247, `data.playerMinionIntrinsicStats` line 283).

| Constant | Value | Source |
|---|---|---|
| `ResistFloor` | -200 | `Data.lua:248` |
| `MaxResistCap` | 90 | `Data.lua:249` |
| base max resistance (Fire/Cold/Lightning/Chaos) | 75 (`characterConstants["base_maximum_all_resistances_%"]`) | `CalcSetup.lua:27-30` |
| base Totem max resistance | 75 | `CalcSetup.lua:31-34` |
| elemental resistance penalty | `configInput.resistancePenalty`, default -60 (endgame); options 0..-60 per act | `CalcSetup.lua:993-995`, `ConfigOptions.lua:113` |
| base Chaos resistance | 0 | `CalcSetup.lua:996` |
| base Totem resistance | 40 elemental, 20 chaos | `CalcSetup.lua:997-1000` |
| `ArmourRatio` | 10 | `Data.lua:261` |
| `DamageReductionCap` | 90 (`characterConstants["maximum_physical_damage_reduction_%"]`) | `Data.lua:246`, `Misc.lua:150` |
| `EvadeChanceCap` | 95 (`gameConstants["DefaultMaxEvadeChancePercent"]`) | `Data.lua:250`, `Misc.lua:111` |
| `DeflectionChanceCap` | 95 | `Data.lua:251` |
| `DeflectEffect` | 40 (`gameConstants["BasePercentDamageDeflected"]`) | `Data.lua:256`, `Misc.lua:112` |
| `BlockChanceCap` | 90 | `Data.lua:253` |
| `BaseBlockChanceMax` / `BaseSpellBlockChanceMax` | 50 (`object_inherent_base_maximum_block_%_from_ot`) | `CalcSetup.lua:35-36`, `Misc.lua:151` |
| `SuppressionChanceCap` | 100 | `Data.lua:254` |
| `SuppressionEffect` | 50 | `Data.lua:255` |
| `DodgeChanceCap` (attack) | 75 | `Data.lua:252` |
| `SpellDodgeChanceMax` base mod | 75 | `CalcSetup.lua:37` |
| `AvoidChanceCap` | 75 | `Data.lua:257` |
| `LowPoolThreshold` | 0.35 | `Data.lua:243` |
| `ServerTickRate` | 1 / 0.033 (about 30.3 ticks/s) | `Data.lua:241` |
| `StunBaseDuration` | 0.5 s (`characterConstants["stun_base_duration_override_ms"]` = 500) | `Data.lua:286`, `Misc.lua:224` |
| `MinionBaseStunDuration` | (500 + 500) / 1000 = 1.0 s (monster + player-minion intrinsic) | `Data.lua:287`, `Misc.lua:279,284` |
| `StunBaseMult` | 200 | `Data.lua:285` |
| `MinStunChanceNeeded` | 20 | `Data.lua:284` |
| `MeleeStunMult` | 0.33 (`monsterConstants["melee_hit_damage_stun_multiplier_+%_final_from_ot"]` = 33) | `Data.lua:288`, `Misc.lua:262` |
| `PhysicalStunMult` | 1.0 (`monsterConstants["physical_hit_damage_stun_multiplier_+%_final_from_ot"]` = 100) | `Data.lua:289`, `Misc.lua:263` |
| base `AilmentThreshold` | 50% of `Life` (BASE 50 with `PercentStat` Life, percent 1) | `CalcSetup.lua:76` |
| enemy `Accuracy` | `data.monsterAccuracyTable[enemyLevel]` (e.g. level 82 = 2114, level 90 = 2821) | `CalcSetup.lua:1050`, `Misc.lua:7` |

---

## Primitive formulas

| Function | Formula | Source |
|---|---|---|
| `calcs.hitChance(evasion, accuracy, uncapped)` (player hitting enemy) | if `accuracy < 0`: 5. Else `raw = accuracy * 1.25 / (accuracy + evasion * 0.3) * 100`; result `max(min(round(raw), 100), 5)`, or `max(round(raw), 5)` when `uncapped` | `CalcDefence.lua:33-39` |
| `calcs.monsterHitChance(evasion, accuracy)` (enemy hitting you) | if `accuracy < 0`: 5. Else `raw = (1 - 0.95 * evasion / (evasion + 4 * accuracy)) * 100`; result `max(min(round(raw), 100), 5)` | `CalcDefence.lua:41-47` |
| `calcs.deflectChance(deflection, accuracy)` | if `deflection < 1`: 0. Else `notDeflect = accuracy / (accuracy + deflection * 0.12) * 150 - 50`; result `max(min(100 - round(notDeflect), DeflectionChanceCap), 0)` | `CalcDefence.lua:49-55` |
| `calcs.armourReductionF(armour, raw)` (float, percent) | `armour / (armour + raw * ArmourRatio) * 100` = `armour / (armour + 10 * raw) * 100`. Returns 0 when both are 0. Negative armour (armour break): `-(|armour| / (|armour| + 10 * raw) * 100)` | `CalcDefence.lua:57-65` |
| `calcs.armourReduction(armour, raw)` | `round(armourReductionF(armour, raw))` | `CalcDefence.lua:68-70` |

`calcs.hitChance` is consumed by offence (`CalcOffence.lua:2772-2804`), see [offence.md](offence.md).

---

## Resistances

All resistance logic is at `CalcDefence.lua:860-988`. Types: `Fire`, `Cold`, `Lightning`, `Chaos` (`resistTypeList`, line 30). `output.PhysicalResist = 0` (line 861).

### Conversions (applied before totals)

| Step | Behaviour | Source |
|---|---|---|
| Max-res conversion | For each `From`/`To` with `<From>MaxResConvertTo<To>` rate `r` (percent): sum every BASE `<From>ResistMax` mod whose source is not `"Base"`, add `BASE <To>ResistMax = thatSum * r/100` | `:864-882` |
| Res conversion | Same pattern for `<From>ResConvertTo<To>`: non-`Base` BASE `<From>Resist` sum times `r/100` added to `<To>Resist`; every INC and MORE `<From>Resist` mod is also copied to `<To>Resist` scaled by `r/100` | `:884-908` |
| `ElementalResistMaxIsHighestResistMax` | Compute each elemental `ResistMax` (`Override` or `min(MaxResistCap, Sum(BASE, <Elem>ResistMax, ElementalResistMax))`), take the highest, add it as an `OVERRIDE` on all three elemental `ResistMax` | `:911-926` |

### Per-type totals (`:928-988`)

```
total    = Override(<T>Resist) or  Sum(BASE, <T>Resist [, ElementalResist]) * max(calcLib.mod(<T>Resist [, ElementalResist]), 0)
dotTotal = Sum(BASE with ModFlag.Dot, same names) * same mod multiplier         (only when no Override)
max      = Override(<T>ResistMax) or min(MaxResistCap, Sum(BASE, <T>ResistMax [, ElementalResistMax]))
min      = ResistFloor
```

- `ElementalResist` / `ElementalResistMax` are included only for Fire/Cold/Lightning.
- `MaxBlockChanceModsApplyMaxResist`: `max = Override or min(MaxResistCap, Sum(<T>ResistMax...) + blockMaxBonus)`, where `blockMaxBonus = 0` if `BlockChanceMax` has an Override, else `Sum(BASE, BlockChanceMax)` (`:950-952`).
- Truncation: `total`, `dotTotal`, `totemTotal`, `min`, `max`, `totemMax` all go through `m_modf` (integer part, truncates toward zero) (`:947`, `:957-961`).
- `output.<T>ResistTotal = total` is written before `max` is computed so uncapped-res mods can read it (`:949`).

| Output | Formula |
|---|---|
| `<T>Resist` | `max(min(total, max), min)` |
| `<T>ResistOverCap` | `max(0, total - max)` |
| `<T>ResistOver75` | `max(0, <T>Resist - 75)` (literal 75) |
| `Missing<T>Resist` | `max(0, max - <T>Resist)` |
| `<T>ResistOverTime` | `max(min(dotTotal, max), min)`; equals `<T>Resist` path when `dotTotal` is nil |
| `Totem<T>Resist` | `max(min(totemTotal, totemMax), min)` with `totemTotal = Override or Sum(BASE, Totem<T>Resist [, TotemElementalResist]) * max(calcLib.mod(...), 0)` and `totemMax = Override or min(MaxResistCap, Sum(BASE, Totem<T>ResistMax [, TotemElementalResistMax]))` |
| `Totem<T>ResistOverCap`, `MissingTotem<T>Resist` | analogous to the player outputs |

`<T>ResistWhenHit` is read in several places (e.g. `:390`, `:2547`) but nothing in `src/Modules` assigns it, so the code always falls back to `<T>Resist`.

How resistance (and enemy penetration) enters damage taken is described in [defence-ehp.md](defence-ehp.md#incoming-hit-mitigation-per-damage-type).

---

## Armour, evasion, energy shield and ward totals

### Item-local values (`src/Classes/Item.lua:2655-2693`)

Local mods (exact flag match, no tags) are folded into the item's `armourData`:

```
Armour       = round((Armour_base + ArmourAndEvasion + ArmourAndEnergyShield) * (1 + (incArmour + incArmourAndEvasion + incArmourAndEnergyShield + incDefences)/100) * (1 + quality/100))
Evasion      = round((Evasion_base + ArmourAndEvasion + EvasionAndEnergyShield) * (1 + (incEvasion + incArmourAndEvasion + incEvasionAndEnergyShield + incDefences)/100) * (1 + quality/100))
EnergyShield = round((EnergyShield_base + EvasionAndEnergyShield + ArmourAndEnergyShield) * (1 + (incEnergyShield + incArmourAndEnergyShield + incEvasionAndEnergyShield + incDefences)/100) * (1 + quality/100))
Ward         = round(Ward_base * (1 + (incWard + incDefences)/100) * (1 + quality/100))
BlockChance  = m_floor((base.BlockChance + local BASE BlockChance) * (1 + local INC BlockChance/100))
```

- `_base` = item base value + local BASE mod. `quality` is forced to 0 if the item has `AlternateQualityArmour`.
- `GetArmourDataValue(name, level) = armourData[name] + round(armourData[name.."PerLevel"] * level)` (`Item.lua:2506-2512`). `<X>PerLevel` is scaled by the same local INC and quality (not rounded).

### Slot base adjustments (`CalcDefence.lua:1213-1305`)

Slots: `Helmet`, `Gloves`, `Boots`, `Body Armour`, `Weapon 2`, `Weapon 3`. For `Body Armour` only:

| Flag | Effect |
|---|---|
| `DoubleBodyArmourDefence` | x2 to Ward, ES, Armour, Evasion bases |
| `Unbreakable` | x2 Armour base; x2 Evasion base only if `IronReflexes` is also set |
| `ConvertBodyArmourArmourEvasionToWard` | Armour and Evasion bases x `(1 - Sum(BodyArmourArmourEvasionToWardPercent)/100)` |
| `ConvertArmourESToLife` | ES base is not added to `Gear:EnergyShield` (breakdown only) |

`output["Gear:<X>"]` records the summed slot bases (`:1476-1479`). `output["<X>On<Slot>"]`, `<X>OnAllArmourItems` and `LowestOfArmourAndEvasionOn<Slot>` (min of armour and evasion base for the slot) are computed for conditionals at `:805-857`.

### Conversion and "gain as" between defences (`:1356-1443`)

`resourceList` entries: `Armour`, `Evasion`, `EnergyShield`, `Ward` (defences) and `Life`, `Mana` (non-defences).

1. `conversionRate[target] = min(Sum(BASE, <Src>ConvertTo<Tgt>), 100)` (0 if `<Src>CannotBeConverted`). If total > 100, intended to scale all down to 100 (`:1372-1378`; the loop uses `ipairs` on a string-keyed table so no rescale happens).
2. Defence source: for each slot with base > 0, `target base += slotBase * (conversion + Sum(BASE, <Src>GainAs<Tgt>)) / 100` (defence targets keep it per-slot, others get it globally), then `slotBase *= (100 - totalConversion)/100`. Global base and `<Src>Total` likewise transferred, then reduced by `(100 - totalConversion)/100`.
3. Non-defence source (Life/Mana): `target.globalBase += round(globalBase * rate/100)`, `target.totalBase += round(totalBase * rate/100)`.

### Totals (`:1444-1475`)

For each defence `X` with mod names `mods(X)` (`Armour`: Armour, ArmourAndEvasion, Defences; `Evasion`: Evasion, ArmourAndEvasion, Defences; `EnergyShield`: EnergyShield, Defences; `Ward`: Ward, Defences (+ INC `EnergyShield` if `EnergyShieldToWard`)):

```
X = Σ_slot slotBase[slot] * (1 + INC_slot/100) * More_slot      -- cfg { slotName = slot }
  + globalBase * (1 + INC/100) * More + Sum(BASE, <X>Total)
```

Item-local increases were already applied in `armourData`; the global INC/MORE here applies on top (slot-scoped mods match via `slotName`). Life/Mana conversions are pushed back as `Extra<Res>` / `<Res>Total` mods for [attributes-and-pools.md](attributes-and-pools.md).

| Output | Formula | Source |
|---|---|---|
| `MaximumEnergyShield`, `EnergyShield` | `Override(EnergyShield) or max(round(ES), 0)`; 0 if `CannotHaveES` | `:1460-1464` |
| `Armour` | `max(round(Armour), 0)` | `:1466` |
| `ArmourDefense` | `Max(ArmourDefense) / 100` ("defend with X% of armour" bonus) | `:1467` |
| `RawArmourDefense` | `(1 + ArmourDefense) * 100` when > 0 | `:1468` |
| `Evasion` | `max(round(Evasion), 0)` | `:1469` |
| `MeleeEvasion`, `ProjectileEvasion`, `SpellEvasion`, `SpellProjectileEvasion` | `max(round(Evasion * calcLib.mod(<Kind>Evasion)), 0)` | `:1470-1473` |
| `LowestOfArmourAndEvasion` | `min(Armour, Evasion)` | `:1474` |
| `Ward` | `max(round(Ward), 0)` | `:1475` |
| `EnergyShieldRecoveryCap` | `ES` normally; if `ArmourESRecoveryCap`/`EvasionESRecoveryCap` and that stat < ES, capped to it (min of both if both); with config low ES, `min(ES * LowPoolThreshold, cap)` | `:1480-1487` |

### Resistance-driven defence mods (`:1137-1199`)

Each flag adds one INC mod (first matching source only):

| Flag | Adds |
|---|---|
| `EnergyShieldIncreasedByOvercappedColdRes` / `...UncappedColdRes` | INC `EnergyShield` = `ColdResistOverCap` / `ColdResistTotal` |
| `ArmourIncreasedByUncappedFireRes` / `...OvercappedFireRes` | INC `Armour` = `FireResistTotal` / `FireResistOverCap` |
| `EvasionRatingIncreasedBy{Uncapped,Overcapped}{Cold,Lightning}Res` | INC `Evasion` = matching `ResistTotal` / `ResistOverCap` |
| `AilmentThresholdIncreasedByUncappedChaosRes` | INC `AilmentThreshold` = `ChaosResistTotal` |

---

## Evade chance

`CalcDefence.lua:1489-1531`.

```
enemyAccuracy = round(calcLib.val(enemyDB, "Accuracy"))
if EnemyAccuracyDistancePenalty:
    d = clamp(Sum(BASE, Multiplier:enemyDistance), 20, 120)
    enemyAccuracy = m_floor(enemyAccuracy * (1 - (d - 20)/100 * 0.9))
```

| Case | Result |
|---|---|
| `CannotEvade` or enemy `CannotBeEvaded` | all evade chances 0 |
| `AlwaysEvade` | all 100 |
| otherwise | see below |

```
evadeChance = Sum(BASE, EvadeChance)          -- flat chance, subtracted from hit chance
hitChance   = calcLib.mod(enemyDB, "HitChance")
evadeMax    = Max(EvadeChanceMax) or EvadeChanceCap (95)

<Kind>EvadeChance = max(0, min(evadeMax,
    (100 - (monsterHitChance(<Kind>Evasion, enemyAccuracy) - evadeChance) * hitChance)
    * calcLib.mod(EvadeChance, <Kind>EvadeChance)))
```

- Kinds: `Melee`, `Projectile`, `Spell`, `SpellProjectile`; the last uses `calcLib.mod(EvadeChance, ProjectileEvadeChance, SpellProjectileEvadeChance)` (`:1513-1516`).
- `EvadeChance` (`:1512`) uses plain `Evasion` with no `calcLib.mod` multiplier; unless the four kinds all differ from Melee (`splitEvade`), it is replaced by `MeleeEvadeChance` (`:1518-1523`). Then `EvadeChance = min(EvadeChance, evadeMax)`.
- `UnluckyEvade`: each chance `p -> p * p / 100` (`:1525-1531`).

---

## Deflection

`CalcDefence.lua:1565-1571`.

```
DeflectionRating = Sum(BASE, DeflectionRating)
                 + (Evasion * Sum(BASE, EvasionGainAsDeflection)/100 + Armour * Sum(BASE, ArmourGainAsDeflection)/100) * calcLib.mod(DeflectionRating)
DeflectChance    = calcs.deflectChance(DeflectionRating, enemyAccuracy)
if DeflectIsLucky: DeflectChance = (1 - (1 - DeflectChance/100)^2) * 100
DeflectEffect    = clamp(DeflectEffect_const (40) + Sum(BASE, DeflectEffect), 0, 100)
```

Note: `calcLib.mod(DeflectionRating)` multiplies only the evasion/armour-derived part, not the flat BASE `DeflectionRating`.

Deflect reduces a deflected hit by `DeflectEffect`%; its use in damage taken is in [defence-ehp.md](defence-ehp.md#incoming-hit-mitigation-per-damage-type).

---

## Block

`CalcDefence.lua:1004-1105`.

### Maximums

| Output | Formula |
|---|---|
| `BlockChanceMax` | `min(Override(BlockChanceMax) or (Sum(BASE, BaseBlockChanceMax) + Sum(BASE, BlockChanceMax)), BlockChanceCap)` = default `min(50 + bonus, 90)`. With `MaxBlockChanceModsApplyMaxResist`: `Override or Sum(BaseBlockChanceMax)` (no `BlockChanceMax` mods, no cap). `MaximumBlockAttackChanceIsEqualToParent` / `...PartyMember` copy the other actor's value. (`:1005-1014`) |
| `SpellBlockChanceMax` | `BlockChanceMax` if `SpellBlockChanceMaxIsBlockChanceMax`; else `min(Override(BlockChanceMax) or (BaseSpellBlockChanceMax + SpellBlockChanceMax + BlockChanceMax), BlockChanceCap)` (`:1040-1044`) |

### Chances

```
baseBlock = armourData.BlockChance of "Weapon 2" + "Weapon 3"      -> output.ShieldBlockChance
baseBlock = Override(ReplaceShieldBlock) or baseBlock

totalBlock          = round((baseBlock + Sum(BASE, BlockChance)) * (1 + INC(BlockChance)/100) * More(BlockChance))
BlockChance         = min(totalBlock, BlockChanceMax);  BlockChanceOverCap = max(0, totalBlock - BlockChanceMax)
ProjectileBlockChance = min(BlockChance + Sum(BASE, ProjectileBlockChance) * calcLib.mod(BlockChance), BlockChanceMax)

totalSpellBlock     = round(BlockChance + Sum(BASE, SpellBlockChance) * (1 + INC(BlockChance)/100) * More(BlockChance))
SpellBlockChance    = min(totalSpellBlock, SpellBlockChanceMax);  SpellBlockChanceOverCap = max(0, totalSpellBlock - SpellBlockChanceMax)
SpellProjectileBlockChance = max(min(SpellBlockChance + Sum(BASE, ProjectileSpellBlockChance) * calcLib.mod(SpellBlockChance), SpellBlockChanceMax),
                                 ProjectileBlockChance, 0)
```

- Spell block starts from the already-capped attack `BlockChance`; only the BASE `SpellBlockChance` part is scaled by `BlockChance` INC/MORE (`:1053-1055`).
- Overrides of the attack chance: `BlockAttackChanceIsEqualToParent` / `...PartyMember` (copy, capped), `MaxBlockIfNotBlockedRecently` (= max) (`:1026-1031`).
- Overrides of spell chance: `MaxSpellBlockIfNotBlockedRecently` (= max for both spell chances), `SpellBlockChanceIsBlockChance` (copy attack values) (`:1045-1051`).
- `CannotBlockAttacks` / `CannotBlockSpells` or enemy `CannotBeBlocked` zero the respective pair (`:1072-1079`).

### Effective block and luck (`:1080-1100`)

For each of `BlockChance`, `ProjectileBlockChance`, `SpellBlockChance`, `SpellProjectileBlockChance`:

```
Effective<X> = (mode_effective ? max(<X> - enemy Sum(BASE, reduceEnemyBlock), 0) : <X>)
luck = 1;  if mode_effective: luck *= (<X>IsLucky ? 2 : 1) / (<X>IsUnlucky ? 2 : 1)
luck /= configInput.EHPUnluckyWorstOf (1, 2 or 4)
while luck > 1: luck /= 2;  p = (1 - (1 - p/100)^2) * 100
while luck < 1: luck *= 2;  p = p/100 * p
```

`EffectiveAverageBlockChance` = mean of the four effective values (`:1100`).

### Block effect (`:1101-1105`)

`BlockEffect = 100 - Sum(BASE, BlockEffect)` (percent of a blocked hit that is prevented). If not 0, `DamageTakenOnBlock = 100 - BlockEffect`. EHP use: [defence-ehp.md](defence-ehp.md#mitigated-hits-and-ehp).

---

## Spell suppression and dodge

These are PoE1 mechanics still carried in code; they only produce non-zero values if some mod grants them.

### Spell suppression (`:1581-1612`)

```
SpellSuppressionChance         = min(Override(SpellSuppressionChance) or Sum(BASE, SpellSuppressionChance), SuppressionChanceCap (100))
SpellSuppressionEffect         = max(SuppressionEffect (50) + Sum(BASE, SpellSuppressionEffect), 0)
EffectiveSpellSuppressionChance = enemy CannotBeSuppressed ? 0 : SpellSuppressionChance, then the same luck loop as block
                                  (flags SpellSuppressionChanceIsLucky / ...IsUnlucky, and EHPUnluckyWorstOf)
SpellSuppressionChanceOverCap  = max(0, total - 100)
```

`ConvertSpellSuppressionToSpellDodge` adds BASE `SpellDodgeChance = SpellSuppressionChance_sum / 2` (`:1586-1588`).

### Dodge (`:1615-1630`)

```
AttackDodgeChance = min(Sum(BASE, AttackDodgeChance), DodgeChanceCap (75))
SpellDodgeChance  = min(Sum(BASE, SpellDodgeChance), Override or Sum(BASE, SpellDodgeChanceMax) (base 75))
Effective<X>DodgeChance = enemy CannotBeDodged ? 0 : min(max(total - enemy Sum(BASE, reduceEnemyDodge), 0), max)
if mode_effective and DodgeChanceIsUnlucky: p = p/100 * p
<X>DodgeChanceOverCap = max(0, total - max)
```

---

## Damage reduction caps and flat reduction

`CalcDefence.lua:1910-1925`. Types: `Physical`, `Lightning`, `Cold`, `Fire`, `Chaos`.

```
DamageReductionMax        = Max(DamageReductionMax) or DamageReductionCap (90)
<T>DamageReductionMax     = min(Max(<T>DamageReductionMax) or 90, DamageReductionMax)
Base<T>DamageReduction    = min(max(0, Sum(BASE, <T>DamageReduction [, ElementalDamageReduction])), <T>DamageReductionMax)
Base<T>DamageReductionWhenHit = min(Base<T>DamageReduction + Sum(BASE, <T>DamageReductionWhenHit), <T>DamageReductionMax)
```

A BASE `ArmourAppliesToPhysicalDamageTaken = 100` mod is added here (`:1912`), so armour applies fully to physical and to other types only via `ArmourAppliesTo<T>DamageTaken` / `ArmourAppliesToElementalDamageTaken` mods. Armour DR per hit, overwhelm and the combined cap are in [defence-ehp.md](defence-ehp.md#incoming-hit-mitigation-per-damage-type).

---

## Avoidance, immunities and self-ailment modifiers

`CalcDefence.lua:1966-2052`.

| Output | Formula | Line |
|---|---|---|
| `Avoid<T>DamageChance` | `min(Sum(BASE, Avoid<T>DamageChance), AvoidChanceCap (75))`; sets `specificTypeAvoidance` if any > 0 | `:1968-1973` |
| `AvoidProjectilesChance` | `min(Sum(BASE), 75)` | `:1974` |
| `AvoidAllDamageFromHitsChance` | `min(Sum(BASE), 75)` | `:1976` |
| `BlindAvoidChance`, `ImpaleAvoidChance` | 100 if `BlindImmune` / `ImpaleImmune`, else `min(Sum(BASE, AvoidBlind/AvoidImpale), 100)` | `:1978-1979` |
| `CorruptedBloodImmunity`, `MaimImmunity`, `HinderImmunity`, `KnockbackImmunity` | `Flag(<X>Immune)` | `:1981-1984` |
| `AilmentThreshold` | `calcLib.val(AilmentThreshold)` = `Sum(BASE) * calcLib.mod` (base 50% of life) | `:2001` |
| `<Ailment>AvoidChance` (non-elemental) | 100 if `<A>Immune`, else `m_floor(min(Sum(BASE, Avoid<A>, AvoidAilments), 100))` | `:2002-2004` |
| `<Ailment>AvoidChance` (elemental) | 100 if `<A>Immune` or `ElementalAilmentImmune`, else `m_floor(min(Sum(BASE, Avoid<A>, AvoidAilments, AvoidElementalAilments) + (ShockAvoidAppliesToElementalAilments and A ~= Shock ? Sum(AvoidShock) : 0), 100))` | `:2005-2008` |
| `CurseAvoidChance` | 100 if `CurseImmune`, else `min(Sum(BASE, AvoidCurse), 100)` | `:2010` |
| `SilenceAvoidChance` | 100 if `SilenceImmune`, else `CurseAvoidChance` | `:2011` |
| `CritExtraDamageReduction` | `min(Sum(BASE, ReduceCritExtraDamage), 100)` | `:2012` |
| `CurseEffectOnSelf` | `max(More * (100 + INC), 0)` | `:2017` |
| `ExposureEffectOnSelf`, `WitherEffectOnSelf` | `More * (100 + INC)` | `:2018-2019` |
| `DebuffExpirationModifier` | `10000 / (100 + Sum(BASE, SelfDebuffExpirationRate))` | `:2022-2023` |
| `SelfBlindDuration` | `More * (100 + INC) * DebuffExpirationModifier / 100` | `:2025` |
| `Self<A>Duration` (non-elemental) | `(100 + INC(Self<A>Duration, SelfAilmentDuration)) * 100 * More(...) / (100 + DebuffExpirationRate + Sum(BASE, Self<A>DebuffExpirationRate))` | `:2039-2043` |
| `Self<A>Duration` (elemental) | as above plus `SelfElementalAilmentDuration`; with `IgniteDurationAppliesToElementalAilments` the `SelfIgniteDuration` INC/MORE are added for non-Ignite ailments | `:2044-2049` |
| `Self<A>Effect` | `calcLib.mod(Self<A>Effect) * calcLib.mod(<magnitude source>, Enemy<A>Magnitude, AilmentMagnitude) * 100`; the magnitude source is your own modDB if `Condition:<A>edSelf`, else the enemy's | `:2050-2052` |

`SpellSuppressionAppliesToAilmentAvoidance` adds BASE `AvoidElementalAilments = m_floor(pct/100 * SpellSuppressionChance_sum)` (`:1986-1990`). Enemy ailment application to you and the resulting degen are in [defence-ehp.md](defence-ehp.md#dot-ehp-and-degens); offensive ailment mechanics are in [ailments.md](ailments.md).

---

## Stun

Computed in `calcs.buildDefenceEstimations`, `CalcDefence.lua:2746-2862`, after incoming hit damage (`totalTakenHit`, see [defence-ehp.md](defence-ehp.md)).

### Threshold

| Condition | `stunThresholdBase` |
|---|---|
| `StunThresholdBasedOnEnergyShieldInsteadOfLife` | `EnergyShield * Sum(BASE, StunThresholdEnergyShieldPercent) / 100` |
| `StunThresholdBasedOnManaInsteadOfLife` | `Mana * Sum(BASE, StunThresholdManaPercent) / 100` |
| `ChaosInoculation` | `Sum(BASE, Life)` (life before CI) |
| otherwise | `Life` |
| plus, if `AddESToStunThreshold` | `+ EnergyShield * Sum(BASE, ESToStunThresholdPercent) / 100` |

```
StunThreshold = (stunThresholdBase + Sum(BASE, StunThreshold)) * (1 + INC(StunThreshold)/100) * StunThresholdMore
```

`StunThresholdMore` is obtained with `modDB:More("INC", nil, "StunThreshold")` (`:2771`), i.e. the string `"INC"` is passed as the cfg argument; the intended value is `More(StunThreshold)`.

### Avoidance and duration

```
notAvoidChance = StunImmune ? 0 : 100 - min(Sum(BASE, AvoidStun), 100)
if EnergyShield > totalTakenHit and not env.modDB Flag(EnergyShieldProtectsMana): notAvoidChance *= 0.5
StunAvoidChance = 100 - notAvoidChance
```

If `StunAvoidChance >= 100`, `StunDuration = BlockDuration = 0`. Otherwise (`:2811-2816`):

```
base          = (actor is minion) ? (Override(StunDuration) or MinionBaseStunDuration (1.0)) : StunBaseDuration (0.5)
StunDuration  = m_ceil(base * (1 + INC(StunDuration)/100) / (1 + INC(StunRecovery)/100) * ServerTickRate) / ServerTickRate
BlockDuration = m_ceil(base * (1 + INC(StunDuration)/100) / (1 + INC(StunRecovery, BlockRecovery)/100) * ServerTickRate) / ServerTickRate
```

`InterruptStunAvoidChance = min(Sum(BASE, AvoidInterruptStun), 100)` (`:2837`).

### Chance to be stunned (`:2838-2845`)

```
eff = totalTakenHit + PhysicalTakenHit * 0.25
if enemyDamageType ~= "Average": eff *= PhysicalStunMult * (1 + MeleeStunMult * 3) / 4    -- = 1.0 * 1.99 / 4 = 0.4975
else:                            eff *= PhysicalStunMult                                   -- the elseif ~= "Melee" branch, reached only for "Average"
baseStunChance = min(StunBaseMult * eff / StunThreshold, 100)                             -- StunBaseMult = 200
SelfStunChance = (baseStunChance > MinStunChanceNeeded (20) ? baseStunChance : 0) * notAvoidChance / 100
```

Heavy stun, poise and player-side freeze/electrocute/pin thresholds are not computed in `CalcDefence.lua`; the `HeavyStun*` / `*ThresholdModifier` game constants (`Misc.lua:49-70`) are only used for enemies in `CalcOffence.lua:5598-5604` (see [offence.md](offence.md)).

---

## Darkness

`calcs.doActorDarkness`, `CalcDefence.lua:134-145` (called from `calcs.defence` at `:1654`):

```
Darkness           = Sum(BASE, Darkness) * (1 + INC(Darkness)/100)      -- no MORE, no rounding
ReservedDarkness   = min(Sum(BASE, ReservedDarkness), Darkness)
UnreservedDarkness = Darkness - ReservedDarkness
```
