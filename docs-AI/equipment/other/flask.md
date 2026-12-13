# Flasks & Charms

[← Back to index](../../README.md)


**Data file:** [`src/Data/Bases/flask.lua`](../../../src/Data/Bases/flask.lua)  
**Uniques file:** [`src/Data/Uniques/flask.lua`](../../../src/Data/Uniques/flask.lua)  
**Export source:** [`src/Export/Bases/flask.txt`](../../../src/Export/Bases/flask.txt)

## Summary

- **32** base types (31 normal, 1 hidden/special such as unique-only, Runeforged or Demigod bases).
- **18** uniques defined.
- Item types: `Charm` ×13, `Flask` / `Mana` ×10, `Flask` / `Life` ×9

## How PoB handles it

This file holds both **Flasks** (Life / Mana, with recovery amounts) and **Charms** (utility, triggered by a condition, grant a buff). Flasks use `ModFlask.lua`, charms use `ModCharm.lua`.

## Base types

### Flasks

| Name | Kind | Level | Recovery | Duration | Charges used/max | Implicit |
|---|---|---|---|---|---|---|
| Lesser Life Flask | Life | 1 | 50 | 3s | 10/60 | — |
| Medium Life Flask | Life | 4 | 90 | 5s | 10/65 | — |
| Greater Life Flask | Life | 10 | 150 | 4s | 10/70 | — |
| Grand Life Flask | Life | 16 | 260 | 5s | 10/75 | — |
| Giant Life Flask | Life | 23 | 340 | 4s | 10/75 | — |
| Colossal Life Flask | Life | 30 | 450 | 4s | 10/75 | — |
| Gargantuan Life Flask | Life | 40 | 710 | 5s | 10/75 | — |
| Transcendent Life Flask | Life | 50 | 840 | 4s | 10/75 | — |
| Ultimate Life Flask | Life | 60 | 920 | 3s | 10/75 | — |
| Lesser Mana Flask | Mana | 1 | 50 | 2s | 10/60 | — |
| Medium Mana Flask | Mana | 4 | 70 | 3s | 10/65 | — |
| Greater Mana Flask | Mana | 10 | 90 | 2.5s | 10/70 | — |
| Grand Mana Flask | Mana | 16 | 110 | 2.5s | 10/75 | — |
| Giant Mana Flask | Mana | 23 | 165 | 3.5s | 10/75 | — |
| Colossal Mana Flask | Mana | 30 | 165 | 2.5s | 10/75 | — |
| Gargantuan Mana Flask | Mana | 40 | 185 | 2s | 10/75 | — |
| Transcendent Mana Flask | Mana | 50 | 285 | 3.5s | 10/75 | — |
| Ultimate Mana Flask | Mana | 60 | 310 | 3s | 10/75 | — |

### Charms

| Name | Level | Trigger | Buff | Duration | Charges used/max |
|---|---|---|---|---|---|
| Ruby Charm | 5 | Used when you take Fire damage from a Hit | +25% to Fire Resistance | 4s | 20/40 |
| Sapphire Charm | 5 | Used when you take Cold damage from a Hit | +25% to Cold Resistance | 4s | 20/40 |
| Topaz Charm | 5 | Used when you take Lightning damage from a Hit | +25% to Lightning Resistance | 4s | 20/40 |
| Stone Charm | 8 | Used when you become Stunned | Cannot be Stunned | 3s | 20/40 |
| Silver Charm | 10 | Used when you are affected by a Slow | Your speed is unaffected by Slows | 3s | 20/40 |
| Thawing Charm | 12 | Used when you become Frozen | Immune to Freeze | 3s | 40/40 |
| Staunching Charm | 18 | Used when you start Bleeding | You are Immune to Bleeding | 3s | 30/40 |
| Antidote Charm | 24 | Used when you become Poisoned | Immune to Poison | 3s | 20/40 |
| Dousing Charm | 32 | Used when you become Ignited | Immune to Ignite | 3s | 30/40 |
| Grounding Charm | 32 | Used when you become Shocked | Immune to Shock | 3s | 30/40 |
| Amethyst Charm | 40 | Used when you take Chaos damage from a Hit | +18% to Chaos Resistance | 4s | 30/40 |
| Cleansing Charm | 40 | Used when you become Cursed | Immune to Curses | 3s | 20/40 |
| Golden Charm | 50 | Used when you kill a Rare or Unique enemy | 15% increased Rarity of Items found | 1s | 80/80 |

<details><summary>Hidden / special bases (1)</summary>

### Flasks

| Name | Kind | Level | Recovery | Duration | Charges used/max | Implicit |
|---|---|---|---|---|---|---|
| Anemic Flask | Mana | 60 | 333 | 3s | 10/50 | — |

### Charms

_None._

</details>

## Affix pools

### Flask affixes (`ModFlask.lua`)

