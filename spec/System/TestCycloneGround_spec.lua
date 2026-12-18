describe("TestCycloneGround", function()
	local function recalculate()
		build.configTab:BuildModList()
		build.buildFlag = true
		runCallback("OnFrame")
		return build.calcsTab.mainEnv.player.mainSkill
	end

	local function gain(skill, element)
		return skill.skillModList:Sum("BASE", skill.skillCfg, "SkillDamageGainAs" .. element)
	end

	before_each(function()
		newBuild()
		build.itemsTab:CreateDisplayItemFromRaw("Rarity: Normal\nCorroded Longsword")
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Cyclone 20/0  1")
		runCallback("OnFrame")
	end)

	it("gains no elemental damage without elemental ground", function()
		local skill = recalculate()
		assert.are.equals("Cyclone", skill.activeEffect.grantedEffect.name)
		assert.are.equals(0, gain(skill, "Fire"))
		assert.are.equals(0, gain(skill, "Lightning"))
		assert.are.equals(0, gain(skill, "Cold"))
	end)

	it("gains 50% as Cold over Chilled Ground", function()
		build.configTab.input.cycloneChilledGround = true
		local skill = recalculate()
		assert.are.equals(50, gain(skill, "Cold"))
		assert.are.equals(0, gain(skill, "Fire"))
		assert.are.equals(0, gain(skill, "Lightning"))
	end)

	it("scales the gain with The Taming's chance to count as boosted", function()
		build.configTab.input.customMods = "Wind Skills which can be boosted by Elemental Ground Surfaces have a 40% chance to count as being boosted by Ignited Ground"
		local skill = recalculate()
		assert.are.equals(20, gain(skill, "Fire"))
	end)

	it("counts Wake of Destruction's Shocked Ground, capped at a 100% chance", function()
		build.configTab.input.customMods = "Drop Shocked Ground while moving, lasting 8 seconds\nWind Skills which can be boosted by Elemental Ground Surfaces have a 40% chance to count as being boosted by Shocked Ground"
		local skill = recalculate()
		assert.are.equals(50, gain(skill, "Lightning"))
	end)
end)
