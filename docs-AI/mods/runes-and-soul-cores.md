# Runes, Soul Cores, Idols & Abyssal Eyes

[← Back to index](../README.md)


Source: [`src/Data/ModRunes.lua`](../../src/Data/ModRunes.lua). These are socketables: each entry maps a socketable name to the effect it gives per **slot category** (`weapon`, `caster`, `armour`, `helmet`, `gloves`, `boots`, …). `Item:UpdateRunes()` in [Item.lua](../../src/Classes/Item.lua) applies them to an item's sockets.

318 socketables, 686 slot-effects: Rune ×480, SoulCore ×104, Idol ×89, AbyssalEye ×12, CongealedMist ×1.

## Rune

| Name | Slot | Level req | Effect |
|---|---|---|---|
| Adept Rune | weapon | 15 | +9 to Dexterity |
| Adept Rune | armour | 15 | +9 to Dexterity |
| Adept Rune | caster | 15 | +9 to Dexterity |
| Adept Rune | wand | 15 | +80 to Evasion Rating |
| Adept Rune | staff | 15 | +80 to Evasion Rating |
| Aldur's Legacy | weapon | 0 | When socketed into a Unique Kalguuran or Ezomyte item, destroys the item to create a Rune imbued with that item's power |
| Aldur's Legacy | armour | 0 | When socketed into a Unique Kalguuran or Ezomyte item, destroys the item to create a Rune imbued with that item's power |
| Aldur's Legacy | caster | 0 | When socketed into a Unique Kalguuran or Ezomyte item, destroys the item to create a Rune imbued with that item's power |
| Ancient Rune of Animosity | talisman | 30 | Gain 2 Druidic Prowess when you Heavy Stun a Rare or Unique Enemy |
| Ancient Rune of Blades | sword | 30 | 20% reduced Movement Speed Penalty while Readied |
| Ancient Rune of Control | quarterstaff | 30 | 50% increased Immobilisation Buildup |
| Ancient Rune of Decay | wand | 30 | 25% increased Withered Magnitude |
| Ancient Rune of Detonation | crossbow | 30 | Grenades have 10% chance to activate a second time |
| Ancient Rune of Discovery | staff | 30 | 30% chance to create an additional Remnant |
| Ancient Rune of Dueling | buckler | 30 | 30% increased Parried Debuff Magnitude |
| Ancient Rune of Dueling | targe | 30 | 30% increased Parried Debuff Magnitude |
| Ancient Rune of Extraction | dagger | 30 | 30% Surpassing chance to extract an additional Impale |
| Ancient Rune of Mechanism | trap | 30 | Traps have 15% Surpassing Chance to Rearm |
| Ancient Rune of Prowess | spear | 30 | 30% chance when you gain a Charge to gain an additional Charge |
| Ancient Rune of Retaliation | targe | 30 | 8% increased Attack Speed if you have Blocked Recently |
| Ancient Rune of Retaliation | buckler | 30 | 8% increased Attack Speed if you have Blocked Recently |
| Ancient Rune of Retaliation | crest shield | 30 | 8% increased Attack Speed if you have Blocked Recently |
| Ancient Rune of Retaliation | tower shield | 30 | 8% increased Attack Speed if you have Blocked Recently |
| Ancient Rune of Shattering | one hand mace | 30 | 40% increased effect of Fully Broken Armour |
| Ancient Rune of Splinters | bow | 30 | Bow Attacks have +50% Surpassing chance to fire an additional Projectile |
| Ancient Rune of Witchcraft | focus | 30 | 40% increased Area of Effect of Curses |
| Ancient Rune of the Horde | sceptre | 30 | Minions have 8% increased Attack and Cast Speed |
| Ancient Rune of the Titan | two hand mace | 30 | 10% Surpassing chance for Slam Skills you use yourself to cause an Aftershock |
| Astrid's Creativity | weapon | 0 | Can have 1 additional Crafted Modifier |
| Astrid's Creativity | armour | 0 | Can have 1 additional Crafted Modifier |
| Astrid's Creativity | caster | 0 | Can have 1 additional Crafted Modifier |
| Betrayal of Aldur | weapon | 0 | Transforms all Fire, Cold and Lightning modifiers on the item into equivalent Chaos modifiers |
| Betrayal of Aldur | caster | 0 | Transforms all Fire, Cold and Lightning modifiers on the item into equivalent Chaos modifiers |
| Body Rune | weapon | 15 | Leeches 6% of Physical Damage as Life |
| Body Rune | wand | 15 | +45 to maximum Energy Shield |
| Body Rune | staff | 15 | +45 to maximum Energy Shield |
| Body Rune | armour | 15 | +60 to maximum Life |
| Breath of Aldur | weapon | 0 | When socketed, transforms all Fire and Lightning modifiers to equivalent Cold modifiers |
| Breath of Aldur | caster | 0 | When socketed, transforms all Fire and Lightning modifiers to equivalent Cold modifiers |
| Cadigan's Epiphany | gloves | 0 | Destroys all Augment Sockets on the item to create a Jewel Socket |
| Charging Rune | armour | 15 | 12% increased Runic Ward Regeneration Rate |
| Countess Seske's Rune of Archery | bow | 50 | Bow Attacks fire an additional Arrow |
| Courtesan Mannan's Rune of Cruelty | gloves | 50 | 20% increased Magnitude of Damaging Ailments you inflict |
| Craiceann's Rune of Recovery | body armour | 50 | 30% increased Energy Shield Recharge Rate |
| Craiceann's Rune of Warding | body armour | 50 | 50% reduced effect of Curses on you |
| Desert Rune | weapon | 15 | Adds 7 to 11 Fire Damage |
| Desert Rune | wand | 15 | Gain 14% of Damage as Extra Fire Damage |
| Desert Rune | staff | 15 | Gain 14% of Damage as Extra Fire Damage |
| Desert Rune | armour | 15 | +14% to Fire Resistance |
| Emergent Instinct | helmet | 60 | Targets that are Blinded, Maimed, and Bleeding cannot Evade your Hits |
| Emergent Instinct | gloves | 60 | Regenerate 5% of maximum Life per Second if you have used a Command Skill Recently |
| Emergent Instinct | body armour | 60 | Thorns Damage is Lucky against targets with Fully Broken Armour |
| Emergent Possibility | body armour | 60 | 15% of Chaos Damage from Hits taken as Damage of a random Element |
| Emergent Possibility | gloves | 60 | Gain 1% of Damage as Extra Damage of a random Element per / Rune Socketed in Equipped Items |
| Emergent Possibility | boots | 60 | 50% increased Runic Ward Regeneration Rate while Sprinting |
| Emergent Protection | helmet | 60 | Gain 1 Endurance Charge on reaching Low Life, only once every 2 seconds |
| Emergent Protection | gloves | 60 | Banners also grant 2% of Life Regenerated per second to affected targets |
| Emergent Protection | boots | 60 | When you stop Sprinting, gain Guard equal to 4% of maximum Life per second spent Sprinting, up to a maximum of 20%, for 4 seconds |
| Emergent Vigour | helmet | 60 | +1 to maximum Life per 8 Armour on Equipped Helmet |
| Emergent Vigour | body armour | 60 | Gain Maximum Energy Shield equal to 50% of total / Strength Requirements of Equipped Armour Items |
| Emergent Vigour | boots | 60 | Hits against you have no Critical Damage Bonus while on Consecrated Ground |
| Farrul's Rune of Grace | boots | 50 | 8% increased Deflection Rating while moving |
| Farrul's Rune of the Chase | boots | 50 | 5% increased Movement Speed |
| Farrul's Rune of the Hunt | weapon | 50 | 50% increased Attack Damage against Rare or Unique Enemies |
| Fenumus' Rune of Agony | weapon | 50 | Gain 13% of Damage as Extra Chaos Damage |
| Fenumus' Rune of Agony | wand | 50 | Gain 13% of Damage as Extra Chaos Damage |
| Fenumus' Rune of Agony | staff | 50 | Gain 13% of Damage as Extra Chaos Damage |
| Fenumus' Rune of Draining | gloves | 50 | 20% increased Withered Magnitude |
| Fenumus' Rune of Spinning | gloves | 50 | 8% increased Cast Speed |
| Glacial Rune | weapon | 15 | Adds 6 to 10 Cold Damage |
| Glacial Rune | wand | 15 | Gain 14% of Damage as Extra Cold Damage |
| Glacial Rune | staff | 15 | Gain 14% of Damage as Extra Cold Damage |
| Glacial Rune | armour | 15 | +14% to Cold Resistance |
| Greater Adept Rune | weapon | 30 | +12 to Dexterity |
| Greater Adept Rune | armour | 30 | +12 to Dexterity |
| Greater Adept Rune | caster | 30 | +12 to Dexterity |
| Greater Adept Rune | wand | 30 | +80 to Evasion Rating |
| Greater Adept Rune | staff | 30 | +80 to Evasion Rating |
| Greater Body Rune | weapon | 30 | Leeches 7% of Physical Damage as Life |
| Greater Body Rune | wand | 30 | +60 to maximum Energy Shield |
| Greater Body Rune | staff | 30 | +60 to maximum Energy Shield |
| Greater Body Rune | armour | 30 | +75 to maximum Life |
| Greater Charging Rune | armour | 30 | 16% increased Runic Ward Regeneration Rate |
| Greater Desert Rune | weapon | 30 | Adds 13 to 16 Fire Damage |
| Greater Desert Rune | wand | 30 | Gain 16% of Damage as Extra Fire Damage |
| Greater Desert Rune | staff | 30 | Gain 16% of Damage as Extra Fire Damage |
| Greater Desert Rune | armour | 30 | +18% to Fire Resistance |
| Greater Glacial Rune | weapon | 30 | Adds 9 to 15 Cold Damage |
| Greater Glacial Rune | wand | 30 | Gain 16% of Damage as Extra Cold Damage |
| Greater Glacial Rune | staff | 30 | Gain 16% of Damage as Extra Cold Damage |
| Greater Glacial Rune | armour | 30 | +18% to Cold Resistance |
| Greater Inspiration Rune | weapon | 30 | Gain 30 Mana per enemy killed |
| Greater Inspiration Rune | wand | 30 | 30% increased Mana Regeneration Rate |
| Greater Inspiration Rune | staff | 30 | 30% increased Mana Regeneration Rate |
| Greater Inspiration Rune | armour | 30 | 18% increased Mana Regeneration Rate |
| Greater Iron Rune | weapon | 30 | 18% increased Physical Damage |
| Greater Iron Rune | wand | 30 | 50% increased Spell Damage |
| Greater Iron Rune | staff | 30 | 50% increased Spell Damage |
| Greater Iron Rune | armour | 30 | 18% increased Armour, Evasion and Energy Shield |
| Greater Mind Rune | weapon | 30 | Leeches 7% of Physical Damage as Mana |
| Greater Mind Rune | wand | 30 | +75 to maximum Mana |
| Greater Mind Rune | staff | 30 | +75 to maximum Mana |
| Greater Mind Rune | armour | 30 | +40 to maximum Mana |
| Greater Rebirth Rune | weapon | 30 | Gain 35 Life per enemy killed |
| Greater Rebirth Rune | wand | 30 | 10% increased Energy Shield Recharge Rate |
| Greater Rebirth Rune | staff | 30 | 10% increased Energy Shield Recharge Rate |
| Greater Rebirth Rune | armour | 30 | Regenerate 0.45% of maximum Life per second |
| Greater Resolve Rune | weapon | 30 | +12 to Intelligence |
| Greater Resolve Rune | armour | 30 | +12 to Intelligence |
| Greater Resolve Rune | caster | 30 | +12 to Intelligence |
| Greater Resolve Rune | wand | 30 | +50 to maximum Energy Shield |
| Greater Resolve Rune | staff | 30 | +50 to maximum Energy Shield |
| Greater Robust Rune | weapon | 30 | +12 to Strength |
| Greater Robust Rune | armour | 30 | +12 to Strength |
| Greater Robust Rune | caster | 30 | +12 to Strength |
| Greater Robust Rune | wand | 30 | +100 to Armour |
| Greater Robust Rune | staff | 30 | +100 to Armour |
| Greater Rune of Alacrity | weapon | 0 | 8% increased Skill Speed |
| Greater Rune of Alacrity | armour | 0 | Debuffs on you expire 8% faster |
| Greater Rune of Leadership | weapon | 0 | Minions Gain 10% of their Physical Damage as Extra Lightning Damage |
| Greater Rune of Leadership | armour | 0 | Minions take 10% of Physical Damage as Lightning Damage |
| Greater Rune of Nobility | weapon | 0 | Attacks with this Weapon have 10% chance to inflict Exposure |
| Greater Rune of Nobility | armour | 0 | 10% reduced effect of Shock on you |
| Greater Rune of Tithing | weapon | 0 | Meta Skills gain 10% increased Energy |
| Greater Rune of Tithing | armour | 0 | 1 to 100 Lightning Thorns damage |
| Greater Stone Rune | weapon | 30 | Causes 40% increased Stun Buildup |
| Greater Stone Rune | wand | 30 | Add 14% of maximum Energy Shield to your Stun Threshold |
| Greater Stone Rune | staff | 30 | Add 14% of maximum Energy Shield to your Stun Threshold |
| Greater Stone Rune | armour | 30 | +110 to Stun and Ailment Threshold |
| Greater Storm Rune | weapon | 30 | Adds 1 to 30 Lightning Damage |
| Greater Storm Rune | wand | 30 | Gain 16% of Damage as Extra Lightning Damage |
| Greater Storm Rune | staff | 30 | Gain 16% of Damage as Extra Lightning Damage |
| Greater Storm Rune | armour | 30 | +18% to Lightning Resistance |
| Greater Tempered Rune | weapon | 30 | Adds 9 to 12 Physical Damage |
| Greater Tempered Rune | armour | 30 | 31 to 52 Physical Thorns damage |
| Greater Vision Rune | weapon | 30 | +120 to Accuracy Rating |
| Greater Vision Rune | wand | 30 | 24% increased Critical Hit Chance for Spells |
| Greater Vision Rune | staff | 30 | 24% increased Critical Hit Chance for Spells |
| Greater Vision Rune | armour | 30 | 16% increased Life and Mana Recovery from Flasks |
| Greater Ward Rune | armour | 30 | +25 to maximum Runic Ward |
| Hedgewitch Assandra's Rune of Wisdom | wand | 50 | +1 to Level of all Spell Skills |
| Hedgewitch Assandra's Rune of Wisdom | staff | 50 | +1 to Level of all Spell Skills |
| Inspiration Rune | weapon | 15 | Gain 20 Mana per enemy killed |
| Inspiration Rune | wand | 15 | 25% increased Mana Regeneration Rate |
| Inspiration Rune | staff | 15 | 25% increased Mana Regeneration Rate |
| Inspiration Rune | armour | 15 | 15% increased Mana Regeneration Rate |
| Ire of Aldur | weapon | 0 | Transforms all Fire and Cold modifiers on the item into equivalent Lightning modifiers |
| Ire of Aldur | caster | 0 | Transforms all Fire and Cold modifiers on the item into equivalent Lightning modifiers |
| Iron Rune | weapon | 15 | 16% increased Physical Damage |
| Iron Rune | wand | 15 | 40% increased Spell Damage |
| Iron Rune | staff | 15 | 40% increased Spell Damage |
| Iron Rune | armour | 15 | 16% increased Armour, Evasion and Energy Shield |
| Katla's Gloom | gloves | 0 | Can roll Decay modifiers |
| Kolr's Hunt | gloves | 0 | Can roll Marksman modifiers |
| Lady Hestra's Rune of Winter | weapon | 50 | Adds 19 to 28 Cold Damage against Chilled Enemies |
| Legacy of Adonia's Ego | wand | 65 | +1 to Maximum Power Charges |
| Legacy of Aegis Aurora | targe | 65 | +5% Chance to Block |
| Legacy of Aegis Aurora | buckler | 65 | +5% Chance to Block |
| Legacy of Aegis Aurora | crest shield | 65 | +5% Chance to Block |
| Legacy of Aegis Aurora | tower shield | 65 | +5% Chance to Block |
| Legacy of Alkem Eira | targe | 65 | 30% of damage Blocked is Recouped as Mana |
| Legacy of Alkem Eira | buckler | 65 | 30% of damage Blocked is Recouped as Mana |
| Legacy of Alkem Eira | crest shield | 65 | 30% of damage Blocked is Recouped as Mana |
| Legacy of Alkem Eira | tower shield | 65 | 30% of damage Blocked is Recouped as Mana |
| Legacy of Amor Mandragora | talisman | 65 | Gain 1 Druidic Prowess for every 20 total Rage spent |
| Legacy of Ashrend | body armour | 65 | Cannot be Ignited / -10 Physical Damage taken from Attack Hits |
| Legacy of Blackbraid | body armour | 65 | +50% of Armour also applies to Elemental Damage |
| Legacy of Bluetongue | one hand sword | 65 | 75% increased Damage while on Low Mana |
| Legacy of Brain Rattler | two hand mace | 65 | All damage with this Weapon causes Electrocution buildup |
| Legacy of Bramblejack | body armour | 65 | 250% of Melee Physical Damage taken reflected to Attacker |
| Legacy of Briarpatch | boots | 65 | +15% to Thorns Critical Hit Chance |
| Legacy of Briskwrap | body armour | 65 | Gain Deflection Rating equal to 30% of Evasion Rating |
| Legacy of Bristleboar | body armour | 65 | Every Rage also grants 1 Life Regeneration per second / Gain 5 Rage when Hit by an Enemy |
| Legacy of Brynhand's Mark | one hand mace | 65 | Causes Double Stun Buildup |
| Legacy of Bushwhack | boots | 65 | Physical Damage is Pinning |
| Legacy of Candlemaker | gloves | 65 | 40% increased Fire Damage / Flammability Magnitude is doubled |
| Legacy of Chernobog's Pillar | targe | 65 | Gain 1% of damage as Fire damage per 2% Chance to Block |
| Legacy of Chernobog's Pillar | buckler | 65 | Gain 1% of damage as Fire damage per 2% Chance to Block |
| Legacy of Chernobog's Pillar | crest shield | 65 | Gain 1% of damage as Fire damage per 2% Chance to Block |
| Legacy of Chernobog's Pillar | tower shield | 65 | Gain 1% of damage as Fire damage per 2% Chance to Block |
| Legacy of Crown of Thorns | helmet | 65 | Pain Attunement |
| Legacy of Cursecarver | wand | 65 | +3 to Level of all Curse Skills |
| Legacy of Deathblow | gloves | 65 | Culling Strike |
| Legacy of Deidbell | helmet | 65 | Warcries Explode Corpses dealing 10% of their Life as Physical Damage |
| Legacy of Dionadair | targe | 65 | Stun Threshold is Doubled while Blocking |
| Legacy of Dionadair | buckler | 65 | Stun Threshold is Doubled while Blocking |
| Legacy of Dionadair | crest shield | 65 | Stun Threshold is Doubled while Blocking |
| Legacy of Dionadair | tower shield | 65 | Stun Threshold is Doubled while Blocking |
| Legacy of Duality | quarterstaff | 65 | Gain 250 Guard for 0.5 seconds per Combo expended when using Skills |
| Legacy of Dunkelhalt | buckler | 65 | 50% increased Parried Debuff Magnitude |
| Legacy of Dusk Vigil | staff | 65 | Gain 30% of Physical Damage as Extra Fire Damage |
| Legacy of Edyrn's Tusks | body armour | 65 | 120 to 160 Physical Thorns damage |
| Legacy of Elevore | helmet | 65 | Use a Random Charm when you Deflect a Hit |
| Legacy of Erian's Cobble | helmet | 65 | +30 to Accuracy Rating / +10 to maximum Life / +10 to maximum Mana / 10% increased Rarity of Items found / 10% increased Critical Hit Chance / +5 to all Attributes / +5% to all Elemental Resistances / 3 Life Regeneration per second |
| Legacy of Ervig's Cane | staff | 65 | Enemies you Heavy Stun are permanently Crushed |
| Legacy of Eyes of the Runefather | targe | 65 | Off-hand Hits inflict Runefather's Challenge |
| Legacy of Eyes of the Runefather | buckler | 65 | Off-hand Hits inflict Runefather's Challenge |
| Legacy of Eyes of the Runefather | crest shield | 65 | Off-hand Hits inflict Runefather's Challenge |
| Legacy of Eyes of the Runefather | tower shield | 65 | Off-hand Hits inflict Runefather's Challenge |
| Legacy of Ezomyte Peak | helmet | 65 | 15% increased Area of Effect / Unwavering Stance |
| Legacy of Facebreaker | gloves | 65 | +1 to Armour per Strength |
| Legacy of Foxshade | body armour | 65 | 10% increased Movement Speed when on Full Life / 100% increased Evasion Rating when on Full Life |
| Legacy of Gatecrasher | crossbow | 65 | Physical Damage from Hits also Contributes to Shock Chance |
| Legacy of Greentusk | one hand sword | 65 | Parried Debuff lasts for an additional +1 second |
| Legacy of Greymake | helmet | 65 | +50 to all Attributes |
| Legacy of Hoghunt | two hand mace | 65 | +3% to Critical Hit Chance / Maim on Critical Hit |
| Legacy of Horns of Brynden | helmet | 65 | Gain 1 Rage on Melee Hit / Every Rage also grants 1% increased Armour |
| Legacy of Hrimnor's Hymn | two hand mace | 65 | 40% Surpassing chance for Slam Skills you use yourself to cause an Aftershock |
| Legacy of Ironbound | bow | 65 | Hits with this weapon have 1 to 3 Added Physical Damage per 1% Block Chance |
| Legacy of Keeper of the Arc | helmet | 65 | Runic Influx |
| Legacy of Kingsguard | body armour | 65 | Recover 5% of maximum Life for each Endurance Charge consumed |
| Legacy of Legionstride | boots | 65 | +10% to Block chance |
| Legacy of Lifesprig | wand | 65 | After spending 200 mana your next Plant skill will be Overgrown |
| Legacy of Mjolner | one hand mace | 65 | +200 Intelligence Requirement / +3 to Level of all Lightning Skills |
| Legacy of Northpaw | gloves | 65 | Base Critical Hit Chance for Attacks with Weapons is 7% |
| Legacy of Oaksworn | targe | 65 | 50% increased Life Regeneration rate |
| Legacy of Oaksworn | buckler | 65 | 50% increased Life Regeneration rate |
| Legacy of Oaksworn | crest shield | 65 | 50% increased Life Regeneration rate |
| Legacy of Oaksworn | tower shield | 65 | 50% increased Life Regeneration rate |
| Legacy of Obern's Bastion | boots | 65 | 200% increased Stun Recovery |
| Legacy of Olrovasara | one hand mace | 65 | On Hitting an enemy, gains maximum added Lightning damage equal to / the enemy's Power for 20 seconds, up to a total of 120 |
| Legacy of Quill Rain | bow | 65 | 50% increased Attack Speed / 20% less Attack Damage |
| Legacy of Redbeak | one hand sword | 65 | 75% increased Damage while on Low Life |
| Legacy of Rondel de Ezo | buckler | 65 | Curse Enemies with Enfeeble on Block |
| Legacy of Runeseeker's Call | wand | 65 | 65% increased effect of Socketed Runes |
| Legacy of Serle's Grit | one hand mace | 65 | Maximum Quality is 40% |
| Legacy of Seske's Spoon | dagger | 65 | Hits Daze enemies that are on full life |
| Legacy of Shiversting | two hand sword | 65 | Cannot be Frozen |
| Legacy of Spiteful Floret | talisman | 65 | Every 5 Rage also grants 5% of Damage taken Recouped as Life |
| Legacy of Starkonja's Head | helmet | 65 | 100% increased Global Evasion Rating when on Low Life / 5% of Damage from Hits is taken from your Damageable Companion's Life before you |
| Legacy of Svalinn | targe | 65 | Chance to Block Damage is Lucky / You take 20% of damage from Blocked Hits |
| Legacy of Svalinn | buckler | 65 | Chance to Block Damage is Lucky / You take 20% of damage from Blocked Hits |
| Legacy of Svalinn | crest shield | 65 | Chance to Block Damage is Lucky / You take 20% of damage from Blocked Hits |
| Legacy of Svalinn | tower shield | 65 | Chance to Block Damage is Lucky / You take 20% of damage from Blocked Hits |
| Legacy of The Blood Thorn | quarterstaff | 65 | Adds 10 to 17 Physical Damage |
| Legacy of The Fallen Formation | body armour | 65 | Allies in your Presence Regenerate Life equal to 2% of your maximum Life per second / Allies in your Presence Regenerate Mana equal to 2% of your maximum Mana per second |
| Legacy of The Knight-errant | boots | 65 | Iron Reflexes |
| Legacy of The Sentry | quarterstaff | 65 | Adds 23 to 34 Fire damage to Attacks / 100% increased Flammability Magnitude |
| Legacy of The Smiling Knight | helmet | 65 | 50% chance to Aggravate Bleeding on targets you Critically Hit with Attacks |
| Legacy of The Unleashed | body armour | 65 | 20% of Damage taken from Hits bypasses Energy Shield if Energy Shield is below half |
| Legacy of The Vile Knight | helmet | 65 | Deal 4% increased Damage with Hits to Rare or Unique Enemies for each second they've ever been in your Presence, up to a maximum of 200% |
| Legacy of Trampletoe | boots | 65 | Deal 10% of Overkill damage to enemies within 2 metres of the enemy killed |
| Legacy of Trenchtimbre | one hand mace | 65 | Increases and Reductions to Minion Attack Speed also affect you |
| Legacy of Twisted Empyrean | two hand mace | 65 | Attacks with this Weapon have Added Cold Damage equal to 6% to 10% of maximum Mana |
| Legacy of Tyranny's Grip | spear | 65 | Strikes deal Splash Damage |
| Legacy of Wanderlust | boots | 65 | 66% reduced Slowing Potency of Debuffs on You |
| Legacy of Wings of Caelyn | helmet | 65 | Gain 1 Rage on Melee Hit / Every Rage also grants 1% increased Stun Threshold |
| Legacy of Winter's Bite | dagger | 65 | Treat Cold Damage as though it was Physical for determining Impale Magnitude |
| Legacy of Wulfsbane | targe | 65 | Intimidate Enemies on Block for 8 seconds |
| Legacy of Wulfsbane | buckler | 65 | Intimidate Enemies on Block for 8 seconds |
| Legacy of Wulfsbane | crest shield | 65 | Intimidate Enemies on Block for 8 seconds |
| Legacy of Wulfsbane | tower shield | 65 | Intimidate Enemies on Block for 8 seconds |
| Lesser Adept Rune | weapon | 0 | +6 to Dexterity |
| Lesser Adept Rune | armour | 0 | +6 to Dexterity |
| Lesser Adept Rune | caster | 0 | +6 to Dexterity |
| Lesser Adept Rune | wand | 0 | +80 to Evasion Rating |
| Lesser Adept Rune | staff | 0 | +80 to Evasion Rating |
| Lesser Body Rune | weapon | 0 | Leeches 5% of Physical Damage as Life |
| Lesser Body Rune | wand | 0 | +30 to maximum Energy Shield |
| Lesser Body Rune | staff | 0 | +30 to maximum Energy Shield |
| Lesser Body Rune | armour | 0 | +30 to maximum Life |
| Lesser Charging Rune | armour | 0 | 8% increased Runic Ward Regeneration Rate |
| Lesser Desert Rune | weapon | 0 | Adds 4 to 6 Fire Damage |
| Lesser Desert Rune | wand | 0 | Gain 12% of Damage as Extra Fire Damage |
| Lesser Desert Rune | staff | 0 | Gain 12% of Damage as Extra Fire Damage |
| Lesser Desert Rune | armour | 0 | +10% to Fire Resistance |
| Lesser Glacial Rune | weapon | 0 | Adds 3 to 5 Cold Damage |
| Lesser Glacial Rune | wand | 0 | Gain 12% of Damage as Extra Cold Damage |
| Lesser Glacial Rune | staff | 0 | Gain 12% of Damage as Extra Cold Damage |
| Lesser Glacial Rune | armour | 0 | +10% to Cold Resistance |
| Lesser Inspiration Rune | weapon | 0 | Gain 10 Mana per enemy killed |
| Lesser Inspiration Rune | wand | 0 | 20% increased Mana Regeneration Rate |
| Lesser Inspiration Rune | staff | 0 | 20% increased Mana Regeneration Rate |
| Lesser Inspiration Rune | armour | 0 | 12% increased Mana Regeneration Rate |
| Lesser Iron Rune | weapon | 0 | 14% increased Physical Damage |
| Lesser Iron Rune | wand | 0 | 25% increased Spell Damage |
| Lesser Iron Rune | staff | 0 | 25% increased Spell Damage |
| Lesser Iron Rune | armour | 0 | 14% increased Armour, Evasion and Energy Shield |
| Lesser Mind Rune | weapon | 0 | Leeches 5% of Physical Damage as Mana |
| Lesser Mind Rune | wand | 0 | +45 to maximum Mana |
| Lesser Mind Rune | staff | 0 | +45 to maximum Mana |
| Lesser Mind Rune | armour | 0 | +20 to maximum Mana |
| Lesser Rebirth Rune | weapon | 0 | Gain 15 Life per enemy killed |
| Lesser Rebirth Rune | wand | 0 | 6% increased Energy Shield Recharge Rate |
| Lesser Rebirth Rune | staff | 0 | 6% increased Energy Shield Recharge Rate |
| Lesser Rebirth Rune | armour | 0 | Regenerate 0.35% of maximum Life per second |
| Lesser Resolve Rune | weapon | 0 | +6 to Intelligence |
| Lesser Resolve Rune | armour | 0 | +6 to Intelligence |
| Lesser Resolve Rune | caster | 0 | +6 to Intelligence |
| Lesser Resolve Rune | wand | 0 | +50 to maximum Energy Shield |
| Lesser Resolve Rune | staff | 0 | +50 to maximum Energy Shield |
| Lesser Robust Rune | weapon | 0 | +6 to Strength |
| Lesser Robust Rune | armour | 0 | +6 to Strength |
| Lesser Robust Rune | caster | 0 | +6 to Strength |
| Lesser Robust Rune | wand | 0 | +100 to Armour |
| Lesser Robust Rune | staff | 0 | +100 to Armour |
| Lesser Stone Rune | weapon | 0 | Causes 20% increased Stun Buildup |
| Lesser Stone Rune | wand | 0 | Add 10% of maximum Energy Shield to your Stun Threshold |
| Lesser Stone Rune | staff | 0 | Add 10% of maximum Energy Shield to your Stun Threshold |
| Lesser Stone Rune | armour | 0 | +50 to Stun and Ailment Threshold |
| Lesser Storm Rune | weapon | 0 | Adds 1 to 10 Lightning Damage |
| Lesser Storm Rune | wand | 0 | Gain 12% of Damage as Extra Lightning Damage |
| Lesser Storm Rune | staff | 0 | Gain 12% of Damage as Extra Lightning Damage |
| Lesser Storm Rune | armour | 0 | +10% to Lightning Resistance |
| Lesser Tempered Rune | weapon | 0 | Adds 3 to 4 Physical Damage |
| Lesser Tempered Rune | armour | 0 | 6 to 9 Physical Thorns damage |
| Lesser Vision Rune | weapon | 0 | +60 to Accuracy Rating |
| Lesser Vision Rune | wand | 0 | 16% increased Critical Hit Chance for Spells |
| Lesser Vision Rune | staff | 0 | 16% increased Critical Hit Chance for Spells |
| Lesser Vision Rune | armour | 0 | 8% increased Life and Mana Recovery from Flasks |
| Lesser Ward Rune | armour | 0 | +15 to maximum Runic Ward |
| Masterwork Rune | weapon | 0 | Upgrades a socketed Rune |
| Masterwork Rune | armour | 0 | Upgrades a socketed Rune |
| Masterwork Rune | caster | 0 | Upgrades a socketed Rune |
| Medved's Tending | body armour | 0 | Can roll Soul modifiers |
| Mind Rune | weapon | 15 | Leeches 6% of Physical Damage as Mana |
| Mind Rune | wand | 15 | +60 to maximum Mana |
| Mind Rune | staff | 15 | +60 to maximum Mana |
| Mind Rune | armour | 15 | +30 to maximum Mana |
| Passion of Aldur | weapon | 0 | Transforms all Cold and Lightning modifiers on the item into equivalent Fire modifiers |
| Passion of Aldur | caster | 0 | Transforms all Cold and Lightning modifiers on the item into equivalent Fire modifiers |
| Perfect Adept Rune | weapon | 50 | +15 to Dexterity |
| Perfect Adept Rune | armour | 50 | +15 to Dexterity |
| Perfect Adept Rune | caster | 50 | +15 to Dexterity |
| Perfect Adept Rune | wand | 50 | +80 to Evasion Rating |
| Perfect Adept Rune | staff | 50 | +80 to Evasion Rating |
| Perfect Body Rune | weapon | 50 | Leeches 8% of Physical Damage as Life |
| Perfect Body Rune | wand | 50 | +75 to maximum Energy Shield |
| Perfect Body Rune | staff | 50 | +75 to maximum Energy Shield |
| Perfect Body Rune | armour | 50 | +90 to maximum Life |
| Perfect Charging Rune | armour | 50 | 20% increased Runic Ward Regeneration Rate |
| Perfect Desert Rune | weapon | 50 | Adds 17 to 20 Fire Damage |
| Perfect Desert Rune | wand | 50 | Gain 18% of Damage as Extra Fire Damage |
| Perfect Desert Rune | staff | 50 | Gain 18% of Damage as Extra Fire Damage |
| Perfect Desert Rune | armour | 50 | +22% to Fire Resistance |
| Perfect Glacial Rune | weapon | 50 | Adds 16 to 20 Cold Damage |
| Perfect Glacial Rune | wand | 50 | Gain 18% of Damage as Extra Cold Damage |
| Perfect Glacial Rune | staff | 50 | Gain 18% of Damage as Extra Cold Damage |
| Perfect Glacial Rune | armour | 50 | +22% to Cold Resistance |
| Perfect Inspiration Rune | weapon | 50 | Gain 40 Mana per enemy killed |
| Perfect Inspiration Rune | wand | 50 | 35% increased Mana Regeneration Rate |
| Perfect Inspiration Rune | staff | 50 | 35% increased Mana Regeneration Rate |
| Perfect Inspiration Rune | armour | 50 | 21% increased Mana Regeneration Rate |
| Perfect Iron Rune | weapon | 50 | 20% increased Physical Damage |
| Perfect Iron Rune | wand | 50 | 60% increased Spell Damage |
| Perfect Iron Rune | staff | 50 | 60% increased Spell Damage |
| Perfect Iron Rune | armour | 50 | 20% increased Armour, Evasion and Energy Shield |
| Perfect Mind Rune | weapon | 50 | Leeches 8% of Physical Damage as Mana |
| Perfect Mind Rune | wand | 50 | +90 to maximum Mana |
| Perfect Mind Rune | staff | 50 | +90 to maximum Mana |
| Perfect Mind Rune | armour | 50 | +50 to maximum Mana |
| Perfect Rebirth Rune | weapon | 50 | Gain 45 Life per enemy killed |
| Perfect Rebirth Rune | wand | 50 | 12% increased Energy Shield Recharge Rate |
| Perfect Rebirth Rune | staff | 50 | 12% increased Energy Shield Recharge Rate |
| Perfect Rebirth Rune | armour | 50 | Regenerate 0.5% of maximum Life per second |
| Perfect Resolve Rune | weapon | 50 | +15 to Intelligence |
| Perfect Resolve Rune | armour | 50 | +15 to Intelligence |
| Perfect Resolve Rune | caster | 50 | +15 to Intelligence |
| Perfect Resolve Rune | wand | 50 | +50 to maximum Energy Shield |
| Perfect Resolve Rune | staff | 50 | +50 to maximum Energy Shield |
| Perfect Robust Rune | weapon | 50 | +15 to Strength |
| Perfect Robust Rune | armour | 50 | +15 to Strength |
| Perfect Robust Rune | caster | 50 | +15 to Strength |
| Perfect Robust Rune | wand | 50 | +100 to Armour |
| Perfect Robust Rune | staff | 50 | +100 to Armour |
| Perfect Stone Rune | weapon | 50 | Causes 50% increased Stun Buildup |
| Perfect Stone Rune | wand | 50 | Add 16% of maximum Energy Shield to your Stun Threshold |
| Perfect Stone Rune | staff | 50 | Add 16% of maximum Energy Shield to your Stun Threshold |
| Perfect Stone Rune | armour | 50 | +140 to Stun and Ailment Threshold |
| Perfect Storm Rune | weapon | 50 | Adds 1 to 40 Lightning Damage |
| Perfect Storm Rune | wand | 50 | Gain 18% of Damage as Extra Lightning Damage |
| Perfect Storm Rune | staff | 50 | Gain 18% of Damage as Extra Lightning Damage |
| Perfect Storm Rune | armour | 50 | +22% to Lightning Resistance |
| Perfect Vision Rune | weapon | 50 | +150 to Accuracy Rating |
| Perfect Vision Rune | wand | 50 | 28% increased Critical Hit Chance for Spells |
| Perfect Vision Rune | staff | 50 | 28% increased Critical Hit Chance for Spells |
| Perfect Vision Rune | armour | 50 | 20% increased Life and Mana Recovery from Flasks |
| Perfect Ward Rune | armour | 50 | +30 to maximum Runic Ward |
| Rebirth Rune | weapon | 15 | Gain 25 Life per enemy killed |
| Rebirth Rune | wand | 15 | 8% increased Energy Shield Recharge Rate |
| Rebirth Rune | staff | 15 | 8% increased Energy Shield Recharge Rate |
| Rebirth Rune | armour | 15 | Regenerate 0.4% of maximum Life per second |
| Resolve Rune | weapon | 15 | +9 to Intelligence |
| Resolve Rune | armour | 15 | +9 to Intelligence |
| Resolve Rune | caster | 15 | +9 to Intelligence |
| Resolve Rune | wand | 15 | +50 to maximum Energy Shield |
| Resolve Rune | staff | 15 | +50 to maximum Energy Shield |
| Robust Rune | weapon | 15 | +9 to Strength |
| Robust Rune | armour | 15 | +9 to Strength |
| Robust Rune | caster | 15 | +9 to Strength |
| Robust Rune | wand | 15 | +100 to Armour |
| Robust Rune | staff | 15 | +100 to Armour |
| Rune of Accumulation | gloves | 15 | Gain 3 Life per Enemy Hit with Attacks / Gain 1 Mana per Enemy Hit with Attacks |
| Rune of Accumulation | crossbow | 15 | On Hitting an enemy, gains maximum added Cold damage equal to the enemy's Power for 20 seconds, up to a total of 32 |
| Rune of Accumulation | bow | 15 | On Hitting an enemy, gains maximum added Cold damage equal to the enemy's Power for 20 seconds, up to a total of 32 |
| Rune of Accumulation | spear | 15 | On Hitting an enemy, gains maximum added Cold damage equal to the enemy's Power for 20 seconds, up to a total of 32 |
| Rune of Confrontation | quarterstaff | 15 | Gain 4 Rage on Melee Hit / -10 to Maximum Rage |
| Rune of Confrontation | spear | 15 | Gain 4 Rage on Melee Hit / -10 to Maximum Rage |
| Rune of Consistency | helmet | 15 | 200% increased Critical Hit Chance / You have no Critical Damage Bonus |
| Rune of Consistency | caster | 15 | 50% increased Spell Damage while your Companion is in your Presence |
| Rune of Culmination | gloves | 15 | 50% chance to build an additional Combo on Hit |
| Rune of Culmination | one hand mace | 15 | Rolls only the minimum or maximum Damage value for Physical Damage |
| Rune of Culmination | quarterstaff | 15 | Rolls only the minimum or maximum Damage value for Physical Damage |
| Rune of Foundations | body armour | 15 | +30 to Armour / +30 to Evasion Rating / +10 to maximum Energy Shield |
| Rune of Liberation | weapon | 15 | +1 Charm Slot |
| Rune of Liberation | caster | 15 | +1 Charm Slot |
| Rune of Liberation | boots | 15 | +0.3 metres to Dodge Roll distance |
| Rune of Reach | helmet | 15 | Remnants you create have 15% increased effect |
| Rune of Reach | wand | 15 | Remnants you create have 25% reduced effect / Remnants can be collected from 50% further away |
| Rune of Reach | staff | 15 | Remnants you create have 25% reduced effect / Remnants can be collected from 50% further away |
| Rune of Renown | gloves | 15 | 50% increased Glory generation |
| Rune of Renown | caster | 15 | Archon recovery period expires 30% faster |
| Rune of Vital Flame | one hand mace | 15 | Adds 13 to 16 Fire Damage / 15% of Skill Mana Costs Converted to Life Costs |
| Rune of Vital Flame | two hand mace | 15 | Adds 13 to 16 Fire Damage / 15% of Skill Mana Costs Converted to Life Costs |
| Rune of Vital Flame | talisman | 15 | Adds 13 to 16 Fire Damage / 15% of Skill Mana Costs Converted to Life Costs |
| Rune of Vitality | weapon | 15 | +80 to maximum Life |
| Rune of Vitality | caster | 15 | +80 to maximum Life |
| Rune of Vitality | targe | 15 | Recover 15 Life when you Block |
| Rune of Vitality | buckler | 15 | Recover 15 Life when you Block |
| Rune of Vitality | crest shield | 15 | Recover 15 Life when you Block |
| Rune of Vitality | tower shield | 15 | Recover 15 Life when you Block |
| Rune of the Blossom | body armour | 15 | +50 to Spirit / -1 to Spirit per 2 Levels |
| Rune of the Hunt | boots | 15 | 8% increased Movement Speed while Sprinting |
| Rune of the Hunt | sceptre | 15 | Companions deal 30% increased Damage |
| Rune of the Prism | body armour | 15 | -10% to all Maximum Elemental Resistances / +20% to all Elemental Resistances |
| Saqawal's Rune of Erosion | helmet | 50 | 25% increased Exposure Effect |
| Saqawal's Rune of Memory | helmet | 50 | 2% increased Experience gain |
| Saqawal's Rune of the Sky | weapon | 50 | Gain 5% of Damage as Extra Damage of all Elements |
| Saqawal's Rune of the Sky | wand | 50 | Gain 7% of Damage as Extra Damage of all Elements |
| Saqawal's Rune of the Sky | staff | 50 | Gain 7% of Damage as Extra Damage of all Elements |
| Serle's Triumph | weapon | 0 | +1 Suffix Modifier allowed |
| Serle's Triumph | armour | 0 | +1 Suffix Modifier allowed |
| Serle's Triumph | caster | 0 | +1 Suffix Modifier allowed |
| Stone Rune | weapon | 15 | Causes 30% increased Stun Buildup |
| Stone Rune | wand | 15 | Add 12% of maximum Energy Shield to your Stun Threshold |
| Stone Rune | staff | 15 | Add 12% of maximum Energy Shield to your Stun Threshold |
| Stone Rune | armour | 15 | +80 to Stun and Ailment Threshold |
| Storm Rune | weapon | 15 | Adds 1 to 20 Lightning Damage |
| Storm Rune | wand | 15 | Gain 14% of Damage as Extra Lightning Damage |
| Storm Rune | staff | 15 | Gain 14% of Damage as Extra Lightning Damage |
| Storm Rune | armour | 15 | +14% to Lightning Resistance |
| Tempered Rune | weapon | 15 | Adds 6 to 9 Physical Damage |
| Tempered Rune | armour | 15 | 14 to 21 Physical Thorns damage |
| Thane Girt's Rune of Wildness | wand | 50 | 25% chance for Spell Skills to fire 2 additional Projectiles |
| Thane Girt's Rune of Wildness | staff | 50 | 25% chance for Spell Skills to fire 2 additional Projectiles |
| Thane Grannell's Rune of Mastery | gloves | 50 | 30% increased Magnitude of Non-Damaging Ailments you inflict |
| Thane Leld's Rune of Spring | weapon | 50 | Adds 1 to 60 Lightning Damage against Shocked Enemies |
| Thane Myrk's Rune of Summer | weapon | 50 | Adds 23 to 34 Fire Damage to Attacks against Ignited Enemies |
| The Greatwolf's Rune of Claws | gloves | 50 | Adds 5 to 12 Physical Damage to Attacks |
| The Greatwolf's Rune of Willpower | body armour | 50 | 15% of Damage is taken from Mana before Life |
| Thrud's Might | weapon | 0 | Can roll Destruction modifiers |
| Thrud's Might | caster | 0 | Can roll Destruction modifiers |
| Uhtred's Sidereus | boots | 0 | Can roll Chronomancy modifiers |
| Vision Rune | weapon | 15 | +90 to Accuracy Rating |
| Vision Rune | wand | 15 | 20% increased Critical Hit Chance for Spells |
| Vision Rune | staff | 15 | 20% increased Critical Hit Chance for Spells |
| Vision Rune | armour | 15 | 12% increased Life and Mana Recovery from Flasks |
| Vorana's Carnage | helmet | 0 | Can roll Berserking modifiers |
| Ward Rune | armour | 15 | +20 to maximum Runic Ward |
| Warding Rune of Annihilation | weapon | 30 | Attacks spend 5% of your maximum Runic Ward if possible to gain that much added Physical damage |
| Warding Rune of Armature | weapon | 45 | Gain maximum Runic Ward equal to 15% of this Weapon's maximum damage |
| Warding Rune of Bodyguards | sceptre | 45 | Minions in your Presence have Onslaught while you are on Low Runic Ward |
| Warding Rune of Courage | helmet | 15 | 25% increased Armour and Evasion Rating while on Low Runic Ward |
| Warding Rune of Desperation | wand | 15 | Spell damage Penetrates 25% of enemy Elemental Resistances while on Low Runic Ward |
| Warding Rune of Desperation | staff | 15 | Spell damage Penetrates 25% of enemy Elemental Resistances while on Low Runic Ward |
| Warding Rune of Disintegration | weapon | 15 | Attacks Break Armour equal to 15% of maximum Runic Ward |
| Warding Rune of Equinox | caster | 45 | 60% less Mana Regeneration Rate / Mana Recovery from Regeneration is also applied to Runic Ward |
| Warding Rune of Glancing | body armour | 30 | +3 to Deflection Rating per 10 maximum Runic Ward |
| Warding Rune of Heart | body armour | 30 | Gain 5% of maximum Life as Extra maximum Runic Ward |
| Warding Rune of Hollowing | caster | 45 | Gain 15% of maximum Life as Extra maximum Runic Ward / 15% less maximum Life |
| Warding Rune of Nourishment | armour | 15 | 15% Life Recovery from Flasks also applies to Runic Ward |
| Warding Rune of Obsession | wand | 45 | All damage taken bypasses Runic Ward / Runic Ward Regeneration Rate is doubled |
| Warding Rune of Protection | armour | 15 | Every 4 seconds, gain Guard equal to 20% of maximum Runic Ward for 2 seconds |
| Warding Rune of Reinforcement | armour | 15 | 20% increased Runic Ward |
| Warding Rune of Salvaging | sceptre | 30 | Recover 3% of maximum Runic Ward when one of your Reviving Minions is Killed |
| Warding Rune of Stability | targe | 30 | +4 to Stun Threshold per 10 maximum Runic Ward |
| Warding Rune of Stability | buckler | 30 | +4 to Stun Threshold per 10 maximum Runic Ward |
| Warding Rune of Stability | crest shield | 30 | +4 to Stun Threshold per 10 maximum Runic Ward |
| Warding Rune of Stability | tower shield | 30 | +4 to Stun Threshold per 10 maximum Runic Ward |
| Warding Rune of Symbiosis | boots | 30 | 1% increased Energy Shield Recharge Rate per 30 maximum Runic Ward |

