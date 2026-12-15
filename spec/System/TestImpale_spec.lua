describe("PoE2 Impale", function()
	local input, groups

	local function recalculate(uptime)
		if uptime then
			input.impaleUptime = uptime
		end
		build.configTab:BuildModList()
		build.buildFlag = true
		runCallback("OnFrame")
		return build.calcsTab.mainOutput
	end

	local function sourceLabel()
		build.configTab:UpdateImpaleSourceList(true)
		return build.configTab.varControls.impaleSource:GetSelValueByKey("label")
	end

	before_each(function()
		newBuild()
		build.itemsTab:AddItem(new("Item"):Item("New Item\nSlim Mace"))
		build.skillsTab:PasteSocketGroup("Bonestorm 20/0  1")
		build.skillsTab:PasteSocketGroup("Rolling Slam 1/0  1")
		build.mainSocketGroup = 2
		build.calcsTab.input.skill_number = 2
		input, groups = build.configTab.input, build.skillsTab.socketGroupList
		recalculate()
		input.impaleSource = getImpaleSourceId(groups[1].displaySkillList[1], build.calcsTab.mainEnv)
	end)

	it("stores Bonestorm's pre-mitigation physical damage with source magnitude modifiers", function()
		assert.are.equal(100, input.impaleUptime)
		input.customMods = "Never deal Critical Hits"
		build.mainSocketGroup = 1
		local hit = recalculate().PhysicalStoredHitAvg
		build.mainSocketGroup = 2
		-- 30% stored with Bonestorm's 200% more magnitude.
		local base = recalculate()
		assert.is_true(base.ImpaleExtractDPS > 0)
		assert.are.equal(1, base.ImpaleMaxApplied)
		assert.near(hit * 0.9, base.ImpaleSourceMagnitude, 0.001)
		local breakdown = build.calcsTab.mainEnv.player.breakdown
		local stored = table.concat(breakdown.ImpaleSourceMagnitude, "\n")
		assert.matches(string.format("%.1f ^8(Bonestorm", hit), stored, nil, true)
		assert.matches("x 30%", stored, nil, true)
		assert.matches("x 3.000", stored, nil, true)
		assert.matches(stored, table.concat(breakdown.ImpaleExtractAverageDamage, "\n"), nil, true)
		input.customMods = "Never deal Critical Hits\n100% increased Impale Magnitude\n40% increased Magnitude of Impales inflicted with Spells"
		assert.near(hit * 0.9 * 2.4, recalculate().ImpaleSourceMagnitude, 0.001)
	end)

	it("stacks tree and item extraction chances independently of the uptime cap", function()
		for _, id in ipairs({ 8246, 63365 }) do -- 15% and 25% additional extraction
			build.spec.nodes[id].alloc = true
			build.spec.allocNodes[id] = build.spec.nodes[id]
		end
		assert.near(1.4, recalculate().ImpalesPerHit, 0.0001)
		build.itemsTab:AddItem(new("Item"):Item("New Item\nGold Ring\n+10% Surpassing chance to extract an additional Impale"))
		local uptime = build.configTab.varControls.impaleUptime
		uptime:SetText("150", true)
		assert.are.equal("100", uptime.buf)
		assert.are.equal(100, input.impaleUptime)
		assert.near(1.5, recalculate().ImpalesPerHit, 0.0001)
		assert.near(1.5, build.calcsTab.calcsOutput.ImpalesPerHit, 0.0001)
		assert.is_true(build.calcsTab:CheckFlag({ flag = "impaleExtract" }))
		for _, percent in ipairs({ 50, 0 }) do
			uptime:SetText(tostring(percent), true)
			assert.near(1.5 * percent / 100, recalculate().ImpalesPerHit, 0.0001)
			local lines = build.calcsTab.calcsEnv.player.breakdown.ImpalesPerHit
			local tooltip = table.concat(lines, "\n")
			assert.matches("+ 0.50 ^8(average from Surpassing chance)", tooltip, nil, true)
			assert.matches("= 1.50 ^8(average extractions per landed hit at full uptime)", tooltip, nil, true)
			assert.matches(string.format("x %.2f%% ^8(configured uptime)", percent), tooltip, nil, true)
		end
	end)

	it("weights whole hits after armour and counts extraction once in Full DPS", function()
		groups[2].includeInFullDPS = true
		input.enemyArmour = 1000
		local function extract(chance, uptime)
			input.customMods = "Never deal Critical Hits\n" .. chance .. "% Surpassing chance to extract an additional Impale"
			return recalculate(uptime)
		end
		local base = extract(0, 0)
		local one, two, three = extract(0, 100).TotalDPS, extract(100, 100).TotalDPS, extract(200, 100).TotalDPS
		assert.is_true(base.TotalDPS < one and one < two and two < three)
		local function check(chance, uptime, count, dps)
			local out = extract(chance, uptime)
			assert.are.equal(count, out.ImpalesPerHit)
			assert.near(dps, out.TotalDPS, 0.001)
			assert.near(dps, out.FullDPS, 0.001)
			assert.near(dps - base.TotalDPS, out.ImpaleExtractDPS, 0.001)
			assert.near(base.MainHand.PhysicalStoredHitAvg + out.ImpaleSourceMagnitude * count, out.MainHand.PhysicalStoredHitAvg, 0.001)
		end
		check(50, 100, 1.5, (one + two) / 2)
		check(50, 50, 0.75, base.TotalDPS / 2 + (one + two) / 4)
		check(150, 100, 2.5, (two + three) / 2)
		check(150, 150, 2.5, (two + three) / 2)
		local lines = table.concat(build.calcsTab.mainEnv.player.breakdown.ImpaleExtractAverageDamage, "\n")
		assert.matches("%-%d+%.%d+ %^8%(enemy physical damage reduction", lines)
	end)

	it("shows the weighted armour multiplier and extracted damage separately in Calcs", function()
		input.enemyArmour = 1000
		input.customMods = "Never deal Critical Hits"
		local base = recalculate(0).MainHand
		local one = recalculate(100).MainHand
		input.customMods = "Never deal Critical Hits\n100% Surpassing chance to extract an additional Impale"
		local two = recalculate().MainHand
		input.customMods = "Never deal Critical Hits\n50% Surpassing chance to extract an additional Impale"
		local out = recalculate(50)
		local mult = base.PhysicalEffMult / 2 + (one.PhysicalEffMult + two.PhysicalEffMult) / 4
		local added = out.ImpaleSourceMagnitude * (one.PhysicalEffMult + 2 * two.PhysicalEffMult) / 4
		assert.near(mult, out.MainHand.PhysicalEffMult, 0.00001)
		assert.near(base.PhysicalHitAverage / base.PhysicalEffMult * mult + added, out.MainHand.PhysicalHitAverage, 0.001)
		local hand = build.calcsTab.calcsEnv.player.breakdown.MainHand
		local lines = table.concat(hand.Physical, "\n")
		assert.matches(string.format("x %.3f", mult), lines, nil, true)
		assert.matches(string.format("+ %.2f ^8(extracted Impale damage)", added), lines, nil, true)
		assert.matches("weighted by Impale extractions and uptime", table.concat(hand.PhysicalEffMult, "\n"))
	end)

	it("limits extractions before uptime and armour without setting enemy stacks", function()
		input.enemyArmour = 1000
		input.customMods = "Never deal Critical Hits\n150% Surpassing chance to extract an additional Impale"
		local base = recalculate(0).TotalDPS
		for _, limit in ipairs({ 0, 1, 2, 3 }) do
			input.impaleExtractionLimit = limit
			local full = recalculate(100)
			local count = math.min(limit, 2.5)
			assert.are.equal(count, full.ImpalesPerHit)
			assert.are.equal(limit, full.ImpaleExtractionLimit)
			assert.are.equal(0, build.calcsTab.mainEnv.enemyDB:GetMultiplier("ImpaleStacks"))
			local half = recalculate(50)
			assert.near(count / 2, half.ImpalesPerHit, 0.0001)
			assert.near((full.TotalDPS + base) / 2, half.TotalDPS, 0.001)
			assert.near(half.TotalDPS - base, half.ImpaleExtractDPS, 0.001)
			assert.near(half.ImpalesPerHit, build.calcsTab.calcsOutput.ImpalesPerHit, 0.0001)
		end
	end)

	it("shows the selected skill's potential independently of the limit and uptime", function()
		local control = build.configTab.varControls.impaleExtractionLimit
		assert.matches("Select a valid Impale source", control.tooltipText(), nil, true)
		input.customMods = "150% Surpassing chance to extract an additional Impale"
		control:SetText("1", true)
		assert.are.equal(0, recalculate(0).ImpalesPerHit)
		local tooltip = control.tooltipText()
		assert.matches("Rolling Slam can extract up to 3 Impales per hit", tooltip, nil, true)
		assert.matches("2.50 per landed hit", tooltip, nil, true)
		assert.matches("\nSee Calcs tab for more detail$", tooltip)
		assert.are.equal(0.5, recalculate(50).ImpalesPerHit)
		assert.are.equal(tooltip, control.tooltipText())
		input.customMods = ""
		recalculate()
		assert.matches("up to 1 Impale per hit", control.tooltipText(), nil, true)
		groups[1].enabled = false
		recalculate()
		assert.matches("Select a valid Impale source", control.tooltipText(), nil, true)
		assert.matches("\nSee Calcs tab for more detail$", control.tooltipText())
	end)

	it("only offers the enemy count for modifiers that use it", function()
		local control = build.configTab.varControls.multiplierImpalesOnEnemy
		recalculate()
		assert.is_false(control.shown())
		input.customMods = "10% increased Damage per Impale on Enemy"
		input.impaleExtractionLimit = 0
		local base = recalculate().TotalDPS
		assert.is_true(control.shown())
		control:SetText("2", true)
		local out = recalculate()
		assert.is_true(out.TotalDPS > base)
		assert.are.equal(0, out.ImpalesPerHit)
	end)

	it("keeps enemy stacks and the extraction limit independent across a reload", function()
		input.customMods = "150% Surpassing chance to extract an additional Impale"
		input.multiplierImpalesOnEnemy = 1
		assert.are.equal(2.5, recalculate().ImpalesPerHit)
		input.impaleExtractionLimit = 2
		assert.are.equal(2, recalculate().ImpalesPerHit)
		loadBuildFromXML(assert(build:SaveDB("Independent count and limit")))
		assert.are.equal(1, build.calcsTab.mainEnv.enemyDB:GetMultiplier("ImpaleStacks"))
		assert.are.equal(2, build.calcsTab.mainOutput.ImpalesPerHit)
		assert.are.equal(2, build.configTab.input.impaleExtractionLimit)
		build.configTab.varControls.impaleExtractionLimit:SetText("", true)
		runCallback("OnFrame")
		assert.are.equal(2.5, build.calcsTab.mainOutput.ImpalesPerHit)
		assert.are.equal(1, build.calcsTab.mainEnv.enemyDB:GetMultiplier("ImpaleStacks"))
	end)

	it("uses the PoE2 limit and maximum bonuses without turning them into extra extractions", function()
		input.impaleExtractionLimit = 99
		input.customMods = "100% chance on hitting an enemy for all impales on that enemy to last for an additional hit"
		local out = recalculate()
		assert.are.equal(1, out.ImpalesPerHit)
		assert.are.equal(20, out.ImpaleStacksMax)
		for _, chance in ipairs({ 1850, 1900, 1950, 2500 }) do
			input.customMods = chance .. "% Surpassing chance to extract an additional Impale"
			local out = recalculate()
			assert.near(math.min(1 + chance / 100, 20), out.ImpalesPerHit, 0.0001)
			assert.are.equal(20, out.ImpaleStacksMax)
			assert.are.equal(20, out.ImpaleExtractionLimit)
			assert.are.equal(20, out.ImpaleMaxExtracted)
			assert.near(out.ImpalesPerHit, out.ImpaleExtractionPotential, 0.0001)
		end
		local node = build.spec.nodes[18286] -- +2 Maximum Impales
		node.alloc = true
		build.spec.allocNodes[node.id] = node
		assert.near(22, recalculate().ImpalesPerHit, 0.0001)
		input.customMods = ""
		assert.are.equal(1, recalculate().ImpalesPerHit)
	end)

	it("shows the base cap and the passive that raises it in the Max Stacks breakdown", function()
		local node = build.spec.nodes[37742] -- Shuriken
		node.alloc = true
		build.spec.allocNodes[node.id] = node
		assert.are.equal(22, recalculate().ImpaleStacksMax)
		local control = build.calcsTab.controls.breakdown
		control.sectionList = { }
		control:AddBreakdownSection({ breakdown = "ImpaleStacksMax" })
		local lines = control.sectionList[1].lines
		assert.matches("20 ^8(base maximum Impales)", lines[1], nil, true)
		assert.matches("+2 ^8(modifiers to maximum Impales)", lines[2], nil, true)
		assert.matches("= 22 ^8(maximum Impales on one target with Bonestorm)", lines[3], nil, true)
		local rows = control.sectionList[2].rowList
		assert.are.equal("Base", rows[1].source)
		assert.are.equal(20, rows[1].value)
		assert.are.equal("Tree", rows[2].source)
		assert.matches("Shuriken", rows[2].sourceName)
		assert.are.equal(2, rows[2].value)
	end)

	it("keeps an explicit zero extraction limit distinct from a blank after reloading", function()
		build.configTab.varControls.impaleExtractionLimit:SetText("0", true)
		assert.are.equal(0, recalculate().ImpalesPerHit)
		loadBuildFromXML(assert(build:SaveDB("No stacks")))
		assert.are.equal(0, build.configTab.input.impaleExtractionLimit)
		assert.are.equal(0, build.calcsTab.mainOutput.ImpalesPerHit)
		build.configTab.varControls.impaleExtractionLimit:SetText("", true)
		runCallback("OnFrame")
		assert.are.equal(1, build.calcsTab.mainOutput.ImpalesPerHit)
	end)

	it("applies the per-hit limit to Excision and Surpassing chance together", function()
		build.skillsTab:PasteSocketGroup("Rolling Slam 1/0  1\nExcision 1/0  1")
		build.mainSocketGroup = #groups
		input.customMods = "50% Surpassing chance to extract an additional Impale"
		assert.near(2.5, recalculate().ImpalesPerHit, 0.0001)
		input.impaleExtractionLimit = 1
		assert.are.equal(1, recalculate().ImpalesPerHit)
		loadBuildFromXML(assert(build:SaveDB("Limited supply")))
		assert.are.equal(1, build.configTab.input.impaleExtractionLimit)
		assert.are.equal(1, build.calcsTab.mainOutput.ImpalesPerHit)
	end)

	it("rejects missing, stale, malformed and disabled sources, including a disabled main group", function()
		local selected = input.impaleSource
		for _, invalid in ipairs({ "", "unknown", 42 }) do
			input.impaleSource = invalid
			assert.are.equal(0, recalculate().ImpaleExtractDPS)
			assert.are.equal(invalid == "" and "None" or "Unavailable (reselect)", sourceLabel())
		end
		input.impaleSource = selected
		groups[1].enabled = false
		assert.are.equal(0, recalculate().ImpaleExtractDPS)
		build.mainSocketGroup = 1
		recalculate()
		assert.are.equal("Unavailable (reselect)", sourceLabel())
		groups[1].enabled = true
		build.mainSocketGroup = 2
		input.customMods = "100% of Physical Damage Converted to Fire Damage"
		local out = recalculate()
		assert.are.equal(0, out.ImpaleSourceMagnitude)
		assert.are.equal(0, out.ImpaleExtractDPS)
	end)

	it("keeps application probability and block out of the magnitude of a successful Impale", function()
		build.skillsTab:PasteSocketGroup("Bone Cage 20/0  1")
		build.mainSocketGroup = 2
		recalculate()
		input.impaleSource = getImpaleSourceId(groups[#groups].displaySkillList[1], build.calcsTab.mainEnv)
		input.customMods = "Never deal Critical Hits\n100% chance to impale on spell hit"
		local full = recalculate()
		assert.is_true(full.ImpaleSourceMagnitude > 0)
		input.enemyBlockChance = 50
		input.customMods = "Never deal Critical Hits\n10% chance to impale on spell hit"
		local partial = recalculate(25)
		assert.are.equal(1, partial.ImpaleMaxApplied)
		assert.near(full.ImpaleSourceMagnitude, partial.ImpaleSourceMagnitude, 0.001)
		assert.near(full.ImpaleExtractDPS / 8, partial.ImpaleExtractDPS, 0.001)
		input.enemyBlockChance = 100
		assert.are.equal(0, recalculate().ImpaleSourceMagnitude)
		input.enemyBlockChance = 0
		input.customMods = "0% chance to impale on spell hit"
		assert.are.equal(0, recalculate().ImpaleSourceMagnitude)
	end)

	it("prevents even a partial application chance from extracting and separates weapon-local effects", function()
		for _, chance in ipairs({ 0, 1, 50, 100 }) do
			input.customMods = chance .. "% chance to Impale Enemies on Hit with Attacks"
			assert.are.equal(chance == 0 and 1 or 0, recalculate().ImpalesPerHit)
		end
		input.customMods = "Never deal Critical Hits"
		local main = new("Item"):Item("New Item\nSlim Mace\nHits with this Weapon Impale 5 times\nHits can't be Evaded")
		local off = new("Item"):Item("New Item\nSlim Mace\nExtracts an additional Impale on Hit")
		build.itemsTab:AddItem(main, true)
		build.itemsTab:AddItem(off, true)
		build.itemsTab.slots["Weapon 1"]:SetSelItemId(main.id)
		build.itemsTab.slots["Weapon 2"]:SetSelItemId(off.id)
		input.enemyEvasion = 1000
		input.impaleSource = getImpaleSourceId(groups[2].displaySkillList[1], build.calcsTab.mainEnv)
		local base = recalculate(0)
		local out = recalculate(100)
		local mh, oh = out.MainHand, out.OffHand
		assert.is_true(mh.HitChance > oh.HitChance and oh.HitChance > 0)
		assert.near(mh.PhysicalStoredHitAvg * 0.3, out.ImpaleSourceMagnitude, 0.001)
		assert.are.equal(0, mh.ImpalesPerHit)
		assert.are.equal(5, out.ImpaleMaxApplied)
		assert.are.equal(2, oh.ImpalesPerHit)
		assert.near(2 * oh.HitChance / (mh.HitChance + oh.HitChance), out.ImpalesPerHit, 0.0001)
		assert.are.equal(2, out.ImpaleMaxExtracted)
		assert.near(out.ImpalesPerHit, out.ImpaleExtractionPotential, 0.0001)
		assert.near(out.TotalDPS - base.TotalDPS, out.ImpaleExtractDPS, 0.001)
	end)

	it("only counts additional applications on hits that can already Impale", function()
		local weapon = new("Item"):Item("New Item\nSlim Mace\nImpaling Hits with this Weapon Impale +1 time")
		build.itemsTab:AddItem(weapon, true)
		build.itemsTab.slots["Weapon 1"]:SetSelItemId(weapon.id)
		input.impaleSource = getImpaleSourceId(groups[2].displaySkillList[1], build.calcsTab.mainEnv)
		assert.are.equal(0, recalculate().ImpaleSourceMagnitude)
		input.customMods = "Critical Hits Impale"
		local out = recalculate()
		assert.are.equal(2, out.ImpaleMaxApplied)
		assert.near(out.MainHand.PhysicalStoredCritAvg * 0.3, out.ImpaleSourceMagnitude, 0.001)
		assert.near(1 - out.MainHand.CritChance / 100, out.ImpalesPerHit, 0.0001)
	end)

	it("does not dilute an Impale with hits from a hand that deals no physical damage", function()
		local off = new("Item"):Item("New Item\nSlim Mace\n100% reduced Physical Damage\nAdds 10 to 20 Fire Damage")
		build.itemsTab:AddItem(off, true)
		build.itemsTab.slots["Weapon 2"]:SetSelItemId(off.id)
		input.customMods = "Never deal Critical Hits\n100% chance to Impale Enemies on Hit with Attacks"
		input.impaleSource = getImpaleSourceId(groups[2].displaySkillList[1], build.calcsTab.mainEnv)
		local out = recalculate()
		assert.are.equal(0, out.OffHand.PhysicalStoredHitAvg)
		assert.is_true(out.OffHand.AverageHit > 0)
		assert.near(out.MainHand.PhysicalStoredHitAvg * 0.3, out.ImpaleSourceMagnitude, 0.001)
	end)

	it("gives no extraction gain or extraction section if all hits are impaling crits", function()
		input.customMods = "Critical Hits Impale\nYour Hits are always Critical Hits"
		local out = recalculate()
		assert.are.equal(100, out.CritChance)
		assert.are.equal(0, out.ImpalesPerHit)
		assert.are.equal(0, out.ImpaleExtractDPS)
		assert.is_falsy((build.calcsTab:CheckFlag({ flag = "impaleExtract" })))
	end)

	it("only allows spells with explicit extraction permission to extract", function()
		build.skillsTab:PasteSocketGroup("Eternal Screams 20/0  1")
		build.mainSocketGroup = #groups
		local base = recalculate(0)
		local out = recalculate(50)
		assert.are.equal("Eternal Screams", build.calcsTab.mainEnv.player.mainSkill.activeEffect.grantedEffect.name)
		assert.near(1.5, out.ImpalesPerHit, 0.0001)
		assert.is_true(out.ImpaleExtractAverageDamage > 0)
		assert.near(out.AverageDamage - base.AverageDamage, out.ImpaleExtractAverageDamage, 0.001)
	end)

	it("respects conditional application on frozen enemies and empowered attacks", function()
		input.customMods = "Hits Impale Frozen Enemies 5 times\nHits with Empowered Attacks Impale"
		assert.are.equal(1, recalculate().ImpalesPerHit)
		input.conditionEnemyFrozen = true
		assert.are.equal(0, recalculate().ImpalesPerHit)
		input.conditionEnemyFrozen = false
		input.conditionEmpowered = true
		assert.are.equal(0, recalculate().ImpalesPerHit)
	end)

	it("prevents Blade Vortex blades from applying or extracting despite global modifiers", function()
		local dagger = new("Item"):Item("New Item\nCinquedea")
		build.itemsTab:AddItem(dagger, true)
		build.itemsTab.slots["Weapon 1"]:SetSelItemId(dagger.id)
		build.skillsTab:PasteSocketGroup("Blade Vortex 20/0  1")
		build.mainSocketGroup = #groups
		groups[#groups].gemList[1].statSet = { BladeVortexPlayer = 2 }
		input.customMods = "Critical Hits Impale"
		local out = recalculate()
		assert.is_true(out.AverageDamage > 0)
		assert.are.equal(0, out.ImpaleSourceDamage)
		assert.are.equal(0, out.ImpalesPerHit)
	end)

	it("recognises Graven Stakes as an application based on monster power", function()
		local bow = new("Item"):Item("New Item\nMakeshift Crossbow")
		build.itemsTab:AddItem(bow, true)
		build.itemsTab.slots["Weapon 1"]:SetSelItemId(bow.id)
		build.skillsTab:PasteSocketGroup("Graven Stakes 20/0  1")
		build.mainSocketGroup = #groups
		local out = recalculate()
		assert.are.equal("GravenStakesPlayer", build.calcsTab.mainEnv.player.mainSkill.activeEffect.grantedEffect.id)
		assert.is_true(out.ImpaleSourceDamage > 0)
		assert.are.equal(0, out.ImpalesPerHit)
		input.impaleSource = getImpaleSourceId(build.calcsTab.mainEnv.player.mainSkill, build.calcsTab.mainEnv)
		build.skillsTab:PasteSocketGroup("Eternal Screams 20/0  1")
		build.mainSocketGroup = #groups
		build.calcsTab.input.skill_number = #groups
		assert.are.equal(20, recalculate().ImpaleMaxApplied)
		input.monsterPower = 3
		input.customMods = "Skills fire 2 additional Projectiles"
		assert.are.equal(5, recalculate().ImpaleMaxApplied)
		local lines = build.calcsTab.calcsEnv.player.breakdown.ImpaleMaxApplied
		assert.matches("3 Monster Power", table.concat(lines, "\n"), nil, true)
	end)

	it("shows the gain from Crush separately from increased damage taken", function()
		input.enemyArmour = 0
		input.conditionEnemyCrushed = true
		input.customMods = "Nearby Enemies take 20% increased Physical Damage"
		local out = recalculate()
		local raw = out.ImpaleSourceMagnitude * out.ImpalesPerHit
		local lines = table.concat(build.calcsTab.mainEnv.player.breakdown.ImpaleExtractAverageDamage, "\n")
		assert.matches(string.format("+%.2f ^8(enemy damage taken", raw * 0.2), lines, nil, true)
		assert.matches(string.format("+%.2f ^8(enemy physical damage reduction", raw * 1.2 * 0.15), lines, nil, true)
		assert.matches("Crushed", lines)
		assert.near(raw * 1.2 * 1.15, out.ImpaleAddedDamage, 0.001)
	end)

	it("scores Bonestorm spell damage and extra extractions equally in both hit DPS reports", function()
		local stats = {}
		for _, stat in ipairs(build.treeTab.powerStatList) do
			stats[stat.label] = stat
		end
		local function score(node, uptime)
			recalculate(uptime)
			local calc, base = build.calcsTab:GetMiscCalculator()
			local modified = calc({ addNodes = { [node] = true } }, false, nil, true)
			local gain = build.calcsTab:CalculatePowerStat(stats["Impale + Hit DPS"], modified, base)
			assert.near(gain, build.calcsTab:CalculatePowerStat(stats["Hit DPS"], modified, base), 0.001)
			assert.near(modified.ImpaleExtractDPS - base.ImpaleExtractDPS, gain, 0.001)
			return gain
		end
		assert.is_true(score(build.spec.nodes[8246], 50) > 0)
		local spell = build.spec.nodes[6008] -- 10% increased Spell Damage
		assert.are.equal(0, score(spell, 0))
		local half, full = score(spell, 50), score(spell, 100)
		assert.is_true(full > 0)
		assert.near(full / 2, half, 0.001)
		local before = build.calcsTab.mainOutput.TotalDPS
		spell.alloc = true
		build.spec.allocNodes[spell.id] = spell
		assert.near(before + full, recalculate().TotalDPS, 0.001)
	end)

	it("only lists skills that can store physical damage before a source is selected", function()
		input.impaleSource = ""
		recalculate()
		build.configTab:UpdateImpaleSourceList()
		local control = build.configTab.varControls.impaleSource
		assert.are.equal(2, #control.list)
		assert.are.equal("Bonestorm", control.list[2].label)
		input.customMods = "100% of Physical Damage Converted to Fire Damage"
		recalculate()
		build.configTab:UpdateImpaleSourceList()
		assert.are.equal(1, #control.list)
		assert.are.equal("None", control.list[1].label)
	end)

	it("allows Poisonburst Arrow to extract but prevents its non-hitting burst from extracting or applying Impale", function()
		local bow = new("Item"):Item("New Item\nCrude Bow")
		build.itemsTab:AddItem(bow, true)
		build.itemsTab.slots["Weapon 1"]:SetSelItemId(bow.id)
		build.skillsTab:PasteSocketGroup("Poisonburst Arrow 10/0  1")
		build.mainSocketGroup = #groups
		local gem = groups[#groups].gemList[1]
		assert.are.equal(1, recalculate().ImpalesPerHit)
		gem.statSet = { PoisonBurstArrowPlayer = 2 }
		local poison = recalculate(0).PoisonDPS
		assert.is_true(poison > 0)
		local burst = recalculate(100)
		assert.are.equal(poison, burst.PoisonDPS)
		assert.are.equal(0, burst.ImpalesPerHit)
		assert.are.equal(0, burst.ImpaleSourceMagnitude)
		input.customMods = "100% chance to Impale Enemies on Hit with Attacks"
		assert.are.equal(0, recalculate().ImpaleSourceDamage)
	end)

	it("allows the same skill to apply on crits and extract on non-crits without feedback", function()
		input.impaleSource = getImpaleSourceId(groups[2].displaySkillList[1], build.calcsTab.mainEnv)
		input.customMods = "Critical Hits Impale\n+10% to critical hit chance"
		local base = recalculate(0)
		assert.are.equal("Rolling Slam", sourceLabel())
		local out = recalculate(100)
		local hand = out.MainHand
		assert.is_true(hand.CritChance > 0 and hand.CritChance < 100)
		assert.near(base.MainHand.PhysicalStoredCritAvg * 0.3, out.ImpaleSourceMagnitude, 0.001)
		assert.are.equal(base.ImpaleSourceMagnitude, out.ImpaleSourceMagnitude)
		assert.near(1 - hand.CritChance / 100, hand.ImpalesPerHit, 0.0001)
		assert.is_true(hand.PhysicalHitAverage > base.MainHand.PhysicalHitAverage)
		assert.are.equal(base.MainHand.PhysicalCritAverage, hand.PhysicalCritAverage)
		input.customMods = "Critical Hits Impale\nNever deal Critical Hits"
		recalculate()
		assert.are.equal("Unavailable (reselect)", sourceLabel())
	end)

	it("excludes hits that can apply Impale or cannot extract it", function()
		input.customMods = "Critical Hits cannot Extract Impale\n+10% to critical hit chance"
		local hand = recalculate().MainHand
		assert.near(1 - hand.CritChance / 100, hand.ImpalesPerHit, 0.0001)
		input.customMods = "100% chance to Impale Enemies on Hit with Attacks"
		assert.are.equal(0, recalculate().ImpaleExtractDPS)
	end)

	it("skips extraction and source calculations for spells", function()
		build.mainSocketGroup = 1
		assert.are.equal(0, recalculate().ImpaleExtractDPS)
		local calc = build.calcsTab:GetMiscCalculator()
		local activeSkill = spy.on(build.calcsTab.calcs, "buildActiveSkill")
		calc({ addNodes = { [build.spec.nodes[6008]] = true } }, false, nil, true)
		activeSkill:revert()
		assert.spy(activeSkill).was_not.called()
	end)

	it("restores the calculation cache on source failure", function()
		recalculate()
		local calcs, cache = build.calcsTab.calcs, GlobalCache.cachedData.CALCULATOR
		local source = stub(calcs, "buildActiveSkill", function() error("Impale source failure", 0) end)
		local ok, err = pcall(calcs.getMiscCalculator, build)
		source:revert()
		local restored = GlobalCache.cachedData.CALCULATOR == cache
		GlobalCache.cachedData.CALCULATOR = cache
		assert.is_false(ok)
		assert.are.equal("Impale source failure", err)
		assert.is_true(restored)
	end)

	it("preserves a renamed source and uptime across save and reload", function()
		assert.are.equal("Bonestorm", sourceLabel())
		local dps = recalculate(37).TotalDPS
		groups[1].label = "Renamed"
		assert.near(dps, recalculate().TotalDPS, 0.001)
		loadBuildFromXML(assert(build:SaveDB("Renamed source")))
		assert.are.equal(37, build.configTab.input.impaleUptime)
		assert.are.equal("Bonestorm", sourceLabel())
		assert.near(dps, build.calcsTab.mainOutput.TotalDPS, 0.001)
	end)

	it("doesn't silently switch to a different copy of Bonestorm", function()
		groups[1].label = "Primary"
		build.skillsTab:PasteSocketGroup("Label: Secondary\nBonestorm 10/0  1")
		build.mainSocketGroup = 2
		recalculate()
		input.impaleSource = getImpaleSourceId(groups[1].displaySkillList[1], build.calcsTab.mainEnv)
		assert.is_true(recalculate().ImpaleExtractDPS > 0)
		assert.matches("Bonestorm (Primary)", sourceLabel(), nil, true)
		local last = #groups
		assert.are.equal("Bonestorm", groups[last].gemList[1].nameSpec)
		groups[1], groups[last] = groups[last], groups[1]
		assert.are.equal(0, recalculate().ImpaleExtractDPS)
		assert.are.equal("Unavailable (reselect)", sourceLabel())
	end)

	it("distinguishes Shrapnel Trap sources and applies the extra extraction only to the primary Freezing Trap explosion", function()
		newBuild()
		build.characterLevel = 90
		build.characterLevelAutoMode = false
		build.configTab.input.customMods = "+100 to Dexterity\n+100 to Intelligence"
		local function equip(base, slot, level)
			local item = new("Item"):Item("Rarity: Rare\nCustom\n"..base.."\nImplicits: 0\nGrants Skill: Level "..level.." Shrapnel Trap")
			build.itemsTab:AddItem(item, true)
			build.itemsTab.slots[slot]:SetSelItemId(item.id)
		end
		-- The original Impale branch predates trap item registration.
		equip(data.weaponTypeInfo.Trap and "Basket Trap" or "Wooden Club", "Weapon 1", 8)
		equip(data.weaponTypeInfo.Trap and "Clay Trap" or "Slim Mace", "Weapon 1 Swap", 10)
		build.skillsTab:PasteSocketGroup("Weapon Set: Set 1\nFreezing Trap 10/0  1")
		build.mainSocketGroup = 1
		build.calcsTab.input.skill_number = 1
		input, groups = build.configTab.input, build.skillsTab.socketGroupList
		recalculate()
		assert.are.equal("None", sourceLabel())
		local control = build.configTab.varControls.impaleSource
		assert.are.equal(3, #control.list)
		assert.are.equal("Set 1 #2 - Shrapnel Trap", control.list[2].label)
		assert.are.equal("Set 2 #3 - Shrapnel Trap", control.list[3].label)
		input.impaleSource = control.list[2].val
		local first = recalculate()
		assert.are.equal(3, first.ImpaleMaxApplied)
		input.impaleSource = control.list[3].val
		local second = recalculate()
		assert.is_true(second.ImpaleSourceMagnitude > first.ImpaleSourceMagnitude and first.ImpaleSourceMagnitude > 0)
		assert.are.equal(4, second.ImpaleMaxApplied)
		assert.are.equal(4, build.calcsTab.calcsOutput.ImpaleMaxApplied)
		assert.are.equal(2, second.ImpalesPerHit)
		assert.matches("Freezing Trap can extract up to 2 Impales per hit", build.configTab.varControls.impaleExtractionLimit.tooltipText(), nil, true)
		assert.matches("Set 2 #3", build.calcsTab.calcsEnv.player.breakdown.ImpaleSourceMagnitude[1])
		assert.are.equal(1, recalculate(50).ImpalesPerHit)
		assert.are.equal(1.5, recalculate(75).ImpalesPerHit)
		local lines = table.concat(build.calcsTab.calcsEnv.player.breakdown.ImpalesPerHit, "\n")
		assert.matches("+ 1.00 ^8(fixed additional extractions)", lines, nil, true)
		assert.matches("= 1.50 ^8(average Impales extracted per landed hit)", lines, nil, true)
		input.enemyArmour = 1000
		input.impaleExtractionLimit = 1
		assert.near(0.45, recalculate(45).ImpalesPerHit, 0.0001)
		assert.are.equal(4, build.calcsTab.calcsOutput.ImpaleMaxApplied)
		lines = table.concat(build.calcsTab.calcsEnv.player.breakdown.ImpalesPerHit, "\n")
		assert.matches("- 1.00 ^8(configured extraction limit)", lines, nil, true)
		local calcs = build.calcsTab.calcsEnv.player
		local physical = calcs.breakdown.MainHand.Physical
		local hand = calcs.output.MainHand
		assert.is_true(hand.PhysicalMin > 0 and hand.PhysicalMin < 1)
		assert.matches(string.format("= %.2f to %.2f", hand.PhysicalMin, hand.PhysicalMax), table.concat(physical, "\n"), nil, true)
		input.impaleUptime = 100
		input.impaleExtractionLimit = nil
		groups[1].gemList[1].statSet = { FreezingTrapPlayer = 2 } -- Small Explosions
		assert.are.equal(1, recalculate().ImpalesPerHit)
		groups[1].mainActiveSkill = 2 -- Ice Fragments
		assert.are.equal(1, recalculate().ImpalesPerHit)
		groups[1].mainActiveSkill = 3 -- Throw
		assert.are.equal(0, recalculate().ImpalesPerHit)
		groups[1].mainActiveSkill = 1
		build.itemsTab.slots["Weapon 1 Swap"]:SetSelItemId(0)
		assert.are.equal(0, recalculate().ImpaleSourceMagnitude)
		assert.are.equal("Unavailable (reselect)", sourceLabel())
	end)

	it("keeps cross-set buffs on the Impale source when choosing a different main skill", function()
		local mace = new("Item"):Item("New Item\nSlim Mace\n+5 to Level of all Minion Skills\nYou can apply +5 Maximum Impales on targets")
		build.itemsTab:AddItem(mace, true)
		build.itemsTab.slots["Weapon 1 Swap"]:SetSelItemId(mace.id)
		build.skillsTab:PasteSocketGroup("Weapon Set: Set 2\nSoul Offering 10/0  1")
		groups[1].set2 = false
		groups[2].set1 = false
		groups[2].includeInFullDPS = true
		build.mainSocketGroup = 2
		local slam = recalculate()
		assert.is_true(slam.ImpaleExtractDPS > 0)
		assert.are.equal(20, slam.ImpaleStacksMax) -- The extra capacity is on the extracting set only.
		local sources = build.calcsTab.mainEnv.player.breakdown.ImpaleStacksMax.modList
		assert.are.equal(1, #sources)
		assert.are.equal("Base", sources[1].mod.source)
		build.mainSocketGroup = 1
		assert.near(slam.TotalDPS, recalculate().FullDPS, 0.001)
	end)

	it("updates Full DPS when the source is supported or disabled", function()
		groups[2].includeInFullDPS = true
		local base = recalculate()
		table.insert(groups[1].gemList, { nameSpec = "Controlled Destruction", level = 1, quality = 0, enabled = true, count = 1, enableGlobal1 = true, enableGlobal2 = true })
		build.skillsTab:ProcessSocketGroup(groups[1])
		local supported = recalculate()
		assert.is_true(supported.ImpaleExtractDPS > base.ImpaleExtractDPS)
		assert.is_true(supported.FullDPS > base.FullDPS)
		groups[1].gemList[1].enabled = false
		assert.near(base.TotalDPS - base.ImpaleExtractDPS, recalculate().FullDPS, 0.001)
	end)

	it("calculates a triggered source without recursion", function()
		build.skillsTab:PasteSocketGroup("Cast on Critical 20/0  1\nBone Cage 20/0  1")
		input.customMods = "+1000 to Spirit\n+10% to critical hit chance\n100% chance to impale on spell hit"
		local trigger = #groups
		groups[trigger].mainActiveSkill = 2
		build.mainSocketGroup = trigger
		assert.is_true(recalculate().SkillTriggerRate > 0)
		local env = build.calcsTab.mainEnv
		assert.are.equal("Bone Cage", env.player.mainSkill.activeEffect.grantedEffect.name)
		input.impaleSource = getImpaleSourceId(env.player.mainSkill, env)
		build.mainSocketGroup = 2
		local dps = recalculate().ImpaleExtractDPS
		assert.are.equal("Bone Cage", sourceLabel())
		assert.is_true(dps > 0)
		assert.near(dps, recalculate().ImpaleExtractDPS, 0.001)
	end)
end)
