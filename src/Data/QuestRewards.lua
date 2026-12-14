-- PoE2 1.0 permanent campaign rewards (Acts 1-6). The Interludes were removed in 1.0:
-- their 5% maximum Life and +40 Spirit moved to Act 5 and the Seven Pillars choice is gone.
-- Area levels come from Data/WorldAreas.lua.
return {
	-- Act 1
	{
		["Act"] = 1,
		["Description"] = "Act 1",
		["Area"] = "Clearfell",
		["Info"] = "Beira",
		["Stat"] = "+10% to Cold Resistance",
		["AreaLevel"] = 2,
		["useConfig"] = true
	},
	{
		["Act"] = 1,
		["Description"] = "Act 1",
		["Area"] = "Hunting Grounds",
		["Info"] = "Crowbell",
		["Stat"] = "+2 Weapon Set Passive Skill Points",
		["questPoints"] = 2,
		["AreaLevel"] = 10,
		["useConfig"] = false
	},
	{
		["Act"] = 1,
		["Description"] = "Act 1",
		["Area"] = "Freythorn",
		["Info"] = "King In The Mists",
		["Stat"] = "+30 to Spirit",
		["AreaLevel"] = 11,
		["useConfig"] = true
	},
	{
		["Act"] = 1,
		["Description"] = "Act 1",
		["Area"] = "Ogham Farmlands",
		["Info"] = "Una's Lute",
		["Stat"] = "+2 Weapon Set Passive Skill Points",
		["questPoints"] = 2,
		["AreaLevel"] = 12,
		["useConfig"] = false
	},
	{
		["Act"] = 1,
		["Description"] = "Act 1",
		["Area"] = "Ogham Manor",
		["Info"] = "Candlemass",
		["Stat"] = "+20 to maximum Life",
		["AreaLevel"] = 15,
		["useConfig"] = true
	},
	-- Act 2
	{
		["Act"] = 2,
		["Description"] = "Act 2",
		["Area"] = "Keth",
		["Info"] = "Kabala",
		["Stat"] = "+2 Weapon Set Passive Skill Points",
		["questPoints"] = 2,
		["AreaLevel"] = 21,
		["useConfig"] = false
	},
	{
		["Act"] = 2,
		["Description"] = "Act 2",
		["Area"] = "Valley of the Titans",
		["Info"] = "Ancient Vows",
		["Options"] = {
			"30% increased Charm Charges Gained\n\t+1 Charm Slot",
			"30% increased Charm Effect Duration\n\t+1 Charm Slot",
		},
		["AreaLevel"] = 21,
		["useConfig"] = true
	},
	{
		["Act"] = 2,
		["Description"] = "Act 2",
		["Area"] = "Deshar",
		["Info"] = "The Final Letter",
		["Stat"] = "+2 Weapon Set Passive Skill Points",
		["questPoints"] = 2,
		["AreaLevel"] = 28,
		["useConfig"] = false
	},
	{
		["Act"] = 2,
		["Description"] = "Act 2",
		["Area"] = "Spires of Deshar",
		["Info"] = "Sisters of Garukhan Shrine",
		["Stat"] = "+10% to Lightning Resistance",
		["AreaLevel"] = 30,
		["useConfig"] = true
	},
	-- Act 3
	{
		["Act"] = 3,
		["Description"] = "Act 3",
		["Area"] = "Jungle Ruins",
		["Info"] = "Mighty Silverfist",
		["Stat"] = "+2 Weapon Set Passive Skill Points",
		["questPoints"] = 2,
		["AreaLevel"] = 34,
		["useConfig"] = false
	},
	{
		["Act"] = 3,
		["Description"] = "Act 3",
		["Area"] = "Venom Crypts",
		["Info"] = "Venom Draught",
		["Options"] = {
			"25% increased Stun Threshold",
			"30% increased Elemental Ailment Threshold",
			"25% increased Mana Regeneration Rate",
		},
		["AreaLevel"] = 35,
		["useConfig"] = true
	},
	{
		["Act"] = 3,
		["Description"] = "Act 3",
		["Area"] = "Jiquani's Machinarium",
		["Info"] = "Blackjaw",
		["Stat"] = "+10% to Fire Resistance",
		["AreaLevel"] = 37,
		["useConfig"] = true
	},
	{
		["Act"] = 3,
		["Description"] = "Act 3",
		["Area"] = "Azak Bog",
		["Info"] = "Ignagduk",
		["Stat"] = "+30 to Spirit",
		["AreaLevel"] = 40,
		["useConfig"] = true
	},
	{
		["Act"] = 3,
		["Description"] = "Act 3",
		["Area"] = "Aggorat",
		["Info"] = "Blood Sacrifice",
		["Stat"] = "+2 Weapon Set Passive Skill Points",
		["questPoints"] = 2,
		["AreaLevel"] = 44,
		["useConfig"] = false
	},
	-- Act 4
	{
		["Act"] = 4,
		["Description"] = "Act 4",
		["Area"] = "Whakapanu Island",
		["Info"] = "Karui Lesson",
		["Options"] = {
			"30% increased Global Armour, Evasion and Energy Shield",
			"+15% of Armour also applies to Elemental Damage\n\tGain Deflection Rating equal to 12% of Evasion Rating\n\t12% faster start of Energy Shield Recharge",
		},
		["AreaLevel"] = 46,
		["useConfig"] = true
	},
	{
		["Act"] = 4,
		["Description"] = "Act 4",
		["Area"] = "Eye of Hinekora",
		["Info"] = "Silent Hall",
		["Stat"] = "5% increased Maximum Mana",
		["AreaLevel"] = 46,
		["useConfig"] = true
	},
	{
		["Act"] = 4,
		["Description"] = "Act 4",
		["Area"] = "Abandoned Prison",
		["Info"] = "Goddess of Justice",
		["Options"] = {
			"30% increased Life Recovery from Flasks",
			"30% increased Mana Recovery from Flasks",
		},
		["AreaLevel"] = 46,
		["useConfig"] = true
	},
	{
		["Act"] = 4,
		["Description"] = "Act 4",
		["Area"] = "Halls Of The Dead",
		["Info"] = "Tawhoa's Test",
		["Options"] = {
			"+5 to Dexterity",
			"+5% to Lightning Resistance",
		},
		["AreaLevel"] = 47,
		["useConfig"] = true
	},
	{
		["Act"] = 4,
		["Description"] = "Act 4",
		["Area"] = "Halls Of The Dead",
		["Info"] = "Tasalio's Test",
		["Options"] = {
			"+5 to Intelligence",
			"+5% to Cold Resistance",
		},
		["AreaLevel"] = 47,
		["useConfig"] = true
	},
	{
		["Act"] = 4,
		["Description"] = "Act 4",
		["Area"] = "Halls Of The Dead",
		["Info"] = "Ngamahu's Test",
		["Options"] = {
			"+5 to Strength",
			"+5% to Fire Resistance",
		},
		["AreaLevel"] = 47,
		["useConfig"] = true
	},
	{
		["Act"] = 4,
		["Description"] = "Act 4",
		["Area"] = "Journey's End",
		["Info"] = "Omniphobia",
		["Stat"] = "+2 Weapon Set Passive Skill Points",
		["questPoints"] = 2,
		["AreaLevel"] = 47,
		["useConfig"] = false
	},
	{
		["Act"] = 4,
		["Description"] = "Act 4",
		["Area"] = "Halls Of The Dead",
		["Info"] = "Trial of the Ancestors",
		["Stat"] = "+2 Weapon Set Passive Skill Points",
		["questPoints"] = 2,
		["AreaLevel"] = 47,
		["useConfig"] = false
	},
	-- Act 5 (new in 1.0)
	{
		["Act"] = 5,
		["Description"] = "Act 5",
		["Area"] = "The Cisterns",
		["Info"] = "Mysterious Vial",
		["Stat"] = "5% increased maximum Life",
		["AreaLevel"] = 55,
		["useConfig"] = true
	},
	{
		["Act"] = 5,
		["Description"] = "Act 5",
		["Area"] = "The Grand Arena",
		["Info"] = "Dear Veronica",
		["Stat"] = "+2 Weapon Set Passive Skill Points",
		["questPoints"] = 2,
		["AreaLevel"] = 56,
		["useConfig"] = false
	},
	{
		["Act"] = 5,
		["Description"] = "Act 5",
		["Area"] = "Blighted Crypt",
		["Info"] = "Gemcrust Skull",
		["Stat"] = "+40 to Spirit",
		["AreaLevel"] = 58,
		["useConfig"] = true
	},
	{
		["Act"] = 5,
		["Description"] = "Act 5",
		["Area"] = "Den of Pleasure",
		["Info"] = "Armando",
		["Stat"] = "+2 Weapon Set Passive Skill Points",
		["questPoints"] = 2,
		["AreaLevel"] = 59,
		["useConfig"] = false
	},
	-- Act 6 (new in 1.0)
	{
		["Act"] = 6,
		["Description"] = "Act 6",
		["Area"] = "Oriana's Dream",
		["Info"] = "Oriana",
		["Stat"] = "+2 Weapon Set Passive Skill Points",
		["questPoints"] = 2,
		["AreaLevel"] = 63,
		["useConfig"] = false
	},
	{
		["Act"] = 6,
		["Description"] = "Act 6",
		["Area"] = "The Ziggurat Refuge",
		["Info"] = "Doryani",
		["Stat"] = "+2 Weapon Set Passive Skill Points",
		["questPoints"] = 2,
		-- The Ziggurat Refuge is not in WorldAreas.lua; 64 is the level of the Act 6 Beast fight (Domain of the Beast)
		["AreaLevel"] = 64,
		["useConfig"] = false
	},
}
