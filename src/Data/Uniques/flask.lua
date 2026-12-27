-- Item data (c) Grinding Gear Games

return {
-- Flask: Life
[[
Blood of the Warrior
Gargantuan Life Flask
League: Rise of the Abyssal
{tags:flask,resource,life}90% less Life Recovered
{tags:flask,resource,life}Effect is not removed when Unreserved Life is Filled
(15-30)% of Damage taken during effect Recouped as Life
Gain (3-5) Rage when Hit by an Enemy during effect
No Inherent loss of Rage during effect
{tags:flask}(25-50)% increased Duration
]],[[
Olroth's Resolve
Ultimate Life Flask
Source: Drops from unique{Olroth, Origin of the Fall}
Version: Pre 0.4.0
Version: Pre 0.5.0
Version: Pre 1.0.0
Version: Current
{version:1,2}{tags:flask}Instant Recovery
{tags:flask}(100-150)% increased Charges per use
{version:3}Regenerate (2.5-5)% of maximum Runic Ward per second during Effect
{version:3}Gain Guard equal to Current Runic Ward for 10 seconds when Effect ends
{version:1}Excess Life Recovery added as Guard for 10 seconds
{version:2}Excess Life Recovery added as Guard for 20 seconds
{version:4}Lose 50% of current Runic Ward when Effect ends to gain
{version:4}200% of that amount as Guard for 10 seconds
]],[[
Opportunity
Ultimate Life Flask
League: Runes of Aldur
{tags:flask,resource,life}Effect is not removed when Unreserved Life is Filled
{tags:flask}Cannot be Used manually
{tags:flask}Used when you release a skill with Perfect Timing
{tags:flask}Skills have (80-120)% longer Perfect Timing window during effect
{tags:flask}(100-150)% increased Amount Recovered
{tags:flask}(25-50)% reduced Recovery rate
{tags:flask}(50-75)% reduced Charges per use
]],
-- Flask: Mana
[[
Cradle of Blood
Anemic Flask
League: Conquerors of Wraeclast
{tags:flask,resource,mana}No Mana Recovery
{tags:flask}Gains (2-5) Charges when you use a skill per 1% of maximum Life in that Skill's Upfront Cost
{tags:flask}(200-400)% increased maximum Charges
{tags:flask}Requires no charge to use
{tags:flask}Cannot be used more than once per second
{tags:flask}Consumes all charges when used to grant Bloodwell for (8-12) seconds
]],[[
Lavianga's Spirits
Gargantuan Mana Flask
League: Fate of the Vaal
Requires Level 49
{tags:flask}This Flask cannot be Used but applies its Effect constantly
{tags:flask}(70-80)% reduced Amount Recovered
]],[[
Melting Maelstrom
Ultimate Mana Flask
Source: Drops from unique{Kosis, The Revelation}
Version: Pre 0.2.0
Version: Pre 0.4.0
Version: Current
{tags:flask,resource,mana}Effect is not removed when Unreserved Mana is Filled
{tags:flask,resource,mana}(200-250)% increased Duration
{version:1,2}{tags:flask,chaos}Every 3 seconds during Effect, deal 50% of Mana spent in those seconds as Chaos Damage to Enemies within 3 metres
{version:3}{tags:flask,chaos}Every 3 seconds during Effect, deal 100% of Mana spent in those seconds as Chaos Damage to Enemies within 3 metres
{version:1}{tags:flask,resource,mana}Recover all Mana when Used
{tags:flask}Deals 25% of current Mana as Chaos Damage to you when Effect ends
]],[[
Uhtred's Chalice
Transcendent Mana Flask
League: Runes of Aldur
{tags:flask}(200-300)% increased Amount Recovered
{tags:flask}70% reduced Recovery rate
{tags:flask}(50-60)% reduced maximum Charges
{tags:resource,runic_ward,life}Lose 5% Life per second while you have no Runic Ward during Effect
{tags:resource,mana}Mana Recovery from Flasks can Overflow maximum Mana during Effect
]],
-- Charm
[[
Arakaali's Gift
Antidote Charm
Version: Pre 1.0.0
Version: Current
League: Dawn of the Hunt
Implicits: 1
Used when you become Poisoned
{version:1}{tags:charm,resource,life}Recover Life equal to (15-20)% of Mana Flask's Recovery Amount when used
{version:2}{tags:charm,resource,life}Recover Life equal to (40-60)% of Mana Flask's Recovery Amount when used
{tags:charm,resource,mana}Recover Mana equal to (15-20)% of Life Flask's Recovery Amount when used
]],[[
Beira's Anguish
Dousing Charm
League: Dawn of the Hunt
Implicits: 1
Used when you become Ignited
{tags:flask}(20-25)% Chance to gain a charge when you kill an enemy
{tags:charm,ailment}Creates Ignited Ground for 4 seconds when used, Igniting enemies as though dealing Fire damage equal to 500% of your maximum Life
]],[[
The Black Cat
Grounding Charm
League: Dawn of the Hunt
Implicits: 1
Used when you become Shocked
{tags:charm}(10-20)% increased Duration
{tags:charm,elemental,lightning}Lightning Damage of Enemies Hitting you is Unlucky during effect
]],[[
Breath of the Mountains
Sapphire Charm
League: Dawn of the Hunt
Implicits: 1
Used when you take Cold damage from a Hit
{tags:flask}(10-15)% reduced Charges per use
{tags:charm,power_charge}Grants a Power Charge on use
]],[[
The Fall of the Axe
Silver Charm
League: Dawn of the Hunt
Implicits: 1
Used when you are affected by a Slow
{tags:charm}Grants Onslaught during effect
]],[[
For Utopia
Stone Charm
Implicits: 1
Used when you become Stunned
{tags:charm,defences}Defend with 200% of Armour during effect
]],[[
Forsaken Bangle
Amethyst Charm
League: Dawn of the Hunt
Implicits: 1
Used when you take Chaos damage from a Hit
{tags:charm}(15-25)% increased Duration
{tags:charm,resource,life,mana,chaos}50% of Chaos damage you prevent when Hit Recouped as Life and Mana during effect
]],[[
Nascent Hope
Thawing Charm
League: Dawn of the Hunt
Implicits: 1
Used when you become Frozen
{tags:flask}(20-25)% Chance to gain a charge when you kill an enemy
{tags:charm}Energy Shield Recharge starts on use
]],[[
Ngamahu's Chosen
Ruby Charm
League: Dawn of the Hunt
Implicits: 1
Used when you take Fire damage from a Hit
{tags:flask}(30-40)% increased maximum Charges
{tags:charm,attack}Grants up to your maximum Rage on use
]],[[
Rite of Passage
Golden Charm
League: Dawn of the Hunt
Variant: Owl
Variant: Serpent
Variant: Primate
Variant: Bear
Variant: Boar
Variant: Ox
Variant: Wolf
Variant: Stag
Variant: Cat
Implicits: 1
Used when you kill a Rare or Unique enemy
{variant:4}{tags:charm}Possessed by Spirit Of The Bear for (10-20) seconds on use
{variant:5}{tags:charm}Possessed by Spirit Of The Boar for (10-20) seconds on use
{variant:9}{tags:charm}Possessed by Spirit Of The Cat for (10-20) seconds on use
{variant:1}{tags:charm}Possessed by Spirit Of The Owl for (10-20) seconds on use
{variant:6}{tags:charm}Possessed by Spirit Of The Ox for (10-20) seconds on use
{variant:3}{tags:charm}Possessed by Spirit Of The Primate for (10-20) seconds on use
{variant:2}{tags:charm}Possessed by Spirit Of The Serpent for (10-20) seconds on use
{variant:8}{tags:charm}Possessed by Spirit Of The Stag for (10-20) seconds on use
{variant:7}{tags:charm}Possessed by Spirit Of The Wolf for (10-20) seconds on use
]],[[
Sanguis Heroum
Staunching Charm
League: Dawn of the Hunt
Implicits: 1
Used when you start Bleeding
Gains (0.15-0.2) Charges per Second
{tags:charm}Creates Consecrated Ground on use
]],[[
Valako's Roar
Topaz Charm
League: Dawn of the Hunt
Implicits: 1
Used when you take Lightning damage from a Hit
{tags:flask}(30-40)% increased Charges gained
{tags:charm,frenzy_charge}Grants a Frenzy Charge on use
]],
}