| Type | Group | Tiers | Level | Highest tier text |
|---|---|---|---|---|
| Prefix | FlaskExtraLifeCostsMana | 5 | 13–81 | (93-100)% increased Life Recovered / Removes 15% of Life Recovered from Mana when used |
| Prefix | FlaskExtraManaCostsLife | 5 | 13–81 | (93-100)% increased Mana Recovered / Removes 15% of Mana Recovered from Life when used |
| Prefix | FlaskFullInstantRecovery | 1 | 42–42 | 50% reduced Amount Recovered / Instant Recovery |
| Prefix | FlaskHealsMinions | 5 | 10–82 | Grants (75-80)% of Life Recovery to Minions |
| Prefix | FlaskIncreasedRecoveryAmount | 8 | 1–83 | (76-80)% increased Amount Recovered |
| Prefix | FlaskIncreasedRecoveryOnLowLife | 5 | 2–82 | (91-100)% more Recovery if used while on Low Life |
| Prefix | FlaskIncreasedRecoveryOnLowMana | 5 | 2–82 | (91-100)% more Recovery if used while on Low Mana |
| Prefix | FlaskIncreasedRecoverySpeed | 6 | 1–81 | (66-70)% increased Recovery rate |
| Prefix | FlaskPartialInstantRecovery | 3 | 3–46 | (28-30)% of Recovery applied Instantly |
| Suffix | FlaskBleedCorruptingBloodImmunity | 1 | 8–8 | Grants Immunity to Bleeding for (6-8) seconds if used while Bleeding / Grants Immunity to Corrupted Blood for (6-8) seconds if used while affected by Corrupted Blood |
| Suffix | FlaskBleedingAndCorruptedBloodImmunityDuringEffect | 1 | 8–8 | (45-49)% less Duration / Immunity to Bleeding and Corrupted Blood during Effect |
| Suffix | FlaskChanceRechargeOnKill | 3 | 8–45 | (31-35)% Chance to gain a charge when you kill an enemy |
| Suffix | FlaskChargesUsed | 6 | 1–83 | (30-32)% reduced Charges per use |
| Suffix | FlaskChillFreezeImmunity | 1 | 4–4 | Grants Immunity to Chill for (6-8) seconds if used while Chilled / Grants Immunity to Freeze for (6-8) seconds if used while Frozen |
| Suffix | FlaskCurseImmunity | 1 | 18–18 | Removes Curses on use |
| Suffix | FlaskFreezeAndChillImmunityDuringEffect | 1 | 4–4 | (45-49)% less Duration / Immunity to Freeze and Chill during Effect |
| Suffix | FlaskGainChargePerMinute | 3 | 8–45 | Gains 0.25 Charges per Second |
| Suffix | FlaskIgniteImmunity | 1 | 6–6 | Grants Immunity to Ignite for (6-8) seconds if used while Ignited / Removes all Burning when used |
| Suffix | FlaskIgniteImmunityDuringEffect | 1 | 6–6 | (45-49)% less Duration / Immunity to Ignite during Effect / Removes Burning on use |
| Suffix | FlaskIncreasedChargesAdded | 6 | 1–82 | (63-70)% increased Charges gained |
| Suffix | FlaskIncreasedMaxCharges | 6 | 1–81 | (63-70)% increased maximum Charges |
| Suffix | FlaskPoisonImmunity | 1 | 16–16 | Grants Immunity to Poison for (6-8) seconds if used while Poisoned |
| Suffix | FlaskPoisonImmunityDuringEffect | 1 | 16–16 | (45-49)% less Duration / Immunity to Poison during Effect |
| Suffix | FlaskShockImmunity | 1 | 6–6 | Grants Immunity to Shock for (6-8) seconds if used while Shocked |
| Suffix | FlaskShockImmunityDuringEffect | 1 | 6–6 | (45-49)% less Duration / Immunity to Shock during Effect |

### Charm affixes (`ModCharm.lua`)

| Type | Group | Tiers | Level | Highest tier text |
|---|---|---|---|---|
| Prefix | CharmGainLifeOnUse | 8 | 1–76 | Recover (285-350) Life when Used |
| Prefix | CharmGainManaOnUse | 8 | 1–76 | Recover (230-300) Mana when Used |
| Prefix | CharmGuardWhileActive | 6 | 10–75 | Also grants (355-500) Guard |
| Prefix | CharmIncreasedDuration | 5 | 1–78 | (36-40)% increased Duration |
| Suffix | FlaskChanceRechargeOnKill | 3 | 8–45 | (31-35)% Chance to gain a charge when you kill an enemy |
| Suffix | FlaskChargesUsed | 6 | 1–83 | (30-32)% reduced Charges per use |
| Suffix | FlaskGainChargePerMinute | 3 | 8–45 | Gains 0.25 Charges per Second |
| Suffix | FlaskIncreasedChargesAdded | 6 | 1–82 | (63-70)% increased Charges gained |
| Suffix | FlaskIncreasedMaxCharges | 6 | 1–81 | (63-70)% increased maximum Charges |

## Uniques (18)

| Unique | Base | Source | League |
|---|---|---|---|
| Arakaali's Gift | Antidote Charm | — | Dawn of the Hunt |
| Beira's Anguish | Dousing Charm | — | Dawn of the Hunt |
| Blood of the Warrior | Gargantuan Life Flask | — | Rise of the Abyssal |
| Breath of the Mountains | Sapphire Charm | — | Dawn of the Hunt |
| For Utopia | Stone Charm | — | — |
| Forsaken Bangle | Amethyst Charm | — | Dawn of the Hunt |
| Lavianga's Spirits | Gargantuan Mana Flask | — | Fate of the Vaal |
| Melting Maelstrom | Ultimate Mana Flask | Drops from Kosis, The Revelation | — |
| Nascent Hope | Thawing Charm | — | Dawn of the Hunt |
| Ngamahu's Chosen | Ruby Charm | — | Dawn of the Hunt |
| Olroth's Resolve | Ultimate Life Flask | Drops from Olroth, Origin of the Fall | — |
| Opportunity | Ultimate Life Flask | — | Runes of Aldur |
| Rite of Passage | Golden Charm | — | Dawn of the Hunt |
| Sanguis Heroum | Staunching Charm | — | Dawn of the Hunt |
| The Black Cat | Grounding Charm | — | Dawn of the Hunt |
| The Fall of the Axe | Silver Charm | — | Dawn of the Hunt |
| Uhtred's Chalice | Transcendent Mana Flask | — | Runes of Aldur |
| Valako's Roar | Topaz Charm | — | Dawn of the Hunt |
