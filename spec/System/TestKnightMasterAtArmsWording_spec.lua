describe("TestKnightMasterAtArmsWording", function()
	before_each(function()
		newBuild()
	end)

	local function setConfig(mods, rareOrUniqueEnemies)
		local configTab = build.configTab
		configTab.configSets[configTab.activeConfigSetId].customModsList = { { title = "Default", enabled = true, text = mods } }
		configTab.input.multiplierNearbyRareOrUniqueEnemies = rareOrUniqueEnemies
		configTab:BuildModList()
		runCallback("OnFrame")
	end

	local function equipMace()
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Plated Mace
		]])
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")
	end

	it("parses the new Knight and Master at Arms lines", function()
		for _, line in ipairs({
			"15% more Damage while a single Rare or Unique enemy is in your Presence",
			"15% less Damage taken while a single Rare or Unique enemy is in your Presence",
			"Martial Weapons have 20% reduced Attribute Requirements",
			"Attacks gain added Physical damage equal to 15% of their Life Cost",
		}) do
			local mods, extra = modLib.parseMod(line)
			assert.is_nil(extra, line)
			assert.is_not_nil(mods, line)
		end
	end)

	it("applies Lead the Crusade only while exactly one Rare or Unique enemy is in your Presence", function()
		local line = "15% more Damage while a single Rare or Unique enemy is in your Presence\n15% less Damage taken while a single Rare or Unique enemy is in your Presence"
		setConfig(line, 1)
		local modDB = build.calcsTab.mainEnv.player.modDB
		assert.is_near(1.15, modDB:More(nil, "Damage"), 0.0001)
		assert.is_near(0.85, modDB:More(nil, "DamageTaken"), 0.0001)

		newBuild()
		setConfig(line, 2)
		modDB = build.calcsTab.mainEnv.player.modDB
		assert.are.equals(1, modDB:More(nil, "Damage"))
		assert.are.equals(1, modDB:More(nil, "DamageTaken"))

		newBuild()
		setConfig(line, 0)
		modDB = build.calcsTab.mainEnv.player.modDB
		assert.are.equals(1, modDB:More(nil, "Damage"))
		assert.are.equals(1, modDB:More(nil, "DamageTaken"))
	end)

	it("reduces the Attribute Requirements of Martial Weapons only", function()
		equipMace()
		setConfig("")
		local baseReq = build.calcsTab.mainOutput["StrRequirementsOnWeapon 1"]
		assert.is_true(baseReq > 0)

		setConfig("Martial Weapons have 20% reduced Attribute Requirements")
		local output = build.calcsTab.mainOutput
		assert.is_near(0.8, output.GlobalWeaponAttributeRequirements, 0.0001)
		assert.are.equals(1, output.GlobalItemAttributeRequirements)
		assert.are.equals(math.floor(baseReq * 0.8), output["StrRequirementsOnWeapon 1"])
	end)

	it("adds Physical damage to Attacks equal to a percentage of their Life Cost", function()
		equipMace()
		build.skillsTab:PasteSocketGroup("Boneshatter 20/0 1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		runCallback("OnFrame")
		setConfig("Skill Mana Costs Converted to Life Costs")
		local mainSkill = build.calcsTab.mainEnv.player.mainSkill
		assert.are.equals("BoneshatterPlayer", mainSkill.activeEffect.grantedEffect.id)
		local lifeCost = build.calcsTab.mainOutput.LifeCost
		assert.is_true(lifeCost > 0)
		local baseMin = mainSkill.skillModList:Sum("BASE", mainSkill.skillCfg, "PhysicalMin")
		local baseMax = mainSkill.skillModList:Sum("BASE", mainSkill.skillCfg, "PhysicalMax")
		local baseHit = build.calcsTab.mainOutput.MainHand.PhysicalMin

		setConfig("Skill Mana Costs Converted to Life Costs\nAttacks gain added Physical damage equal to 15% of their Life Cost")
		mainSkill = build.calcsTab.mainEnv.player.mainSkill
		local added = math.floor(build.calcsTab.mainOutput.LifeCost * 15 / 100)
		assert.is_true(added > 0)
		assert.are.equals(baseMin + added, mainSkill.skillModList:Sum("BASE", mainSkill.skillCfg, "PhysicalMin"))
		assert.are.equals(baseMax + added, mainSkill.skillModList:Sum("BASE", mainSkill.skillCfg, "PhysicalMax"))
		assert.is_true(build.calcsTab.mainOutput.MainHand.PhysicalMin > baseHit)
	end)
end)
