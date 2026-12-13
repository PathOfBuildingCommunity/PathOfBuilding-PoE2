# Jewels

[← Back to index](../../README.md)


**Data file:** [`src/Data/Bases/jewel.lua`](../../../src/Data/Bases/jewel.lua)  
**Uniques file:** [`src/Data/Uniques/jewel.lua`](../../../src/Data/Uniques/jewel.lua)  
**Export source:** [`src/Export/Bases/jewel.txt`](../../../src/Export/Bases/jewel.txt)

## Summary

- **9** base types (8 normal, 1 hidden/special such as unique-only, Runeforged or Demigod bases).
- **9** uniques defined.
- Item types: `Jewel` ×4, `Jewel` / `Radius` ×4, `Jewel` / `Timeless` ×1

## How PoB handles it

Jewels go in passive tree jewel sockets. Radius jewels (Time-Lost) are handled in `CalcSetup.lua` (`runRadiusJewelFunc`).

## Base types

| Name | Type | Level | Requires | Implicit |
|---|---|---|---|---|
| Diamond | Jewel | 1 | — | — |
| Emerald | Jewel | 1 | — | — |
| Ruby | Jewel | 1 | — | — |
| Sapphire | Jewel | 1 | — | — |
| Time-Lost Diamond | Radius | 1 | — | — |
| Time-Lost Emerald | Radius | 1 | — | — |
| Time-Lost Ruby | Radius | 1 | — | — |
| Time-Lost Sapphire | Radius | 1 | — | — |

<details><summary>Hidden / special bases (1)</summary>

| Name | Type | Level | Requires | Implicit |
|---|---|---|---|---|
| Timeless Jewel | Timeless | 1 | — | — |

</details>

## Affix pool (`ModJewel.lua`, 164 groups)

