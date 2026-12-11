describe("Build display stats", function()
	local originalCompactValues

	before_each(function()
		originalCompactValues = main.useCompactValues
		newBuild()
	end)

	after_each(function()
		main.useCompactValues = originalCompactValues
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

	it("shows source-less modifiers alongside sourced modifiers in a sidebar breakdown", function()
		local actor = build.calcsTab.mainEnv.player
		actor.modDB:NewMod("Life", "BASE", 12)
		actor.modDB:NewMod("Life", "MORE", 10)
		actor.modDB:NewMod("Life", "MORE", 20, "Test source")

		local lifeLine = getSidebarLine("Life")
		assert.is_not_nil(lifeLine)
		build:SetDisplayStat({ line = lifeLine, x = 0, y = 0, width = 300 }, false)
		assert.is_true(build.controls.breakdown.shown)

		local unknownCount, sourcedRow = 0
		for _, section in ipairs(build.controls.breakdown.sectionList) do
			for _, row in ipairs(section.rowList or { }) do
				if row.mod and row.mod.name == "Life" then
					if not row.mod.source then
						unknownCount = unknownCount + 1
						assert.are.equal("Unknown", row.source)
						assert.is_nil(row.sourceTooltip)
					elseif row.mod.source == "Test source" then
						sourcedRow = row
					end
				end
			end
		end
		assert.are.equal(2, unknownCount)
		assert.is_not_nil(sourcedRow)
		assert.are.equal("Test source", sourcedRow.source)
		assert.is_function(sourcedRow.sourceTooltip)
		local tooltipLines = { }
		sourcedRow.sourceTooltip({ AddLine = function(_, _, text)
			table.insert(tooltipLines, text)
		end })
		assert.same({ "Total from Test source:", "20% more" }, tooltipLines)
	end)

	it("keeps source filters correct when modifier stores contain source-less entries", function()
		for _, storeName in ipairs({ "ModDB", "ModList" }) do
			local store = new(storeName)
			store[storeName](store)
			store:NewMod("Life", "BASE", 100)
			store:NewMod("Life", "BASE", 20, "Test:Named")
			store:NewMod("Mana", "BASE", 5, "Test:Named")
			store:NewMod("Life", "MORE", 10)
			store:NewMod("Life", "MORE", 20, "Test:Named")
			store:NewMod("Mana", "MORE", 50, "Test:Named")
			store:NewMod("CanBlock", "FLAG", true)
			store:NewMod("CanBlock", "FLAG", true, "Test:Named")
			store:NewMod("TestOverride", "OVERRIDE", 8)
			store:NewMod("TestOverride", "OVERRIDE", 9, "Test:Named")
			store:NewMod("TestList", "LIST", "unknown")
			store:NewMod("TestList", "LIST", "named", "Test:Named")

			local cfg = { source = "Test" }
			assert.are.equal(20, store:Sum("BASE", cfg, "Life"))
			assert.are.equal(25, store:Sum("BASE", cfg, "Life", "Mana"))
			assert.are.equal(1.2, store:More(cfg, "Life"))
			assert.is_true(math.abs(store:More(cfg, "Life", "Mana") - 1.8) < 0.000001)
			assert.is_true(store:Flag(cfg, "CanBlock"))
			assert.is_true(store:Flag(cfg, "CanBlock", "Other"))
			assert.are.equal(9, store:Override(cfg, "TestOverride"))
			assert.are.equal(9, store:Override(cfg, "TestOverride", "Other"))
			assert.same({ "named" }, store:List(cfg, "TestList"))
			assert.same({ "named" }, store:List(cfg, "TestList", "Other"))
			assert.are.equal(1, #store:Tabulate("BASE", cfg, "Life"))
			assert.are.equal(2, #store:Tabulate("BASE", cfg, "Life", "Mana"))
			assert.is_true(store:HasMod("BASE", cfg, "Life"))
			assert.is_true(store:HasMod("BASE", cfg, "Life", "Mana"))
		end
	end)

	it("shows missing sources in the Calcs breakdown with and without grouped totals", function()
		local actor = build.calcsTab.calcsEnv.player
		actor.modDB:NewMod("Life", "BASE", 12)
		local control = build.calcsTab.controls.breakdown
		for _, data in ipairs({
			{ { modName = "Life" } },
			{ { modName = "Life", modType = "BASE" } },
		}) do
			control:SetBreakdownData(data)
			local found = false
			for _, section in ipairs(control.sectionList) do
				for _, row in ipairs(section.rowList or { }) do
					if row.mod and row.mod.name == "Life" and not row.mod.source then
						assert.are.equal("Unknown", row.source)
						found = true
					end
				end
			end
			assert.is_true(found)
		end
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
		assert.matches("Simultaneous hits from each weapon", table.concat(actor.breakdown.Speed, "\n"), nil, true)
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
