describe("TestOffence", function()
	before_each(function()
		newBuild()
	end)

	teardown(function()
		-- newBuild() takes care of resetting everything in setup()
	end)

	it("rounds each scaled damage conversion to a whole percent", function()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		build.configTab.input.customMods = [[
		40% of Physical Damage Converted to Lightning Damage
		40% of Physical Damage Converted to Cold Damage
		40% of Physical Damage Converted to Fire Damage
		]]
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local conversion = build.calcsTab.mainEnv.player.mainSkill.conversionTable.Physical
		assert.are.equals(0.33, conversion.Lightning)
		assert.are.equals(0.33, conversion.Cold)
		assert.are.equals(0.33, conversion.Fire)
		assert.is_true(math.abs(conversion.mult - 0.01) < 0.000001)
	end)

	it("keeps converted damage fractional until destination calculation", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
		New Item
		Attuned Wand
		Adds 2 to 2 Physical Damage to Spells
		]])
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		build.configTab.input.customMods = [[
		25% of Physical Damage Converted to Cold Damage
		]]
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.are.equals(2, build.calcsTab.mainOutput.PhysicalMinBase)
		assert.are.equals(0.5, build.calcsTab.mainOutput.ColdSummedMinBase)
	end)

	it("applies a global conversion on top of a skill conversion to the same type independently of table order", function()
		build.skillsTab:PasteSocketGroup("skillId:ExsanguinatePlayer Exsanguinate 20/0  1")
		build.configTab.input.customMods = [[
		20% of Exsanguinate and Reap Physical Damage Converted to Fire Damage
		75% of Damage Converted to Fire Damage
		]]
		build.configTab:BuildModList()
		runCallback("OnFrame")

		-- Skill conversion first: 20% of Physical to Fire; then 75% of the remaining 80% to Fire.
		-- The Fire part stays Fire (75% of Fire to Fire is no conversion).
		local conversion = build.calcsTab.mainEnv.player.mainSkill.conversionTable.Physical
		assert.are.equals(0.8, conversion.Fire)
		assert.is_true(math.abs(conversion.mult - 0.2) < 0.000001)
  end)
	it("keeps below-zero armour break within its hypothetical Full DPS calculation", function()
		build.skillsTab:PasteSocketGroup("Bonestorm 20/0  1")
		build.skillsTab.socketGroupList[1].includeInFullDPS = true
		build.mainSocketGroup = 1
		build.configTab.input.enemyArmour = 1000
		build.configTab.input.conditionEnemyArmourBroken = true
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local calcFunc, calcBase = build.calcsTab:GetMiscCalculator()
		local options = { fullDPSOnly = true }
		local normalOverride = { }
		local normalDPS = calcFunc(normalOverride, true, options).FullDPS
		assert.is_true(normalDPS > 0)
		assert.are.equal(calcBase.FullDPS, normalDPS)

		local implodingImpacts = build.spec.nodes[36659]
		local negativeDPS = calcFunc({ addNodes = { [implodingImpacts] = true } }, true, options).FullDPS
		assert.is_true(negativeDPS > normalDPS)
		assert.are.equal(normalDPS, calcFunc(normalOverride, true, options).FullDPS)
	end)

	it("applies Armour Demolisher I, II, and Uruk's Smelting more Armour Break to ArmourBreakPerHit", function()
		local function armourBreakWith(supportName)
			newBuild()
			build.itemsTab:AddItem(new("Item"):Item("Rarity: NORMAL\nSmithing Hammer"))
			if supportName then
				build.skillsTab:PasteSocketGroup("Armour Breaker 20/0  1\n" .. supportName .. " 1/0  1")
			else
				build.skillsTab:PasteSocketGroup("Armour Breaker 20/0  1")
			end
			build.mainSocketGroup = 1
			runCallback("OnFrame")
			return build.calcsTab.mainOutput.ArmourBreakPerHit
		end

		local baseBreak = armourBreakWith(nil)
		assert.is_true(baseBreak > 0)
		assert.are.near(baseBreak * 1.5, armourBreakWith("Armour Demolisher I"), 0.01)
		assert.are.near(baseBreak * 1.7, armourBreakWith("Armour Demolisher II"), 0.01)
		assert.are.near(baseBreak * 1.7, armourBreakWith("Uruk's Smelting"), 0.01)
	end)

	it("caps Soul Eater at 50 stacks, scales TotemPlacementSpeed, and parses 1.0 Soul Eater wordings", function()
		for _, line in ipairs({
			"Eat a Soul when you Hit an enemy with an Open Weakness",
			"Eat a Soul when you Hit a Unique Enemy, no more than once every 0.5 seconds",
		}) do
			local mods, extra = modLib.parseMod(line)
			assert.is_nil(extra)
			assert.are.equal(1, #mods)
			assert.are.equal("Condition:CanHaveSoulEater", mods[1].name)
			assert.are.equal("FLAG", mods[1].type)
			assert.is_true(mods[1].value)
		end

		build.skillsTab:PasteSocketGroup("Shockwave Totem 20/0  1")
		build.mainSocketGroup = 1
		build.configTab.input.customMods = "Eat a Soul when you Hit an enemy with an Open Weakness"
		build.configTab.input.multiplierSoulEater = 60
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local modDB = build.calcsTab.mainEnv.player.modDB
		assert.is_true(modDB:Flag(nil, "Condition:CanHaveSoulEater"))
		assert.are.equal(50, modDB:Sum("BASE", nil, "SoulEaterMax"))
		assert.are.equal(50, modDB:Sum("INC", { flags = ModFlag.Attack }, "Speed"))
		assert.are.equal(50, modDB:Sum("INC", { flags = ModFlag.Cast }, "Speed"))
		assert.are.equal(50, modDB:Sum("INC", nil, "TotemPlacementSpeed"))
	end)
end)
