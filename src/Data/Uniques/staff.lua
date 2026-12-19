-- Item data (c) Grinding Gear Games

return {
-- Weapon: Staff
[[
Atziri's Rule
Reflecting Staff
Source: Drops from unique{Atziri's Vault} in normal{Vaal Temple}
League: Fate of the Vaal
Implicits: 1
Grants Skill: Level (1-20) Mirror of Refraction
{tags:resource,life}(10-20)% increased maximum Life
{tags:gem}+(3-5) to Level of all Corrupted Spell Skill Gems
{tags:caster_speed,caster,speed}(10-20)% increased Cast Speed
{tags:attribute}+(20-30) to Intelligence
{tags:caster_damage,physical_damage,damage,physical,caster}Spells which cost Life Gain (80-120)% of Damage as Extra Physical Damage
]],[[
The Burden of Shadows
Chiming Staff
Source: Drops from unique{The King in the Mists} in normal{Crux of Nothingness}
Requires Level 56
Implicits: 1
Grants Skill: Level (1-20) Sigil of Power
Skills Gain 1% of Damage as Chaos Damage per 3 Life Cost
{tags:caster_speed,caster,speed}(20-30)% increased Cast Speed
{tags:resource,life}Skill Mana Costs Converted to Life Costs
]],[[
Dusk Vigil
Ashen Staff
Variant: Pre 0.4.0
Variant: Current
Implicits: 2
Grants Skill: Level (1-20) Firebolt
{tags:skill}Grants Skill: Level (1-20) Ember Fusillade
{variant:2}{tags:elemental_damage,damage,elemental,fire}Gain (30-50)% of Damage as Extra Fire Damage
{variant:1}{tags:caster_damage,damage,caster}(60-80)% increased Spell Damage
{variant:2}{tags:caster_damage,damage,caster}(80-120)% increased Spell Damage
{tags:resource,life}Gain (5-10) Life per enemy killed
{tags:resource,mana}25% increased Mana Regeneration Rate
{tags:skill}Trigger Ember Fusillade Skill on casting a Spell
]],[[
Earthbound
Voltaic Staff
Variant: Pre 0.4.0
Variant: Current
Implicits: 2
Grants Skill: Level (1-20) Lightning Bolt
{tags:skill}Grants Skill: Level (1-20) Spark
{variant:2}{tags:caster_damage,damage,caster}(80-120)% increased Spell Damage
{variant:1}{tags:elemental_damage,damage,elemental,lightning}(80-120)% increased Lightning Damage
{tags:caster_speed,caster,speed}(10-20)% increased Cast Speed
{tags:resource,mana}(20-30)% increased Mana Regeneration Rate
{variant:2}{tags:elemental,lightning,ailment}(20-40)% increased chance to Shock
{tags:skill}Trigger Spark Skill on killing a Shocked Enemy
]],[[
The Raven's Flock
Perching Staff
League: Runes of Aldur
Implicits: 1
Grants Skill: Level (1-20) Spiralling Conspiracy
{tags:caster_speed,caster,speed}(8-16)% increased Cast Speed
{tags:attribute}+(20-30) to Intelligence
{tags:minion_damage,damage,minion}Minions deal (80-120)% increased Damage
Minions have (10-20)% chance to inflict Gruelling Madness on Hit
(30-50)% increased Spirit Reservation Efficiency
]],[[
The Searing Touch
Pyrophyte Staff
Variant: Pre 0.4.0
Variant: Current
Implicits: 1
Grants Skill: Level (1-20) Solar Orb
{tags:elemental_damage,damage,elemental,fire}(80-120)% increased Fire Damage
{tags:caster_speed,caster,speed}(10-20)% increased Cast Speed
{tags:elemental,fire,ailment}100% increased Flammability Magnitude
{tags:elemental_damage,damage,elemental,fire,ailment}100% increased Ignite Magnitude
{variant:2}Ignites you inflict spread to other Enemies that
{variant:2}stay within 1.5 metres for 0.5 seconds
]],[[
Sire of Shards
Chiming Staff
League: Dawn of the Hunt
Implicits: 1
Grants Skill: Level (1-20) Sigil of Power
{tags:caster_damage,damage,caster}(80-120)% increased Spell Damage
{tags:caster_speed,caster,speed}(10-20)% increased Cast Speed
{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+(5-10)% to all Elemental Resistances
20% increased Light Radius
{tags:caster}Spells fire 4 additional Projectiles
{tags:caster}Spells fire Projectiles in a circle
]],[[
Taryn's Shiver
Gelid Staff
Variant: Pre 0.4.0
Variant: Current
Implicits: 1
Grants Skill: Level (1-20) Freezing Shards
{variant:2}{tags:caster_damage,damage,caster}(80-120)% increased Spell Damage
{variant:1}{tags:elemental_damage,damage,elemental,cold}(100-140)% increased Cold Damage
{tags:caster_speed,caster,speed}(10-20)% increased Cast Speed
{variant:1}{tags:elemental,cold,ailment}100% increased Freeze Buildup
{variant:2}{tags:elemental,cold,ailment}30% increased Freeze Buildup
{variant:1}{tags:damage}Enemies Frozen by you take 50% increased Damage
{variant:2}{tags:damage}Enemies Frozen by you take 100% increased Damage
]],[[
The Whispering Ice
Permafrost Staff
League: Dawn of the Hunt
Variant: Pre 0.4.0
Variant: Current
Implicits: 2
Grants Skill: Level (1-20) Heart of Ice
Grants Skill: Level (1-20) Icestorm
{variant:1}{tags:elemental,cold,caster,gem}+(2-4) to Level of all Cold Spell Skills
{variant:2}{tags:elemental,cold,caster,gem}+(5-7) to Level of all Cold Spell Skills
{tags:caster_speed,caster,speed}(10-20)% reduced Cast Speed
{variant:1}{tags:attribute}(5-15)% increased Intelligence
{variant:2}{tags:attribute}(5-10)% increased Intelligence
{variant:1}{tags:caster_damage,damage,caster}4% increased Spell Damage per 10 Intelligence
{variant:2}{tags:caster_damage,damage,caster}2% increased Spell Damage per 10 Intelligence
{variant:1}Inflict Elemental Exposure on Hit, lowering Total Elemental Resistances by (20-30)%
{variant:2}Inflict Elemental Exposure on Hit, lowering Total Elemental Resistances by (50-60)%
]],
-- Weapon: Warstaff
[[
The Blood Thorn
Wrapped Quarterstaff
Variant: Pre 0.1.1
Variant: Current
{variant:1}{tags:physical_damage,damage,physical,attack}Adds (3-5) to (9-11) Physical Damage
{variant:2}{tags:physical_damage,damage,physical,attack}Adds (8-12) to (16-18) Physical Damage
{tags:attribute}+(10-15) to Strength
{tags:bleed,physical,attack,ailment}Inflicts Bleeding on Hit
{tags:physical_damage,damage,physical}(4-5) to (8-10) Physical Thorns damage
]],[[
Collapsing Horizon
Aeonic Quarterstaff
Source: Drops from unique{Kosis, The Revelation}
Implicits: 1
{tags:caster,curse}You can apply an additional Curse
{tags:attack,critical}+(3-6)% to Critical Hit Chance
{tags:gem}+(2-4) to Level of all Elemental Skills
{tags:elemental_damage,damage,elemental,fire,cold,lightning}100% increased Elemental Damage
Trigger skills refund half of Energy spent
]],[[
Duality
Warding Quarterstaff
League: Runes of Aldur
Implicits: 1
{tags:runic_ward}+(30-50) to maximum Runic Ward
{tags:physical_damage,damage,physical,attack}(200-300)% increased Physical Damage
{tags:damage,attack,critical}+(20-30)% to Critical Damage Bonus
{tags:attack,speed}(12-22)% increased Attack Speed
Gain Finality for 0.5 seconds per Combo expended when using Skills
Gain (500-1000) Guard for 0.5 seconds per Combo expended when using Skills
]],[[
Matsya
Crescent Quarterstaff
Variant: Pre 0.1.1
Variant: Current
Implicits: 1
Freeze you inflict can be Consumed +1 times before being removed
{variant:2}{tags:elemental_damage,damage,elemental,cold,attack}Adds (6-9) to (10-15) Cold Damage
{variant:2}{tags:elemental_damage,damage,elemental,lightning,attack}Adds 1 to (19-29) Lightning Damage
{tags:attack,critical}+(3-5)% to Critical Hit Chance
{tags:attack,speed}(15-20)% increased Attack Speed
{tags:resource,mana}(25-40)% increased Mana Regeneration Rate
Skills reserve 50% less Spirit
]],[[
Nazir's Judgement
Steelpoint Quarterstaff
Variant: Pre 0.1.1
Variant: Pre 0.3.0
Variant: Current
{variant:1}{tags:physical_damage,damage,physical,attack}(80-120)% increased Physical Damage
{variant:2,3}{tags:physical_damage,damage,physical,attack}Adds (30-36) to (75-81) Physical Damage
{tags:attack}+(50-100) to Accuracy Rating
(10-20)% increased Stun Duration
Dazes on Hit
{variant:3}(35-50)% increased Melee Damage against Heavy Stunned enemies
]],[[
Pillar of the Caged God
Variant: Pre 0.2.0
Variant: Current
Long Quarterstaff
Implicits: 1
{tags:attack}16% increased Melee Strike Range with this weapon
{variant:1}{tags:physical_damage,damage,physical,attack}2% increased Area of Effect for Attacks per 10 Intelligence
{variant:2}{tags:physical_damage,damage,physical,attack}1% increased Area of Effect for Attacks per 10 Intelligence
{variant:1}{tags:attack,speed}2% increased Attack Speed per 10 Dexterity
{variant:2}{tags:attack,speed}1% increased Attack Speed per 10 Dexterity
10% increased Weapon Damage per 10 Strength
]],[[
The Sentry
Gothic Quarterstaff
Variant: Pre 0.1.1
Variant: Current
{variant:2}{tags:physical_damage,damage,physical,attack}No Physical Damage
{variant:1}{tags:elemental_damage,damage,elemental,fire,attack}Adds (8-12) to (16-20) Fire Damage
{variant:2}{tags:elemental_damage,damage,elemental,fire,attack}Adds (25-32) to (40-50) Fire Damage
{variant:2}{tags:attack}+(30-50) to Accuracy Rating
{tags:elemental_resistance,fire_resistance,elemental,fire,resistance}+(20-30)% to Fire Resistance
{tags:elemental,fire,ailment}100% increased Flammability Magnitude
30% increased Light Radius
]],[[
The Unborn Lich
Ravenous Staff
League: Rise of the Abyssal
Has Alt Variant: true
Has Alt Variant Two: true
Has Alt Variant Three: true
Crafted: true
Selected Variant: 7
Selected Alt Variant: 8
Selected Alt Variant Two: 9
Selected Alt Variant Three: 10
Variant: His Dark Horizon
Variant: His Foul Emergence
Variant: His Grave Command
Variant: His Scattering Calamity
Variant: His Vile Intrusion
Variant: His Winnowing Flame
Variant: Elemental Damage and Ailment Duration
Variant: Spirit and Spirit Reservation Efficiency
Variant: Chaos Damage and Curse
Variant: Spell Physical Damage and Bleed Chance
Variant: Chaos Damage and Explode
Variant: Unholy Might
Implicits: 7
Grants Skill: Level (1-20) Feast of Flesh
{variant:1}Grants Skill: Level (1-20) His Dark Horizon
{variant:2}Grants Skill: Level (1-20) His Foul Emergence
{variant:3}Grants Skill: Level (1-20) His Grave Command
{variant:4}Grants Skill: Level (1-20) His Scattering Calamity
{variant:5}Grants Skill: Level (1-20) His Vile Intrusion
{variant:6}Grants Skill: Level (1-20) His Winnowing Flame
(60-80)% increased Desecrated Modifier magnitudes
{variant:9}{tags:chaos_damage,unveiled_mod,kulemak_abyss_special_prefix,damage,chaos}{desecrated}(100-160)% increased Chaos Damage
{variant:11}{tags:chaos_damage,unveiled_mod,kulemak_abyss_special_prefix,damage,chaos}{desecrated}(100-160)% increased Chaos Damage
{variant:10}{tags:physical_damage,unveiled_mod,kulemak_abyss_special_prefix,damage,physical}{desecrated}(100-160)% increased Spell Physical Damage
{variant:8}{tags:unveiled_mod,kulemak_abyss_special_prefix}{desecrated}+(40-60) to Spirit
{variant:7}{tags:elemental_damage,unveiled_mod,kulemak_abyss_special_prefix,damage,elemental}{desecrated}(10-20)% increased Duration of Elemental Ailments on Enemies
{variant:7}{tags:elemental_damage,unveiled_mod,kulemak_abyss_special_prefix,damage,elemental}{desecrated}(100-160)% increased Elemental Damage
{variant:11}{tags:chaos_damage,unveiled_mod,kulemak_abyss_special_prefix,damage,chaos}{desecrated}Enemies you kill have a (5-10)% chance to explode, dealing a quarter of their maximum Life as Chaos damage
{variant:9}{tags:chaos_damage,unveiled_mod,kulemak_abyss_special_prefix,damage,chaos}{desecrated}Enemies you Curse have -(8-5)% to Chaos Resistance
{variant:8}{tags:unveiled_mod,kulemak_abyss_special_prefix}{desecrated}(6-10)% increased Spirit Reservation Efficiency
{variant:12}{tags:unveiled_mod,kulemak_abyss_special_prefix}{desecrated}(28-56)% increased Magnitude of Unholy Might buffs you grant
{variant:12}{tags:unveiled_mod,kulemak_abyss_special_prefix}{desecrated}You have Unholy Might
{variant:10}{tags:physical_damage,unveiled_mod,kulemak_abyss_special_prefix,damage,physical}{desecrated}(40-50)% increased Pin Buildup
]],
}
