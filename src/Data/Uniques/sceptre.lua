-- Item data (c) Grinding Gear Games

return {
-- Weapon: Sceptre
[[
The Dark Defiler
Rattling Sceptre
Variant: Pre 0.1.1
Variant: Current
Implicits: 1
Grants Skill: Level (1-20) Skeletal Warrior Minion
{variant:1}Gain 3% of Damage as Chaos Damage per Undead Minion
{variant:2}Gain 5% of Damage as Chaos Damage per Undead Minion
{tags:resource,mana}+(20-30) to maximum Mana
{tags:attribute}+(5-10) to Intelligence
{tags:resource,mana}(10-30)% increased Mana Regeneration Rate
]],[[
Font of Power
Omen Sceptre
Implicits: 1
Grants Skill: Level (1-20) Malice
(30-50)% increased Spirit
{tags:resource,mana}+(40-60) to maximum Mana
{tags:resource,mana}(20-30)% increased Mana Regeneration Rate
When a Party Member in your Presence Casts a Spell, you
Sacrifice 20% of Mana and they Leech that Mana
]],[[
Guiding Palm
Shrine Sceptre
Variant: Fire (Pre 0.2.1 )
Variant: Cold (Pre 0.2.1 )
Variant: Lightning (Pre 0.2.1 )
Variant: Fire
Variant: Cold
Variant: Lightning
Requires Level 65
Implicits: 3
{variant:1,4}Grants Skill: Level (1-20) Purity of Fire
{variant:2,5}Grants Skill: Level (1-20) Purity of Ice
{variant:3,6}Grants Skill: Level (1-20) Purity of Lightning
{variant:1}{tags:elemental_damage,damage,elemental,fire,attack}Allies in your Presence deal (4-6) to (7-10) added Attack Fire Damage
{variant:4}{tags:elemental_damage,damage,elemental,fire,attack}Allies in your Presence deal (15-23) to (28-35) added Attack Fire Damage
{variant:2}{tags:elemental_damage,damage,elemental,cold,attack}Allies in your Presence deal (3-5) to (6-8) added Attack Cold Damage
{variant:5}{tags:elemental_damage,damage,elemental,cold,attack}Allies in your Presence deal (15-23) to (28-35) added Attack Cold Damage
{variant:3}{tags:elemental_damage,damage,elemental,lightning,attack}Allies in your Presence deal 1 to (10-15) added Attack Lightning Damage
{variant:6}{tags:elemental_damage,damage,elemental,lightning,attack}Allies in your Presence deal 1 to (56-70) added Attack Lightning Damage
50% of your Base Life Regeneration is granted to Allies in your Presence
{tags:attribute}+(5-10) to all Attributes
25% increased Light Radius
]],[[
Guiding Palm of the Eye
Shrine Sceptre
League: Dawn of the Hunt
Requires Level 65
Implicits: 1
Grants Skill: Level (1-20) Purity of Ice
{tags:elemental_damage,damage,elemental,cold}Gain 25% of Damage as Extra Cold Damage
{tags:elemental_damage,damage,elemental,cold,attack}Allies in your Presence deal (15-23) to (28-35) added Attack Cold Damage
50% of your Base Life Regeneration is granted to Allies in your Presence
{tags:attribute}+(20-30) to Intelligence
25% increased Light Radius
Grants effect of Guided Freezing Shrine
]],[[
Guiding Palm of the Heart
Shrine Sceptre
League: Dawn of the Hunt
Requires Level 65
Implicits: 1
Grants Skill: Level (1-20) Purity of Fire
{tags:elemental_damage,damage,elemental,fire}Gain 25% of Damage as Extra Fire Damage
{tags:elemental_damage,damage,elemental,fire,attack}Allies in your Presence deal (15-23) to (28-35) added Attack Fire Damage
50% of your Base Life Regeneration is granted to Allies in your Presence
{tags:attribute}+(20-30) to Strength
25% increased Light Radius
Grants effect of Guided Meteoric Shrine
]],[[
Guiding Palm of the Mind
Shrine Sceptre
League: Dawn of the Hunt
Requires Level 65
Implicits: 1
Grants Skill: Level (1-20) Purity of Lightning
{tags:elemental_damage,damage,elemental,lightning}Gain 25% of Damage as Extra Lightning Damage
{tags:elemental_damage,damage,elemental,lightning,attack}Allies in your Presence deal 1 to (56-70) added Attack Lightning Damage
50% of your Base Life Regeneration is granted to Allies in your Presence
{tags:attribute}+(20-30) to Dexterity
25% increased Light Radius
Grants effect of Guided Tempest Shrine
]],[[
Palm of the Dreamer
Shrine Sceptre
League: Dawn of the Hunt
Requires Level 65
Implicits: 1
Grants Skill: Level (1-20) Impurity
{tags:chaos_damage,damage,chaos}Gain 27% of Damage as Extra Chaos Damage
{tags:chaos_damage,damage,chaos,attack}Allies in your Presence deal (13-17) to (25-37) added Attack Chaos Damage
{tags:attribute}+(7-13) to all Attributes
23% reduced Light Radius
(-13-13)% reduced Skill Effect Duration
Grants effect of Dreaming Gloom Shrine
]],[[
Sacred Flame
Shrine Sceptre
Source: Drops from unique{Arbiter of Ash} in normal{The Burning Monolith}
Requires Level 55
Implicits: 1
Grants Skill: Level (1-20) Purity of Fire
{tags:elemental_damage,damage,elemental,fire}Gain (40-60)% of Damage as Extra Fire Damage
{tags:resource,life,aura}Allies in your Presence Regenerate (2-3)% of their Maximum Life per second
{tags:elemental,fire,aura}Allies in your Presence Gain (20-30)% of Damage as Extra Fire Damage
{tags:elemental,aura}Enemies in your Presence Resist Elemental Damage based on their Lowest Resistance
]],[[
Sylvan's Effigy
Stoic Sceptre
League: Runes of Aldur
Requires Level 62
Implicits: 2
Grants Skill: Level (1-20) Discipline
Grants Skill: Level (1-20) Azmerian Wolf
(50-75)% increased Spirit
{tags:resource,life}Allies in your Presence Regenerate (50-100) Life per second
{tags:attribute}+(6-12) to all Attributes
Companions deal (50-100)% increased damage to your Marked targets
You can have any number of Companions of different types
]],
}
