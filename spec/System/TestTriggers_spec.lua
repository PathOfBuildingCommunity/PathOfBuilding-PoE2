describe("TestTriggers", function()
	-- Select an active skill within a socket group as the main skill
	local function selectSkill(groupIndex, skillIndex)
		local group = build.skillsTab.socketGroupList[groupIndex]
		build.mainSocketGroup = groupIndex
		build.calcsTab.input.skill_number = groupIndex
		group.mainActiveSkill = skillIndex
		group.mainActiveSkillCalcs = skillIndex
		build.buildFlag = true
		build.modFlag = true
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")
	end

	-- Equipping a weapon inserts a generated default attack group, shifting the indices
	local function groupIndex(label)
		for index, group in ipairs(build.skillsTab.socketGroupList) do
			if group.displayLabel == label then
				return index
			end
		end
	end

	-- The same product reached by a different order of operations
	local function assertNear(expected, actual)
		assert.is_true(math.abs(expected - actual) <= math.abs(expected) * 1e-9,
			("expected %s, got %s"):format(tostring(expected), tostring(actual)))
	end

	-- Equal DPS alone would also pass if the source were calculated twice.
	local function checkSingleSourcePass(source, override)
		-- The report returns a scalar. Keep its actual skill breakdown for the row checks.
		local misc, base = build.calcsTab:GetMiscCalculator()
		local result
		local tab = setmetatable({ miscCalculator = { function(...)
			result = misc(...)
			return result
		end, base } }, common.classes.CalcsTab)
		local calculate, baseline = tab:GetPowerCalculator({ stat = "FullDPS" })
		-- Record passive dependencies once before measuring an individual node.
		assertNear(baseline, calculate({ addNodes = { } }))
		local calcs = build.calcsTab.calcs
		local perform, passes = calcs.perform, 0
		calcs.perform = function(env, ...)
			if env.player.mainSkill.activeEffect.grantedEffect.name == source then
				passes = passes + 1
			end
			return perform(env, ...)
		end
		local ok, score = pcall(calculate, override)
		calcs.perform = perform
		assert(ok, score)
		assertNear(result.FullDPS, score)
		assert.are.equal(1, passes, source)
		return result
	end

	-- 100 Energy per second of base cast time, for skills without added total cast time
	local function energyCost(skillId)
		return 100 * data.skills[skillId].castTime
	end

	local function setConfig(var, value)
		build.configTab.input[var] = value
		build.configTab:BuildModList()
		build.buildFlag = true
		build.modFlag = true
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")
	end

	before_each(function()
		newBuild()
	end)

	teardown(function()
		-- newBuild() takes care of resetting everything in setup()
	end)

	it("charges Plague Bearer from only the strongest poison source and releases a fixed physical hit", function()
		build.itemsTab:CreateDisplayItemFromRaw("New Item\nWarmonger Bow")
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Plague Bearer 20/20  1")
		local nova = build.skillsTab.socketGroupList[1]
		nova.includeInFullDPS = true
		selectSkill(1, 2)
		assert.are.equal("PlagueBearerNovaPlayer", build.calcsTab.mainEnv.player.mainSkill.activeEffect.grantedEffect.id)
		assert.are.equal(0, build.calcsTab.mainOutput.TotalDPS)
		assert.are.equal(0, build.calcsTab.mainOutput.Speed)

		local function addCloud(name, id)
			build.skillsTab:PasteSocketGroup(name .. " 20/0  1")
			local index = #build.skillsTab.socketGroupList
			local group = build.skillsTab.socketGroupList[index]
			group.gemList[1].statSet = { [id] = 2 }
			group.gemList[1].statSetCalcs = { [id] = 2 }
			group.includeInFullDPS = true
			selectSkill(index, 1)
			return build.calcsTab.mainOutput.PoisonDPSUnmitigated
		end
		local gas = addCloud("Gas Arrow", "GasArrowPlayer")
		local regular = addCloud("Poisonburst Arrow", "PoisonBurstArrowPlayer")
		assert.is_true(gas > 0 and regular > 0)
		selectSkill(1, 2)
		local output = build.calcsTab.mainOutput
		local capacity = build.calcsTab.mainEnv.modDB:Sum("BASE", nil, "PlagueBearerMaxDamage")
		assertNear(math.max(gas, regular) * 0.08, output.PlagueBearerStorage)
		assertNear(output.PlagueBearerStorage / capacity, output.Speed)
		assertNear(capacity, output.PhysicalStoredHitMin)
		assert.is_true(output.NecroticPoison and output.PoisonDPS > 0)
		assert.is_true(output.FullDPS > output.TotalDPS + output.PoisonDPS)
		local storage = output.PlagueBearerStorage
		setConfig("customMods", "100% more Damage\nAdds 5000000 to 5000000 Physical Damage to Attacks")
		output = build.calcsTab.mainOutput
		assert.is_true(output.PlagueBearerStorage > storage)
		assert.is_true(output.PlagueBearerChargeTime < output.Time)
		assertNear(1 / data.skills.PlagueBearerNovaPlayer.castTime, output.Speed)
		assertNear(capacity, output.PhysicalStoredHitMax)
		assertNear(capacity, output.PhysicalStoredCritMax)
		setConfig("enemyArmour", 100000)
		output = build.calcsTab.mainOutput
		assertNear(capacity, output.PhysicalStoredHitMax)
		assert.is_true(output.PhysicalHitAverage < capacity)
	end)

	describe("Meta gem Energy", function()
		it("Maximum Energy is 100 per second of base cast time of the socketed skill", function()
			build.skillsTab:PasteSocketGroup("Cast on Dodge 20/0  1\nSpark 20/0  1")
			runCallback("OnFrame")
			selectSkill(1, 2)
			-- Spark has a 0.7 second base cast time and no added total cast time
			assert.are.equals(70, build.calcsTab.mainOutput.MaxEnergy)
		end)

		it("Maximum Energy is the total of every socketed skill", function()
			build.skillsTab:PasteSocketGroup("Cast on Dodge 20/0  1\nComet 20/0  1\nSpark 20/0  1")
			runCallback("OnFrame")
			selectSkill(1, 2)
			assertNear(energyCost("CometPlayer") + energyCost("SparkPlayer"), build.calcsTab.mainOutput.MaxEnergy)
		end)

		it("All socketed skills trigger at the same rate", function()
			build.skillsTab:PasteSocketGroup("Cast on Dodge 20/0  1\nComet 20/0  1\nSpark 20/0  1")
			runCallback("OnFrame")
			selectSkill(1, 2)
			local cometRate = build.calcsTab.mainOutput.SkillTriggerRate
			selectSkill(1, 3)
			assert.are.equals(cometRate, build.calcsTab.mainOutput.SkillTriggerRate)
		end)

		it("only reports a trigger rate cap for skills with a cooldown", function()
			build.skillsTab:PasteSocketGroup("Cast on Dodge 20/0  1\nSpark 20/0  1")
			runCallback("OnFrame")
			selectSkill(1, 2)
			assert.is_nil(build.calcsTab.mainOutput.TriggerRateCap)
		end)

		it("falls back to self-cast for meta gems that are not supported", function()
			build.skillsTab:PasteSocketGroup("Cast on Minion Death 20/0  1\nComet 20/0  1")
			runCallback("OnFrame")
			selectSkill(1, 2)
			local mainSkill = build.calcsTab.mainEnv.player.mainSkill
			assert.is_nil(mainSkill.skillData.triggered)
			assert.are.equals("Cast on Minion Death is not supported yet", mainSkill.infoMessage)
			assert.are.equals("DPS reported assuming Self-Cast", mainSkill.infoMessage2)
		end)

		it("only parses Energy modifiers that apply to meta skills", function()
			local mods = modLib.parseMod("Meta Skills gain 25% increased Energy while on Full Mana")
			assert.are.equals("EnergyGenerated", mods[1].name)
			assert.are.equals(25, mods[1].value)
			for _, line in ipairs({ "Invocated skills have 30% increased Maximum Energy", "25% chance for Trigger skills to refund half of Energy Spent" }) do
				for _, mod in ipairs(modLib.parseMod(line) or {}) do
					assert.are_not.equals("EnergyGenerated", mod.name)
				end
			end
		end)
	end)

	describe("Cast on Dodge", function()
		it("gains 2 Energy per whole metre travelled while dodge rolling", function()
			build.skillsTab:PasteSocketGroup("Cast on Dodge 20/0  1\nSpark 20/0  1")
			runCallback("OnFrame")
			selectSkill(1, 2)
			-- 4.6m base distance rounds down to 4m, 2 Energy each, +57% from gem level 20
			assertNear(2 * 1.57 * 4, build.calcsTab.mainOutput.EnergyPerSecond)
			-- 70 Energy takes 23 metres, carried over between rolls. Energy past the maximum is discarded
			assertNear(4 / 23, build.calcsTab.mainOutput.SkillTriggerRate)
		end)

		it("adds the buff's dodge roll distance from additional quality effects", function()
			build.spec:SelectClass(build.spec.tree.classNameMap.Mercenary)
			for ascendClassId, ascendClass in pairs(build.spec.curClass.classes) do
				if ascendClass.name == "Gemling Legionnaire" then
					build.spec:SelectAscendClass(ascendClassId)
					break
				end
			end
			-- Advanced Thaumaturgy
			local node = build.spec.nodes[14429]
			node.alloc = true
			build.spec.allocNodes[node.id] = node
			build.skillsTab:PasteSocketGroup("Cast on Dodge 20/20  1\nSpark 20/0  1")
			runCallback("OnFrame")
			selectSkill(1, 2)
			-- +1 metre from 20% quality, 5.6m rounds down to 5m
			assertNear(2 * 5 * 1.57, build.calcsTab.mainOutput.EnergyPerSecond)
		end)

		it("rolls continuously, faster with roll speed and action speed", function()
			build.configTab.input.customMods = "25% faster Dodge Roll\n10% increased Action Speed"
			build.configTab:BuildModList()
			build.skillsTab:PasteSocketGroup("Cast on Dodge 20/0  1\nSpark 20/0  1")
			runCallback("OnFrame")
			selectSkill(1, 2)
			-- A 1 second roll, divided by the square root of roll speed and by action speed
			local rollsPerSecond = math.sqrt(1.25) * 1.1
			assertNear(2 * 1.57 * 4 * rollsPerSecond, build.calcsTab.mainOutput.EnergyPerSecond)
			assertNear(4 * rollsPerSecond / 23, build.calcsTab.mainOutput.SkillTriggerRate)
		end)

		it("gains no Energy if you cannot Dodge Roll", function()
			build.configTab.input.customMods = "Cannot Dodge Roll or Sprint"
			build.configTab:BuildModList()
			build.skillsTab:PasteSocketGroup("Cast on Dodge 20/0  1\nSpark 20/0  1")
			runCallback("OnFrame")
			selectSkill(1, 2)
			assert.are.equals("Cast on Dodge gains no Energy from dodge roll metres", build.calcsTab.mainEnv.player.mainSkill.infoMessage)
		end)

		it("does not lose a metre to floating point error", function()
			build.configTab.input.customMods = "+0.1 metres to Dodge Roll distance\n+0.3 metres to Dodge Roll distance"
			build.configTab:BuildModList()
			build.skillsTab:PasteSocketGroup("Cast on Dodge 20/0  1\nSpark 20/0  1")
			runCallback("OnFrame")
			selectSkill(1, 2)
			-- 4.6 + 0.1 + 0.3 sums to 4.999... in floating point
			assertNear(2 * 5 * 1.57, build.calcsTab.mainOutput.EnergyPerSecond)
		end)

		it("scales distance and roll speed with the square root of movement speed", function()
			build.configTab.input.customMods = "44% increased Movement Speed"
			build.configTab:BuildModList()
			build.skillsTab:PasteSocketGroup("Cast on Dodge 20/0  1\nSpark 20/0  1")
			runCallback("OnFrame")
			selectSkill(1, 2)
			-- 4.6m * sqrt(1.44) = 5.52m rounds down to 5m, at sqrt(1.44) rolls per second
			assertNear(2 * 5 * 1.57 * 1.2, build.calcsTab.mainOutput.EnergyPerSecond)
		end)

		it("applies dodge roll distance as if you have Dodge Rolled Recently", function()
			build.configTab.input.customMods = "+1 metre to Dodge Roll distance if you've Dodge Rolled Recently\n+2 metres to Dodge Roll distance if you haven't Dodge Rolled Recently"
			build.configTab:BuildModList()
			build.skillsTab:PasteSocketGroup("Cast on Dodge 20/0  1\nSpark 20/0  1")
			runCallback("OnFrame")
			selectSkill(1, 2)
			-- 4.6m + 1m rounds down to 5m
			assertNear(2 * 5 * 1.57, build.calcsTab.mainOutput.EnergyPerSecond)
		end)

		it("drives the triggered skill's cast rate", function()
			build.skillsTab:PasteSocketGroup("Cast on Dodge 20/0  1\nSpark 20/0  1")
			runCallback("OnFrame")
			selectSkill(1, 2)
			local output = build.calcsTab.mainOutput
			assert.is_true(output.SkillTriggerRate > 0)
			assert.are.equals(output.SkillTriggerRate, output.Speed)
		end)
	end)

	describe("Energy Retention", function()
		-- Cast on Dodge with no added distance gains 4 metres per roll at 3.14 Energy per metre
		local energyPerMetre = 2 * 1.57

		it("refunds half of the triggered skill's Energy cost on 35% of triggers", function()
			build.skillsTab:PasteSocketGroup("Cast on Dodge 20/0  1\nSpark 20/0  1\nEnergy Retention 1/0  1")
			runCallback("OnFrame")
			selectSkill(1, 2)
			-- 70 Energy takes 23 metres, or 12 metres after a refund of 35
			local metres = 0.65 * math.ceil(70 / energyPerMetre) + 0.35 * math.ceil(35 / energyPerMetre)
			assertNear(4 / metres, build.calcsTab.mainOutput.SkillTriggerRate)
		end)

		it("rolls the refund separately for each triggered skill", function()
			build.skillsTab:PasteSocketGroup("Cast on Dodge 20/0  1\nComet 20/0  1\nSpark 20/0  1\nEnergy Retention 1/0  1")
			runCallback("OnFrame")
			selectSkill(1, 2)
			-- Comet and Spark each refund half of their own Energy cost
			local comet, spark = energyCost("CometPlayer"), energyCost("SparkPlayer")
			local metres = 0
			for _, outcome in ipairs({ { 0, 0.65 * 0.65 }, { spark / 2, 0.65 * 0.35 }, { comet / 2, 0.35 * 0.65 }, { (comet + spark) / 2, 0.35 * 0.35 } }) do
				metres = metres + outcome[2] * math.ceil((comet + spark - outcome[1]) / energyPerMetre)
			end
			assertNear(4 / metres, build.calcsTab.mainOutput.SkillTriggerRate)
		end)

		it("supports the item modifiers", function()
			local mods, extra = modLib.parseMod("7% chance for Trigger skills to refund half of Energy Spent")
			assert.is_nil(extra)
			assert.are.equals("EnergyRefundChance", mods[1].name)
			assert.are.equals(7, mods[1].value)
			assert.are.equals(SkillType.Triggers, mods[1][1].skillType)

			build.configTab.input.customMods = "25% chance for Trigger skills to refund half of Energy Spent"
			build.configTab:BuildModList()
			build.skillsTab:PasteSocketGroup("Cast on Dodge 20/0  1\nSpark 20/0  1")
			runCallback("OnFrame")
			selectSkill(1, 2)
			local metres = 0.75 * math.ceil(70 / energyPerMetre) + 0.25 * math.ceil(35 / energyPerMetre)
			assertNear(4 / metres, build.calcsTab.mainOutput.SkillTriggerRate)

			setConfig("customMods", "Trigger skills refund half of Energy spent")
			assertNear(4 / math.ceil(35 / energyPerMetre), build.calcsTab.mainOutput.SkillTriggerRate)
		end)

		it("caps the refund chance at 100%", function()
			build.configTab.input.customMods = "Trigger skills refund half of Energy spent"
			build.configTab:BuildModList()
			build.skillsTab:PasteSocketGroup("Cast on Dodge 20/0  1\nSpark 20/0  1\nEnergy Retention 1/0  1")
			runCallback("OnFrame")
			selectSkill(1, 2)
			assertNear(4 / math.ceil(35 / energyPerMetre), build.calcsTab.mainOutput.SkillTriggerRate)
		end)
	end)

	describe("Cast on Critical", function()
		local function setupCastOnCritical()
			build.skillsTab:PasteSocketGroup("Spark 20/0  1")
			runCallback("OnFrame")
			build.skillsTab:PasteSocketGroup("Cast on Critical 20/0  1\nComet 20/0  1")
			runCallback("OnFrame")
			selectSkill(2, 2)
		end

		it("finds the Critical Hit source and reports it", function()
			setupCastOnCritical()
			assert.are.equals("Cast on Critical's Trigger: Spark", build.calcsTab.mainEnv.player.mainSkill.infoMessage)
			assert.is_true(build.calcsTab.mainOutput.SkillTriggerRate > 0)
		end)

		for _, source in ipairs({ "Spark", "Lightning Arrow" }) do
			it("reuses " .. source .. " for Full DPS and Comet after a passive change", function()
				if source == "Lightning Arrow" then
					build.itemsTab:CreateDisplayItemFromRaw("New Item\nShortbow\nAdds 50 to 100 Lightning Damage")
					build.itemsTab:AddDisplayItem()
					runCallback("OnFrame")
				end
				local groups = build.skillsTab.socketGroupList
				build.skillsTab:PasteSocketGroup(source .. " 20/0  1")
				groups[#groups].includeInFullDPS = true
				build.skillsTab:PasteSocketGroup("Cast on Critical 20/0  1\nComet 20/0  1")
				groups[#groups].includeInFullDPS = true
				selectSkill(#groups, 2)
				assert.are.equal("Cast on Critical's Trigger: " .. source, build.calcsTab.mainEnv.player.mainSkill.infoMessage)

				local ordinary, base = build.calcsTab:GetMiscCalculator()
				local node = build.spec.nodes[630] -- Critical Damage
				local override = { addNodes = { [node] = true } }
				local tested = checkSingleSourcePass(source, override)
				local expected = ordinary(override, true, nil, true)
				assert.is_true(tested.FullDPS > base.FullDPS)
				assertNear(expected.FullDPS, tested.FullDPS)
				assert.are.equal(2, #tested.SkillDPS)
				for i, row in ipairs(expected.SkillDPS) do
					assert.are.equal(row.name, tested.SkillDPS[i].name)
					assertNear(row.dps, tested.SkillDPS[i].dps)
				end
			end)
		end

		it("gains Energy per Monster Power scaled by the hit's share of the Ailment Threshold", function()
			setupCastOnCritical()
			setConfig("monsterPower", 20)
			local output = build.calcsTab.mainOutput

			-- Recreate the source's contribution from its own cached output
			local env = build.calcsTab.mainEnv
			local sourceUUID = env.player.mainSkill.skillData.triggerSourceUUID
			local cached = GlobalCache.cachedData[env.mode][sourceUUID]
			local critDamage = 0
			for _, damageType in ipairs({"Physical", "Lightning", "Cold", "Fire", "Chaos"}) do
				critDamage = critDamage + (cached.Env.player.output[damageType.."StoredCritAvg"] or 0)
			end
			local threshold = build.data.monsterAilmentThresholdTable[env.enemyLevel]
			local critsPerSecond = (cached.HitSpeed or cached.Speed) * cached.CritChance / 100
			-- Energy gains round down to 0.01
			local energyPerCrit = math.floor(20 * critDamage / threshold * 1.57 * 100 + 1e-9) / 100

			assertNear(energyPerCrit * critsPerSecond, output.EnergyPerSecond)
			assertNear(critsPerSecond / math.ceil(energyCost("CometPlayer") / energyPerCrit), output.SkillTriggerRate)
		end)

		it("scales with Monster Power", function()
			setupCastOnCritical()
			setConfig("monsterPower", 200)
			local baseRate = build.calcsTab.mainOutput.SkillTriggerRate
			setConfig("monsterPower", 100)
			assert.is_true(build.calcsTab.mainOutput.SkillTriggerRate < baseRate)
		end)

		it("applies the meta gem's 20% less Damage to socketed skills", function()
			setupCastOnCritical()
			local mainSkill = build.calcsTab.mainEnv.player.mainSkill
			assert.are.equals(0.8, mainSkill.skillModList:More(mainSkill.skillCfg, "Damage"))
		end)

		it("falls back to self-cast when no skill can trigger it", function()
			build.skillsTab:PasteSocketGroup("Cast on Critical 20/0  1\nComet 20/0  1")
			runCallback("OnFrame")
			selectSkill(1, 2)
			local mainSkill = build.calcsTab.mainEnv.player.mainSkill
			assert.is_nil(mainSkill.skillData.triggered)
			assert.are.equals("No Cast on Critical Triggering Skill Found", mainSkill.infoMessage)
			assert.are.equals("DPS reported assuming Self-Cast", mainSkill.infoMessage2)
		end)

		it("never triggers from a source that can't Critically Hit", function()
			build.configTab.input.customMods = "Never deal Critical Hits"
			build.configTab:BuildModList()
			setupCastOnCritical()
			local mainSkill = build.calcsTab.mainEnv.player.mainSkill
			assert.are.equals("Cast on Critical's Trigger: Spark", mainSkill.infoMessage)
			assert.are.equals(0, build.calcsTab.mainOutput.SkillTriggerRate)
			assert.are.equals(0, build.calcsTab.mainOutput.TotalDPS)
		end)

		it("ignores hits from skills used by totems", function()
			build.skillsTab:PasteSocketGroup("Spell Totem 20/0  1\nSpark 20/0  1")
			runCallback("OnFrame")
			build.skillsTab:PasteSocketGroup("Cast on Critical 20/0  1\nComet 20/0  1")
			runCallback("OnFrame")
			selectSkill(2, 2)
			assert.are.equals("No Cast on Critical Triggering Skill Found", build.calcsTab.mainEnv.player.mainSkill.infoMessage)
		end)

		it("counts every hit of the source's DPS multiplier", function()
			setupCastOnCritical()
			local baseEnergy = build.calcsTab.mainOutput.EnergyPerSecond
			build.configTab.input.customMods = "100% more DPS"
			setConfig("monsterPower", nil)
			assertNear(baseEnergy * 2, build.calcsTab.mainOutput.EnergyPerSecond)
		end)
	end)

	describe("Spell on Melee Hit", function()
		local function equipTriggerStaff()
			build.itemsTab:CreateDisplayItemFromRaw([[
				New Item
				Wrapped Quarterstaff
				Adds 200 to 300 Physical Damage
			]])
			build.itemsTab:AddDisplayItem()
			runCallback("OnFrame")
		end

		local function setupThundergodsWrath()
			equipTriggerStaff()
			build.skillsTab:PasteSocketGroup("skillId:MeleeQuarterstaffPlayer Quarterstaff Strike 20/0  1")
			runCallback("OnFrame")
			build.skillsTab:PasteSocketGroup("skillId:MetaCastLightningSpellOnHitPlayer Thundergod's Wrath 20/0  1\nSpark 20/0  1")
			runCallback("OnFrame")
			selectSkill(groupIndex("Thundergod's Wrath, Spark"), 2)
		end

		it("gains Energy from the melee attack that hits", function()
			setupThundergodsWrath()
			assert.are.equals("Thundergod's Wrath's Trigger: Quarterstaff Strike", build.calcsTab.mainEnv.player.mainSkill.infoMessage)
			assert.is_true(build.calcsTab.mainOutput.SkillTriggerRate > 0)
		end)

		it("compares Full DPS passives with a melee source and two triggered spells", function()
			equipTriggerStaff()
			build.skillsTab:PasteSocketGroup("skillId:MeleeQuarterstaffPlayer Quarterstaff Strike 20/0  1")
			build.skillsTab.socketGroupList[#build.skillsTab.socketGroupList].includeInFullDPS = true
			build.skillsTab:PasteSocketGroup("skillId:MetaCastLightningSpellOnHitPlayer Thundergod's Wrath 20/0  1\nSpark 20/0  1\nArc 20/0  1")
			build.skillsTab.socketGroupList[#build.skillsTab.socketGroupList].includeInFullDPS = true
			setConfig("customMods", "Melee Weapon Attacks have Culling Strike")
			selectSkill(groupIndex("Thundergod's Wrath, Spark, Arc"), 2)

			local calcFunc, base = build.calcsTab:GetMiscCalculator()
			local speedNode = build.spec.nodes[4536] -- Quarterstaff Speed
			local cullNode = build.spec.nodes[20467] -- Culling Strike Threshold
			local override = { addNodes = { [speedNode] = true, [cullNode] = true } }
			local options = { fullDPSOnly = true, prepareTriggerHits = true }
			local tested = checkSingleSourcePass("Quarterstaff Strike", override)
			local expected = calcFunc(copyTable(override, true), true, { fullDPSOnly = true })
			local ordinary = calcFunc(override, true, nil, true)

			assert.is_true(base.FullDPS > 0)
			assertNear(ordinary.FullDPS, tested.FullDPS)
			assert.is_true(tested.FullDPS > base.FullDPS)
			assertNear(expected.FullDPS, tested.FullDPS)
			assertNear(expected.FullDotDPS, tested.FullDotDPS)
			assertNear(base.FullDPS, calcFunc({ }, true, options).FullDPS)

			local function skillRows(output)
				local rows = { }
				for _, skill in ipairs(output.SkillDPS) do
					rows[skill.name] = skill
				end
				return rows
			end
			local baseRows = skillRows(base)
			local expectedRows = skillRows(expected)
			local testedRows = skillRows(tested)
			for _, name in ipairs({ "Quarterstaff Strike", "Spark", "Arc", "Full Culling DPS" }) do
				assert.is_true(testedRows[name].dps > baseRows[name].dps, name)
				assertNear(expectedRows[name].dps, testedRows[name].dps)
			end
			assert.is_true(testedRows["Full Culling DPS"].dps / tested.FullDPS > baseRows["Full Culling DPS"].dps / base.FullDPS)
			for _, name in ipairs({ "Spark", "Arc" }) do
				assert.are.equal("Thundergod's Wrath", testedRows[name].trigger)
			end
		end)

		it("gains 3 Energy per Monster Power scaled by the hit's share of the Ailment Threshold", function()
			setupThundergodsWrath()
			setConfig("monsterPower", 20)
			local env = build.calcsTab.mainEnv
			local cached = GlobalCache.cachedData[env.mode][env.player.mainSkill.skillData.triggerSourceUUID]
			local sourceOutput = cached.Env.player.output
			local damage = 0
			for _, damageType in ipairs({"Physical", "Lightning", "Cold", "Fire", "Chaos"}) do
				damage = damage + (sourceOutput.MainHand[damageType.."StoredCombinedAvg"] or 0)
			end
			local threshold = build.data.monsterAilmentThresholdTable[env.enemyLevel]
			local hitsPerSecond = (cached.HitSpeed or cached.Speed) * sourceOutput.HitChance / 100
			local energyPerHit = math.floor(math.min(3 * 20 * damage / threshold, 20) * 1.57 * 100 + 1e-9) / 100
			assertNear(energyPerHit * hitsPerSecond, build.calcsTab.mainOutput.EnergyPerSecond)
			assertNear(hitsPerSecond / math.ceil(70 / energyPerHit), build.calcsTab.mainOutput.SkillTriggerRate)
		end)

		it("caps base Energy per hit at Monster Power", function()
			build.configTab.input.customMods = "100000% more Damage"
			setupThundergodsWrath()
			setConfig("monsterPower", 20)
			local env = build.calcsTab.mainEnv
			local cached = GlobalCache.cachedData[env.mode][env.player.mainSkill.skillData.triggerSourceUUID]
			local sourceOutput = cached.Env.player.output
			assert.is_true(sourceOutput.MainHand.PhysicalStoredCombinedAvg > sourceOutput.EnemyAilmentThreshold)
			local hitsPerSecond = (cached.HitSpeed or cached.Speed) * sourceOutput.HitChance / 100
			assertNear(20 * 1.57 * hitsPerSecond, build.calcsTab.mainOutput.EnergyPerSecond)
		end)

		it("ignores sources that are not melee attacks", function()
			build.skillsTab:PasteSocketGroup("Spark 20/0  1")
			runCallback("OnFrame")
			build.skillsTab:PasteSocketGroup("skillId:MetaCastLightningSpellOnHitPlayer Thundergod's Wrath 20/0  1\nSpark 20/0  1")
			runCallback("OnFrame")
			selectSkill(groupIndex("Thundergod's Wrath, Spark"), 2)
			assert.are.equals("No Thundergod's Wrath Triggering Skill Found", build.calcsTab.mainEnv.player.mainSkill.infoMessage)
		end)
	end)

	describe("Cast on Block", function()
		local function setupCastOnBlock()
			build.itemsTab:CreateDisplayItemFromRaw([[
				New Item
				Effigial Tower Shield
				Quality: 0
			]])
			build.itemsTab:AddDisplayItem()
			runCallback("OnFrame")
			build.skillsTab:PasteSocketGroup("skillId:MetaCastOnBlockPlayer Cast on Block 20/0  1\nSpark 20/0  1")
			runCallback("OnFrame")
			selectSkill(groupIndex("Cast on Block, Spark"), 2)
		end

		it("gains a flat 25 Energy per Block, with no Monster Power term", function()
			setupCastOnBlock()
			setConfig("enemyDamageType", "Melee")
			local output = build.calcsTab.mainOutput
			assert.is_true(output.EffectiveBlockChance > 0)
			-- 25 Energy, +57% from gem level 20, at the default 700ms enemy attack time
			local blockChance = (1 - output.MeleeEvadeChance / 100) * (1 - output.EffectiveAttackDodgeChance / 100) * output.EffectiveBlockChance / 100
			assertNear(25 * 1.57 * (1000 / 700) * blockChance, output.EnergyPerSecond)
		end)

		it("averages Block chance over the enemy's hit types", function()
			setupCastOnBlock()
			local output = build.calcsTab.mainOutput
			local blockChance = 0
			for _, hitType in ipairs({ { "Melee", "Attack", "" }, { "Projectile", "Attack", "Projectile" }, { "Spell", "Spell", "Spell" }, { "SpellProjectile", "Spell", "SpellProjectile" } }) do
				local hitChance = (1 - output[hitType[1] .. "EvadeChance"] / 100) * (1 - output["Effective" .. hitType[2] .. "DodgeChance"] / 100)
				blockChance = blockChance + hitChance * output["Effective" .. hitType[3] .. "BlockChance"] / 100 / 4
			end
			assertNear(25 * 1.57 * (1000 / 700) * blockChance, output.EnergyPerSecond)
		end)

		it("cannot Block hits that are evaded", function()
			setupCastOnBlock()
			setConfig("enemyDamageType", "Melee")
			local baseEnergy = build.calcsTab.mainOutput.EnergyPerSecond
			build.itemsTab:CreateDisplayItemFromRaw([[
				New Item
				Leather Vest
				Quality: 0
				+1000 to Evasion Rating
			]])
			build.itemsTab:AddDisplayItem()
			runCallback("OnFrame")
			selectSkill(groupIndex("Cast on Block, Spark"), 2)
			local evadeChance = build.calcsTab.mainOutput.MeleeEvadeChance
			assert.is_true(evadeChance > 0)
			assertNear(baseEnergy * (1 - evadeChance / 100), build.calcsTab.mainOutput.EnergyPerSecond)
		end)

		it("is unaffected by Monster Power", function()
			setupCastOnBlock()
			setConfig("monsterPower", 20)
			local baseRate = build.calcsTab.mainOutput.SkillTriggerRate
			setConfig("monsterPower", 1)
			assert.are.equals(baseRate, build.calcsTab.mainOutput.SkillTriggerRate)
		end)

		it("scales with how often the enemy attacks", function()
			setupCastOnBlock()
			setConfig("enemySpeed", 700)
			local baseRate = build.calcsTab.mainOutput.SkillTriggerRate
			setConfig("enemySpeed", 350)
			assertNear(baseRate * 2, build.calcsTab.mainOutput.SkillTriggerRate)
		end)

		it("is triggered when defence estimations are skipped", function()
			setupCastOnBlock()
			local output = build.calcsTab:GetMiscCalculator()(nil, false, { skipEHP = true })
			assert.is_true(output.SkillTriggerRate > 0)
			assertNear(build.calcsTab.mainOutput.SkillTriggerRate, output.SkillTriggerRate)
		end)

		it("falls back to self-cast when the enemy attack time is 0", function()
			setupCastOnBlock()
			setConfig("enemySpeed", 0)
			local mainSkill = build.calcsTab.mainEnv.player.mainSkill
			assert.is_nil(mainSkill.skillData.triggered)
			assert.are.equals("Cast on Block gains no Energy from Blocks", mainSkill.infoMessage)
		end)
	end)

	describe("Cast on Charm Use", function()
		it("gains 2 Energy per Charm Charge used", function()
			build.skillsTab:PasteSocketGroup("skillId:MetaCastOnCharmUsePlayer Cast on Charm Use 20/0  1\nSpark 20/0  1")
			runCallback("OnFrame")
			selectSkill(groupIndex("Cast on Charm Use, Spark"), 2)
			setConfig("multiplierCharmChargesUsedPerSecond", 10)
			assertNear(2 * 1.57 * 10, build.calcsTab.mainOutput.EnergyPerSecond)
		end)
	end)

	describe("Cast on Elemental Ailment", function()
		local function setupCastOnElementalAilment(source)
			build.skillsTab:PasteSocketGroup(source .. " 20/0  1")
			runCallback("OnFrame")
			build.skillsTab:PasteSocketGroup("Cast on Elemental Ailment 20/0  1\nComet 20/0  1")
			runCallback("OnFrame")
			selectSkill(2, 2)
		end

		local function sourceData()
			local env = build.calcsTab.mainEnv
			local cached = GlobalCache.cachedData[env.mode][env.player.mainSkill.skillData.triggerSourceUUID]
			local output = cached.Env.player.output
			return output, (cached.HitSpeed or cached.Speed) * output.DpsMultiplier * output.HitChance / 100
		end

		-- Energy gains round down to 0.01, after 57% increased Energy gained at level 20
		local function roundEnergy(energy)
			return math.floor(energy * 1.57 * 100 + 1e-9) / 100
		end

		it("gains 1 Energy per Monster Power on each Shock", function()
			setupCastOnElementalAilment("Spark")
			setConfig("monsterPower", 20)
			assert.are.equals("Cast on Elemental Ailment's Trigger: Spark", build.calcsTab.mainEnv.player.mainSkill.infoMessage)
			local sourceOutput, hitRate = sourceData()
			local shocksPerSecond = hitRate * sourceOutput.ShockChance / 100
			assertNear(roundEnergy(20) * shocksPerSecond, build.calcsTab.mainOutput.EnergyPerSecond)
			assertNear(shocksPerSecond / math.ceil(energyCost("CometPlayer") / roundEnergy(20) - 1e-9), build.calcsTab.mainOutput.SkillTriggerRate)
		end)

		it("scales Ignite Energy by the Ignite's unmitigated damage share of the Ailment Threshold", function()
			setupCastOnElementalAilment("Fireball")
			setConfig("monsterPower", 20)
			local sourceOutput, hitRate = sourceData()
			local energy = roundEnergy(math.min(20 * sourceOutput.IgniteUnmitigatedDamage / sourceOutput.EnemyAilmentThreshold, 20))
			assert.is_true(energy > 0)
			assertNear(energy * hitRate * sourceOutput.IgniteChancePerHit / 100, build.calcsTab.mainOutput.EnergyPerSecond)
		end)

		it("caps base Ignite Energy at Monster Power", function()
			build.configTab.input.customMods = "100000% more Damage"
			setupCastOnElementalAilment("Fireball")
			setConfig("monsterPower", 20)
			local sourceOutput, hitRate = sourceData()
			assert.is_true(sourceOutput.IgniteUnmitigatedDamage > sourceOutput.EnemyAilmentThreshold)
			assertNear(roundEnergy(20) * hitRate * sourceOutput.IgniteChancePerHit / 100, build.calcsTab.mainOutput.EnergyPerSecond)
		end)
		it("discards excess Energy after triggering", function()
			setupCastOnElementalAilment("Spark")
			setConfig("monsterPower", 45)
			local sourceOutput, hitRate = sourceData()
			local shocksPerSecond = hitRate * sourceOutput.ShockChance / 100
			local energy = roundEnergy(45)
			local cometEnergy = energyCost("CometPlayer")
			assert.is_true(energy < cometEnergy and cometEnergy % energy > 0)
			assertNear(shocksPerSecond / math.ceil(cometEnergy / energy - 1e-9), build.calcsTab.mainOutput.SkillTriggerRate)
			setConfig("monsterPower", 200)
			sourceOutput, hitRate = sourceData()
			shocksPerSecond = hitRate * sourceOutput.ShockChance / 100
			assert.is_true(roundEnergy(200) > cometEnergy)
			assertNear(shocksPerSecond, build.calcsTab.mainOutput.SkillTriggerRate)
		end)

		it("ignores enemy resistance for Ignite Energy", function()
			setupCastOnElementalAilment("Fireball")
			local baseEnergy = build.calcsTab.mainOutput.EnergyPerSecond
			setConfig("enemyFireResist", 75)
			assertNear(baseEnergy, build.calcsTab.mainOutput.EnergyPerSecond)
		end)

		it("gains 10 Energy per Monster Power on each Freeze, with stacking Freeze threshold penalties", function()
			build.configTab.input.customMods = "300% increased Freeze Buildup"
			build.configTab:BuildModList()
			setupCastOnElementalAilment("Frostbolt")
			setConfig("enemyLevel", 1)
			local sourceOutput, hitRate = sourceData()
			local buildup = sourceOutput.FreezeBuildupAvg
			local frozenTime = 4 * sourceOutput.FreezeDurationMod
			-- Simulate each hit. Frozen enemies gain no buildup, and each Freeze adds +500% to the threshold for 14 seconds
			local freezes, penalties, total, frozenUntil = { 0 }, { 14 }, 0, frozenTime
			local hit = 0
			while #freezes < 65 do
				hit = hit + 1
				local time = hit / hitRate
				if time >= frozenUntil - 1e-9 then
					local active = 0
					for _, expiry in ipairs(penalties) do
						if expiry > time + 1e-9 then
							active = active + 1
						end
					end
					total = total + buildup / (1 + 5 * active)
					if total >= 100 - 1e-9 then
						total = 0
						frozenUntil = time + frozenTime
						table.insert(freezes, hit)
						table.insert(penalties, time + 14)
					end
				end
			end
			local freezesPerSecond = 32 * hitRate / (freezes[65] - freezes[33])
			-- Freezes come often enough for penalties to stack
			assert.is_true(1 / freezesPerSecond < 14)
			assertNear(roundEnergy(200) * freezesPerSecond, build.calcsTab.mainOutput.EnergyPerSecond)
		end)

		it("needs no extra Freeze buildup once Freeze outlasts the threshold penalty", function()
			setupCastOnElementalAilment("Frostbolt")
			build.configTab.input.customMods = "300% increased Freeze Duration"
			setConfig("enemyLevel", 1)
			local sourceOutput, hitRate = sourceData()
			local frozenTime = 4 * sourceOutput.FreezeDurationMod
			assert.is_true(frozenTime >= 14)
			-- The first hit after the Freeze ends starts building up again
			local hits = math.ceil(frozenTime * hitRate - 1e-9) + math.ceil(100 / sourceOutput.FreezeBuildupAvg - 1e-9) - 1
			assertNear(roundEnergy(200) * hitRate / hits, build.calcsTab.mainOutput.EnergyPerSecond)
		end)

		it("combines every Elemental Ailment the source inflicts", function()
			setupCastOnElementalAilment("Frostbolt")
			local coldOnly = build.calcsTab.mainOutput.EnergyPerSecond
			build.configTab.input.customMods = "Gain 100% of Damage as Extra Lightning Damage"
			setConfig("monsterPower", 20)
			local sourceOutput, hitRate = sourceData()
			assert.is_true(sourceOutput.ShockChance > 0)
			assert.is_true(build.calcsTab.mainOutput.EnergyPerSecond > coldOnly)
		end)
	end)

	describe("Elemental Invocation", function()
		local function setupElementalInvocation(socketed)
			build.skillsTab:PasteSocketGroup("Spark 20/0  1")
			runCallback("OnFrame")
			build.skillsTab:PasteSocketGroup("Elemental Invocation 20/0  1\n" .. socketed)
			runCallback("OnFrame")
			selectSkill(2, 2)
		end

		local function invocationEnergyMult()
			for _, skill in ipairs(build.calcsTab.mainEnv.player.activeSkillList) do
				if skill.activeEffect.grantedEffect.name == "Elemental Invocation" then
					return calcLib.mod(skill.skillModList, skill.skillCfg, "EnergyGenerated")
				end
			end
		end

		it("gains Energy from Elemental Ailments like Cast on Elemental Ailment", function()
			setupElementalInvocation("Comet 20/0  1")
			setConfig("monsterPower", 20)
			assert.are.equals("Elemental Invocation's Trigger: Spark", build.calcsTab.mainEnv.player.mainSkill.infoMessage)
			local env = build.calcsTab.mainEnv
			local cached = GlobalCache.cachedData[env.mode][env.player.mainSkill.skillData.triggerSourceUUID]
			local sourceOutput = cached.Env.player.output
			local shocksPerSecond = (cached.HitSpeed or cached.Speed) * sourceOutput.DpsMultiplier * sourceOutput.HitChance / 100 * sourceOutput.ShockChance / 100
			local energyPerShock = math.floor(20 * invocationEnergyMult() * 100 + 1e-9) / 100
			assertNear(energyPerShock * shocksPerSecond, build.calcsTab.mainOutput.EnergyPerSecond)
		end)

		it("spends the socketed skills' total Energy cost, keeping unspent Energy", function()
			setupElementalInvocation("Comet 20/0  1")
			local output = build.calcsTab.mainOutput
			-- Comet's Energy cost is less than the 500 Elemental Invocation can store
			local cometEnergy = energyCost("CometPlayer")
			assert.is_true(cometEnergy < 500)
			assertNear(cometEnergy, output.MaxEnergy)
			assertNear(output.EnergyPerSecond / cometEnergy, output.SkillTriggerRate)
		end)

		-- More than the 500 Energy Elemental Invocation can store, but within 500 * 1.3 = 650
		local overCapacity = "Comet 20/0  1\nComet 20/0  1\nSpark 20/0  1"
		local function overCapacityEnergy()
			local energy = 2 * energyCost("CometPlayer") + energyCost("SparkPlayer")
			assert.is_true(energy > 500 and energy <= 650)
			return energy
		end

		it("cannot trigger skills costing more Energy than it can store", function()
			setupElementalInvocation(overCapacity)
			overCapacityEnergy()
			local mainSkill = build.calcsTab.mainEnv.player.mainSkill
			assert.is_nil(mainSkill.skillData.triggered)
			assert.are.equals("Elemental Invocation cannot store enough Energy to trigger its socketed skills", mainSkill.infoMessage)
		end)

		it("can store more Energy with increased Maximum Energy", function()
			setupElementalInvocation(overCapacity)
			build.configTab.input.customMods = "Invocated skills have 30% increased Maximum Energy"
			setConfig("monsterPower", 20)
			assert.is_true(build.calcsTab.mainEnv.player.mainSkill.skillData.triggered)
			assertNear(overCapacityEnergy(), build.calcsTab.mainOutput.MaxEnergy)
		end)

		it("can store more Energy with Energy Capacitor", function()
			setupElementalInvocation(overCapacity .. "\nEnergy Capacitor 1/0  1")
			setConfig("monsterPower", 20)
			-- Fits in 500 * 1.8 = 900
			assert.is_true(build.calcsTab.mainEnv.player.mainSkill.skillData.triggered)
			assertNear(overCapacityEnergy(), build.calcsTab.mainOutput.MaxEnergy)
		end)

		it("cannot gain more Energy from one Ailment than it can store", function()
			setupElementalInvocation("Comet 20/0  1")
			setConfig("monsterPower", 1000)
			local env = build.calcsTab.mainEnv
			local cached = GlobalCache.cachedData[env.mode][env.player.mainSkill.skillData.triggerSourceUUID]
			local sourceOutput = cached.Env.player.output
			local shocksPerSecond = (cached.HitSpeed or cached.Speed) * sourceOutput.DpsMultiplier * sourceOutput.HitChance / 100 * sourceOutput.ShockChance / 100
			assert.is_true(1000 * invocationEnergyMult() > 500)
			assertNear(500 * shocksPerSecond, build.calcsTab.mainOutput.EnergyPerSecond)
		end)

		it("triggers at most as many times per use as its stored Energy pays for", function()
			setupElementalInvocation("Comet 20/0  1")
			setConfig("monsterPower", 1000)
			local output = build.calcsTab.mainOutput
			-- As many Comets per use as 500 stored Energy pays for, every 0.2s rounded up to server ticks
			local cooldown = math.ceil(0.2 * data.misc.ServerTickRate) / data.misc.ServerTickRate
			assertNear(math.floor(500 / energyCost("CometPlayer")) / cooldown, output.TriggerRateCap)
			assert.is_true(output.SkillTriggerRate <= output.TriggerRateCap)
		end)

		it("spends less Energy on average with a chance to consume half as much", function()
			setupElementalInvocation("Comet 20/0  1")
			build.configTab.input.customMods = "Invocated Spells have 40% chance to consume half as much Energy"
			setConfig("monsterPower", 20)
			local output = build.calcsTab.mainOutput
			assertNear(output.EnergyPerSecond / (energyCost("CometPlayer") * (1 - 0.4 / 2)), output.SkillTriggerRate)
		end)

		it("does not let other meta gems consume half as much Energy", function()
			build.skillsTab:PasteSocketGroup("Spark 20/0  1")
			runCallback("OnFrame")
			build.skillsTab:PasteSocketGroup("Cast on Elemental Ailment 20/0  1\nComet 20/0  1")
			runCallback("OnFrame")
			setConfig("monsterPower", 20)
			selectSkill(2, 2)
			local triggerRate = build.calcsTab.mainOutput.SkillTriggerRate
			assert.is_true(triggerRate > 0)
			setConfig("customMods", "Invocated Spells have 40% chance to consume half as much Energy")
			assertNear(triggerRate, build.calcsTab.mainOutput.SkillTriggerRate)
		end)
	end)

	local function allocAscendancyNode(className, ascendancyName, nodeId)
		build.spec:SelectClass(build.spec.tree.classNameMap[className])
		for ascendClassId, ascendClass in pairs(build.spec.curClass.classes) do
			if ascendClass.name == ascendancyName then
				build.spec:SelectAscendClass(ascendClassId)
				break
			end
		end
		local node = build.spec.nodes[nodeId]
		node.alloc = true
		build.spec.allocNodes[node.id] = node
	end

	local function selectMainSkillStatSet(groupLabel, index)
		local activeEffect = build.calcsTab.mainEnv.player.mainSkill.activeEffect
		activeEffect.srcInstance.statSet = { [activeEffect.grantedEffect.id] = index }
		activeEffect.srcInstance.statSetCalcs = { [activeEffect.grantedEffect.id] = index }
		selectSkill(groupIndex(groupLabel), 1)
	end

	local function triggerSourceData()
		local env = build.calcsTab.mainEnv
		return GlobalCache.cachedData[env.mode][env.player.mainSkill.skillData.triggerSourceUUID]
	end

	describe("Modifiers for triggered skills", function()
		local function setupElementalInvocation(socketed)
			build.skillsTab:PasteSocketGroup("Spark 20/0  1")
			runCallback("OnFrame")
			build.skillsTab:PasteSocketGroup("Elemental Invocation 20/20  1\nComet 20/0  1" .. (socketed or ""))
			runCallback("OnFrame")
			selectSkill(groupIndex("Elemental Invocation, Comet"), 2)
		end

		local function damageFrom(modType, source)
			local mainSkill = build.calcsTab.mainEnv.player.mainSkill
			for _, value in ipairs(mainSkill.skillModList:Tabulate(modType, mainSkill.skillCfg, "Damage")) do
				if value.mod.source == source then
					return value.mod.value
				end
			end
		end

		it("applies the meta gem's alternate quality damage to the triggered skill", function()
			allocAscendancyNode("Mercenary", "Gemling Legionnaire", 14429)
			setupElementalInvocation()
			assert.are.equals("Comet", build.calcsTab.mainEnv.player.mainSkill.activeEffect.grantedEffect.name)
			-- 1% increased damage of triggered skills per quality
			assert.are.equals(20, damageFrom("INC", "Skill:SupportElementalInvocationPlayer"))
		end)

		it("uses normal quality without the alternate quality effect", function()
			setupElementalInvocation()
			assert.is_nil(damageFrom("INC", "Skill:SupportElementalInvocationPlayer"))
		end)
	end)

	describe("Elemental Expression", function()
		local function setupElementalExpression()
			allocAscendancyNode("Monk", "Invoker", 52448)
			build.itemsTab:CreateDisplayItemFromRaw([[
				New Item
				Wrapped Quarterstaff
				Adds 200 to 300 Physical Damage
			]])
			build.itemsTab:AddDisplayItem()
			runCallback("OnFrame")
			build.skillsTab:PasteSocketGroup("skillId:MeleeQuarterstaffPlayer Quarterstaff Strike 20/0  1")
			runCallback("OnFrame")
			selectSkill(groupIndex("Elemental Expression"), 1)
		end

		local function selectStatSet(index)
			selectMainSkillStatSet("Elemental Expression", index)
		end

		local function sourceData()
			local cached = triggerSourceData()
			return cached.HitSpeed or cached.Speed, cached.CritChance / 100
		end

		it("is triggered by melee Critical Hits", function()
			setupElementalExpression()
			-- Set by the passive's "Trigger Elemental Expression on Melee Critical Hit"
			assert.is_true(build.calcsTab.mainEnv.player.mainSkill.skillData.triggerOnCrit)
			assert.are.equals("Elemental Expression's Trigger: Quarterstaff Strike", build.calcsTab.mainEnv.player.mainSkill.infoMessage)
			assert.is_true(build.calcsTab.mainOutput.SkillTriggerRate > 0)
		end)

		it("ignores sources that are not melee attacks", function()
			setupElementalExpression()
			build.skillsTab:PasteSocketGroup("Spark 20/0  1")
			runCallback("OnFrame")
			local strike = build.skillsTab.socketGroupList[groupIndex("Quarterstaff Strike")]
			strike.enabled = false
			selectSkill(groupIndex("Elemental Expression"), 1)
			assert.are.equals("No Elemental Expression Triggering Skill Found", build.calcsTab.mainEnv.player.mainSkill.infoMessage)
		end)

		it("triggers on the first Critical Hit after its cooldown", function()
			setupElementalExpression()
			local output = build.calcsTab.mainOutput
			local hitRate, critChance = sourceData()
			local interval = 1 / hitRate
			local cooldown = 1 / output.TriggerRateCap
			-- Hits during the cooldown are wasted, then each one has the Critical Hit chance to trigger
			local hitsPerCooldown = math.max(math.ceil(cooldown / interval - 1e-9), 1)
			assertNear(1 / ((hitsPerCooldown - 1 + 1 / critChance) * interval), output.SkillTriggerRate)
		end)

		it("is capped by its cooldown at 100% Critical Hit chance", function()
			build.configTab.input.customMods = "10000% increased Critical Hit Chance\nYour hits can't be Evaded"
			build.configTab:BuildModList()
			setupElementalExpression()
			local output = build.calcsTab.mainOutput
			local hitRate, critChance = sourceData()
			assert.are.equals(1, critChance)
			-- 0.25 second cooldown rounded up to server ticks
			assertNear(1 / (math.ceil(0.25 / 0.033) * 0.033), output.TriggerRateCap)
			assertNear(hitRate / math.ceil(hitRate / output.TriggerRateCap - 1e-9), output.SkillTriggerRate)
			assert.is_true(output.SkillTriggerRate <= output.TriggerRateCap)
		end)

		it("splits triggers between effects by attribute", function()
			build.configTab.input.customMods = "+100 to Strength\n+50 to Dexterity"
			build.configTab:BuildModList()
			setupElementalExpression()
			local totalRate = build.calcsTab.mainOutput.SkillTriggerRate
			local output = build.calcsTab.mainEnv.player.output
			local totalAttributes = output.Str + output.Dex + output.Int
			local shares = { [2] = output.Str, [3] = output.Int, [4] = output.Dex }
			local sum = 0
			for index, attribute in pairs(shares) do
				selectStatSet(index)
				assertNear(totalRate * attribute / totalAttributes, build.calcsTab.mainOutput.SkillTriggerRate)
				assert.is_true(build.calcsTab.mainOutput.TotalDPS > 0)
				sum = sum + build.calcsTab.mainOutput.SkillTriggerRate
			end
			assertNear(totalRate, sum)
		end)
	end)

	describe("Elemental Storm", function()
		local function setupElementalStorm(spell)
			allocAscendancyNode("Sorceress", "Stormweaver", 12882)
			build.skillsTab:PasteSocketGroup(spell .. " 20/0  1")
			runCallback("OnFrame")
			selectSkill(groupIndex("Elemental Storm"), 1)
		end

		it("is triggered by Critical Hits with Spells", function()
			setupElementalStorm("Spark")
			local mainSkill = build.calcsTab.mainEnv.player.mainSkill
			assert.is_true(mainSkill.skillData.triggerOnCrit)
			assert.are.equals("Elemental Storm's Trigger: Spark", mainSkill.infoMessage)
		end)

		it("ignores Spells that deal no Elemental Damage", function()
			setupElementalStorm("Essence Drain")
			assert.are.equals("No Elemental Storm Triggering Skill Found", build.calcsTab.mainEnv.player.mainSkill.infoMessage)
		end)

		it("triggers on the first Critical Hit after its cooldown", function()
			setupElementalStorm("Spark")
			local output = build.calcsTab.mainOutput
			local cached = triggerSourceData()
			local interval = 1 / (cached.HitSpeed or cached.Speed)
			-- 3 second cooldown rounded up to server ticks
			local cooldown = math.ceil(3 / 0.033) * 0.033
			assertNear(1 / cooldown, output.TriggerRateCap)
			local hitsPerCooldown = math.ceil(cooldown / interval - 1e-9)
			assertNear(1 / ((hitsPerCooldown - 1 + 100 / cached.CritChance) * interval), output.SkillTriggerRate)
		end)

		it("applies flat seconds to cooldown", function()
			build.configTab.input.customMods = "Skills have -1 seconds to Cooldown"
			build.configTab:BuildModList()
			setupElementalStorm("Spark")
			local output = build.calcsTab.mainOutput
			assertNear(1 / (math.ceil(2 / 0.033) * 0.033), output.TriggerRateCap)
			assertNear(output.Cooldown, 1 / output.TriggerRateCap)
		end)

		it("averages the chance to not consume the cooldown", function()
			build.configTab.input.customMods = "Skills have 50% chance to not consume a cooldown when used"
			build.configTab:BuildModList()
			setupElementalStorm("Spark")
			local output = build.calcsTab.mainOutput
			local cooldown = math.ceil(3 / 0.033) * 0.033
			assertNear(1 / cooldown, output.TriggerRateCap)
			setConfig("cooldownMode", "AVERAGE")
			output = build.calcsTab.mainOutput
			local cached = triggerSourceData()
			local interval = 1 / (cached.HitSpeed or cached.Speed)
			assertNear(1 / (cooldown * 0.5), output.TriggerRateCap)
			assertNear(cooldown * 0.5, output.EffectiveCooldown)
			-- Only triggers that consume the cooldown waste the hits during it
			local hitsPerCooldown = math.ceil(cooldown / interval - 1e-9)
			assertNear(1 / (((hitsPerCooldown - 1) * 0.5 + 100 / cached.CritChance) * interval), output.SkillTriggerRate)
		end)

		it("scales damage with the number of overlapping storms", function()
			setupElementalStorm("Spark")
			selectMainSkillStatSet("Elemental Storm", 3)
			local output = build.calcsTab.mainOutput
			assertNear(output.SkillTriggerRate * output.Duration, output.TriggerOverlaps)
			assertNear(output.TriggerOverlaps, output.DpsMultiplier)
			assert.is_true(output.TotalDPS > 0)
		end)
	end)

	describe("Hollow Resonance", function()
		local function setupHollowResonance()
			allocAscendancyNode("Monk", "Martial Artist", 17356)
			build.itemsTab:CreateDisplayItemFromRaw([[
				New Item
				Wrapped Quarterstaff
				Adds 200 to 300 Physical Damage
			]])
			build.itemsTab:AddDisplayItem()
			runCallback("OnFrame")
			build.skillsTab:PasteSocketGroup("skillId:MeleeQuarterstaffPlayer Quarterstaff Strike 20/0  1")
			runCallback("OnFrame")
			build.skillsTab:PasteSocketGroup("Spark 20/0  1")
			runCallback("OnFrame")
			selectSkill(groupIndex("Hollow Resonance"), 1)
		end

		it("is triggered by Critical Hits from any other skill", function()
			setupHollowResonance()
			local mainSkill = build.calcsTab.mainEnv.player.mainSkill
			assert.is_truthy(mainSkill.skillData.triggerOnCrit)
			-- Spark crits more often than Quarterstaff Strike, which also misses most of its hits here
			assert.are.equals("Hollow Resonance's Trigger: Spark", mainSkill.infoMessage)
			assert.is_true(build.calcsTab.mainOutput.TotalDPS > 0)
		end)

		it("uses its stored uses to trigger on every Critical Hit up to its cooldown", function()
			setupHollowResonance()
			local output = build.calcsTab.mainOutput
			local cached = triggerSourceData()
			-- Skills that store several uses are not rounded to server ticks
			assertNear(1 / 0.5, output.TriggerRateCap)
			assertNear(math.min(output.TriggerRateCap, (cached.HitSpeed or cached.Speed) * cached.CritChance / 100), output.SkillTriggerRate)
		end)
	end)

	describe("Rain of Blades", function()
		local function setupRainOfBlades(skill, weapon)
			build.itemsTab:CreateDisplayItemFromRaw("New Item\n" .. weapon)
			build.itemsTab:AddDisplayItem()
			runCallback("OnFrame")
			build.skillsTab:PasteSocketGroup(skill .. " 20/0  1")
			runCallback("OnFrame")
			build.skillsTab:PasteSocketGroup("Rain of Blades 20/0  1")
			runCallback("OnFrame")
			selectSkill(groupIndex("Rain of Blades"), 2)
		end

		it("is triggered by Hits with Projectile Attacks up to its cooldown", function()
			setupRainOfBlades("Lightning Arrow", "Shortbow")
			local output = build.calcsTab.mainOutput
			local cached = triggerSourceData()
			assert.is_true(cached.ActiveSkill.skillTypes[SkillType.Projectile] and cached.ActiveSkill.skillTypes[SkillType.Attack])
			-- Skills that store several uses are not rounded to server ticks
			assertNear(1 / 0.3, output.TriggerRateCap)
			assertNear(math.min(output.TriggerRateCap, (cached.HitSpeed or cached.Speed) * cached.HitChance / 100), output.SkillTriggerRate)
			assert.is_true(output.TotalDPS > 0)
		end)

		it("ignores Spells and melee Attacks", function()
			-- The mace's default attack is melee
			setupRainOfBlades("Spark", "Wooden Club")
			assert.are.equals("No Falling Blade Triggering Skill Found", build.calcsTab.mainEnv.player.mainSkill.infoMessage)
		end)
	end)

	describe("Unique item triggers", function()
		local function equipUnique(list, name)
			for _, rawUnique in ipairs(data.uniques[list]) do
				if rawUnique:match("^" .. name) then
					build.itemsTab:CreateDisplayItemFromRaw(rawUnique)
					build.itemsTab:AddDisplayItem()
					runCallback("OnFrame")
					return
				end
			end
		end

		it("Choir of the Storm triggers Lightning Bolt on Critical Hits up to its cooldown", function()
			equipUnique("amulet", "Choir of the Storm")
			build.skillsTab:PasteSocketGroup("Spark 20/0  1")
			runCallback("OnFrame")
			selectSkill(groupIndex("Lightning Bolt"), 1)
			local mainSkill = build.calcsTab.mainEnv.player.mainSkill
			assert.are.equals("UniqueBreachLightningBoltPlayer", mainSkill.activeEffect.grantedEffect.id)
			assert.is_truthy(mainSkill.skillData.triggerOnCrit)
			assert.are.equals("Lightning Bolt's Trigger: Spark", mainSkill.infoMessage)
			local output = build.calcsTab.mainOutput
			local cached = triggerSourceData()
			-- Skills that store several uses are not rounded to server ticks
			assertNear(1 / 0.5, output.TriggerRateCap)
			assertNear(math.min(output.TriggerRateCap, (cached.HitSpeed or cached.Speed) * cached.CritChance / 100), output.SkillTriggerRate)
			assert.is_true(output.TotalDPS > 0)
		end)

		it("Dusk Vigil triggers Ember Fusillade on every Spell cast", function()
			equipUnique("staff", "Dusk Vigil")
			selectSkill(groupIndex("Ember Fusillade"), 1)
			local mainSkill = build.calcsTab.mainEnv.player.mainSkill
			assert.are.equals("UniqueDuskVigilTriggeredBlazingClusterPlayer", mainSkill.activeEffect.grantedEffect.id)
			assert.are.equals("Ember Fusillade's Trigger: Firebolt", mainSkill.infoMessage)
			local output = build.calcsTab.mainOutput
			assertNear(triggerSourceData().Speed, output.SkillTriggerRate)
			assert.is_true(output.TotalDPS > 0)
		end)

		it("Earthbound triggers Spark on killing a Shocked enemy, assuming every Hit kills", function()
			equipUnique("staff", "Earthbound")
			selectSkill(groupIndex("Spark"), 1)
			assert.are.equals("Spark's Trigger: Lightning Bolt", build.calcsTab.mainEnv.player.mainSkill.infoMessage)
			assert.are.equals(0, build.calcsTab.mainOutput.SkillTriggerRate)
			setConfig("conditionEnemyShocked", true)
			local output = build.calcsTab.mainOutput
			assertNear(triggerSourceData().Speed, output.SkillTriggerRate)
			assert.is_true(output.TotalDPS > 0)
		end)
	end)

	describe("Support gem triggers", function()
		-- The supported skill's group, with the support's triggered skill as the second skill
		local function setupSupport(skill, support, weapon, extraGems)
			if weapon then
				build.itemsTab:CreateDisplayItemFromRaw("New Item\n" .. weapon)
				build.itemsTab:AddDisplayItem()
				runCallback("OnFrame")
			end
			build.skillsTab:PasteSocketGroup(skill .. " 20/0  1\n" .. support .. " 20/0  1" .. (extraGems or ""))
			runCallback("OnFrame")
			selectSkill(groupIndex(skill), 2)
		end

		local function livingSkillsInFullDPS()
			local names = { }
			for _, skill in ipairs(build.calcsTab.mainOutput.SkillDPS) do
				if skill.name:match("^Living ") then
					table.insert(names, skill.name)
				end
			end
			return names
		end

		for _, case in ipairs({
			{ "Fireball", "Living Lightning II", "Spell" },
			{ "Wind Blast", "Living Lightning I", "Attack", "Wrapped Quarterstaff" },
		}) do
			it(case[2] .. " only counts the matching Living Bolt in Full DPS when " .. case[1] .. " deals lightning damage", function()
				setupSupport(case[1], case[2], case[4])
				-- An unlinked lightning hit must not enable the bolt.
				build.skillsTab:PasteSocketGroup("Spark 20/0  1")
				local index = groupIndex(case[1])
				build.skillsTab.socketGroupList[index].includeInFullDPS = true
				selectSkill(index, 1)

				assert.same({ }, livingSkillsInFullDPS())
				setConfig("customMods", "Adds 10 to 20 Lightning Damage to " .. case[3] .. "s")
				assert.same({ "Living Bolt (" .. case[3] .. ")" }, livingSkillsInFullDPS())
			end)
		end

		it("ignores bolts granted by a superseded Living Lightning support", function()
			setupSupport("Fireball", "Living Lightning I", nil, "\nLiving Lightning II 1/0  1")
			build.skillsTab.socketGroupList[1].includeInFullDPS = true
			selectSkill(1, 1)
			assert.same({ }, livingSkillsInFullDPS())
			setConfig("customMods", "Adds 10 to 20 Lightning Damage to Spells")
			assert.same({ "Living Bolt (Spell)" }, livingSkillsInFullDPS())
		end)

		it("excludes Living Bolt from Full DPS when the supported spell never triggers", function()
			build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
			build.skillsTab:PasteSocketGroup("Cast on Critical 20/0  1\nSpark 20/0  1\nLiving Lightning II 1/0  1")
			build.skillsTab.socketGroupList[2].includeInFullDPS = true
			selectSkill(2, 2)
			assert.same({ "Living Bolt (Spell)" }, livingSkillsInFullDPS())
			setConfig("customMods", "Never deal Critical Hits")
			assert.are.equals(0, build.calcsTab.mainOutput.SkillTriggerRate)
			assert.are.equals(0, build.calcsTab.mainOutput.FullDPS)
		end)

		for _, case in ipairs({
			{ "Spark", "TriggeredManaFlarePlayer" },
			{ "Wind Blast", "TriggeredManaFlareAttackPlayer", "Wrapped Quarterstaff" },
		}) do
			it("Mana Flare triggers on the first Critical Hit after its cooldown with " .. case[1], function()
				setupSupport(case[1], "Mana Flare", case[3])
				local skill = build.calcsTab.mainEnv.player.mainSkill
				assert.are.equals(case[2], skill.activeEffect.grantedEffect.id)
				assert.are.equals("Mana Flare's Trigger: " .. case[1], skill.infoMessage)
				local output = build.calcsTab.mainOutput
				local cached = triggerSourceData()
				local interval = 1 / (cached.HitSpeed or cached.Speed)
				local hitsPerCooldown = math.max(math.ceil(1 / output.TriggerRateCap / interval - 1e-9), 1)
				assertNear(1 / ((hitsPerCooldown - 1 + 100 / cached.CritChance) * interval), output.SkillTriggerRate)
				assert.is_true(output.FireMinBase > 0)
				assert.are.equals(0, output.PhysicalMinBase)
				setConfig("multiplierCurrentManaPercentage", 50)
				assert.is_true(build.calcsTab.mainOutput.FireMinBase < output.FireMinBase)
			end)
		end

		it("Sevira's Devotion triggers Blood Nova on Attack Hits, dealing damage from current Life", function()
			build.itemsTab:CreateDisplayItemFromRaw("New Item\nCorroded Longsword")
			build.itemsTab:AddDisplayItem()
			runCallback("OnFrame")
			build.skillsTab:PasteSocketGroup("Cyclone 20/0  1\nSevira's Devotion 1/0  1")
			runCallback("OnFrame")
			selectSkill(groupIndex("Cyclone"), 2)
			local skill = build.calcsTab.mainEnv.player.mainSkill
			assert.are.equals("TriggeredBloodNovaPlayer", skill.activeEffect.grantedEffect.id)
			assert.are.equals("Blood Nova's Trigger: Cyclone", skill.infoMessage)
			local output = build.calcsTab.mainOutput
			assert.is_true(output.SkillTriggerRate > 0 and output.SkillTriggerRate <= output.TriggerRateCap)
			local life = build.calcsTab.mainEnv.player.output.LifeUnreserved
			local baseMultiplier = skill.activeEffect.grantedEffectLevel.baseMultiplier
			assertNear(math.ceil(life * 0.25) * baseMultiplier, output.PhysicalMinBase)
			setConfig("multiplierCurrentLifePercentage", 50)
			assertNear(math.ceil(life * 0.5 * 0.25) * baseMultiplier, build.calcsTab.mainOutput.PhysicalMinBase)
		end)

		it("Mana Flare is not triggered by a supported skill that is itself triggered", function()
			build.skillsTab:PasteSocketGroup("Spark 20/0  1")
			runCallback("OnFrame")
			build.skillsTab:PasteSocketGroup("Cast on Critical 20/0  1\nComet 20/0  1\nMana Flare 20/0  1")
			runCallback("OnFrame")
			selectSkill(2, 3)
			assert.are.equals("No Mana Flare Triggering Skill Found", build.calcsTab.mainEnv.player.mainSkill.infoMessage)
		end)

		it("Critical Hit triggers never trigger from Spells that can't Critically Hit", function()
			build.configTab.input.customMods = "Never deal Critical Hits"
			build.configTab:BuildModList()
			allocAscendancyNode("Sorceress", "Stormweaver", 12882)
			setupSupport("Spark", "Mana Flare")
			for _, skill in ipairs({ { "Spark", 2 }, { "Elemental Storm", 1 } }) do
				selectSkill(groupIndex(skill[1]), skill[2])
				assert.is_true(build.calcsTab.mainEnv.player.mainSkill.skillData.triggered)
				assert.are.equals(0, build.calcsTab.mainOutput.SkillTriggerRate)
				assert.are.equals(0, build.calcsTab.mainOutput.TotalDPS)
			end
		end)

		it("ignores skills the support doesn't support", function()
			setupSupport("Spark", "Mana Flare")
			build.skillsTab:PasteSocketGroup("Spark 20/0  1")
			runCallback("OnFrame")
			-- Only Mana Flare is left in the supported group
			build.skillsTab.socketGroupList[1].gemList[1].enabled = false
			selectSkill(1, 1)
			assert.are.equals("No Mana Flare Triggering Skill Found", build.calcsTab.mainEnv.player.mainSkill.infoMessage)
		end)

		for _, case in ipairs({
			{ "Volcanic Eruption", "Boneshatter", "Wooden Club" },
			{ "Fan The Flames I", "Wind Blast", "Wrapped Quarterstaff" },
			{ "Fan The Flames II", "Wind Blast", "Wrapped Quarterstaff" },
		}) do
			it(case[1] .. " only triggers on Hits against Ignited enemies", function()
				setupSupport(case[2], case[1], case[3])
				assert.is_not_nil(build.calcsTab.mainEnv.enemyConditionsUsed.Ignited)
				assert.are.equals(0, build.calcsTab.mainOutput.SkillTriggerRate)
				setConfig("conditionEnemyIgnited", true)
				local output = build.calcsTab.mainOutput
				local cached = triggerSourceData()
				assert.is_true(output.SkillTriggerRate > 0)
				assert.is_true(output.SkillTriggerRate <= math.min(output.TriggerRateCap, (cached.HitSpeed or cached.Speed) * cached.HitChance / 100) + 1e-9)
				assert.is_true(output.TotalDPS > 0)
			end)
		end

		it("uses Gale's hit interval for the spell version of Fan the Flames", function()
			build.skillsTab:PasteSocketGroup("Tornado 20/0  1\nLundara's Gale 1/0  1\nFan The Flames II 1/0  1")
			runCallback("OnFrame")
			selectSkill(1, 3)
			assert.are.equals("TriggeredFanTheFlamesSpellPlayerTwo", build.calcsTab.mainEnv.player.mainSkill.activeEffect.grantedEffect.id)
			assert.are.equals(0, build.calcsTab.mainOutput.SkillTriggerRate)
			setConfig("conditionEnemyIgnited", true)
			assertNear(triggerSourceData().HitSpeed, build.calcsTab.mainOutput.SkillTriggerRate)
			assert.is_true(build.calcsTab.mainOutput.TotalDPS > 0)
		end)

		it("keeps trigger conditions separate when supports share a source", function()
			setupSupport("Wind Blast", "Fan The Flames I", "Wrapped Quarterstaff", "\nMana Flare 1/0  1\nBone Shrapnel 1/0  1")
			setConfig("conditionEnemyIgnited", true)
			local cached = triggerSourceData()
			assertNear((cached.HitSpeed or cached.Speed) * cached.HitChance / 100, build.calcsTab.mainOutput.SkillTriggerRate)
			selectSkill(groupIndex("Wind Blast"), 4)
			assert.are.equals(0, build.calcsTab.mainOutput.SkillTriggerRate)
		end)

		for _, case in ipairs({
			{ "Fiery Death", "Fireball", nil, "conditionEnemyIgnited", 0.6 },
			{ "Frozen Spite", "Ice Strike", "Wrapped Quarterstaff", "conditionEnemyFrozen", 1 },
			{ "Bone Shrapnel", "Spark", nil, "conditionEnemyPinned", 1 },
			{ "Eonyr's Thunder", "Spark", nil, "conditionEnemyElectrocuted", 1 },
		}) do
			it(case[1] .. " triggers on kills, assuming every Hit kills an enemy with the right condition", function()
				setupSupport(case[2], case[1], case[3])
				assert.are.equals(0, build.calcsTab.mainOutput.SkillTriggerRate)
				setConfig(case[4], true)
				local output = build.calcsTab.mainOutput
				local cached = triggerSourceData()
				local hitChance = cached.ActiveSkill.skillTypes[SkillType.Attack] and cached.HitChance / 100 or 1
				assertNear(math.min(output.TriggerRateCap, (cached.HitSpeed or cached.Speed) * hitChance * case[5]), output.SkillTriggerRate)
				assert.is_true(output.TotalDPS > 0)
			end)
		end

		-- Curses and Warcries don't Hit
		for _, case in ipairs({
			{ "Brambleslam", "Rolling Slam" }, { "Crater", "Leap Slam" }, { "Decaying Hex", "Despair" },
			{ "Corrupting Cry I", "Seismic Cry" }, { "Corrupting Cry II", "Seismic Cry" }, { "Paquate's Pact", "Seismic Cry" },
		}) do
			it(case[1] .. " triggers once per use of the supported skill", function()
				setupSupport(case[2], case[1], "Wooden Club")
				local output = build.calcsTab.mainOutput
				assertNear(math.min(output.TriggerRateCap, triggerSourceData().Speed), output.SkillTriggerRate)
			end)
		end

		it("Impending Doom triggers Doom Blast on each supported Curse cast, assuming the Cursed enemy is killed", function()
			setupSupport("Despair", "Impending Doom")
			assert.are.equals("Doom Blast's Trigger: Despair", build.calcsTab.mainEnv.player.mainSkill.infoMessage)
			local output = build.calcsTab.mainOutput
			assertNear(math.min(output.TriggerRateCap, triggerSourceData().Speed), output.SkillTriggerRate)
			assert.is_true(output.TotalDPS > 0)
		end)

		it("Imminent Doom triggers Doom Blast when the supported Curse expires or is replaced", function()
			setupSupport("Despair", "Imminent Doom")
			assert.are.equals("Doom Blast's Trigger: Despair", build.calcsTab.mainEnv.player.mainSkill.infoMessage)
			local cached = triggerSourceData()
			assertNear(1 / cached.Env.player.output.Duration, build.calcsTab.mainOutput.SkillTriggerRate)
			-- Imminent Doom shortens the supported Curse's duration
			assert.is_true(cached.Env.player.output.DurationMod < 1)
			setConfig("doomBlastSource", "replacement")
			assertNear(triggerSourceData().Speed, build.calcsTab.mainOutput.SkillTriggerRate)
			setConfig("curseOverlaps", 3)
			local output = build.calcsTab.mainOutput
			assertNear(math.min(output.TriggerRateCap, triggerSourceData().Speed * 3), output.SkillTriggerRate)
			assert.is_true(output.TotalDPS > 0)
		end)

		it("Imminent Doom triggers Doom Blast once per cast of a Cursed Ground Curse", function()
			build.skillsTab:PasteSocketGroup("Despair 20/0  1\nDoedre's Undoing 1/0  1\nImminent Doom 20/0  1\nSpell Cascade 20/0  1")
			runCallback("OnFrame")
			local index = groupIndex("Despair")
			for i, skill in ipairs(build.skillsTab.socketGroupList[index].displaySkillList) do
				if skill.activeEffect.grantedEffect.id == "DoomBlastPlayerTwo" then
					selectSkill(index, i)
				end
			end
			assert.are.equals("Doom Blast's Trigger: Despair", build.calcsTab.mainEnv.player.mainSkill.infoMessage)
			-- Spell Cascade's side areas replace the Cursed enemy's area, and don't remove the Curse again themselves
			setConfig("curseOverlaps", 3)
			local output = build.calcsTab.mainOutput
			assertNear(math.min(output.TriggerRateCap, triggerSourceData().Speed), output.SkillTriggerRate)
			assert.is_true(output.TotalDPS > 0)
		end)

		it("Imminent Doom triggers Doom Blast when Hexblast detonates the Curse", function()
			build.skillsTab:PasteSocketGroup("Hexblast 20/0  1")
			runCallback("OnFrame")
			setupSupport("Despair", "Imminent Doom")
			setConfig("doomBlastSource", "hexblast")
			local cached = triggerSourceData()
			local curseOutput = cached.Env.player.output
			local hexblastSpeed
			for _, data in pairs(GlobalCache.cachedData[build.calcsTab.mainEnv.mode]) do
				if data.ActiveSkill and data.ActiveSkill.activeEffect.grantedEffect.id == "HexblastPlayer" then
					hexblastSpeed = data.Speed
				end
			end
			local wait = math.max(1 / hexblastSpeed, curseOutput.CurseDelay)
			assertNear(1 / (1 / cached.Speed + wait), build.calcsTab.mainOutput.SkillTriggerRate)
		end)
	end)

	describe("Fake hits", function()
		local function setupMeta(meta)
			build.skillsTab:PasteSocketGroup("Flame Wall 20/0  1")
			runCallback("OnFrame")
			build.skillsTab:PasteSocketGroup(meta .. " 20/0  1\nComet 20/0  1")
			runCallback("OnFrame")
			selectSkill(2, 2)
		end

		it("do not Hit, but still Ignite", function()
			build.skillsTab:PasteSocketGroup("Flame Wall 20/0  1")
			runCallback("OnFrame")
			selectSkill(1, 1)
			local output = build.calcsTab.mainOutput
			assert.are.equals(0, output.AverageHit)
			assert.are.equals(0, output.TotalDPS)
			assert.are.equals(100, output.HitChance)
			assert.is_true(output.IgniteDPS > 0)
		end)

		it("cannot trigger Cast on Critical", function()
			setupMeta("Cast on Critical")
			assert.are.equals("No Cast on Critical Triggering Skill Found", build.calcsTab.mainEnv.player.mainSkill.infoMessage)
		end)

		it("trigger Cast on Elemental Ailment with the source's less Energy generated", function()
			setupMeta("Cast on Elemental Ailment")
			setConfig("monsterPower", 20)
			assert.are.equals("Cast on Elemental Ailment's Trigger: Flame Wall", build.calcsTab.mainEnv.player.mainSkill.infoMessage)
			local cached = triggerSourceData()
			local output = cached.Env.player.output
			local hitRate = (cached.HitSpeed or cached.Speed) * output.DpsMultiplier * output.HitChance / 100
			-- Flame Wall generates 50% less Energy, and the meta gem 57% increased
			local energy = math.floor(20 * output.IgniteUnmitigatedDamage / output.EnemyAilmentThreshold * 0.5 * 1.57 * 100 + 1e-9) / 100
			assert.is_true(energy > 0)
			assertNear(energy * hitRate * output.IgniteChancePerHit / 100, build.calcsTab.mainOutput.EnergyPerSecond)
		end)
	end)

	describe("Weapon sets", function()
		-- Spark as the only Critical Hit source, used in the given weapon sets
		local function setupSets(sparkSet1, sparkSet2)
			build.skillsTab:PasteSocketGroup("Spark 20/0  1")
			runCallback("OnFrame")
			build.skillsTab:PasteSocketGroup("Cast on Critical 20/0  1\nComet 20/0  1")
			runCallback("OnFrame")
			local sparkGroup = build.skillsTab.socketGroupList[groupIndex("Spark")]
			sparkGroup.set1, sparkGroup.set2 = sparkSet1, sparkSet2
			local metaGroup = build.skillsTab.socketGroupList[groupIndex("Cast on Critical, Comet")]
			metaGroup.set1, metaGroup.set2 = true, false
			selectSkill(groupIndex("Cast on Critical, Comet"), 2)
		end

		it("uses sources from the meta gem's weapon set", function()
			setupSets(true, false)
			assert.are.equals("Cast on Critical's Trigger: Spark", build.calcsTab.mainEnv.player.mainSkill.infoMessage)
		end)

		it("uses sources available in both weapon sets", function()
			setupSets(true, true)
			assert.are.equals("Cast on Critical's Trigger: Spark", build.calcsTab.mainEnv.player.mainSkill.infoMessage)
		end)

		it("ignores sources only used in the other weapon set", function()
			setupSets(false, true)
			assert.are.equals("No Cast on Critical Triggering Skill Found", build.calcsTab.mainEnv.player.mainSkill.infoMessage)
		end)
	end)
end)
