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
end)
