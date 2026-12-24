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

	it("applies Sundered Armour only to subsequent hits against Fully Broken Armour", function()
		build.itemsTab:CreateDisplayItemFromRaw("New Item\nWooden Club")
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Armour Breaker 20/0  1")
		build.skillsTab:PasteSocketGroup("Sunder 20/20  1")
		local sunder = build.skillsTab.socketGroupList[#build.skillsTab.socketGroupList]
		local function damageTaken()
			build.configTab:BuildModList()
			build.buildFlag = true
			runCallback("OnFrame")
			return build.calcsTab.mainEnv.enemyDB:Sum("INC", { flags = ModFlag.Hit }, "PhysicalDamageTaken")
		end

		build.configTab.input.conditionEnemyArmourBroken = true
		assert.equals(25, damageTaken())
		build.configTab.input.conditionEnemySunderedArmour = true
		assert.equals(50, damageTaken())
		assert.equals(0, build.calcsTab.mainEnv.enemyDB:Sum("INC", nil, "PhysicalDamageTaken"))
		build.spec.allocNodes[14429] = build.spec.nodes[14429] -- Advanced Thaumaturgy
		assert.equals(60, damageTaken())
		build.skillsTab:PasteSocketGroup("Skeletal Reaver 20/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		assert.equals(60, damageTaken())
		assert.is_not_nil(build.calcsTab.mainEnv.minion)
		build.configTab.input.multiplierArmourBreak = 10
		assert.equals(0, damageTaken())
		build.configTab.input.multiplierArmourBreak = nil
		sunder.enabled = false
		assert.equals(25, damageTaken())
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
end)
