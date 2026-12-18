describe("Build display stats", function()
	local originalCompactValues

	before_each(function()
		originalCompactValues = main.useCompactValues
		newBuild()
	end)

	after_each(function()
		main.useCompactValues = originalCompactValues
	end)

	it("attributes the Charm Limit breakdown to a normal belt", function()
		build.itemsTab:CreateDisplayItemFromRaw("Rarity: NORMAL\nRawhide Belt\nCharm Slots: 1\nImplicits: 1\nHas 1 Charm Slot")
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")

		build.calcsTab:SetDisplayStat({ { modName = "CharmLimit", modType = "BASE" } }, false)
		local breakdown = build.calcsTab.controls.breakdown
		assert.is_true(breakdown.shown)
		local row = breakdown.sectionList[1].rowList[1]
		assert.are.equal(1, row.value)
		assert.matches("Rawhide Belt", row.sourceName, nil, true)
		assert.is_function(row.sourceNameTooltip)
	end)

	local function getSidebarLine(label)
		local suffix = label .. ":"
		for _, stat in ipairs(build.controls.statBox.list) do
			if stat[1] and stat[1]:sub(-#suffix) == suffix then
				return stat
			end
		end
	end

	it("only underlines sidebar stats with a visible breakdown", function()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		runCallback("OnFrame")

		for _, line in ipairs(build.controls.statBox.list) do
			if line.underline and line.underline[2] then
				build:SetDisplayStat({ line = line, x = 0, y = 0, width = 300 }, false)
				assert.is_true(build.controls.breakdown.shown, line[1])
				build:ClearDisplayStat()
			end
		end
	end)

	it("attributes a normal sceptre's Spirit to gear in the sidebar and Calcs", function()
		local initialSpirit = build.calcsTab.mainOutput.Spirit
		build.itemsTab:CreateDisplayItemFromRaw("Rarity: NORMAL\nRattling Sceptre", true)
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")

		assert.are.equal(initialSpirit + 100, build.calcsTab.mainOutput.Spirit)
		local line = getSidebarLine("Total Spirit")
		build:SetDisplayStat({ line = line, x = 0, y = 0, width = 300 }, false)
		assert.is_true(build.controls.breakdown.shown)

		local control = build.calcsTab.controls.breakdown
		control:SetBreakdownData({ { modName = "Spirit", modType = "BASE", modSource = "Item" } })
		local row = control.sectionList[1].rowList[1]
		assert.are.equal(100, row.value)
		assert.matches("Rattling Sceptre", row.sourceName, nil, true)
		assert.is_function(row.sourceNameTooltip)
	end)

	it("identifies a modifier missing its source in the sidebar", function()
		local line = getSidebarLine("Total Spirit")
		assert.is_not_nil(line)
		build.calcsTab.mainEnv.player.modDB:NewMod("Spirit", "BASE", 12)
		assert.has_error(function()
			build:SetDisplayStat({ line = line, x = 0, y = 0, width = 300 }, false)
		end, "Modifier is missing its source.\nModifier: Spirit\nType: BASE\nValue: 12\nActor: Player\nBreakdown: Spirit")
	end)

	it("reports the missing source before filtering a Calcs breakdown by source", function()
		local actor = build.calcsTab.calcsEnv.player
		local control = build.calcsTab.controls.breakdown
		actor.modDB:NewMod("Life", "BASE", 20, "Item:1:Test")
		control:SetBreakdownData({ { modName = "Life", modType = "BASE", modSource = "Item" } })
		assert.are.equal("Item", control.sectionList[1].rowList[1].source)

		actor.modDB:NewMod("Life", "BASE", 12)
		assert.has_error(function()
			control:SetBreakdownData({ { modName = "Life", modType = "BASE", modSource = "Item" } })
		end, "Modifier is missing its source.\nModifier: Life\nType: BASE\nValue: 12\nActor: Player\nBreakdown: Life")
	end)

	it("identifies a minion breakdown with a supplied modifier list", function()
		build.skillsTab:PasteSocketGroup("Skeletal Sniper 20/0  1")
		runCallback("OnFrame")
		local actor = build.calcsTab.calcsEnv.minion
		actor.breakdown.SkillBuffs = { modList = { { mod = modLib.createMod("Speed", "INC", 15), value = 15 } } }
		assert.has_error(function()
			build.calcsTab.controls.breakdown:SetBreakdownData({ { breakdown = "SkillBuffs" } }, false, "minion")
		end, "Modifier is missing its source.\nModifier: Speed\nType: INC\nValue: 15\nActor: Minion\nBreakdown: SkillBuffs")
	end)

	it("links resource sidebar stats to their breakdowns", function()
		local expectedBreakdowns = {
			LifeUnreserved = "LifeReserved",
			LifeUnreservedPercent = "LifeReserved",
			ManaUnreserved = "ManaReserved",
			ManaUnreservedPercent = "ManaReserved",
			SpiritUnreserved = "SpiritReserved",
			SpiritUnreservedPercent = "SpiritReserved",
			LifeLeechGainRate = "LifeLeechGain",
			ManaLeechGainRate = "ManaLeechGain",
			EnergyShieldLeechGainRate = "EnergyShieldLeechGain",
		}
		for _, statData in ipairs(build.displayStats) do
			if expectedBreakdowns[statData.stat] then
				assert.are.equal(expectedBreakdowns[statData.stat], statData.breakdown, statData.stat)
				expectedBreakdowns[statData.stat] = nil
			end
		end
		assert.is_nil(next(expectedBreakdowns))
	end)

	it("shows a breakdown for life reserved by a modifier", function()
		build.itemsTab:CreateDisplayItemFromRaw("New Item\nGold Ring\nReserves 25% of Life")
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")

		local lifeLine = getSidebarLine("Unreserved Life")
		assert.are.equal("LifeReserved", lifeLine.breakdown)
		build:SetDisplayStat({ line = lifeLine, x = 0, y = 0, width = 300 }, false)
		assert.is_true(build.controls.breakdown.shown)
	end)

	it("uses aggregate breakdowns for dual-wield attacks", function()
		build.skillsTab:PasteSocketGroup("skillId:MeleeMaceMacePlayer Mace Strike 20/0  1")
		build.itemsTab:CreateDisplayItemFromRaw("New Item\nMarauding Mace\nQuality: 0\n20% increased Attack Speed")
		build.itemsTab:AddDisplayItem()
		build.itemsTab:CreateDisplayItemFromRaw("New Item\nMarauding Mace\nQuality: 0")
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")

		local actor = build.calcsTab.mainEnv.player
		assert.is_true(actor.mainSkill.activeEffect.statSet.skillFlags.bothWeaponAttack)
		assert.matches("Alternating both weapons", table.concat(actor.breakdown.Speed, "\n"), nil, true)
		assert.matches("Both weapons", table.concat(actor.breakdown.PreEffectiveCritChance, "\n"), nil, true)
		assert.matches("Both weapons", table.concat(actor.breakdown.CritChance, "\n"), nil, true)
		assert.not_matches("Crit confirmation roll", table.concat(actor.breakdown.PreEffectiveCritChance, "\n"), nil, true)
		assert.matches("Crit confirmation roll", table.concat(actor.breakdown.CritChance, "\n"), nil, true)
		assert.not_matches("Effective Crit Chance:", table.concat(actor.breakdown.CritChance, "\n"), nil, true)
		assert.matches("Both weapons", table.concat(actor.breakdown.HitChance, "\n"), nil, true)

		local critLine = getSidebarLine("Crit Chance")
		local effectiveCritLine = getSidebarLine("Effective Crit Chance")
		assert.are.equal("PreEffectiveCritChance", critLine.breakdown)
		assert.are.equal("CritChance", effectiveCritLine.breakdown)

		local displayData = build:GetSidebarBreakdown(critLine.breakdown, critLine.modNames, critLine.ignoredSections, "player")
		local breakdownCount = 0
		local hasMainHandModifiers = false
		for _, section in ipairs(displayData) do
			breakdownCount = breakdownCount + (section.breakdown and 1 or 0)
			hasMainHandModifiers = hasMainHandModifiers or section.cfg == "weapon1"
		end
		assert.are.equal(1, breakdownCount)
		assert.is_true(hasMainHandModifiers)
	end)

	local function checkStat(label, value)
		local line = getSidebarLine(label)
		assert.is_not_nil(line, label)
		assert.are.equal("^7" .. formatNumSep(string.format("%.1f", value)), line[2], label)
	end

	local function compareImpale(attack)
		build.itemsTab:AddItem(new("Item"):Item("New Item\nSlim Mace"))
		build.skillsTab:PasteSocketGroup("Bonestorm 20/0  1")
		build.skillsTab:PasteSocketGroup(attack)
		build.mainSocketGroup = 2
		build.calcsTab.input.skill_number = 2
		build.skillsTab.socketGroupList[2].includeInFullDPS = true
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local base = build.calcsTab.mainOutput
		local source = build.skillsTab.socketGroupList[1].displaySkillList[1]
		build.configTab.input.impaleSource = getImpaleSourceId(source, build.calcsTab.mainEnv)
		build.buildFlag = true
		runCallback("OnFrame")
		return base, build.calcsTab.mainOutput
	end

	it("includes Impale once in Leap Slam's Average Damage", function()
		local base, out = compareImpale("Leap Slam 1/0  1")
		assert.is_true(out.ImpaleExtractAverageDamage > 0)
		checkStat("Average Damage", base.AverageDamage + out.ImpaleExtractAverageDamage)
		assert.is_nil(getSidebarLine("Impale Damage"))
		assert.is_nil(getSidebarLine("Damage inc. Impale"))
		assert.is_not_nil(build.calcsTab.calcsEnv.player.breakdown.ImpaleExtractAverageDamage)
	end)

	it("includes Impale once in Hit DPS and Full DPS for a dual-wield attack", function()
		build.itemsTab:AddItem(new("Item"):Item("New Item\nSlim Mace\nHits can't be Evaded"))
		build.configTab.input.enemyEvasion = 1000
		local base, out = compareImpale("skillId:MeleeMaceMacePlayer Mace Strike 20/0  1")
		assert.are_not.equal(out.MainHand.HitChance, out.OffHand.HitChance)
		assert.is_true(out.ImpaleExtractDPS > 0)
		checkStat("Hit DPS", base.TotalDPS + out.ImpaleExtractDPS)
		assert.near(out.TotalDPS, out.FullDPS, 0.001)
		assert.is_nil(getSidebarLine("Impale DPS"))
		assert.is_nil(getSidebarLine("Total DPS inc. Impale"))
		assert.is_not_nil(build.calcsTab.calcsEnv.player.breakdown.ImpaleExtractDPS)
	end)

	it("uses off-hand breakdowns for shield attacks", function()
		build.itemsTab:CreateDisplayItemFromRaw("New Item\nShortsword\nQuality: 0")
		build.itemsTab:AddDisplayItem()
		build.itemsTab:CreateDisplayItemFromRaw("New Item\nSplintered Tower Shield\nQuality: 0")
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Shield Wall 20/0  1")
		build.configTab.input.enemyEvasion = 10000
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local actor = build.calcsTab.mainEnv.player
		assert.is_falsy(actor.mainSkill.activeEffect.statSet.skillFlags.weapon1Attack)
		assert.is_true(actor.mainSkill.activeEffect.statSet.skillFlags.weapon2Attack)
		assert.are.equal(actor.breakdown.OffHand.Speed, actor.breakdown.Speed)
		assert.are.equal(actor.breakdown.OffHand.AccuracyHitChance, actor.breakdown.HitChance)
		assert.are.equal(actor.breakdown.OffHand.PreEffectiveCritChance, actor.breakdown.PreEffectiveCritChance)
		assert.are.equal(actor.breakdown.OffHand.CritChance, actor.breakdown.CritChance)

		local critLine = getSidebarLine("Crit Chance")
		local effectiveCritLine = getSidebarLine("Effective Crit Chance")
		assert.are.equal("PreEffectiveCritChance", critLine.breakdown)
		assert.are.equal("OffHand.CritChance", actor.breakdown.PreEffectiveCritChance.breakdownSource)
		assert.are.equal("CritChance", effectiveCritLine.breakdown)

		local displayData = build:GetSidebarBreakdown(critLine.breakdown, critLine.modNames, critLine.ignoredSections, "player")
		local hasModifierSection = false
		for _, section in ipairs(displayData) do
			hasModifierSection = hasModifierSection or section.modName ~= nil
		end
		assert.is_true(hasModifierSection)

		build.configTab.input.enemyBlockChance = 25
		build.configTab:BuildModList()
		runCallback("OnFrame")
		actor = build.calcsTab.mainEnv.player
		assert.are.equal(actor.breakdown.OffHand.HitChance, actor.breakdown.HitChance)
	end)
end)
