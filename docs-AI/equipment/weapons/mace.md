# Maces

[← Back to index](../../README.md)


**Data file:** [`src/Data/Bases/mace.lua`](../../../src/Data/Bases/mace.lua)  
**Uniques file:** [`src/Data/Uniques/mace.lua`](../../../src/Data/Uniques/mace.lua)  
**Export source:** [`src/Export/Bases/mace.txt`](../../../src/Export/Bases/mace.txt)

## Summary

- **87** base types (71 normal, 16 hidden/special such as unique-only, Runeforged or Demigod bases).
- **24** uniques defined.
- Item types: `One Hand Mace` ×44, `Two Hand Mace` ×43
- Base families (region tags): ezomyte ×11, maraketh ×11, karui ×8, vaal ×6, oriath ×4, thebeast ×2

## How PoB handles it

Maces have the largest set of weapon-restricted skill gems (Slams, Strikes). One and two-handed maces share the `Mace` ModFlag.

Weapon type info from `data.weaponTypeInfo` in [Data.lua](../../../src/Modules/Data.lua):

| Type | One-handed | Melee | ModFlag |
|---|---|---|---|
| One Hand Mace | Yes | Yes | Mace |
| Two Hand Mace | No | Yes | Mace |

## Base types

| Name | Type | Level | Requires | Physical | Elemental/Chaos | Crit | APS | Range | Base pDPS | Implicit |
|---|---|---|---|---|---|---|---|---|---|---|
| Smithing Hammer | One Hand Mace | 1 | 11 Str | 5–9 | 5–9 Fire | 5% | 1.4 | 13 | 9.8 | — |
| Wooden Club | One Hand Mace | 1 | — | 6–10 | — | 5% | 1.45 | 13 | 11.6 | — |
| Slim Mace | One Hand Mace | 10 | 21 Str | 12–18 | — | 5% | 1.45 | 13 | 21.8 | — |
| Spiked Club | One Hand Mace | 16 | 31 Str | 15–25 | — | 5% | 1.4 | 13 | 28.0 | 25% increased Melee Strike Range with this weapon |
| Warpick | One Hand Mace | 22 | 41 Str | 19–25 | — | 7% | 1.4 | 13 | 30.8 | +(5-10)% to Critical Damage Bonus |
| Plated Mace | One Hand Mace | 26 | 48 Str | 17–36 | — | 5% | 1.35 | 13 | 35.8 | (20-25)% Surpassing chance for Empowered Slams to cause an Aftershock |
| Brigand Mace | One Hand Mace | 33 | 60 Str | 26–35 | — | 5% | 1.4 | 13 | 42.7 | Breaks (15-25) Armour on Hit |
| Construct Hammer | One Hand Mace | 36 | 65 Str | 37–45 | — | 5% | 1.3 | 13 | 53.3 | 25% chance for Slam Skills to create Jagged Ground |
| Runeforged Slim Mace | One Hand Mace | 38 | 68 Str | 51–77 | 51–77 Cold | 5% | 1.45 | 13 | 92.8 | — |
| Runeforged Warpick | One Hand Mace | 38 | 68 Str | 78–106 | — | 7% | 1.4 | 13 | 128.8 | +(5-10)% to Critical Damage Bonus / (30-40)% increased effect of Fully Broken Armour |
| Runeforged Wooden Club | One Hand Mace | 38 | 68 Str | 83–138 | — | 5% | 1.45 | 13 | 160.2 | (20-30)% increased Area of Effect for Attacks |
| Runeforged Spiked Club | One Hand Mace | 40 | 72 Str | 60–99 | — | 5% | 1.4 | 13 | 111.3 | 25% increased Melee Strike Range with this weapon |
| Calescent Hammer | One Hand Mace | 45 | 80 Str | 23–38 | 23–38 Fire | 5% | 1.4 | 13 | 42.7 | — |
| Morning Star | One Hand Mace | 45 | 80 Str | 34–51 | — | 6.5% | 1.35 | 13 | 57.4 | (15-20)% chance to Sunder Fully Broken Armour on hit |
| Kalguuran Forgehammer | One Hand Mace | 47 | — | 33–55 | — | 5% | 1.45 | 13 | 63.8 | Has 3 Sockets |
| Flared Mace | One Hand Mace | 48 | 86 Str | 36–54 | — | 5% | 1.45 | 13 | 65.2 | — |
| Jade Club | One Hand Mace | 49 | 87 Str | 34–56 | — | 5% | 1.4 | 13 | 63.0 | Generate 1 Glory when you kill an enemy |
| Battle Pick | One Hand Mace | 51 | 91 Str | 36–48 | — | 7% | 1.4 | 13 | 58.8 | +(5-10)% to Critical Damage Bonus |
| Lumen Mace | One Hand Mace | 54 | 96 Str | 37–62 | — | 5% | 1.45 | 13 | 71.8 | Your Strikes are Holyflame Boosted once every 8 seconds |
| Marching Mace | One Hand Mace | 54 | 96 Str | 35–73 | — | 5% | 1.35 | 13 | 72.9 | (20-25)% Surpassing chance for Empowered Slams to cause an Aftershock |
| Execratus Hammer | One Hand Mace | 57 | 101 Str | 41–62 | — | 5% | 1.45 | 13 | 74.7 | Gain 1 Reckoning when Hit by an Enemy |
| Bandit Mace | One Hand Mace | 59 | 104 Str | 47–64 | — | 5% | 1.4 | 13 | 77.7 | — |
| Torment Club | One Hand Mace | 61 | 108 Str | 41–69 | — | 5% | 1.45 | 13 | 79.8 | — |
| Structured Hammer | One Hand Mace | 62 | 109 Str | 55–67 | — | 5% | 1.3 | 13 | 79.3 | 40% chance to Daze on Hit |
| Runeforged Kalguuran Forgehammer | One Hand Mace | 65 | — | 59–99 | — | 5% | 1.75 | 13 | 138.2 | Has 3 Sockets |
| Runeforged Kalguuran Forgehammer | One Hand Mace | 65 | — | 98–163 | — | 5% | 1.45 | 13 | 189.2 | Has 3 Sockets |
| Runeforged Kalguuran Forgehammer | One Hand Mace | 65 | — | 59–99 | — | 10% | 1.45 | 13 | 114.5 | Has 3 Sockets |
| Runeforged Kalguuran Forgehammer | One Hand Mace | 65 | — | 59–99 | — | 5% | 1.45 | 13 | 114.5 | Has 3 Sockets / +(100-150) to maximum Runic Ward |
| Runeforged Morning Star | One Hand Mace | 65 | 114 Str | — | 98–147 Fire | 6.5% | 1.35 | 13 | 0.0 | — |
| Flanged Mace | One Hand Mace | 67 | 134 Str | 48–72 | — | 5% | 1.45 | 13 | 87.0 | — |
| Crown Mace | One Hand Mace | 72 | 149 Str | 41–84 | — | 5% | 1.35 | 13 | 84.4 | (20-25)% Surpassing chance for Empowered Slams to cause an Aftershock |
| Marauding Mace | One Hand Mace | 77 | 163 Str | 45–74 | — | 5% | 1.4 | 13 | 83.3 | Breaks (150-250) Armour on Hit |
| Molten Hammer | One Hand Mace | 77 | 163 Str | 37–61 | 37–61 Fire | 5% | 1.4 | 13 | 68.6 | — |
| Akoyan Club | One Hand Mace | 78 | 163 Str | 50–83 | — | 5% | 1.4 | 13 | 93.1 | Generate 1 Glory when you kill an enemy |
| Strife Pick | One Hand Mace | 78 | 163 Str | 51–69 | — | 7% | 1.4 | 13 | 84.0 | +(5-10)% to Critical Damage Bonus |
| Fortified Hammer | One Hand Mace | 79 | 163 Str | 70–86 | — | 5% | 1.3 | 13 | 101.4 | 25% chance for Slam Skills to create Jagged Ground |
| Felled Greatclub | Two Hand Mace | 1 | — | 11–15 | — | 5% | 1.2 | 15 | 15.6 | — |
| Oak Greathammer | Two Hand Mace | 1 | 11 Str | 14–25 | — | 5% | 1.05 | 15 | 20.5 | Causes (20-40)% increased Stun Buildup |
| Forge Maul | Two Hand Mace | 11 | 23 Str | 22–30 | — | 5% | 1.1 | 15 | 28.6 | Crushes Enemies on Hit |
| Studded Greatclub | Two Hand Mace | 16 | 31 Str | 28–42 | — | 5% | 1.15 | 15 | 40.2 | — |
| Cultist Greathammer | Two Hand Mace | 22 | 41 Str | 35–48 | — | 5% | 1.05 | 15 | 43.6 | Strikes deal Splash Damage |
| Temple Maul | Two Hand Mace | 28 | 52 Str | 32–66 | — | 5% | 1.2 | 15 | 58.8 | — |
| Leaden Greathammer | Two Hand Mace | 33 | 60 Str | 53–72 | — | 5% | 1.1 | 15 | 68.8 | — |
| Crumbling Maul | Two Hand Mace | 38 | 68 Str | 56–69 | — | 8% | 1.1 | 15 | 68.8 | Causes Enemies to Explode on Critical kill, for 10% of their Life as Physical Damage |
| Runeforged Felled Greatclub | Two Hand Mace | 38 | 68 Str | 118–160 | — | 5% | 1.2 | 15 | 166.8 | — |
| Runeforged Oak Greathammer | Two Hand Mace | 38 | 68 Str | 62–116 | — | 5% | 1.05 | 15 | 93.5 | Causes (20-40)% increased Stun Buildup |
| Runeforged Studded Greatclub | Two Hand Mace | 38 | 68 Str | 20–53 | 60–160 Lightning | 5% | 1.15 | 15 | 42.0 | — |
| Runeforged Cultist Greathammer | Two Hand Mace | 40 | 72 Str | 131–178 | — | 5% | 1.05 | 15 | 162.2 | Strikes deal Splash Damage / (20-30)% increased Bleeding Duration |
| Runeforged Forge Maul | Two Hand Mace | 40 | 72 Str | 126–171 | — | 10% | 1.1 | 15 | 163.4 | Crushes Enemies on Hit |
| Pointed Maul | Two Hand Mace | 45 | 80 Str | 62–93 | — | 6.5% | 1.1 | 15 | 85.2 | — |
| Snakewood Greathammer | Two Hand Mace | 45 | 80 Str | 57–105 | — | 5% | 1.05 | 15 | 85.0 | Causes (20-40)% increased Stun Buildup |
| Blacksmith Maul | Two Hand Mace | 48 | 86 Str | 65–88 | — | 5% | 1.1 | 15 | 84.2 | Crushes Enemies on Hit |
| Totemic Greatclub | Two Hand Mace | 50 | 89 Str | 71–96 | — | 5% | 1.1 | 15 | 91.9 | Warcries Empower an additional Attack |
| Zealot Greathammer | Two Hand Mace | 51 | 91 Str | 64–87 | — | 5% | 1.05 | 15 | 79.3 | Strikes deal Splash Damage |
| Greatmace | Two Hand Mace | 54 | 96 Str | 70–117 | — | 5% | 1.1 | 15 | 102.9 | — |
| Solemn Maul | Two Hand Mace | 54 | 96 Str | 54–112 | — | 5% | 1.2 | 15 | 99.6 | — |
| Runeforged Crumbling Maul | Two Hand Mace | 55 | 97 Str | 96–117 | — | 8% | 1.1 | 15 | 117.2 | Causes Enemies to Explode on Critical kill, for 10% of their Life as Physical Damage |
| Runeforged Leaden Greathammer | Two Hand Mace | 55 | 60 Str/50 Int | 121–164 | — | 5% | 1.1 | 15 | 156.8 | — |
| Runeforged Temple Maul | Two Hand Mace | 55 | 76 Str/40 Dex | 59–122 | — | 5% | 1.3 | 15 | 117.7 | — |
| Precise Greathammer | Two Hand Mace | 58 | 102 Str | 74–101 | — | 8% | 1.15 | 15 | 100.6 | — |
| Heavy Greathammer | Two Hand Mace | 59 | 104 Str | 86–116 | — | 5% | 1.1 | 15 | 111.1 | — |
| Giant Maul | Two Hand Mace | 61 | 108 Str | 104–156 | — | 5% | 1 | 15 | 130.0 | — |
| Disintegrating Maul | Two Hand Mace | 62 | 109 Str | 84–102 | — | 8% | 1.1 | 15 | 102.3 | Causes Enemies to Explode on Critical kill, for 10% of their Life as Physical Damage |
| Runeforged Pointed Maul | Two Hand Mace | 65 | 114 Str | 114–172 | — | 6.5% | 1.1 | 15 | 157.3 | Strikes deal Splash Damage |
| Anvil Maul | Two Hand Mace | 67 | 134 Str | 86–117 | — | 5% | 1.1 | 15 | 111.7 | Crushes Enemies on Hit |
| Sacred Maul | Two Hand Mace | 72 | 149 Str | 69–144 | — | 5% | 1.2 | 15 | 127.8 | — |
| Ironwood Greathammer | Two Hand Mace | 77 | 163 Str | 90–168 | — | 5% | 1.05 | 15 | 135.5 | Causes (30-50)% increased Stun Buildup |
| Massive Greathammer | Two Hand Mace | 77 | 163 Str | 109–147 | — | 5% | 1.1 | 15 | 140.8 | — |
| Fanatic Greathammer | Two Hand Mace | 78 | 163 Str | 92–125 | — | 5% | 1.05 | 15 | 113.9 | Strikes deal Splash Damage |
| Tawhoan Greatclub | Two Hand Mace | 78 | 163 Str | 103–140 | — | 5% | 1.1 | 15 | 133.7 | Warcries Empower an additional Attack |
| Ruination Maul | Two Hand Mace | 79 | 163 Str | 95–116 | — | 8% | 1.1 | 15 | 116.1 | Causes Enemies to Explode on Critical kill, for 10% of their Life as Physical Damage |

