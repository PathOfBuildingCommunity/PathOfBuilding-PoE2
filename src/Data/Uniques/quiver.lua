-- Item data (c) Grinding Gear Games

return {
-- Quiver
[[
Asphyxia's Wrath
Broadhead Quiver
Variant: Pre 0.1.1
Variant: Current
Implicits: 1
{tags:physical_damage,damage,physical,attack}Adds 1 to 3 Physical Damage to Attacks
{variant:2}{tags:elemental_damage,damage,elemental,cold,attack}Adds (3-4) to (5-8) Cold damage to Attacks
{tags:elemental,cold,attack}Attacks Gain (5-10)% of Damage as Extra Cold Damage
{tags:attack,speed}(5-10)% increased Attack Speed
{tags:cold_resistance,elemental_resistance,elemental,cold,resistance}+(5-10)% to Cold Resistance
Enemies Chilled by your Hits increase damage taken by Chill Magnitude
]],[[
Beyond Reach
Visceral Quiver
Source: Drops from unique{Xesht, We That Are One} in normal{Twisted Domain}
Implicits: 1
{tags:attack,critical}(20-30)% increased Critical Hit Chance for Attacks
{tags:physical,chaos,attack}Attacks Gain (10-20)% of Physical Damage as extra Chaos Damage
{tags:attack,speed}(10-15)% reduced Attack Speed
{tags:poison,elemental,cold,chaos,ailment}Chaos Damage from Hits also Contributes to Freeze Buildup
{tags:poison,elemental,lightning,chaos,ailment}Chaos Damage from Hits also Contributes to Electrocute Buildup
]],[[
Blackgleam
Fire Quiver
Variant: Pre 0.1.1
Variant: Current
Implicits: 1
{tags:elemental_damage,damage,elemental,fire,attack}Adds 3 to 5 Fire damage to Attacks
{variant:2}{tags:elemental_damage,damage,elemental,fire,attack}Adds (3-5) to (6-9) Fire damage to Attacks
{tags:elemental,fire,attack}Attacks Gain (5-10)% of Damage as Extra Fire Damage
{tags:resource,mana}+(30-50) to maximum Mana
{tags:elemental,fire,ailment}50% increased Flammability Magnitude
Projectiles Pierce all Ignited enemies
]],[[
Cadiro's Gambit
Primed Quiver
League: Dawn of the Hunt
Requires Level 66
Implicits: 1
{tags:attack,speed}(7-10)% increased Attack Speed
{tags:attack}Each Arrow fired is a Crescendo, Splinter, Reversing, Diamond, Covetous, or Blunt Arrow
]],[[
Drillneck
Penetrating Quiver
Source: Drops from unique{Atziri's Vault} in normal{Vaal Temple}
League: Fate of the Vaal
Implicits: 1
+100% Surpassing chance to Pierce a target
{tags:resource,life}+(60-90) to maximum Life
{tags:attack,speed}(8-12)% increased Attack Speed
{tags:defences,evasion}Gain Deflection Rating equal to (24-32)% of Evasion Rating
{tags:attack}Attack Projectiles Return if they Pierced at least (2-4) times
{tags:damage}Projectiles deal (42-64)% increased Damage with Hits for each time they have Pierced
{tags:critical}Projectiles have (42-64)% increased Critical Hit chance for each time they have Pierced
]],[[
Spinehail
Penetrating Quiver
League: Conquerors of Wraeclast
Implicits: 1
+100% Surpassing chance to Pierce a target
{tags:minion}Minions Revive (60-80)% faster
(40-60)% increased Reservation Efficiency of Minion Skills
Bow Attacks Sacrifice a random Reviving Minion to fire (2-3) additional Arrows
Bow Attacks that Sacrifice a Minion are Pinning
Bow Attacks that Sacrifice a Minion Gain (30-40)% of Damage as Extra Physical Damage
]],[[
The Lethal Draw
Sacral Quiver
League: Dawn of the Hunt
Variant: Pre 0.4.0
Variant: Current
Implicits: 1
{tags:resource,life,attack}Gain (2-3) Life per Enemy Hit with Attacks
{tags:attack,speed}(5-10)% increased Attack Speed
{tags:resource,life,attack}Gain 5 Life per Enemy Hit with Attacks
+(15-25)% Surpassing chance to Pierce a target
{variant:1}{tags:attack}Bow Attacks consume 10% of your maximum Life Flask Charges if possible to deal added Physical damage equal to 5% of Flask's Life Recovery amount
{variant:2}{tags:attack}Bow Attacks consume 10% of your maximum Life Flask Charges if possible to deal added Physical damage equal to (5-10)% of Flask's Life Recovery amount
]],[[
Murkshaft
Toxic Quiver
Version: Pre 1.0.0
Version: Current
League: Dawn of the Hunt
Implicits: 3
Grants Skill: Level (1-20) Bursting Fen Toad
{version:1}{tags:poison,chaos,attack,ailment}(20-30)% chance to Poison on Hit with Attacks
{version:2}{tags:damage,ailment}(15-25)% increased Magnitude of Poison you inflict
{tags:physical_damage,damage,physical,attack}Adds (6-10) to (13-17) Physical Damage to Attacks
{tags:resource,mana}Gain (10-15) Mana per enemy killed
{tags:poison,chaos,ailment}(10-20)% increased Poison Duration
{tags:poison,chaos,attack,ailment}(20-30)% chance to Poison on Hit with Attacks
Blind Targets when you Poison them
]],[[
Rearguard
Blunt Quiver
Variant: Pre 0.3.0
Variant: Current
League: Dawn of the Hunt
Implicits: 2
{variant:2}(25-40)% increased Stun Buildup
{variant:1}(20-30)% increased Stun Buildup
{tags:physical_damage,damage,physical,attack}Adds (7-11) to (14-20) Physical Damage to Attacks
{tags:defences,armour}+(150-200) to Armour
{tags:speed}(20-30)% increased Projectile Speed
{tags:block}+(15-25)% to Block chance
]],[[
The Thaumic Draw
Volant Quiver
League: Conquerors of Wraeclast
Implicits: 3
Grants Skill: Level (1-20) Archmage
Grants Skill: Level (1-20) Mana Tempest
{tags:attack,speed}(20-30)% increased Arrow Speed
{tags:resource,mana}+(150-250) to maximum Mana
{tags:attack,speed}(10-16)% increased Attack Speed
{tags:resource,mana,physical,attack}Leeches (8-10)% of Physical Damage as Mana
{tags:flask,resource,mana}(80-100)% increased Mana Recovery from Flasks
Benefits granted by Archmage also apply to Attacks
{tags:resource,mana,elemental,lightning}Mana Leech recovers based on Lightning Damage as well as Physical Damage
Benefits granted by Mana Tempest also apply to Attacks
]],
}
