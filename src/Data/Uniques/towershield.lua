-- Item data (c) Grinding Gear Games

return {
-- Shield: Armour
[[
Chernobog's Pillar
Blacksteel Tower Shield
League: Dawn of the Hunt
Implicits: 1
Grants Skill: Raise Shield
{tags:defences,armour}(100-150)% increased Armour
Gain 1% of damage as Fire damage per 1% Chance to Block
{tags:elemental_resistance,fire_resistance,elemental,fire,resistance}+(30-40)% to Fire Resistance
{tags:chaos_resistance,chaos,resistance}+(23-29)% to Chaos Resistance
+(150-200) to Stun Threshold
]],[[
Dionadair
Splintered Tower Shield
Version: Pre 0.1.1
Version: Current
Implicits: 1
Grants Skill: Raise Shield
{tags:defences,armour}(60-80)% increased Armour
{tags:attribute}+(10-15) to Strength
{version:2}{tags:flat_life_regen,resource,life}(3-5) Life Regeneration per second
{version:1}30% reduced Stun Threshold
{version:2}20% reduced Stun Threshold
Stun Threshold is Doubled while Blocking
]],[[
Doomgate
Braced Tower Shield
Version: Pre 0.1.1
Version: Pre 0.3.0
Version: Current
Implicits: 1
Grants Skill: Raise Shield
{version:1,2}{tags:block}80% increased Block chance
{version:3}{tags:block}(80-100)% increased Block chance
{tags:defences,armour}(100-150)% increased Armour
{version:2,3}{tags:chaos_resistance,chaos,resistance}+(13-17)% to Chaos Resistance
{version:1,2}You take 20% of damage from Blocked Hits
{version:3}You take (25-40)% of damage from Blocked Hits
Enemies are Culled on Block
]],[[
Lycosidae
Rampart Tower Shield
Version: Pre 0.1.1
Version: Pre 0.3.0
Version: Current
Implicits: 1
Grants Skill: Raise Shield
{version:1,2}{tags:block}(30-40)% increased Block chance
{version:3}{tags:block}(10-15)% increased Block chance
{tags:defences,armour}(60-100)% increased Armour
{tags:attack}Accuracy Rating is Doubled
{version:1}Blocking Damage Poisons the Enemy as though dealing 100 Base Chaos Damage
{version:2,3}Blocking Damage Poisons the Enemy as though dealing 200 Base Chaos Damage
]],[[
Nightfall
Glacial Fortress
League: Runes of Aldur
Implicits: 2
Grants Skill: Raise Shield
Grants Skill: Level (1-20) Soaring Midnight
+150 Strength Requirement
{tags:block}(10-20)% increased Block chance
{tags:defences,armour}(350-450)% increased Armour
{tags:cold_resistance,elemental_resistance,elemental,cold,resistance}+(30-40)% to Cold Resistance
(10-20)% of Fire damage taken as Cold damage
(10-20)% of Lightning damage taken as Cold damage
]],[[
Redblade Banner
Heraldric Tower Shield
Version: Pre 0.3.0
Version: Pre 1.0.0
Version: Current
League: Dawn of the Hunt
Implicits: 1
Grants Skill: Raise Shield
{version:1}{tags:block}(20-30)% increased Block chance
{version:2}{tags:block}(10-15)% increased Block chance
{version:3}{tags:block}(20-30)% increased Block chance
{version:1,2}{tags:defences,armour}(60-100)% increased Armour
{version:3}{tags:defences,armour}(80-120)% increased Armour
{tags:attribute}+(20-30) to Strength
+(100-150) to Stun Threshold
{version:3}{tags:aura}Enemies in your Presence have double Power
{version:3}Gain Redblade Ferocity for 8 seconds when your Warcry counts at least 20 Power
{version:1,2}Enemies in your Presence count as having double Power
]],[[
The Surrender
{version:1}Stone Tower Shield
{version:2}Vaal Tower Shield
Version: Pre 0.4.0
Version: Current
Implicits: 1
Grants Skill: Raise Shield
{tags:block}(40-60)% increased Block chance
{tags:defences,armour}(150-200)% increased Armour
+(150-200) to Stun Threshold
{tags:block,resource,life}Recover 4% of maximum Life when you Block
]],[[
Svalinn
Crucible Tower Shield
Version: Pre 0.3.0
Version: Pre 0.4.0
Version: Pre 0.5.0
Version: Current
Source: Drops from unique{Olroth, Origin of the Fall}
Requires Level 60
Implicits: 2
Grants Skill: Raise Shield
Grants Skill: Level (1-20) Cast on Block
{version:4}{tags:runic_ward}+(50-100) to maximum Runic Ward
{version:1}{tags:defences,armour}(100-150)% increased Armour
{version:2}{tags:defences,armour}(150-200)% increased Armour
{version:3,4}{tags:defences,armour}(200-300)% increased Armour
{version:1}{tags:block}-(20-10)% to maximum Block chance
Chance to Block Damage is Lucky
{version:2}You take (15-20)% of damage from Blocked Hits
{version:3,4}You take (0-20)% of damage from Blocked Hits
]],[[
The Wailing Wall
Effigial Tower Shield
Source: No longer obtainable
Implicits: 1
Grants Skill: Raise Shield
{tags:speed}10% reduced Movement Speed
{tags:defences,armour}(100-150)% increased Armour
+(100-150) to Stun Threshold
Cannot use Shield Skills
]],[[
Window to Paradise
Barricade Tower Shield
League: Dawn of the Hunt
Implicits: 1
Grants Skill: Raise Shield
{tags:defences,armour}(60-120)% increased Armour
{tags:resource,mana}+(60-100) to maximum Mana
{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+(10-15)% to all Elemental Resistances
{tags:elemental}Inflict Elemental Exposure to enemies 3 metres in front of you
{tags:elemental}for 4 seconds, every 0.25 seconds while Raised
]],[[
Wulfsbane
Painted Tower Shield
Version: Pre 0.3.0
Version: Current
Implicits: 1
Grants Skill: Raise Shield
{tags:resource,life}+(40-60) to maximum Life
{tags:attribute}+(10-15) to Strength
+(60-80) to Stun Threshold
{version:2}{tags:block}Intimidate Enemies on Block for 8 seconds
{version:1}{tags:block}Permanently Intimidate enemies on Block
]],
}
