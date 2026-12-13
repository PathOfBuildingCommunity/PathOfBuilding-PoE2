describe("TestShadowAscendancies", function()
	before_each(function()
		newBuild()
	end)

	local function recalculate()
		build.buildFlag = true
		runCallback("OnFrame")
	end

	local function equipItem(rawText, slotName)
		local item = new("Item"):Item(rawText)
		build.itemsTab:AddItem(item, true)
		build.itemsTab.slots[slotName]:SetSelItemId(item.id)
		recalculate()
		return item
	end

	it("parses Assassin and Infiltrator ascendancy node lines covered by this PR cleanly with zero extra", function()
		-- Lines intentionally deferred to Wave 2 PRs (#2740 Impale, #2770 Ambushing/Stealth/Darkness)
		local deferredNodes = {
			[29322] = true, -- Target: Maligaro's Workshop (Impale / Neurotoxin -> #2740)
			[37563] = true, -- Impale Effect -> #2740
			[4991] = true,  -- Impale Effect -> #2740
			[25344] = true, -- Reduced Enemy Detection Range (Stealth -> #2770)
			[11312] = true, -- Into the Shadows (Stealth -> #2770)
			[63282] = true, -- Dark Fortune (Darkness -> #2770)
			[10414] = true, -- Darkness Effect -> #2770
			[30998] = true, -- Ambush Damage -> #2770
		}
		local failures = {}
		for nodeId, node in pairs(build.spec.tree.nodes) do
			if (node.ascendancyName == "Assassin" or node.ascendancyName == "Infiltrator") and not deferredNodes[nodeId] then
				local statLists = {}
				if node.sd then table.insert(statLists, { label = node.dn, sd = node.sd }) end
				if node.options then
					for _, opt in ipairs(node.options) do
						if opt.sd then table.insert(statLists, { label = (node.dn or "") .. ":" .. (opt.name or ""), sd = opt.sd }) end
					end
				end
				for _, entry in ipairs(statLists) do
					for _, rawLine in ipairs(entry.sd) do
						for line in rawLine:gmatch("[^\n]+") do
							local mods, extra = modLib.parseMod(line, true)
							if not mods or extra then
								table.insert(failures, string.format("[%s %d %s] %s -> extra=%s", node.ascendancyName, nodeId, entry.label or "?", line, tostring(extra)))
							end
						end
					end
				end
			end
		end
		assert.are.same({}, failures)
	end)

	it("scales Critical Weakness with Mark Effect when Assassin's Mark is active", function()
		equipItem("Rarity: NORMAL\nCinquedea", "Weapon 1")
		build.skillsTab:PasteSocketGroup("Viper Strike 20/0  1")
		build.skillsTab:PasteSocketGroup("Assassin's Mark 20/0  1")
		build.mainSocketGroup = 1
		build.configTab.input.conditionEnemyCriticalWeakness = true
		build.configTab.input.enemyCriticalWeaknessStacks = 10
		build.configTab:BuildModList()
		recalculate()
		local baseCrit = build.calcsTab.mainOutput.PreEffectiveCritChance

		build.configTab.input.customMods = "50% increased Effect of your Mark Skills"
		build.configTab:BuildModList()
		recalculate()
		assert.True(build.calcsTab.mainOutput.PreEffectiveCritChance > baseCrit)
	end)

	it("scales Stolen Sight Accuracy, Evasion, and Crit with Blind Effect (and suppresses in Stealth)", function()
		equipItem("Rarity: NORMAL\nCinquedea", "Weapon 1")
		equipItem("Rarity: NORMAL\nKeth Raiment\nEvasion: 500", "Body Armour")
		build.skillsTab:PasteSocketGroup("Viper Strike 20/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		build.configTab.input.enemyIsBoss = "None"
		build.configTab.input.conditionEnemyBlinded = true
		build.configTab:BuildModList()
		recalculate()
		local baseEva = build.calcsTab.mainOutput.Evasion
		local baseCrit = build.calcsTab.mainOutput.PreEffectiveCritChance

		build.configTab.input.customMods = "You have Stolen Sight while a Blinded enemy is in your Presence"
		build.configTab:BuildModList()
		recalculate()
		local stolenEva = build.calcsTab.mainOutput.Evasion
		local stolenCrit = build.calcsTab.mainOutput.PreEffectiveCritChance
		assert.are.near(baseEva * 1.2, stolenEva, 2)
		assert.True(stolenCrit > baseCrit)

		-- Scale with +50% Blind Effect -> +30% more Evasion instead of +20%
		build.configTab.input.customMods = "You have Stolen Sight while a Blinded enemy is in your Presence\n50% increased Blind Effect"
		build.configTab:BuildModList()
		recalculate()
		assert.are.near(baseEva * 1.3, build.calcsTab.mainOutput.Evasion, 2)

		-- In Stealth: no Presence, so Stolen Sight deactivates
		build.configTab.input.conditionInStealth = true
		build.configTab:BuildModList()
		recalculate()
		assert.are.near(baseEva, build.calcsTab.mainOutput.Evasion, 2)
	end)

	it("computes Target: Cadigan's Forge additive Runic Ward without reducing Body Armour Armour/Evasion", function()
		equipItem([[Rarity: RARE
Test Armour
Scale Mail
Armour: 250
Evasion: 250
Implicits: 0]], "Body Armour")
		recalculate()
		local baseArmour = build.calcsTab.mainOutput.Armour
		local baseEvasion = build.calcsTab.mainOutput.Evasion
		local baseWard = build.calcsTab.mainOutput.Ward or 0

		build.configTab.input.customMods = [[
			+1 to maximum Runic Ward per 5 Armour and Evasion on Equipped Body Armour
			+2 to maximum Runic Ward per 5 Energy Shield on Equipped Body Armour
		]]
		build.configTab:BuildModList()
		recalculate()
		assert.are.equals(baseArmour, build.calcsTab.mainOutput.Armour)
		assert.are.equals(baseEvasion, build.calcsTab.mainOutput.Evasion)
		assert.True(build.calcsTab.mainOutput.Ward > baseWard)
	end)

	it("applies Killstreak milestones including Unique-only Culling Strike at 1000 without NaN", function()
		equipItem("Rarity: NORMAL\nCinquedea", "Weapon 1")
		equipItem("Rarity: NORMAL\nKeth Raiment\nEvasion: 500", "Body Armour")
		build.skillsTab:PasteSocketGroup("Viper Strike 20/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		build.configTab.input.customMods = "Gain 1 Killstreak per Power of slain enemies"
		build.configTab.input.enemyIsBoss = "None"
		build.configTab:BuildModList()
		recalculate()
		local baseEva = build.calcsTab.mainOutput.Evasion
		local baseSpeed = build.calcsTab.mainOutput.Speed

		build.configTab.input.killstreakCount = 1000
		build.configTab:BuildModList()
		recalculate()
		assert.are.near(baseEva * 1.15, build.calcsTab.mainOutput.Evasion, 2)
		assert.True(build.calcsTab.mainOutput.Speed > baseSpeed)
		-- Normal enemy must NOT get Unique-only Culling Strike
		assert.are.equals(0, build.calcsTab.mainOutput.CullPercent)
		assert.are.equals(1, build.calcsTab.mainOutput.CullMultiplier)

		-- Switch to Boss (Unique): Unique Culling Strike activates (+100% threshold -> 10%)
		build.configTab.input.enemyIsBoss = "Boss"
		build.configTab:BuildModList()
		recalculate()
		assert.True(build.calcsTab.mainOutput.CullPercent > 0 and build.calcsTab.mainOutput.CullPercent < 100)
		assert.True(build.calcsTab.mainOutput.CullMultiplier > 1 and build.calcsTab.mainOutput.CullMultiplier < math.huge)
	end)

	it("models Lethal Venom 50% re-inflicted Necrotic Poison with unscalable 16s duration", function()
		equipItem("Rarity: NORMAL\nCinquedea", "Weapon 1")
		build.skillsTab:PasteSocketGroup("Viper Strike 20/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		recalculate()
		local basePoisonDPS = build.calcsTab.mainOutput.PoisonDPS

		build.configTab.input.customMods = [[
			Poisons you inflict deal Damage 30% faster
			Cannot inflict non-Necrotic Poison on targets already inflicted with non-Necrotic Poison
			Non-Necrotic Poison you inflict has 50% chance to be re-inflicted as Necrotic Poison after expiring, with an unscalable duration of 16 seconds
		]]
		build.configTab:BuildModList()
		recalculate()
		assert.are.near(16, build.calcsTab.mainOutput.LethalVenomNecroticDuration, 1e-4)
		assert.True((build.calcsTab.mainOutput.LethalVenomNecroticStacks or 0) > 0)
		assert.True(build.calcsTab.mainOutput.PoisonDPS > basePoisonDPS * 2)
	end)

	it("wires Maligaro's Perfection, Leave No Trace, and Expert Planning", function()
		assert.is_not_nil(data.itemBases["Metadata/Items/MaligarosPerfectionArm"])
		local mods, extra = modLib.parseMod("Grants Item: Maligaro's Perfection", true)
		assert.is_nil(extra)
		assert.are.equals(2, #mods)

		-- Leave No Trace turns non-persistent Area Fire skills into Detonators
		build.configTab.input.customMods = "Non-Persistent Area Fire Skills are Detonators\nSkills detonated by Detonators deal 20% more Damage"
		build.configTab:BuildModList()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		recalculate()
		assert.is_true(build.calcsTab.mainEnv.player.mainSkill.skillTypes[SkillType.Detonator])

		-- Expert Planning gives +1 AdditionalCooldownUses to non-instant cooldown skills
		local epMods, epExtra = modLib.parseMod("Non-Instant Skills with Cooldowns have +1 Cooldown Use", true)
		assert.is_nil(epExtra)
		assert.are.equals("AdditionalCooldownUses", epMods[1].name)
	end)

	it("handles Cadigan's Forge safely with empty Body Armour and Energy Shield Body Armour", function()
		-- Empty Body Armour must not crash and adds 0 Ward
		build.configTab.input.customMods = "+1 to Maximum Runic Ward per 5 Armour and Evasion on Equipped Body Armour\n+1 to Maximum Runic Ward per 5 Energy Shield on Equipped Body Armour"
		build.configTab:BuildModList()
		recalculate()
		assert.are.equals(0, build.calcsTab.mainOutput.Ward or 0)

		-- Energy Shield Body Armour adds Ward without subtracting Energy Shield
		equipItem("Rarity: NORMAL\nElementalist Robe", "Body Armour")
		assert.True((build.calcsTab.mainOutput.EnergyShield or 0) >= 100)
		assert.True((build.calcsTab.mainOutput.Ward or 0) >= 20)
	end)

	it("keeps Lethal Venom Necrotic Poison duration unscalable at 16s and guards Killstreak thresholds", function()
		equipItem("Rarity: NORMAL\nCinquedea", "Weapon 1")
		build.skillsTab:PasteSocketGroup("Viper Strike 20/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		build.configTab.input.customMods = [[
			100% increased Poison Duration
			Cannot inflict non-Necrotic Poison on targets already inflicted with non-Necrotic Poison
			Non-Necrotic Poison you inflict has 50% chance to be re-inflicted as Necrotic Poison after expiring, with an unscalable duration of 16 seconds
			Gain 1 Killstreak per Power of slain Enemies
		]]
		build.configTab.input.killstreakCount = 249
		build.configTab:BuildModList()
		recalculate()
		assert.are.near(16, build.calcsTab.mainOutput.LethalVenomNecroticDuration, 1e-4)
		local speedAt249 = build.calcsTab.mainOutput.Speed

		-- Crossing 250 Killstreak activates +8% increased Skill Speed
		build.configTab.input.killstreakCount = 250
		build.configTab:BuildModList()
		recalculate()
		assert.True(build.calcsTab.mainOutput.Speed > speedAt249)
	end)
end)