_Base pDPS = average base physical damage × attacks per second, before quality and modifiers._

<details><summary>Hidden / special bases (16)</summary>

| Name | Type | Level | Requires | Physical | Elemental/Chaos | Crit | APS | Range | Base pDPS | Implicit |
|---|---|---|---|---|---|---|---|---|---|---|
| Runemastered Wooden Club | One Hand Mace | 55 | 97 Str | 132–220 | — | 5% | 1.45 | 13 | 255.2 | (20-30)% increased Area of Effect for Attacks |
| Runeforged Marching Mace | One Hand Mace | 65 | 114 Str | 49–101 | — | 7.5% | 1.35 | 13 | 101.2 | (20-25)% Surpassing chance for Empowered Slams to cause an Aftershock |
| Runemastered Torment Club | One Hand Mace | 65 | 114 Str | — | 44–209 Cold | 5% | 1.45 | 13 | 0.0 | 100% of Lightning Damage Converted to Cold Damage |
| Runemastered Torment Club | One Hand Mace | 65 | 114 Str | 44–73 | — | 5% | 1.45 | 13 | 84.8 | Skills Gain (4-6)% of damage as Extra Lightning damage per 50 Runic Ward Cost |
| Runemastered Torment Club | One Hand Mace | 65 | 114 Str | 44–73 | — | 5% | 1.45 | 13 | 84.8 | +(1.5-2) metres to Melee Strike Range |
| Runemastered Torment Club | One Hand Mace | 65 | 114 Str | — | 85–403 Lightning | 5% | 1.45 | 13 | 0.0 | (40-60)% increased Lightning Damage |
| Runemastered Torment Club | One Hand Mace | 65 | 114 Str | 44–73 | — | 5% | 1.45 | 13 | 84.8 | (50-100)% chance for Lightning Skills to Chain an additional time |
| Runemastered Torment Club | One Hand Mace | 65 | 124 Str | 54–91 | — | 5% | 1.45 | 13 | 105.1 | — |
| Runemastered Felled Greatclub | Two Hand Mace | 55 | 97 Str | 176–238 | — | 10% | 1.2 | 15 | 248.4 | — |
| Runemastered Oak Greathammer | Two Hand Mace | 55 | 97 Str | 96–177 | — | 5% | 1.05 | 15 | 143.3 | Causes (20-40)% increased Stun Buildup |
| Runemastered Studded Greatclub | Two Hand Mace | 55 | 97 Str | 13–120 | 40–362 Lightning | 5% | 1.15 | 15 | 76.5 | — |
| Aberrant Sledge | Two Hand Mace | 70 | 163 Str | 68–141 | — | 5% | 1.2 | 15 | 125.4 | — |
| Runemastered Aberrant Sledge | Two Hand Mace | 70 | 163 Str | 138–288 | — | 5% | 1 | 15 | 213.0 | — |
| Runemastered Aberrant Sledge | Two Hand Mace | 70 | 163 Str | 68–141 | — | 5% | 1.2 | 15 | 125.4 | Skills which create Fissures have a 50% chance to create an additional Fissure |
| Runemastered Aberrant Sledge | Two Hand Mace | 70 | 163 Str | 68–141 | — | 5% | 1.2 | 15 | 125.4 | (200-300)% increased Freeze Buildup |
| Runemastered Aberrant Sledge | Two Hand Mace | 70 | 163 Str | 27–56 | 108–225 Cold | 5% | 1.2 | 15 | 49.8 | — |

