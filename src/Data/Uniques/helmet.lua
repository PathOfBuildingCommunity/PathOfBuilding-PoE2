-- Item data (c) Grinding Gear Games

return {
-- Helmet: Armour
[[
Abyssus
Goliath Greathelm
League: Conquerors of Wraeclast
{tags:defences,armour}(200-300)% increased Armour
{tags:critical}(30-40)% increased Critical Hit Chance
{tags:attribute}+(10-20) to all Attributes
{tags:physical_damage,damage,physical}Every Rage also grants 1 to 3 Added Physical Damage to Melee Attacks
{tags:physical}Every Rage also grants 1% increased physical Damage Taken
{tags:resource,life}Every Rage also grants 1 Life gained per enemy killed
Extra gore
]],[[
Black Sun Crest
Wrapped Greathelm
{tags:defences,armour}(50-80)% increased Armour
{tags:attribute}(5-15)% increased Strength
{tags:attribute}(5-15)% increased Dexterity
{tags:attribute}(5-15)% increased Intelligence
20% reduced Light Radius
]],[[
Blood Price
Fierce Greathelm
Version: Pre 1.0.0
Version: Current
League: Dawn of the Hunt
{version:1}{tags:defences,armour}(80-120)% increased Armour
{version:2}{tags:defences,armour}(80-100)% increased Armour
{version:2}{tags:resource,life}+(180-220) to maximum Life
{version:1}{tags:flat_life_regen,resource,life}(10-15) Life Regeneration per second
{version:1}+(100-150) to Stun Threshold
{version:1}{tags:aura}(30-60)% increased Presence Area of Effect
{version:2}{tags:resource,life,damage}Attacks gain added Physical damage equal to (15-20)% of their Life Cost
Enemies in your Presence have at least 10% of Life Reserved
{version:2}{tags:resource,life,mana}Blood Magic
{version:2}Extra blood
]],[[
Corona of the Red Sun
Warrior Greathelm
Version: Pre 0.1.1
Version: Pre 1.0.0
Version: Current
{version:3}{tags:defences,armour}(40-60)% increased Armour
{version:1,2}{tags:attack}+(100-150) to Accuracy Rating
{tags:resource,life}+(60-80) to maximum Life
{version:2,3}{tags:elemental_resistance,fire_resistance,elemental,fire,resistance}+(20-25)% to Fire Resistance
25% increased Light Radius
{version:3}{tags:resource,life}Leech (5-15)% of Physical Attack Damage as Life against Ignited Enemies
{version:3}{tags:elemental,fire}Life Leech recovers based on your Fire damage as well as Physical damage
Leeching Life from your Hits causes Allies in your Presence to
also Leech the same amount of Life
]],[[
Deidbell
Elite Greathelm
Variant: Pre 0.1.1
Variant: Current
{tags:defences,armour}(60-100)% increased Armour
{variant:2}{tags:attribute}+(10-20) to Strength
{tags:speed}(20-30)% increased Warcry Speed
Warcries Explode Corpses dealing 10% of their Life as Physical Damage
Warcry Skills have (20-30)% increased Area of Effect
]],[[
Ezomyte Peak
Soldier Greathelm
Version: Pre 0.1.1
Version: Pre 1.0.0
Version: Current
{tags:defences,armour}(50-100)% increased Armour
{version:1}{tags:resource,life}+(30-50) to maximum Life
{version:2,3}{tags:resource,life}+(50-80) to maximum Life
{version:2,3}{tags:flat_life_regen,resource,life}(3-6) Life Regeneration per second
{version:3}+(100-160) to Stun Threshold
{version:1,2}(10-20)% increased Area of Effect
{version:3}(15-25)% increased Area of Effect
{version:1,2}{tags:defences,evasion}Unwavering Stance
{version:3}Unwavering Stance
]],[[
Horns of Brynden
Rusted Greathelm
Variant: Pre 0.1.1
Variant: Current
{variant:2}{tags:defences,armour}+20 to Armour
{tags:drop}(5-15)% increased Rarity of Items found
{tags:attribute}+(20-30) to Strength
{tags:attack}Gain 1 Rage on Melee Hit
Every Rage also grants 1% increased Armour
]],[[
Thrillsteel
Spired Greathelm
Onslaught
]],[[
Wings of Caelyn
Rusted Greathelm
Variant: Pre 0.1.1
Variant: Current
{variant:2}{tags:defences,armour}+20 to Armour
{tags:drop}(5-15)% increased Rarity of Items found
{tags:attribute}+(20-30) to Dexterity
{tags:attack}Gain 1 Rage on Melee Hit
Every Rage also grants 1% increased Stun Threshold
]],
-- Helmet: Evasion
[[
Alpha's Howl
Plumed Cap
Version: Pre 1.0.0
Version: Current
Implicits: 1
{version:2}Grants Skill: Level (1-20) Werewolf Pack
{tags:defences,evasion}(80-100)% increased Evasion Rating
{version:1}+100 to Spirit
{version:2}+60 to Spirit
{tags:cold_resistance,elemental_resistance,elemental,cold,resistance}+(50-75)% to Cold Resistance
Presence Radius is doubled
{version:2}Packleader
]],[[
The Black Insignia
Corsair Cap
Version: Pre 1.0.0
Version: Current
League: Dawn of the Hunt
{tags:defences,evasion}(70-100)% increased Evasion Rating
{tags:drop}(10-20)% increased Rarity of Items found
{tags:elemental_resistance,lightning_resistance,elemental,lightning,resistance}+(15-25)% to Lightning Resistance
Gain Tailwind on Critical Hit, no more than once per second
{version:1}Lose all Tailwind when Hit
]],[[
Constricting Command
Viper Cap
League: Dawn of the Hunt
Variant: Pre 0.3.0
Variant: Current
{tags:resource,life}+(80-120) to maximum Life
{tags:attribute}+(10-15) to all Attributes
{tags:flat_life_regen,resource,life}(8-12) Life Regeneration per second
{variant:1}Pin Enemies which are Primed for Pinning
{variant:2}Require (2-4) fewer enemies to be Surrounded
]],[[
Elevore
Hunter Hood
Version: Pre 0.1.1
Version: Pre 0.5.0
Version: Pre 1.0.0
Version: Current
{tags:defences,evasion}(50-80)% increased Evasion Rating
{version:4}{tags:charm,resource,life}+(30-50) to maximum Life per Charm
{version:1}{tags:attribute}+(10-20) to Dexterity
{version:2,3,4}{tags:attribute}+(20-30) to Dexterity
{version:2}{tags:charm}+1 Charm Slot
{version:3}{tags:charm}+(1-2) Charm Slot
{version:4}{tags:charm,defences}Use a Random Charm when you Deflect a Hit
{version:4}{tags:charm}Charms use no Charges
{version:1,2}{tags:charm}Charms gain 0.5 charges per Second
{version:3}{tags:charm}Charms gain 1 charge per Second
]],[[
Goldrim
Felt Cap
{tags:defences,evasion}+(30-50) to Evasion Rating
{tags:drop}10% increased Rarity of Items found
{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+(25-35)% to all Elemental Resistances
]],[[
Heatshiver
Velvet Cap
League: Dawn of the Hunt
{tags:defences,evasion}(50-70)% increased Evasion Rating
Gain 1% of Cold damage as Extra Fire damage per 1% Chill Magnitude on enemy
{tags:resource,mana}+(60-100) to maximum Mana
{tags:elemental_resistance,fire_resistance,elemental,fire,resistance}+(20-30)% to Fire Resistance
{tags:cold_resistance,elemental_resistance,elemental,cold,resistance}+(20-30)% to Cold Resistance
]],[[
Innsmouth
Shabby Hood
Variant: Pre 0.1.1
Variant: Current
{variant:2}{tags:defences,evasion}+(20-30) to Evasion Rating
{tags:resource,mana}25% reduced maximum Mana
{tags:cold_resistance,elemental_resistance,elemental,cold,resistance}+(10-20)% to Cold Resistance
{tags:chaos_resistance,chaos,resistance}+(13-19)% to Chaos Resistance
{tags:resource,mana}100% increased Mana Regeneration Rate
]],[[
Myris Uxor
Covert Hood
Version: Pre 1.0.0
Version: Current
{tags:defences,evasion}(40-60)% increased Evasion Rating
{tags:attack}+(100-150) to Accuracy Rating
{tags:resource,mana}+(40-60) to maximum Mana
{version:1}100% increased Culling Strike Threshold
{version:2}You have Executioner
]],[[
Radiant Grief
Lace Hood
Version: Pre 0.5.0
Version: Pre 1.0.0
Version: Current
Implicits: 1
{version:3}Grants Skill: Level (1-20) Radiance
{tags:defences,evasion}(80-100)% increased Evasion Rating
{version:3}{tags:resource,life}+(30-50) to maximum Life
{version:1,2}{tags:elemental_resistance,fire_resistance,elemental,fire,resistance}+(15-25)% to Fire Resistance
{version:3}{tags:elemental_resistance,fire_resistance,elemental,fire,resistance}+(25-35)% to Fire Resistance
30% increased Light Radius
{version:3}Increases and Reductions to Light Radius also
{version:3}apply to Ignite Magnitude
{version:1}Enemies in your Presence are Ignited as though dealt 100 Base Fire Damage
{version:2}Enemies in your Presence are Ignited as though dealt 200 Base Fire Damage
]],[[
Starkonja's Head
Leatherbound Hood
League: Dawn of the Hunt
{tags:defences,evasion}(100-200)% increased Evasion Rating
{tags:critical}(15-25)% increased Critical Hit Chance
{tags:attribute}+(30-40) to Dexterity
{tags:defences,evasion}150% increased Global Evasion Rating when on Low Life
15% of Damage from Hits is taken from your Damageable Companion's Life before you
]],
-- Helmet: Energy Shield
[[
Atziri's Disdain
Gold Circlet
Variant: 0.2.0
Variant: Current
{variant:1}{tags:resource,mana}+(40-60) to maximum Mana
{variant:2}{tags:resource,mana}+(60-100) to maximum Mana
{variant:1}{tags:drop}(10-20)% increased Rarity of Items found
{variant:2}{tags:drop}(10-20)% increased Rarity of Items found
{variant:1}{tags:defences,energy_shield}Gain (25-30)% of maximum Life as Extra maximum Energy Shield
{variant:2}{tags:defences,energy_shield}Gain (10-15)% of maximum Life as Extra maximum Energy Shield
{variant:1}(20-25)% of Damage taken bypasses Energy Shield
{variant:2}10% of Damage taken bypasses Energy Shield
]],[[
Crown of Eyes
Vermeil Circlet
League: Dawn of the Hunt
{tags:defences,energy_shield}(100-140)% increased Energy Shield
{tags:attack}+(150-200) to Accuracy Rating
{tags:attribute}+(10-15) to all Attributes
{tags:elemental_resistance,fire_resistance,elemental,fire,resistance}-10% to Fire Resistance
{tags:damage,attack}Increases and Reductions to Spell damage also apply to Attacks
]],[[
Crown of Thorns
Twig Circlet
{tags:defences,energy_shield}+(100-150) to maximum Energy Shield
Lose 5 Life when you use a Skill
{tags:physical_damage,damage,physical}(3-5) to (6-10) Physical Thorns damage
{tags:caster_damage,damage,caster}Pain Attunement
]],[[
The Devouring Diadem
Wicker Tiara
Variant: Pre 0.1.1
Variant: Current
{tags:defences,energy_shield}(60-100)% increased Energy Shield
{variant:2}{tags:resource,life}+(40-60) to maximum Life
{tags:attribute}+(10-20) to Intelligence
{tags:chaos_resistance,chaos,resistance}+(13-19)% to Chaos Resistance
Every 3 seconds, Consume a nearby Corpse to Recover 20% of maximum Life
]],[[
Forbidden Gaze
Chain Tiara
Source: No longer obtainable
Variant: Pre 0.1.1
Variant: Current
{tags:defences,energy_shield}(60-100)% increased Energy Shield
{tags:cold_resistance,elemental_resistance,elemental,cold,resistance}+(3-5)% to Maximum Cold Resistance
{variant:1}{tags:cold_resistance,elemental_resistance,elemental,cold,resistance}+(25-35)% to Cold Resistance
{variant:2}{tags:cold_resistance,elemental_resistance,elemental,cold,resistance}+(30-50)% to Cold Resistance
25% reduced Light Radius
]],[[
Indigon
Magus Tiara
League: Dawn of the Hunt
Version: Pre 0.4.0
Version: Current
{version:1}{tags:defences,energy_shield}(60-100)% increased Energy Shield
{version:2}{tags:defences,energy_shield}(100-140)% increased Energy Shield
{tags:resource,mana}+(80-120) to maximum Mana
{version:1}{tags:resource,mana}(35-50)% increased Cost of Skills for each 200 total Mana Spent Recently
{version:2}{tags:resource,mana}(5-10)% increased Cost of Skills for each 200 total Mana Spent Recently
{version:1}{tags:caster_damage,damage,caster}(35-50)% increased Spell damage for each 200 total Mana you have Spent Recently
{version:2}{tags:caster_damage,damage,caster}(10-15)% increased Spell damage for each 200 total Mana you have Spent Recently
Mana Recovery other than Regeneration cannot Recover Mana
]],[[
Mask of the Stitched Demon
Feathered Tiara
{tags:defences,energy_shield}(120-160)% increased Energy Shield
{tags:chaos_resistance,chaos,resistance}+(17-23)% to Chaos Resistance
{tags:defences,unmutatable,energy_shield}Cannot have Energy Shield
Regenerate 0.05 Life per second per Maximum Energy Shield
]],[[
Sandstorm Visage
Chain Tiara
Source: Drops from unique{Zarokh, the Temporal}
Variant: Pre 0.2.0
Variant: Pre 0.4.0
Variant: Current
Requires Level 52
{tags:defences,energy_shield}+(80-120) to maximum Energy Shield
{tags:attribute}+(20-30) to Dexterity
Enemies in your Presence are Blinded
{variant:1}Every second, inflicts Critical Weakness on enemies in your Presence for 1 second
{variant:2}Every second, inflicts Critical Weakness on enemies in your Presence for 15 seconds
{variant:3}Every second, inflicts Critical Weakness on enemies in your Presence for (15-20) seconds
]],[[
Scold's Bridle
Jade Tiara
League: Dawn of the Hunt
{tags:defences,energy_shield}+(75-150) to maximum Energy Shield
{tags:caster_damage,damage,caster}(60-100)% increased Spell Damage
{tags:resource,mana}+(80-100) to maximum Mana
{tags:caster_speed,caster,speed}15% reduced Cast Speed
{tags:physical_damage,damage,physical}Take (25-100)% of Mana Costs you pay for Skills as Physical Damage
]],[[
Visage of Ayah
Beaded Circlet
Variant: Pre 0.1.1
Variant: Current
{tags:defences,energy_shield}(50-80)% increased Energy Shield
{tags:drop}(10-15)% increased Rarity of Items found
{tags:critical}(20-30)% increased Critical Hit Chance
{variant:2}{tags:elemental_resistance,lightning_resistance,elemental,lightning,resistance}+(10-20)% to Lightning Resistance
{tags:defences,energy_shield}Eldritch Battery
]],
-- Helmet: Armour/Evasion
[[
Assailum
Closed Helm
Source: Drops from unique{Kosis, The Revelation}
Variant: Pre 0.4.0
Variant: Current
{variant:1}{tags:defences,armour,evasion}(50-100)% increased Armour and Evasion
{variant:2}{tags:defences,armour,evasion}(200-300)% increased Armour and Evasion
{tags:attack}+(200-400) to Accuracy Rating
{tags:critical}(30-50)% increased Critical Hit Chance
Skills have a (100-150)% longer Perfect Timing window
]],[[
The Bringer of Rain
Decorated Helm
League: Dawn of the Hunt
Variant: Pre 0.2.1
Variant: Pre 0.4.0
Variant: Current
{tags:defences,armour,evasion}(600-800)% increased Armour and Evasion
{tags:attack}+(200-300) to Accuracy Rating
{variant:2,3}{tags:critical}100% increased Critical Hit Chance
{tags:flat_life_regen,resource,life}(30-60) Life Regeneration per second
Can't use Body Armour
You can wield Two-Handed Axes, Maces and Swords in one hand
{variant:3}This item gains bonuses from Socketed Items as though it was a Body Armour
{variant:3}Has 4 Augment Sockets
]],[[
Decree of Acuity
Ancient Visor
League: Runes of Aldur
{tags:defences,armour,evasion}(150-250)% increased Armour and Evasion
{tags:attribute}+(25-35) to Dexterity
{tags:defences,armour,evasion}Gain (15-30)% of Evasion Rating as extra Armour
You are Blind
The Effect of Blind on you is reversed
]],[[
Erian's Cobble
Guarded Helm
Variant: Pre 0.1.1
Variant: Current
{variant:1}{tags:defences,armour}+(0-20) to Armour
{variant:2}{tags:defences,armour}+(0-40) to Armour
{variant:1}{tags:defences,evasion}+(0-15) to Evasion Rating
{variant:2}{tags:defences,evasion}+(0-30) to Evasion Rating
{variant:1}{tags:defences,energy_shield}+(0-10) to maximum Energy Shield
{variant:2}{tags:defences,energy_shield}+(0-20) to maximum Energy Shield
{variant:1}{tags:attack}+(0-30) to Accuracy Rating
{variant:2}{tags:attack}+(0-60) to Accuracy Rating
{variant:1}{tags:resource,life}+(0-15) to maximum Life
{variant:2}{tags:resource,life}+(0-30) to maximum Life
{variant:1}{tags:resource,mana}+(0-10) to maximum Mana
{variant:2}{tags:resource,mana}+(0-20) to maximum Mana
{variant:1}{tags:drop}(0-10)% increased Rarity of Items found
{variant:2}{tags:drop}(0-20)% increased Rarity of Items found
{variant:1}{tags:critical}(0-15)% increased Critical Hit Chance
{variant:2}{tags:critical}(0-30)% increased Critical Hit Chance
{variant:1}{tags:attribute}+(0-5) to Strength
{variant:2}{tags:attribute}+(0-10) to Strength
{variant:1}{tags:attribute}+(0-5) to Dexterity
{variant:2}{tags:attribute}+(0-10) to Dexterity
{variant:1}{tags:attribute}+(0-5) to Intelligence
{variant:2}{tags:attribute}+(0-10) to Intelligence
{variant:1}{tags:elemental_resistance,fire_resistance,elemental,fire,resistance}+(0-5)% to Fire Resistance
{variant:2}{tags:elemental_resistance,fire_resistance,elemental,fire,resistance}+(0-10)% to Fire Resistance
{variant:1}{tags:cold_resistance,elemental_resistance,elemental,cold,resistance}+(0-5)% to Cold Resistance
{variant:2}{tags:cold_resistance,elemental_resistance,elemental,cold,resistance}+(0-10)% to Cold Resistance
{variant:1}{tags:elemental_resistance,lightning_resistance,elemental,lightning,resistance}+(0-5)% to Lightning Resistance
{variant:2}{tags:elemental_resistance,lightning_resistance,elemental,lightning,resistance}+(0-10)% to Lightning Resistance
{variant:1}{tags:flat_life_regen,resource,life}(0-3) Life Regeneration per second
{variant:2}{tags:flat_life_regen,resource,life}(0-6) Life Regeneration per second
]],[[
Greymake
Brimmed Helm
Variant: Pre 0.4.0
Variant: Current
{tags:attribute}+(30-50) to Strength
{tags:attribute}+(30-50) to Dexterity
{tags:attribute}+(30-50) to Intelligence
-1 to all Attributes per Level
{variant:2}Has 4 Augment Sockets
]],[[
Ironride
Visored Helm
Variant: Pre 0.1.1
Variant: Current
{tags:defences,armour,evasion}(60-80)% increased Armour and Evasion
{variant:2}{tags:resource,life}+(30-50) to maximum Life
{tags:resource,mana}+(30-50) to maximum Mana
{tags:elemental_resistance,lightning_resistance,elemental,lightning,resistance}+(10-15)% to Lightning Resistance
You have no Accuracy Penalty at Distance
]],[[
The Honoured Dead
Closed Helm
League: Conquerors of Wraeclast
{tags:speed}10% increased Movement Speed
{tags:defences,armour,evasion}(100-150)% increased Armour and Evasion
{tags:resource,life}+(115-155) to maximum Life
{tags:chaos_resistance,chaos,resistance}+(11-17)% to Chaos Resistance
{tags:attack}Targets you Fully Armour Break count as on Full Life
{tags:attack}Critical Hits Break (500-750) Armour
]],[[
The Smiling Knight
Cowled Helm
Variant: Pre 0.1.1
Variant: Current
{variant:1}{tags:defences,armour,evasion}(30-50)% increased Armour and Evasion
{variant:2}{tags:defences,armour,evasion}(150-200)% increased Armour and Evasion
{tags:attack}+(50-100) to Accuracy Rating
{tags:critical}(15-25)% increased Critical Hit Chance
Aggravate Bleeding on targets you Critically Hit with Attacks
]],[[
The Vile Knight
Shielded Helm
{tags:defences,armour,evasion}(60-100)% increased Armour and Evasion
{tags:attack}+(75-125) to Accuracy Rating
{tags:flat_life_regen,resource,life}(10-15) Life Regeneration per second
Deal 4% increased Damage with Hits to Rare or Unique Enemies for each second they've ever been in your Presence, up to a maximum of 200%
]],
-- Helmet: Armour/Energy Shield
[[
Bronzebeard
Horned Crown
Variant: Pre 0.1.1
Variant: Current
{tags:speed}10% reduced Movement Speed
{tags:defences,armour,energy_shield}(50-100)% increased Armour and Energy Shield
{variant:1}{tags:resource,life}+(40-60) to maximum Life
{variant:2}{tags:resource,life}+100 to maximum Life
{tags:elemental,cold,ailment}(35-50)% reduced Effect of Chill on you
{tags:elemental,fire,ailment}(35-50)% reduced Magnitude of Ignite on you
{tags:elemental,lightning,ailment}(35-50)% reduced effect of Shock on you
]],[[
Cornathaum
Heavy Crown
{tags:drop}(10-20)% increased Rarity of Items found
{tags:attribute}+(40-50) to Intelligence
30% increased Light Radius
5% increased Experience gain
]],[[
Crown of the Pale King
Cultist Crown
Variant: Pre 0.1.1
Variant: Current
{tags:defences,armour,energy_shield}(50-100)% increased Armour and Energy Shield
{tags:resource,life}+(40-80) to maximum Life
{tags:drop}10% increased Rarity of Items found
{variant:2}{tags:physical_damage,damage,physical}(10-15) to (20-25) Physical Thorns damage
Thorns can Retaliate against all Hits
]],[[
Crown of the Victor
Iron Crown
Variant: Pre 0.2.0
Variant: Current
{variant:1}{tags:drop}(10-20)% increased Rarity of Items found
{variant:2}{tags:drop}(10-15)% increased Rarity of Items found
{tags:gem}+1 to Level of all Skills
{tags:resource,life}Gain 10 Life per enemy killed
{tags:resource,mana}Gain 10 Mana per enemy killed
]],[[
The Deepest Tower
Spiritbone Crown
Source: No longer obtainable
League: Dawn of the Hunt
{tags:defences,armour,energy_shield}(70-130)% increased Armour and Energy Shield
{tags:resource,life}+(70-100) to maximum Life
{tags:chaos_resistance,chaos,resistance}+(17-23)% to Chaos Resistance
{tags:aura}50% reduced Presence Area of Effect
10% reduced Light Radius
{tags:aura}Enemies in your Presence count as being on Low Life
]],[[
Keeper of the Arc
Spiritbone Crown
LevelReq: 62
Source: Drops from unique{Olroth, Origin of the Fall}
Version: Pre 0.4.0
Version: Pre 0.5.0
Version: Pre 1.0.0
Version: Current
Requires Level 62
{version:1}{tags:defences,armour,energy_shield}(100-150)% increased Armour and Energy Shield
{version:2}{tags:defences,armour,energy_shield}(150-250)% increased Armour and Energy Shield
{version:3,4}{tags:defences,armour,energy_shield}(240-340)% increased Armour and Energy Shield
{tags:flat_life_regen,resource,life}(15-25) Life Regeneration per second
{tags:resource,mana}(15-25)% increased Mana Regeneration Rate
{version:4}Runic Influx
{version:1}Alternating every 5 seconds:
{version:1}Take 30% less Damage from Hits
{version:1}Take 30% less Damage over time
{version:2,3}Alternating every 5 seconds:
{version:2,3}Take 40% less Damage from Hits
{version:2,3}Take 40% less Damage over time
]],[[
The Hallowed Monarch
Lavish Crown
League: Conquerors of Wraeclast
Implicits: 1
Grants Skill: Level (1-20) Holyflame Link
{tags:defences,armour,energy_shield}(150-200)% increased Armour and Energy Shield
{tags:attribute}+(10-15) to all Attributes
{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+(10-15)% to all Elemental Resistances
50% increased Light Radius
On Killing a Rare monster, a random Linked Minion gains its Modifiers for 60 seconds
]],[[
Vestige of Darkness
Tenebrous Crown
League: Runes of Aldur
{tags:defences,armour,energy_shield}(150-200)% increased Armour and Energy Shield
{tags:attribute}+(20-30) to Strength and Intelligence
{tags:physical,elemental,cold}Physical damage from Hits Contributes to Chill Magnitude and Freeze Buildup
{tags:ailment}Enemies in your Presence are Blinded
The Bodach haunts your Presence
]],[[
Veil of the Night
Martyr Crown
{tags:resource,life}50% increased maximum Life
{tags:attribute}+(10-20) to all Attributes
40% reduced Light Radius
{tags:elemental_resistance,elemental,resistance}You have no Elemental Resistances
]],
-- Helmet: Evasion/Energy Shield
[[
Atsak's Sight
Veiled Mask
Variant: Pre 0.1.1
Variant: Current
{variant:2}{tags:defences,evasion,energy_shield}(100-150)% increased Evasion and Energy Shield
{variant:1}{tags:critical}(20-40)% increased Critical Hit Chance
{variant:2}{tags:critical}(30-40)% increased Critical Hit Chance
{tags:attribute}+(10-20) to Dexterity
{tags:attribute}+(10-20) to Intelligence
{tags:poison,chaos,ailment}Ambushing Hits inflict Poison
]],[[
Fidelio
Shaded Mask
League: Conquerors of Wraeclast
Implicits: 1
Grants Skill: Level (1-20) Curtain Call
{tags:defences,evasion,energy_shield}(100-120)% increased Evasion and Energy Shield
{tags:attribute}+(10-20) to Dexterity and Intelligence
Chance to Deflect Hits is Lucky if Stealth has broken Recently
Surprise enemies in your Presence when you break Stealth
Trigger Curtain Call when your Marks Activate
]],[[
Glimpse of Chaos
Tribal Mask
Source: Drops from unique{Trialmaster} in normal{The Trial of Chaos}
Requires Level 52
Can be modified while Corrupted
{tags:resource,life}+(50-150) to maximum Life
{tags:resource,mana}+(50-150) to maximum Mana
{tags:elemental_resistance,fire_resistance,elemental,fire,resistance}+(-30-30)% to Fire Resistance
{tags:cold_resistance,elemental_resistance,elemental,cold,resistance}+(-30-30)% to Cold Resistance
{tags:elemental_resistance,lightning_resistance,elemental,lightning,resistance}+(-30-30)% to Lightning Resistance
{tags:chaos_resistance,chaos,resistance}Chaos Resistance is zero
]],[[
The Hollow Mask
Hewn Mask
Variant: Pre 0.1.1
Variant: Pre 0.5.0
Variant: Current
Implicits: 1
{variant:3}Grants Skill: Level (1-20) Wildwood's Gifts
{tags:resource,life}+(60-80) to maximum Life
{tags:physical}15% additional Physical Damage Reduction
{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}-10% to all Elemental Resistances
{variant:2,3}{tags:chaos_resistance,chaos,resistance}+13% to Chaos Resistance
{variant:3}Remnants you create affect Allies in your Presence as well as you when collected
{variant:3}(80-100)% increased Reservation Efficiency of Remnant Skills
]],[[
Leer Cast
Hooded Mask
Variant: Pre 0.1.1
Variant: Current
{tags:resource,life}+(30-50) to maximum Life
{tags:resource,mana}+(30-50) to maximum Mana
{tags:damage}Allies in your Presence deal 50% increased Damage
{variant:2}{tags:attribute}+(10-20) to Dexterity
{tags:damage}25% reduced Damage
]],[[
Mask of the Sanguimancer
Face Mask
{tags:defences,evasion,energy_shield}+(20-25) to Evasion Rating
{tags:defences,evasion,energy_shield}+(10-15) to maximum Energy Shield
{tags:caster_critical,caster,critical}(20-40)% increased Critical Hit Chance for Spells
{tags:attribute}+(10-20) to Strength
{tags:attribute}+(10-20) to Intelligence
{tags:resource,life,mana}Blood Magic
]],[[
Mind of the Council
Death Mask
League: Dawn of the Hunt
Version: Pre 0.4.0
Version: Current
{version:1}{tags:defences,evasion,energy_shield}(60-90)% increased Evasion and Energy Shield
{version:2}{tags:defences,evasion,energy_shield}(150-200)% increased Evasion and Energy Shield
{tags:resource,mana}+(60-90) to maximum Mana
{tags:elemental_resistance,lightning_resistance,elemental,lightning,resistance}+(20-30)% to Lightning Resistance
{tags:resource,mana,attack}Attacks cost an additional 6% of your maximum Mana
{tags:elemental,lightning,attack}Attacks have Added maximum Lightning Damage equal to (6-9)% of maximum Mana
]],[[
The Three Dragons
Solid Mask
{tags:defences,evasion,energy_shield}(40-60)% increased Evasion and Energy Shield
{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+(10-20)% to all Elemental Resistances
{tags:elemental,fire,lightning,ailment}Fire Damage from Hits Contributes to Shock Chance instead of Flammability and Ignite Magnitudes
{tags:elemental,fire,cold,ailment}Cold Damage from Hits Contributes to Flammability and Ignite Magnitudes instead of Chill Magnitude or Freeze Buildup
{tags:elemental,cold,lightning,ailment}Lightning Damage from Hits Contributes to Freeze Buildup instead of Shock Chance
]],[[
The Vertex
Tribal Mask
Variant: Pre 0.4.0
Variant: Equipment
Variant: Skill Gems
Has no Attribute Requirements
{tags:defences,evasion,energy_shield}(100-150)% increased Evasion and Energy Shield
{tags:critical}(20-30)% increased Critical Hit Chance
{tags:chaos_resistance,chaos,resistance}+(13-17)% to Chaos Resistance
{variant:2}Equipment has no Attribute Requirements
{variant:3}Skill Gems have no Attribute Requirements
{variant:1}Equipment and Skill Gems have 50% reduced Attribute Requirements
]],
-- Helmet: Armour/Evasion/Energy Shield
[[
Solus Ipse
Grand Visage
Source: Drops from unique{Arbiter of Ash} in normal{The Burning Monolith}
Version: Pre 0.4.0
Version: Current
{version:1}{tags:defences,armour,evasion,energy_shield}(100-150)% increased Armour, Evasion and Energy Shield
{version:2}{tags:defences,armour,evasion,energy_shield}(150-200)% increased Armour, Evasion and Energy Shield
{tags:resource,mana}+(60-100) to maximum Mana
25% increased Light Radius
Equipment and Skill Gems have 25% increased Attribute Requirements
{version:1}You can Socket an additional copy of each Lineage Support Gem, in different Skills
{version:2}You can Socket 2 additional copies of each Lineage Support Gem, in different Skills
]],
}
