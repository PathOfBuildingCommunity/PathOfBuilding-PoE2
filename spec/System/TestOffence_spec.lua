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

	it("applies increased Arrow Speed to bow damage with Feathered Fletching (issue #2520)", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
		New Item
		Heavy Bow
		]])
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Bow Shot 20/0  1")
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

	it("applies increased Arrow Speed to projectile damage with Projectile Acceleration III", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
		New Item
		Heavy Bow
		]])
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Bow Shot 20/0  1\nProjectile Acceleration III 1/0  1")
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
