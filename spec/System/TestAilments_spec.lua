describe("TestAilments", function()
	before_each(function()
		newBuild()
	end)

	teardown(function()
		-- newBuild() takes care of resetting everything in setup()
	end)

	--TODO: Shock not supported currently
	--it("maximum shock value", function()
	--end)

	--TODO: Shock not supported currently
	--it("bleed is buffed by bleed chance", function()
	--end)

	it("does not double count chaos damage taken for chaos poison", function()
		build.skillsTab:PasteSocketGroup("skillId:WeaponGrantedChaosboltPlayer Chaos Bolt 1/0  1\nPoison I 1/0  1\n")
		runCallback("OnFrame")

		local baseEffMult = build.calcsTab.mainOutput.PoisonEffMult
		assert.True(baseEffMult and baseEffMult > 0)

		build.configTab.input.customMods = "Nearby enemies take 10% increased Chaos Damage"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.are.equals(1.1, build.calcsTab.mainOutput.PoisonEffMult)
	end)

	it("aggravates Bleeding Concoction's own bleed without aggravating other attacks", function()
		build.skillsTab:PasteSocketGroup("skillId:BleedingConcoctionPlayer Bleeding Concoction 20/0  1")
		build.skillsTab:PasteSocketGroup("skillId:AcidicConcoctionPlayer Acidic Concoction 20/0  1")
		build.mainSocketGroup = 1
		runCallback("OnFrame")
		local output = build.calcsTab.mainOutput
		assert.are.equals(100, output.BleedChance)
		assert.are.equals(2, output.BleedMagnitudeEffect)

		build.configTab.input.conditionBleedAggravated = true
		build.configTab:BuildModList()
		runCallback("OnFrame")
		assert.are.equals(output.BleedDPS, build.calcsTab.mainOutput.BleedDPS)

		build.mainSocketGroup = 2
		build.configTab.input.conditionBleedAggravated = false
		build.configTab.input.customMods = "100% chance to Bleed on Hit"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		assert.are.equals(1, build.calcsTab.mainOutput.BleedMagnitudeEffect)
	end)

	it("applies Fulminating Concoction's Shock chance and scales Shock magnitude with quality", function()
		build.skillsTab:PasteSocketGroup("skillId:FulminatingConcoctionPlayer Fulminating Concoction 20/0  1")
		build.configTab.input.conditionEnemyShocked = true
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local output = build.calcsTab.mainOutput
		local baseChance = output.MainHand.LightningHitAverage / output.EnemyAilmentThreshold * data.gameConstants.ShockChanceMultiplier
		assert.are.near(3 * baseChance, output.MainHand.ShockChanceOnHit, 1e-9)
		assert.are.equals(30, output.CurrentShock)

		build.skillsTab.socketGroupList[1].gemList[1].quality = 20
		build.buildFlag = true
		runCallback("OnFrame")
		assert.are.equals(36, build.calcsTab.mainOutput.CurrentShock)
	end)

	it("uses damage after enemy resistance for the chance to Shock", function()
		build.skillsTab:PasteSocketGroup("Spark 20/0  1\n")
		build.configTab.input.enemyLightningResist = 0
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local chance = build.calcsTab.mainOutput.ShockChanceOnHit
		assert.True(chance > 0 and chance < 50)

		build.configTab.input.enemyLightningResist = 50
		build.configTab:BuildModList()
		runCallback("OnFrame")
		assert.True(math.abs(chance / 2 - build.calcsTab.mainOutput.ShockChanceOnHit) < 1e-9)
	end)

	it("counts one Ignite per full Flameblast channel", function()
		build.skillsTab:PasteSocketGroup("Flameblast 20/0  1\n")
		build.skillsTab.socketGroupList[1].gemList[1].skillStageCount = 10
		build.configTab.input.customMods = "Hits always Ignite"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local output = build.calcsTab.mainOutput
		assert.are.equals(2.5, output.ChannelTime)
		assert.are.near(output.IgniteDuration / output.ChannelTime, output.IgniteStackPotential, 1e-9)
	end)

	it("adds Flammability from other hits in the last 8 seconds to the chance to Ignite", function()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1\n")
		build.configTab.input.customMods = "Never deal Critical Hits"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local output = build.calcsTab.mainOutput
		local hitRate = (output.HitSpeed or output.Speed) * output.DpsMultiplier * output.HitChance / 100
		local chance = output.IgniteChanceOnHit
		assert.True(chance > 0 and chance < 50)

		build.configTab.input.customMods = "Never deal Critical Hits\n100% more Cast Speed"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local fasterOutput = build.calcsTab.mainOutput
		assert.are.equals(2, (fasterOutput.HitSpeed or fasterOutput.Speed) / (output.HitSpeed or output.Speed))

		-- chance = magnitude * hits in the last 8 seconds, including this one
		assert.True(hitRate * 8 >= 1)
		local magnitude = chance / (hitRate * 8)
		assert.True(math.abs(magnitude * 2 * hitRate * 8 - fasterOutput.IgniteChanceOnHit) < 1e-9)
	end)

	it("parses magnitude of elemental ailments you inflict", function()
		local mods, extra = modLib.parseMod("21% increased Magnitude of Elemental Ailments you inflict")
		assert.is_nil(extra)
		assert.are.equals(3, #mods)
		assert.are.equals("AilmentMagnitude", mods[1].name)
		assert.are.equals(KeywordFlag.Ignite, mods[1].keywordFlags)
		assert.are.equals("EnemyShockMagnitude", mods[2].name)
		assert.are.equals("EnemyChillMagnitude", mods[3].name)
	end)

	it("parses minion magnitude of damaging ailments", function()
		local mods, extra = modLib.parseMod("Minions have 21% increased Magnitude of Damaging Ailments")
		assert.is_nil(extra)
		assert.are.equals("MinionModifier", mods[1].name)
		assert.are.equals("AilmentMagnitude", mods[1].value.mod.name)
		assert.are.equals(21, mods[1].value.mod.value)
	end)

	it("applies magnitude of elemental ailments with spells to spell ignite and shock", function()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1\n")
		runCallback("OnFrame")
		assert.are.equals(1, build.calcsTab.mainOutput.IgniteMagnitudeEffect)

		build.configTab.input.customMods = "21% increased Magnitude of Elemental Ailments you inflict with Spells"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		assert.are.equals(1.21, build.calcsTab.mainOutput.IgniteMagnitudeEffect)

		newBuild()
		build.skillsTab:PasteSocketGroup("Spark 20/0  1\n")
		build.configTab.input.customMods = "21% increased Magnitude of Elemental Ailments you inflict with Spells"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		assert.are.equals(1.21, build.calcsTab.mainOutput.ShockEffectMod)
	end)

	it("applies Searing Flame III hit damage and ignite magnitude modifiers", function()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1\n")
		runCallback("OnFrame")
		local baseHit = build.calcsTab.mainOutput.AverageHit
		assert.are.equals(1, build.calcsTab.mainOutput.IgniteMagnitudeEffect)

		newBuild()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1\nSearing Flame III 20/0  1\n")
		runCallback("OnFrame")
		assert.are.near(baseHit * 0.60, build.calcsTab.mainOutput.AverageHit, baseHit * 0.005)
		assert.are.near(2.5, build.calcsTab.mainOutput.IgniteMagnitudeEffect, 0.005)
	end)
end)
