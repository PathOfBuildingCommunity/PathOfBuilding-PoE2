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
			assert.matches("1.50", lines[1], nil, true)
			assert.are.equal(string.format("x %.2f%% ^8(uptime)", percent), lines[2])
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
		local last = #groups
		assert.are.equal("Bonestorm", groups[last].gemList[1].nameSpec)
		groups[1], groups[last] = groups[last], groups[1]
		assert.are.equal(0, recalculate().ImpaleExtractDPS)
		assert.are.equal("Unavailable (reselect)", sourceLabel())
	end)

	it("keeps cross-set buffs on the Impale source when choosing a different main skill", function()
		local mace = new("Item"):Item("New Item\nSlim Mace\n+5 to Level of all Minion Skills")
		build.itemsTab:AddItem(mace, true)
		build.itemsTab.slots["Weapon 1 Swap"]:SetSelItemId(mace.id)
		build.skillsTab:PasteSocketGroup("Weapon Set: Set 2\nSoul Offering 10/0  1")
		groups[1].set2 = false
		groups[2].set1 = false
		groups[2].includeInFullDPS = true
		build.mainSocketGroup = 2
		local slam = recalculate()
		assert.is_true(slam.ImpaleExtractDPS > 0)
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
