describe("TestShadowCoinsPassives", function()
	before_each(function()
		newBuild()
	end)

	local function recalculate()
		build.buildFlag = true
		runCallback("OnFrame")
	end

	it("joins multiline csd tooltip wraps cleanly on Dagger, Coin, and Rune data", function()
		assert.is_nil(data.itemBases["Metadata/Items/Weapons/OneHandWeapons/Daggers/FourDagger8"].implicit:find("\n", 1, true))
		assert.are.equals("Allies in your Presence gain added Attack Damage equal to (10-12)% of your main hand Weapon's damage", data.itemMods["Prospero's Coin"]["AssassinCoinWatchHowIDoIt1"][1])
		assert.are.equals("Prevent +5% of Damage from Deflected Hits if you've Deflected no Hits Recently", data.itemMods.Runes["Carved Cunning"]["body armour"][1])
	end)

	it("exports the 4 missing Shadow Dagger secondary statSets in act_int.lua", function()
		assert.True(#data.skills["ViperStrikePlayer"].statSets >= 2)
		assert.True(#data.skills["ShadowAssaultPlayer"].statSets >= 2)
		assert.True(#data.skills["BladeOfNightPlayer"].statSets >= 2)
		assert.True(#data.skills["PestilentVolleyPlayer"].statSets >= 2)
	end)

	it("parses Weak Points (36479) and all Prospero's Coin modifiers cleanly", function()
		local weakPoints = build.spec.tree.nodes[36479]
		assert.is_not_nil(weakPoints)
		for _, line in ipairs(weakPoints.sd or {}) do
			local _, extra = modLib.parseMod(line)
			assert.is_nil(extra, "Unparsed remainder on Weak Points line: " .. line .. " -> " .. tostring(extra))
		end

		-- Sample Prospero's Coin mods that previously failed due to multiline wraps or missing patterns
		local sampleLines = {
			"Prevent +5% of Damage from Deflected Hits if you've Deflected no Hits Recently",
			"10% increased Attack Speed if you've inflicted a Damaging Ailment in the past 8 seconds",
			"10% increased Attack Speed if your Hits have Extracted Impale in the past 8 seconds",
			"Dagger Skills have 25% chance to double number of Projectiles fired",
			"Prevent +15% of Damage from Deflected Critical Hits",
		}
		for _, line in ipairs(sampleLines) do
			local mods, extra = modLib.parseMod(line)
			assert.is_nil(extra, "Unexpected extra on: " .. line .. " -> " .. tostring(extra))
			assert.True(mods and #mods > 0, "Expected parsed mod for: " .. line)
		end
	end)

	it("scales Sharpened Storm DoubleProjectilesChance and Brush Off DeflectedCritEffect", function()
		local d1 = new("Item"):Item("Rarity: NORMAL\nCinquedea")
		build.itemsTab:AddItem(d1, true)
		build.itemsTab.slots["Weapon 1"]:SetSelItemId(d1.id)
		build.configTab.input.customMods = "Dagger Skills have 50% chance to double number of Projectiles fired\nPrevent +15% of Damage from Deflected Critical Hits\n+500 to Deflection Rating"
		build.configTab:BuildModList()
		build.skillsTab:PasteSocketGroup("Cobra Lash 20/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		recalculate()
		assert.are.equals(50, build.calcsTab.mainEnv.player.mainSkill.skillModList:Sum("BASE", build.calcsTab.mainEnv.player.mainSkill.skillCfg, "DoubleProjectilesChance"))
		assert.True((build.calcsTab.mainOutput.DeflectedCritEffect or 0) > (build.calcsTab.mainOutput.DeflectEffect or 0))

		-- Verify Sharpened Storm does not apply to non-Dagger projectile skills
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		recalculate()
		assert.are.equals(0, build.calcsTab.mainEnv.player.mainSkill.skillModList:Sum("BASE", build.calcsTab.mainEnv.player.mainSkill.skillCfg, "DoubleProjectilesChance"))
	end)

	it("switches Trap Stealth Trigger Order conditions cleanly across 1st, 2nd, and 3rd Trap", function()
		build.configTab.input.customMods = "First Trap: +20% Surpassing Chance to Rearm\nSecond Trap: +40% Surpassing Chance to Rearm\nThird Trap: +60% Surpassing Chance to Rearm"
		build.configTab.input.trapStealthTriggerOrder = "1"
		build.configTab:BuildModList()
		recalculate()
		assert.is_true(build.calcsTab.mainEnv.player.modDB:GetCondition("TrapTriggerOrder1"))
		assert.is_nil(build.calcsTab.mainEnv.player.modDB:GetCondition("TrapTriggerOrder2"))
		assert.is_nil(build.calcsTab.mainEnv.player.modDB:GetCondition("TrapTriggerOrder3"))

		build.configTab.input.trapStealthTriggerOrder = "2"
		build.configTab:BuildModList()
		recalculate()
		assert.is_nil(build.calcsTab.mainEnv.player.modDB:GetCondition("TrapTriggerOrder1"))
		assert.is_true(build.calcsTab.mainEnv.player.modDB:GetCondition("TrapTriggerOrder2"))

		build.configTab.input.trapStealthTriggerOrder = "3"
		build.configTab:BuildModList()
		recalculate()
		assert.is_true(build.calcsTab.mainEnv.player.modDB:GetCondition("TrapTriggerOrder3"))
	end)

	it("ensures no Prospero's Coin mod contains a raw mid-sentence newline wrap", function()
		local coinMods = data.itemMods["Prospero's Coin"]
		assert.is_not_nil(coinMods)
		local total = 0
		for id, entry in pairs(coinMods) do
			total = total + 1
			for _, line in ipairs(entry) do
				assert.is_nil(line:find("\n", 1, true), "Unexpected newline in Coin mod " .. id .. ": " .. line)
			end
		end
		assert.True(total >= 300)
	end)
end)