</details>

## Skill gems that require this weapon (21)

Matched on the `weaponRequirements` field in `Gems.lua`. Gems with generic requirements ("Any Martial Weapon" etc.) are not listed. See [Gems](../../gems/README.md).

| Gem | Type | Weapon requirement | Tags |
|---|---|---|---|
| Ancestral Warrior Totem | Totem | One Hand Mace, Two Hand Mace | Attack, Melee, AoE, Duration, Conditional, Meta |
| Anchor Drop | Attack | One Hand Mace, Two Hand Mace | Trigger, Melee, Slam, AoE, Duration |
| Armour Breaker | Attack | One Hand Mace, Two Hand Mace | Melee, Strike, AoE, Physical |
| Boneshatter | Attack | One Hand Mace, Two Hand Mace | Melee, Strike, AoE |
| Earthquake | Attack | One Hand Mace, Two Hand Mace | Melee, Slam, AoE |
| Earthshatter | Attack | One Hand Mace, Two Hand Mace | Melee, Slam, AoE, Duration |
| Forge Hammer | Attack | One Hand Mace, Two Hand Mace | Melee, Slam, AoE, Fire, Duration |
| Hammer of the Gods | Attack | One Hand Mace, Two Hand Mace | Melee, Slam, AoE, Duration, Conditional |
| Leap Slam | Attack | One Hand Mace, Two Hand Mace | Melee, Slam, AoE, Travel, Payoff |
| Mace Strike | Attack | One Hand Mace | Melee, Strike, AoE |
| Mace Strike | Attack | One Hand Mace, Two Hand Mace | Melee, Strike, AoE |
| Mace Strike | Attack | Two Hand Mace | Melee, Strike, AoE |
| Molten Blast | Attack | One Hand Mace, Two Hand Mace | Projectile, AoE, Fire |
| Molten Forge | Attack | One Hand Mace, Two Hand Mace | Trigger, Melee, Slam, AoE, Sustained, Fire, Duration |
| Perfect Strike | Attack | One Hand Mace, Two Hand Mace | Melee, Strike, AoE, Fire, Channelling |
| Rolling Slam | Attack | One Hand Mace, Two Hand Mace | Melee, Slam, AoE |
| Stampede | Attack | One Hand Mace, Two Hand Mace | Melee, Slam, AoE, Duration, Travel |
| Starborn Onslaught | Attack | Two Hand Mace | Melee, Slam, AoE, Physical, Cold, Duration, Conditional |
| Sunder | Attack | One Hand Mace, Two Hand Mace | Melee, Slam, AoE, Duration, Payoff |
| Supercharged Slam | Attack | Two Hand Mace | Melee, Slam, AoE, Channelling, Staged |
| Volcanic Fissure | Attack | One Hand Mace, Two Hand Mace | Melee, Slam, AoE, Sustained, Fire, Duration |