## SoulCore

| Name | Slot | Level req | Effect |
|---|---|---|---|
| Atmohua's Soul Core of Retreat | body armour | 50 | 40% increased Energy Shield from Equipped Focus |
| Atmohua's Soul Core of Retreat | focus | 50 | 30% increased Energy Shield from Equipped Body Armour |
| Atziri's Soul Core of Alacrity | gloves | 50 | 1% increased Skill Speed for each Corrupted Item Equipped / Corrupting will always result in change |
| Atziri's Soul Core of Devotion | helmet | 50 | 1% increased Spirit for each Corrupted Item Equipped / Corrupting will always result in change |
| Atziri's Soul Core of Inoculation | boots | 50 | +2% to Chaos Resistance for each Corrupted Item Equipped / Corrupting will always result in change |
| Atziri's Soul Core of Vitality | body armour | 50 | 1% increased Maximum Life for each Corrupted Item Equipped / Corrupting will always result in change |
| Cholotl's Soul Core of War | bow | 50 | Projectiles have 20% chance to Chain an additional time from terrain |
| Citaqualotl's Soul Core of Foulness | weapon | 50 | Adds 19 to 29 Chaos damage |
| Citaqualotl's Thesis | body armour | 60 | You Recoup 50% of Damage taken by your Offerings as Life |
| Citaqualotl's Thesis | gloves | 60 | One of your Persistent Minions revives when an Offering expires |
| Citaqualotl's Thesis | boots | 60 | Sacrifice 10% of maximum Life to gain that much Guard when you Dodge Roll |
| Estazunti's Soul Core of Convalescence | boots | 50 | 15% increased speed of Recoup Effects |
| Estazunti's Soul Core of Convalescence | helmet | 50 | 10% of Damage taken Recouped as Life |
| Guatelitzi's Soul Core of Endurance | weapon | 50 | 50% chance when you gain an Endurance Charge to gain an additional Endurance Charge |
| Guatelitzi's Soul Core of Endurance | wand | 50 | 50% chance when you gain an Endurance Charge to gain an additional Endurance Charge |
| Guatelitzi's Soul Core of Endurance | staff | 50 | 50% chance when you gain an Endurance Charge to gain an additional Endurance Charge |
| Guatelitzi's Thesis | helmet | 60 | Gain Armour equal to 35% of Life Lost from Hits in the past 8 seconds |
| Guatelitzi's Thesis | body armour | 60 | 10% of Physical Damage prevented Recouped as Life |
| Guatelitzi's Thesis | boots | 60 | Lose 5% of maximum Life per second while Sprinting / 25% increased Movement Speed while Sprinting |
| Hayoxi's Soul Core of Heatproofing | helmet | 50 | +40% of Armour also applies to Cold Damage |
| Jiquani's Soul Core of Abundance | weapon | 50 | +1 to Level of all Plant Skill Gems |
| Jiquani's Soul Core of Abundance | caster | 50 | +1 to Level of all Plant Skill Gems |
| Jiquani's Soul Core of Automation | weapon | 50 | +1 to Level of all Totem Skill Gems |
| Jiquani's Soul Core of Automation | caster | 50 | +1 to Level of all Totem Skill Gems |
| Jiquani's Soul Core of Malediction | weapon | 50 | +1 to Level of all Curse Skills |
| Jiquani's Soul Core of Malediction | caster | 50 | +1 to Level of all Curse Skills |
| Jiquani's Soul Core of Munitions | weapon | 50 | +1 to Level of all Grenade Skill Gems |
| Jiquani's Soul Core of Munitions | caster | 50 | +1 to Level of all Grenade Skill Gems |
| Jiquani's Soul Core of Quaking | weapon | 50 | +1 to Level of all Slam Skill Gems |
| Jiquani's Soul Core of Quaking | caster | 50 | +1 to Level of all Slam Skill Gems |
| Jiquani's Soul Core of Radiance | weapon | 50 | +1 to Level of all Herald Skill Gems |
| Jiquani's Soul Core of Radiance | caster | 50 | +1 to Level of all Herald Skill Gems |
| Jiquani's Soul Core of Rallying | weapon | 50 | +1 to Level of all Warcry Skill Gems |
| Jiquani's Soul Core of Rallying | caster | 50 | +1 to Level of all Warcry Skill Gems |
| Jiquani's Soul Core of Rippling | weapon | 50 | +1 to Level of all Nova Skill Gems |
| Jiquani's Soul Core of Rippling | caster | 50 | +1 to Level of all Nova Skill Gems |
| Jiquani's Soul Core of Severing | weapon | 50 | +1 to Level of all Strike Skill Gems |
| Jiquani's Soul Core of Severing | caster | 50 | +1 to Level of all Strike Skill Gems |
| Jiquani's Soul Core of Snares | weapon | 50 | +1 to Level of all Hazard Skill Gems |
| Jiquani's Soul Core of Snares | caster | 50 | +1 to Level of all Hazard Skill Gems |
| Jiquani's Soul Core of Squalls | weapon | 50 | +1 to Level of all Wind Skill Gems |
| Jiquani's Soul Core of Squalls | caster | 50 | +1 to Level of all Wind Skill Gems |
| Jiquani's Soul Core of Targeting | weapon | 50 | +1 to Level of all Mark Skills |
| Jiquani's Soul Core of Targeting | caster | 50 | +1 to Level of all Mark Skills |
| Jiquani's Soul Core of Thundering | weapon | 50 | +1 to Level of all Storm Skill Gems |
| Jiquani's Soul Core of Thundering | caster | 50 | +1 to Level of all Storm Skill Gems |
| Jiquani's Thesis | helmet | 60 | +1 to maximum Mana per 3 Item Armour on Equipped Helmet |
| Jiquani's Thesis | gloves | 60 | Energy Shield Recharge starts after spending a total of /  2000 Mana, no more than once every 2 seconds |
| Jiquani's Thesis | boots | 60 | Increases and Reductions to Movement Speed also /  apply to Energy Shield Recharge Rate |
| Opiloti's Soul Core of Assault | weapon | 50 | 50% chance when you gain a Frenzy Charge to gain an additional Frenzy Charge |
| Opiloti's Soul Core of Assault | wand | 50 | 50% chance when you gain a Frenzy Charge to gain an additional Frenzy Charge |
| Opiloti's Soul Core of Assault | staff | 50 | 50% chance when you gain a Frenzy Charge to gain an additional Frenzy Charge |
| Quipolatl's Soul Core of Flow | helmet | 50 | 8% increased Skill Effect Duration / 8% increased Cooldown Recovery Rate |
| Quipolatl's Thesis | helmet | 60 | A random Skill that requires Glory generates 50% of its maximum Glory when your Marks Activate |
| Quipolatl's Thesis | gloves | 60 | Your Energy Shield Recharge starts when your Minions are Revived by the timer |
| Quipolatl's Thesis | body armour | 60 | +75% of Armour also applies to Chaos Damage while on full Energy Shield |
| Soul Core of Atmohua | weapon | 0 | Convert 40% of Requirements to Strength |
| Soul Core of Atmohua | armour | 0 | Convert 40% of Requirements to Strength |
| Soul Core of Azcapa | weapon | 0 | +15 to Spirit |
| Soul Core of Azcapa | gloves | 0 | 10% increased Quantity of Gold Dropped by Slain Enemies |
| Soul Core of Cholotl | weapon | 0 | Convert 40% of Requirements to Dexterity |
| Soul Core of Cholotl | armour | 0 | Convert 40% of Requirements to Dexterity |
| Soul Core of Citaqualotl | weapon | 0 | 40% increased Elemental Damage with Attacks |
| Soul Core of Citaqualotl | armour | 0 | +6% to all Elemental Resistances |
| Soul Core of Jiquani | weapon | 0 | Recover 5% of maximum Life on Kill |
| Soul Core of Jiquani | body armour | 0 | 5% increased maximum Life |
| Soul Core of Opiloti | weapon | 0 | 40% increased Magnitude of Bleeding you inflict |
| Soul Core of Opiloti | helmet | 0 | 25% increased Pin Duration |
| Soul Core of Puhuarte | weapon | 0 | 40% increased Ignite Magnitude |
| Soul Core of Puhuarte | gloves | 0 | +2% to Maximum Fire Resistance |
| Soul Core of Quipolatl | weapon | 0 | 5% increased Attack Speed |
| Soul Core of Quipolatl | boots | 0 | 15% reduced Slowing Potency of Debuffs on You |
| Soul Core of Tacati | weapon | 0 | 25% increased Magnitude of Poison you inflict |
| Soul Core of Tacati | armour | 0 | +13% to Chaos Resistance |
| Soul Core of Ticaba | weapon | 0 | +5% to Critical Damage Bonus |
| Soul Core of Ticaba | body armour | 0 | Hits against you have 50% reduced Critical Damage Bonus |
| Soul Core of Ticaba | targe | 0 | Hits against you have 50% reduced Critical Damage Bonus |
| Soul Core of Ticaba | buckler | 0 | Hits against you have 50% reduced Critical Damage Bonus |
| Soul Core of Ticaba | crest shield | 0 | Hits against you have 50% reduced Critical Damage Bonus |
| Soul Core of Ticaba | tower shield | 0 | Hits against you have 50% reduced Critical Damage Bonus |
| Soul Core of Topotante | weapon | 0 | Attacks with this Weapon Penetrate 25% Elemental Resistances |
| Soul Core of Topotante | boots | 0 | 25% reduced Effect of Non-Damaging Ailments on you |
| Soul Core of Tzamoto | weapon | 0 | 60% increased Freeze Buildup |
| Soul Core of Tzamoto | helmet | 0 | +2% to Maximum Cold Resistance |
| Soul Core of Vizoma | weapon | 0 | +150 to Accuracy Rating |
| Soul Core of Vizoma | wand | 0 | 20% increased Critical Hit Chance for Spells |
| Soul Core of Vizoma | staff | 0 | 20% increased Critical Hit Chance for Spells |
| Soul Core of Xopec | weapon | 0 | 25% increased Magnitude of Shock you inflict |
| Soul Core of Xopec | boots | 0 | +2% to Maximum Lightning Resistance |
| Soul Core of Zalatl | weapon | 0 | Recover 4% of maximum Mana on Kill |
| Soul Core of Zalatl | helmet | 0 | 5% increased maximum Mana |
| Soul Core of Zantipi | weapon | 0 | Convert 40% of Requirements to Intelligence |
| Soul Core of Zantipi | armour | 0 | Convert 40% of Requirements to Intelligence |
| Tacati's Soul Core of Affliction | helmet | 50 | Enemies you Curse have -5% to Chaos Resistance |
| Topotante's Soul Core of Dampening | gloves | 50 | +40% of Armour also applies to Fire Damage |
| Tzamoto's Soul Core of Ferocity | helmet | 50 | +4 to Maximum Rage |
| Uromoti's Soul Core of Attenuation | boots | 50 | 20% increased Curse Duration / 20% increased Poison Duration |
| Xipocado's Soul Core of Dominion | wand | 50 | Minions deal 40% increased Damage with Command Skills |
| Xipocado's Soul Core of Dominion | staff | 50 | Minions deal 40% increased Damage with Command Skills |
| Xipocado's Soul Core of Dominion | sceptre | 50 | Minions deal 40% increased Damage with Command Skills |
| Xopec's Soul Core of Power | weapon | 50 | 50% chance when you gain a Power Charge to gain an additional Power Charge |
| Xopec's Soul Core of Power | wand | 50 | 50% chance when you gain a Power Charge to gain an additional Power Charge |
| Xopec's Soul Core of Power | staff | 50 | 50% chance when you gain a Power Charge to gain an additional Power Charge |
| Zalatl's Soul Core of Insulation | boots | 50 | +40% of Armour also applies to Lightning Damage |

