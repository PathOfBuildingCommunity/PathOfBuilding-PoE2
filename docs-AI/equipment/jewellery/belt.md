# Belts

[← Back to index](../../README.md)


**Data file:** [`src/Data/Bases/belt.lua`](../../../src/Data/Bases/belt.lua)  
**Uniques file:** [`src/Data/Uniques/belt.lua`](../../../src/Data/Uniques/belt.lua)  
**Export source:** [`src/Export/Bases/belt.txt`](../../../src/Export/Bases/belt.txt)

## Summary

- **21** base types (16 normal, 5 hidden/special such as unique-only, Runeforged or Demigod bases).
- **21** uniques defined.
- Item types: `Belt` ×21

## How PoB handles it

Belts have implicits and a `charmLimit` (base charm slots, 0 on all bases; charm slots come from mods). PoB tracks it as `Item.charmLimit`.

## Base types

| Name | Type | Level | Requires | Implicit |
|---|---|---|---|---|
| Golden Obi | Belt | 1 | — | (20-30)% increased Rarity of Items found / Has (1-3) Charm Slot |
| Linen Belt | Belt | 1 | — | Has (1-3) Charm Slot / (30-40)% increased Mana Recovery from Flasks |
| Rawhide Belt | Belt | 1 | — | Has (1-3) Charm Slot / (30-40)% increased Life Recovery from Flasks |
| Wide Belt | Belt | 14 | — | Has (1-3) Charm Slot / (20-30)% increased Flask Charges gained |
| Long Belt | Belt | 20 | — | (15-20)% increased Charm Effect Duration / Has (1-3) Charm Slot |
| Plate Belt | Belt | 24 | — | +(140-180) to Armour / Has (1-3) Charm Slot |
| Ornate Belt | Belt | 31 | — | Has (1-3) Charm Slot / (10-15)% reduced Charm Charges used |
| Forking Belt | Belt | 32 | — | Adds 1 to (20-30) Lightning damage to Attacks / Has 1 Charm Slot |
| Invoking Belt | Belt | 32 | — | (8-12)% increased Cast Speed / Has 1 Charm Slot |
| Sinew Belt | Belt | 32 | — | +(15-20) to Strength / Has 1 Charm Slot |
| Mail Belt | Belt | 40 | — | (10-15)% reduced Flask Charges used / Has (1-3) Charm Slot |
| Stalking Belt | Belt | 40 | — | Has 1 Charm Slot / This item gains bonuses from Socketed Items as though it was Boots |
| Double Belt | Belt | 44 | — | Has (1-3) Charm Slot / (20-30)% increased Charm Charges gained |
| Heavy Belt | Belt | 50 | — | Has (1-3) Charm Slot / (20-30)% increased Stun Threshold |
| Utility Belt | Belt | 55 | — | Has (1-3) Charm Slot / 20% of Flask Recovery applied Instantly |
| Fine Belt | Belt | 62 | — | Has (1-3) Charm Slot / Flasks gain (0.25-0.33) charges per Second |

<details><summary>Hidden / special bases (5)</summary>

| Name | Type | Level | Requires | Implicit |
|---|---|---|---|---|
| Runemastered Heavy Belt | Belt | 50 | — | Has (1-3) Charm Slot / (20-30)% increased Stun Threshold / (15-25)% Life Recovery from Flasks also applies to Runic Ward |
| Runemastered Heavy Belt | Belt | 50 | — | Has (1-3) Charm Slot / (20-30)% increased Stun Threshold / (20-40)% increased Runic Ward Regeneration Rate |
| Runemastered Heavy Belt | Belt | 50 | — | Has (1-3) Charm Slot / (20-30)% increased Stun Threshold / Runic Ward recovery can Overflow maximum Runic Ward |
| Runemastered Heavy Belt | Belt | 50 | — | Has (1-3) Charm Slot / (20-30)% increased Stun Threshold / Flasks gain (0.5-1) charges per Second |
| Loaded Belt | Belt | 65 | — | Has (1-3) Charm Slot / Grenade Skills have +1 Cooldown Use / Ammunition Skills load (100-150)% increased number of Bolts |

</details>

## Craftable affixes (34 groups)

Computed from `ModItem.lua`: a mod is listed if, for at least one normal base in this category, the first `weightKey` matching the base's tags has a weight above 0 (the same rule the game uses). Essence-only or zero-weight mods are excluded.

