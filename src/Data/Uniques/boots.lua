-- Item data (c) Grinding Gear Games

return {
-- Boots: Armour
[[
Atziri's Step
Cinched Boots
Source: Drops from unique{Atziri's Vault} in normal{Vaal Temple}
League: Fate of the Vaal
{tags:speed}30% increased Movement Speed
{tags:defences,evasion}(80-120)% increased Evasion Rating
{tags:resource,life}+(70-100) to maximum Life
{tags:defences,evasion}Gain Deflection Rating equal to (40-60)% of Evasion Rating
-(12-6)% to amount of Damage Prevented by Deflection
Cannot be Light Stunned by Deflected Hits
]],[[
Birth of Fury
Stone Greaves
Variant: Pre 0.1.1
Variant: Current
{variant:1}{tags:speed}15% increased Movement Speed
{variant:2}{tags:speed}20% increased Movement Speed
{tags:resource,life}+(40-60) to maximum Life
{variant:1}{tags:elemental_resistance,fire_resistance,elemental,fire,resistance}+(10-20)% to Fire Resistance
{variant:2}{tags:elemental_resistance,fire_resistance,elemental,fire,resistance}+(20-30)% to Fire Resistance
{tags:elemental_damage,damage,elemental,fire}Drop Ignited Ground while moving, which lasts 8 seconds and Ignites as though dealing Fire Damage equal to 10% of your maximum Life
]],[[
Corpsewade
Iron Greaves
Implicits: 1
Grants Skill: Level (1-20) Decompose
{tags:speed}10% increased Movement Speed
{tags:defences,armour}(30-50)% increased Armour
{tags:attribute}+(5-10) to Strength
Trigger Decompose every 1.2 metres travelled
]],[[
The Infinite Pursuit
Bronze Greaves
Variant: Pre 0.1.1
Variant: Current
{tags:speed}15% increased Movement Speed
{tags:defences,armour}(100-150)% increased Armour
{tags:resource,life}+(80-100) to maximum Life
(80-100)% increased Chance to be afflicted by Ailments when Hit
{variant:1}20% increased Movement Speed while affected by an Ailment
{variant:2}25% increased Movement Speed while affected by an Ailment
]],[[
Legionstride
Rough Greaves
Variant: Pre 0.1.1
Variant: Current
{variant:2}{tags:defences,armour}+(50-70) to Armour
{variant:1}{tags:defences,armour}(50-80)% increased Armour
{variant:1}+(30-50) to Stun Threshold
{variant:2}+(50-70) to Stun Threshold
{tags:block}+10% to Block chance
{tags:physical,attack}-10 Physical damage taken from Projectile Attacks
]],[[
Trampletoe
Trimmed Greaves
Variant: Pre 0.1.1
Variant: Current
{variant:1}{tags:speed}10% increased Movement Speed
{variant:2}{tags:speed}20% increased Movement Speed
{tags:defences,armour}(50-100)% increased Armour
50% increased Attribute Requirements
Deal 30% of Overkill damage to enemies within 2 metres of the enemy killed
]],
-- Boots: Evasion
[[
Briarpatch
Laced Boots
Variant: Pre 0.1.1
Variant: Current
{tags:speed}(10-20)% increased Movement Speed
{tags:resource,life}+(40-60) to maximum Life
+(60-80) to Stun Threshold
{variant:1}{tags:damage,critical}+0.15% to Thorns Critical Hit Chance
{variant:2}{tags:damage,critical}+25% to Thorns Critical Hit Chance
{variant:2}{tags:physical_damage,damage,physical}(10-15) to (20-25) Physical Thorns damage
]],[[
Bushwhack
Lizardscale Boots
{tags:speed}(15-25)% increased Movement Speed
{tags:defences,evasion}(50-80)% increased Evasion Rating
{tags:attribute}+(10-20) to Dexterity
{tags:physical}Physical Damage is Pinning
]],[[
Gamblesprint
Embossed Boots
Variant: Pre 0.1.1
Variant: Current
{tags:defences,evasion}(100-140)% increased Evasion Rating
{variant:2}{tags:drop}(10-15)% increased Rarity of Items found
{tags:attribute}+(10-15) to Dexterity
{variant:1}{tags:elemental_resistance,lightning_resistance,elemental,lightning,resistance}+(5-15)% to Lightning Resistance
{variant:2}{tags:elemental_resistance,lightning_resistance,elemental,lightning,resistance}+(15-25)% to Lightning Resistance
Gain 0% to 40% increased Movement Speed at random when Hit, until Hit again
]],[[
Thunderstep
Studded Boots
Source: No longer obtainable
Variant: Pre 0.1.1
Variant: Current
{variant:1}{tags:speed}(10-15)% increased Movement Speed
{variant:2}{tags:speed}(15-25)% increased Movement Speed
{tags:defences,evasion}(80-100)% increased Evasion Rating
{tags:elemental_resistance,lightning_resistance,elemental,lightning,resistance}+(3-5)% to Maximum Lightning Resistance
{variant:1}{tags:elemental_resistance,lightning_resistance,elemental,lightning,resistance}+(25-35)% to Lightning Resistance
{variant:2}{tags:elemental_resistance,lightning_resistance,elemental,lightning,resistance}+(30-50)% to Lightning Resistance
]],
-- Boots: Energy Shield
[[
Bones of Ullr
Lattice Sandals
Variant: Pre 0.1.1
Variant: Pre 0.3.0
Variant: Current
{variant:3}{tags:speed}(5-15)% increased Movement Speed
{tags:defences,energy_shield}(40-60)% increased Energy Shield
{variant:1}{tags:resource,life}+25 to maximum Life
{variant:2,3}{tags:resource,life}+(20-40) to maximum Life
{variant:1}{tags:resource,mana}+25 to maximum Mana
{variant:2}{tags:resource,mana}+(20-40) to maximum Mana
{variant:1,2}20% reduced Reservation Efficiency of Skills which create Undead Minions
{variant:3}(20-30)% increased Reservation Efficiency of Skills which create Undead Minions
]],[[
Luminous Pace
Straw Sandals
Variant: Pre 0.1.1
Variant: Current
{tags:speed}10% increased Movement Speed
{variant:2}{tags:defences,energy_shield}+(20-30) to maximum Energy Shield
{tags:attribute}+(5-10) to Intelligence
{tags:defences,energy_shield}(20-30)% reduced Energy Shield Recharge Rate
{tags:defences,energy_shield}100% faster start of Energy Shield Recharge
]],[[
Wanderlust
Wrapped Sandals
{tags:speed}20% increased Movement Speed
{tags:defences,energy_shield}+(10-20) to maximum Energy Shield
{tags:attribute}+5 to Dexterity
Your speed is unaffected by Slows
]],[[
Windscream
Feathered Sandals
Variant: Pre 0.1.1
Variant: Current
{variant:1}{tags:speed}(10-15)% increased Movement Speed
{variant:2}{tags:speed}(15-20)% increased Movement Speed
{tags:defences,energy_shield}(50-100)% increased Energy Shield
{tags:attribute}+(10-20) to Intelligence
{variant:2}{tags:caster_speed,caster,speed,curse}Curse Skills have (10-20)% increased Cast Speed
Curses have no Activation Delay
]],[[
Wondertrap
Silk Slippers
Variant: Pre 0.1.1
Variant: Current
{variant:1}{tags:speed}(5-15)% increased Movement Speed
{variant:2}{tags:speed}(10-20)% increased Movement Speed
{variant:2}{tags:defences,energy_shield}+(30-50) to maximum Energy Shield
{variant:1}{tags:attribute}+(5-15) to Strength
{variant:2}{tags:attribute}+(10-20) to Strength
{variant:1}{tags:attribute}+(5-15) to Dexterity
{variant:2}{tags:attribute}+(10-20) to Dexterity
{variant:1}{tags:attribute}+(5-15) to Intelligence
{variant:2}{tags:attribute}+(10-20) to Intelligence
50% increased Rarity of Items found when on Low Life
]],
-- Boots: Armour/Evasion
[[
Darkray Vectors
Braced Sabatons
{tags:defences,armour,evasion}(50-100)% increased Armour and Evasion
{tags:elemental_resistance,lightning_resistance,elemental,lightning,resistance}+(20-30)% to Lightning Resistance
25% reduced Light Radius
{tags:speed}5% increased Movement Speed per Frenzy Charge
{tags:frenzy_charge}+1 to Maximum Frenzy Charges
]],[[
The Knight-errant
Mail Sabatons
Variant: Pre 0.1.1
Variant: Current
{tags:speed}10% increased Movement Speed
{tags:defences,armour,evasion}(30-50)% increased Armour and Evasion
+(30-50) to Stun Threshold
{variant:2}+(30-50) to Ailment Threshold
{tags:defences,armour,evasion}Iron Reflexes
]],[[
Obern's Bastion
Stacked Sabatons
{tags:defences,armour,evasion}(150-200)% increased Armour and Evasion
{tags:flat_life_regen,resource,life}(20-25) Life Regeneration per second
200% increased Stun Recovery
{tags:elemental,cold,ailment}(30-50)% reduced Chill Duration on you
{tags:elemental,cold,ailment}(30-50)% reduced Freeze Duration on you
{tags:elemental,lightning,ailment}(30-50)% reduced Shock duration on you
]],[[
Shankgonne
Covered Sabatons
League: Rise of the Abyssal
Implicits: 1
Grants Skill: Level (1-20) Black Powder Blitz
{tags:defences,armour,evasion}(80-100)% increased Armour and Evasion
{tags:drop}(10-20)% increased Rarity of Items found
{tags:elemental_resistance,fire_resistance,elemental,fire,resistance}+(15-25)% to Fire Resistance
{tags:defences,armour}Gain Deflection Rating equal to 20% of Armour
+(200-300) to Stun Threshold
You cannot Sprint
]],
-- Boots: Armour/Energy Shield
[[
Decree of Flight
Ancient Leggings
League: Runes of Aldur
{tags:speed}30% increased Movement Speed
{tags:defences,armour,energy_shield}(150-200)% increased Armour and Energy Shield
(20-30)% faster Dodge Roll
Gain Guard equal to (10-20)% of missing Energy Shield for 4 seconds when you Dodge Roll
Maximum amount of Guard is based on maximum Energy Shield instead
Divine Flight
]],[[
Wake of Destruction
Secured Leggings
Variant: Pre 0.1.1
Variant: Current
{variant:2}{tags:speed}10% increased Movement Speed
{tags:defences,armour,energy_shield}(30-60)% increased Armour and Energy Shield
{tags:elemental_damage,damage,elemental,lightning,attack}Adds 1 to (30-50) Lightning damage to Attacks
{tags:elemental,lightning,ailment}Drop Shocked Ground while moving, lasting 8 seconds
]],
-- Boots: Evasion/Energy Shield
[[
Beetlebite
Velour Shoes
Source: Drops from unique{The King in the Mists} in normal{Crux of Nothingness}
{tags:speed}(15-20)% increased Movement Speed
{tags:defences,evasion,energy_shield}(60-120)% increased Evasion and Energy Shield
Aggravate Bleeding on Enemies when they Enter your Presence
{tags:damage}100% increased Thorns damage
]],[[
Ghostmarch
Threaded Shoes
Variant: Pre 0.4.0.
Variant: Current
{variant:2}{tags:speed}15% increased Movement Speed
{tags:defences,evasion,energy_shield}(100-150)% increased Evasion and Energy Shield
{tags:resource,mana}+(30-50) to maximum Mana
{tags:chaos_resistance,chaos,resistance}+(17-23)% to Chaos Resistance
Dodge Roll passes through Enemies
]],[[
Powertread
Hunting Shoes
Variant: Pre 0.1.1
Variant: Pre 0.4.0
Variant: Current
{variant:1,2}{tags:speed}(10-15)% increased Movement Speed
{variant:3}{tags:speed}(15-20)% increased Movement Speed
{tags:defences,evasion,energy_shield}(60-80)% increased Evasion and Energy Shield
{tags:attribute}+(10-20) to Intelligence
{tags:power_charge}+1 to Maximum Power Charges
{variant:1}{tags:damage,critical}8% increased Critical Damage Bonus per Power Charge
{variant:2,3}{tags:damage,critical}12% increased Critical Damage Bonus per Power Charge
]],
-- Boots: Armour/Evasion/Energy Shield
[[
Ab Aeterno
Grand Cuisses
Source: Drops from unique{Arbiter of Ash} in normal{The Burning Monolith}
Variant: Pre 0.4.0
Variant: Pre 0.5.0
Variant: Current
{tags:speed}30% increased Movement Speed
{variant:1}{tags:defences,armour,evasion,energy_shield}(60-80)% increased Armour, Evasion and Energy Shield
{variant:2}{tags:defences,armour,evasion,energy_shield}(100-150)% increased Armour, Evasion and Energy Shield
{variant:3}{tags:defences,armour,evasion,energy_shield}(200-250)% increased Armour, Evasion and Energy Shield
Dodge Roll avoids all Hits
{variant:3}Gain Overencumbrance for 4 seconds when you Dodge Roll
{variant:3}Your speed is unaffected by Slows while Sprinting
{variant:1,2}{tags:speed}10% less Movement and Skill Speed per Dodge Roll in the past 20 seconds
]],
}
