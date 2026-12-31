describe("TestIncendiaryShot", function()
	before_each(function()
		newBuild()
	end)

	local function setup(quality, consumedHeat, fragmentsHit)
		build.itemsTab:CreateDisplayItemFromRaw([[
			Rarity: RARE
			Test Crossbow
			Makeshift Crossbow
			Adds 200 to 400 Fire Damage
		]])
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")
		build.skillsTab:PasteSocketGroup("Incendiary Shot 20/" .. tostring(quality) .. " 1")
		runCallback("OnFrame")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		build.configTab.input.enemyFireResist = 0
		build.configTab.input.incendiaryShotConsumedHeat = consumedHeat
		build.configTab.input.incendiaryShotFragmentsHit = fragmentsHit
		build.configTab:BuildModList()
		build.buildFlag = true
		runCallback("OnFrame")
		return build.calcsTab.mainOutput
	end

	it("applies 200% faster burn and doubles Ignite DPS when Heat is consumed", function()
		local baseOut = setup(0, false, 0)
		assert.is_true((baseOut.IgniteDPS or 0) > 0)
		-- Base Ignite burning 200% faster -> IgniteDurationBase / 3
		assert.are.near(data.misc.IgniteDurationBase / 3.0, baseOut.IgniteDuration, 0.05)

		newBuild()
		local heatOut = setup(0, true, 0)
		assert.are.near(baseOut.IgniteDPS * 2.0, heatOut.IgniteDPS, baseOut.IgniteDPS * 0.02)
	end)

	it("scales Ignite Duration with Fragments hitting enemy and gem quality", function()
		local out0 = setup(0, false, 0)
		newBuild()
		local out4 = setup(0, false, 4)
		-- 4 fragments * 30% more = 2.2x duration
		assert.are.near(out0.IgniteDuration * 2.2, out4.IgniteDuration, 0.05)

		newBuild()
		local out4Q20 = setup(20, false, 4)
		-- Q20 adds 0.75 * 20 = 15% increased per fragment -> +60% increased (1.6x) on top of 2.2x more
		assert.are.near(out4.IgniteDuration * 1.6, out4Q20.IgniteDuration, 0.05)
	end)
end)
