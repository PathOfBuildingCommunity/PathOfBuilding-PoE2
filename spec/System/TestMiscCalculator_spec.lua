describe("MiscCalculator", function()
	before_each(function()
		newBuild()
	end)
	describe("repItem behaviour", function()
		local calcFunc
		before_each(function ()
			calcFunc = build.calcsTab:GetMiscCalculator()
		end)

		local function pasteAndEquipItem(itemText)
			build.itemsTab:CreateDisplayItemFromRaw(itemText)
			build.itemsTab:AddDisplayItem()
			runCallback("OnFrame")
		end

		local function allocateKeystone(keystoneText)
			build.configTab.input.customMods = keystoneText
			build.configTab:BuildModList()
			runCallback("OnFrame")
			calcFunc = build.calcsTab:GetMiscCalculator()
		end

		local function equipInSlot(item, slotName)
			build.itemsTab:AddItem(item, true)
			build.itemsTab.slots[slotName]:SetSelItemId(item.id)
			build.buildFlag = true
			runCallback("OnFrame")
		end
		local focus = [[Rarity: RARE
+2 Energy Shield
Hallowed Focus
Energy Shield: 57
Crafted: true
Prefix: {range:0.8}LocalIncreasedEnergyShield8
Prefix: {range:0.8}LocalIncreasedEnergyShieldPercent6
Prefix: None
Suffix: {range:0.8}GlobalSpellGemsLevel2
Suffix: None
Suffix: None
Quality: 0
LevelReq: 61
Implicits: 0
+71 to maximum Energy Shield
89% increased Energy Shield
+2 to Level of all Spell Skills]]

		local quiver = [[Test Subject
Rarity: Rare
Toxic Quiver
Crafted: true
Implicits: 1
+100 to maximum energy shield]]

		local bow = new("Item"):Item([[Rarity: Rare
Test Subject
Gemini Bow]])

		local talisman = new("Item"):Item([[Rarity: Rare
Test Subject
Spiny Talisman]])

		local staff = new("Item"):Item([[Rarity: Rare
Test Subject
Chiming Staff]])

		local mace = new("Item"):Item([[Rarity: Rare
Test Subject
Ironwood Greathammer]])

		local sceptre = new("Item"):Item([[Rarity: Rare
Test Subject
Rattling Sceptre
+100 to maximum Energy Shield]])
		local wand = new("Item"):Item([[Rarity: Rare
Test Subject
Dueling Wand]])
		it("calculates off-hand without a weapon", function ()
			pasteAndEquipItem(focus)
			local output = calcFunc()
			assert.True(output.EnergyShield > 0)
		end)
		it("unequips the off-hand focus when replacing weapon 1 with two-handed weapons", function()
			pasteAndEquipItem(focus)
			for _, item in ipairs({ bow, talisman, staff, mace }) do
				local output = calcFunc({ repSlotName = "Weapon 1", repItem = item })
				assert.True(output.EnergyShield == 0)
			end
		end)
		it("keeps the off-hand quiver when using bow", function()
			-- quivers need a bow to be equipped first
			pasteAndEquipItem(bow:BuildRaw())
			pasteAndEquipItem(quiver)
			local output = calcFunc({ repSlotName = "Weapon 1", repItem = bow })
			assert.True(output.EnergyShield > 0)
		end)
		it("keeps the off-hand focus when using a two-handed weapon with Giant's Blood", function()
			pasteAndEquipItem(focus)
			allocateKeystone("You can wield Two-Handed Axes, Maces and Swords in one hand")
			local output = calcFunc({ repSlotName = "Weapon 1", repItem = mace })
			assert.True(output.EnergyShield > 0)
		end)
		it("removes the off-hand quiver when using a two-handed weapon with Giant's Blood", function()
			pasteAndEquipItem(bow:BuildRaw())
			pasteAndEquipItem(quiver)
			allocateKeystone("You can wield Two-Handed Axes, Maces and Swords in one hand")
			local output = calcFunc({ repSlotName = "Weapon 1", repItem = mace })
			assert.True(output.EnergyShield == 0)
		end)
		it("keeps the off-hand focus when using a staff with Instruments of Power", function()
			pasteAndEquipItem(focus)
			allocateKeystone("You can equip a Focus while wielding a Staff")
			local output = calcFunc({ repSlotName = "Weapon 1", repItem = staff })
			assert.True(output.EnergyShield > 0)
		end)
		it("keeps rare off-hand sceptre when using a talisman with Lord of the Wilds", function()
			equipInSlot(sceptre, "Weapon 2")
			allocateKeystone("You can equip a non-Unique Sceptre while wielding a Talisman")
			local output = calcFunc({ repSlotName = "Weapon 1", repItem = talisman })
			assert.True(output.EnergyShield > 0)
		end)
		it("unequips unique off-hand sceptre when using a talisman with Lord of the Wilds", function()
			equipInSlot(new("Item"):Item("Rarity: Unique\n" .. sceptre:BuildRaw()), "Weapon 2")
			allocateKeystone("You can equip a non-Unique Sceptre while wielding a Talisman")
			local output = calcFunc({ repSlotName = "Weapon 1", repItem = talisman })
			assert.True(output.EnergyShield == 0)
		end)
		it("applies Arcane Archery to wand bonuses and revalidates the off hand", function()
			local archery = "You can equip a Wand while wielding a Bow\n50% less bonuses gained from Equipped Wand"
			local bonusWand = new("Item"):Item([[Rarity: Rare
Test Wand
Dueling Wand
Implicits: 0
+41 to maximum Life
+41 to maximum Life]])
			allocateKeystone(archery)
			equipInSlot(bow, "Weapon 1")
			assert.is_true(build.itemsTab:IsItemValidForSlot(bonusWand, "Weapon 2"))
			local lifeBefore = build.calcsTab.mainEnv.modDB:Sum("BASE", nil, "Life")
			equipInSlot(bonusWand, "Weapon 2")
			assert.are.equals(lifeBefore + 41, build.calcsTab.mainEnv.modDB:Sum("BASE", nil, "Life"))
			assert.is_false(build.itemsTab:IsItemValidForSlot(sceptre, "Weapon 2"))
			allocateKeystone("")
			assert.are.equals(0, build.itemsTab.slots["Weapon 2"].selItemId)
			assert.is_falsy(build.itemsTab:IsItemValidForSlot(bonusWand, "Weapon 2"))
		end)
		it("stacks less wand bonus modifiers multiplicatively with reduced modifiers", function()
			local node = { id = 65536, dn = "Arcane Archery", type = "Keystone", allocMode = 0, sd = {
				"You can equip a Wand while wielding a Bow\n50% less bonuses gained from Equipped Wand",
			} }
			build.spec.tree:ProcessStats(node)
			build.spec.allocNodes[node.id] = node
			allocateKeystone("20% less bonuses gained from Equipped Wand\n20% reduced bonuses gained from Equipped Wand")
			equipInSlot(bow, "Weapon 1")
			equipInSlot(new("Item"):Item([[Rarity: Rare
Test Wand
Dueling Wand
Implicits: 0
+100 to maximum Energy Shield]]), "Weapon 2")
			assert.are.equals(32, build.calcsTab.mainOutput.EnergyShield)
		end)
		it("retains a wand when comparing a bow with Arcane Archery", function()
			local bonusWand = new("Item"):Item([[Rarity: Rare
Test Wand
Dueling Wand
Implicits: 0
+100 to maximum Energy Shield]])
			allocateKeystone("You can equip a Wand while wielding a Bow\n50% reduced bonuses gained from Equipped Wand")
			equipInSlot(bonusWand, "Weapon 2")
			local output = calcFunc({ repSlotName = "Weapon 1", repItem = bow })
			assert.are.equals(50, output.EnergyShield)
		end)
		it("does not count an incompatible wand in a saved set or bow comparison", function()
			local bonusWand = new("Item"):Item([[Rarity: Rare
Test Wand
Dueling Wand
Implicits: 0
+100 to maximum Energy Shield]])
			equipInSlot(bonusWand, "Weapon 2")
			assert.are.equals(0, calcFunc({ repSlotName = "Weapon 1", repItem = bow }).EnergyShield)
			equipInSlot(bow, "Weapon 1")
			assert.are.equals(0, build.calcsTab.mainOutput.EnergyShield)
		end)
		it("keeps off-hand when using one-handed weapon", function()
			pasteAndEquipItem(focus)
			local output = calcFunc({ repSlotName = "Weapon 1", repItem = wand })
			assert.True(output.EnergyShield > 0)
		end)
	end)
	describe("Core calc and config harness fixes", function()
		before_each(function()
			newBuild()
		end)

		local function recalculate()
			build.buildFlag = true
			runCallback("OnFrame")
		end

		local function equipInSlot(item, slotName)
			build.itemsTab:AddItem(item, true)
			build.itemsTab.slots[slotName]:SetSelItemId(item.id)
			recalculate()
		end

		local function calcFunc(override)
			local calc = build.calcsTab:GetMiscCalculator()
			return calc(override)
		end

		it("computes CombinedDPS including TotalDotDPS on Viper Strike without showAverage suppression", function()
			local d1 = new("Item"):Item("Rarity: NORMAL\nCinquedea")
			equipInSlot(d1, "Weapon 1")
			build.skillsTab:PasteSocketGroup("Viper Strike 20/0  1")
			build.mainSocketGroup = #build.skillsTab.socketGroupList
			recalculate()
			local output = build.calcsTab.mainOutput
			assert.True(output.TotalDPS > 0)
			assert.True(output.TotalDotDPS > 0)
			assert.are.near(output.TotalDPS + output.TotalDotDPS, output.CombinedDPS, 1e-4)
		end)

		it("supports boolean false and enemyConditions in override.conditions without falling through", function()
			build.configTab.input.conditionLeeching = true
			build.configTab.input.conditionEnemyPoisoned = true
			build.configTab.input.customMods = "100% increased Damage while Leeching\n50% increased Damage against Poisoned Enemies"
			build.configTab:BuildModList()
			recalculate()
			local baseOutput = build.calcsTab.mainOutput
			local suppressedPlayer = calcFunc({ conditions = { Leeching = false } })
			assert.True(suppressedPlayer.AverageDamage < baseOutput.AverageDamage)
			local suppressedEnemy = calcFunc({ enemyConditions = { Poisoned = false } })
			assert.True(suppressedEnemy.AverageDamage < baseOutput.AverageDamage)
		end)
		it("does not clamp campaign character or explicit low enemyLevel up to Lv 82 Pinnacle Boss", function()
			build.characterLevelAutoMode = false
			build.characterLevel = 21
			build.configTab.input.enemyIsBoss = "Pinnacle"
			build.configTab:BuildModList()
			recalculate()
			assert.are.equals(21, build.calcsTab.mainEnv.enemyLevel)

			build.characterLevel = 90
			build.configTab.input.enemyLevel = 30
			build.configTab:BuildModList()
			recalculate()
			assert.are.equals(30, build.calcsTab.mainEnv.enemyLevel)
		end)

		it("preserves Lv 1 fixture and Lv 65+ endgame boss clamping while respecting campaign and explicit Uber levels", function()
			build.characterLevelAutoMode = false
			build.configTab.input.enemyIsBoss = "Uber"
			build.configTab.input.enemyLevel = nil

			-- Lv 1 default fixture still clamps to boss floor (>= 82)
			build.characterLevel = 1
			build.configTab:BuildModList()
			recalculate()
			assert.True(build.calcsTab.mainEnv.enemyLevel >= 82)

			-- Campaign Lv 22 stays at 22
			build.characterLevel = 22
			build.configTab:BuildModList()
			recalculate()
			assert.are.equals(22, build.calcsTab.mainEnv.enemyLevel)

			-- Endgame Lv 70 clamps to boss floor (>= 82)
			build.characterLevel = 70
			build.configTab:BuildModList()
			recalculate()
			assert.True(build.calcsTab.mainEnv.enemyLevel >= 82)

			-- Explicit low enemyLevel overrides clamp at endgame
			build.configTab.input.enemyLevel = 30
			build.configTab:BuildModList()
			recalculate()
			assert.are.equals(30, build.calcsTab.mainEnv.enemyLevel)
		end)

		it("populates CombinedAvg and WithPoisonDPS for showAverage skills with stacking ailments", function()
			local mace = new("Item"):Item("Rarity: NORMAL\nSpiked Club")
			equipInSlot(mace, "Weapon 1")
			build.configTab.input.customMods = "100% chance to Poison on Hit\nTargets can be affected by +1 of your Poisons at the same time"
			build.configTab:BuildModList()
			build.skillsTab:PasteSocketGroup("Earthquake 20/0  1")
			local sgIdx = #build.skillsTab.socketGroupList
			build.mainSocketGroup = sgIdx
			build.skillsTab.socketGroupList[sgIdx].mainActiveSkillCalcs = 1
			build.skillsTab.socketGroupList[sgIdx].gemList[1].statSet = { EarthquakePlayer = 2 }
			recalculate()
			local output = build.calcsTab.mainOutput
			assert.is_true(build.calcsTab.mainEnv.player.mainSkill.skillData.showAverage)
			assert.True((output.PoisonDamage or 0) > 0)
			assert.are.near(output.AverageDamage + output.PoisonDamage, output.CombinedAvg, 1e-3)
			assert.True((output.WithPoisonDPS or 0) > 0)
		end)

		it("honors ModStore overrideConditions both true and false across parent ModDB inheritance", function()
			local parentDB = new("ModDB")
			parentDB:ModDB()
			parentDB:NewMod("Condition:Leeching", "FLAG", true, "Test")
			local childDB = new("ModDB")
			childDB:ModDB(parentDB)
			assert.is_true(childDB:GetCondition("Leeching"))

			childDB.overrideConditions["Leeching"] = false
			assert.is_false(childDB:GetCondition("Leeching"))

			childDB.overrideConditions["OnFullLife"] = true
			assert.is_true(childDB:GetCondition("OnFullLife"))
		end)
	end)
end)
