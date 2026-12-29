describe("TestSkills", function()
	before_each(function()
		newBuild()
	end)

	teardown(function()
		-- newBuild() takes care of resetting everything in setup()
	end)

	local function selectActiveSkillById(socketGroup, skillId)
		local socketGroupIndex
		for index, group in ipairs(build.skillsTab.socketGroupList) do
			if group == socketGroup then
				socketGroupIndex = index
				break
			end
		end
		for index, activeSkill in ipairs(socketGroup.displaySkillList) do
			if activeSkill.activeEffect.grantedEffect.id == skillId then
				build.mainSocketGroup = socketGroupIndex
				build.calcsTab.input.skill_number = socketGroupIndex
				socketGroup.mainActiveSkill = index
				socketGroup.mainActiveSkillCalcs = index
				build.buildFlag = true
				runCallback("OnFrame")
				return activeSkill
			end
		end
	end

	local function assertGemSupportLevel(gemName, expectedLevel, expectedCount)
		local count = 0
		for _, activeSkill in ipairs(build.calcsTab.calcsEnv.player.activeSkillList) do
			if activeSkill.activeEffect.gemData and activeSkill.activeEffect.gemData.name == gemName then
				count = count + 1
				assert.are.equals(expectedLevel, activeSkill.skillModList:Sum("BASE", activeSkill.skillCfg, "GemSupportLevel"))
			end
		end
		assert.are.equals(expectedCount, count)
	end

	local function assignWeaponSet(socketGroup, weaponSet)
		socketGroup.set1 = weaponSet ~= 2
		socketGroup.set2 = weaponSet ~= 1
	end

	local function recalculate()
		build.buildFlag = true
		runCallback("OnFrame")
	end

	local function findGrantedGroup(sourceType, source)
		for _, socketGroup in ipairs(build.skillsTab.socketGroupList) do
			if socketGroup[sourceType] == source then
				return socketGroup
			end
		end
	end

	it("loads crossbow ammunition as an attack but only deals damage when firing", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
			Rarity: Normal
			Gemini Crossbow
		]])
		build.itemsTab:AddDisplayItem()
		build.configTab.input.customMods = "Adds 10 to 20 Fire Damage to Attacks"
		build.configTab:BuildModList()
		build.skillsTab:PasteSocketGroup("Explosive Shot 20/0  1")
		recalculate()

		local group = build.skillsTab.socketGroupList[1]
		assert.is_truthy(selectActiveSkillById(group, "ExplosiveShotAmmoPlayer"))
		local flags = build.calcsTab.mainEnv.player.mainSkill.activeEffect.statSet.skillFlags
		assert.is_true(flags.attack)
		assert.is_falsy(flags.hit)
		assert.are.equal(0, build.calcsTab.mainOutput.TotalDPS)

		assert.is_truthy(selectActiveSkillById(group, "ExplosiveShotPlayer"))
		local output = build.calcsTab.mainOutput
		assert.is_true(output.TotalDPS > 0)
		assert.is_true(output.BoltCount > 0)
		assert.is_true(output.ReloadTime > 0)
	end)

	it("parses Trarthan Ingenuity as a keystone", function()
		local mods, extra = modLib.parseMod("Trarthan Ingenuity")
		assert.is_nil(extra)
		assert.are.equal("Keystone", mods[1].name)
		assert.are.equal("LIST", mods[1].type)
		assert.are.equal("Trarthan Ingenuity", mods[1].value)
	end)

	it("lets Trarthan Ingenuity grenades use a main-hand martial weapon", function()
		local keystone = {
			id = 65536,
			dn = "Trarthan Ingenuity",
			type = "Keystone",
			allocMode = 0,
			sd = {
				"You can use Grenade Skills with any Main Hand Martial Weapon\nGrenade Skills require consuming 10 Mana Flask charges",
			},
		}
		local spec = build.spec
		local tree = spec.tree
		tree:ProcessStats(keystone)
		spec.tree = setmetatable({ keystoneMap = setmetatable({ [keystone.dn] = keystone }, { __index = tree.keystoneMap }) }, { __index = tree })
		finally(function()
			spec.allocNodes[keystone.id] = nil
			spec.tree = tree
		end)
		local function addItem(baseName)
			build.itemsTab:CreateDisplayItemFromRaw("New Item\n" .. baseName)
			local item = build.itemsTab.displayItem
			build.itemsTab:AddDisplayItem(true)
			return item.id
		end
		local mace = addItem("Wooden Club")
		local crossbow = addItem("Makeshift Crossbow")
		local wand = addItem("Withered Wand")
		local mainHand = build.itemsTab.slots["Weapon 1"]
		local offHand = build.itemsTab.slots["Weapon 2"]
		build.skillsTab:PasteSocketGroup("Explosive Grenade 1/0  1")
		mainHand:SetSelItemId(crossbow)
		recalculate()
		assert.is_true(build.calcsTab.mainOutput.CombinedDPS > 0)

		mainHand:SetSelItemId(mace)
		recalculate()
		assert.are.equal(0, build.calcsTab.mainOutput.CombinedDPS)

		spec.allocNodes[keystone.id] = keystone
		offHand:SetSelItemId(mace)
		recalculate()
		local skill = build.calcsTab.mainEnv.player.mainSkill
		assert.is_true(build.calcsTab.mainOutput.CombinedDPS > 0)
		assert.is_true(skill.activeEffect.statSet.skillFlags.weapon1Attack)
		assert.is_nil(skill.activeEffect.statSet.skillFlags.weapon2Attack)
		assert.is_true(bit.band(skill.weapon1Flags, ModFlag.Mace) ~= 0)

		mainHand:SetSelItemId(0)
		recalculate()
		assert.are.equal(0, build.calcsTab.mainOutput.CombinedDPS)

		offHand:SetSelItemId(0)
		mainHand:SetSelItemId(wand)
		recalculate()
		assert.are.equal(0, build.calcsTab.mainOutput.CombinedDPS)
		assert.are.equal("Main Hand weapon is not usable with this skill", build.calcsTab.mainEnv.player.mainSkill.disableReason)

		mainHand:SetSelItemId(crossbow)
		recalculate()
		assert.is_true(build.calcsTab.mainOutput.CombinedDPS > 0)

		spec.allocNodes[keystone.id] = nil
		build.configTab.input.customMods = keystone.dn
		build.configTab:BuildModList()
		mainHand:SetSelItemId(mace)
		recalculate()
		assert.is_true(build.calcsTab.mainOutput.CombinedDPS > 0)

		build.configTab.input.customMods = keystone.sd[1]
		build.configTab:BuildModList()
		recalculate()
		assert.is_true(build.calcsTab.mainOutput.CombinedDPS > 0)

		build.configTab.input.customMods = ""
		build.configTab:BuildModList()
		recalculate()
		assert.are.equal(0, build.calcsTab.mainOutput.CombinedDPS)
	end)

	it("evaluates GemTag mod tags against active skill gem tags", function()
		local modDB = build.calcsTab.mainEnv.modDB

		modDB:NewMod("Damage", "INC", 10, "Test Fire GemTag", { type = "GemTag", gemTag = "Fire" })
		modDB:NewMod("Damage", "INC", 20, "Test Elemental GemTagList", { type = "GemTag", gemTagList = { "Cold", "Lightning" } })
		modDB:NewMod("Damage", "INC", 40, "Test Not Minion GemTag", { type = "GemTag", gemTag = "Minion", neg = true })

		assert.are.equals(50, modDB:Sum("INC", { skillGem = { tags = { fire = true } } }, "Damage"))
		assert.are.equals(60, modDB:Sum("INC", { skillGem = { tags = { cold = true } } }, "Damage"))
		assert.are.equals(0, modDB:Sum("INC", { skillGem = { tags = { minion = true } } }, "Damage"))
	end)

	it("applies Fire Mastery level to Apocalypse through the source gem tag", function()
		build.skillsTab:PasteSocketGroup("skillId:ApocalypsePlayer Apocalypse 20/0  1\nFire Mastery 1/0  1")
		runCallback("OnFrame")
		assertGemSupportLevel("Apocalypse", 1, 4)
	end)

	it("evaluates conditional gem levels using the source gem support count", function()
		build.skillsTab:PasteSocketGroup("skillId:ApocalypsePlayer Apocalypse 20/0  1\nFire Mastery 1/0  1\nUhtred's Omen 1/0  1")
		runCallback("OnFrame")
		assertGemSupportLevel("Apocalypse", 3, 4)
	end)

	it("applies Leylines Runic Ward degeneration", function()
		build.skillsTab:PasteSocketGroup("Leylines 1/0  1")
		build.configTab.input.onLeyline = true
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local output = build.calcsTab.mainOutput
		assert.are.near(206 / 60, output.WardDegen, 0.01)
		assert.are.near(output.WardRegen - output.WardDegen, output.WardRegenRecovery, 0.01)
	end)

	it("calculates Scouring Flame runic ward cost and efficiency", function()
		build.skillsTab:PasteSocketGroup("Ball Lightning 1/0  1\nScouring Flame 1/0  1")
		runCallback("OnFrame")
		assert.are.equals(2, build.calcsTab.mainOutput.WardCost)

		build.configTab.input.customMods = "100% increased Runic Ward Cost Efficiency"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		assert.are.equals(1, build.calcsTab.mainOutput.WardCost)
	end)

	it("calculates runic infusion support costs from maximum runic ward", function()
		for _, support in ipairs({ "Runic Infusion", "Olroth's Hubris" }) do
			newBuild()
			build.configTab.input.customMods = "+100 to maximum Runic Ward"
			build.configTab:BuildModList()
			build.itemsTab:CreateDisplayItemFromRaw("New Item\nMarauding Mace")
			build.itemsTab:AddDisplayItem()
			build.skillsTab:PasteSocketGroup("Leap Slam 1/0  1\n" .. support .. " 1/0  1")
			runCallback("OnFrame")
			assert.are.equals(20, build.calcsTab.mainOutput.WardCost)
		end
	end)

	it("calculates Runic Reprieve's ongoing runic ward cost", function()
		build.skillsTab:PasteSocketGroup("Runic Reprieve 1/0  1")
		runCallback("OnFrame")
		assert.are.equals(3, build.calcsTab.mainOutput.WardPerSecondCost)
	end)

	it("applies Advanced Thaumaturgy quality stats only when enabled", function()
		local advancedThaumaturgy = build.spec.nodes[14429]
		assert.is_not_nil(advancedThaumaturgy)
		assert.True(advancedThaumaturgy.modList:Flag(nil, "GemlingQuality"))

		local grantedEffect = data.skills["AlchemistsBoonPlayer"]
		local statSet = grantedEffect.statSets[1]
		local skillInstance = {
			level = 20,
			quality = 20,
		}

		local stats = calcLib.buildSkillInstanceStats(skillInstance, grantedEffect, statSet)
		assert.is_not_nil(stats["skill_alchemists_boon_generate_x_charges_for_any_flask_per_minute"])
		assert.is_nil(stats["alchemists_boon_attack_speed_granted_+%_during_life_flask"])
		assert.is_nil(stats["alchemists_boon_cast_speed_granted_+%_during_mana_flask"])

		stats = calcLib.buildSkillInstanceStats(skillInstance, grantedEffect, statSet, true)
		assert.is_true(stats["alchemists_boon_attack_speed_granted_+%_during_life_flask"] > 0)
		assert.is_true(stats["alchemists_boon_cast_speed_granted_+%_during_mana_flask"] > 0)
	end)

	it("describes quality stats from secondary skill stat sets", function()
		local grantedEffect = data.skills["ExplosiveSpearPlayer"]
		local qualityStat = grantedEffect.qualityStats[1]
		local stats = {
			active_skill_base_area_of_effect_radius = 4,
		}

		assert.same({ 1, 2 }, qualityStat[3])
		local firstDescriptions = build.data.describeStats(stats, grantedEffect.statSets[1].statDescriptionScope, true)
		local qualityStatSet = grantedEffect.statSets[qualityStat[3][1] + 1]
		local qualityDescriptions = build.data.describeStats(stats, qualityStatSet.statDescriptionScope, true)

		assert.are.equals(0, #firstDescriptions)
		assert.is_true(#qualityDescriptions > 0)
		assert.matches("Explosion radius", qualityDescriptions[1])
	end)

	it("uses companion resistances in the beast library controls", function()
		local minionId = "Metadata/Monsters/LeagueAbyss/Lightless/Cocoon3Spectre"
		local testData = {
			skills = build.data.skills,
			minions = {
				A = copyTable(build.data.minions[minionId]),
				B = copyTable(build.data.minions[minionId]),
			},
		}
		testData.minions.B.name = "B"
		testData.minions.B.fireResist = 0
		testData.minions.B.companionFireResist = 60

		local tooltip = {
			lines = { },
			CheckForUpdate = function()
				return true
			end,
			AddLine = function(self, _, text)
				table.insert(self.lines, text)
			end,
			AddSeparator = function()
			end,
		}
		local spectreList = new("MinionListControl"):MinionListControl(nil, { 0, 0, 100, 100 }, testData, { "A" }, nil, "Spectres")
		local beastList = new("MinionListControl"):MinionListControl(nil, { 0, 0, 100, 100 }, testData, { "A" }, nil, "Beasts", true)

		spectreList:AddValueTooltip(tooltip, 1, "A")
		assert.matches("Resistances:.*75", table.concat(tooltip.lines, "\n"))
		tooltip.lines = { }
		beastList:AddValueTooltip(tooltip, 1, "A")
		assert.matches("Resistances:.*50", table.concat(tooltip.lines, "\n"))

		local sourceList = { "A", "B" }
		local sourceControl = new("MinionSearchListControl"):MinionSearchListControl(nil, { 0, 0, 100, 100 }, testData, sourceList, beastList, "Beasts", true)
		sourceControl.controls.sortModeDropDown.selIndex = 9
		sourceControl:sortSourceList()
		assert.are.equals("B", sourceControl.list[1])
	end)


	it("uses the Squire's equipment and socketed skills independently of the player's", function()
		build.characterLevelAutoMode = false
		build.characterLevel = 85
		local gear = build.itemsTab:NewItemSet(2, "Squire")
		gear.weaponSet = 2
		local mace = new("Item"):Item("Rarity: RARE\nTest\nWooden Club\nAdds 20 to 30 Physical Damage")
		local shield = new("Item"):Item("Rarity: RARE\nTest\nSplintered Tower Shield")
		build.itemsTab:AddItem(mace, true)
		build.itemsTab:AddItem(shield, true)
		gear["Weapon 1 Swap"].selItemId = mace.id
		gear["Weapon 2 Swap"].selItemId = shield.id
		build.skillsTab:PasteSocketGroup("skillId:SquireCompanionPlayer Summon Squire 19/0  1\nEarthquake 12/10  1\nShield Wall 9/0  1\nSniper's Mark 8/0  1\nHeavy Swing 1/0  1\nFireball 10/0  1\nMedved's Felling 1/0  1")
		local group = build.skillsTab.socketGroupList[1]
		group.gemList[1].skillMinionItemSet = gear.id
		group.includeInFullDPS = true
		runCallback("OnFrame")

		local env = build.calcsTab.mainEnv
		local squire = env.minion
		assert.equals(1, #env.player.activeSkillList)
		assert.equals(3, #squire.activeSkillList)
		assert.equals(build.characterLevel - 1, squire.level)
		assert.equals(3, env.player.modDB:GetMultiplier("SquireSkillsUsed"))
		assert.equals(12, squire.mainSkill.activeEffect.level)
		assert.equals(10, squire.mainSkill.activeEffect.quality)
		assert.is_true(group.gemList[5].supportEffect.isSupporting[group.gemList[2]])
		assert.is_true(group.gemList[7].supportEffect.isSupporting[group.gemList[2]])

		-- Socketed skills gain levels from the Squire's items, and the player's modifiers only affect the Summon Squire gem
		build.configTab.input.customMods = "+2 to Level of all Attack Skills\n+1 to Level of all Minion Skills"
		build.configTab:BuildModList()
		local levelMace = new("Item"):Item("Rarity: RARE\nTest\nWooden Club\nAdds 20 to 30 Physical Damage\n+3 to Level of all Melee Skills")
		build.itemsTab:AddItem(levelMace, true)
		gear["Weapon 1 Swap"].selItemId = levelMace.id
		build.buildFlag = true
		runCallback("OnFrame")
		assert.equals(15, build.calcsTab.mainEnv.minion.mainSkill.activeEffect.level)
		assert.equals(15, group.gemList[2].displayEffect.level)
		assert.equals(20, build.calcsTab.mainEnv.player.mainSkill.activeEffect.level)
		build.configTab.input.customMods = nil
		build.configTab:BuildModList()
		gear["Weapon 1 Swap"].selItemId = mace.id
		build.buildFlag = true
		runCallback("OnFrame")
		env = build.calcsTab.mainEnv
		squire = env.minion
		assert.equals(12, squire.mainSkill.activeEffect.level)
		local selector = build.skillsTab.gemSlots[5].nameSpec
		selector:UpdateSortCache()
		assert.is_true(selector.sortCache.canSupport["Default:" .. group.gemList[5].gemId])
		assert.is_true(squire.output.BlockChance > 0)
		assert.is_nil(squire.activeSkillList[2].disableReason)
		assert.is_true(squire.output.Dex > squire.output.Int)
		local dps = env.player.output.FullDPS
		assert.is_true(dps > 0)

		-- Sorting reuses one environment, which also has to work for minions with their own items
		selector:BuildList("")
		selector:DPSBuilder()
		assert.is_truthy(next(selector.sortCache.dps))

		-- Item tooltips preview the Squire's item set without equipping anything
		local tooltip = new("Tooltip"):Tooltip()
		local better = new("Item"):Item("Rarity: RARE\nBetter\nWooden Club\nAdds 200 to 300 Physical Damage")
		build.itemsTab:AddItemTooltip(tooltip, better)
		local text = { }
		for _, line in ipairs(tooltip.lines) do
			table.insert(text, line.text or "")
		end
		text = StripEscapes(table.concat(text, "\n"))
		local _, minionStats = text:find("Equipping this item in Squire's Weapon 1 will give you:.-Minion:\n")
		assert.is_truthy(minionStats)
		assert.is_truthy(text:find("^%+", minionStats + 1))
		assert.equals(mace.id, gear["Weapon 1 Swap"].selItemId)

		gear["Weapon 2 Swap"].selItemId = 0
		build.configTab.input.squireSkillsUsed = 1
		build.configTab:BuildModList()
		build.buildFlag = true
		runCallback("OnFrame")
		assert.is_truthy(build.calcsTab.mainEnv.minion.activeSkillList[2].disableReason)
		assert.is_true(build.calcsTab.mainEnv.minion.output.AverageDamage < squire.output.AverageDamage)

		build.skillsTab:PasteSocketGroup("Spark 10/0  1")
		build.mainSocketGroup = 2
		runCallback("OnFrame")
		assert.is_nil(build.calcsTab.mainEnv.minion)
		assert.is_true(build.calcsTab.mainEnv.enemy.modDB.conditions.Marked)
		local mark = build.calcsTab.mainEnv.enemyDB:Sum("BASE", nil, "SelfCritMultiplier")
		assert.is_true(mark > 0)
		build.configTab.input.enemyIsBoss = "None"
		build.configTab:BuildModList()
		build.buildFlag = true
		runCallback("OnFrame")
		assert.equals(mark, build.calcsTab.mainEnv.enemyDB:Sum("BASE", nil, "SelfCritMultiplier"))
		group.gemList[1].enabled = false
		build.buildFlag = true
		runCallback("OnFrame")
		assert.equals(1, #build.calcsTab.mainEnv.player.activeSkillList)
		assert.is_falsy(build.calcsTab.mainEnv.enemy.modDB.conditions.Marked)
	end)

	it("only gives Squire secondary skills from eligible active gems", function()
		build.skillsTab:PasteSocketGroup("skillId:SquireCompanionPlayer Summon Squire 19/0  1\nShockwave Totem 12/0  1\nLiving Lightning I 1/0  1\nShadow Assault 12/0  1")
		local group = build.skillsTab.socketGroupList[1]
		group.includeInFullDPS = true
		build.calcsTab:BuildOutput()
		local skills = build.calcsTab.mainEnv.minion.activeSkillList
		assert.equals(2, #skills)
		assert.equals("Shadow Assault", skills[1].activeEffect.grantedEffect.name)
		assert.equals("Shade Dash", skills[2].activeEffect.grantedEffect.name)

		group.gemList[4].enabled = false
		build.calcsTab:BuildOutput()
		assert.equals(0, build.calcsTab.mainOutput.FullDPS)
	end)

	it("uses Hollow Palm for the Keeper's quarterstaff skills and scales damage per distinct skill", function()
		build.skillsTab:PasteSocketGroup("skillId:ChayulaClonePlayer Keeper of the Flame 19/0  1\nIce Strike 12/0  1\nFalling Thunder 12/0  1\nEarthquake 12/0  1\nHeavy Swing 1/0  1\nIce Strike 10/0  1")
		local group = build.skillsTab.socketGroupList[1]
		group.includeInFullDPS = true
		runCallback("OnFrame")
		local env = build.calcsTab.mainEnv
		local keeper = env.minion
		assert.equals(1, #env.player.activeSkillList)
		assert.equals(3, #keeper.activeSkillList)
		assert.is_falsy(env.player.modDB.conditions.HollowPalm)
		assert.is_true(keeper.modDB.conditions.HollowPalm)
		assert.is_true(keeper.mainSkill.skillModList:Sum("BASE", { flags = ModFlag.Attack }, "PhysicalMin") > 0)
		assert.equals(0, keeper.output.ManaCost)
		local dps = env.player.output.FullDPS
		assert.is_true(dps > 0)

		group.gemList[6].enabled = false
		build.buildFlag = true
		runCallback("OnFrame")
		assert.equals(dps, build.calcsTab.mainOutput.FullDPS)
		group.gemList[3].enabled = false
		build.buildFlag = true
		runCallback("OnFrame")
		assert.is_true(build.calcsTab.mainOutput.FullDPS < dps)
	end)

	it("routes spells to Demon Magus and shapeshift skills to Spirit Vessel", function()
		for _, summon in ipairs({
			{ skill = "DemonMagusPlayer Summon Demon Magus", expected = "Spark" },
			{ skill = "SpiritVesselPlayer Spirit Vessel", expected = "Furious Slam" },
		}) do
			newBuild()
			build.skillsTab:PasteSocketGroup("skillId:" .. summon.skill .. " 19/0  1\nSpark 12/0  1\nFurious Slam 12/0  1\nZenith II 1/0  1")
			runCallback("OnFrame")
			local env = build.calcsTab.mainEnv
			assert.equals(1, #env.player.activeSkillList)
			assert.equals(1, #env.minion.activeSkillList)
			assert.equals(summon.expected, env.minion.mainSkill.activeEffect.grantedEffect.name)
			assert.is_true(env.minion.output.TotalDPS > 0)
			if summon.expected == "Spark" then
				local manaCost = env.player.output.ManaCost
				assert.is_true(manaCost > 0)
				assert.equals(env.minion.output.ManaPerSecondCost, env.player.output.ManaPerSecondCost)
				assert.is_true(env.minion.mainSkill.skillTypes[SkillType.SupportedByDemonMagus])

				local gems = build.skillsTab.socketGroupList[1].gemList
				assert.is_falsy(gems[4].supportEffect.isSupporting[gems[2]])
				gems[4].enabled = false
				build.buildFlag = true
				runCallback("OnFrame")
				env = build.calcsTab.mainEnv
				assert.equals(manaCost, env.player.output.ManaCost)
			end
			env.minion.mainSkill.activeEffect.srcInstance.enabled = false
			build.buildFlag = true
			runCallback("OnFrame")
			assert.equals(0, build.calcsTab.mainEnv.minion.output.TotalDPS or 0)
		end
	end)

	it("uses granted effect minion list when active skill minion list is missing", function()
		local srcInstance = { statSet = { }, skillPart = { }, nameSpec = "Spectre: Test" }
		local minionId = "RaisedSkeletonSniper"
		local activeEffect = {
			srcInstance = srcInstance,
			grantedEffect = {
				id = "TestSpectreSkill",
				name = "Spectre: Test",
				statSets = { { label = "Default" } },
				minionList = { minionId },
			},
			statSet = { skillFlags = { } },
		}
		local activeSkill = {
			activeEffect = activeEffect,
			skillData = { },
			-- activeSkill.minionList intentionally absent; this reproduces #1677.
		}
		build.skillsTab.socketGroupList[1] = {
			displaySkillList = { activeSkill },
			mainActiveSkill = 1,
		}

		build:RefreshSkillSelectControls(build.controls, 1, "")

		assert.are.equals("Skeletal Sniper", build.controls.mainSkillMinion.list[1].label)
		assert.are.equals(minionId, build.controls.mainSkillMinion.list[1].minionId)
	end)

	it("does not crash when minion activeSkillList is missing", function()
		local srcInstance = { statSet = { }, skillPart = { }, nameSpec = "Minion: Test" }
		local activeEffect = {
			srcInstance = srcInstance,
			grantedEffect = {
				id = "TestMinionSkill",
				name = "Minion: Test",
				statSets = { { label = "Default" } },
			},
			statSet = { skillFlags = { } },
		}
		local activeSkill = {
			activeEffect = activeEffect,
			skillData = { },
			minion = {
				-- activeSkillList is absent, reproducing the crash fix in #2243
			}
		}
		build.skillsTab.socketGroupList[1] = {
			displaySkillList = { activeSkill },
			mainActiveSkill = 1,
		}

		assert.has_no.errors(function()
			build:RefreshSkillSelectControls(build.controls, 1, "")
		end)
	end)

	it("does not crash when minion activeSkillList is an empty table", function()
		local srcInstance = { statSet = { }, skillPart = { }, nameSpec = "Minion: Test" }
		local activeEffect = {
			srcInstance = srcInstance,
			grantedEffect = {
				id = "TestMinionSkill",
				name = "Minion: Test",
				statSets = { { label = "Default" } },
			},
			statSet = { skillFlags = { } },
		}
		local activeSkill = {
			activeEffect = activeEffect,
			skillData = { },
			minion = {
				activeSkillList = { }  -- empty list, guard must check [1] as well
			}
		}
		build.skillsTab.socketGroupList[1] = {
			displaySkillList = { activeSkill },
			mainActiveSkill = 1,
		}

		assert.has_no.errors(function()
			build:RefreshSkillSelectControls(build.controls, 1, "")
		end)

		-- Minion skill dropdown should remain hidden when there are no skills
		assert.is_false(build.controls.mainSkillMinionSkill.shown)
	end)

	it("populates minion skill list and UI controls after full OnFrame cycle", function()
		-- End-to-end test: exercises the complete pipeline including
		-- calcs.buildOutput, calcs.perform, createMinionSkills, and
		-- RefreshSkillSelectControls in a single OnFrame frame.
		build.skillsTab:PasteSocketGroup("Skeletal Sniper 20/0  1")

		assert.has_no.errors(function()
			runCallback("OnFrame")
		end)

		-- Verify the calculation engine populated the minion correctly
		local minion = build.calcsTab.mainEnv.minion
		assert.is_not_nil(minion, "minion should be created by the calc engine")
		assert.is_not_nil(minion.activeSkillList, "activeSkillList should be populated by createMinionSkills")
		assert.is_true(#minion.activeSkillList > 0, "minion should have at least one skill")
		assert.is_not_nil(minion.mainSkill, "mainSkill should be selected from activeSkillList")

		-- Verify the UI controls were populated by RefreshSkillSelectControls
		assert.is_true(build.controls.mainSkillMinion.shown, "minion dropdown should be visible")
		assert.is_true(build.controls.mainSkillMinionSkill.shown, "minion skill dropdown should be visible")
		assert.is_true(#build.controls.mainSkillMinionSkill.list > 0, "minion skill dropdown should have entries")
	end)

	it("applies temporary minion effects only to minion skills with a duration", function()
		build.configTab.input.customMods = "Temporary Minion Skills have +2 to Limit of Minions summoned"
		build.configTab:BuildModList()
		for _, case in ipairs({ { "Unearth", true }, { "Skeletal Warrior", false } }) do
			build.skillsTab.socketGroupList = { }
			build.skillsTab:PasteSocketGroup(case[1] .. " 20/0  1")
			build.mainSocketGroup = 1
			build.buildFlag = true
			runCallback("OnFrame")
			local env = build.calcsTab.mainEnv
			local limitMods = env.player.mainSkill.skillModList:Tabulate("BASE", env.player.mainSkill.skillCfg, "ActiveMinionLimit")
			local temporary = false
			for _, entry in ipairs(limitMods) do
				temporary = temporary or entry.mod.source == "Custom"
			end
			assert.are.equal(case[2], temporary, case[1])
			assert.are.equal(case[2], env.player.modDB.conditions["UsedMinionSkillRecently"] == true, case[1])
		end
	end)

	it("shows minion skill controls for a skill assigned to the inactive weapon set", function()
		build.skillsTab:PasteSocketGroup("Skeletal Sniper 20/0  1")
		local socketGroup = build.skillsTab.socketGroupList[1]
		socketGroup.set1 = false
		socketGroup.set2 = true
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		build.skillsTab.socketGroupList[2].set2 = false
		build.mainSocketGroup = 1
		build.itemsTab.activeItemSet.weaponSet = 1

		runCallback("OnFrame")

		assert.are.equals(2, build.calcsTab.mainEnv.weaponSet)
		assert.is_not_nil(socketGroup.displaySkillList[1].minion)
		assert.is_true(build.controls.mainSkillMinionSkill.shown)
		assert.is_true(build.controls.mainSkillMinionSkillStatSet.shown)
	end)

	it("does not crash rendering socket tooltip when minion skill selection is missing", function()
		build.skillsTab:PasteSocketGroup("Skeletal Sniper 20/0  1")
		runCallback("OnFrame")

		local socketGroup = build.skillsTab.socketGroupList[1]
		socketGroup.displaySkillList[1].minion.mainSkill = nil

		local tooltip = {
			AddLine = function() end,
			AddSeparator = function() end,
		}
		assert.has_no.errors(function()
			build.skillsTab:AddSocketGroupTooltip(tooltip, socketGroup)
		end)
	end)

	it("does not crash when importing a character with a minion main skill and passive tree (issue #2243)", function()
		-- Reproduces the exact bug scenario: ImportItemsAndSkills adds a minion
		-- skill, ImportPassiveTreeAndJewels triggers a rebuild, and OnFrame must
		-- complete without crashing in RefreshSkillSelectControls or Calcs.
		local charData = {
			level = 50,
			class = "Witch2",
			league = "Test",
			equipment = {},
			skills = {
				{
					support = false,
					typeLine = "Skeletal Sniper",
					properties = {
						{ name = "Level", values = { { "20", 0 } } },
						{ name = "Quality", values = { { "+0%", 0 } } },
					},
				},
			},
		}

		build.importTab.controls.charImportItemsClearSkills.state = true
		build.importTab.controls.charImportItemsClearItems.state = false
		build.importTab:ImportItemsAndSkills(charData)

		-- At this point the minion skill is in socketGroupList but the calc
		-- engine hasn't run yet, so activeSkillList may be nil — the bug state.
		runCallback("OnFrame")

		-- Now import the passive tree, which sets buildFlag and triggers another
		-- full rebuild — this is the step that originally caused the crash.
		build.importTab:ImportPassiveTreeAndJewels({
			name = "TestMinionImport",
			class = "Witch2",
			league = "Test",
			level = 50,
			jewels = {},
			passives = {
				hashes = {},
				specialisations = {},
				skill_overrides = {},
				jewel_data = {},
				quest_stats = {},
			},
		})

		assert.has_no.errors(function()
			runCallback("OnFrame")
		end)

		-- Verify the minion skill was properly initialised after the full cycle
		local mainEnv = build.calcsTab.mainEnv
		assert.is_not_nil(mainEnv.minion, "minion should exist after import")
		assert.is_not_nil(mainEnv.minion.activeSkillList, "activeSkillList should be populated")
		assert.is_not_nil(mainEnv.minion.mainSkill, "mainSkill should be set")
	end)

	it("falls back to the first stat set when a saved skill loses a stat set", function()
		build.skillsTab:PasteSocketGroup("Toxic Domain 16/0  1")
		runCallback("OnFrame")

		local gem = build.skillsTab.socketGroupList[1].gemList[1]
		-- Pustule Explosion used to be Toxic Domain's second stat set.
		gem.statSet = { ToxicDomainPlayer = 2 }
		gem.statSetCalcs = { ToxicDomainPlayer = 2 }
		loadBuildFromXML(build:SaveDB("test"))

		assert.is_nil(launch.promptMsg)
		local main = build.calcsTab.mainEnv.player.mainSkill.activeEffect
		local calcs = build.calcsTab.calcsEnv.player.mainSkill.activeEffect
		assert.are.equal("ToxicDomainPlayer", main.grantedEffect.id)
		assert.are.equal(1, main.srcInstance.statSet.ToxicDomainPlayer)
		assert.are.equal(1, calcs.srcInstance.statSetCalcs.ToxicDomainPlayer)
		assert.are.equal(main.grantedEffect.statSets[1], main.statSet.statSet)
		assert.are.equal(calcs.grantedEffect.statSets[1], calcs.statSetCalcs.statSet)
	end)

	it("keeps valid stat sets independent of stale support-granted selections", function()
		build.skillsTab:PasteSocketGroup("Spark 20/0  1\nCharged Sparks 1/0  1")
		runCallback("OnFrame")

		local gems = build.skillsTab.socketGroupList[1].gemList
		gems[1].statSet = { SparkPlayer = 2 }
		gems[2].statSet = { TriggeredEmpoweredSparkPlayer = 2 }
		loadBuildFromXML(build:SaveDB("test"))

		assert.is_nil(launch.promptMsg)
		local skills = build.skillsTab.socketGroupList[1].displaySkillList
		assert.are.equal(2, skills[1].activeEffect.statSet.index)
		assert.are.equal("TriggeredEmpoweredSparkPlayer", skills[2].activeEffect.grantedEffect.id)
		assert.are.equal(1, skills[2].activeEffect.statSet.index)
	end)

	it("falls back for a missing minion stat set without changing the sidebar selection", function()
		build.skillsTab:PasteSocketGroup("Skeletal Sniper 20/0  1")
		runCallback("OnFrame")

		local gem = build.skillsTab.socketGroupList[1].gemList[1]
		gem.skillMinionSkill = 2
		gem.skillMinionSkillCalcs = 2
		gem.skillMinionSkillStatSetIndexLookup = { SummonSkeletalSnipersPlayer = { [2] = 3 } }
		gem.skillMinionSkillStatSetIndexLookupCalcs = { SummonSkeletalSnipersPlayer = { [2] = 4 } }
		loadBuildFromXML(build:SaveDB("test"))

		assert.is_nil(launch.promptMsg)
		assert.are.equal("Explosion", build.calcsTab.mainEnv.minion.mainSkill.activeEffect.statSet.statSet.label)
		assert.are.equal("Impact", build.calcsTab.calcsEnv.minion.mainSkill.activeEffect.statSetCalcs.statSet.label)
	end)

	it("applies minion skill stat set selections to the selected minion skill only", function()

		build.skillsTab:PasteSocketGroup("Skeletal Sniper 20/0  1")
		runCallback("OnFrame")

		local srcInstance = build.skillsTab.socketGroupList[1].gemList[1]
		srcInstance.skillMinionSkill = 2
		srcInstance.skillMinionSkillCalcs = 2
		srcInstance.skillMinionSkillStatSetIndexLookup = { SummonSkeletalSnipersPlayer = { [2] = 3 } }
		srcInstance.skillMinionSkillStatSetIndexLookupCalcs = { SummonSkeletalSnipersPlayer = { [2] = 3 } }
		build.buildFlag = true
		build.modFlag = true

		assert.has_no.errors(function()
			runCallback("OnFrame")
		end)

		local minionSkills = build.calcsTab.mainEnv.minion.activeSkillList
		assert.are.equals("Basic Attack", minionSkills[1].activeEffect.statSet.statSet.label)
		assert.are.equals("Explosion", minionSkills[2].activeEffect.statSet.statSet.label)
	end)

	it("Test blasphemy reserving Spirit", function()
		build.configTab.input.customMods = "+300 to Spirit"
		build.configTab:BuildModList()
		build.skillsTab:PasteSocketGroup("Blasphemy 20/0  1\nDespair 20/0  1\n")
		runCallback("OnFrame")

		local oneCurseReservation = build.calcsTab.mainOutput.SpiritReservedPercent
		assert.True(oneCurseReservation > 0)

		newBuild()

		build.configTab.input.customMods = "+300 to Spirit"
		build.configTab:BuildModList()
		build.skillsTab:PasteSocketGroup("Blasphemy 20/0  1\nDespair 20/0  1\nTemporal Chains 20/0  1\n")
		runCallback("OnFrame")

		assert.True(build.calcsTab.mainOutput.SpiritReservedPercent > oneCurseReservation)
	end)

	it("applies life reservation efficiency to Atziri's Communion Blasphemy reservation", function()
		build.configTab.input.customMods = "+1000 to maximum Life"
		build.configTab:BuildModList()
		build.skillsTab:PasteSocketGroup("Blasphemy 20/0  1\nDespair 20/0  1\nAtziri's Communion 1/0  1\n")
		runCallback("OnFrame")

		assert.are.equals(0, build.calcsTab.mainOutput.SpiritReserved)
		local reserved = build.calcsTab.mainOutput.LifeReserved
		assert.are.near(40, build.calcsTab.mainOutput.LifeReservedPercent, 0.5)

		build.configTab.input.customMods = "+1000 to maximum Life\n100% increased Life Reservation Efficiency"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.are.near(reserved / 2, build.calcsTab.mainOutput.LifeReserved, 1)
		assert.are.near(20, build.calcsTab.mainOutput.LifeReservedPercent, 0.5)
	end)

	it("rounds Blasphemy curse magnitudes to the nearest integer", function()
		build.configTab.input.customMods = "79% increased Curse Magnitudes"
		build.configTab.input.enemyIsBoss = "None"
		build.configTab:BuildModList()
		build.skillsTab:PasteSocketGroup("Blasphemy 10/0  1\nDespair 12/0  1\n")

		runCallback("OnFrame")

		assert.are.equals(-42, build.calcsTab.mainEnv.enemyDB:Sum("BASE", nil, "ChaosResist"))
	end)

	it("applies active skill reservation multiplier to linked buff spirit reservation", function()
		local gems = "skillId:PurityOfFirePlayer Purity of Fire 20/0  1\nVitality II 1/0  1\n"
		build.configTab.input.customMods = "+100 to Spirit"
		build.configTab:BuildModList()
		build.skillsTab:PasteSocketGroup(gems)
		runCallback("OnFrame")
		assert.is_true(build.calcsTab.mainOutput.SpiritReserved > 0)

		-- Purity no longer has a built-in reservation multiplier.
		local level = data.skills.PurityOfFirePlayer.levels[20]
		local original = level.reservationMultiplier
		finally(function()
			level.reservationMultiplier = original
		end)
		level.reservationMultiplier = -100
		newBuild()
		build.skillsTab:PasteSocketGroup(gems)
		runCallback("OnFrame")

		assert.are.equals(0, build.calcsTab.mainOutput.SpiritReserved)
	end)

	it("Keeps Virtuous armour scaling during Full DPS loop", function()
		build.itemsTab:CreateDisplayItemFromRaw("New Item\nRazor Quarterstaff\nQuality: 0")
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("skillId:VirtuousBarrierPlayer Virtuous Barrier 20/0  1")
		build.skillsTab:PasteSocketGroup("Falling Thunder 20/0  1")
		build.skillsTab:PasteSocketGroup("skillId:MeleeQuarterstaffPlayer Quarterstaff Strike 20/0  1")
		build.mainSocketGroup = 3
		runCallback("OnFrame")

		local calcs = LoadModule("Modules/Calcs")
		local env, cachedPlayerDB, cachedEnemyDB, cachedMinionDB = calcs.initEnv(build, "CALCULATOR")
		env.modDB:NewMod("Armour", "BASE", 1000, "Test Armour")
		env.modDB:NewMod("Damage", "INC", 10, "Test Armour Damage", ModFlag.Attack, 0, { type = "PerStat", stat = "Armour", div = 1 })
		calcs.perform(env)

		local normalArmour = env.player.output.Armour
		local normalDPS = env.player.output.TotalDPS
		assert.are.equals(1200, normalArmour)
		assert.is_true(normalDPS > 0)

		env = calcs.initEnv(build, "CALCULATOR", {}, {
			cachedPlayerDB = cachedPlayerDB,
			cachedEnemyDB = cachedEnemyDB,
			cachedMinionDB = cachedMinionDB,
			env = env,
			accelerate = {
				nodeAlloc = true,
				requirementsItems = true,
				requirementsGems = true,
				skills = true,
				everything = true,
			},
		})
		env.modDB:NewMod("Armour", "BASE", 1000, "Test Armour")
		env.modDB:NewMod("Damage", "INC", 10, "Test Armour Damage", ModFlag.Attack, 0, { type = "PerStat", stat = "Armour", div = 1 })
		calcs.perform(env)

		assert.are.equals(normalArmour, env.player.output.Armour)
		assert.are.near(normalDPS, env.player.output.TotalDPS, 0.001)
	end)

	it("Test cost efficiency modifiers", function()
		-- Test Mana Cost Efficiency
		build.skillsTab:PasteSocketGroup("Ball Lightning 1/0  1\n")
		runCallback("OnFrame")

		-- Get base mana cost (Ball Lightning level 1 has 9 mana cost)
		local baseCost = build.calcsTab.mainOutput.ManaCost
		assert.are.equals(9, baseCost)

		-- Add 50% mana cost efficiency (should reduce cost to 9/1.5 = 6)
		build.configTab.input.customMods = "50% increased Mana Cost Efficiency"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local reducedCost = build.calcsTab.mainOutput.ManaCost
		assert.are.equals(6, reducedCost)

		-- Test generic cost efficiency (should also affect mana)
		newBuild()
		build.skillsTab:PasteSocketGroup("Ball Lightning 1/0  1\n")
		build.configTab.input.customMods = "25% increased Cost Efficiency"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local genericEfficiencyCost = build.calcsTab.mainOutput.ManaCost
		-- The game rounds 9 / 1.25 = 7.2 after applying efficiency.
		assert.are.equals(7, genericEfficiencyCost)

		-- Test multiple efficiency sources stacking additively
		build.configTab.input.customMods = "25% increased Cost Efficiency\n25% increased Mana Cost Efficiency"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local stackedCost = build.calcsTab.mainOutput.ManaCost
		assert.are.equals(6, stackedCost) -- 9/(1 + 0.25 + 0.25) = 9/1.5 = 6
	end)

	it("Test cost efficiency with cost modifiers", function()
		-- Test interaction between cost efficiency and cost multipliers
		build.skillsTab:PasteSocketGroup("Ball Lightning 1/0  1\n")

		-- Add cost multiplier and efficiency
		build.configTab.input.customMods = "50% increased Mana Cost\n50% increased Mana Cost Efficiency"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local finalCost = build.calcsTab.mainOutput.ManaCost
		assert.are.equals(9, finalCost) -- round(floor(9 * 1.5) / 1.5)
	end)

	it("converts positive flat Mana cost to partial Life cost", function()
		build.skillsTab:PasteSocketGroup("Ball Lightning 1/0  1\n")
		build.configTab.input.customMods = "Skills Cost Life instead of 15% of Mana Cost\n+4 to Total Mana Cost"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.are.equals(2, build.calcsTab.mainOutput.LifeCost)
		assert.are.equals(11, build.calcsTab.mainOutput.ManaCost)
	end)

	it("converts positive flat Mana cost to full Life cost", function()
		build.skillsTab:PasteSocketGroup("Ball Lightning 1/0  1\n")
		build.configTab.input.customMods = "Skill Mana Costs Converted to Life Costs\n+4 to Total Mana Cost"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.are.equals(13, build.calcsTab.mainOutput.LifeCost)
		assert.are.equals(0, build.calcsTab.mainOutput.ManaCost)
	end)

	it("does not convert negative flat Mana cost to partial Life cost", function()
		build.skillsTab:PasteSocketGroup("Ball Lightning 1/0  1\n")
		build.configTab.input.customMods = "Skills Cost Life instead of 15% of Mana Cost\nNon-Channelling Skills have -7 to Total Mana Cost"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.are.equals(1, build.calcsTab.mainOutput.LifeCost)
		assert.are.equals(1, build.calcsTab.mainOutput.ManaCost)
	end)

	it("does not convert negative flat Mana cost to full Life cost", function()
		build.skillsTab:PasteSocketGroup("Ball Lightning 1/0  1\n")
		build.configTab.input.customMods = "Skill Mana Costs Converted to Life Costs\nNon-Channelling Skills have -7 to Total Mana Cost"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.are.equals(9, build.calcsTab.mainOutput.LifeCost)
		assert.are.equals(0, build.calcsTab.mainOutput.ManaCost)
	end)

	it("moves only positive flat Mana cost when skills cost Life instead", function()
		build.skillsTab:PasteSocketGroup("Ball Lightning 1/0  1\n")
		runCallback("OnFrame")
		local baseManaCost = build.calcsTab.mainOutput.ManaCost

		build.configTab.input.customMods = "Skills Cost Life instead of Mana\n+4 to Total Mana Cost"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		assert.are.equals(baseManaCost + 4, build.calcsTab.mainOutput.LifeCost)
		assert.are.equals(0, build.calcsTab.mainOutput.ManaCost)

		build.configTab.input.customMods = "Skills Cost Life instead of Mana\nNon-Channelling Skills have -7 to Total Mana Cost"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		assert.are.equals(baseManaCost, build.calcsTab.mainOutput.LifeCost)
		assert.are.equals(0, build.calcsTab.mainOutput.ManaCost)
	end)

	it("Gem Studded applies every most numerous support colour", function()
		build.configTab.input.customMods = "Skills Cost Life instead of Mana\nBlue: Skills have 30% less cost"
		build.configTab:BuildModList()
		build.skillsTab:PasteSocketGroup("Ball Lightning 1/0  1\n")
		runCallback("OnFrame")
		local conditions = build.calcsTab.mainEnv.modDB.conditions
		assert.is_not_true(conditions.MostNumerousRedSocketedSupports)
		assert.is_not_true(conditions.MostNumerousGreenSocketedSupports)
		assert.is_not_true(conditions.MostNumerousBlueSocketedSupports)
		assert.are.equals(9, build.calcsTab.mainOutput.LifeCost)

		build.skillsTab:PasteSocketGroup("Fireball 1/0  1\nAftershock I 1/0  1\nControlled Destruction 1/0  1\n")
		runCallback("OnFrame")
		conditions = build.calcsTab.mainEnv.modDB.conditions
		assert.is_true(conditions.MostNumerousRedSocketedSupports)
		assert.is_not_true(conditions.MostNumerousGreenSocketedSupports)
		assert.is_true(conditions.MostNumerousBlueSocketedSupports)
		assert.are.equals(7, build.calcsTab.mainOutput.LifeCost)
	end)

	it("Test socket group pasting with corruption levels and count", function()
		build.skillsTab:PasteSocketGroup("Wave of Frost 20/0  3 C+1\n Culmination I 1/0  1")
		assert.are.equals(3, build.skillsTab.socketGroupList[1].gemList[1].count)

		runCallback("OnFrame")

		assert.are.equals(3, build.skillsTab.socketGroupList[1].gemList[1].count)
		assert.are.equals(true, build.skillsTab.socketGroupList[1].gemList[1].corrupted)
		assert.are.equals(1, build.skillsTab.socketGroupList[1].gemList[1].corruptLevel)

		newBuild()
		-- Support gem first this time, with negative corruption value.
		build.skillsTab:PasteSocketGroup("Culmination I 1/0  1\nWave of Frost 20/20  2 C-1")
		assert.are.equals(2, build.skillsTab.socketGroupList[1].gemList[2].count)

		runCallback("OnFrame")

		assert.are.equals(2, build.skillsTab.socketGroupList[1].gemList[2].count)
		assert.are.equals(true, build.skillsTab.socketGroupList[1].gemList[2].corrupted)
		assert.are.equals(-1, build.skillsTab.socketGroupList[1].gemList[2].corruptLevel)
	end)

	it("Support granted skills don't inherit the corruption level of the supported gem", function()
		local function doomBlastLevel(corruption)
			newBuild()
			build.skillsTab:PasteSocketGroup("Despair 20/0  1" .. corruption .. "\nImpending Doom 1/0  1")
			runCallback("OnFrame")
			local levels = { }
			for _, skill in ipairs(build.calcsTab.mainEnv.player.activeSkillList) do
				levels[skill.activeEffect.grantedEffect.name] = skill.activeEffect.level
			end
			return levels["Despair"], levels["Doom Blast"]
		end

		local despair, doomBlast = doomBlastLevel("")
		local corruptedDespair, corruptedDoomBlast = doomBlastLevel(" C+1")

		assert.are.equals(despair + 1, corruptedDespair)
		assert.are.equals(doomBlast, corruptedDoomBlast)
		assert.are.equals(despair, doomBlast)
		assert.are.equals(corruptedDespair - 1, corruptedDoomBlast)
	end)

	it("Fractional skill count scales Full DPS", function()
		build.skillsTab:PasteSocketGroup("Ball Lightning 20/0  1")
		build.skillsTab.socketGroupList[1].includeInFullDPS = true
		runCallback("OnFrame")

		local fullDPS = build.calcsTab.mainOutput.FullDPS
		assert.truthy(fullDPS)
		assert.True(fullDPS > 0)

		newBuild()

		build.skillsTab:PasteSocketGroup("Ball Lightning 20/0  0.5")
		build.skillsTab.socketGroupList[1].includeInFullDPS = true
		runCallback("OnFrame")

		assert.are.equals(0.5, build.skillsTab.socketGroupList[1].gemList[1].count)
		assert.True(math.abs(build.calcsTab.mainOutput.FullDPS - fullDPS * 0.5) < fullDPS * 0.001)
	end)

	it("Test mana cost efficiency with support gems", function()
		-- Test interaction between cost efficiency and cost multipliers
		build.skillsTab:PasteSocketGroup("Contagion 6/0  1\nMagnified Area I 1/0  1")

		-- Add efficiency
		build.configTab.input.customMods = "36% increased Mana Cost Efficiency"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local finalCost = build.calcsTab.mainOutput.ManaCost
		assert.are.equals(16, round(finalCost))
	end)

	it("Consumed Charge Effect", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Warmonger Bow
		]])
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Spiral Volley 20/0  1")
		runCallback("OnFrame")
		build.configTab.input.useFrenzyCharges = true
		build.configTab.input.overrideFrenzyCharges = 1
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local baseTotalDPS = build.calcsTab.mainOutput.TotalDPS
		build.configTab.input.customMods = "Benefits from consuming Frenzy Charges for your Skills have 50% chance to be doubled"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local thrillingChaseTotalDPS = build.calcsTab.mainOutput.TotalDPS
		assert.True(baseTotalDPS < thrillingChaseTotalDPS)
		assert.are.equals(50, build.calcsTab.mainEnv.modDB:Sum("BASE", nil, "Multiplier:ConsumedFrenzyChargeEffect"))


		newBuild()
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Warmonger Bow
		]])
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Spiral Volley 20/0  1\nHeightened Charges 1/0 1")
		runCallback("OnFrame")
		build.configTab.input.useFrenzyCharges = true
		build.configTab.input.overrideFrenzyCharges = 1
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local heightenedChargesTotalDPS = build.calcsTab.mainOutput.TotalDPS
		assert.True(baseTotalDPS < heightenedChargesTotalDPS)
		local heightenedChargesEffect = build.calcsTab.calcsEnv.player.activeSkillList[1].skillModList:GetMultiplier("ConsumedFrenzyChargeEffect", build.calcsTab.calcsEnv.player.activeSkillList[1].skillCfg)
		assert.True(heightenedChargesEffect > 0)

		build.configTab.input.customMods = "Benefits from consuming Frenzy Charges for your Skills have 50% chance to be doubled"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		-- thrilling and heightened charges > thrilling
		assert.True(thrillingChaseTotalDPS < build.calcsTab.mainOutput.TotalDPS)
		assert.are.equals(50 + heightenedChargesEffect, build.calcsTab.calcsEnv.player.activeSkillList[1].skillModList:GetMultiplier("ConsumedFrenzyChargeEffect", build.calcsTab.calcsEnv.player.activeSkillList[1].skillCfg))
	end)

	it("Test 'every rage also grants you' for minion mods and minion apply to you mods", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Fanatic Greathammer
			Quality: 0
		]])
		build.itemsTab:AddDisplayItem()

		build.skillsTab:PasteSocketGroup("Unearth 20/0  1")
		build.skillsTab:PasteSocketGroup("Leap Slam 20/0  1\nRage I 1/0  1")
		runCallback("OnFrame")

		local baseUnearthAttackSpeed = build.calcsTab.mainOutput.Minion.Speed

		build.configTab.input.customMods = "Every Rage also grants you 1% increased Minion Attack Speed"
		build.configTab.input.multiplierRage = 30
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.True(baseUnearthAttackSpeed < build.calcsTab.mainOutput.Minion.Speed)

		newBuild()
		build.itemsTab:CreateDisplayItemFromRaw([[
			Rarity: UNIQUE
			Chober Chaber
			Leaden Greathammer
			Variant: Pre 0.1.1
			Variant: Current
			Selected Variant: 2
			Quality: 20
			LevelReq: 33
			Implicits: 0
			+100 Intelligence Requirement
			{variant:1}{range:0.5}(80-120)% increased Physical Damage
			{variant:2}{range:0.5}Adds (58-65) to (102-110) Physical Damage
			{range:0.5}+(80-100) to maximum Mana
			{variant:2}+50 to Spirit
			{variant:1}+5% to Critical Hit Chance
			Increases and Reductions to Minion Damage also affect you
		]])
		build.itemsTab:AddDisplayItem()

		build.skillsTab:PasteSocketGroup("Leap Slam 20/0  1\nRage I 1/0  1")
		runCallback("OnFrame")

		build.configTab.input.multiplierRage = 30
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local baseLeapSlamHit = build.calcsTab.mainOutput.AverageDamage

		build.configTab.input.customMods = "Every Rage also grants you 1% increased Minion Damage"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.True(baseLeapSlamHit < build.calcsTab.mainOutput.AverageDamage)
	end)

	it("applies generated minion offensive multiplier to attack damage", function()
		build.skillsTab:PasteSocketGroup("Wolf Pack 20/0  1")
		runCallback("OnFrame")

		local minion = build.calcsTab.mainEnv.minion
		local expectedPhysicalMax = floor(floor(build.calcsTab.mainEnv.data.monsterAllyDamageTable[minion.level]) * minion.minionData.damage * (1 + minion.minionData.damageSpread))

		assert.are.equals(expectedPhysicalMax, minion.weaponData1.PhysicalMax)
		assert.are.near(-30, minion.mainSkill.skillModList:Sum("MORE", minion.mainSkill.skillCfg, "AddedDamage"), 0.0001)
		assert.are.equals(0, minion.mainSkill.skillModList:Sum("MORE", minion.mainSkill.skillCfg, "Damage"))
	end)

	it("does not apply minion offensive multiplier to spectre or companion added damage", function()
		for _, skill in ipairs({ "Spectre: Lightless Abomination 20/0  1", "Companion: Lightless Abomination 20/0  1" }) do
			newBuild()
			build.skillsTab:PasteSocketGroup(skill)
			runCallback("OnFrame")

			local minion = build.calcsTab.mainEnv.minion
			assert.are.equals(0, minion.mainSkill.skillModList:Sum("MORE", minion.mainSkill.skillCfg, "AddedDamage"))
		end
	end)

	it("uses selected companion names in skill displays", function()
		build.skillsTab:PasteSocketGroup("Companion: Lightless Abomination 20/0  1")
		build.skillsTab:PasteSocketGroup("Companion: Lightless Moray 20/0  1")
		build.skillsTab.socketGroupList[1].includeInFullDPS = true
		build.skillsTab.socketGroupList[2].includeInFullDPS = true
		runCallback("OnFrame")

		local skillNames = { }
		for _, skill in ipairs(build.calcsTab.mainOutput.SkillDPS) do
			skillNames[skill.name] = true
		end
		assert.is_true(skillNames["Companion: Lightless Abomination"])
		assert.is_true(skillNames["Companion: Lightless Moray"])

		build:RefreshSkillSelectControls(build.controls, 1, "")
		assert.are.equals("Companion: Lightless Abomination", build.controls.mainSkill.list[1].label)

		build:RefreshSkillSelectControls(build.controls, 2, "")
		assert.are.equals("Companion: Lightless Moray", build.controls.mainSkill.list[1].label)
	end)

	it("Inspiring Ally only mirrors companion damage, not generic minion damage", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Fanatic Greathammer
			Quality: 0
		]])
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Leap Slam 20/0  1")
		runCallback("OnFrame")

		local baseLeapSlamHit = build.calcsTab.mainOutput.AverageDamage

		build.configTab.input.customMods = "Increases and Reductions to Companion Damage also apply to you\nMinions deal 20% increased Damage"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.are.equals(baseLeapSlamHit, build.calcsTab.mainOutput.AverageDamage)

		build.configTab.input.customMods = "Increases and Reductions to Companion Damage also apply to you\nCompanions deal 12% increased Damage"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.True(baseLeapSlamHit < build.calcsTab.mainOutput.AverageDamage)
	end)

	it("Inspiring Ally does not tag the player's skill as creating a companion", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Fanatic Greathammer
			Quality: 0
		]])
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Leap Slam 20/0  1")
		build.configTab.input.customMods = "Increases and Reductions to Companion Damage also apply to you"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local mainSkill = build.calcsTab.mainEnv.player.mainSkill
		assert.are.equals("Leap Slam", mainSkill.activeEffect.grantedEffect.name)
		-- Passes that reuse the skill (accelerated misc calculator, full DPS) would otherwise see Condition:HaveCompanion
		assert.is_nil(mainSkill.skillTypes[SkillType.CreatesCompanion])
	end)

	it("Test stacking persistent buff supports of same category", function()
		build.skillsTab:PasteSocketGroup("Arctic Armour 20/0  1\nClarity I 1/0  1")
		build.skillsTab:PasteSocketGroup("Time of Need 20/0  1\nClarity II 1/0  1")
		runCallback("OnFrame")
		assert.are.equals(build.calcsTab.calcsOutput.BuffList, "Clarity I, Clarity II")

		newBuild()
		build.skillsTab:PasteSocketGroup("Arctic Armour 20/0  1\nClarity I 1/0  1\nClarity II 1/0 1")
		build.skillsTab:PasteSocketGroup("Time of Need 20/0  1\nClarity II 1/0  1")
		runCallback("OnFrame")
		assert.are.equals(build.calcsTab.calcsOutput.BuffList, "Clarity II")

		newBuild()
		build.skillsTab:PasteSocketGroup("Arctic Armour 20/0  1\nClarity II 1/0  1")
		build.skillsTab:PasteSocketGroup("Time of Need 20/0  1\nClarity II 1/0  1")
		runCallback("OnFrame")
		assert.are.equals(build.calcsTab.calcsOutput.BuffList, "Clarity II")
	end)

	it("adds 25% of corpse life as physical damage with Bone Shrapnel in Full DPS", function()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1\nBone Shrapnel 1/0  1")
		runCallback("OnFrame")
		local group = build.skillsTab.socketGroupList[1]
		group.includeInFullDPS = true
		group.mainActiveSkill = 2
		build.calcsTab:BuildOutput()
		assert.are.equal("TriggeredBoneShrapnelPlayer", build.calcsTab.mainEnv.player.mainSkill.activeEffect.grantedEffect.id)
		assert.is_true(build.calcsTab.mainOutput.PhysicalMinBase > 0)
		build.configTab.input.detonateDeadCorpseLife = 10000
		build.configTab:BuildModList()
		build.calcsTab:BuildOutput()
		assert.are.equal(2500, build.calcsTab.mainOutput.PhysicalMinBase)
		assert.are.equal(2500, build.calcsTab.mainOutput.PhysicalMaxBase)
	end)

	it("adds 10% of corpse life as base cold damage with Frozen Spite", function()
		build.configTab.input.detonateDeadCorpseLife = 10000
		build.configTab:BuildModList()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1\nFrozen Spite 1/0  1")
		runCallback("OnFrame")
		local group = build.skillsTab.socketGroupList[1]
		group.includeInFullDPS = true
		group.mainActiveSkill = 2
		build.calcsTab:BuildOutput()
		assert.are.equal("TriggeredSupportFrozenSpiteIceFragmentPlayer", build.calcsTab.mainEnv.player.mainSkill.activeEffect.grantedEffect.id)
		local skillData = build.calcsTab.mainEnv.player.mainSkill.skillData
		assert.are.equal(1000, skillData.ColdBonusMin)
		assert.are.equal(1000, skillData.ColdBonusMax)
	end)

	it("Test monster power config", function()
		build.skillsTab:PasteSocketGroup("Seismic Cry 20/0  1\nCorrupting Cry I 1/0  1")
		runCallback("OnFrame")
		selectActiveSkillById(build.skillsTab.socketGroupList[#build.skillsTab.socketGroupList], "TriggeredCorruptingCryPlayer")

		const corruptedBlood = build.calcsTab.mainOutput.CorruptedBlood
		assert.is_not_nil(corruptedBlood)

		build.configTab.input.monsterPower = 10
		build.configTab:BuildModList()
		runCallback("OnFrame")
		const corruptedBloodWithMonsterPower = build.calcsTab.mainOutput.CorruptedBlood
		assert.is_not_nil(corruptedBloodWithMonsterPower)

		build.configTab.input.monsterPower = 20
		build.configTab:BuildModList()
		runCallback("OnFrame")
		assert.True(build.calcsTab.mainOutput.CorruptedBlood == 2 * corruptedBloodWithMonsterPower)
	end)

	it("support-granted active skills inherit the linked active skill level", function()
		local function getCorruptedBlood(socketGroupText)
			newBuild()
			build.skillsTab:PasteSocketGroup(socketGroupText)
			runCallback("OnFrame")

			local activeSkill = selectActiveSkillById(build.skillsTab.socketGroupList[#build.skillsTab.socketGroupList], "TriggeredCorruptingCryPlayer")
			assert.is_not_nil(activeSkill)
			assert.are.equals(20, activeSkill.activeEffect.level)
			assert.are.equals("TriggeredCorruptingCryPlayer", build.calcsTab.mainEnv.player.mainSkill.activeEffect.grantedEffect.id)
			return build.calcsTab.mainOutput.CorruptedBlood
		end

		local warcryFirstBlood = getCorruptedBlood("Seismic Cry 20/0  1\nCorrupting Cry I 1/0  1")
		local supportFirstBlood = getCorruptedBlood("Corrupting Cry I 1/0  1\nSeismic Cry 20/0  1")

		assert.is_not_nil(warcryFirstBlood)
		assert.are.equals(warcryFirstBlood, supportFirstBlood)
	end)

	it("support-granted active skills inherit from the supported skill regardless of meta gem order", function()
		local expectedDamage
		for _, socketGroupText in ipairs({
			"Cast on Critical 10/0  1\nDespair 20/0  1\nDoedre's Undoing 1/0  1",
			"Despair 20/0  1\nCast on Critical 10/0  1\nDoedre's Undoing 1/0  1",
			"Doedre's Undoing 1/0  1\nCast on Critical 10/0  1\nDespair 20/0  1",
		}) do
			newBuild()
			build.skillsTab:PasteSocketGroup(socketGroupText)
			local socketGroup = build.skillsTab.socketGroupList[#build.skillsTab.socketGroupList]
			recalculate()
			local darkConsequences = selectActiveSkillById(socketGroup, "ChaosFrogExplosionPlayer")
			assert.is_not_nil(darkConsequences)
			assert.are.equals(20, darkConsequences.activeEffect.level)
			assert.are.equals(20, build.calcsTab.mainOutput.GemLevel)
			assert.are.equals(20, build.calcsTab.calcsOutput.GemLevel)
			local baseDamage = build.calcsTab.mainOutput.AverageDamage
			assert.True(baseDamage > 0)
			expectedDamage = expectedDamage or baseDamage
			assert.are.equals(expectedDamage, baseDamage)

			-- Inherit the curse's final level, including supports and global bonuses,
			-- without adding the support gem's own matching chaos level bonus again.
			newBuild()
			build.skillsTab:PasteSocketGroup(socketGroupText .. "\nChaos Mastery 1/0  1")
			socketGroup = build.skillsTab.socketGroupList[#build.skillsTab.socketGroupList]
			build.configTab.input.customMods = "+2 to Level of all Chaos Skills"
			build.configTab:BuildModList()
			recalculate()
			darkConsequences = selectActiveSkillById(socketGroup, "ChaosFrogExplosionPlayer")
			assert.are.equals(23, darkConsequences.activeEffect.level)
			assert.are.equals(23, build.calcsTab.mainOutput.GemLevel)
			assert.are.equals(23, build.calcsTab.calcsOutput.GemLevel)
			assert.True(build.calcsTab.mainOutput.AverageDamage > baseDamage)

			local calcFunc, calcBase = build.calcsTab:GetMiscCalculator()
			assert.are.equals(23, calcBase.GemLevel)
			assert.are.equals(23, calcFunc().GemLevel)
		end
	end)

	it("support-granted active skills inherit tree gem levels from the linked skill", function()
		build.skillsTab:PasteSocketGroup("Despair 20/0  1\nDoedre's Undoing 1/0  1")
		local socketGroup = build.skillsTab.socketGroupList[#build.skillsTab.socketGroupList]
		recalculate()
		local darkConsequences = selectActiveSkillById(socketGroup, "ChaosFrogExplosionPlayer")
		assert.is_not_nil(darkConsequences)
		assert.are.equals(20, darkConsequences.activeEffect.level)
		assert.are.equals(20, build.calcsTab.mainOutput.GemLevel)
		local baseDamage = build.calcsTab.mainOutput.AverageDamage

		local chaosMasteryNode = build.spec.nodes[63074]
		assert.are.equals("Dark Entries", chaosMasteryNode.dn)
		assert.are.equals("+1 to Level of all Chaos Skills", chaosMasteryNode.sd[1])
		chaosMasteryNode.alloc = true
		build.spec.allocNodes[chaosMasteryNode.id] = chaosMasteryNode
		recalculate()

		darkConsequences = selectActiveSkillById(socketGroup, "ChaosFrogExplosionPlayer")
		-- the support gem also matches "all Chaos Skills", but its own gem level modifiers
		-- must not stack on top of the level inherited from Despair
		assert.are.equals(21, darkConsequences.activeEffect.level)
		assert.are.equals(21, build.calcsTab.mainOutput.GemLevel)
		assert.True(build.calcsTab.mainOutput.AverageDamage > baseDamage)

		local calcFunc, calcBase = build.calcsTab:GetMiscCalculator()
		local withoutNode = calcFunc({ removeNodes = { [chaosMasteryNode] = true } })
		assert.are.equals(21, calcBase.GemLevel)
		assert.are.equals(20, withoutNode.GemLevel)
		assert.True(withoutNode.AverageDamage < calcBase.AverageDamage)
	end)
	it("Flame Breath attack speed scales DPS and is not capped by its channel cooldown", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Roaring Talisman
		]])
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")

		build.skillsTab:PasteSocketGroup("Flame Breath 20/0  1")
		runCallback("OnFrame")

		local baseSpeed = build.calcsTab.mainOutput.Speed
		local baseDPS = build.calcsTab.mainOutput.TotalDPS

		assert.True(baseSpeed > 1)
		assert.True(baseDPS > 0)

		build.configTab.input.customMods = "100% increased attack speed"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.True(build.calcsTab.mainOutput.Speed > baseSpeed * 1.9)
		assert.True(build.calcsTab.mainOutput.TotalDPS > baseDPS * 1.9)
	end)

	it("Test Atziri's Allure - ignore curse limit", function()
		build.skillsTab:PasteSocketGroup("Elemental Weakness 20/0  1\nAtziri's Allure 1/0 1")
		build.skillsTab:PasteSocketGroup("Despair 20/0  1\n")
		runCallback("OnFrame")

		local curseList = build.calcsTab.calcsOutput.CurseList
		assert.True(curseList:match("Despair") ~= nil and curseList:match("Elemental Weakness") ~= nil)
	end)

	-- skills that don't have a base CD and have more than one use need to use the added cooldown
	it("Test Added Cooldown interaction with additional Cooldown Uses", function()
		build.configTab.input.customMods = "+1 Cooldown Use"
		build.configTab:BuildModList()
		build.skillsTab:PasteSocketGroup("Thunderstorm 20/0  1\nHourglass 1/0 1\n")
		runCallback("OnFrame")

		assert.True(build.calcsTab.calcsOutput.Cooldown == 10)
	end)

	it("does not count item or tree granted active skills as gem groups", function()
		local function fakeGem(name, grantedEffect, extra)
			local gem = {
				enabled = true,
				gemData = {
					name = name,
					grantedEffect = grantedEffect or { },
				},
			}
			for key, value in pairs(extra or { }) do
				gem[key] = value
			end
			return gem
		end

		local skillsTab = {
			socketGroupList = {
				{ enabled = false, gemList = { fakeGem("Disabled Skill") } },
				{ enabled = true, gemList = { fakeGem("Disabled Gem", nil, { enabled = false }) } },
				{ enabled = true, gemList = { fakeGem("Item Skill", { fromItem = true }) } },
				{ enabled = true, gemList = { fakeGem("Tree Skill", { fromTree = true }) } },
				{ enabled = true, gemList = { fakeGem("Stored Item Skill", nil, { fromItem = true }) } },
				{ enabled = true, gemList = { fakeGem("Socketed Skill"), fakeGem("Item Support", { support = true, fromItem = true }) } },
			},
		}

		build.skillsTab.UpdateGlobalGemCountAssignments(skillsTab)

		assert.are.equals(1, GlobalGemAssignments["GemGroupCount"])
	end)

	it("Test hidden meta supports do not count as connected supports", function()
		build.skillsTab:PasteSocketGroup("Cast on Critical 20/0  1\nArc 20/0  1\nUhtred's Omen 1/0  1\nRising Tempest 1/0  1")
		runCallback("OnFrame")

		local arcSkill = nil
		for _, activeSkill in ipairs(build.calcsTab.calcsEnv.player.activeSkillList) do
			if activeSkill.activeEffect.grantedEffect.name == "Arc" then
				arcSkill = activeSkill
				break
			end
		end

		assert.is_not_nil(arcSkill)
		assert.are.equals(2, arcSkill.skillModList:GetMultiplier("SupportCount", arcSkill.skillCfg))
		assert.are.equals(2, arcSkill.skillModList:Sum("BASE", arcSkill.skillCfg, "GemSupportLevel"))
	end)

	it("Test Elemental Conflux element selection", function()
		build.skillsTab:PasteSocketGroup("Arc 20/0  1")
		build.skillsTab:PasteSocketGroup("Elemental Conflux 20/0  1")
		build.configTab.input.elementalConfluxElement = 2 -- Lightning
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local lightningDPS = build.calcsTab.mainOutput.TotalDPS

		-- Cold element should not boost a lightning skill
		build.configTab.input.elementalConfluxElement = 3 -- Cold
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local coldSelectedDPS = build.calcsTab.mainOutput.TotalDPS

		assert.True(lightningDPS > coldSelectedDPS)

		-- Average should give an intermediate boost (1/3 per element)
		build.configTab.input.elementalConfluxElement = 1 -- Average
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local avgDPS = build.calcsTab.mainOutput.TotalDPS

		assert.True(avgDPS > coldSelectedDPS)
		assert.True(avgDPS < lightningDPS)
	end)

	it("scales spell bleed magnitude from maximum Life", function()
		build.configTab.input.customMods = [[
			+5000 to maximum Life
			100% chance to inflict Bleeding on Hit
			Non-Channelling Spells have 3% increased Magnitude of Ailments per 100 maximum Life
		]]
		build.configTab:BuildModList()
		build.skillsTab:PasteSocketGroup("Unearth 20/0  1")
		runCallback("OnFrame")

		assert.are.equals(1 + math.floor(build.calcsTab.mainOutput.Life / 100) * 0.03, build.calcsTab.mainOutput.BleedMagnitudeEffect)
	end)

	it("Test flicker strike scales with power charges", function()
		build.skillsTab:PasteSocketGroup("Flicker Strike 20/0  1")
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Sinister Quarterstaff
			Quality: 0
		]])
		build.itemsTab:AddDisplayItem()

		runCallback("OnFrame")

		local avgNoCharges = build.calcsTab.mainOutput.AverageDamage
		local avgBurstNoCharges = build.calcsTab.mainOutput.AverageBurstDamage
		local speedNoCharges = build.calcsTab.mainOutput.Speed

		-- Burst isn't calculated with no charges
		assert.truthy(avgNoCharges)
		assert.True(avgBurstNoCharges == avgNoCharges)

		build.configTab.input.usePowerCharges = true
		build.configTab.input.overridePowerCharges = 2
		build.configTab:BuildModList()

		runCallback("OnFrame")
		-- Burst should be higher due to having multiple strikes, while average
		-- is only slightly higher due to power charges
		local avgCharges = build.calcsTab.mainOutput.AverageDamage
		local avgBurstCharges = build.calcsTab.mainOutput.AverageBurstDamage

		assert.True(avgNoCharges == avgCharges)
		assert.True(avgCharges < avgBurstCharges)
		-- Strikes 2 times per charge
		assert.True(avgNoCharges * 4 <= avgBurstCharges)
		assert.True(avgBurstCharges <= avgNoCharges * 6)
		-- Only the 4 additional strikes have 185% more Attack Speed
		assert.are.near(5 / (1 + 4 / 2.85), build.calcsTab.mainOutput.Speed / speedNoCharges, 0.01)


		-- One with the Storm strikes 2 additional times
		build.configTab.input.customMods = "quarterstaff skills that consume power charges count as consuming an additional power charge"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		assert.True(avgNoCharges * 6 <= build.calcsTab.mainOutput.AverageBurstDamage)
	end)

	it("Test Barrage only repeats Barrageable skills", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Warmonger Bow
			Quality: 0
		]])
		build.itemsTab:AddDisplayItem()

		build.skillsTab:PasteSocketGroup("Spiral Volley 20/0  1")
		runCallback("OnFrame")
		local spiralVolleyDPS = build.calcsTab.mainOutput.TotalDPS

		build.skillsTab:PasteSocketGroup("Barrage 20/0  1")
		runCallback("OnFrame")
		assert.are.equals(spiralVolleyDPS, build.calcsTab.mainOutput.TotalDPS)

		newBuild()

		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Warmonger Bow
			Quality: 0
		]])
		build.itemsTab:AddDisplayItem()

		build.skillsTab:PasteSocketGroup("Ice Shot 20/0  1")
		runCallback("OnFrame")
		local iceShotDPS = build.calcsTab.mainOutput.TotalDPS

		build.skillsTab:PasteSocketGroup("Barrage 20/0  1")
		runCallback("OnFrame")
		assert.True(build.calcsTab.mainOutput.TotalDPS > iceShotDPS)
	end)

	it("Test Unwilling Offering", function()
		build.configTab.input.customMods = [[
			Your Offerings affect you instead of your Minions
			Offerings created by Culling Enemies have 1% increased Effect per Power of Culled Enemy
		]]
		build.configTab:BuildModList()
		runCallback("OnFrame")

		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		runCallback("OnFrame")
		local baseFireball = build.calcsTab.mainOutput.TotalDPS

		build.skillsTab:PasteSocketGroup("Pain Offering 20/0  1")
		runCallback("OnFrame")
		local fireBallPain = build.calcsTab.mainOutput.TotalDPS
		assert.True(fireBallPain > baseFireball)

		build.skillsTab:PasteSocketGroup("Soul Offering 20/0  1")
		runCallback("OnFrame")
		local fireBallPainSoul = build.calcsTab.mainOutput.TotalDPS
		assert.True(fireBallPainSoul > fireBallPain)
		assert.equals(build.calcsTab.calcsOutput.BuffList, "Pain Offering, Soul Offering")

		build.configTab.input.unwillingOfferingPower = 20
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local incEffectOfferings = build.calcsTab.mainOutput.TotalDPS
		assert.True(incEffectOfferings > fireBallPainSoul)

		newBuild()
		build.configTab.input.customMods = [[
			Your Offerings affect you instead of your Minions
			Offerings created by Culling Enemies have 1% increased Effect per Power of Culled Enemy
		]]
		build.configTab:BuildModList()
		runCallback("OnFrame")
		build.skillsTab:PasteSocketGroup("Raise Zombie 20/0  1")
		build.skillsTab:PasteSocketGroup("Soul Offering 20/0  1")
		runCallback("OnFrame")
		assert.equals(build.calcsTab.calcsOutput.Minion.BuffList, "")
	end)

	it("Test Umbral Well", function()
		build.configTab.input.customMods = [[
			Skeletal Minions you would create instead grant you Umbral Souls for each Minion you would have created
		]]
		build.configTab:BuildModList()
		runCallback("OnFrame")

		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		runCallback("OnFrame")
		local baseFireball = build.calcsTab.mainOutput.TotalDPS

		build.skillsTab:PasteSocketGroup("Skeletal Storm Mage 20/0  1")
		runCallback("OnFrame")

		-- if one works they all do, surely
		assert.True(build.calcsTab.mainOutput.TotalDPS > baseFireball)
	end)

	it("Test Minion Pact damage requires a minion in your presence", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Warmonger Bow
			Quality: 0
		]])
		build.itemsTab:AddDisplayItem()

		build.skillsTab:PasteSocketGroup("Lightning Arrow 1/0  1\nMinion Pact I 1/0  1")
		runCallback("OnFrame")

		local activeSkill = build.calcsTab.calcsEnv.player.activeSkillList[1]
		assert.are.equals(0, activeSkill.skillModList:Sum("MORE", activeSkill.skillCfg, "Damage"))
		local noMinionDps = build.calcsTab.calcsOutput.TotalDPS

		build.configTab.input.multiplierMinionsInPresence = 1
		build.configTab:BuildModList()
		runCallback("OnFrame")

		activeSkill = build.calcsTab.calcsEnv.player.activeSkillList[1]
		assert.are.equals(30, activeSkill.skillModList:Sum("MORE", activeSkill.skillCfg, "Damage"))
		assert.True(build.calcsTab.calcsOutput.TotalDPS > noMinionDps)
	end)

	it("Test conditional exposure supports make exposure configurable", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Razor Quarterstaff
			Quality: 0
		]])
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")

		build.skillsTab:PasteSocketGroup("Killing Palm 20/0  1\nLightning Attunement 1/0  1\nLightning Exposure 1/0  1")
		runCallback("OnFrame")

		assert.True(build.calcsTab.mainEnv.player.modDB:GetCondition("CanApplyLightningExposure"))
	end)

	it("Test exposure supports on other active skills make exposure configurable", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Razor Quarterstaff
			Quality: 0
		]])
		build.itemsTab:AddDisplayItem()

		build.skillsTab:PasteSocketGroup("Spark 20/0  1")
		build.skillsTab:PasteSocketGroup("Killing Palm 20/0  1\nLightning Attunement 1/0  1\nLightning Exposure 1/0  1")
		runCallback("OnFrame")

		assert.are.equals("Spark", build.calcsTab.mainEnv.player.mainSkill.activeEffect.grantedEffect.name)
		assert.True(build.calcsTab.mainEnv.player.modDB:GetCondition("CanApplyLightningExposure"))

		build.configTab.input.conditionEnemyLightningExposure = true
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.are.equals(30, build.calcsTab.mainEnv.enemyDB:Sum("BASE", nil, "LightningExposure"))
	end)

	it("Test Potent Exposure only scales exposure from supported skills", function()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1\nFire Exposure 1/0  1")
		build.configTab.input.conditionEnemyFireExposure = true
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local fireResistWithoutPotentExposure = build.calcsTab.mainEnv.enemyDB:Sum("BASE", nil, "FireResist")

		newBuild()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1\nFire Exposure 1/0  1")
		build.skillsTab:PasteSocketGroup("Spark 20/0  1\nPotent Exposure 1/0  1")
		build.configTab.input.conditionEnemyFireExposure = true
		build.configTab:BuildModList()
		runCallback("OnFrame")
		assert.are.equals(fireResistWithoutPotentExposure, build.calcsTab.mainEnv.enemyDB:Sum("BASE", nil, "FireResist"))

		newBuild()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1\nFire Exposure 1/0  1\nPotent Exposure 1/0  1")
		build.configTab.input.conditionEnemyFireExposure = true
		build.configTab:BuildModList()
		runCallback("OnFrame")
		assert.are.equals(30, build.calcsTab.mainEnv.enemyDB:Sum("BASE", nil, "FireExposure"))
		assert.True(build.calcsTab.mainEnv.enemyDB:Sum("BASE", nil, "FireResist") < fireResistWithoutPotentExposure)
	end)

	it("averages inverted elemental resistance after penetration", function()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		build.configTab.input.enemyIsBoss = "None"
		build.configTab.input.enemyFireResist = 50
		build.configTab.input.customMods = "Hits have 50% chance to treat Enemy Monster Elemental Resistance values as inverted\nDamage Penetrates 50% of Enemy Fire Resistance"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.are.equals(1.25, build.calcsTab.calcsOutput.FireEffMult)
		local breakdownText = table.concat(build.calcsTab.calcsEnv.player.breakdown.FireEffMult, "\n")
		assert.truthy(breakdownText:match("inverted hit"))
		assert.truthy(breakdownText:match("weighted average"))
	end)

	it("ignores non-negative elemental resistance after inversion", function()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		build.configTab.input.enemyIsBoss = "None"
		build.configTab.input.enemyFireResist = -50
		build.configTab.input.conditionEnemyFrozen = true
		build.configTab.input.customMods = "Hits have 100% chance to treat Enemy Monster Elemental Resistance values as inverted\nHits ignore non-negative Elemental Resistances of Frozen Enemies"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.are.equals(1, build.calcsTab.calcsOutput.FireEffMult)
	end)

	it("inverts the selected lowest elemental resistance", function()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		build.configTab.input.enemyIsBoss = "None"
		build.configTab.input.enemyFireResist = 50
		build.configTab.input.enemyColdResist = 20
		build.configTab.input.enemyLightningResist = 30
		build.configTab.input.customMods = "Hits have 100% chance to treat Enemy Monster Elemental Resistance values as inverted\nElemental Damage you Deal with Hits is Resisted by Lowest Elemental Resistance instead"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.are.equals(1.2, build.calcsTab.calcsOutput.FireEffMult)
	end)

	it("shows the resistance used for each inversion outcome", function()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		build.configTab.input.enemyIsBoss = "None"
		build.configTab.input.enemyFireResist = 50
		build.configTab.input.conditionEnemyFrozen = true
		build.configTab.input.customMods = "Hits have 50% chance to treat Enemy Monster Elemental Resistance values as inverted\nHits ignore non-negative Elemental Resistances of Frozen Enemies"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.are.equals(1.25, build.calcsTab.calcsOutput.FireEffMult)
		local breakdownText = table.concat(build.calcsTab.calcsEnv.player.breakdown.FireEffMult, "\n")
		assert.truthy(breakdownText:match("0%% ^8%(non%-inverted hit after penetration%)"))
		assert.truthy(breakdownText:match("%-50%% ^8%(inverted hit after penetration%)"))
	end)

	it("Test granted skills with exposure stats make exposure configurable", function()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		runCallback("OnFrame")
		assert.is_false(build.configTab.varControls.conditionEnemyFireExposure:shown())

		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Ruby Ring
			Implicits: 0
			Grants Skill: Shattering Concoction
		]])
		local item = build.itemsTab.displayItem
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")

		assert.are.equals("Fireball", build.calcsTab.mainEnv.player.mainSkill.activeEffect.grantedEffect.name)
		local grantedGroup = findGrantedGroup("sourceItem", item)
		assert.is_not_nil(grantedGroup)
		assert.are.equals("ShatteringConcoctionPlayer", grantedGroup.gemList[1].skillId)
		assert.True(build.calcsTab.mainEnv.player.modDB:GetCondition("CanApplyFireExposure"))
		assert.True(build.configTab.varControls.conditionEnemyFireExposure:shown())

		build.itemsTab.slots["Ring 1"]:SetSelItemId(0)
		recalculate()
		assert.is_false(build.configTab.varControls.conditionEnemyFireExposure:shown())
	end)

	it("uses an auxiliary curse's assigned weapon-set passives for a different-set main skill", function()
		build.skillsTab:PasteSocketGroup("Spark 20/0  1")
		build.skillsTab:PasteSocketGroup("Elemental Weakness 20/0  1")
		local sparkGroup = build.skillsTab.socketGroupList[1]
		local curseGroup = build.skillsTab.socketGroupList[2]
		assignWeaponSet(sparkGroup, 1)
		assignWeaponSet(curseGroup, 2)
		build.mainSocketGroup = 1
		runCallback("OnFrame")
		local baseDamage = build.calcsTab.mainOutput.AverageDamage

		local curseMagnitudeNode = build.spec.nodes[37991]
		assert.are.equals("Curse Effect", curseMagnitudeNode.dn)
		curseMagnitudeNode.alloc = true
		curseMagnitudeNode.allocMode = 2
		build.spec.allocNodes[curseMagnitudeNode.id] = curseMagnitudeNode
		recalculate()

		assert.True(build.calcsTab.mainOutput.AverageDamage > baseDamage)
		assert.are.equals(1, build.calcsTab.mainEnv.weaponSet)
		assert.are.equals(2, build.calcsTab.mainEnv.weaponSetEnvs[2].weaponSet)
	end)

	it("uses the Items-tab context for a Both auxiliary skill", function()
		build.skillsTab:PasteSocketGroup("Spark 20/0  1")
		build.skillsTab:PasteSocketGroup("Elemental Weakness 20/0  1")
		local sparkGroup = build.skillsTab.socketGroupList[1]
		local curseGroup = build.skillsTab.socketGroupList[2]
		assignWeaponSet(sparkGroup, 2)
		assignWeaponSet(curseGroup)
		build.itemsTab.activeItemSet.weaponSet = 1
		build.mainSocketGroup = 1
		recalculate()
		local baseDamage = build.calcsTab.mainOutput.AverageDamage

		local curseMagnitudeNode = build.spec.nodes[37991]
		curseMagnitudeNode.alloc = true
		curseMagnitudeNode.allocMode = 1
		build.spec.allocNodes[curseMagnitudeNode.id] = curseMagnitudeNode
		recalculate()

		assert.are.equals(2, build.calcsTab.mainEnv.weaponSet)
		assert.are.equals(1, curseGroup.usingSkillSet)
		assert.True(build.calcsTab.mainOutput.AverageDamage > baseDamage)
	end)

	it("only reserves resources for skills assigned to the main weapon set", function()
		build.configTab.input.customMods = "+100 to Spirit"
		build.configTab:BuildModList()
		build.skillsTab:PasteSocketGroup("Spark 20/0  1")
		build.skillsTab:PasteSocketGroup("War Banner 20/0  1")
		local sparkGroup = build.skillsTab.socketGroupList[1]
		local bannerGroup = build.skillsTab.socketGroupList[2]
		assignWeaponSet(sparkGroup, 1)
		assignWeaponSet(bannerGroup, 2)
		build.mainSocketGroup = 1
		recalculate()

		assert.are.equals(1, build.calcsTab.mainEnv.weaponSet)
		assert.are.equals(0, build.calcsTab.mainOutput.SpiritReserved)

		build.mainSocketGroup = 2
		recalculate()
		assert.are.equals(2, build.calcsTab.mainEnv.weaponSet)
		assert.True(build.calcsTab.mainOutput.SpiritReserved > 0)
	end)

	it("resolves Both reservations against the Items-tab weapon set", function()
		build.configTab.input.customMods = "+100 to Spirit"
		build.configTab:BuildModList()
		build.skillsTab:PasteSocketGroup("Spark 20/0  1")
		build.skillsTab:PasteSocketGroup("War Banner 20/0  1")
		local sparkGroup = build.skillsTab.socketGroupList[1]
		local bannerGroup = build.skillsTab.socketGroupList[2]
		assignWeaponSet(sparkGroup, 2)
		assignWeaponSet(bannerGroup)
		build.itemsTab.activeItemSet.weaponSet = 1
		build.mainSocketGroup = 1
		recalculate()

		assert.are.equals(2, build.calcsTab.mainEnv.weaponSet)
		assert.are.equals(1, bannerGroup.usingSkillSet)
		assert.are.equals(0, build.calcsTab.mainOutput.SpiritReserved)

		build.itemsTab.activeItemSet.weaponSet = 2
		recalculate()
		assert.True(build.calcsTab.mainOutput.SpiritReserved > 0)
	end)

	it("bounds environment setup work for cross-set Full DPS", function()
		build.skillsTab:PasteSocketGroup("Spark 20/0  1")
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		local sparkGroup = build.skillsTab.socketGroupList[1]
		local fireballGroup = build.skillsTab.socketGroupList[2]
		assignWeaponSet(sparkGroup, 1)
		assignWeaponSet(fireballGroup, 2)
		sparkGroup.includeInFullDPS = true
		fireballGroup.includeInFullDPS = true
		build.mainSocketGroup = 1
		recalculate()

		local calcs = build.calcsTab.calcs
		local initEnv = calcs.initEnv
		local totalContextCount = 0
		calcs.initEnv = function(buildArg, mode, override, specEnv)
			totalContextCount = totalContextCount + 1
			return initEnv(buildArg, mode, override, specEnv)
		end
		local ok, result = pcall(calcs.calcFullDPS, build, "CALCULATOR", { }, { })
		calcs.initEnv = initEnv
		assert.is_true(ok, result)
		assert.True(result.combinedDPS > 0)
		assert.is_true(totalContextCount <= 4)
	end)

	it("evaluates Both Full DPS groups in the Items-tab weapon set", function()
		build.skillsTab:PasteSocketGroup("Spark 20/0  1")
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		local sparkGroup = build.skillsTab.socketGroupList[1]
		local fireballGroup = build.skillsTab.socketGroupList[2]
		assignWeaponSet(sparkGroup, 2)
		assignWeaponSet(fireballGroup)
		fireballGroup.includeInFullDPS = true
		build.itemsTab.activeItemSet.weaponSet = 1
		build.mainSocketGroup = 1
		recalculate()

		local calcs = build.calcsTab.calcs
		local perform = calcs.perform
		local evaluatedSet
		calcs.perform = function(env, ...)
			if env.player.mainSkill and env.player.mainSkill.socketGroup == fireballGroup then
				evaluatedSet = env.weaponSet
			end
			return perform(env, ...)
		end
		local ok, err = pcall(calcs.calcFullDPS, build, "CALCULATOR", { }, { })
		calcs.perform = perform
		assert.is_true(ok, err)
		assert.are.equals(1, evaluatedSet)
	end)

	it("keeps auxiliary skills in their source context for cross-set Full DPS", function()
		build.skillsTab:PasteSocketGroup("Spark 20/0  1")
		build.skillsTab:PasteSocketGroup("Elemental Weakness 20/0  1")
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		local sparkGroup = build.skillsTab.socketGroupList[1]
		local curseGroup = build.skillsTab.socketGroupList[2]
		local fireballGroup = build.skillsTab.socketGroupList[3]
		assignWeaponSet(sparkGroup, 1)
		assignWeaponSet(curseGroup, 1)
		assignWeaponSet(fireballGroup, 2)
		fireballGroup.includeInFullDPS = true
		build.mainSocketGroup = 1
		recalculate()
		local baseFullDPS = build.calcsTab.mainOutput.FullDPS

		local curseMagnitudeNode = build.spec.nodes[37991]
		curseMagnitudeNode.alloc = true
		curseMagnitudeNode.allocMode = 1
		build.spec.allocNodes[curseMagnitudeNode.id] = curseMagnitudeNode
		recalculate()

		assert.True(build.calcsTab.mainOutput.FullDPS > baseFullDPS)
	end)

	it("uses the main skill's weapon set for non-skill sidebar values", function()
		build.skillsTab:PasteSocketGroup("Spark 20/0  1")
		local group = build.skillsTab.socketGroupList[1]
		assignWeaponSet(group, 1)
		build.itemsTab.activeItemSet.weaponSet = 1
		runCallback("OnFrame")
		local set1Strength = build.calcsTab.mainOutput.Str

		local strengthNode = build.spec.nodes[61472]
		assert.are.equals("Strength", strengthNode.dn)
		strengthNode.alloc = true
		strengthNode.allocMode = 2
		build.spec.allocNodes[strengthNode.id] = strengthNode
		assignWeaponSet(group, 2)
		recalculate()

		assert.are.equals(2, build.calcsTab.mainEnv.weaponSet)
		assert.are.equals(set1Strength + 8, build.calcsTab.mainOutput.Str)
		assert.are.equals(1, build.itemsTab.activeItemSet.weaponSet)
		assert.are.equals("^7Main Skill: Set 2", build.controls.mainSkillLabel:GetProperty("label"))
		assert.are.equals("Socket Group: Set 2", build.calcsTab.socketGroupRow.label)
		assert.is_true(build.compareTab:ImportBuild(build:SaveDB("test"), "Set 2 comparison"))
		local comparison = build.compareTab:GetActiveCompare()
		assert.are.equals(2, comparison.calcsTab.mainEnv.weaponSet)
		assert.are.equals("Socket Group: Set 2", comparison.calcsTab.socketGroupRow.label)

		assignWeaponSet(group)
		build.itemsTab.activeItemSet.weaponSet = 1
		recalculate()
		assert.are.equals(set1Strength, build.calcsTab.mainOutput.Str)
		build.itemsTab.activeItemSet.weaponSet = 2
		recalculate()
		assert.are.equals(set1Strength + 8, build.calcsTab.mainOutput.Str)
		assert.is_true(group.set1)
		assert.is_true(group.set2)
	end)

	it("disables unusable weapon sets and selects the only valid set", function()
		local quarterstaff = new("Item"):Item("New Item\nRazor Quarterstaff")
		build.itemsTab:AddItem(quarterstaff, true)
		build.itemsTab.slots["Weapon 1"]:SetSelItemId(quarterstaff.id)
		local bow = new("Item"):Item("New Item\nCrude Bow")
		build.itemsTab:AddItem(bow, true)
		build.itemsTab.slots["Weapon 1 Swap"]:SetSelItemId(bow.id)
		build.skillsTab:PasteSocketGroup("Falling Thunder 20/0  1")
		local group = build.skillsTab.socketGroupList[1]
		assignWeaponSet(group)
		recalculate()

		assert.is_true(group.set1)
		assert.is_true(group.set2)
		assert.is_nil(build.calcsTab.mainEnv.weaponSetEnvs)
		assert.is_true(build.skillsTab:ReconcileSocketGroupWeaponSets(build.calcsTab.mainEnv, group))
		assert.is_false(group.set2)
		assert.is_true(build.skillsTab:IsSocketGroupWeaponSetValid(group, 1))
		assert.is_false(build.skillsTab:IsSocketGroupWeaponSetValid(group, 2))
		build.skillsTab:SetDisplayGroup(group)
		assert.is_true(group.set1)
		assert.is_false(group.set2)
		assert.is_false(build.skillsTab.controls.set2Enabled:IsEnabled())
	end)

	it("reconciles weapon-set assignments after equipment changes", function()
		local quarterstaff = new("Item"):Item("New Item\nRazor Quarterstaff")
		build.itemsTab:AddItem(quarterstaff, true)
		local bow = new("Item"):Item("New Item\nCrude Bow")
		build.itemsTab:AddItem(bow, true)
		build.itemsTab.slots["Weapon 1"]:SetSelItemId(quarterstaff.id)
		build.itemsTab.slots["Weapon 1 Swap"]:SetSelItemId(bow.id)
		build.skillsTab:PasteSocketGroup("Falling Thunder 20/0  1")
		local group = build.skillsTab.socketGroupList[1]
		assignWeaponSet(group)
		build.mainSocketGroup = 1
		recalculate()
		assert.is_true(group.set1)
		assert.is_true(group.set2)
		assert.is_true(build.skillsTab:ReconcileSocketGroupWeaponSets(build.calcsTab.mainEnv, group))
		assert.is_true(group.set1)
		assert.is_false(group.set2)
		assert.are.equals(1, build.calcsTab.mainEnv.weaponSet)

		build.itemsTab.slots["Weapon 1"]:SetSelItemId(bow.id)
		build.itemsTab.slots["Weapon 1 Swap"]:SetSelItemId(quarterstaff.id)
		recalculate()
		assert.is_false(group.set1)
		assert.is_true(group.set2)
		assert.are.equals(2, build.calcsTab.mainEnv.weaponSet)

		build.itemsTab.slots["Weapon 1 Swap"]:SetSelItemId(bow.id)
		recalculate()
		assert.is_true(group.set1)
		assert.is_true(group.set2)
	end)

	it("uses the fixed set immediately for a newly generated swapped-weapon skill", function()
		local item = new("Item"):Item("New Item\nRazor Quarterstaff\nGrants Skill: Level 1 Fireball\n+2 to Level of all Spell Skills")
		build.itemsTab:AddItem(item, true)
		build.itemsTab.slots["Weapon 1 Swap"]:SetSelItemId(item.id)
		build.itemsTab.activeItemSet.weaponSet = 1
		recalculate()

		local grantedGroup = build.skillsTab.socketGroupList[1]
		assert.is_not_nil(grantedGroup)
		assert.are.equals(item, grantedGroup.sourceItem)
		assert.is_false(grantedGroup.set1)
		assert.is_true(grantedGroup.set2)
		assert.are.equals(2, build.calcsTab.mainEnv.weaponSet)
		assert.are.equals(3, grantedGroup.displaySkillList[1].activeEffect.level)
	end)

	it("grants the equipment skills for each weapon pair exactly once", function()
		for _, case in ipairs({
			{ "Shortsword", false, "Melee1HSwordPlayer" },
			{ "Shortsword", "Shortsword", "MeleeSwordSwordPlayer", "ParrySwordPlayer" },
			{ "Shortsword", "Soaring Targe", "MeleeSwordShieldPlayer", "ParryPlayer" },
			{ "Wooden Club", "Blazon Crest Shield", "Melee1HMacePlayer", "ShieldBlockPlayer" },
			{ "Parrying Dagger", false, "MeleeDaggerPlayer" },
			{ "Montante", false, "Melee2HSwordPlayer" },
			{ "Basket Trap", false, "ShrapnelTrapThrowPlayer" },
		}) do
			for hand = 1, 2 do
				local slot = build.itemsTab.slots["Weapon " .. hand]
				if case[hand] then
					local base = data.getItemBase(case[hand])
					local item = new("Item"):Item("Rarity: Normal\n" .. base.name .. "\nImplicits: " .. #base.implicitLines .. "\n" .. (base.implicit or ""))
					build.itemsTab:AddItem(item, true)
					slot:SetSelItemId(item.id)
				else
					slot:SetSelItemId(0)
				end
			end
			recalculate()
			local actual = { }
			for _, group in ipairs(build.skillsTab.socketGroupList) do
				table.insert(actual, group.gemList[1].skillId)
			end
			assert.are.same({ case[3], case[4] }, actual, case[1])
		end
	end)

	it("respects disabled equipment grants without suppressing the weapon attack", function()
		local sword = new("Item"):Item("Rarity: Normal\nShortsword")
		for _, case in ipairs({
			{ "Shortsword", "Parry", "MeleeSwordSwordPlayer", "ParrySwordPlayer" },
			{ "Soaring Targe", "Parry", "MeleeSwordShieldPlayer", "ParryPlayer" },
			{ "Soaring Targe", "Raise Shield", "MeleeSwordShieldPlayer", "ShieldBlockPlayer" },
			{ "Balanced Longsword", "Parry", "Melee2HSwordPlayer", "ParrySwordTwoHandPlayer", true },
			{ "Hardwood Spear", "Spear Throw", "MeleeSpearPlayer", "SpearThrowPlayer", true },
		}) do
			local item = new("Item"):Item("Rarity: Normal\n" .. case[1] .. "\nImplicits: 1\nGrants Skill: " .. case[2])
			for _, disabled in ipairs({ false, true, false }) do
				item.implicitModLines[1].disabled = disabled
				local mainSkills, offSkills = itemLib.getDefaultSkills(case[5] and item or sword, not case[5] and item or nil)
				local grant = mainSkills[2] or offSkills[1]
				assert.are.equals(case[3], mainSkills[1].grantedEffectId, case[1])
				assert.are.equals(not disabled and case[4] or nil, grant and grant.grantedEffectId, case[1])
			end
		end
	end)

	it("migrates item-sourced Parry groups from builds saved before weapon variants", function()
		for _, case in ipairs({
			{ "Soaring Targe", "Weapon 2", "ParryPlayer" },
			{ "Parrying Dagger", "Weapon 2", "ParryDaggerPlayer" },
			{ "Balanced Longsword", "Weapon 1", "ParrySwordTwoHandPlayer" },
			{ "Shortsword", "Weapon 2", "ParrySwordPlayer", dualWield = true },
			{ "Soaring Targe", "Weapon 2", "ParryPlayer", custom = true },
		}) do
			newBuild()
			local grant = case.custom and "Implicits: 0\nGrants Skill: Level 5 Parry" or "Implicits: 1\nGrants Skill: Parry"
			local item = new("Item"):Item("Rarity: Normal\n" .. case[1] .. "\n" .. grant)
			build.itemsTab:AddItem(item, true)
			build.itemsTab.slots[case[2]]:SetSelItemId(item.id)
			if case.dualWield then
				-- Older builds already had the pair's default Parry alongside the item grant.
				local main = new("Item"):Item("Rarity: Normal\nShortsword")
				build.itemsTab:AddItem(main, true)
				build.itemsTab.slots["Weapon 1"]:SetSelItemId(main.id)
				recalculate()
			end
			-- The old name lookup picked the two-handed skill for every Parry grant.
			local group = { source = item.modSource, slot = case[2], label = "Saved Parry", enabled = true, gemList = {
				{ skillId = "ParrySwordTwoHandPlayer", nameSpec = "Parry", level = case.custom and 5 or 1, enabled = true },
				{ nameSpec = "Minion Pact I", level = 1, quality = 0, enabled = true },
			} }
			table.insert(build.skillsTab.socketGroupList, group)
			build.skillsTab:ProcessSocketGroup(group)
			loadBuildFromXML(build:SaveDB("test"))
			group = findGrantedGroup("label", "Saved Parry")
			assert.is_not_nil(group, case[1])
			assert.are.equals(case.custom and item.modSource or "Default Attack", group.source)
			assert.are.equals(case.dualWield and "Weapon 1" or case[2], group.slot)
			local count = 0
			for _, other in ipairs(build.skillsTab.socketGroupList) do
				if other.gemList[1].nameSpec == "Parry" then count = count + 1 end
			end
			assert.are.equals(1, count)
			assert.are.equals(case[3], group.gemList[1].skillId)
			assert.are.equals("Minion Pact I", group.gemList[2].nameSpec)
		end
	end)

	it("keeps both implicit skills on a custom shield regardless of line order", function()
		for _, first in ipairs({ "Parry", "Raise Shield" }) do
			newBuild()
			local second = first == "Parry" and "Raise Shield" or "Parry"
			local item = new("Item"):Item("Rarity: Rare\nCustom\nSoaring Targe\nImplicits: 2\nGrants Skill: " .. first .. "\nGrants Skill: " .. second)
			build.itemsTab:AddItem(item, true)
			build.itemsTab.slots["Weapon 2"]:SetSelItemId(item.id)
			recalculate()
			local skills = { }
			for _, group in ipairs(build.skillsTab.socketGroupList) do
				table.insert(skills, group.gemList[1].skillId)
			end
			table.sort(skills)
			assert.are.same({ "ParryPlayer", "ShieldBlockPlayer" }, skills)
		end
	end)

	it("keeps distinct implicit and explicit skills on the same shield", function()
		local item = new("Item"):Item("Rarity: Rare\nCustom\nSoaring Targe\nImplicits: 1\nGrants Skill: Parry\nGrants Skill: Raise Shield")
		build.itemsTab:AddItem(item, true)
		build.itemsTab.slots["Weapon 2"]:SetSelItemId(item.id)
		recalculate()
		assert.are.equals(2, #build.skillsTab.socketGroupList)
		assert.are.equals("ParryPlayer", findGrantedGroup("source", "Default Attack").gemList[1].skillId)
		assert.are.equals("ShieldBlockPlayer", findGrantedGroup("sourceItem", item).gemList[1].skillId)
	end)

	it("keeps custom grants outside equipment implicits", function()
		local ring = new("Item"):Item("Rarity: Rare\nCustom\nIron Ring\nImplicits: 0\nGrants Skill: Raise Shield")
		build.itemsTab:AddItem(ring, true)
		build.itemsTab.slots["Ring 1"]:SetSelItemId(ring.id)
		recalculate()
		local group = findGrantedGroup("sourceItem", ring)
		assert.is_not_nil(group)
		assert.are.equals("ShieldBlockPlayer", group.gemList[1].skillId)
	end)

	it("starts a granted army at its free count and keeps an explicit count of one", function()
		local item = new("Item"):Item("Rarity: Normal\nRattling Sceptre\nImplicits: 1\nGrants Skill: Level 10 Skeletal Warrior Minion")
		build.itemsTab:AddItem(item, true)
		local slot = build.itemsTab.slots["Weapon 1"]
		slot:SetSelItemId(item.id)
		recalculate()
		local group = findGrantedGroup("sourceItem", item)
		assert.are.equals(2, group.groupCount)
		assert.are.equals(0, build.calcsTab.mainOutput.SpiritReserved)

		group.groupCount = 1
		slot:SetSelItemId(0)
		recalculate()
		slot:SetSelItemId(item.id)
		recalculate()
		assert.are.equals(1, findGrantedGroup("sourceItem", item).groupCount)
	end)

	it("uses a custom equipment grant once without adding the base fallback", function()
		for _, case in ipairs({
			{ "Soaring Targe", "Raise Shield", "ShieldBlockPlayer", 1 },
			{ "Soaring Targe", "Level 5 Parry", "ParryPlayer", 5 },
			{ "Basket Trap", "Level 5 Shrapnel Trap", "ShrapnelTrapThrowPlayer", 5 },
		}) do
			newBuild()
			local item = new("Item"):Item("Rarity: Rare\nCustom\n" .. case[1] .. "\nImplicits: 0\nGrants Skill: " .. case[2])
			build.itemsTab:AddItem(item, true)
			build.itemsTab.slots[item.type == "Targe" and "Weapon 2" or "Weapon 1"]:SetSelItemId(item.id)
			recalculate()
			assert.are.equals(1, #build.skillsTab.socketGroupList, case[2])
			local group = build.skillsTab.socketGroupList[1]
			assert.are.equals(case[3], group.gemList[1].skillId)
			assert.are.equals(case[4], group.gemList[1].sourceLevel)
			assert.are.equals(item, group.sourceItem)
		end
	end)

	it("keeps a legacy targe's saved Raise Shield and supports when it becomes a default attack", function()
		local item = new("Item"):Item("Rarity: Normal\nSoaring Targe\nImplicits: 1\nGrants Skill: Raise Shield")
		build.itemsTab:AddItem(item, true)
		build.itemsTab.slots["Weapon 2"]:SetSelItemId(item.id)
		recalculate()
		local group = findGrantedGroup("slot", "Weapon 2")
		group.source = item.modSource
		group.label = "Saved shield"
		table.insert(group.gemList, { nameSpec = "Minion Pact I", level = 1, quality = 0, enabled = true })
		build.skillsTab:ProcessSocketGroup(group)
		loadBuildFromXML(build:SaveDB("test"))
		group = findGrantedGroup("slot", "Weapon 2")
		assert.are.equals("Default Attack", group.source)
		assert.are.equals("Saved shield", group.label)
		assert.are.equals("ShieldBlockPlayer", group.gemList[1].skillId)
		assert.are.equals("Minion Pact I", group.gemList[2].nameSpec)
	end)

	it("keeps both sets' default attacks and treats a quiver as unarmed", function()
		local bow = new("Item"):Item("New Item\nCrude Bow")
		local quiver = new("Item"):Item("New Item\nBroadhead Quiver")
		local quarterstaff = new("Item"):Item("New Item\nRazor Quarterstaff")
		build.itemsTab:AddItem(bow, true)
		build.itemsTab:AddItem(quiver, true)
		build.itemsTab:AddItem(quarterstaff, true)
		build.itemsTab.slots["Weapon 1"]:SetSelItemId(bow.id)
		build.itemsTab.slots["Weapon 2"]:SetSelItemId(quiver.id)
		build.itemsTab.slots["Weapon 1 Swap"]:SetSelItemId(quarterstaff.id)
		recalculate()

		local defaultAttack = findGrantedGroup("slot", "Weapon 1")
		local mainGroup = build.skillsTab.socketGroupList[build.mainSocketGroup]
		assert.are.equals("Bow Shot", defaultAttack.gemList[1].nameSpec)
		assert.is_true(defaultAttack.set1)
		assert.is_false(defaultAttack.set2)
		assert.is_true(build.skillsTab:IsSocketGroupWeaponSetLocked(defaultAttack))
		table.insert(defaultAttack.gemList, {
			nameSpec = "Minion Pact I",
			level = 1,
			quality = 0,
			enabled = true,
			enableGlobal1 = true,
			count = 1,
		})
		build.skillsTab:ProcessSocketGroup(defaultAttack)

		build.itemsTab.activeItemSet.weaponSet = 2
		recalculate()
		assert.are.equals(defaultAttack, findGrantedGroup("slot", "Weapon 1"))
		assert.are.equals(mainGroup, build.skillsTab.socketGroupList[build.mainSocketGroup])
		assert.are.equals("Quarterstaff Strike", findGrantedGroup("slot", "Weapon 1 Swap").gemList[1].nameSpec)

		build.itemsTab.slots["Weapon 1"]:SetSelItemId(0)
		recalculate()
		assert.is_nil(findGrantedGroup("slot", "Weapon 1"))

		build.itemsTab.activeItemSet.weaponSet = 1
		build.itemsTab.slots["Weapon 1"]:SetSelItemId(bow.id)
		recalculate()
		local restoredAttack = findGrantedGroup("slot", "Weapon 1")
		assert.are.equals("Bow Shot", restoredAttack.gemList[1].nameSpec)
		assert.are.equals("Minion Pact I", restoredAttack.gemList[2].nameSpec)
	end)

	it("supports a third weapon set from Gain an additional Weapon Set", function()
		local bow = new("Item"):Item("New Item\nCrude Bow")
		local quarterstaff = new("Item"):Item("New Item\nRazor Quarterstaff\nGrants Skill: Level 15 Malice")
		build.itemsTab:AddItem(bow, true)
		build.itemsTab:AddItem(quarterstaff, true)
		build.itemsTab.slots["Weapon 1"]:SetSelItemId(bow.id)
		build.itemsTab.slots["Weapon 1 Set 3"]:SetSelItemId(quarterstaff.id)
		build.skillsTab:PasteSocketGroup("Falling Thunder 20/0  1")
		local group = build.skillsTab.socketGroupList[1]
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		local function findGemGroup(name)
			for _, socketGroup in ipairs(build.skillsTab.socketGroupList) do
				if socketGroup.gemList[1] and socketGroup.gemList[1].nameSpec == name then
					return socketGroup
				end
			end
		end
		recalculate()
		assert.are.equals(2, build.itemsTab:GetWeaponSetCount())
		assert.is_nil(findGrantedGroup("slot", "Weapon 1 Set 3"))
		assert.is_nil(findGemGroup("Malice"))

		build.configTab.input.customMods = "Gain an additional Weapon Set"
		build.configTab:BuildModList()
		recalculate()
		assert.are.equals(3, build.itemsTab:GetWeaponSetCount())
		assert.is_not_nil(findGemGroup("Quarterstaff Strike"))
		assert.are.equals("Set 3", build.skillsTab:GetSocketGroupWeaponSetLabel(findGemGroup("Malice")))

		-- Only set 3 has a quarterstaff
		build.skillsTab:ReconcileSocketGroupWeaponSets(build.calcsTab.mainEnv, group)
		assert.is_false(group.set1)
		assert.is_false(group.set2)
		assert.is_true(group.set3)
		build.mainSocketGroup = isValueInArray(build.skillsTab.socketGroupList, group)
		recalculate()
		assert.are.equals(3, build.calcsTab.mainEnv.weaponSet)
		assert.are.equals("Set 3", build.skillsTab:GetSocketGroupWeaponSetLabel(group))
		build.itemsTab:AddItemTooltip(new("Tooltip"):Tooltip(), quarterstaff, build.itemsTab.slots["Weapon 1 Set 3"])

		-- Full DPS with set 1 active pulls in skills from both other sets
		local club = new("Item"):Item("New Item\nWooden Club")
		build.itemsTab:AddItem(club, true)
		build.itemsTab.slots["Weapon 1 Swap"]:SetSelItemId(club.id)
		build.skillsTab:PasteSocketGroup("Boneshatter 20/0  1")
		local boneshatter = findGemGroup("Boneshatter")
		recalculate()
		build.skillsTab:ReconcileSocketGroupWeaponSets(build.calcsTab.mainEnv, boneshatter)
		assert.are.equals("Set 2", build.skillsTab:GetSocketGroupWeaponSetLabel(boneshatter))
		group.includeInFullDPS, boneshatter.includeInFullDPS = true, true
		build.mainSocketGroup = isValueInArray(build.skillsTab.socketGroupList, findGemGroup("Bow Shot"))
		recalculate()
		local env = build.calcsTab.mainEnv
		assert.are.equals(1, env.weaponSet)
		assert.is_not_nil(env.weaponSetEnvs[2])
		assert.is_not_nil(env.weaponSetEnvs[3])
		local fullDPSSkills = { }
		for _, skill in ipairs(build.calcsTab.mainOutput.SkillDPS) do
			fullDPSSkills[skill.name] = true
		end
		assert.is_true(fullDPSSkills["Boneshatter"])
		assert.is_true(fullDPSSkills["Falling Thunder"])

		-- Loading with set 1 active must not widen groups restricted to set 3
		local fireball = findGemGroup("Fireball")
		fireball.set1, fireball.set2 = false, false
		build.itemsTab.activeItemSet.weaponSet = 1
		loadBuildFromXML(build:SaveDB("test"))
		fireball = findGemGroup("Fireball")
		assert.is_false(fireball.set1)
		assert.is_true(fireball.set3)

		build.itemsTab.activeItemSet.weaponSet = 3
		loadBuildFromXML(build:SaveDB("test"))
		assert.are.equals(3, build.itemsTab.activeItemSet.weaponSet)
		assert.are.equals(quarterstaff.id, build.itemsTab.activeItemSet["Weapon 1 Set 3"].selItemId)

		build.skillsTab:SetDisplayGroup(nil)
		assert.is_false(build.skillsTab.controls.groupCountLabel:IsShown())
	end)

	it("matches pasted Parry to the grant on the selected weapon set", function()
		local function equip(name, slot)
			local item = new("Item"):Item("New Item\n" .. name)
			build.itemsTab:AddItem(item, true)
			build.itemsTab.slots[slot]:SetSelItemId(item.id)
		end
		equip("Glass Shank", "Weapon 1")
		equip("Parrying Dagger", "Weapon 2")
		equip("Balanced Longsword", "Weapon 1 Swap")
		recalculate()
		build.skillsTab:PasteSocketGroup("Weapon Set: Set 2\nParry 1/0  1\nMinion Pact I 1/0  1")
		recalculate()
		local group = build.skillsTab.displayGroup
		assert.are.equals("ParrySwordTwoHandPlayer", group.gemList[1].skillId)
		assert.are.equals("Weapon 1 Swap", group.slot)
		assert.are.equals("Minion Pact I", group.gemList[2].nameSpec)
		assert.are.equals(4, #build.skillsTab.socketGroupList)
	end)

	it("merges default attacks into the user group without losing settings or other active gems", function()
		local bow = new("Item"):Item("New Item\nCrude Bow")
		build.itemsTab:AddItem(bow, true)
		build.itemsTab.slots["Weapon 1"]:SetSelItemId(bow.id)
		recalculate()
		local generated = findGrantedGroup("source", "Default Attack")
		table.insert(generated.gemList, { nameSpec = "Spark", level = 1, quality = 0, enabled = true })
		build.skillsTab:ProcessSocketGroup(generated)
		build.skillsTab:PasteSocketGroup("Label: My attack\nskillId:MeleeBowPlayer Bow Shot 20/0  1\nMinion Pact I 1/0  1\nFireball 1/0  1")
		local defaultAttack = build.skillsTab.displayGroup
		defaultAttack.enabled = false
		defaultAttack.includeInFullDPS = true
		defaultAttack.groupCount = 3
		build.calcsTab.input.skill_number = #build.skillsTab.socketGroupList
		recalculate()

		assert.are.equals(1, #build.skillsTab.socketGroupList)
		assert.are.equals(defaultAttack, build.skillsTab.socketGroupList[build.mainSocketGroup])
		assert.are.equals(defaultAttack, build.skillsTab.socketGroupList[build.calcsTab.input.skill_number])
		assert.are.equals(defaultAttack, build.skillsTab.displayGroup)
		assert.are.equals("My attack", defaultAttack.label)
		assert.is_false(defaultAttack.enabled)
		assert.is_true(defaultAttack.includeInFullDPS)
		assert.are.equals(3, defaultAttack.groupCount)
		assert.are.equals(4, #defaultAttack.gemList)
		assert.are.equals("Minion Pact I", defaultAttack.gemList[2].nameSpec)
		assert.are.equals("Fireball", defaultAttack.gemList[3].nameSpec)
		assert.are.equals("Spark", defaultAttack.gemList[4].nameSpec)
		recalculate()
		assert.are.equals(4, #defaultAttack.gemList)
	end)

	it("defers alternate-set default attacks until inspected or included in Full DPS", function()
		build.characterLevel = 90
		local bow = new("Item"):Item("New Item\nCrude Bow")
		local quarterstaff = new("Item"):Item("New Item\nWrapped Quarterstaff")
		build.itemsTab:AddItem(bow, true)
		build.itemsTab:AddItem(quarterstaff, true)
		build.itemsTab.slots["Weapon 1"]:SetSelItemId(bow.id)
		build.itemsTab.slots["Weapon 1 Swap"]:SetSelItemId(quarterstaff.id)
		local calcs = build.calcsTab.calcs
		local initEnv = calcs.initEnv
		local otherSetCalls = 0
		calcs.initEnv = function(buildArg, mode, override, specEnv)
			if override and override.weaponSet == 2 then otherSetCalls = otherSetCalls + 1 end
			return initEnv(buildArg, mode, override, specEnv)
		end
		local ok, err = pcall(recalculate)
		calcs.initEnv = initEnv
		assert.is_true(ok, err)
		assert.are.equals(0, otherSetCalls)
		local env = build.calcsTab.mainEnv
		assert.is_nil(env.weaponSetEnvs)
		local staffGroup = findGrantedGroup("slot", "Weapon 1 Swap")
		assert.are.equals(0, #staffGroup.displaySkillList)
		build.skillsTab:AddSocketGroupTooltip(new("Tooltip"):Tooltip(), staffGroup)
		assert.are.equals("Quarterstaff Strike", staffGroup.displaySkillList[1].activeEffect.grantedEffect.name)
		local cachedDisplaySkills = staffGroup.displaySkillList
		build.skillsTab:SetDisplayGroup(staffGroup)
		assert.are.equals(cachedDisplaySkills, staffGroup.displaySkillList)

		build.characterLevel = 1
		recalculate()
		build.skillsTab:SetDisplayGroup(staffGroup)
		assert.are.equals(1, staffGroup.displaySkillList[1].activeEffect.level)
		staffGroup.includeInFullDPS = true
		recalculate()
		assert.is_not_nil(build.calcsTab.mainEnv.weaponSetEnvs[2])
	end)

	it("migrates legacy off-hand supports to the matching equipment skill on reload", function()
		for _, case in ipairs({
			{ "Soaring Targe", "ParryPlayer", "Weapon 2" },
			{ "Splintered Tower Shield", "ShieldBlockPlayer", "Weapon 2" },
			{ "Shortsword", "ParrySwordPlayer", "Weapon 1" },
		}) do
			newBuild()
			for hand, name in ipairs({ "Shortsword", case[1] }) do
				local item = new("Item"):Item("Rarity: Normal\n" .. name .. "\nImplicits: 1\n" .. data.getItemBase(name).implicit)
				build.itemsTab:AddItem(item, true)
				build.itemsTab.slots["Weapon " .. hand]:SetSelItemId(item.id)
			end
			recalculate()
			local xml = build:SaveDB("test"):gsub("<Skills.-</Skills>", [[
<Skills activeSkillSet="1">
	<SkillSet id="1">
		<Skill enabled="true" slot="Weapon 2">
			<Gem nameSpec="Minion Pact I" level="1" quality="0" enabled="true"/>
		</Skill>
	</SkillSet>
</Skills>]])
			loadBuildFromXML(xml)
			loadBuildFromXML(build:SaveDB("test"))
			local found = false
			for _, group in ipairs(build.skillsTab.socketGroupList) do
				if group.gemList[1].skillId == case[2] then
					assert.are.equals(case[3], group.slot)
					assert.are.equals(2, #group.gemList)
					assert.are.equals("Minion Pact I", group.gemList[2].nameSpec)
					found = true
				elseif group.source == "Default Attack" then
					assert.are.equals(1, #group.gemList)
				else
					assert.is_nil(group.slot)
				end
			end
			assert.is_true(found)
		end
	end)

	it("migrates legacy slot supports through an XML load/save/reload without changing their effect", function()
		local item = new("Item"):Item("New Item\nChain Mail\nGrants Skill: Level 1 Fireball")
		build.itemsTab:AddItem(item, true)
		build.itemsTab.slots["Body Armour"]:SetSelItemId(item.id)
		recalculate()
		local group = findGrantedGroup("sourceItem", item)
		selectActiveSkillById(group, group.gemList[1].skillId)
		local unsupportedDPS = build.calcsTab.mainOutput.TotalDPS
		local legacyXML = build:SaveDB("test"):gsub("<Skills.-</Skills>", [[
<Skills activeSkillSet="1">
	<SkillSet id="1">
		<Skill enabled="true" slot="Body Armour">
			<Gem gemId="Metadata/Items/Gems/SupportGemArcaneTempo" nameSpec="Arcane Tempo I" level="1" quality="0" enabled="true"/>
		</Skill>
	</SkillSet>
</Skills>]])
		loadBuildFromXML(legacyXML)
		group = findGrantedGroup("sourceItem", build.itemsTab.items[item.id])
		assert.are.equals(2, #group.gemList)
		assert.are.equals("Rapid Casting I", group.gemList[2].nameSpec)
		assert.is_true(group.set1)
		assert.is_true(group.set2)
		selectActiveSkillById(group, group.gemList[1].skillId)
		local supportedDPS = build.calcsTab.mainOutput.TotalDPS
		assert.True(supportedDPS > unsupportedDPS)
		assignWeaponSet(group, 2)
		loadBuildFromXML(build:SaveDB("test"))
		group = findGrantedGroup("sourceItem", build.itemsTab.items[item.id])
		assert.are.equals(2, #group.gemList)
		assert.are.equals("Rapid Casting I", group.gemList[2].nameSpec)
		assert.is_false(group.set1)
		assert.is_true(group.set2)
		assert.are.near(supportedDPS, build.calcsTab.mainOutput.TotalDPS, 0.001)
	end)

	it("preserves supports on item-granted skill groups when the item is re-equipped", function()
		local item = new("Item"):Item("New Item\nRazor Quarterstaff\nGrants Skill: Level 1 Fireball\n+2 to Level of all Spell Skills")
		build.itemsTab:AddItem(item, true)
		build.itemsTab.slots["Weapon 1"]:SetSelItemId(item.id)
		recalculate()

		local grantedGroup = findGrantedGroup("sourceItem", item)
		assert.is_not_nil(grantedGroup)
		assert.are.equals(3, grantedGroup.displaySkillList[1].activeEffect.level)
		build.skillsTab:SetDisplayGroup(grantedGroup)
		assert.are.equals("Fireball", grantedGroup.gemList[1].nameSpec)
		assert.are.equals("Fireball", build.skillsTab.gemSlots[1].nameSpec.buf)
		assert.is_false(build.skillsTab.gemSlots[1].nameSpec:IsEnabled())
		assert.is_false(build.skillsTab.controls.set1Enabled:IsEnabled())
		assert.is_false(build.skillsTab.controls.set2Enabled:IsEnabled())
		local sourceGem = grantedGroup.gemList[1]
		sourceGem.quality = 20
		sourceGem.enabled = false
		sourceGem.count = 2
		sourceGem.corrupted = true
		sourceGem.corruptLevel = 1
		sourceGem.enableGlobal1 = false
		sourceGem.enableGlobal2 = false
		table.insert(grantedGroup.gemList, {
			nameSpec = "Arcane Tempo I",
			level = 1,
			quality = 0,
			enabled = true,
			enableGlobal1 = true,
			count = 1,
		})
		build.skillsTab:ProcessSocketGroup(grantedGroup)
		recalculate()
		assert.are.equals(2, #grantedGroup.gemList)

		build.itemsTab.slots["Weapon 1"]:SetSelItemId(0)
		recalculate()
		for _, group in ipairs(build.skillsTab.socketGroupList) do
			assert.are_not.equals(grantedGroup, group)
		end
		local _, cachedState = next(build.skillsTab.skillSets[build.skillsTab.activeSkillSetId].removedSocketGroupList)
		assert.is_not_nil(cachedState)
		assert.is_nil(cachedState.sourceItem)
		assert.is_nil(cachedState.displaySkillList)
		assert.are.equals("Arcane Tempo I", cachedState.gemList[1].nameSpec)
		assert.is_nil(cachedState.gemList[1].displayEffect)
		build.itemsTab.slots["Weapon 1"]:SetSelItemId(item.id)
		recalculate()

		local restoredGroup = findGrantedGroup("sourceItem", item)
		local restoredSourceGem = restoredGroup.gemList[1]
		assert.are_not.equals(grantedGroup, restoredGroup)
		assert.are.equals(2, #restoredGroup.gemList)
		assert.are.equals("Arcane Tempo I", restoredGroup.gemList[2].nameSpec)
		assert.same({ 0, true, 1, false, 0, true, true }, {
			restoredSourceGem.quality,
			restoredSourceGem.enabled,
			restoredSourceGem.count,
			restoredSourceGem.corrupted,
			restoredSourceGem.corruptLevel,
			restoredSourceGem.enableGlobal1,
			restoredSourceGem.enableGlobal2,
		})
	end)

	it("applies skill level modifiers matching its skill types to an item-granted skill without a gem", function()
		local item = new("Item"):Item("New Item\nRazor Quarterstaff\nGrants Skill: Level 19 Elemental Discharge\n+3 to Level of all Spell Skills\n+1 to Level of all Cold Skills")
		build.itemsTab:AddItem(item, true)
		build.itemsTab.slots["Weapon 1"]:SetSelItemId(item.id)
		recalculate()

		local grantedGroup = findGrantedGroup("sourceItem", item)
		assert.is_not_nil(grantedGroup)
		local activeEffect = grantedGroup.displaySkillList[1].activeEffect
		assert.are.equals("TriggeredElementalDischargeOnConsumeIgnitePlayer", activeEffect.grantedEffect.id)
		assert.is_nil(activeEffect.gemData)
		-- Elemental Discharge is a Fire Spell, so only the Spell levels apply
		assert.are.equals(22, activeEffect.level)
	end)

	it("does not cache untouched generated skill groups", function()
		local item = new("Item"):Item("New Item\nRazor Quarterstaff\nGrants Skill: Level 1 Fireball")
		build.itemsTab:AddItem(item, true)
		build.itemsTab.slots["Weapon 1"]:SetSelItemId(item.id)
		recalculate()
		build.itemsTab.slots["Weapon 1"]:SetSelItemId(0)
		recalculate()

		assert.is_nil(next(build.skillsTab.skillSets[build.skillsTab.activeSkillSetId].removedSocketGroupList))
	end)

	it("preserves generated supports when the granted skill level changes", function()
		build.characterLevel = 90
		build.characterLevelAutoMode = false
		local item = new("Item"):Item("New Item\nRazor Quarterstaff\nGrants Skill: Level 1 Fireball\n+100 to Intelligence")
		build.itemsTab:AddItem(item, true)
		build.itemsTab.slots["Weapon 1"]:SetSelItemId(item.id)
		recalculate()

		local grantedGroup = findGrantedGroup("sourceItem", item)
		assert.are.equals(1, grantedGroup.gemList[1].sourceLevel)
		assert.are.equals(1, grantedGroup.gemList[1].level)
		table.insert(grantedGroup.gemList, {
			nameSpec = "Arcane Tempo I",
			level = 1,
			quality = 0,
			enabled = true,
			enableGlobal1 = true,
			count = 1,
		})
		build.skillsTab:ProcessSocketGroup(grantedGroup)
		item.grantedSkills[1].level = 2
		recalculate()

		assert.are.equals(grantedGroup, findGrantedGroup("sourceItem", item))
		assert.are.equals(2, grantedGroup.gemList[1].level)
		assert.are.equals("Arcane Tempo I", grantedGroup.gemList[2].nameSpec)
	end)

	it("updates the displayed level of a tree-granted skill when the character levels up", function()
		build.characterLevel = 1
		build.characterLevelAutoMode = false
		local node = build.spec.nodes[11641]
		node.alloc = true
		build.spec.allocNodes[node.id] = node
		recalculate()

		local grantedGroup = findGrantedGroup("sourceNode", node)
		build.skillsTab:SetDisplayGroup(grantedGroup)
		assert.are.equals("1", build.skillsTab.gemSlots[1].level.buf)

		build.characterLevel = 3
		recalculate()
		assert.are.equals(2, grantedGroup.gemList[1].level)
		build.skillsTab:UpdateGemSlots()
		assert.are.equals("2", build.skillsTab.gemSlots[1].level.buf)
	end)

	it("allows weapon-set selection for skills granted by non-weapon items", function()
		local item = new("Item"):Item("New Item\nChain Mail\nGrants Skill: Level 1 Fireball")
		build.itemsTab:AddItem(item, true)
		build.itemsTab.slots["Body Armour"]:SetSelItemId(item.id)
		recalculate()

		local grantedGroup = findGrantedGroup("sourceItem", item)
		assert.is_not_nil(grantedGroup)
		build.skillsTab:SetDisplayGroup(grantedGroup)
		assert.is_true(build.skillsTab.controls.set1Enabled:IsEnabled())
		assert.is_true(build.skillsTab.controls.set2Enabled:IsEnabled())

		build.skillsTab.controls.set2Enabled.state = false
		build.skillsTab.controls.set2Enabled.changeFunc(false)
		recalculate()

		assert.is_true(grantedGroup.set1)
		assert.is_false(grantedGroup.set2)
	end)

	it("preserves supports on tree-granted skill groups when the node is reallocated", function()
		local node = build.spec.nodes[11641]
		node.alloc = true
		build.spec.allocNodes[node.id] = node
		recalculate()

		local grantedGroup = findGrantedGroup("sourceNode", node)
		assert.is_not_nil(grantedGroup)
		table.insert(grantedGroup.gemList, {
			nameSpec = "Arcane Tempo I",
			level = 1,
			quality = 0,
			enabled = true,
			enableGlobal1 = true,
			count = 1,
		})
		build.skillsTab:ProcessSocketGroup(grantedGroup)
		recalculate()
		assert.are.equals(2, #grantedGroup.gemList)

		node.alloc = false
		build.spec.allocNodes[node.id] = nil
		recalculate()
		node.alloc = true
		build.spec.allocNodes[node.id] = node
		recalculate()

		local restoredGroup = findGrantedGroup("sourceNode", node)
		assert.are_not.equals(grantedGroup, restoredGroup)
		assert.are.equals(2, #restoredGroup.gemList)
	end)

	it("Test Subjugation exposure scales from player armour", function()
		build.configTab.input.customMods = "+30000 to Armour"
		build.configTab.input.bannerPlanted = true
		build.configTab:BuildModList()
		build.skillsTab:PasteSocketGroup("War Banner 20/0  1\nSubjugation 1/0  1")
		runCallback("OnFrame")

		assert.are.equals(30000, build.calcsTab.mainEnv.player.output.Armour)
		assert.are.equals(60, build.calcsTab.mainEnv.enemyDB:Sum("BASE", nil, "FireExposure"))
		assert.are.equals(20, build.calcsTab.mainEnv.enemyDB:Sum("BASE", nil, "FireResist"))
		assert.True(build.calcsTab.mainEnv.enemyDB:Flag(nil, "Condition:HasExposure"))
	end)

	it("Holyflame Link scales attack damage with the caster's Life and only protects linked minions", function()
		build.skillsTab:PasteSocketGroup("Skeletal Sniper 15/0  1")
		local helm = new("Item"):Item("Rarity: UNIQUE\nThe Hallowed Monarch\nLavish Crown\nGrants Skill: Level 20 Holyflame Link")
		build.itemsTab:AddItem(helm)
		build.itemsTab:EquipItemInSet(helm, build.itemsTab.activeItemSetId)
		build.partyTab.enableExportBuffs = true
		runCallback("OnFrame")

		local attack = { flags = ModFlag.Attack }
		local unlinked = build.calcsTab.mainEnv.minion.modDB
		local baseFire = unlinked:Sum("BASE", attack, "FireMin")
		local baseTaken = unlinked:More(nil, "DamageTaken")
		build.configTab.input.linkedToMinion = true
		build.configTab.input.customMods = "+1000 to maximum Life"
		build.configTab:BuildModList()
		build.buildFlag = true
		runCallback("OnFrame")

		local linked = build.calcsTab.mainEnv.minion.modDB
		local addedFire = linked:Sum("BASE", attack, "FireMin") - baseFire
		assert.is_true(addedFire > 0)
		assert.are.equals(0, linked:Sum("BASE", { flags = ModFlag.Spell }, "FireMin"))
		assert.is_true(linked:More(nil, "DamageTaken") < baseTaken)

		local link = build.partyTab:exportBuffs("Link")
		local stats = build.partyTab:exportBuffs("PlayerMods")
		build.configTab.input.customMods = nil
		build.configTab:BuildModList()
		build.buildFlag = true
		runCallback("OnFrame")
		assert.is_true(build.calcsTab.mainEnv.minion.modDB:Sum("BASE", attack, "FireMin") < baseFire + addedFire)

		newBuild()
		local party = build.partyTab
		party:ParseBuffs(party.actor.modDB, stats, "PartyMemberStats", party.actor.output)
		party:ParseBuffs(party.actor.Link, link, "Link", party.controls.simpleLinks)
		build.buildFlag = true
		runCallback("OnFrame")
		local player = build.calcsTab.mainEnv.player.modDB
		assert.are.equals(addedFire, player:Sum("BASE", attack, "FireMin"))
		assert.are.equals(1, player:More(nil, "DamageTaken"))
	end)

	describe("Banner auras", function()
		local attackCfg = { flags = ModFlag.Attack }

		local function setBannerPlanted(planted)
			build.configTab.input.bannerPlanted = planted
			build.configTab:BuildModList()
			build.buildFlag = true
			runCallback("OnFrame")
		end

		local function sumFromSkill(modDB, modType, cfg, modName, skillId)
			local total = 0
			for _, row in ipairs(modDB:Tabulate(modType, cfg, modName)) do
				if row.mod.source == "Skill:" .. skillId then
					total = total + row.value
				end
			end
			return total
		end

		it("War Banner grants attack damage, accuracy and attack speed only while planted", function()
			build.skillsTab:PasteSocketGroup("War Banner 20/0  1")
			setBannerPlanted(false)
			local playerDB = build.calcsTab.mainEnv.player.modDB
			assert.are.equals(0, sumFromSkill(playerDB, "MORE", attackCfg, "Damage", "WarBannerPlayer"))
			assert.are.equals(0, sumFromSkill(playerDB, "INC", attackCfg, "Speed", "WarBannerPlayer"))

			setBannerPlanted(true)
			playerDB = build.calcsTab.mainEnv.player.modDB
			assert.are.equals(25, sumFromSkill(playerDB, "MORE", attackCfg, "Damage", "WarBannerPlayer"))
			assert.are.equals(50, sumFromSkill(playerDB, "INC", attackCfg, "Accuracy", "WarBannerPlayer"))
			assert.are.equals(25, sumFromSkill(playerDB, "INC", attackCfg, "Speed", "WarBannerPlayer"))
			assert.are.equals(0, sumFromSkill(playerDB, "INC", { flags = ModFlag.Spell }, "Speed", "WarBannerPlayer"))
		end)

		it("War Banner reaches minions while planted", function()
			build.skillsTab:PasteSocketGroup("Companion: Lightless Abomination 20/0  1")
			build.skillsTab:PasteSocketGroup("War Banner 20/0  1")
			build.mainSocketGroup = 1
			setBannerPlanted(false)
			local minionDB = build.calcsTab.mainEnv.minion.modDB
			assert.are.equals(0, sumFromSkill(minionDB, "MORE", attackCfg, "Damage", "WarBannerPlayer"))

			setBannerPlanted(true)
			minionDB = build.calcsTab.mainEnv.minion.modDB
			assert.are.equals(25, sumFromSkill(minionDB, "MORE", attackCfg, "Damage", "WarBannerPlayer"))
			assert.are.equals(50, sumFromSkill(minionDB, "INC", attackCfg, "Accuracy", "WarBannerPlayer"))
			assert.are.equals(25, sumFromSkill(minionDB, "INC", attackCfg, "Speed", "WarBannerPlayer"))
		end)

		it("exports War Banner to party members only while planted, without a receiver condition", function()
			build.partyTab.enableExportBuffs = true
			build.skillsTab:PasteSocketGroup("War Banner 20/0  1")
			setBannerPlanted(false)
			assert.is_nil(build.partyTab.buffExports.Aura["War Banner"])

			setBannerPlanted(true)
			local exported = build.partyTab.buffExports.Aura["War Banner"]
			assert.is_not_nil(exported)
			local foundDamage = false
			for _, mod in ipairs(exported.modList) do
				for _, tag in ipairs(mod) do
					assert.are_not.equals("Condition", tag.type)
				end
				if mod.name == "Damage" and mod.type == "MORE" then
					foundDamage = true
				end
			end
			assert.True(foundDamage)
		end)

		it("Dread Banner grants ailment threshold and maximum elemental resistances while planted", function()
			build.skillsTab:PasteSocketGroup("Dread Banner 20/0  1")
			setBannerPlanted(false)
			local playerDB = build.calcsTab.mainEnv.player.modDB
			local missingFire = build.calcsTab.mainOutput.MissingFireResist
			local missingCold = build.calcsTab.mainOutput.MissingColdResist
			assert.are.equals(0, sumFromSkill(playerDB, "MORE", nil, "AilmentThreshold", "DreadBannerPlayer"))
			assert.are.equals(0, sumFromSkill(playerDB, "BASE", nil, "ElementalResistMax", "DreadBannerPlayer"))

			setBannerPlanted(true)
			playerDB = build.calcsTab.mainEnv.player.modDB
			assert.are.equals(60, sumFromSkill(playerDB, "MORE", nil, "AilmentThreshold", "DreadBannerPlayer"))
			assert.are.equals(4, sumFromSkill(playerDB, "BASE", nil, "ElementalResistMax", "DreadBannerPlayer"))
			assert.are.equals(missingFire + 4, build.calcsTab.mainOutput.MissingFireResist)
			assert.are.equals(missingCold + 4, build.calcsTab.mainOutput.MissingColdResist)
		end)
	end)

	describe("Combo stacking", function()
		local CHAKRA_MOD = "Skills deal 8% increased Damage per Combo consumed, up to 40%"

		local function equipQuarterstaff()
			build.itemsTab:CreateDisplayItemFromRaw([[
				New Item
				Razor Quarterstaff
				Quality: 0
			]])
			build.itemsTab:AddDisplayItem()
			runCallback("OnFrame")
		end

		local function applyComboConfig(stacks, customMods)
			build.configTab.input.multiplierCombo = stacks
			build.configTab.input.customMods = customMods or ""
			build.configTab:BuildModList()
			runCallback("OnFrame")
			build.calcsTab:BuildOutput()
			runCallback("OnFrame")
		end

		local function findSkillIndex(skillName)
			for index, skill in ipairs(build.calcsTab.mainEnv.player.activeSkillList) do
				if skill.activeEffect.grantedEffect.name == skillName then
					return index
				end
			end
			error("Skill not found: " .. skillName)
		end

		local function getSkillIncDamage(skillIndex)
			local skill = build.calcsTab.mainEnv.player.activeSkillList[skillIndex]
			return skill.skillModList:Sum("INC", skill.skillCfg, "Damage")
		end

		local function getSkillMoreDamage(skillIndex)
			local skill = build.calcsTab.mainEnv.player.activeSkillList[skillIndex]
			return skill.skillModList:Sum("MORE", skill.skillCfg, "Damage")
		end

		local function getAverageHit()
			return build.calcsTab.mainOutput.AverageHit or 0
		end

		it("does not apply damage per combo consumed to non-ComboStacking skills", function()
			equipQuarterstaff()
			build.skillsTab:PasteSocketGroup("Ball Lightning 20/0  1\n")
			build.skillsTab:PasteSocketGroup("Tempest Bell 20/0  1\n")
			runCallback("OnFrame")

			applyComboConfig(10, "")
			local ballIncBase = getSkillIncDamage(findSkillIndex("Ball Lightning"))
			local tempestIncBase = getSkillIncDamage(findSkillIndex("Tempest Bell"))

			applyComboConfig(10, CHAKRA_MOD)
			local ballIncWith = getSkillIncDamage(findSkillIndex("Ball Lightning"))
			local tempestIncWith = getSkillIncDamage(findSkillIndex("Tempest Bell"))

			assert.are.equals(ballIncBase, ballIncWith)
			assert.True(tempestIncWith > tempestIncBase)
		end)

		it("caps damage per combo consumed at the stated limit", function()
			equipQuarterstaff()
			build.skillsTab:PasteSocketGroup("Tempest Bell 20/0  1\n")
			runCallback("OnFrame")

			applyComboConfig(0, "")
			local tempestIncBase = getSkillIncDamage(findSkillIndex("Tempest Bell"))

			applyComboConfig(3, CHAKRA_MOD)
			local incAt3 = getSkillIncDamage(findSkillIndex("Tempest Bell"))

			applyComboConfig(5, CHAKRA_MOD)
			local incAt5 = getSkillIncDamage(findSkillIndex("Tempest Bell"))

			applyComboConfig(10, CHAKRA_MOD)
			local incAt10 = getSkillIncDamage(findSkillIndex("Tempest Bell"))

			assert.are.equals(24, incAt3 - tempestIncBase)
			assert.are.equals(40, incAt5 - tempestIncBase)
			assert.are.equals(40, incAt10 - tempestIncBase)
			assert.are.equals(incAt5, incAt10)
		end)

		it("Culmination I caps combo damage at 10 stacks", function()
			equipQuarterstaff()
			build.skillsTab:PasteSocketGroup("skillId:MeleeQuarterstaffPlayer Quarterstaff Strike 20/0  1\nCulmination I 20/0  1\n")
			runCallback("OnFrame")

			applyComboConfig(10)
			local moreAt10 = getSkillMoreDamage(findSkillIndex("Quarterstaff Strike"))
			local hitAt10 = getAverageHit()

			applyComboConfig(50)
			local moreAt50 = getSkillMoreDamage(findSkillIndex("Quarterstaff Strike"))
			local hitAt50 = getAverageHit()

			assert.are.equals(30, moreAt10)
			assert.are.equals(moreAt10, moreAt50)
			assert.are.equals(hitAt10, hitAt50)
		end)

		it("Culmination II caps combo damage at 20 stacks", function()
			equipQuarterstaff()
			build.skillsTab:PasteSocketGroup("skillId:MeleeQuarterstaffPlayer Quarterstaff Strike 20/0  1\nCulmination II 20/0  1\n")
			runCallback("OnFrame")

			applyComboConfig(20)
			local moreAt20 = getSkillMoreDamage(findSkillIndex("Quarterstaff Strike"))
			local hitAt20 = getAverageHit()

			applyComboConfig(50)
			local moreAt50 = getSkillMoreDamage(findSkillIndex("Quarterstaff Strike"))
			local hitAt50 = getAverageHit()

			assert.are.equals(40, moreAt20)
			assert.are.equals(moreAt20, moreAt50)
			assert.are.equals(hitAt20, hitAt50)
		end)
	end)

	it("Test Pinnacle of Power", function()
		build.configTab.input.enemyIsBoss = "None"
		build.configTab.input.usePowerCharges = true
		build.configTab.input.overridePowerCharges = 3
		build.configTab:BuildModList()
		runCallback("OnFrame")

		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		runCallback("OnFrame")
		assert.True(build.calcsTab.calcsOutput.FreezeBuildupAvg == 0)
		assert.True(build.calcsTab.calcsOutput.ShockEffectMod == nil)

		build.skillsTab:PasteSocketGroup("skillId:PinnacleOfPowerPlayer Pinnacle of Power 20/0  1")
		runCallback("OnFrame")
		local basePinnacleDamage = build.calcsTab.calcsOutput.TotalDPS
		assert.True(build.calcsTab.calcsOutput.FreezeBuildupAvg > 0)
		assert.True(build.calcsTab.calcsOutput.ShockEffectMod ~= nil)
		assert.are.equals(build.calcsTab.calcsOutput.BuffList, "Pinnacle of Power")


		build.skillsTab:PasteSocketGroup("skillId:PinnacleOfPowerPlayer Pinnacle of Power 20/0  1\nHeightened Charges 1/0 1")
		runCallback("OnFrame")
		-- Heightened Charges should increased the buff effect, therefore Fireball should have more damage than base Pinnacle of Power
		assert.True(build.calcsTab.calcsOutput.TotalDPS > basePinnacleDamage)
	end)

	it("Test Pinnacle of Power granted by Adonia's Ego", function()
		build.itemsTab:CreateDisplayItemFromRaw("Rarity: Unique\nAdonia's Ego\nSiphoning Wand\nImplicits: 0\nGrants Skill: Pinnacle of Power\n")
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")

		local pinnacle
		for _, group in ipairs(build.skillsTab.socketGroupList) do
			for _, gem in ipairs(group.gemList) do
				if gem.nameSpec == "Pinnacle of Power" then
					pinnacle = gem
				end
			end
		end
		assert.is_not_nil(pinnacle)
		assert.are.equals(20, pinnacle.level)
		assert.is_not_nil(build.calcsTab.mainOutput)
	end)

	it("Flame Wall Projectile Buff", function()
		build.skillsTab:PasteSocketGroup("Flame Wall 20/0  1")

		build.configTab.input.flameWallAddedDamage = true
		build.configTab:BuildModList()
		runCallback("OnFrame")

		-- validate Flame Wall buff appears even when the Wall/default skillPart is active
		assert.are.equals("Flame Wall", build.calcsTab.calcsOutput.BuffList)
	end)

	it("Test Ancestral Call - Ancestral Boost calcs", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Fanatic Greathammer
			Quality: 0
		]])
		build.itemsTab:AddDisplayItem()

		build.skillsTab:PasteSocketGroup("Boneshatter 20/0  1\nAncestral Call I 1/0  1")
		runCallback("OnFrame")

		assert.True(build.calcsTab.calcsOutput.AvgAncestralCallDamageEffect ~= nil)
		assert.True(build.calcsTab.calcsOutput.AncestralCallUptimeRatio ~= nil)
		assert.are.equal(3, build.calcsTab.calcsOutput.StrikeTargets)
	end)

	it("Test chance to empower additional attacks contributes to average count", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Wrapped Quarterstaff
			Quality: 0
			Warcries have a minimum of 20 Power
		]])
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")

		build.skillsTab:PasteSocketGroup("skillId:MeleeQuarterstaffPlayer Quarterstaff Strike 20/0  1")
		build.skillsTab:PasteSocketGroup("Infernal Cry 20/0  1")
		build.configTab.input.multiplierWarcryPower = 20
		build.configTab.input.customMods = "Warcries have 15% chance to Empower 3 additional Attacks"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.are.equals(2.45, round(build.calcsTab.calcsOutput.InfernalEmpoweredCount, 2))

		-- A Squire's Warcry Empowers its own attacks, without the player's Warcry modifiers
		build.skillsTab:PasteSocketGroup("skillId:SquireCompanionPlayer Summon Squire 19/0  1\nIce Strike 12/0  1\nInfernal Cry 12/0  1")
		build.mainSocketGroup = 3
		build.buildFlag = true
		runCallback("OnFrame")
		local squire = build.calcsTab.mainEnv.minion
		assert.are.equals(2, squire.output.InfernalEmpoweredCount)
		assert.is_true(squire.mainSkill.skillModList:Sum("BASE", squire.mainSkill.skillCfg, "DamageGainAsFire") > 0)
	end)

	it("Test Combined Ancestral Boosts - Ancestral Empowerment and Fist of War", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Fanatic Greathammer
			Quality: 0
		]])
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Leap Slam 20/0  1\nFist of War I 1/0  1")
		runCallback("OnFrame")
		build.configTab.input.customMods = "every second slam skill you use yourself is ancestrally boosted"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local fistOfWarOneMaxDmgEffect = build.calcsTab.calcsOutput.MaxAncestralEmpowermentCombinedDamageEffect

		-- test that we are using the calcCombinedAncestralBoost function and the calcSection triggers are correct
		assert.True(build.calcsTab.calcsOutput.AncestralEmpowermentCombinedUptimeRatio ~= nil)
		assert.True(build.calcsTab.calcsOutput.AncestralEmpowermentUptimeRatio == nil)
		assert.True(build.calcsTab.calcsOutput.FistOfWarUptimeRatio == nil)

		newBuild()
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Fanatic Greathammer
			Quality: 0
		]])
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Leap Slam 20/0  1\nFist of War III 1/0  1")
		runCallback("OnFrame")
		build.configTab.input.customMods = "every second slam skill you use yourself is ancestrally boosted"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		-- test doubled effects of Fist of War III with Ancestral Empowerment
		assert.True(fistOfWarOneMaxDmgEffect < build.calcsTab.calcsOutput.MaxAncestralEmpowermentCombinedDamageEffect)
		local expectedAverageEffect = 1 + (build.calcsTab.calcsOutput.MaxAncestralEmpowermentCombinedDamageEffect - 1) * build.calcsTab.calcsOutput.AncestralEmpowermentCombinedUptimeRatio / 100
		assert.are.equals(round(expectedAverageEffect, 4), round(build.calcsTab.calcsOutput.AvgAncestralEmpowermentCombinedDamageEffect, 4))
	end)

	it("calculates effects of parry debuff correctly", function()
		build.itemsTab:CreateDisplayItemFromRaw("New Item\nWooden Club")
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")
		build.itemsTab:CreateDisplayItemFromRaw([[
			Generic EV Shield
			Desert Buckler
			Evasion: 230
			Quality: 20
			LevelReq: 80
		]])
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")
		build.skillsTab:PasteSocketGroup("skillId:ParryPlayer Parry 20/0  1")
		build.skillsTab:PasteSocketGroup("Rolling Slam 20/0  1")
		local group = build.skillsTab.socketGroupList[#build.skillsTab.socketGroupList]
		group.gemList[1].statSet = { RollingSlamPlayer = 2 } -- First Slam
		runCallback("OnFrame")
		assert.is_not_nil(selectActiveSkillById(group, "RollingSlamPlayer"))
		build.configTab:BuildModList()
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")

		-- Compare damage at full accuracy, then give the enemy enough evasion to avoid attacks.
		build.configTab.input.enemyEvasion = 0
		build.configTab:BuildModList()
		build.calcsTab:BuildOutput()
		assert.equals(100, build.calcsTab.mainOutput.HitChance)
		local preParryDmg = build.calcsTab.mainOutput.AverageDamage
		assert.is_true(preParryDmg > 0)
		build.configTab.input.enemyEvasion = 1000
		build.configTab:BuildModList()
		build.calcsTab:BuildOutput()
		assert.is_true(build.calcsTab.mainOutput.HitChance < 100)
		build.configTab.configSets[1].input.parryActive = true
		build.configTab:BuildModList()
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")
		assert.equals(100, build.calcsTab.mainOutput.HitChance)
		local postParryDmg = build.calcsTab.mainOutput.AverageDamage
		assert.are.near(preParryDmg * 1.5, postParryDmg, 1e-5)

		-- Test Magnitude
		build.configTab.input.customMods = "50% increased parried debuff magnitude"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")
		local incMagnitudeDmg = build.calcsTab.mainOutput.AverageDamage
		assert.are.near(preParryDmg * 1.75, incMagnitudeDmg, 1e-5)

		-- Test effect on spells
		build.skillsTab:PasteSocketGroup("Bone Cage 20/0  1")
		runCallback("OnFrame")
		selectActiveSkillById(build.skillsTab.socketGroupList[#build.skillsTab.socketGroupList], "BoneCagePlayer")
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")
		local withParrySpellDmg = build.calcsTab.mainOutput.AverageDamage
		assert.is_true(withParrySpellDmg > 0)
		build.configTab.configSets[1].input.parryActive = false
		build.configTab:BuildModList()
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")
		local noParrySpellDmg = build.calcsTab.mainOutput.AverageDamage
		assert.equals(withParrySpellDmg, noParrySpellDmg, "Parry should not affect spell damage")
	end)
	it("deals no damage when the support is not attached to a curse", function()
		build.skillsTab:PasteSocketGroup([[Weapon Set: Both
Fireball 20/0  1
Doedre's Undoing 1/0  1]])
		runCallback("OnFrame")
		selectActiveSkillById(build.skillsTab.socketGroupList[#build.skillsTab.socketGroupList], "ChaosFrogExplosionPlayer")
		assert.are.equals(0, build.calcsTab.calcsOutput.TotalDPS)
	end)

	it("deals damage when the support is attached to a curse", function()
		build.skillsTab:PasteSocketGroup([[Weapon Set: Both
Doedre's Undoing 1/0  1
Elemental Weakness 20/0  1]])
		runCallback("OnFrame")
		selectActiveSkillById(build.skillsTab.socketGroupList[#build.skillsTab.socketGroupList], "ChaosFrogExplosionPlayer")
		assert.True(build.calcsTab.calcsOutput.TotalDPS > 0)
		assert.True(build.calcsTab.mainOutput.SkillTriggerRate > 0)
	end)

	it("Pestilent Volley alternate quality increases the radius bonus against poisoned targets", function()
		build.itemsTab:CreateDisplayItemFromRaw("New Item\nSimple Dagger")
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Pestilent Volley 20/0  1")
		local gem = build.skillsTab.socketGroupList[1].gemList[1]
		local function radius(poisoned, quality)
			gem.quality = quality
			build.configTab.input.conditionEnemyPoisoned = poisoned
			build.configTab:BuildModList()
			build.buildFlag = true
			runCallback("OnFrame")
			return build.calcsTab.mainOutput.AreaOfEffectRadius
		end
		local base = radius(false, 0)
		assert.are.equal(base, radius(false, 20))
		local poisoned = radius(true, 0)
		assert.is_true(poisoned > base)
		assert.are.equal(poisoned, radius(true, 20))
		local advancedThaumaturgy = build.spec.nodes[14429]
		advancedThaumaturgy.alloc = true
		build.spec.allocNodes[advancedThaumaturgy.id] = advancedThaumaturgy
		assert.is_true(radius(true, 20) > poisoned)
	end)

	it("Toxic Growth scales only the explosion with Pustule Damage Taken", function()
		build.itemsTab:CreateDisplayItemFromRaw("New Item\nWarmonger Bow")
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Toxic Growth 20/0  1")
		local function calculate(statSet, percent)
			build.skillsTab.socketGroupList[1].gemList[1].statSet = { ToxicGrowthPlayer = statSet }
			build.configTab.input.pustuleDamageTaken = percent
			build.configTab:BuildModList()
			build.buildFlag = true
			runCallback("OnFrame")
			local output = build.calcsTab.mainOutput
			return output.TotalDPS, output.AreaOfEffectRadius, output.PoisonDPS
		end

		local impact, impactRadius = calculate(1, 0)
		local chargedImpact, chargedRadius = calculate(1, 100)
		assert.are.equal(impact, chargedImpact)
		assert.are.equal(impactRadius, chargedRadius)

		local base, radius, poison = calculate(2, nil)
		local half, halfRadius, halfPoison = calculate(2, 50)
		local full, fullRadius, fullPoison = calculate(2, 100)
		assert.is_true(base > 0 and base < half and half < full)
		assert.is_true(radius < halfRadius and halfRadius < fullRadius)
		assert.are.near((poison + fullPoison) / 2, halfPoison, 0.001)
		assert.are.equal(full, (calculate(2, 150)))
	end)

	it("Pustule Damage Taken scales triggered pustule poison and radius", function()
		local function check(gems, index, id)
			newBuild()
			build.itemsTab:CreateDisplayItemFromRaw("New Item\nWarmonger Bow")
			build.itemsTab:AddDisplayItem()
			build.skillsTab:PasteSocketGroup(gems)
			build.skillsTab.socketGroupList[1].mainActiveSkill = index
			runCallback("OnFrame")
			assert.are.equal(id, build.calcsTab.mainEnv.player.mainSkill.activeEffect.grantedEffect.id)
			local base = build.calcsTab.mainOutput
			build.configTab.input.pustuleDamageTaken = 100
			build.configTab:BuildModList()
			build.buildFlag = true
			runCallback("OnFrame")
			local full = build.calcsTab.mainOutput
			assert.is_true(full.PoisonDPS > base.PoisonDPS)
			assert.is_true(full.AreaOfEffectRadius > base.AreaOfEffectRadius)
		end
		check("Toxic Domain 20/0  1", 2, "ToxicDomainPustulePlayer")
		check("Toxic Growth 20/0  1\nPoison Spores 1/0  1", 2, "TriggeredPoisonSporesPustulePlayer")
		check("skillId:TriggeredToxicPustuleOnPoisonPlayer Poison Pustule 20/0  1", 1, "TriggeredToxicPustuleOnPoisonPlayer")
	end)

	it("Bitter Dead damage stat sets are affected by increased Spell Damage (issue #2567)", function()
		build.skillsTab:PasteSocketGroup("Bitter Dead 20/0  1")
		build.mainSocketGroup = 1

		local function getDamage(statSetIndex, customMods)
			build.skillsTab.socketGroupList[1].gemList[1].statSet = { BitterDeadPlayer = statSetIndex }
			build.configTab.input.customMods = customMods
			build.configTab:BuildModList()
			build.buildFlag = true
			runCallback("OnFrame")
			local output = build.calcsTab.mainOutput
			return output.AverageHit or 0, output.TotalDot or 0
		end

		-- Explosion and Core are spell hits, Rune is a spell damage over time
		for _, case in ipairs({ { 2, "Explosion" }, { 3, "Core" }, { 4, "Rune" } }) do
			local statSetIndex, label = case[1], case[2]
			local baseHit, baseDot = getDamage(statSetIndex, "")
			local statSet = build.calcsTab.mainEnv.player.mainSkill.activeEffect.statSet
			assert.are.equals(label, statSet.statSet.label)
			assert.is_true(statSet.skillFlags.spell)
			assert.is_true(statSet.skillFlags.area)

			local spellHit, spellDot = getDamage(statSetIndex, "100% increased Spell Damage")
			if label == "Rune" then
				assert.is_true(baseDot > 0)
				assert.are.near(baseDot * 2, spellDot, 0.01)
			else
				assert.is_true(baseHit > 0)
				assert.are.near(baseHit * 2, spellHit, 0.01)
			end
		end
	end)
end)
