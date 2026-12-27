describe("TestPassiveScaling", function()
	local function recalculate(customMods)
		if customMods ~= nil then
			build.configTab.input.customMods = customMods
		end
		build.configTab:BuildModList()
		build.modFlag = true
		build.buildFlag = true
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")
		return build.calcsTab.mainOutput
	end

	local function equipItem(slotName, raw)
		build.itemsTab:CreateDisplayItemFromRaw(raw)
		local item = build.itemsTab.displayItem
		build.itemsTab:AddDisplayItem()
		build.itemsTab.slots[slotName]:SetSelItemId(item.id)
		build.itemsTab:PopulateSlots()
		return recalculate()
	end

	local function findNotable(name)
		for _, node in pairs(build.spec.nodes) do
			if node.dn == name then
				return node
			end
		end
		return nil
	end

	local function allocateNotable(name)
		local node = findNotable(name)
		assert.is_not_nil(node)
		assert.is_nil(node.unknown)
		assert.is_nil(node.extra)
		assert.is_true(node.modList ~= nil and #node.modList > 0)
		node.alloc = true
		build.spec.allocNodes[node.id] = node
		return node
	end

	before_each(function()
		newBuild()
		runCallback("OnFrame")
	end)

	describe("Falcon Technique", function()
		it("scales Attack Speed per 20 Dexterity and caps at 12%", function()
			local baseOutput = equipItem("Weapon 1", "Rarity: Normal\nShortsword")
			local baseSpeed = baseOutput.Speed
			assert.is_true(baseSpeed > 0)

			allocateNotable("Falcon Technique")

			local lowOutput = recalculate()
			assert.are.equals(15, lowOutput.Dex)
			assert.are.equals(0, build.calcsTab.mainEnv.player.modDB:Sum("INC", { flags = ModFlag.Attack }, "Speed"))
			assert.are.near(baseSpeed, lowOutput.Speed, 1e-4)

			local midOutput = recalculate("+100 to Dexterity")
			assert.are.equals(115, midOutput.Dex)
			assert.are.equals(5, build.calcsTab.mainEnv.player.modDB:Sum("INC", { flags = ModFlag.Attack }, "Speed"))
			assert.are.near(baseSpeed * 1.05, midOutput.Speed, 1e-3)

			local cappedOutput = recalculate("+400 to Dexterity")
			assert.are.equals(415, cappedOutput.Dex)
			assert.are.equals(12, build.calcsTab.mainEnv.player.modDB:Sum("INC", { flags = ModFlag.Attack }, "Speed"))
			assert.are.near(baseSpeed * 1.12, cappedOutput.Speed, 1e-3)
		end)
	end)

	describe("Ripping Blade and Heavy Blade", function()
		it("scales and caps Attack Speed with Swords per Enemy killed Recently", function()
			local killsControl = build.configTab.varControls.multiplierKilledRecently
			assert.is_not_nil(killsControl)
			assert.is_false(killsControl.shown())

			local baseSwordOutput = equipItem("Weapon 1", "Rarity: Normal\nShortsword")
			local baseSwordSpeed = baseSwordOutput.Speed
			assert.is_true(baseSwordSpeed > 0)

			allocateNotable("Ripping Blade")
			local zeroKillsOutput = recalculate()
			assert.is_true(killsControl.shown())
			assert.are.near(baseSwordSpeed, zeroKillsOutput.Speed, 1e-4)

			build.configTab.input.multiplierKilledRecently = 5
			local fiveKillsOutput = recalculate()
			assert.are.near(baseSwordSpeed * 1.10, fiveKillsOutput.Speed, 1e-3)

			build.configTab.input.multiplierKilledRecently = 15
			local cappedOutput = recalculate()
			assert.are.near(baseSwordSpeed * 1.20, cappedOutput.Speed, 1e-3)

			-- Non-sword attack must not receive Attack Speed with Swords
			build.configTab.input.multiplierKilledRecently = 0
			local baseBowOutput = equipItem("Weapon 1", "Rarity: Normal\nCrude Bow")
			build.configTab.input.multiplierKilledRecently = 15
			local activeBowOutput = recalculate()
			assert.are.near(baseBowOutput.Speed, activeBowOutput.Speed, 1e-4)
		end)

		it("scales and caps Area of Effect for Sword Skills only", function()
			build.skillsTab:PasteSocketGroup("Engage 20/0  1")
			local baseSwordOutput = equipItem("Weapon 1", "Rarity: Normal\nShortsword")
			assert.are.equals("Engage", build.calcsTab.mainEnv.player.mainSkill.activeEffect.grantedEffect.name)
			local baseSwordArea = baseSwordOutput.AreaOfEffectMod
			assert.is_true(baseSwordArea > 0)

			allocateNotable("Heavy Blade")
			local zeroKillsOutput = recalculate()
			assert.are.near(baseSwordArea, zeroKillsOutput.AreaOfEffectMod, 1e-4)

			build.configTab.input.multiplierKilledRecently = 5
			local fiveKillsOutput = recalculate()
			assert.are.near(baseSwordArea * 1.15, fiveKillsOutput.AreaOfEffectMod, 1e-4)

			build.configTab.input.multiplierKilledRecently = 15
			local cappedOutput = recalculate()
			assert.are.near(baseSwordArea * 1.30, cappedOutput.AreaOfEffectMod, 1e-4)

			-- Bow attack must not receive Sword Skills Area of Effect
			build.configTab.input.multiplierKilledRecently = 0
			build.skillsTab:PasteSocketGroup("Escape Shot 20/0  1")
			build.mainSocketGroup = #build.skillsTab.socketGroupList
			local baseBowOutput = equipItem("Weapon 1", "Rarity: Normal\nCrude Bow")
			assert.is_true(baseBowOutput.AreaOfEffectMod > 0)
			build.configTab.input.multiplierKilledRecently = 15
			local activeBowOutput = recalculate()
			assert.are.near(baseBowOutput.AreaOfEffectMod, activeBowOutput.AreaOfEffectMod, 1e-4)

			-- Spell while wielding a Sword must not receive Sword Skills Area of Effect
			equipItem("Weapon 1", "Rarity: Normal\nShortsword")
			build.skillsTab:PasteSocketGroup("Ice Nova 20/0  1")
			build.mainSocketGroup = #build.skillsTab.socketGroupList
			build.configTab.input.multiplierKilledRecently = 0
			local baseSpellOutput = recalculate()
			assert.are.equals("Ice Nova", build.calcsTab.mainEnv.player.mainSkill.activeEffect.grantedEffect.name)
			build.configTab.input.multiplierKilledRecently = 15
			local activeSpellOutput = recalculate()
			assert.are.near(baseSpellOutput.AreaOfEffectMod, activeSpellOutput.AreaOfEffectMod, 1e-4)
		end)
	end)

	describe("Escalating Mayhem and Mechanical Genius", function()
		it("surfaces the past-8s Hazard config option and caps Damage, Life Regen, and Mana Regen", function()
			local past8sControl = build.configTab.varControls.multiplierHazardsTriggeredPast8s
			assert.is_not_nil(past8sControl)
			assert.is_false(past8sControl.shown())

			build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
			recalculate("Regenerate 10 Life per second\nRegenerate 100 Mana per second")

			allocateNotable("Escalating Mayhem")
			allocateNotable("Mechanical Genius")

			local zeroOutput = recalculate()
			assert.is_true(past8sControl.shown())
			local baseDamage = zeroOutput.AverageDamage
			local baseLifeRegen = zeroOutput.LifeRegen
			local baseManaRegen = zeroOutput.ManaRegen
			assert.is_true(baseDamage > 0)
			assert.is_true(baseLifeRegen > 0)
			assert.is_true(baseManaRegen > 0)
			assert.are.equals(0, build.calcsTab.mainEnv.player.modDB:Sum("INC", nil, "Damage"))
			assert.are.equals(0, build.calcsTab.mainEnv.player.modDB:Sum("INC", nil, "LifeRegen"))
			assert.are.equals(0, build.calcsTab.mainEnv.player.modDB:Sum("INC", nil, "ManaRegen"))

			-- Recent (4s) hazard counter stays separate from the past-8s counter
			build.configTab.input.multiplierHazardsTriggeredRecently = 5
			local recentOnlyOutput = recalculate()
			assert.are.near(baseDamage, recentOnlyOutput.AverageDamage, 1e-4)
			assert.are.near(baseLifeRegen, recentOnlyOutput.LifeRegen, 1e-4)
			assert.are.near(baseManaRegen, recentOnlyOutput.ManaRegen, 1e-4)
			build.configTab.input.multiplierHazardsTriggeredRecently = 0

			build.configTab.input.multiplierHazardsTriggeredPast8s = 2
			local twoHazardsOutput = recalculate()
			assert.are.equals(20, build.calcsTab.mainEnv.player.modDB:Sum("INC", nil, "Damage"))
			assert.are.equals(20, build.calcsTab.mainEnv.player.modDB:Sum("INC", nil, "LifeRegen"))
			assert.are.equals(20, build.calcsTab.mainEnv.player.modDB:Sum("INC", nil, "ManaRegen"))
			assert.are.near(baseDamage * 1.20, twoHazardsOutput.AverageDamage, 1e-2)
			assert.are.near(baseLifeRegen * 1.20, twoHazardsOutput.LifeRegen, 1e-3)
			assert.are.near(baseManaRegen * 1.20, twoHazardsOutput.ManaRegen, 0.1)

			build.configTab.input.multiplierHazardsTriggeredPast8s = 5
			local fiveHazardsOutput = recalculate()

			build.configTab.input.multiplierHazardsTriggeredPast8s = 10
			local cappedOutput = recalculate()
			assert.are.equals(50, build.calcsTab.mainEnv.player.modDB:Sum("INC", nil, "Damage"))
			assert.are.equals(30, build.calcsTab.mainEnv.player.modDB:Sum("INC", nil, "LifeRegen"))
			assert.are.equals(30, build.calcsTab.mainEnv.player.modDB:Sum("INC", nil, "ManaRegen"))
			assert.are.near(1.50, cappedOutput.AverageDamage / baseDamage, 1e-3)
			assert.are.equals(fiveHazardsOutput.AverageDamage, cappedOutput.AverageDamage)
			assert.are.near(baseLifeRegen * 1.30, cappedOutput.LifeRegen, 1e-3)
			assert.are.near(baseManaRegen * 1.30, cappedOutput.ManaRegen, 0.1)
		end)
	end)
end)