## Craftable affixes (29 groups)

Computed from `ModItem.lua`: a mod is listed if, for at least one normal base in this category, the first `weightKey` matching the base's tags has a weight above 0 (the same rule the game uses). Essence-only or zero-weight mods are excluded.

| Type | Group | Tiers | Level | Highest tier text |
|---|---|---|---|---|
| Prefix | IncreasedWeaponElementalDamagePercent | 12 | 4–81 | (120-139)% increased Elemental Damage with Attacks |
| Prefix | LocalAccuracyRating | 9 | 8–76 | +(451-550) to Accuracy Rating |
| Prefix | LocalColdDamage | 20 | 1–81 | Adds (102-114) to (154-173) Cold Damage |
| Prefix | LocalFireDamage | 20 | 1–81 | Adds (123-143) to (187-216) Fire Damage |
| Prefix | LocalIncreasedPhysicalDamagePercentAndAccuracyRating | 8 | 8–81 | (75-79)% increased Physical Damage / +(175-200) to Accuracy Rating |
| Prefix | LocalLightningDamage | 20 | 1–81 | Adds (1-18) to (283-328) Lightning Damage |
| Prefix | LocalPhysicalDamage | 18 | 1–75 | Adds (34-51) to (58-86) Physical Damage |
| Prefix | LocalPhysicalDamagePercent | 8 | 1–82 | (170-179)% increased Physical Damage |
| Suffix | AdditionalEnduranceChargeChance | 1 | 50–50 | (30-50)% chance when you gain an Endurance Charge to gain an additional Endurance Charge |
| Suffix | AdditionalFissureChance | 1 | 55–55 | Skills which create Fissures have a (40-60)% chance to create an additional Fissure |
| Suffix | AftershockChance | 2 | 50–70 | (21-30)% Surpassing chance for Slam Skills you use yourself to cause an Aftershock |
| Suffix | ArmourBreak | 2 | 55–70 | Break (76-100)% increased Armour |
| Suffix | GlobalIncreaseMeleeSkillGemLevel | 4 | 18–81 | +4 to Level of all Melee Skills |
| Suffix | GlobalIncreaseMeleeSkillGemLevelWeapon | 4 | 18–81 | +5 to Level of all Melee Skills |
| Suffix | GloryOnKill | 2 | 45–75 | Generate 2 Glory when you kill an enemy |
| Suffix | LifeGainPerTargetLocal | 4 | 8–40 | Grants 5 Life per Enemy Hit |
| Suffix | LifeGainedFromEnemyDeath | 8 | 1–77 | Gain (69-84) Life per enemy killed |
| Suffix | LifeLeechLocalPermyriad | 4 | 21–65 | Leeches (9-9.9)% of Physical Damage as Life |
| Suffix | LocalAttributeRequirements | 5 | 24–60 | 35% reduced Attribute Requirements |
| Suffix | LocalCriticalStrikeChance | 6 | 1–73 | (57-66)% increased Critical Hit Chance |
| Suffix | LocalCriticalStrikeMultiplier | 6 | 8–73 | +(23-25)% to Critical Damage Bonus |
| Suffix | LocalIncreasedAttackSpeed | 8 | 1–77 | (26-28)% increased Attack Speed |
| Suffix | LocalLightRadiusAndAccuracy | 3 | 8–30 | +(41-60) to Accuracy Rating / 15% increased Light Radius |
| Suffix | LocalStunDamageIncrease | 6 | 5–74 | Causes (71-80)% increased Stun Buildup |
| Suffix | ManaGainedFromEnemyDeath | 8 | 1–78 | Gain (36-45) Mana per enemy killed |
| Suffix | ManaLeechLocalPermyriad | 4 | 21–65 | Leeches (8-8.9)% of Physical Damage as Mana |
| Suffix | MaximumRage | 4 | 55–75 | +(13-18) to Maximum Rage |
| Suffix | Strength | 8 | 1–74 | +(31-33) to Strength |
| Suffix | WarcriesExertAnAdditionalAttack | 1 | 45–45 | Warcries Empower an additional Attack |

