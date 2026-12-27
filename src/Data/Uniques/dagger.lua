-- Item data (c) Grinding Gear Games

return {
-- Weapon: Dagger
[[
Belmund's Bane
Winged Dagger
League: Conquerors of Wraeclast
Implicits: 2
Grants Skill: Level (1-20) Batwing Brume
Projectile Attacks Chain an additional time
{tags:physical_damage,damage,physical,attack}(200-300)% increased Physical Damage
{tags:attack,critical}+(5-7.5)% to Critical Hit Chance
{tags:physical,attack}Hits with this Weapon Impale 5 times
{tags:resource,life}Extracting Impales causes you to recover 1% of Extracted damage as life over 4 seconds
{tags:physical,attack}Targets you have Extracted Impale from cannot ever recover life
]],[[
Seske's Spoon
Crone Knife
League: Conquerors of Wraeclast
{tags:physical_damage,damage,physical,attack}Adds (6-9) to (11-16) Physical Damage
{tags:attack,critical}+8% to Critical Hit Chance
{tags:critical}100% increased Critical Hit chance with Ambushing Skills
{tags:physical}Hits Daze enemies that are on full life
{tags:resource,mana,critical}Recover (22-33) Mana when you Kill an Enemy with a Critical Hit
]],[[
Viper's Pledge
Bloodletting Dagger
League: Conquerors of Wraeclast
Implicits: 3
Grants Skill: Level (1-20) Blood Sacrifice
Ambushing Hits with this Weapon inflict Corrupted Blood on
Hit equal to (21-37)% of Damage dealt
{tags:physical_damage,damage,physical,attack}(120-140)% increased Physical Damage
{tags:attack,critical}+(3-6)% to Critical Hit Chance
{tags:resource,life}Regenerate 0.33 Life per second per 10 Corrupted Blood removed by your Hits Recently
{tags:aura}(30-60)% increased Presence Area of Effect
{tags:bleed,physical,attack,ailment}50% chance to inflict Bleeding on Hit
{tags:attack}Projectiles from Dagger Skills can Chain from any number of Bleeding targets
]],[[
Winter's Bite
Glass Shank
League: Conquerors of Wraeclast
Version: Pre 1.0.0
Version: Current
{tags:physical_damage,damage,physical,attack}No Physical Damage
{tags:elemental_damage,damage,elemental,cold,attack}Adds (8-10) to (15-18) Cold Damage
{version:2}{tags:elemental,cold,ailment}Hits with this Weapon Impale Frozen Enemies 5 times
{version:2}{tags:physical,elemental,cold}Treat Cold Damage as though it was Physical for determining Impale Magnitude
{tags:elemental,cold,ailment}Freezes targets with Opening Blows, no more than once per enemy
{version:2}{tags:elemental,cold,ailment}(40-50)% less Freeze Duration on Enemies
]],

}
