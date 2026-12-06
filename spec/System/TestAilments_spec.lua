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
end)