## Idol

| Name | Slot | Level req | Effect |
|---|---|---|---|
| Bear Idol | helmet | 0 | 10% increased Area of Effect |
| Bear Idol | sceptre | 0 | Allies in your Presence deal 12 to 18 added Attack Physical Damage |
| Boar Idol | gloves | 0 | Gain 1 Rage on Melee Hit |
| Boar Idol | sceptre | 0 | Allies in your Presence Regenerate 0.5% of your Maximum Life per second |
| Carved Cunning | helmet | 60 | Enemies which are on Full Life cannot Evade your Hits |
| Carved Cunning | body armour | 60 | Prevent +5% of Damage from Deflected Hits if you've / Deflected no Hits Recently |
| Carved Cunning | boots | 60 | Gain Onslaught for 4 seconds when your Marks Activate |
| Carved Majesty | body armour | 60 | +3 to Spirit per Idol socketed in your Equipment |
| Carved Majesty | gloves | 60 | Companions gain Onslaught for 4 seconds on Hitting your Marked targets |
| Carved Majesty | boots | 60 | 1% increased Movement Speed while Sprinting per Persistent Minion |
| Carved Mischief | helmet | 60 | Gain Guard equal to 10% of maximum Life for 4 seconds on taking Savage Hit |
| Carved Mischief | gloves | 60 | +5% to maximum Block chance if you've Blocked a Hit with a Blocking Skill Recently |
| Carved Mischief | body armour | 60 | 200% increased Stun Threshold if you've been Stunned Recently |
| Carved Tenacity | helmet | 60 | Enemies have no Critical Damage Bonus for 4 seconds after you Blind them |
| Carved Tenacity | gloves | 60 | Enemies you Critically Hit get 100% reduced Life Regeneration Rate for 4 seconds |
| Carved Tenacity | boots | 60 | Your speed is unaffected by Slows while Sprinting |
| Cat Idol | gloves | 0 | 25% increased Accuracy Rating |
| Cat Idol | sceptre | 0 | Allies in your Presence have 14% increased Critical Hit Chance |
| Fox Idol | body armour | 0 | Other Idols socketed in this item gain the benefits of their Bonded modifiers |
| Fox Idol | sceptre | 0 | 50% increased Presence Area of Effect |
| Hawk Idol | body armour | 50 | 10% increased Deflection Rating |
| Hawk Idol | sceptre | 50 | Companions have 12% increased Attack Speed |
| Idol of Alira | helmet | 50 | 15% chance when you gain a Power Charge to gain an additional Power Charge |
| Idol of Alira | sceptre | 50 | If you would gain a Power Charge, Allies in your Presence gain that Charge instead |
| Idol of Eeshta | helmet | 50 | 15% increased Cost Efficiency |
| Idol of Eeshta | sceptre | 50 | 15% increased Mana Recovery rate while your Companion is in your Presence |
| Idol of Egrin | helmet | 50 | Enemies you Curse take 6% increased Damage |
| Idol of Egrin | sceptre | 50 | 20% increased Curse Duration |
| Idol of Eramir | body armour | 50 | Skills have 10% chance to not remove Charges but still count as consuming them |
| Idol of Eramir | sceptre | 50 | Allies in your Presence share Charges with you |
| Idol of Greust | buckler | 50 | Gain Deflection Rating equal to 20% of Evasion Rating |
| Idol of Greust | targe | 50 | Gain Deflection Rating equal to 20% of Evasion Rating |
| Idol of Greust | tower shield | 50 | +25% of Armour also applies to Elemental Damage |
| Idol of Greust | crest shield | 50 | +25% of Armour also applies to Elemental Damage |
| Idol of Greust | sceptre | 50 | Companions deal 10% more Damage for each different type of dead Companion you have |
| Idol of Grold | boots | 50 | 50% increased total Power counted by Warcries |
| Idol of Grold | sceptre | 50 | 15% increased Damage per each different Companion in your Presence |
| Idol of Kraityn | gloves | 50 | 15% chance when you gain a Frenzy Charge to gain an additional Frenzy Charge |
| Idol of Kraityn | sceptre | 50 | If you would gain a Frenzy Charge, Allies in your Presence gain that Charge instead |
| Idol of Maxarius | body armour | 50 | +1 Charm Slot |
| Idol of Maxarius | sceptre | 50 | Flasks gain 0.3 charges per Second |
| Idol of Oak | boots | 50 | 15% chance when you gain an Endurance Charge to gain an additional Endurance Charge |
| Idol of Oak | sceptre | 50 | If you would gain an Endurance Charge, Allies in your Presence gain that Charge instead |
| Idol of Ralakesh | helmet | 50 | 8% increased Reservation Efficiency of Minion Skills |
| Idol of Ralakesh | sceptre | 50 | 40% increased Armour, Evasion and Energy Shield while your Companion is in your Presence |
| Idol of Silk | targe | 50 | 15% increased Block chance while your Companion is in your Presence |
| Idol of Silk | buckler | 50 | 15% increased Block chance while your Companion is in your Presence |
| Idol of Silk | crest shield | 50 | 15% increased Block chance while your Companion is in your Presence |
| Idol of Silk | tower shield | 50 | 15% increased Block chance while your Companion is in your Presence |
| Idol of Silk | sceptre | 50 | Companions in your Presence gain 1 Rage on hit |
| Idol of Sirrius | gloves | 50 | 8% increased Attack Speed |
| Idol of Sirrius | sceptre | 50 | Allies in your Presence have 8% increased Movement Speed |
| Idol of Thruldana | weapon | 50 | Poisons you inflict deal Damage 10% slower / Targets can be affected by +1 of your Poisons at the same time |
| Idol of Thruldana | sceptre | 50 | Allies in your Presence deal 13 to 27 added Attack Chaos Damage |
| Idol of Yeena | boots | 50 | 30% increased Skill Effect Duration for Plant Skills |
| Idol of Yeena | sceptre | 50 | Plants have a 25% chance to immediately Overgrow when they enter your Presence for the first time |
| Idol of the Martyr | weapon | 50 | 25% reduced Spirit / Meta Skills gain 40% increased Energy |
| Idol of the Martyr | wand | 50 | 25% reduced Spirit / Meta Skills gain 40% increased Energy |
| Idol of the Martyr | staff | 50 | 25% reduced Spirit / Meta Skills gain 40% increased Energy |
| Idol of the Martyr | sceptre | 50 | 40% reduced Presence Area of Effect / Aura Skills have 25% increased Magnitudes |
| Idol of the Pharisee | weapon | 50 | Gain 2% of Damage as Extra Physical Damage per ten percent missing Mana / 30% reduced maximum Mana |
| Idol of the Pharisee | wand | 50 | Gain 2% of Damage as Extra Physical Damage per ten percent missing Mana / 30% reduced maximum Mana |
| Idol of the Pharisee | staff | 50 | Gain 2% of Damage as Extra Physical Damage per ten percent missing Mana / 30% reduced maximum Mana |
| Idol of the Pharisee | sceptre | 50 | 30% reduced Mana Cost Efficiency of Command Skills / Minions deal 60% increased Damage with Command Skills |
| Idol of the Sycophant | weapon | 50 | Gain 20% of Damage as Extra Damage of a random Element / -20% to all Elemental Resistances |
| Idol of the Sycophant | wand | 50 | Gain 20% of Damage as Extra Damage of a random Element / -20% to all Elemental Resistances |
| Idol of the Sycophant | staff | 50 | Gain 20% of Damage as Extra Damage of a random Element / -20% to all Elemental Resistances |
| Idol of the Sycophant | sceptre | 50 | Companions in your Presence have -20% to all Elemental Resistances / Companions in your Presence Gain 20% of Damage as Extra Damage of a random Element |
| Owl Idol | focus | 0 | 12% increased Cooldown Recovery Rate |
| Owl Idol | sceptre | 0 | Allies in your Presence have 10% increased Cast Speed |
| Ox Idol | targe | 0 | 15% increased Block chance |
| Ox Idol | buckler | 0 | 15% increased Block chance |
| Ox Idol | crest shield | 0 | 15% increased Block chance |
| Ox Idol | tower shield | 0 | 15% increased Block chance |
| Ox Idol | sceptre | 0 | Allies in your Presence have +12% to all Elemental Resistances |
| Panther Idol | body armour | 50 | +10% of Armour also applies to Chaos Damage |
| Panther Idol | sceptre | 50 | Minions have +20% to Chaos Resistance |
| Primate Idol | helmet | 0 | Minions have 15% increased maximum Life |
| Primate Idol | sceptre | 0 | Allies in your Presence deal 40% increased Damage |
| Rabbit Idol | body armour | 0 | 12% increased Rarity of Items found |
| Rabbit Idol | sceptre | 0 | 15% increased Spirit |
| Snake Idol | gloves | 0 | 8% increased Curse Magnitudes |
| Snake Idol | sceptre | 0 | Allies in your Presence have 10% increased Attack Speed |
| Stag Idol | helmet | 0 | Projectiles have 15% chance to Fork |
| Stag Idol | sceptre | 0 | Allies in your Presence deal 1 to 40 added Attack Lightning Damage |
| Stoat Idol | body armour | 50 | 5% of Damage taken bypasses Energy Shield |
| Stoat Idol | sceptre | 50 | Companions have 25% increased maximum Life |
| Wolf Idol | gloves | 0 | 15% increased Magnitude of Bleeding you inflict |
| Wolf Idol | sceptre | 0 | Allies in your Presence have 20% increased Critical Damage Bonus |

