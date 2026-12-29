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

	it("applies increased Arrow Speed to bow damage with Feathered Fletching (issue #2520)", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
		New Item
		Heavy Bow
		]])
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Lightning Arrow 20/0  1")
		build.mainSocketGroup = 1
		build.configTab.input.customMods = [[
		Increases and Reductions to Projectile Speed also apply to Damage with Bows
		]]
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local function incDamage()
			local mainSkill = build.calcsTab.mainEnv.player.mainSkill
			local cfg = { flags = bit.bor(mainSkill.skillCfg.flags, ModFlag.Hit), keywordFlags = mainSkill.skillCfg.keywordFlags }
			return mainSkill.skillModList:Sum("INC", cfg, "Damage")
		end
		local baseInc = incDamage()

		build.configTab.input.customMods = [[
		Increases and Reductions to Projectile Speed also apply to Damage with Bows
		50% increased Arrow Speed
		]]
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local skillCfg = build.calcsTab.mainEnv.player.mainSkill.skillCfg
		assert.are_not.equals(0, bit.band(skillCfg.flags, ModFlag.Bow))
		assert.are_not.equals(0, bit.band(skillCfg.keywordFlags, KeywordFlag.Arrow))
		assert.are.equals(baseInc + 50, incDamage())
	end)

	it("applies increased Arrow Speed to projectile damage with Ballistics", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
		New Item
		Heavy Bow
		]])
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Lightning Arrow 20/0  1\nBallistics 1/0  1")
		build.mainSocketGroup = 1
		runCallback("OnFrame")
		local function incDamage()
			local mainSkill = build.calcsTab.mainEnv.player.mainSkill
			return mainSkill.skillModList:Sum("INC", mainSkill.skillCfg, "Damage")
		end
		local baseInc = incDamage()

		build.configTab.input.customMods = [[
		50% increased Arrow Speed
		]]
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local skillCfg = build.calcsTab.mainEnv.player.mainSkill.skillCfg
		assert.are_not.equals(0, bit.band(skillCfg.flags, ModFlag.Bow))
		assert.are_not.equals(0, bit.band(skillCfg.keywordFlags, KeywordFlag.Arrow))
		assert.are.equals(baseInc + 50, incDamage())
	end)
end)
