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
		build.skillsTab:PasteSocketGroup("Chaos Bolt 1/0  1\nPoison I 1/0  1\n")
		runCallback("OnFrame")

		local baseEffMult = build.calcsTab.mainOutput.PoisonEffMult
		assert.True(baseEffMult and baseEffMult > 0)

		build.configTab.input.customMods = "Nearby enemies take 10% increased Chaos Damage"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.are.equals(1.1, build.calcsTab.mainOutput.PoisonEffMult)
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
end)
