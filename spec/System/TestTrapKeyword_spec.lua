describe("TestTrapKeyword", function()
	before_each(function()
		newBuild()
	end)

	local function setupFireTrap(extraMods)
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Basket Trap
		]])
		build.itemsTab:AddDisplayItem()
		if extraMods then
			build.itemsTab:CreateDisplayItemFromRaw("Rarity: Rare\nTest Ring\nRuby Ring\n" .. extraMods)
			build.itemsTab:AddDisplayItem()
		end
		runCallback("OnFrame")
		build.skillsTab:PasteSocketGroup("Fire Trap 20/0 1")
		runCallback("OnFrame")
	end

	local function selectSkill(skillId)
		local groupIndex = #build.skillsTab.socketGroupList
		local group = build.skillsTab.socketGroupList[groupIndex]
		for index, activeSkill in ipairs(group.displaySkillList) do
			if activeSkill.activeEffect.grantedEffect.id == skillId then
				build.mainSocketGroup = groupIndex
				group.mainActiveSkill = index
				build.buildFlag = true
				runCallback("OnFrame")
				return build.calcsTab.mainEnv.player.mainSkill
			end
		end
	end

	it("gives Trap skills and the skills their Traps Trigger the Trap keyword", function()
		setupFireTrap()
		local throw = selectSkill("FireTrapThrowPlayer")
		assert.is_not_nil(throw)
		assert.are_not.equal(0, bit.band(throw.skillCfg.keywordFlags, KeywordFlag.Trap))

		local trigger = selectSkill("FireTrapPlayer")
		assert.is_not_nil(trigger)
		assert.are_not.equal(0, bit.band(trigger.skillCfg.keywordFlags, KeywordFlag.Trap))
	end)

	it("applies increased Trap Damage to the damage of a thrown Trap", function()
		setupFireTrap()
		selectSkill("FireTrapPlayer")
		local base = build.calcsTab.mainOutput.AverageDamage
		assert.is_true(base > 0)

		newBuild()
		setupFireTrap("100% increased Trap Damage")
		selectSkill("FireTrapPlayer")
		assert.is_near(base * 2, build.calcsTab.mainOutput.AverageDamage, base * 0.01)
	end)

	it("applies Cooldown Recovery Rate for throwing Traps to the Trap throw", function()
		setupFireTrap()
		selectSkill("FireTrapThrowPlayer")
		local baseCooldown = build.calcsTab.mainOutput.Cooldown
		assert.is_not_nil(baseCooldown)

		newBuild()
		setupFireTrap("100% increased Cooldown Recovery Rate for throwing Traps")
		selectSkill("FireTrapThrowPlayer")
		assert.is_near(baseCooldown / 2, build.calcsTab.mainOutput.Cooldown, 0.01)
	end)
end)