## Uniques (24)

| Unique | Base | Source | League |
|---|---|---|---|
| Brain Rattler | Studded Greatclub | — | — |
| Brutus' Lead Sprinkler | Morning Star | — | Runes of Aldur |
| Brynhand's Mark | Wooden Club | — | — |
| Chober Chaber | Leaden Greathammer | — | — |
| Frostbreath | Slim Mace | — | — |
| Hoghunt | Felled Greatclub | — | — |
| Hrimnor's Hymn | Oak Greathammer | — | — |
| Marohi Erqi | Totemic Greatclub | — | Rise of the Abyssal |
| Mjölner | Torment Club | — | Dawn of the Hunt |
| Nebuloch | Brigand Mace | — | Dawn of the Hunt |
| Olrovasara | Torment Club | Drops from Olroth, Origin of the Fall | — |
| Quecholli | Crumbling Maul | — | — |
| Sadist's Mercy | Flanged Mace | — | Runes of Aldur |
| Sculpted Suffering | Warpick | — | Dawn of the Hunt |
| Seeing Stars | {variant:1,2}Plated Mace | — | — |
| Serle's Grit | Kalguuran Forgehammer | — | Runes of Aldur |
| Shyaba | Temple Maul | — | Dawn of the Hunt |
| The Empty Roar | Cultist Greathammer | — | Dawn of the Hunt |
| The Hammer of Faith | Giant Maul | — | Dawn of the Hunt |
| Tidebreaker | Pointed Maul | — | Dawn of the Hunt |
| Trenchtimbre | Spiked Club | — | — |
| Trephina | Forge Maul | — | — |
| Twisted Empyrean | Aberrant Sledge | — | Runes of Aldur |
| Wylund's Stake | Smithing Hammer | No longer obtainable | — |
