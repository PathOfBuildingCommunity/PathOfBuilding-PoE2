describe("TestShieldWall", function()
	before_each(function()
		newBuild()
	end)

	local function setup(quality, slammed)
		build.itemsTab:CreateDisplayItemFromRaw([[
			Rarity: NORMAL
			Splintered Tower Shield
			Quality: 20
		]])
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")
		build.skillsTab:PasteSocketGroup("Shield Wall 20/" .. tostring(quality) .. " 1")
		runCallback("OnFrame")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		build.configTab.input.enemyArmour = 0
		build.configTab.input.conditionShieldWallSlammed = slammed
		build.configTab:BuildModList()
		build.buildFlag = true
		runCallback("OnFrame")
		local output = build.calcsTab.mainOutput
		return output.AverageDamage
	end

	it("applies 100% more damage at 0% quality when shattered", function()
		local baseDmg = setup(0, false)
		assert.is_true(baseDmg > 0)

		newBuild()
		local slammedDmg = setup(0, true)
		assert.are.near(baseDmg * 2.0, slammedDmg, baseDmg * 0.01)
	end)

	it("scales the shattered multiplier to 140% more damage at 20% quality", function()
		local baseDmg = setup(20, false)
		assert.is_true(baseDmg > 0)

		newBuild()
		local slammedDmg = setup(20, true)
		assert.are.near(baseDmg * 2.4, slammedDmg, baseDmg * 0.01)
	end)
end)