## AbyssalEye

| Name | Slot | Level req | Effect |
|---|---|---|---|
| Amanamu's Gaze | helmet | 60 | Remove a Damaging Ailment when you use a Command Skill |
| Amanamu's Gaze | body armour | 60 | +2 to Armour per 1 Spirit |
| Amanamu's Gaze | boots | 60 | 1% increased Movement Speed per 15 Spirit, up to a maximum of 40% / Other Modifiers to Movement Speed except for Sprinting do not apply |
| Kurgal's Gaze | helmet | 60 | Increases and Reductions to Life Regeneration Rate also apply to Mana Regeneration Rate |
| Kurgal's Gaze | gloves | 60 | 40% increased effect of Arcane Surge on you |
| Kurgal's Gaze | boots | 60 | 15% increased Mana Cost Efficiency if you haven't Dodge Rolled Recently |
| Tecrod's Gaze | body armour | 60 | Regenerate 1.5% of maximum Life per second |
| Tecrod's Gaze | gloves | 60 | 25% increased Life Cost Efficiency |
| Tecrod's Gaze | boots | 60 | 10% increased Movement Speed when on Low Life |
| Ulaman's Gaze | helmet | 60 | +1 to Accuracy Rating per 1 Item Evasion Rating on Equipped Helmet |
| Ulaman's Gaze | gloves | 60 | Critical Hit chance is Lucky against Parried enemies |
| Ulaman's Gaze | body armour | 60 | Prevent +3% of Damage from Deflected Hits |

## CongealedMist

| Name | Slot | Level req | Effect |
|---|---|---|---|
| Raven-Touched Shard | helmet | 60 | Raven-Touched |
