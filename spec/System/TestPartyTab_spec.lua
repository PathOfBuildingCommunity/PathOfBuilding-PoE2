describe("PartyTab", function()
	before_each(function()
		newBuild()
	end)

	it("parses decimal tagged party member stats without treating the value as a nested key", function()
		local partyTab = build.partyTab

		local ok, err = pcall(function()
			partyTab:ParseBuffs(
				partyTab.actor["modDB"],
				"MovementSpeedMod|percent|max=129.6",
				"PartyMemberStats",
				partyTab.actor["output"]
			)
		end)

		assert.True(ok, err)
		assert.True(math.abs(1.296 - partyTab.actor["output"].MovementSpeedMod) < 0.000001)
	end)

	it("preserves existing nested party member stats when parsing another stat for the same output table", function()
		local partyTab = build.partyTab

		partyTab:ParseBuffs(
			partyTab.actor["modDB"],
			"MainHand.CritChance=4.5\nMainHand.Speed=1.2",
			"PartyMemberStats",
			partyTab.actor["output"]
		)

		assert.are.equals(4.5, partyTab.actor["output"].MainHand.CritChance)
		assert.are.equals(1.2, partyTab.actor["output"].MainHand.Speed)
	end)

	it("imports exported marks and curses into their own slots", function()
		build.partyTab.enableExportBuffs = true
		build.skillsTab:PasteSocketGroup("Freezing Mark 20/0  1")
		build.skillsTab:PasteSocketGroup("Despair 20/0  1")
		runCallback("OnFrame")
		local exported = build.partyTab:exportBuffs("Curse")

		newBuild()
		local partyTab = build.partyTab
		partyTab:ParseBuffs(partyTab.actor["Curse"], exported, "Curse", partyTab.controls.simpleCurses)
		assert.truthy(partyTab.actor["Curse"]["Mark"]["Freezing Mark"])
		assert.truthy(partyTab.actor["Curse"]["Curse"]["Despair"])
		assert.truthy(partyTab.controls.simpleCurses.label:find("Freezing Mark"))

		build.buildFlag = true
		runCallback("OnFrame")
		local enemyDB = build.calcsTab.mainEnv.enemyDB
		assert.True(enemyDB.conditions["Marked"])
		assert.True(enemyDB.conditions["Cursed"])
		assert.True(enemyDB:More(nil, "FreezeBuildup") > 1)
	end)
end)