| Type | Group | Tiers | Level | Highest tier text |
|---|---|---|---|---|
| Prefix | AilmentEffect | 2 | 1–1 | (4-6)% increased Magnitude of Ailments you inflict |
| Prefix | AmbushDamage | 2 | 1–1 | (2-3)% increased Damage with Ambushing Skills |
| Prefix | AreaOfEffect | 2 | 1–1 | (2-3)% increased Area of Effect |
| Prefix | ArmourBreak | 2 | 1–1 | Break (1-2)% increased Armour |
| Prefix | AttackDamage | 2 | 1–1 | (1-2)% increased Attack Damage |
| Prefix | BannerArea | 2 | 1–1 | Banner Skills have (2-3)% increased Area of Effect |
| Prefix | BleedDotMultiplier | 2 | 1–1 | (4-6)% increased Magnitude of Bleeding you inflict |
| Prefix | BlindEffect | 2 | 1–1 | (3-5)% increased Blind Effect |
| Prefix | BowIncreasedAccuracyRating | 2 | 1–1 | (1-2)% increased Accuracy Rating with Bows |
| Prefix | CharmDamageWhileUsing | 2 | 1–1 | (2-3)% increased Damage while you have an active Charm |
| Prefix | ColdDamagePercentage | 2 | 1–1 | (1-2)% increased Cold Damage |
| Prefix | ColdResistancePenetration | 2 | 1–1 | Damage Penetrates (1-2)% Cold Resistance |
| Prefix | CompanionDamage | 2 | 1–1 | Companions deal (2-3)% increased Damage |
| Prefix | CompanionLife | 2 | 1–1 | Companions have (2-3)% increased maximum Life |
| Prefix | CriticalAilmentEffect | 2 | 1–1 | (6-9)% increased Magnitude of Damaging Ailments you inflict with Critical Hits |
| Prefix | CrossbowDamage | 2 | 1–1 | (1-2)% increased Damage with Crossbows |
| Prefix | CurseAreaOfEffect | 2 | 1–1 | (4-6)% increased Area of Effect of Curses |
| Prefix | CurseEffectivenessForJewel | 2 | 1–1 | 1% increased Curse Magnitudes |
| Prefix | DamageIfConsumedCorpse | 2 | 1–1 | (2-3)% increased Damage if you have Consumed a Corpse Recently |
| Prefix | DamageVsRareOrUnique | 2 | 1–1 | (2-3)% increased Damage with Hits against Rare and Unique Enemies |
| Prefix | DamageWithTriggeredSpells | 2 | 1–1 | Triggered Spells deal (2-3)% increased Spell Damage |
| Prefix | DamagevsArmourBrokenEnemies | 2 | 1–1 | (3-4)% increased Damage against Enemies with Fully Broken Armour |
| Prefix | ElementalDamagePercent | 2 | 1–1 | (1-2)% increased Elemental Damage |
| Prefix | EnergyShieldDelay | 2 | 1–1 | (5-7)% faster start of Energy Shield Recharge |
| Prefix | ExertedAttackDamage | 2 | 1–1 | Empowered Attacks deal (2-3)% increased Damage |
| Prefix | FireDamagePercentage | 2 | 1–1 | (1-2)% increased Fire Damage |
| Prefix | FireResistancePenetration | 2 | 1–1 | Damage Penetrates (1-2)% Fire Resistance |
| Prefix | FocusEnergyShield | 2 | 1–1 | (16-24)% increased Energy Shield from Equipped Focus |
| Prefix | FragmentDamage | 2 | 1–1 | Fragment Skills deal (2-3)% increased Damage |
| Prefix | GlobalEnergyShieldPercent | 2 | 1–1 | (2-3)% increased maximum Energy Shield |
| Prefix | GlobalEvasionRatingPercent | 2 | 1–1 | (2-3)% increased Evasion Rating |
| Prefix | GlobalPhysicalDamageReductionRatingPercent | 2 | 1–1 | (2-3)% increased Armour |
| Prefix | HazardDamage | 2 | 1–1 | (2-3)% increased Hazard Damage |
| Prefix | HeraldDamage | 2 | 1–1 | Herald Skills deal (2-4)% increased Damage |
| Prefix | IgniteEffect | 2 | 1–1 | (4-6)% increased Ignite Magnitude |
| Prefix | ImpaleEffect | 2 | 1–1 | (2-3)% increased Impale Magnitude |
| Prefix | ImpaleSurpassingChanceExtraction | 1 | 1–1 | (6-10)% Surpassing chance to extract an additional Impale |
| Prefix | IncreasedAccuracyPercent | 2 | 1–1 | (1-2)% increased Accuracy Rating |
| Prefix | IncreasedBlockChance | 2 | 1–1 | (1-3)% increased Block chance |
| Prefix | IncreasedBowDamageForJewel | 2 | 1–1 | (1-2)% increased Damage with Bows |
| Prefix | IncreasedChaosDamage | 2 | 1–1 | (1-2)% increased Chaos Damage |
| Prefix | IncreasedDaggerDamageForJewel | 2 | 1–1 | (1-2)% increased Damage with Daggers |
| Prefix | IncreasedMaceDamageForJewel | 2 | 1–1 | (1-2)% increased Damage with Maces |
| Prefix | IncreasedStaffDamageForJewel | 2 | 1–1 | (1-2)% increased Damage with Quarterstaves |
| Prefix | IncreasedSwordDamageForJewel | 2 | 1–1 | (1-2)% increased Damage with Swords |
| Prefix | IncreasedTotemLife | 2 | 1–1 | (2-3)% increased Totem Life |
| Prefix | JewelRadiusLargerRadius | 1 | 1–1 | Upgrades Radius to Medium |
| Prefix | JewelRadiusLargerRadiusTwo | 1 | 1–1 | Upgrades Radius to Large / 25% reduced Effect of Small Passive Skills in Radius |
| Prefix | LightningDamagePercentage | 2 | 1–1 | (1-2)% increased Lightning Damage |
| Prefix | LightningResistancePenetration | 2 | 1–1 | Damage Penetrates (1-2)% Lightning Resistance |
| Prefix | MarkEffect | 2 | 1–1 | (2-3)% increased Effect of your Mark Skills |
| Prefix | MaximumRage | 2 | 1–1 | +1 to Maximum Rage |
| Prefix | MeleeDamage | 2 | 1–1 | (1-2)% increased Melee Damage |
| Prefix | MeleeDamageIfProjectileHitRecently | 2 | 1–1 | (2-3)% increased Melee Damage if you've dealt a Projectile Attack Hit in the past eight seconds |
| Prefix | MinionAreaOfEffect | 2 | 1–1 | Minions have (3-5)% increased Area of Effect |
| Prefix | MinionDamage | 2 | 1–1 | Minions deal (1-2)% increased Damage |
| Prefix | MinionLife | 2 | 1–1 | Minions have (1-2)% increased maximum Life |
| Prefix | OfferingLife | 2 | 1–1 | Offerings have (2-3)% increased Maximum Life |
| Prefix | ParryDamage | 2 | 1–1 | (2-3)% increased Parry Damage |
| Prefix | PhysicalDamagePercent | 2 | 1–1 | (1-2)% increased Global Physical Damage |
| Prefix | PlantDamageForJewel | 2 | 1–1 | (5-15)% increased Damage with Plant Skills |
| Prefix | PoisonEffect | 2 | 1–1 | (4-6)% increased Magnitude of Poison you inflict |
| Prefix | PresenceRadius | 2 | 1–1 | (8-12)% increased Presence Area of Effect |
| Prefix | ProjectileDamage | 2 | 1–1 | (1-2)% increased Projectile Damage |
| Prefix | ProjectileDamageIfMeleeHitRecently | 2 | 1–1 | (2-3)% increased Projectile Damage if you've dealt a Melee Hit in the past eight seconds |
| Prefix | ProjectileSpeed | 2 | 1–1 | (2-3)% increased Projectile Speed |
| Prefix | QuiverModifierEffect | 2 | 1–1 | (2-3)% increased bonuses gained from Equipped Quiver |
| Prefix | ShapeshiftDamageForJewel | 2 | 1–1 | (5-15)% increased Damage while Shapeshifted |
| Prefix | ShieldArmourIncrease | 2 | 1–1 | (9-14)% increased Armour, Evasion and Energy Shield from Equipped Shield |
| Prefix | ShockEffect | 2 | 1–1 | (5-7)% increased Magnitude of Shock you inflict |
| Prefix | SpearDamage | 2 | 1–1 | (1-2)% increased Damage with Spears |
| Prefix | ThornsDamageIncrease | 2 | 1–1 | (2-3)% increased Thorns damage |
| Prefix | TotemDamageForJewel | 2 | 1–1 | (2-3)% increased Totem Damage |
| Prefix | TrapDamage | 2 | 1–1 | (1-2)% increased Trap Damage |
| Prefix | WarcryDamage | 2 | 1–1 | (2-3)% increased Damage with Warcries |
| Prefix | WeaponSpellDamage | 2 | 1–1 | (1-2)% increased Spell Damage |
| Prefix | WitheredEffect | 2 | 1–1 | (3-5)% increased Withered Magnitude |
| Suffix | AdditionalMaximumImpale | 1 | 1–1 | You can apply +(1-2) Maximum Impales on targets |
| Suffix | AilmentChance | 2 | 1–1 | (4-6)% increased chance to inflict Ailments |
| Suffix | AilmentThresholdfromEnergyShield | 2 | 1–1 | Add (1-2)% of maximum Energy Shield to your Ailment Threshold |
| Suffix | ArmourBreakDuration | 2 | 1–1 | (6-9)% increased Armour Break Duration |
| Suffix | BannerDuration | 2 | 1–1 | Banner Skills have (3-4)% increased Duration |
| Suffix | BannerValourGained | 2 | 1–1 | (8-12)% increased Glory generation for Banner Skills |
| Suffix | BaseCurseDuration | 2 | 1–1 | (2-4)% increased Curse Duration |
| Suffix | BleedDuration | 2 | 1–1 | (4-6)% increased Bleeding Duration |
| Suffix | ChainFromTerrain | 2 | 1–1 | Projectiles have (1-2)% chance to Chain an additional time from terrain |
| Suffix | ChanceToPierce | 2 | 1–1 | +(6-9)% Surpassing chance to Pierce a target |
| Suffix | CharmChargesGained | 2 | 1–1 | (4-6)% increased Charm Charges gained |
| Suffix | CharmDuration | 2 | 1–1 | (1-2)% increased Charm Effect Duration |
| Suffix | CriticalStrikeMultiplier | 2 | 1–1 | (6-9)% increased Critical Damage Bonus |
| Suffix | CrossbowReloadSpeed | 2 | 1–1 | (5-7)% increased Crossbow Reload speed |
| Suffix | CurseDelay | 1 | 1–1 | 8% faster Curse Activation |
| Suffix | DamageRemovedFromManaBeforeLife | 2 | 1–1 | 1% of Damage is taken from Mana before Life |
| Suffix | DamagingAilmentDuration | 2 | 1–1 | (4-5)% increased Duration of Damaging Ailments on Enemies |
| Suffix | DebuffTimePassed | 2 | 1–1 | Debuffs on you expire (3-5)% faster |
| Suffix | ElementalAilmentDuration | 2 | 1–1 | (3-5)% increased Duration of Ignite, Shock and Chill on Enemies |
| Suffix | EnergyGeneration | 2 | 1–1 | Meta Skills gain (2-4)% increased Energy |
| Suffix | FasterAilmentDamageForJewel | 2 | 1–1 | Damaging Ailments deal damage (2-3)% faster |
| Suffix | FlaskDuration | 2 | 1–1 | (1-2)% increased Flask Effect Duration |
| Suffix | FlaskManaRecovery | 2 | 1–1 | (1-2)% increased Mana Recovery from Flasks |
| Suffix | ForkingProjectiles | 2 | 1–1 | Projectiles have (5-7)% chance for an additional Projectile when Forking |
| Suffix | FreezeDamageIncrease | 2 | 1–1 | (6-9)% increased Freeze Buildup |
| Suffix | FreezeThreshold | 2 | 1–1 | (2-4)% increased Freeze Threshold |
| Suffix | GainRageWhenHit | 2 | 1–1 | Gain (1-2) Rage when Hit by an Enemy |
| Suffix | GlobalCooldownRecovery | 2 | 1–1 | (1-3)% increased Cooldown Recovery Rate |
| Suffix | GlobalFlaskLifeRecovery | 2 | 1–1 | (2-3)% increased Life Recovery from Flasks |
| Suffix | HazardRearmChance | 2 | 1–1 | Hazards have (3-5)% Surpassing Chance to Rearm |
| Suffix | IgniteChanceIncrease | 2 | 1–1 | (2-3)% increased Flammability Magnitude |
| Suffix | ImpaleSurpassingChanceExtraction | 1 | 1–1 | (3-4)% Surpassing chance to extract an additional Impale |
| Suffix | IncreasedAilmentThreshold | 2 | 1–1 | (2-3)% increased Elemental Ailment Threshold |
| Suffix | IncreasedAttackSpeed | 2 | 1–1 | (1-2)% increased Attack Speed |
| Suffix | IncreasedCastSpeed | 2 | 1–1 | (1-2)% increased Cast Speed |
| Suffix | IncreasedChillDuration | 2 | 1–1 | (8-12)% increased Chill Duration on Enemies |
| Suffix | IncreasedFlaskChargesGained | 2 | 1–1 | (3-5)% increased Flask Charges gained |
| Suffix | IncreasedStunThreshold | 2 | 1–1 | (1-2)% increased Stun Threshold |
| Suffix | IncreasedStunThresholdIfNoRecentStun | 2 | 1–1 | (2-3)% increased Stun Threshold if you haven't been Stunned Recently |
| Suffix | JewelRadiusNotableEffect | 1 | 1–1 | (16-24)% increased Effect of Notable Passive Skills in Radius |
| Suffix | JewelRadiusSmallNodeEffect | 1 | 1–1 | (16-24)% increased Effect of Small Passive Skills in Radius |
| Suffix | KnockbackDistance | 2 | 1–1 | (4-6)% increased Knockback Distance |
| Suffix | LifeCost | 2 | 1–1 | (2-3)% of Skill Mana Costs Converted to Life Costs |
| Suffix | LifeFlaskChargePercentGeneration | 2 | 1–1 | (6-9)% increased Life Flask Charges gained |
| Suffix | LifeLeechAmount | 2 | 1–1 | (2-3)% increased amount of Life Leeched |
| Suffix | LifeRecoupForJewel | 2 | 1–1 | 1% of Damage taken Recouped as Life |
| Suffix | LifeRegenerationRate | 2 | 1–1 | (3-5)% increased Life Regeneration rate |
| Suffix | MaceStun | 2 | 1–1 | (8-12)% increased Stun Buildup with Maces |
| Suffix | ManaFlaskChargePercentGeneration | 2 | 1–1 | (6-9)% increased Mana Flask Charges gained |
| Suffix | ManaGainedOnKillPercentage | 2 | 1–1 | Recover 1% of maximum Mana on Kill |
| Suffix | ManaLeechAmount | 2 | 1–1 | (1-2)% increased amount of Mana Leeched |
| Suffix | ManaRegeneration | 2 | 1–1 | (1-2)% increased Mana Regeneration Rate |
| Suffix | MarkCastSpeed | 2 | 1–1 | Mark Skills have (2-3)% increased Use Speed |
| Suffix | MarkDuration | 2 | 1–1 | Mark Skills have (3-4)% increased Skill Effect Duration |
| Suffix | MaximumColdResist | 1 | 1–1 | +1% to Maximum Cold Resistance |
| Suffix | MaximumFireResist | 1 | 1–1 | +1% to Maximum Fire Resistance |
| Suffix | MaximumLifeOnKillPercent | 2 | 1–1 | Recover 1% of maximum Life on Kill |
| Suffix | MaximumLightningResistance | 1 | 1–1 | +1% to Maximum Lightning Resistance |
| Suffix | MinionAttackSpeedAndCastSpeed | 2 | 1–1 | Minions have (1-2)% increased Attack and Cast Speed |
| Suffix | MinionChaosResistance | 2 | 1–1 | Minions have +(1-2)% to Chaos Resistance |
| Suffix | MinionCriticalStrikeChanceIncrease | 1 | 1–1 | Minions have (6-9)% increased Critical Hit Chance |
| Suffix | MinionCriticalStrikeMultiplier | 2 | 1–1 | Minions have (8-12)% increased Critical Damage Bonus |
| Suffix | MinionElementalResistance | 2 | 1–1 | Minions have +(1-2)% to all Elemental Resistances |
| Suffix | MinionPhysicalDamageReduction | 2 | 1–1 | Minions have (1-2)% additional Physical Damage Reduction |
| Suffix | MovementVelocity | 2 | 1–1 | 1% increased Movement Speed |
| Suffix | OfferingDuration | 2 | 1–1 | Offering Skills have (8-12)% increased Duration |
| Suffix | ParriedDebuffDuration | 2 | 1–1 | (6-9)% increased Parried Debuff Duration |
| Suffix | PinBuildup | 2 | 1–1 | (6-9)% increased Pin Buildup |
| Suffix | PoisonDuration | 2 | 1–1 | (4-6)% increased Poison Duration |
| Suffix | QuarterstaffFreezeBuildup | 2 | 1–1 | (6-9)% increased Freeze Buildup with Quarterstaves |
| Suffix | RageOnHit | 2 | 1–1 | Gain 1 Rage on Melee Hit |
| Suffix | SanddiskArea | 2 | 1–1 | Sand Disks have (3-4)% increased Area of Effect |
| Suffix | SanddiskTravelDistance | 2 | 1–1 | (3-4)% increased Sand Disk Travel Distance |
| Suffix | ShadeDuration | 2 | 1–1 | (2-3)% increased Shade duration |
| Suffix | ShadeLife | 2 | 1–1 | Shades have (2-3)% increased maximum Life |
| Suffix | ShockChanceIncrease | 2 | 1–1 | (2-3)% increased chance to Shock |
| Suffix | ShockDuration | 2 | 1–1 | (2-3)% increased Shock Duration |
| Suffix | SkillEffectDuration | 2 | 1–1 | (3-5)% increased Skill Effect Duration |
| Suffix | SlowPotency | 2 | 1–1 | (2-5)% reduced Slowing Potency of Debuffs on You |
| Suffix | StunDamageIncrease | 2 | 1–1 | (6-9)% increased Stun Buildup |
| Suffix | StunThresholdDuringParry | 2 | 1–1 | (8-12)% increased Stun Threshold while Parrying |
| Suffix | StunThresholdfromEnergyShield | 2 | 1–1 | Add (1-2)% of maximum Energy Shield to your Stun Threshold |
| Suffix | SummonTotemCastSpeed | 2 | 1–1 | (2-3)% increased Totem Placement speed |
| Suffix | SurpassingChanceFissure | 2 | 1–1 | (3-4)% Surpassing Chance to create an additional Fissure |
| Suffix | TrapCooldownRecovery | 2 | 1–1 | (3-4)% increased Cooldown Recovery Rate for throwing Traps |
| Suffix | WarcryCooldownSpeed | 2 | 1–1 | (4-6)% increased Warcry Cooldown Recovery Rate |
| Suffix | WarcrySpeed | 2 | 1–1 | (2-3)% increased Warcry Speed |

## Uniques (9)

| Unique | Base | Source | League |
|---|---|---|---|
| Controlled Metamorphosis | Diamond | Drops from Xesht, We That Are One in Twisted Domain | — |
| Grand Spectrum | Emerald | — | — |
| Grand Spectrum | Ruby | — | — |
| Grand Spectrum | Sapphire | — | — |
| Heroic Tragedy | Timeless Jewel | Drops from Olroth, Origin of the Fall | — |
| Split Personality | Ruby | — | Runes of Aldur |
| The Adorned | Diamond | Drops from Trialmaster in The Trial of Chaos | — |
| Undying Hate | Timeless Jewel | Drops from Vessel of Kulemak | — |
| Voices | Sapphire | — | Runes of Aldur |
