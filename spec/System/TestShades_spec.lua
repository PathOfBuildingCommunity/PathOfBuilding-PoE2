describe("TestShades", function()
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

	it("initializes Shade Limit to 3 and scales with Dissimulation and Deceptive Coin", function()
		recalculate()
		assert.are.equals(3, build.calcsTab.mainOutput.ActiveShadeLimit)

		build.configTab.input.customMods = [[
			+1 to Shade Limit
			+1 to Shade Limit
		]]
		build.configTab:BuildModList()
		recalculate()
		assert.are.equals(5, build.calcsTab.mainOutput.ActiveShadeLimit)
	end)

	it("calculates Shade Life on Shroud and scales with Resilient Shades support and Shade Life passives", function()
		equipItem("Rarity: NORMAL\nCinquedea", "Weapon 1")
		build.skillsTab:PasteSocketGroup("Shroud 20/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		recalculate()
		local baseShadeLife = build.calcsTab.mainOutput.ShadeLife
		assert.True((baseShadeLife or 0) > 0)
		assert.are.near(6, build.calcsTab.mainOutput.ShadeDuration, 1e-4)

		-- Add Resilient Shades I (+50% MORE Shade Life) + 25% increased Shade maximum Life
		build.skillsTab.socketGroupList[build.mainSocketGroup].enabled = false
		build.skillsTab:PasteSocketGroup("Shroud 20/0  1\nResilient Shades I 1/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		build.configTab.input.customMods = "Shades have 25% increased maximum Life\n20% increased Shade duration"
		build.configTab:BuildModList()
		recalculate()
		assert.are.near(math.floor(baseShadeLife * 1.25 * 1.5), build.calcsTab.mainOutput.ShadeLife, 2)
		assert.are.near(7.2, build.calcsTab.mainOutput.ShadeDuration, 1e-3)
	end)

	it("wires Perfect Crime 20% hit mitigation from Shade Life into TotalHitPool and Max Hit", function()
		equipItem("Rarity: NORMAL\nCinquedea", "Weapon 1")
		build.skillsTab:PasteSocketGroup("Shroud 20/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		recalculate()
		local basePhysMaxHit = build.calcsTab.mainOutput.PhysicalMaximumHitTaken

		local mods, extra = modLib.parseMod("20% of Damage from Hits is taken from your nearest Shade's Life before you")
		assert.is_nil(extra)
		assert.are.equals("TakenFromShadesBeforeYou", mods[1].name)

		build.configTab.input.customMods = "20% of Damage from Hits is taken from your nearest Shade's Life before you"
		build.configTab:BuildModList()
		recalculate()
		assert.are.equals(20, build.calcsTab.mainOutput.ShadeAllyDamageMitigation)
		assert.True((build.calcsTab.mainOutput.TotalShadeLife or 0) > 0)
		assert.True(build.calcsTab.mainOutput.PhysicalMaximumHitTaken > basePhysMaxHit)
	end)

	it("applies Shade Damage scaling and Veil Beyond Death 100% Phys-to-Chaos Spectral conversion on Shade skills", function()
		equipItem("Rarity: NORMAL\nCinquedea", "Weapon 1")
		build.skillsTab:PasteSocketGroup("Shadow Assault 20/0  1")
		local sgIdx = #build.skillsTab.socketGroupList
		build.mainSocketGroup = sgIdx
		recalculate()
		-- Select ShadowAssaultShadeStabPlayer
		local sg = build.skillsTab.socketGroupList[sgIdx]
		for idx, disp in ipairs(sg.displaySkillList or {}) do
			if disp.activeEffect.grantedEffect.id == "ShadowAssaultShadeStabPlayer" then
				sg.mainActiveSkill = idx
				break
			end
		end
		recalculate()
		local baseAvg = build.calcsTab.mainOutput.AverageDamage
		assert.True((build.calcsTab.mainOutput.MainHand.PhysicalMax or 0) > 0)

		build.configTab.input.customMods = "50% increased damage with Shades\nYour Shades are Spectral"
		build.configTab:BuildModList()
		recalculate()
		assert.True(build.calcsTab.mainOutput.AverageDamage > baseAvg)
		assert.are.equals(0, build.calcsTab.mainOutput.MainHand.PhysicalMax or 0)
		assert.True((build.calcsTab.mainOutput.MainHand.ChaosMax or 0) > 0)

		-- Also verify ExplodeShadowIllusionPlayer scales with ShadeDamage
		newBuild()
		build.skillsTab:PasteSocketGroup("Shadow Illusion 20/0  1")
		local siIdx = #build.skillsTab.socketGroupList
		build.mainSocketGroup = siIdx
		recalculate()
		local siGroup = build.skillsTab.socketGroupList[siIdx]
		for idx, disp in ipairs(siGroup.displaySkillList or {}) do
			if disp.activeEffect.grantedEffect.id == "ExplodeShadowIllusionPlayer" then
				siGroup.mainActiveSkill = idx
				break
			end
		end
		recalculate()
		local baseExplode = build.calcsTab.mainOutput.AverageDamage
		assert.True((baseExplode or 0) > 0)
		build.configTab.input.customMods = "50% increased damage with Shades"
		build.configTab:BuildModList()
		recalculate()
		assert.are.near(baseExplode * 1.5, build.calcsTab.mainOutput.AverageDamage, baseExplode * 0.02)
	end)

	it("applies Haunted +10% more Damaging Ailment Effect on enemyDB", function()
		equipItem("Rarity: NORMAL\nCinquedea", "Weapon 1")
		build.configTab.input.enemyIsBoss = "None"
		build.configTab.input.enemyChaosResist = 0
		build.configTab:BuildModList()
		build.skillsTab:PasteSocketGroup("Viper Strike 20/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		recalculate()
		local basePoison = build.calcsTab.mainOutput.PoisonDPS

		build.configTab.input.conditionEnemyHaunted = true
		build.configTab:BuildModList()
		recalculate()
		assert.are.near(basePoison * 1.1, build.calcsTab.mainOutput.PoisonDPS, 1e-2)
	end)

	it("scales Ambushing melee Hit DPS with echoing Shades without inflating single-hit Poison base", function()
		equipItem("Rarity: NORMAL\nSpiked Club", "Weapon 1")
		build.configTab.input.customMods = "100% chance to Poison on Hit"
		build.configTab:BuildModList()
		build.skillsTab:PasteSocketGroup("skillId:MeleeMacePlayer Mace Strike 20/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		recalculate()
		local baseDPS = build.calcsTab.mainOutput.TotalDPS
		local basePoisonHit = build.calcsTab.mainOutput.PoisonUnmitigatedDamage
		assert.True(baseDPS > 0 and basePoisonHit > 0)

		build.configTab.input.multiplierActiveShades = 2
		build.configTab.input.conditionShadesEchoing = true
		build.configTab:BuildModList()
		recalculate()
		-- 2 echoing Shades at 50% each = +100% MORE Hit DPS (2x total)
		assert.are.near(baseDPS * 2, build.calcsTab.mainOutput.TotalDPS, baseDPS * 0.02)
		assert.are.near(basePoisonHit, build.calcsTab.mainOutput.PoisonUnmitigatedDamage, 1e-3)
	end)

	it("caps Perfect Crime Shade Life at ActiveShadeLimit and stays finite without infinite EHP", function()
		equipItem("Rarity: NORMAL\nCinquedea", "Weapon 1")
		build.skillsTab:PasteSocketGroup("Shroud 20/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		build.configTab.input.customMods = "20% of Damage from Hits is taken from your nearest Shade's Life before you"
		build.configTab.input.multiplierActiveShades = 1
		build.configTab:BuildModList()
		recalculate()
		local singleShadeLife = build.calcsTab.mainOutput.TotalShadeLife
		assert.True((singleShadeLife or 0) > 0)

		-- Requesting 10 active Shades must cap at base ActiveShadeLimit (3)
		build.configTab.input.multiplierActiveShades = 10
		build.configTab:BuildModList()
		recalculate()
		assert.are.equals(singleShadeLife * 3, build.calcsTab.mainOutput.TotalShadeLife)
		assert.True(build.calcsTab.mainOutput.PhysicalMaximumHitTaken < math.huge)
		assert.True((build.calcsTab.mainOutput.TotalEHP or 0) < math.huge)
	end)
end)
