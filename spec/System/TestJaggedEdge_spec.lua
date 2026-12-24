describe("TestJaggedEdge", function()
	before_each(function()
		newBuild()
	end)

	local function setup(shards)
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Plated Mace
		]])
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")
		build.skillsTab:PasteSocketGroup("Jagged Edge 20/0 1")
		runCallback("OnFrame")
		build.skillsTab:PasteSocketGroup("Boneshatter 20/0 1")
		runCallback("OnFrame")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		build.configTab.input.jaggedEdgeShards = shards
		build.configTab:BuildModList()
		build.buildFlag = true
		runCallback("OnFrame")
		local mainSkill = build.calcsTab.mainEnv.player.mainSkill
		assert.are.equals("Boneshatter", mainSkill.activeEffect.grantedEffect.name)
		return mainSkill.skillModList:Sum("BASE", mainSkill.skillCfg, "PhysicalMin"), mainSkill.skillModList:Sum("BASE", mainSkill.skillCfg, "PhysicalMax")
	end

	-- Jagged Edge level 20 stats: maximum Shards, then minimum and maximum added Physical Damage per Shard
	local levelStats = data.skills.JaggedEdgePlayer.statSets[1].levels[20]
	local maxShards, minPerShard, maxPerShard = levelStats[1], levelStats[2], levelStats[3]

	it("grants added Physical Damage with Melee Attacks per Shard", function()
		local baseMin, baseMax = setup(0)

		newBuild()
		local min, max = setup(2)
		assert.are.equals(baseMin + 2 * minPerShard, min)
		assert.are.equals(baseMax + 2 * maxPerShard, max)
	end)

	it("limits the Shards to the skill's maximum", function()
		local baseMin, baseMax = setup(0)

		newBuild()
		local min, max = setup(maxShards + 10)
		assert.are.equals(baseMin + maxShards * minPerShard, min)
		assert.are.equals(baseMax + maxShards * maxPerShard, max)
	end)
end)
