describe("TestTrapTool", function()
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

	it("loads every Trap base in data.itemBases with socketLimit 4", function()
		local trapBases = {}
		LoadModule("Data/Bases/traptool")(trapBases)
		local count = 0
		for id, base in pairs(trapBases) do
			count = count + 1
			assert.are.equals(4, base.socketLimit, "Expected socketLimit == 4 on " .. base.name)
			assert.is_not_nil(data.itemBases[id], "Expected " .. base.name .. " (" .. id .. ") in data.itemBases")
			assert.are.equals("Trap", data.itemBases[id].type)
			assert.are.equals(4, data.itemBases[id].socketLimit)
		end
		assert.True(count >= 15)
	end)

	it("equips every Trap base without crashing", function()
		local trapBases = {}
		LoadModule("Data/Bases/traptool")(trapBases)
		for _, base in pairs(trapBases) do
			newBuild()
			local item = equipItem("Rarity: NORMAL\n" .. base.name, "Weapon 1")
			assert.are.equals("Trap", item.type)
			assert.is_not_nil(build.calcsTab.mainOutput)
		end
	end)

	it("exposes Ancient Rune of Mechanism and Trap Essences for Trap items", function()
		local item = equipItem("Rarity: NORMAL\nMasterwork Trap", "Weapon 1")
		local baseType, specificType = item:GetSocketedAugmentTypes()
		assert.are.equals("weapon", baseType)
		assert.are.equals("trap", specificType)
		local validRunes = build.itemsTab:GetValidRunesForItem(item)
		local foundMechanism = false
		for _, rune in ipairs(validRunes) do
			if rune.name == "Ancient Rune of Mechanism" then
				foundMechanism = true
				break
			end
		end
		assert.is_true(foundMechanism, "Expected Ancient Rune of Mechanism in GetValidRunesForItem")

		local foundTrapEssence = false
		for _, essence in pairs(build.data.essences) do
			if essence.mods["TrapTool"] then
				foundTrapEssence = true
				break
			end
		end
		assert.is_true(foundTrapEssence)
	end)

	it("preserves ModFlag.Trap bitmask operations without corrupting Weapon2H", function()
		assert.are.equals(0x0000001000000000, ModFlag.Trap)
		assert.are.equals(0x0000001F5FFF0000, ModFlag.WeaponMask)
		local combined = OR64(ModFlag.Trap, ModFlag.Weapon2H, ModFlag.Hit)
		assert.are.equals(ModFlag.Trap, AND64(combined, ModFlag.Trap))
		assert.are.equals(ModFlag.Weapon2H, AND64(combined, ModFlag.Weapon2H))
		assert.are.equals(ModFlag.Hit, AND64(combined, ModFlag.Hit))
		assert.are.equals(0, AND64(combined, ModFlag.Dagger))
		assert.are.equals(ModFlag.Trap, AND64(ModFlag.WeaponMask, ModFlag.Trap))
	end)

	it("initializes ActiveTrapLimit to 5 and TrapTriggerRadiusBase to gameConstants", function()
		assert.are.equals(data.gameConstants["TrapBaseDetectionRadius"], data.misc.TrapTriggerRadiusBase)
		assert.are.equals(16, data.misc.TrapTriggerRadiusBase)
		equipItem("Rarity: NORMAL\nMasterwork Trap", "Weapon 1")
		build.skillsTab:PasteSocketGroup("Fire Trap 20/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		recalculate()
		assert.are.equals(5, build.calcsTab.mainEnv.modDB:Sum("BASE", nil, "ActiveTrapLimit"))
		assert.are.equals(ModFlag.Trap, AND64(build.calcsTab.mainEnv.player.mainSkill.weapon1Flags, ModFlag.Trap))
	end)

	it("calculates AdditionalCooldownUses and surpassing HazardRearmChance on Traps", function()
		equipItem("Rarity: NORMAL\nMasterwork Trap", "Weapon 1")
		build.configTab.input.customMods = "Skills which Throw Traps have +1 Cooldown Use\nTraps have 150% Surpassing Chance to Rearm"
		build.configTab:BuildModList()
		build.skillsTab:PasteSocketGroup("Fire Trap 20/0  1")
		local sgIdx = #build.skillsTab.socketGroupList
		build.mainSocketGroup = sgIdx
		recalculate()
		local sg = build.skillsTab.socketGroupList[sgIdx]
		local throwIdx, detIdx
		for idx, disp in ipairs(sg.displaySkillList or {}) do
			if disp.activeEffect.grantedEffect.id == "FireTrapThrowPlayer" then throwIdx = idx end
			if disp.activeEffect.grantedEffect.id == "FireTrapPlayer" then detIdx = idx end
		end
		assert.is_not_nil(throwIdx)
		assert.is_not_nil(detIdx)
		sg.mainActiveSkill = throwIdx
		recalculate()
		assert.True((build.calcsTab.mainOutput.StoredUses or 0) >= 2)
		assert.are.equals(150, build.calcsTab.mainOutput.HazardRearmChance)

		sg.mainActiveSkill = detIdx
		recalculate()
		assert.are.equals(150, build.calcsTab.mainOutput.HazardRearmChance)
	end)

	it("applies Snared +20% melee damage taken scaled by MaimEffect", function()
		equipItem("Rarity: NORMAL\nSpiked Club", "Weapon 1")
		build.configTab.input.enemyIsBoss = "None"
		build.configTab.input.enemyArmour = 0
		build.configTab:BuildModList()
		build.skillsTab:PasteSocketGroup("skillId:MeleeMacePlayer Mace Strike 20/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		recalculate()
		local baseAvg = build.calcsTab.mainOutput.AverageDamage
		assert.True(baseAvg > 0)
		build.configTab.input.conditionEnemySnared = true
		build.configTab:BuildModList()
		recalculate()
		assert.are.near(baseAvg * 1.2, build.calcsTab.mainOutput.AverageDamage, baseAvg * 0.02)
	end)

	it("enforces Duplicity RequiresBothHands with Dagger plus Dagger or Buckler/Targe", function()
		equipItem("Rarity: NORMAL\nCinquedea", "Weapon 1")
		build.skillsTab:PasteSocketGroup("Duplicity 20/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		recalculate()
		assert.is_true(build.calcsTab.mainEnv.player.mainSkill.activeEffect.statSet.skillFlags.disable)

		equipItem("Rarity: NORMAL\nDesert Buckler", "Weapon 2")
		assert.is_nil(build.calcsTab.mainEnv.player.mainSkill.activeEffect.statSet.skillFlags.disable)
	end)
end)
