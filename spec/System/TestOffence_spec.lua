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
	it("applies other conversion and gain to damage gained by the skill itself", function()
		build.skillsTab:PasteSocketGroup("Eye of Winter 20/0  1")
		build.configTab.input.eyeOfWinterLightning = true
		build.configTab.input.customMods = [[
		100% of Lightning Damage Converted to Cold Damage
		Gain 10% of Cold Damage as Extra Chaos Damage
		]]
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local output = build.calcsTab.mainOutput
		-- Gained Lightning is converted to Cold, which then also gains Chaos
		assert.are.equals(0, output.LightningSummedMaxBase)
		assert.is_true(output.ColdSummedMaxBase > output.ColdMaxBase)
		assert.is_true(math.abs(output.ColdSummedMaxBase * 0.1 - output.ChaosSummedMaxBase) < 0.000001)
	end)

	it("applies other conversion after skill conversion without combining them", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
		New Item
		Crude Bow
		]])
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Electrocuting Arrow 20/0  1")
		build.configTab.input.customMods = [[
		50% of Physical Damage Converted to Fire Damage
		50% of Lightning Damage Converted to Cold Damage
		]]
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local output = build.calcsTab.mainOutput.MainHand
		local skillConversion = build.calcsTab.mainEnv.player.mainSkill.skillConversionTable.Physical.Lightning
		local base = output.PhysicalMaxBase
		assert.is_true(base > 0)
		assert.is_true(skillConversion > 0 and skillConversion < 1)
		assert.is_true(math.abs(base * (1 - skillConversion) * 0.5 - output.PhysicalSummedMaxBase) < 0.000001)
		assert.is_true(math.abs(output.PhysicalSummedMaxBase - output.FireSummedMaxBase) < 0.000001)
		assert.is_true(math.abs(base * skillConversion * 0.5 - output.ColdSummedMaxBase) < 0.000001)
		assert.is_true(math.abs(output.ColdSummedMaxBase - output.LightningSummedMaxBase) < 0.000001)
	end)
end)
