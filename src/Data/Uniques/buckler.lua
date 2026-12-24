-- Item data (c) Grinding Gear Games

return {

-- Shield: Evasion
[[
Bloodbarrier
Iron Buckler
Version: Pre 0.3.0
Version: Pre 1.0.0
Version: Current
League: Dawn of the Hunt
Implicits: 1
Grants Skill: Parry
{version:1}{tags:block}(20-30)% increased Block chance
{version:2,3}{tags:block}(10-15)% increased Block chance
{tags:chaos_resistance,chaos,resistance}+(13-17)% to Chaos Resistance
{tags:flat_life_regen,resource,life}(5-10) Life Regeneration per second
{tags:block,physical}Inflict Corrupted Blood equal to 200% of your maximum Life when you Block
{version:3}Deal Physical damage equal to 5% of target's Corrupted Blood when inflicting Parried
]],[[
Calgyra's Arc
Ornate Buckler
Base Type Id: Metadata/Items/Armours/Shields/FourShieldDex11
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
Version: Pre 0.3.0
Version: Current
League: Dawn of the Hunt
Implicits: 1
Grants Skill: Parry
{version:1}{tags:block}(30-50)% increased Block chance
{version:2}{tags:block}(20-30)% increased Block chance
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
Stalwart Ode
Laminate Buckler
Implicits: 1
Grants Skill: Parry
{tags:defences,energy_shield}+(80-120) to maximum Energy Shield
{tags:defences,evasion}(80-120)% increased Evasion Rating
{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+(10-15)% to all Elemental Resistances
{tags:defences}Prevent +(5-10)% of Damage from Deflected Hits while you have a Magic Barrier
Gain 1 Magic Barrier when you inflict Parried
]],[[
Sunsplinter
Array Buckler
Version: Pre 1.0.0
Version: Current
League: Dawn of the Hunt
Selected Variant Group: 1=1
Selected Variant Group: 2=13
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
Variant: Level: 2 Fire, 1 Cold, 1 Lightning
Variant: Level: 1 Fire, 2 Cold, 1 Lightning
Variant: Level: 1 Fire, 1 Cold, 2 Lightning
Implicits: 1
Grants Skill: Parry
{tags:defences,evasion}(100-300)% increased Evasion Rating
{version:2}{variant:13}{group:2}{tags:elemental,fire,cold,lightning}+2 to Level of all Fire Skills
{version:2}{variant:14}{group:2}{tags:elemental,fire,cold,lightning}+1 to Level of all Fire Skills
{version:2}{variant:15}{group:2}{tags:elemental,fire,cold,lightning}+1 to Level of all Fire Skills
{version:2}{variant:13}{group:2}{tags:elemental,fire,cold,lightning}+1 to Level of all Cold Skills
{version:2}{variant:14}{group:2}{tags:elemental,fire,cold,lightning}+2 to Level of all Cold Skills
{version:2}{variant:15}{group:2}{tags:elemental,fire,cold,lightning}+1 to Level of all Cold Skills
{version:2}{variant:13}{group:2}{tags:elemental,fire,cold,lightning}+1 to Level of all Lightning Skills
{version:2}{variant:14}{group:2}{tags:elemental,fire,cold,lightning}+1 to Level of all Lightning Skills
{version:2}{variant:15}{group:2}{tags:elemental,fire,cold,lightning}+2 to Level of all Lightning Skills
{variant:1}{group:1}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+1% to Maximum Fire Resistance
{variant:2}{group:1}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+1% to Maximum Fire Resistance
{variant:3}{group:1}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+2% to Maximum Fire Resistance
{variant:4}{group:1}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+2% to Maximum Fire Resistance
{variant:5}{group:1}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+3% to Maximum Fire Resistance
{variant:6}{group:1}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+3% to Maximum Fire Resistance
{variant:1}{group:1}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+2% to Maximum Cold Resistance
{variant:2}{group:1}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+3% to Maximum Cold Resistance
{variant:3}{group:1}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+1% to Maximum Cold Resistance
{variant:4}{group:1}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+3% to Maximum Cold Resistance
{variant:5}{group:1}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+1% to Maximum Cold Resistance
{variant:6}{group:1}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+2% to Maximum Cold Resistance
{variant:1}{group:1}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+3% to Maximum Lightning Resistance
{variant:2}{group:1}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+2% to Maximum Lightning Resistance
{variant:3}{group:1}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+3% to Maximum Lightning Resistance
{variant:4}{group:1}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+1% to Maximum Lightning Resistance
{variant:5}{group:1}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+2% to Maximum Lightning Resistance
{variant:6}{group:1}{tags:cold_resistance,elemental_resistance,fire_resistance,lightning_resistance,elemental,fire,cold,lightning,resistance}+1% to Maximum Lightning Resistance
{version:1}{variant:7}{group:2}+1 to Level of all Fire Skills
{version:1}{variant:7}{group:2}+2 to Level of all Cold Skills
{version:1}{variant:7}{group:2}+3 to Level of all Lightning Skills
{version:1}{variant:8}{group:2}+1 to Level of all Fire Skills
{version:1}{variant:8}{group:2}+3 to Level of all Cold Skills
{version:1}{variant:8}{group:2}+2 to Level of all Lightning Skills
{version:1}{variant:9}{group:2}+2 to Level of all Fire Skills
{version:1}{variant:9}{group:2}+1 to Level of all Cold Skills
{version:1}{variant:9}{group:2}+3 to Level of all Lightning Skills
{version:1}{variant:10}{group:2}+2 to Level of all Fire Skills
{version:1}{variant:10}{group:2}+3 to Level of all Cold Skills
{version:1}{variant:10}{group:2}+1 to Level of all Lightning Skills
{version:1}{variant:11}{group:2}+3 to Level of all Fire Skills
{version:1}{variant:11}{group:2}+1 to Level of all Cold Skills
{version:1}{variant:11}{group:2}+2 to Level of all Lightning Skills
{version:1}{variant:12}{group:2}+3 to Level of all Fire Skills
{version:1}{variant:12}{group:2}+2 to Level of all Cold Skills
{version:1}{variant:12}{group:2}+1 to Level of all Lightning Skills
]],
}
