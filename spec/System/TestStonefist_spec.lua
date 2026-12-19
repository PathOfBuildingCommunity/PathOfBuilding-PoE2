-- Tests for the "Way of the Stonefist" ascendancy passive (Martial Artist): equipped
-- Gloves transform to Fists of Stone / Runeforged Fists of Stone, converting explicit
-- mods to stronger HandWraps* mods and ignoring glove attribute requirements.
describe("TestStonefist", function()
	before_each(function()
		newBuild()
	end)

	it("transforms normal and runeforged gloves with per-level defences including odd levels", function()
		local cases = {
			{ base = "Sombre Gloves", expectedName = "Fists of Stone", eva100 = 300, es100 = 100, ward100 = 0, eva99 = 297, es99 = 99 },
			{ base = "Runeforged Sombre Gloves", expectedName = "Runeforged Fists of Stone", eva100 = 250, es100 = 100, ward100 = 50, eva99 = 247, es99 = 99 },
		}
		for _, c in ipairs(cases) do
			local item = new("Item"):Item("Rarity: RARE\nTest\n" .. c.base .. "\n+38 to maximum Energy Shield")
			local variant = item:CreateStonefistVariant()
			assert.is_truthy(variant)
			assert.are.equals(c.expectedName, variant.baseName)
			assert.are.equals(0, variant.baseModList:Sum("BASE", nil, "EnergyShield"))
			assert.are.equals(c.eva100, variant:GetArmourDataValue("Evasion", 100))
			assert.are.equals(c.es100, variant:GetArmourDataValue("EnergyShield", 100))
			assert.are.equals(c.ward100, variant:GetArmourDataValue("Ward", 100))
			assert.are.equals(c.eva99, variant:GetArmourDataValue("Evasion", 99))
			assert.are.equals(c.es99, variant:GetArmourDataValue("EnergyShield", 99))
		end
	end)

	it("returns nil for non-gloves and already-transformed Fists of Stone", function()
		local ring = new("Item"):Item("New Item\nSapphire Ring\n+38 to maximum Energy Shield")
		assert.is_nil(ring:CreateStonefistVariant())
		local fists = new("Item"):Item("New Item\nFists of Stone\n+1 to Level of all Melee Skills")
		assert.is_nil(fists:CreateStonefistVariant())
	end)

	it("does not match a lone ES% line to a two-line hybrid mod and supports underscore IDs", function()
		local item = new("Item"):Item("Rarity: RARE\nTest\nSombre Gloves\n35% increased Energy Shield")
		local variant = item:CreateStonefistVariant()
		assert.is_truthy(variant)
		local line = variant.explicitModLines[1].line
		assert.is_truthy(line:find("more Global Evasion Rating and Energy Shield", 1, true))
		assert.is_nil(line:find("Recouped", 1, true))

		local t1 = new("Item"):Item("Rarity: RARE\nTest\nSombre Gloves\n95% increased Energy Shield")
		local t1Variant = t1:CreateStonefistVariant()
		assert.is_truthy(t1Variant.explicitModLines[1].line:find("more Global Evasion Rating and Energy Shield", 1, true))
	end)

	it("marks ambiguous plain hybrid pairs as partial while converting crafted affix IDs accurately", function()
		local plain = new("Item"):Item("Rarity: RARE\nTest\nSombre Gloves\n35% increased Energy Shield\n+38 to maximum Life")
		local plainVariant = plain:CreateStonefistVariant()
		assert.is_true(plainVariant.stonefistPartial)
		assert.are.equals("35% increased Energy Shield", plainVariant.explicitModLines[1].line)
		assert.are.equals("+38 to maximum Life", plainVariant.explicitModLines[2].line)

		local craftedRaw = table.concat({
			"Rarity: RARE",
			"Crafted Test",
			"Sombre Gloves",
			"Crafted: true",
			"Prefix: {range:0.5}LocalIncreasedEnergyShieldAndLife5",
			"Prefix: {range:0.5}LocalIncreasedEvasionRating1",
			"Prefix: {range:0.5}LocalIncreasedEnergyShield1",
			"LevelReq: 62",
			"Implicits: 0",
		}, "\n")
		local crafted = new("Item"):Item(craftedRaw)
		local craftedVariant = crafted:CreateStonefistVariant()
		assert.is_truthy(craftedVariant)
		assert.is_nil(craftedVariant.stonefistPartial)
		assert.are.equals(62, craftedVariant.requirements.level)
		assert.is_truthy(craftedVariant.explicitModLines[1].line:find("Recouped", 1, true))
		-- base implicit (+3 Eva / +1 ES) + two flat-defence prefixes (+1/+1 each) per 2 levels = 250 Eva / 150 ES at lv100
		assert.are.equals(250, craftedVariant:GetArmourDataValue("Evasion", 100))
		assert.are.equals(150, craftedVariant:GetArmourDataValue("EnergyShield", 100))
	end)

	it("preserves fractional crit chance and marks rolled targets as estimates", function()
		local item = new("Item"):Item("Rarity: RARE\nTest\nSombre Gloves\n31% increased Critical Damage Bonus")
		local variant = item:CreateStonefistVariant()
		assert.is_true(variant.stonefistEstimated)
		assert.is_truthy(variant.explicitModLines[1].line:find("Critical Hit Chance", 1, true))
		assert.is_truthy(variant.explicitModLines[1].line:find("%d%.%d"))
	end)

	it("preserves source immutability, id, level requirement, sockets, enchants, and disabled/custom lines", function()
		local raw = table.concat({
			"Rarity: RARE",
			"Example",
			"Sombre Gloves",
			"Sockets: S S",
			"LevelReq: 75",
			"Implicits: 1",
			"{enchant}Damage Penetrates 10% Lightning Resistance",
			"{disabled}+38 to maximum Life",
			"{custom}+10 to Strength",
			"+2 to Level of all Melee Skills",
		}, "\n")
		local item = new("Item"):Item(raw)
		item.id = 42
		local before = item:BuildRaw()
		local variant = item:CreateStonefistVariant()
		assert.are.equals(before, item:BuildRaw())
		assert.are.equals(42, variant.id)
		assert.are.equals(75, variant.requirements.level)
		assert.are.equals(2, #variant.sockets)
		assert.are.equals(item.enchantModLines[1].line, variant.enchantModLines[1].line)
		assert.is_true(variant.explicitModLines[1].disabled)
		assert.are.equals("+38 to maximum Life", variant.explicitModLines[1].line)
		assert.is_true(variant.explicitModLines[2].custom)
		assert.are.equals("+10 to Strength", variant.explicitModLines[2].line)
		assert.are.equals("+1 to Level of all Melee Skills", variant.explicitModLines[3].line)
	end)

	it("swaps base on unique gloves without mis-converting unique explicit mods", function()
		local raw = "Rarity: UNIQUE\nTest Unique\nSombre Gloves\n45% increased Armour"
		local item = new("Item"):Item(raw)
		local variant = item:CreateStonefistVariant()
		assert.is_truthy(variant)
		assert.are.equals("Fists of Stone", variant.baseName)
		assert.is_true(variant.stonefistPartial)
		assert.are.equals("45% increased Armour", variant.explicitModLines[1].line)
	end)

	it("transforms gloves, updates gem level and crit, and ignores attribute requirements in the calc pipeline", function()
		build.spec:SelectClass(10)
		build.spec:SelectAscendClass(1)
		build.itemsTab:CreateDisplayItemFromRaw("New Item\nSinister Quarterstaff")
		build.itemsTab:AddDisplayItem()
		build.itemsTab:CreateDisplayItemFromRaw("Rarity: RARE\nTest\nSombre Gloves\n+2 to Level of all Melee Skills\n31% increased Critical Damage Bonus")
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Falling Thunder 16/0  1")
		build.buildFlag = true
		runCallback("OnFrame")

		local original = build.calcsTab.mainEnv.player.itemList.Gloves
		assert.are.equals("Sombre Gloves", original.baseName)
		local beforeCrit = build.calcsTab.mainOutput.CritChance
		assert.are.equals(18, build.calcsTab.mainOutput.GemLevel)
		local hadIntReq = false
		for _, req in ipairs(build.calcsTab.mainEnv.requirementsTableItems) do
			if req.source == "Item" and req.sourceItem == original and (req.Int or 0) > 0 then
				hadIntReq = true
			end
		end
		assert.is_true(hadIntReq)

		local node = build.spec.nodes[39595]
		build.spec:AllocNode(node)
		build.buildFlag = true
		runCallback("OnFrame")

		local transformed = build.calcsTab.mainEnv.player.itemList.Gloves
		assert.are.equals("Fists of Stone", transformed.baseName)
		assert.are.equals(17, build.calcsTab.mainOutput.GemLevel)
		assert.is_true(build.calcsTab.mainOutput.CritChance > beforeCrit)
		for _, req in ipairs(build.calcsTab.mainEnv.requirementsTableItems) do
			if req.source == "Item" and req.sourceItem == transformed then
				assert.is_nil(req.Str)
				assert.is_nil(req.Dex)
				assert.is_nil(req.Int)
			end
		end

		build.spec:DeallocNode(node)
		build.buildFlag = true
		runCallback("OnFrame")
		assert.are.equals("Sombre Gloves", build.calcsTab.mainEnv.player.itemList.Gloves.baseName)
	end)
end)
