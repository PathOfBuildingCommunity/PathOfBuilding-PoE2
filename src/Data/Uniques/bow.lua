-- Item data (c) Grinding Gear Games

return {
-- Weapon: Bow
[[
Death's Harp
Dualstring Bow
Variant: 0.2.0
Variant: 0.3.0
Variant: 0.5.0
Variant: Current
Implicits: 1
{tags:attack}Bow Attacks have +50% Surpassing chance to fire an additional Projectile
{variant:1}{tags:damage,attack,critical}+(50-70)% to Critical Damage Bonus
{variant:2}{tags:damage,attack,critical}+(30-40)% to Critical Damage Bonus
{variant:3,4}{tags:damage,attack,critical}+(20-25)% to Critical Damage Bonus
{variant:1,2,3}{tags:attack}Bow Attacks fire 3 additional Arrows
{tags:resource,life}Gain (20-30) Life per enemy killed
{tags:resource,mana}Gain (12-18) Mana per enemy killed
{variant:4}{tags:attack}Bow Attacks have +(250-330)% Surpassing chance to fire an additional Projectile
]],[[
Doomfletch
Composite Bow
League: Dawn of the Hunt
Variant: Pre 0.4.0
Variant: Current
{tags:physical_damage,damage,physical,attack}Adds (5-7) to (10-12) Physical Damage
{tags:attribute}+10 to Dexterity
{tags:resource,mana}(30-50)% increased Mana Regeneration Rate
{variant:1}{tags:elemental_damage,physical_damage,damage,physical,elemental,attack}Attacks with this Weapon Gain 50% of Physical damage as extra damage of each Element
{variant:2}{tags:elemental_damage,physical_damage,damage,physical,elemental,attack}Attacks with this Weapon Gain 100% of Physical damage as extra damage of each Element
]],[[
Fairgraves' Curse
Artillery Bow
League: Rise of the Abyssal
Implicits: 2
Grants Skill: Level (1-20) Phantasmal Arrow
Bow Rain Skills fire 50% increased number of Projectiles
{tags:elemental_damage,damage,elemental,fire,attack}Adds (76-98) to (126-193) Fire Damage
{tags:elemental,fire,ailment}(200-300)% increased Flammability Magnitude
{tags:elemental_damage,damage,elemental,fire,ailment}(75-100)% increased Ignite Magnitude
{tags:resource,life}30% reduced Life Recovery rate
{tags:physical}-30 Physical Damage taken from Hits
Attack Hits inflict Spectral Fire for 8 seconds
]],[[
Ironbound
Warden Bow
League: Runes of Aldur
Implicits: 1
Projectile Attacks have (25-35)% chance to Chain
{tags:defences,armour}+(100-150) to Armour
{tags:attack,speed}(5-10)% increased Attack Speed
{tags:block}+12% to Block chance
{tags:block}(3-5)% increased Block chance per 100 total Item Armour on Equipped Armour Items
Hits with this weapon have (1-2) to (4-5) Added Physical Damage per 1% Block Chance
Arrows Return if they have Pierced a target which had Fully Broken Armour
]],[[
Periphery
Heartwood Shortbow
League: Runes of Aldur
Implicits: 1
Grants Skill: Level (1-20) Azmerian Swarms
{tags:elemental_damage,damage,elemental,fire,attack}Adds (48-59) to (75-97) Fire Damage
{tags:elemental_damage,damage,elemental,cold,attack}Adds (35-53) to (65-80) Cold Damage
{tags:elemental_damage,damage,elemental,lightning,attack}Adds (1-8) to (123-152) Lightning Damage
{tags:attack,speed}(8-14)% increased Attack Speed
{tags:elemental}Elemental Damage from Hits Contributes to Flammability, Ignite, and Chill Magnitudes, Freeze Buildup, and Shock Chance
]],[[
Lioneye's Glare
Heavy Bow
League: Dawn of the Hunt
Variant: Pre 0.4.0
Variant: Current
Implicits: 1
Mark Skills have +1 to Limit
{tags:physical_damage,damage,physical,attack}(150-240)% increased Physical Damage
{tags:attack}+(300-500) to Accuracy Rating
{tags:attack,speed}10% increased Attack Speed
{tags:attribute}+(20-30) to Dexterity
+2 metres to Dodge Roll distance if you haven't Dodge Rolled Recently
-1 metre to Dodge Roll distance if you've Dodge Rolled Recently
{variant:1}Repeatable Attacks with this Bow Repeat +1 time if no enemies are in your Presence
{variant:2}Repeatable Attacks with this Bow Repeat +2 times if no enemies are in your Presence
]],[[
Quill Rain
Shortbow
{tags:attack,speed}100% increased Attack Speed
{tags:attribute}+(10-20) to Dexterity
{tags:attack,speed}(50-100)% increased Arrow Speed
{tags:damage}40% less Attack Damage
]],[[
Slivertongue
Zealot Bow
League: Dawn of the Hunt
{tags:physical_damage,damage,physical,attack}Adds (40-48) to (65-72) Physical Damage
{tags:attack,critical}+(4-6)% to Critical Hit Chance
{tags:resource,life,physical,attack}Leeches (5-8)% of Physical Damage as Life
{tags:resource,mana,physical,attack}Leeches (4-7)% of Physical Damage as Mana
{tags:attack}Arrows Fork
{tags:attack}Arrows Pierce all targets after Forking
]],[[
Splinterheart
Recurve Bow
Variant: Pre 0.1.1
Variant: Current
{variant:1}{tags:physical_damage,damage,physical,attack}(60-80)% increased Physical Damage
{variant:2}{tags:physical_damage,damage,physical,attack}(120-160)% increased Physical Damage
{tags:attack}+(50-70) to Accuracy Rating
{tags:speed}(20-30)% increased Projectile Speed
Projectiles Split towards +2 targets
]],[[
Voltaxic Rift
Fanatic Bow
League: Dawn of the Hunt
Variant: Pre 0.4.0
Variant: Current
{variant:1}{tags:elemental_damage,damage,elemental,lightning,attack}Adds 1 to (200-300) Lightning Damage
{variant:2}{tags:elemental_damage,damage,elemental,lightning,attack}Adds 1 to (300-500) Lightning Damage
{tags:chaos_damage,elemental_damage,damage,elemental,lightning,chaos}100% of Lightning Damage Converted to Chaos Damage
{tags:attack,speed}(10-15)% increased Attack Speed
{tags:poison,elemental,lightning,chaos,ailment}Chaos Damage from Hits also Contributes to Shock Chance
]],[[
Widowhail
Crude Bow
(150-250)% increased bonuses gained from Equipped Quiver
]],
}
