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
Variant: Pre 0.1.1
Variant: Current
Implicits: 1
Grants Skill: Raise Shield
{tags:defences,armour}(60-80)% increased Armour
{tags:attribute}+(10-15) to Strength
{variant:2}{tags:flat_life_regen,resource,life}(3-5) Life Regeneration per second
{variant:1}30% increased Stun Threshold
{variant:2}20% reduced Stun Threshold
Stun Threshold is Doubled while Blocking
]],[[
Doomgate
Braced Tower Shield
Variant: Pre 0.1.1
Variant: Pre 0.3.0
Variant: Current
Implicits: 1
Grants Skill: Raise Shield
{variant:1,2}{tags:block}80% increased Block chance
{variant:3}{tags:block}(80-100)% increased Block chance
{tags:defences,armour}(100-150)% increased Armour
{variant:2,3}{tags:chaos_resistance,chaos,resistance}+(13-17)% to Chaos Resistance
{variant:1,2}You take 20% of damage from Blocked Hits
{variant:3}You take (25-40)% of damage from Blocked Hits
Enemies are Culled on Block
]],[[
Lycosidae
Rampart Tower Shield
Variant: Pre 0.1.1
Variant: Pre 0.3.0
Variant: Current
Implicits: 1
Grants Skill: Raise Shield
{variant:1,2}{tags:block}(30-40)% increased Block chance
{variant:3}{tags:block}(10-15)% increased Block chance
{tags:defences,armour}(60-100)% increased Armour
{tags:attack}Accuracy Rating is Doubled
{variant:1}Blocking Damage Poisons the Enemy as though dealing 100 Base Chaos Damage
{variant:2,3}Blocking Damage Poisons the Enemy as though dealing 200 Base Chaos Damage
]],[[
Nightfall
Fortress Tower Shield
League: Runes of Aldur
Implicits: 1
Grants Skill: Raise Shield
+150 Strength Requirement
{tags:block}(10-20)% increased Block chance
{tags:defences,armour}(350-450)% increased Armour
{tags:cold_resistance,elemental_resistance,elemental,cold,resistance}+(30-40)% to Cold Resistance
(10-20)% of Fire damage taken as Cold damage
(10-20)% of Lightning damage taken as Cold damage
]],[[
Redblade Banner
Heraldric Tower Shield
Variant: Pre 0.3.0
Variant: Current
League: Dawn of the Hunt
Implicits: 1
Grants Skill: Raise Shield
{variant:1}{tags:block}(20-30)% increased Block chance
{variant:2}{tags:block}(20-30)% increased Block chance
{tags:defences,armour}(80-120)% increased Armour
{tags:attribute}+(20-30) to Strength
+(100-150) to Stun Threshold
UniqueEnemiesInPresenceMonsterPower1
]],[[
The Surrender
{variant:1}Stone Tower Shield
{variant:2}Vaal Tower Shield
Variant: Pre 0.4.0
Variant: Current
Implicits: 1
Grants Skill: Raise Shield
{tags:block}(40-60)% increased Block chance
{tags:defences,armour}(150-200)% increased Armour
+(150-200) to Stun Threshold
{tags:block,resource,life}Recover 4% of maximum Life when you Block
]],[[
Svalinn
Crucible Tower Shield
Variant: Pre 0.3.0
Variant: Pre 0.4.0
Variant: Pre 0.5.0
Variant: Current
Source: Drops from unique{Olroth, Origin of the Fall}
Requires Level 60
Implicits: 2
Grants Skill: Raise Shield
Grants Skill: Level (1-20) Cast on Block
{variant:4}{tags:runic_ward}+(50-100) to maximum Runic Ward
{variant:1}{tags:defences,armour}(100-150)% increased Armour
{variant:2}{tags:defences,armour}(150-200)% increased Armour
{variant:3,4}{tags:defences,armour}(200-300)% increased Armour
{variant:1}{tags:block}-(20-10)% to maximum Block chance
Chance to Block Damage is Lucky
{variant:2}You take (15-20)% of damage from Blocked Hits
{variant:3,4}You take (0-20)% of damage from Blocked Hits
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
-- Shield: Evasion
[[
Bloodbarrier
Iron Buckler
Variant: Pre 0.3.0
Variant: Current
League: Dawn of the Hunt
Implicits: 1
Grants Skill: Parry
{variant:1}{tags:block}(20-30)% increased Block chance
{variant:2}{tags:block}(10-15)% increased Block chance
{tags:chaos_resistance,chaos,resistance}+(13-17)% to Chaos Resistance
{tags:flat_life_regen,resource,life}(5-10) Life Regeneration per second
{tags:block,physical}Inflict Corrupted Blood equal to 200% of your maximum Life when you Block
]],[[
Calgyra's Arc
Ornate Buckler
League: Dawn of the Hunt
Implicits: 1
Grants Skill: Parry
{tags:defences,evasion}(60-100)% increased Evasion Rating
{tags:resource,mana}+(60-100) to maximum Mana
{tags:attribute}+(10-20) to Intelligence
{tags:block}Infinite Parry Range
{tags:block}50% increased Parried Debuff Duration
]],[[
Dunkelhalt
Leather Buckler
Variant: Pre 0.3.0
Variant: Current
League: Dawn of the Hunt
Implicits: 1
Grants Skill: Parry
{variant:1}{tags:block}(30-50)% increased Block chance
{variant:2}{tags:block}(20-30)% increased Block chance
{tags:defences,evasion}+(20-30) to Evasion Rating
You take 50% of damage from Blocked Hits
{tags:block}50% increased Parried Debuff Magnitude
]],[[
Kaltenhalt
Ridged Buckler
League: Rise of the Abyssal
Implicits: 1
Grants Skill: Parry
{tags:defences,evasion}(80-120)% increased Evasion Rating
{tags:cold_resistance,elemental_resistance,elemental,cold,resistance}+5% to Maximum Cold Resistance
{tags:cold_resistance,elemental_resistance,elemental,cold,resistance}+40% to Cold Resistance
{tags:block,elemental,cold,ailment}Modifiers to Stun Buildup apply to Freeze Buildup instead for Parry
{tags:block,elemental,cold}100% of Parry Physical Damage Converted to Cold Damage
{tags:elemental_damage,damage,elemental,cold}25 to 35 Cold Thorns damage
]],[[
Nocturne
Wooden Buckler
League: Dawn of the Hunt
Implicits: 1
Grants Skill: Parry
{tags:resource,mana}+(60-80) to maximum Mana
{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+(10-15)% to all Elemental Resistances
{tags:attack}20% increased Accuracy Rating
{tags:block,caster}Parried enemies take more Spell Damage instead of more Attack Damage
{tags:block}100% increased Parried Debuff Duration
]],[[
Rondel de Ezo
Plated Buckler
League: Dawn of the Hunt
Implicits: 1
Grants Skill: Parry
{tags:defences,evasion}(50-150)% increased Evasion Rating
{tags:attribute}+(10-20) to Dexterity
{tags:flat_life_regen,resource,life}5 Life Regeneration per second
{tags:block}100% increased Block chance against Projectiles
{tags:block,curse}Curse Enemies with Enfeeble on Block
]],[[
Silverthorne
Spiked Buckler
League: Dawn of the Hunt
Implicits: 1
Grants Skill: Parry
{tags:defences,evasion}(60-100)% increased Evasion Rating
{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+(10-15)% to all Elemental Resistances
{tags:block,curse}Parrying applies 10 Stacks of Critical Weakness
{tags:block,damage}100% increased Parry Damage
]],[[
Sunsplinter
Array Buckler
League: Dawn of the Hunt
Has Alt Variant: true
Selected Variant: 1
Selected Alt Variant: 7
Variant: Max Res: 1 Fire, 2 Cold, 3 Lightning
Variant: Max Res: 1 Fire, 3 Cold, 2 Lightning
Variant: Max Res: 2 Fire, 1 Cold, 3 Lightning
Variant: Max Res: 2 Fire, 3 Cold, 1 Lightning
Variant: Max Res: 3 Fire, 1 Cold, 2 Lightning
Variant: Max Res: 3 Fire, 2 Cold, 1 Lightning
Variant: Level: 2 Cold, 1 Fire, 3 Lightning
Variant: Level: 3 Cold, 1 Fire, 2 Lightning
Variant: Level: 1 Cold, 2 Fire, 3 Lightning
Variant: Level: 3 Cold, 2 Fire, 1 Lightning
Variant: Level: 1 Cold, 3 Fire, 2 Lightning
Variant: Level: 2 Cold, 3 Fire, 1 Lightning
Implicits: 1
Grants Skill: Parry
{tags:defences,evasion}(100-300)% increased Evasion Rating
{variant:7}{tags:elemental,fire,cold,lightning}+1 to Level of all Fire Skills
{variant:8}{tags:elemental,fire,cold,lightning}+1 to Level of all Fire Skills
{variant:9}{tags:elemental,fire,cold,lightning}+2 to Level of all Fire Skills
{variant:10}{tags:elemental,fire,cold,lightning}+1 to Level of all Fire Skills
{variant:11}{tags:elemental,fire,cold,lightning}+2 to Level of all Fire Skills
{variant:12}{tags:elemental,fire,cold,lightning}+1 to Level of all Fire Skills
{variant:7}{tags:elemental,fire,cold,lightning}+1 to Level of all Cold Skills
{variant:8}{tags:elemental,fire,cold,lightning}+2 to Level of all Cold Skills
{variant:9}{tags:elemental,fire,cold,lightning}+1 to Level of all Cold Skills
{variant:10}{tags:elemental,fire,cold,lightning}+2 to Level of all Cold Skills
{variant:11}{tags:elemental,fire,cold,lightning}+1 to Level of all Cold Skills
{variant:12}{tags:elemental,fire,cold,lightning}+1 to Level of all Cold Skills
{variant:7}{tags:elemental,fire,cold,lightning}+2 to Level of all Lightning Skills
{variant:8}{tags:elemental,fire,cold,lightning}+1 to Level of all Lightning Skills
{variant:9}{tags:elemental,fire,cold,lightning}+1 to Level of all Lightning Skills
{variant:10}{tags:elemental,fire,cold,lightning}+1 to Level of all Lightning Skills
{variant:11}{tags:elemental,fire,cold,lightning}+1 to Level of all Lightning Skills
{variant:12}{tags:elemental,fire,cold,lightning}+2 to Level of all Lightning Skills
{variant:1}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+1% to Maximum Fire Resistance
{variant:2}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+1% to Maximum Fire Resistance
{variant:3}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+2% to Maximum Fire Resistance
{variant:4}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+2% to Maximum Fire Resistance
{variant:5}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+3% to Maximum Fire Resistance
{variant:6}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+3% to Maximum Fire Resistance
{variant:1}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+2% to Maximum Cold Resistance
{variant:2}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+3% to Maximum Cold Resistance
{variant:3}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+1% to Maximum Cold Resistance
{variant:4}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+3% to Maximum Cold Resistance
{variant:5}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+1% to Maximum Cold Resistance
{variant:6}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+2% to Maximum Cold Resistance
{variant:1}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+3% to Maximum Lightning Resistance
{variant:2}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+2% to Maximum Lightning Resistance
{variant:3}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+3% to Maximum Lightning Resistance
{variant:4}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+1% to Maximum Lightning Resistance
{variant:5}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+2% to Maximum Lightning Resistance
{variant:6}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+1% to Maximum Lightning Resistance
]],
-- Shield: Energy Shield

-- Shield: Armour/Evasion
[[
Arvil's Wheel
Hardwood Targe
Variant: Pre 0.1.1
Variant: Current
Implicits: 1
Grants Skill: Parry
{variant:1}{tags:block}(40-60)% increased Block chance
{tags:defences,armour,evasion}(60-100)% increased Armour and Evasion
{variant:2}{tags:resource,life}+(40-60) to maximum Life
{variant:2}{tags:resource,mana}+(40-60) to maximum Mana
{tags:resource,life}Lose 1% of maximum Life on Kill
{tags:resource,mana}Lose 1% of maximum Mana on Kill
(30-50)% increased Skill Effect Duration
]],[[
Eyes of the Runefather
Venerable Defender
League: Runes of Aldur
Implicits: 1
Grants Skill: Parry
{tags:defences,armour,evasion}(300-400)% increased Armour and Evasion
{tags:cold_resistance,elemental_resistance,elemental,cold,resistance}+(40-50)% to Cold Resistance
Off-hand Hits inflict Runefather's Challenge
Inflicts Runefather's Challenge on enemies 6 metres in front of you when Raised, no more than once every 2 seconds
Gain 1 Runefather's Boast per Power of targets affected by Runefather's Challenge you kill
]],[[
Feathered Fortress
Crescent Targe
Variant: Pre 0.1.1
Variant: Current
Implicits: 1
Grants Skill: Parry
{variant:1}{tags:attribute}+(10-20) to Strength
{variant:2}{tags:attribute}+(20-30) to Strength
{variant:1}{tags:attribute}+(10-20) to Dexterity
{variant:2}{tags:attribute}+(20-30) to Dexterity
{variant:1}{tags:elemental_resistance,fire_resistance,elemental,fire,resistance}+(10-20)% to Fire Resistance
{variant:2}{tags:elemental_resistance,fire_resistance,elemental,fire,resistance}+(20-30)% to Fire Resistance
{variant:1}{tags:cold_resistance,elemental_resistance,elemental,cold,resistance}+(10-20)% to Cold Resistance
{variant:2}{tags:cold_resistance,elemental_resistance,elemental,cold,resistance}+(20-30)% to Cold Resistance
No Movement Speed Penalty from Blocking Skills
]],[[
Merit of Service
Pelage Targe
Source: No longer obtainable
Variant: Pre 0.3.0
Variant: Current
Implicits: 1
Grants Skill: Parry
{variant:1}{tags:block}(30-50)% increased Block chance
{variant:2}{tags:block}(20-25)% increased Block chance
{tags:defences,armour,evasion}(60-80)% increased Armour and Evasion
+(60-80) to Stun Threshold
Allies in your Presence have Block Chance equal to yours
]],
-- Shield: Armour/Energy Shield
[[
Alkem Eira
Blazon Crest Shield
Variant: Pre 0.1.1
Variant: Pre 0.3.0
Variant: Current
Implicits: 1
Grants Skill: Raise Shield
{variant:1,2}{tags:block}(30-40)% increased Block chance
{variant:3}{tags:block}(15-20)% increased Block chance
{tags:defences,armour,energy_shield}(30-50)% increased Armour and Energy Shield
{variant:1}{tags:resource,mana}+(15-30) to maximum Mana
{variant:2,3}{tags:resource,mana}+(50-70) to maximum Mana
Damage Blocked is Recouped as Mana
]],[[
Crest of Ardura
Jingling Crest Shield
Implicits: 1
Grants Skill: Raise Shield
{tags:defences,armour,energy_shield}(60-100)% increased Armour and Energy Shield
{tags:attribute}+(10-20) to Intelligence
{tags:resource,mana}(30-50)% increased Mana Regeneration Rate
(30-50)% increased Cooldown Recovery Rate
]],[[
Mahuxotl's Machination
Omen Crest Shield
Variant: Pre 0.2.0
Variant: Pre 0.4.0
Variant: Current
Source: Drops from unique{Trialmaster} in normal{The Trial of Chaos}
Requires Level 48
Implicits: 1
Grants Skill: Raise Shield
{variant:1}(333-666)% increased effect of Socketed Soul Cores
{variant:2}100% increased effect of Socketed Soul Cores
{variant:3}(66-333)% increased effect of Socketed Soul Cores
{tags:defences,armour,energy_shield}(333-666)% increased Armour and Energy Shield
{variant:2,3}{tags:defences,resistance}Everlasting Sacrifice
]],[[
Oaksworn
Variant: Pre 0.2.0
Variant: Pre 0.3.0
Variant: Current
Sigil Crest Shield
Implicits: 1
Grants Skill: Raise Shield
{variant:1,2}{tags:block}(40-60)% increased Block chance
{variant:3}{tags:block}(20-30)% increased Block chance
{tags:defences,armour,energy_shield}(80-120)% increased Armour and Energy Shield
{variant:1}+50 to Spirit
{tags:chaos_resistance,chaos,resistance}+(17-23)% to Chaos Resistance
{variant:2,3}{tags:resource,life}50% increased Life Regeneration rate
]],[[
Prism Guardian
Sectarian Crest Shield
League: Dawn of the Hunt
Variant: Pre 0.2.1
Variant: Pre 0.4.0
Variant: Current
Implicits: 1
Grants Skill: Raise Shield
{tags:defences,armour,energy_shield}(150-200)% increased Armour and Energy Shield
{variant:3}+50 to Spirit
{tags:attribute}+(20-30) to Dexterity
{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+(10-20)% to all Elemental Resistances
{variant:3}1% increased Spirit Reservation Efficiency of Buff Skills per 100 Maximum Life
{variant:1}+1 to Maximum Spirit per 50 Maximum Life
{variant:2}+1 to Maximum Spirit per 25 Maximum Life
]],[[
Rise of the Phoenix
Omen Crest Shield
Implicits: 1
Grants Skill: Raise Shield
{tags:elemental_resistance,fire_resistance,elemental,fire,resistance}+5% to Maximum Fire Resistance
{tags:elemental_resistance,fire_resistance,elemental,fire,resistance}+(20-25)% to Fire Resistance
{tags:elemental_resistance,fire_resistance,elemental,fire,resistance}+25% to Fire Resistance while on Low Life
{tags:resource,life}Regenerate 3% of maximum Life per second
{tags:resource,life}Regenerate 3% of maximum Life per second while on Low Life
]],[[
Saffell's Frame
Emblem Crest Shield
Implicits: 1
Grants Skill: Raise Shield
{tags:elemental_resistance,fire_resistance,elemental,fire,resistance}+(15-25)% to Fire Resistance
{tags:cold_resistance,elemental_resistance,elemental,cold,resistance}+(15-25)% to Cold Resistance
{tags:elemental_resistance,lightning_resistance,elemental,lightning,resistance}+(15-25)% to Lightning Resistance
{tags:block}Cannot Block
Modifiers to Maximum Block Chance instead apply to Maximum Resistances
]],
-- Shield: Evasion/Energy Shield

}
