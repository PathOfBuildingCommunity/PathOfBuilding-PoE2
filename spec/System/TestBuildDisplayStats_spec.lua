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

	local function setRecoupMods(text)
		build.configTab.input.customMods = text
		build.configTab:BuildModList()
		build.buildFlag = true
		runCallback("OnFrame")
		runCallback("OnFrame")
	end

	it("shows total recoup per hit type and copies Life to ES once with Sacrosanctum", function()
		assert.is_nil(getSidebarLine("Phys Life Recoup"))
		build.itemsTab:CreateDisplayItemFromRaw([[
			Rarity: UNIQUE
			Sacrosanctum
			Corvus Mantle
			Implicits: 0
			15% of Damage taken Recouped as Life
			Damage taken Recouped as Life is also Recouped as Energy Shield
		]])
		build.itemsTab:AddDisplayItem()
		local mods = [[
			34% of Damage taken Recouped as Life
			20% of Physical Damage taken Recouped as Life
			20% of Elemental Damage taken Recouped as Life
			3% of Damage taken Recouped as Mana
			8% of Damage taken Recouped as Energy Shield
		]]
		setRecoupMods(mods)
		assert.are.equal("^78.63%/s", getSidebarLine("Phys Life Recoup")[2])
		assert.are.equal("^78.63%/s", getSidebarLine("Elem Life Recoup")[2])
		assert.are.equal("^76.13%/s", getSidebarLine("Chaos Life Recoup")[2])
		assert.is_nil(getSidebarLine("Fire Life Recoup"))
		assert.are.near(8.125, build.calcsTab.mainOutput.LifeRecoupPerSecond, 0.00001)

		setRecoupMods(mods .. "25% increased speed of Recoup Effects")
		local output = build.calcsTab.mainOutput
		assert.are.near(6.4, output.LifeRecoupTime, 0.00001)
		assert.are.near(69 / 6.4, output.PhysicalLifeRecoupPerSecond, 0.00001)
		assert.are.near(57 / 6.4, output.ChaosEnergyShieldRecoupPerSecond, 0.00001)
		assert.are.equal("^70.47%/s", getSidebarLine("Phys Mana Recoup")[2])
		local line = getSidebarLine("Elem ES Recoup")
		assert.are.equal("^712.03%/s", line[2])
		build:SetDisplayStat({ line = line, x = 0, y = 0, width = 300 }, false)
		assert.is_true(build.controls.breakdown.shown)
		local details = table.concat(build.calcsTab.mainEnv.player.breakdown[line.breakdown])
		assert.matches("77% over 6.40s", details, nil, true)
		build:ClearDisplayStat()
	end)

	it("keeps a single elemental row and shows the affected element on hover", function()
		setRecoupMods("12% of Fire Damage taken Recouped as Life")
		local line = getSidebarLine("Elem Life Recoup")
		assert.are.equal("^70.00-1.50%/s", line[2])
		assert.is_nil(getSidebarLine("Phys Life Recoup"))
		assert.is_nil(getSidebarLine("Chaos Life Recoup"))
		assert.matches("Fire: 12% = 1.50%/s", table.concat(build.calcsTab.mainEnv.player.breakdown[line.breakdown]), nil, true)
		assert.are.near(0.2, build.calcsTab.mainOutput.LifeRecoupPerSecond, 0.00001)
	end)

	it("compares recoup speed using the resource's own duration and recovery rate", function()
		setRecoupMods([[
			20% of Damage taken Recouped as Life, Mana and Energy Shield
			Life Recoup Effects instead occur over 4 seconds
			20% increased Life Recovery rate
		]])
		local calc, base = build.calcsTab:GetMiscCalculator()
		local after = calc({ addNodes = { [build.spec.nodes[4091]] = true } }) -- Left Ventricle
		local tooltip = { AddLine = function(self, size, text) table.insert(self, text) end }
		build:AddStatComparesToTooltip(tooltip, base, after, "Node changes")
		assert.matches("+1.20%/s Phys Life Recoup", table.concat(tooltip), nil, true)
		assert.matches("+0.50%/s Elem Mana Recoup", table.concat(tooltip), nil, true)
		assert.matches("+0.50%/s Chaos ES Recoup", table.concat(tooltip), nil, true)
	end)

	it("shows Time Freeze's duration above Cast Rate and compares it for Chronomancy", function()
		local spec = build.spec
		local ascendancy = spec.tree.ascendNameMap.Chronomancer
		spec:SelectClass(ascendancy.classId)
		spec:SelectAscendClass(ascendancy.ascendClassId)
		spec:AllocNode(spec.nodes[58747]) -- Ultimate Command grants Time Freeze.
		build.buildFlag = true
		runCallback("OnFrame")
		runCallback("OnFrame")

		local duration = getSidebarLine("Skill Duration")
		assert.is_not_nil(duration)
		assert.matches(string.format("%.3fs", build.calcsTab.mainOutput.Duration), duration[2], nil, true)
		local lines = build.controls.statBox.list
		assert.are.equal(isValueInArray(lines, duration) + 1, isValueInArray(lines, getSidebarLine("Cast Rate")))

		local calc, base = build.calcsTab:GetMiscCalculator()
		local after = calc({ addNodes = { [spec.nodes[39990]] = true } }) -- Chronomancy
		local tooltip = { AddLine = function(self, size, text) table.insert(self, text) end }
		build:AddStatComparesToTooltip(tooltip, base, after, "Node changes")
		assert.matches(string.format("%+.3fs Skill Duration", after.Duration - base.Duration), table.concat(tooltip), nil, true)
	end)

	it("hides Skill Duration for spells without a duration", function()
		build.skillsTab:PasteSocketGroup("Arc 20/0  1")
		runCallback("OnFrame")
		assert.is_not_nil(getSidebarLine("Cast Rate"))
		assert.is_nil(getSidebarLine("Skill Duration"))
	end)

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
		build.configTab.input.customMods = "+100 to Spirit"
		build.configTab:BuildModList()
		runCallback("OnFrame")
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