| Type | Group | Tiers | Level | Highest tier text |
|---|---|---|---|---|
| Prefix | AllFlaskChargeGeneration | 5 | 1–75 | Flasks gain (0.57-0.62) charges per Second |
| Prefix | BeltFlaskLifeRecoveryRate | 6 | 1–75 | (35-40)% increased Flask Life Recovery rate |
| Prefix | BeltFlaskManaRecoveryRate | 6 | 5–63 | (35-40)% increased Flask Mana Recovery rate |
| Prefix | BeltIncreasedCharmDuration | 5 | 8–75 | (28-33)% increased Charm Effect Duration |
| Prefix | DamageRemovedFromManaBeforeLife | 4 | 23–77 | (13-15)% of Damage is taken from Mana before Life |
| Prefix | EnergyShield | 10 | 1–80 | +(80-89) to maximum Energy Shield |
| Prefix | IncreasedLife | 10 | 1–65 | +(160-179) to maximum Life |
| Prefix | IncreasedMana | 9 | 1–60 | +(105-124) to maximum Mana |
| Prefix | MinionCommandSkillDamage | 6 | 18–81 | Minions deal (53-61)% increased Damage with Command Skills |
| Prefix | MinionLife | 6 | 18–75 | Minions have (27-30)% increased maximum Life |
| Prefix | MinionReviveSpeed | 4 | 24–76 | Minions Revive (10-12)% faster |
| Prefix | PhysicalDamageReductionRating | 10 | 1–80 | +(312-351) to Armour |
| Prefix | SpellCooldownRecovery | 5 | 12–74 | Spells have (21-25)% increased Cooldown Recovery Rate |
| Prefix | SpellDamageDuringManaFlaskEffect | 6 | 12–80 | (50-55)% increased Spell Damage during any Flask Effect |
| Prefix | ThornsPhysicalDamage | 7 | 1–74 | (101-151) to (152-220) Physical Thorns damage |
| Suffix | BeltIncreasedCharmChargesGained | 6 | 2–81 | (35-40)% increased Charm Charges gained |
| Suffix | BeltIncreasedFlaskChargesGained | 6 | 2–81 | (35-40)% increased Flask Charges gained |
| Suffix | BeltReducedCharmChargesUsed | 6 | 3–81 | (23-25)% reduced Charm Charges used |
| Suffix | BeltReducedFlaskChargesUsed | 6 | 3–81 | (23-25)% reduced Flask Charges used |
| Suffix | CastSpeedDuringManaFlaskEffect | 4 | 22–76 | (17-19)% increased Cast Speed during any Mana Flask Effect |
| Suffix | ChaosResistance | 6 | 16–81 | +(24-27)% to Chaos Resistance |
| Suffix | ColdResistance | 8 | 1–82 | +(41-45)% to Cold Resistance |
| Suffix | FireResistance | 8 | 1–82 | +(41-45)% to Fire Resistance |
| Suffix | GlobalIncreaseMinionSpellSkillGemLevel | 2 | 36–64 | +2 to Level of all Minion Skills |
| Suffix | LifeRegeneration | 9 | 1–68 | (23.1-29) Life Regeneration per second |
| Suffix | LightningResistance | 8 | 1–82 | +(41-45)% to Lightning Resistance |
| Suffix | ManaRegeneration | 6 | 1–79 | (60-69)% increased Mana Regeneration Rate |
| Suffix | MinionAreaOfEffect | 5 | 23–73 | Minions have (21-24)% increased Area of Effect |
| Suffix | MinionImmobilisationBuildup | 6 | 16–74 | Minions have (50-55)% increased Immobilisation buildup |
| Suffix | MinionMovementSpeed | 4 | 27–77 | Minions have (14-16)% increased Movement Speed |
| Suffix | OfferingDuration | 5 | 15–79 | Offering Skills have (46-55)% increased Duration |
| Suffix | RemnantGrantEffectTwiceChance | 5 | 24–73 | (15-16)% chance for Remnants you pick up to count as picking up an additional Remnant |
| Suffix | Strength | 9 | 1–81 | +(34-36) to Strength |
| Suffix | StunThreshold | 10 | 1–72 | +(254-304) to Stun Threshold |

## Uniques (21)

| Unique | Base | Source | League |
|---|---|---|---|
| Bijouborne | Double Belt | — | Dawn of the Hunt |
| Birthright Buckle | Wide Belt | — | — |
| Byrnabas | Wide Belt | — | — |
| Cat O' Nine Tails | Utility Belt | — | Runes of Aldur |
| Coward's Legacy | Mail Belt | — | — |
| Darkness Enthroned | Fine Belt | — | Rise of the Abyssal |
| Goregirdle | Plate Belt | — | Dawn of the Hunt |
| Headhunter | Heavy Belt | — | — |
| Infernoclasp | Plate Belt | No longer obtainable | — |
| Ingenuity | Utility Belt | Drops from The King in the Mists in Crux of Nothingness | — |
| Keelhaul | Linen Belt | — | — |
| Mageblood | Utility Belt | — | Runes of Aldur |
| Meginord's Girdle | Rawhide Belt | — | — |
| Midnight Braid | Rawhide Belt | — | — |
| Ryslatha's Coil | Ornate Belt | — | — |
| Shavronne's Satchel | Fine Belt | — | — |
| Soul Tether | Long Belt | — | — |
| The Gnashing Sash | Wide Belt | — | Dawn of the Hunt |
| Umbilicus Immortalis | Linen Belt | — | Rise of the Abyssal |
| Waistgate | Heavy Belt | — | Dawn of the Hunt |
| Zerphi's Genesis | Heavy Belt | Drops from Trialmaster in The Trial of Chaos | — |
