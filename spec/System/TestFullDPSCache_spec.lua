describe("TestFullDPSCache", function()
	local calcsModule

	before_each(function()
		newBuild()
		calcsModule = LoadModule("Modules/Calcs")
	end)

	-- Two single-skill groups, both included in Full DPS
	local function buildTwoGroups()
		build.skillsTab:PasteSocketGroup("Spark 20/0  1")
		runCallback("OnFrame")
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		runCallback("OnFrame")
		local sparkGroup = build.skillsTab.socketGroupList[1]
		local fireballGroup = build.skillsTab.socketGroupList[2]
		sparkGroup.mainActiveSkill = 1
		fireballGroup.mainActiveSkill = 1
		sparkGroup.includeInFullDPS = true
		fireballGroup.includeInFullDPS = true
		build.mainSocketGroup = 1
		build.buildFlag = true
		runCallback("OnFrame")
		return sparkGroup, fireballGroup
	end

	local function findGem(name)
		for _, gemData in pairs(build.data.gems) do
			if gemData.name == name then
				return gemData
			end
		end
	end

	local function makeGemInstance(gemData, level)
		return {
			level = level or gemData.naturalMaxLevel, quality = 0,
			count = 1, enabled = true, enableGlobal1 = true, enableGlobal2 = true,
			gemId = gemData.id, nameSpec = gemData.name, skillId = gemData.grantedEffectId,
			gemData = gemData,
		}
	end

	-- Run calcFullDPS, optionally with a cache, counting perform passes per skill name
	local function runFullDPS(cache, counts)
		local realPerform = calcsModule.perform
		if counts then
			calcsModule.perform = function(env, ...)
				realPerform(env, ...)
				if env.player and env.player.mainSkill then
					local name = env.player.mainSkill.activeEffect.grantedEffect.name
					counts[name] = (counts[name] or 0) + 1
				end
			end
		end
		local result = calcsModule.calcFullDPS(build, "CALCULATOR", {}, cache and { fullDPSCache = cache } or {})
		calcsModule.perform = realPerform
		return result
	end

	-- Capture a base cache, then evaluate one candidate gem socketed into the group,
	-- returning the cached-path result, per-skill perform counts, and a fresh result
	local function evaluateGem(group, gemData, level)
		local store = { }
		runFullDPS({ store = store, capture = true })
		local slotIndex = #group.gemList + 1
		group.gemList[slotIndex] = makeGemInstance(gemData, level)
		local counts = { }
		local cachedResult = runFullDPS({ store = store }, counts)
		local freshResult = runFullDPS(nil)
		group.gemList[slotIndex] = nil
		return cachedResult, counts, freshResult
	end

	local function assertClose(expected, actual, label)
		local diff = math.abs((expected or 0) - (actual or 0))
		local scale = math.max(math.abs(expected or 0), math.abs(actual or 0), 1)
		assert.is_true(diff <= scale * 1e-9, (label or "value") .. ": expected " .. tostring(expected) .. ", got " .. tostring(actual))
	end

	it("uses the previewed notable count for every skill in Full DPS", function()
		buildTwoGroups()
		build.configTab.input.customMods = "100% increased Spell Damage per Allocated Notable Passive Skill"
		build.configTab:BuildModList()
		local node = build.spec.nodes[16820] -- Heart of the Brave
		build.spec:AllocNode(node)
		build.buildFlag = true
		runCallback("OnFrame")

		local calcFunc, allocated = build.calcsTab:GetMiscCalculator()
		local removed = calcFunc({ removeNodes = { [node] = true } }, true, { fullDPSOnly = true })
		build.spec:DeallocNode(node)
		build.buildFlag = true
		runCallback("OnFrame")

		local preview, unallocated = build.calcsTab:GetMiscCalculator()
		assert.is_true(allocated.FullDPS > unallocated.FullDPS)
		assertClose(unallocated.FullDPS, removed.FullDPS, "remove notable")
		assertClose(allocated.FullDPS, preview({ addNodes = { [node] = true } }).FullDPS, "add notable")
	end)

	it("returns identical results from the cached path and a fresh calculation", function()
		local sparkGroup = buildTwoGroups()
		for _, gemName in ipairs({ "Controlled Destruction", "Fire Exposure", "Purity of Fire", "Bleed II" }) do
			local gemData = findGem(gemName)
			assert.is_true(gemData ~= nil, "gem not found: " .. gemName)
			local cachedResult, _, freshResult = evaluateGem(sparkGroup, gemData)
			assertClose(freshResult.combinedDPS, cachedResult.combinedDPS, gemName .. " combinedDPS")
			assertClose(freshResult.TotalDotDPS, cachedResult.TotalDotDPS, gemName .. " TotalDotDPS")
		end
	end)

	it("reuses the other skill's result for a local support", function()
		local sparkGroup = buildTwoGroups()
		local _, counts = evaluateGem(sparkGroup, findGem("Controlled Destruction"))
		assert.is_true((counts["Spark"] or 0) >= 1, "Spark should be recalculated")
		assert.is_true(counts["Fireball"] == nil, "Fireball should be served from the cache")
	end)

	it("recalculates other skills when the support can inflict exposure", function()
		local sparkGroup = buildTwoGroups()
		local _, counts = evaluateGem(sparkGroup, findGem("Fire Exposure"))
		assert.is_true((counts["Spark"] or 0) >= 1, "Spark should be recalculated")
		assert.is_true((counts["Fireball"] or 0) >= 1, "Fireball must be recalculated when exposure enters the build")
	end)

	it("recalculates other skills when the support changes the buff surface", function()
		local sparkGroup = buildTwoGroups()
		local _, counts = evaluateGem(sparkGroup, findGem("Purity of Fire"))
		assert.is_true((counts["Fireball"] or 0) >= 1, "Fireball must be recalculated when a buff/aura is granted")
	end)

	it("tracks gems socketed in a Squire", function()
		local mace = new("Item"):Item("Rarity: RARE\nTest\nWooden Club\nAdds 20 to 30 Physical Damage")
		build.itemsTab:AddItem(mace, true)
		local gear = build.itemsTab:NewItemSet(2, "Squire")
		gear["Weapon 1"].selItemId = mace.id
		local sparkGroup = buildTwoGroups()
		build.skillsTab:PasteSocketGroup("skillId:SquireCompanionPlayer Summon Squire 19/0  1\nEarthquake 12/0  1")
		local squireGroup = build.skillsTab.socketGroupList[3]
		squireGroup.gemList[1].skillMinionItemSet = gear.id
		squireGroup.includeInFullDPS = true
		build.buildFlag = true
		runCallback("OnFrame")
		local baseDPS = runFullDPS(nil).combinedDPS

		-- Supports for the Squire's attacks only affect the Squire
		local cachedResult, counts, freshResult = evaluateGem(squireGroup, findGem("Heavy Swing"))
		assert.is_true(freshResult.combinedDPS > baseDPS)
		assertClose(freshResult.combinedDPS, cachedResult.combinedDPS, "Heavy Swing combinedDPS")
		assert.is_nil(counts["Spark"])

		-- The Squire's marks also affect the player's skills
		cachedResult, counts, freshResult = evaluateGem(squireGroup, findGem("Sniper's Mark"))
		assertClose(freshResult.combinedDPS, cachedResult.combinedDPS, "Sniper's Mark combinedDPS")
		assert.is_true((counts["Spark"] or 0) >= 1)

		-- Gems in other groups don't recalculate the Squire
		cachedResult, counts, freshResult = evaluateGem(sparkGroup, findGem("Controlled Destruction"))
		assertClose(freshResult.combinedDPS, cachedResult.combinedDPS, "Controlled Destruction combinedDPS")
		assert.is_nil(counts["Summon Squire"])
	end)

	it("caches skills whose supports rebuild level-scaled mods each pass (Minion Mastery)", function()
		local sparkGroup = buildTwoGroups()
		build.skillsTab:PasteSocketGroup("Skeletal Sniper 20/0  1")
		runCallback("OnFrame")
		local sniperGroup = build.skillsTab.socketGroupList[3]
		sniperGroup.mainActiveSkill = 1
		sniperGroup.includeInFullDPS = true
		local masteryData = findGem("Minion Mastery")
		assert.is_true(masteryData ~= nil, "Minion Mastery gem not found")
		table.insert(sniperGroup.gemList, makeGemInstance(masteryData))
		build.buildFlag = true
		runCallback("OnFrame")
		-- The GemSupportLevel mod granted by Minion Mastery is reconstructed every initEnv;
		-- the structural comparator must still recognise the sniper's inputs as unchanged
		local cachedResult, counts, freshResult = evaluateGem(sparkGroup, findGem("Controlled Destruction"))
		assert.is_true(counts["Skeletal Sniper"] == nil, "Skeletal Sniper should be served from the cache despite Minion Mastery")
		assertClose(freshResult.combinedDPS, cachedResult.combinedDPS, "combinedDPS with Minion Mastery in build")
	end)

	it("candidate gem level changes the cached-path result like a fresh one", function()
		local sparkGroup = buildTwoGroups()
		local gemData = findGem("Controlled Destruction")
		local cachedLow, _, freshLow = evaluateGem(sparkGroup, gemData, 1)
		assertClose(freshLow.combinedDPS, cachedLow.combinedDPS, "combinedDPS at level 1")
		local cachedHigh, _, freshHigh = evaluateGem(sparkGroup, gemData)
		assertClose(freshHigh.combinedDPS, cachedHigh.combinedDPS, "combinedDPS at max level")
	end)

	it("end to end: the misc calculator fast path matches the slow path", function()
		local sparkGroup = buildTwoGroups()
		local calcFunc = build.calcsTab:GetMiscCalculator()
		local fastOpts = { nodeAlloc = true, requirementsItems = true, requirementsGems = true, skipEHP = true, fullDPSOnly = true }
		for _, gemName in ipairs({ "Controlled Destruction", "Fire Exposure" }) do
			local gemData = findGem(gemName)
			local slotIndex = #sparkGroup.gemList + 1
			sparkGroup.gemList[slotIndex] = makeGemInstance(gemData)
			local slow = calcFunc(nil, true)
			local slowFullDPS, slowDot = slow.FullDPS, slow.FullDotDPS
			local fast = calcFunc(nil, true, fastOpts)
			sparkGroup.gemList[slotIndex] = nil
			assertClose(slowFullDPS, fast.FullDPS, gemName .. " FullDPS")
			assertClose(slowDot, fast.FullDotDPS, gemName .. " FullDotDPS")
		end
	end)

	it("keeps Hollow Palm Technique active for later attacks in Full DPS", function()
		build.spec:AllocNode(build.spec.nodes[64601]) -- Hollow Palm Technique
		build.itemsTab:AddItem(new("Item"):Item("Rarity: Normal\nWayfarer Jacket"))
		build.skillsTab:PasteSocketGroup("skillId:MeleeQuarterstaffPlayer Quarterstaff Strike 20/0  1")
		build.skillsTab:PasteSocketGroup("Ice Strike 20/0  1")
		build.skillsTab.socketGroupList[1].includeInFullDPS = true
		build.skillsTab.socketGroupList[2].includeInFullDPS = true
		build.mainSocketGroup = 2
		build.buildFlag = true
		runCallback("OnFrame")

		local output = build.calcsTab.mainOutput
		assert.are.equal("Ice Strike", output.SkillDPS[2].name)
		assertClose(output.TotalDPS, output.SkillDPS[2].dps, "Ice Strike DPS")
	end)

	it("recalculates skills triggered by other skills", function()
		local sparkGroup = buildTwoGroups()
		build.spec:SelectClass(build.spec.tree.classNameMap["Monk"])
		for ascendClassId, ascendClass in pairs(build.spec.curClass.classes) do
			if ascendClass.name == "Martial Artist" then
				build.spec:SelectAscendClass(ascendClassId)
			end
		end
		local node = build.spec.nodes[17356]
		node.alloc = true
		build.spec.allocNodes[node.id] = node
		build.buildFlag = true
		runCallback("OnFrame")
		for _, group in ipairs(build.skillsTab.socketGroupList) do
			if group.displayLabel == "Hollow Resonance" then
				group.includeInFullDPS = true
			end
		end
		build.buildFlag = true
		runCallback("OnFrame")
		local cachedResult, counts, freshResult = evaluateGem(sparkGroup, findGem("Controlled Destruction"))
		assert.is_true((counts["Hollow Resonance"] or 0) >= 1, "Hollow Resonance depends on Spark's Critical Hits")
		assertClose(freshResult.combinedDPS, cachedResult.combinedDPS, "combinedDPS with Hollow Resonance")
	end)

	it("a stale cache is not reused after the build changes when recaptured", function()
		local sparkGroup, fireballGroup = buildTwoGroups()
		local gemData = findGem("Controlled Destruction")
		local before = evaluateGem(sparkGroup, gemData)
		-- change the other group's gem and re-evaluate; evaluateGem recaptures its own base,
		-- mirroring the calculator closure being rebuilt on every build change
		fireballGroup.gemList[1].level = 1
		build.buildFlag = true
		runCallback("OnFrame")
		local cachedResult, _, freshResult = evaluateGem(sparkGroup, gemData)
		assertClose(freshResult.combinedDPS, cachedResult.combinedDPS, "combinedDPS after build change")
		assert.is_true(math.abs(before.combinedDPS - cachedResult.combinedDPS) > 1e-6, "expected combinedDPS to change after lowering Fireball's level")
	end)
end)
