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

		local itemType = build.itemsTab:GetEssenceItemType(item)
		assert.are.equals("TrapTool", itemType)
		local resolvedEssenceMods = 0
		for _, essence in pairs(build.data.essences) do
			local modId = essence.mods[itemType]
			if modId and (item.affixes[modId] or data.itemMods.Exclusive[modId]) then
				resolvedEssenceMods = resolvedEssenceMods + 1
			end
		end
		assert.True(resolvedEssenceMods > 0, "Expected TrapTool Essence lookup to resolve at least one Essence mod")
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

	it("calculates TrapThrowingSpeed, TrapCooldown, TrapThrowCount, TrapTriggerRadius, and ActiveTrapLimit on PoE2 Traps", function()
		assert.are.equals(data.gameConstants["TrapBaseDetectionRadius"], data.misc.TrapTriggerRadiusBase)
		assert.are.equals(16, data.misc.TrapTriggerRadiusBase)

		equipItem("Rarity: NORMAL\nBasket Trap", "Weapon 1") -- AttackRateBase = 1.8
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
		assert.are.equals(ModFlag.Trap, AND64(build.calcsTab.mainEnv.player.mainSkill.weapon1Flags, ModFlag.Trap))
		assert.are.equals(5, build.calcsTab.mainOutput.ActiveTrapLimit)
		assert.are.equals(16, build.calcsTab.mainOutput.TrapTriggerRadius)
		assert.are.near(1.6, build.calcsTab.mainOutput.TrapTriggerRadiusMetre, 1e-4)
		assert.are.equals(1, build.calcsTab.mainOutput.TrapThrowCount)
		assert.are.near(1.8, build.calcsTab.mainOutput.TrapThrowingSpeed, 0.01)
		assert.are.near(1 / 1.8, build.calcsTab.mainOutput.TrapThrowingTime, 0.01)
		assert.are.near(6.0, build.calcsTab.mainOutput.TrapCooldown, 0.05)

		-- Swapping to slower Lead Trap (1.5 APS) and adding Cooldown Recovery + extra throw must update calculated outputs
		equipItem("Rarity: NORMAL\nLead Trap", "Weapon 1")
		build.configTab.input.customMods = "100% increased Cooldown Recovery Rate\nThrow an additional Trap"
		build.configTab:BuildModList()
		recalculate()
		assert.are.near(1.5, build.calcsTab.mainOutput.TrapThrowingSpeed, 0.01)
		assert.are.near(1 / 1.5, build.calcsTab.mainOutput.TrapThrowingTime, 0.01)
		assert.are.equals(2, build.calcsTab.mainOutput.TrapThrowCount)
		assert.are.near(3.0, build.calcsTab.mainOutput.TrapCooldown, 0.05)

		-- TriggeredByTrap skill gets trigger radius / limit without inheriting throwing speed
		sg.mainActiveSkill = detIdx
		recalculate()
		assert.are.equals(16, build.calcsTab.mainOutput.TrapTriggerRadius)
		assert.is_nil(build.calcsTab.mainOutput.TrapThrowingSpeed)
	end)

	it("calculates exact baseline vs modified StoredUses on Traps and cooldown skills without storedUses", function()
		equipItem("Rarity: NORMAL\nMasterwork Trap", "Weapon 1")
		build.skillsTab:PasteSocketGroup("Fire Trap 20/0  1")
		local sgIdx = #build.skillsTab.socketGroupList
		build.mainSocketGroup = sgIdx
		recalculate()
		local sg = build.skillsTab.socketGroupList[sgIdx]
		local throwIdx
		for idx, disp in ipairs(sg.displaySkillList or {}) do
			if disp.activeEffect.grantedEffect.id == "FireTrapThrowPlayer" then throwIdx = idx end
		end
		assert.is_not_nil(throwIdx)
		sg.mainActiveSkill = throwIdx
		recalculate()
		assert.are.equals(2, build.calcsTab.mainOutput.StoredUses)

		build.configTab.input.customMods = "Skills which Throw Traps have +1 Cooldown Use"
		build.configTab:BuildModList()
		recalculate()
		assert.are.equals(3, build.calcsTab.mainOutput.StoredUses)

		-- Cooldown skill with no exported storedUses: nil by default, 1 + additionalUses when AdditionalCooldownUses is added
		local level20 = data.skills["FireTrapThrowPlayer"].levels[20]
		local origStoredUses = level20.storedUses
		level20.storedUses = nil
		local ok, err = pcall(function()
			build.configTab.input.customMods = ""
			build.configTab:BuildModList()
			recalculate()
			assert.is_nil(build.calcsTab.mainOutput.StoredUses)

			build.configTab.input.customMods = "Skills which Throw Traps have +1 Cooldown Use"
			build.configTab:BuildModList()
			recalculate()
			assert.are.equals(2, build.calcsTab.mainOutput.StoredUses)
		end)
		level20.storedUses = origStoredUses
		assert.is_true(ok, err)
	end)

	it("isolates Trap-specific rearm from non-Trap Hazards while allowing Hazard rearm on both", function()
		-- 1. Fire Trap detonation: both Trap-specific and Hazard-specific rearm apply
		equipItem("Rarity: NORMAL\nMasterwork Trap", "Weapon 1")
		build.skillsTab:PasteSocketGroup("Fire Trap 20/0  1")
		local sgIdx = #build.skillsTab.socketGroupList
		build.mainSocketGroup = sgIdx
		recalculate()
		local sg = build.skillsTab.socketGroupList[sgIdx]
		local detIdx
		for idx, disp in ipairs(sg.displaySkillList or {}) do
			if disp.activeEffect.grantedEffect.id == "FireTrapPlayer" then detIdx = idx end
		end
		assert.is_not_nil(detIdx)
		sg.mainActiveSkill = detIdx

		build.configTab.input.customMods = "Traps have 150% Surpassing Chance to Rearm"
		build.configTab:BuildModList()
		recalculate()
		assert.are.equals(150, build.calcsTab.mainOutput.HazardRearmChance)

		build.configTab.input.customMods = "Hazards have 150% Surpassing Chance to Rearm"
		build.configTab:BuildModList()
		recalculate()
		assert.are.equals(150, build.calcsTab.mainOutput.HazardRearmChance)

		-- 2. Spearfield (non-Trap Hazard): Trap-specific rearm MUST NOT apply; Hazard-specific rearm MUST apply
		newBuild()
		equipItem("Rarity: NORMAL\nWinged Spear", "Weapon 1")
		build.skillsTab:PasteSocketGroup("Spearfield 20/0  1")
		sgIdx = #build.skillsTab.socketGroupList
		build.mainSocketGroup = sgIdx
		recalculate()
		sg = build.skillsTab.socketGroupList[sgIdx]
		local spearSkill = sg.displaySkillList[1]
		local spearGe = spearSkill and spearSkill.activeEffect and spearSkill.activeEffect.grantedEffect
		assert.is_not_nil(spearGe)
		spearSkill.activeEffect.srcInstance.statSet = { [spearGe.id] = 2 }
		build.configTab.input.customMods = "Traps have 150% Surpassing Chance to Rearm"
		build.configTab:BuildModList()
		recalculate()
		assert.are.equals(0, build.calcsTab.mainOutput.HazardRearmChance)

		build.configTab.input.customMods = "Hazards have 150% Surpassing Chance to Rearm"
		build.configTab:BuildModList()
		recalculate()
		assert.are.equals(150, build.calcsTab.mainOutput.HazardRearmChance)

		-- 3. Ordinary non-Hazard attack: neither applies
		newBuild()
		equipItem("Rarity: NORMAL\nSpiked Club", "Weapon 1")
		build.skillsTab:PasteSocketGroup("skillId:MeleeMacePlayer Mace Strike 20/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		build.configTab.input.customMods = "Traps have 150% Surpassing Chance to Rearm\nHazards have 150% Surpassing Chance to Rearm"
		build.configTab:BuildModList()
		recalculate()
		assert.is_nil(build.calcsTab.mainOutput.HazardRearmChance)
	end)

	it("exposes Snared config checkbox only when a Snare source is present and implies Maimed", function()
		local function isSnareOptionShown()
			local ctrl = build.configTab.varControls and build.configTab.varControls["conditionEnemySnared"]
			return ctrl and ctrl:IsShown() or false
		end

		equipItem("Rarity: NORMAL\nBasket Trap", "Weapon 1")
		build.skillsTab:PasteSocketGroup("Fire Trap 20/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		recalculate()
		assert.is_false(isSnareOptionShown())

		-- Snare Trap implicit "Snares targets Hit" -> sets CanSnare flag and shows ConfigTab checkbox
		equipItem("Rarity: NORMAL\nSnare Trap\nImplicits: 1\nSnares targets Hit", "Weapon 1")
		assert.is_true(build.calcsTab.mainEnv.player.mainSkill.skillModList:Flag(nil, "CanSnare"))
		assert.is_true(isSnareOptionShown())

		build.configTab.input.conditionEnemySnared = true
		build.configTab:BuildModList()
		recalculate()
		assert.is_true(build.calcsTab.mainEnv.enemyDB:GetCondition("Snared"))
		assert.is_true(build.calcsTab.mainEnv.enemyDB:GetCondition("Maimed"))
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

		-- Tower Shield and Focus must remain disabled
		equipItem("Rarity: NORMAL\nSplintered Tower Shield", "Weapon 2")
		assert.is_true(build.calcsTab.mainEnv.player.mainSkill.activeEffect.statSet.skillFlags.disable)

		equipItem("Rarity: NORMAL\nTwig Focus", "Weapon 2")
		assert.is_true(build.calcsTab.mainEnv.player.mainSkill.activeEffect.statSet.skillFlags.disable)

		-- Buckler, Targe, and off-hand Dagger must all enable Duplicity
		equipItem("Rarity: NORMAL\nDesert Buckler", "Weapon 2")
		assert.is_nil(build.calcsTab.mainEnv.player.mainSkill.activeEffect.statSet.skillFlags.disable)

		equipItem("Rarity: NORMAL\nHardwood Targe", "Weapon 2")
		assert.is_nil(build.calcsTab.mainEnv.player.mainSkill.activeEffect.statSet.skillFlags.disable)

		equipItem("Rarity: NORMAL\nCinquedea", "Weapon 2")
		assert.is_nil(build.calcsTab.mainEnv.player.mainSkill.activeEffect.statSet.skillFlags.disable)
	end)

	it("handles unsigned bit-31 low halves in OR64, AND64, and XOR64 without borrowing from high bits", function()
		local bit31 = 0x0000000080000000
		local combined = OR64(bit31, ModFlag.Weapon2H, ModFlag.Trap)
		assert.are.equals(bit31, AND64(combined, bit31))
		assert.are.equals(ModFlag.Weapon2H, AND64(combined, ModFlag.Weapon2H))
		assert.are.equals(ModFlag.Trap, AND64(combined, ModFlag.Trap))
		assert.are.equals(OR64(ModFlag.Weapon2H, ModFlag.Trap), XOR64(combined, bit31))
	end)

	it("scales Snared melee damage taken with MaimEffect and does not affect spell damage", function()
		equipItem("Rarity: NORMAL\nSpiked Club", "Weapon 1")
		build.configTab.input.enemyIsBoss = "None"
		build.configTab.input.enemyArmour = 0
		build.configTab:BuildModList()
		build.skillsTab:PasteSocketGroup("skillId:MeleeMacePlayer Mace Strike 20/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		recalculate()
		local baseMelee = build.calcsTab.mainOutput.AverageDamage

		build.configTab.input.conditionEnemySnared = true
		build.configTab.input.customMods = "50% increased Maim Effect"
		build.configTab:BuildModList()
		recalculate()
		assert.are.near(baseMelee * 1.3, build.calcsTab.mainOutput.AverageDamage, baseMelee * 0.02)

		-- Verify Spell damage is unaffected by Snared
		newBuild()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		recalculate()
		local baseSpell = build.calcsTab.mainOutput.AverageDamage
		build.configTab.input.conditionEnemySnared = true
		build.configTab:BuildModList()
		recalculate()
		assert.are.near(baseSpell, build.calcsTab.mainOutput.AverageDamage, 1e-4)
	end)
end)
