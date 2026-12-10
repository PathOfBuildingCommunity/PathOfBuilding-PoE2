local AutoAttribute = require("Modules.AutoAttribute")

-- Helper: BFS from currently allocated nodes to find up to `count` reachable unallocated attribute nodes
local function findReachableAttributeNodes(spec, count)
	local found = { }
	local seen = { }
	local queue = { }
	local head = 1
	for id, node in pairs(spec.allocNodes) do
		seen[id] = true
		table.insert(queue, node)
	end
	while queue[head] and #found < count do
		local cur = queue[head]
		head = head + 1
		if cur.linked then
			local linked = { }
			for _, other in ipairs(cur.linked) do
				table.insert(linked, other)
			end
			table.sort(linked, function(a, b) return a.id < b.id end)
			for _, other in ipairs(linked) do
				if not seen[other.id] and not other.ascendancyName and other.type ~= "ClassStart" and other.type ~= "AscendClassStart" and other.type ~= "Mastery" then
					seen[other.id] = true
					if other.isAttribute and not other.alloc and other.path then
						table.insert(found, other)
						if #found >= count then
							break
						end
					end
					table.insert(queue, other)
				end
			end
		end
	end
	return found
end

-- Helper: allocate a path of connected attribute nodes by picking the closest unallocated attribute node repeatedly
local function allocNextAttributeNodes(spec, count, allocMode)
	local allocated = { }
	spec.allocMode = allocMode or 0
	for _ = 1, count do
		local candidates = findReachableAttributeNodes(spec, 12)
		local best = nil
		for _, node in ipairs(candidates) do
			if node.path and (not best or #node.path < #best.path or (#node.path == #best.path and node.id < best.id)) then
				best = node
			end
		end
		assert.is_not_nil(best)
		spec:AllocNode(best)
		table.insert(allocated, best)
		spec.build.buildFlag = true
		runCallback("OnFrame")
	end
	return allocated
end

describe("TestAutoAttribute", function()
	before_each(function()
		newBuild()
		runCallback("OnFrame")
	end)

	it("allocates attributes according to manual weights", function()
		local configs = AutoAttribute.CreateDefaultConfigs()
		configs[1].enabled = true
		configs[1].str.weight = 0
		configs[1].dex.weight = 0
		configs[1].int.weight = 10
		build.spec.autoAttributeConfigs = configs

		local nodes = allocNextAttributeNodes(build.spec, 3, 0)
		for _, node in ipairs(nodes) do
			assert.are.equals("Intelligence", build.spec.nodes[node.id].dn)
		end
	end)

	it("respects max value caps and redistributes remaining nodes", function()
		local configs = AutoAttribute.CreateDefaultConfigs()
		configs[1].enabled = true
		configs[1].str.weight = 100
		configs[1].str.max = build.calcsTab.mainOutput.Str
		configs[1].str.useMaxVal = true
		configs[1].dex.weight = 10
		configs[1].int.weight = 0
		build.spec.autoAttributeConfigs = configs

		local nodes = allocNextAttributeNodes(build.spec, 2, 0)
		for _, node in ipairs(nodes) do
			assert.are.equals("Dexterity", build.spec.nodes[node.id].dn)
		end
	end)

	it("satisfies largest requirement deficit first, respects manual max over req, then uses configured weights", function()
		local configs = AutoAttribute.CreateDefaultConfigs()
		configs[1].enabled = true
		configs[1].useAttrReq = true
		configs[1].str.weight = 2
		configs[1].dex.weight = 1
		configs[1].int.weight = 0
		build.spec.autoAttributeConfigs = configs

		local strNow = build.calcsTab.mainOutput.Str
		local dexNow = build.calcsTab.mainOutput.Dex
		local intNow = build.calcsTab.mainOutput.Int

		-- Mock env with requirements: Str +5, Dex +40, Int +0 -> Dex has largest deficit
		local mockEnv = {
			player = {
				modDB = build.calcsTab.mainEnv.player.modDB,
				output = { ReqStr = strNow + 5, ReqDex = dexNow + 40, ReqInt = intNow },
			},
			itemModDB = build.calcsTab.mainEnv.itemModDB,
			build = build,
		}
		assert.are.equals("dex", AutoAttribute.GetAutoAttribute(configs[1], mockEnv))

		-- Int has largest deficit (+50) even though Int weight is 0 -> Int must still be chosen first
		mockEnv.player.output = { ReqStr = strNow + 10, ReqDex = dexNow + 20, ReqInt = intNow + 50 }
		assert.are.equals("int", AutoAttribute.GetAutoAttribute(configs[1], mockEnv))

		-- Manual Max Value supersedes requirements: cap Int at current total -> next largest deficit (Dex) is chosen
		configs[1].int.max = intNow
		configs[1].int.useMaxVal = true
		assert.are.equals("dex", AutoAttribute.GetAutoAttribute(configs[1], mockEnv))
		configs[1].int.useMaxVal = false

		-- Once all requirements are met, falls through to configured weights (2/1/0 -> Str)
		mockEnv.player.output = { ReqStr = strNow, ReqDex = dexNow, ReqInt = intNow }
		local equalCache = {
			str = { total = strNow + 20, base = strNow + 20, mult = 1 },
			dex = { total = dexNow + 20, base = dexNow + 20, mult = 1 },
			int = { total = intNow + 20, base = intNow + 20, mult = 1 },
		}
		assert.are.equals("str", AutoAttribute.GetAutoAttribute(configs[1], mockEnv, equalCache))
	end)

	it("supports ignoring equipment mods and jewel mods independently", function()
		-- Equip a ring granting +100 Strength
		build.itemsTab:CreateDisplayItemFromRaw([[
			Rarity: Rare
			Test Strength Ring
			Iron Ring
			+100 to Strength
		]])
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")

		-- Inject a synthetic jewel item + mod into env to test independent equipment vs jewel filtering
		local env = build.calcsTab.mainEnv
		local jewelId = 999999
		build.itemsTab.items[jewelId] = { id = jewelId, type = "Jewel", name = "Test Dex Jewel" }
		local jewelMod = modLib.createMod("Dex", "BASE", 50, "Item:" .. jewelId .. ":Test Dex Jewel")
		env.itemModDB:AddMod(jewelMod)
		env.player.modDB:AddMod(jewelMod)

		local baseCache = AutoAttribute.InitAutoAttributePlayerCache(env, { ignoreEquipmentMods = false, ignoreJewelMods = false })
		local ignoreEquipCache = AutoAttribute.InitAutoAttributePlayerCache(env, { ignoreEquipmentMods = true, ignoreJewelMods = false })
		local ignoreJewelCache = AutoAttribute.InitAutoAttributePlayerCache(env, { ignoreEquipmentMods = false, ignoreJewelMods = true })
		local ignoreBothCache = AutoAttribute.InitAutoAttributePlayerCache(env, { ignoreEquipmentMods = true, ignoreJewelMods = true })

		-- Ignoring equipment removes the +100 Str ring but keeps the +50 Dex jewel
		assert.is_true(baseCache.str.total >= ignoreEquipCache.str.total + 100)
		assert.are.equals(baseCache.dex.total, ignoreEquipCache.dex.total)

		-- Ignoring jewels removes the +50 Dex jewel but keeps the +100 Str ring
		assert.are.equals(baseCache.str.total, ignoreJewelCache.str.total)
		assert.is_true(baseCache.dex.total >= ignoreJewelCache.dex.total + 50)

		-- Ignoring both removes both
		assert.is_true(baseCache.str.total >= ignoreBothCache.str.total + 100)
		assert.is_true(baseCache.dex.total >= ignoreBothCache.dex.total + 50)

		-- Clean up synthetic jewel
		build.itemsTab.items[jewelId] = nil
	end)

	it("does not overwrite already-allocated attribute nodes when promoting a weapon-set branch", function()
		local spec = build.spec
		-- Allocate the closest reachable attribute node in Weapon Set 1 manually as Intelligence (index 3)
		local candidates = findReachableAttributeNodes(spec, 6)
		local firstAttr = candidates[1]
		assert.is_not_nil(firstAttr)

		spec.allocMode = 1
		spec.attributeIndex = 3
		spec:AllocNode(firstAttr, nil, true)
		runCallback("OnFrame")
		assert.are.equals(1, spec.nodes[firstAttr.id].allocMode)
		assert.are.equals("Intelligence", spec.nodes[firstAttr.id].dn)

		-- Pick an unallocated neighbor connected via firstAttr
		local secondNode = nil
		for _, nextNode in ipairs(firstAttr.linked) do
			if not nextNode.alloc and not nextNode.ascendancyName and nextNode.type ~= "ClassStart" and nextNode.type ~= "Mastery" and nextNode.path and nextNode.pathRoot == firstAttr then
				secondNode = nextNode
				break
			end
		end
		assert.is_not_nil(secondNode)

		-- Enable auto-attribute configured strictly for Strength
		local configs = AutoAttribute.CreateDefaultConfigs()
		configs[1].enabled = true
		configs[1].str.weight = 100
		configs[1].dex.weight = 0
		configs[1].int.weight = 0
		spec.autoAttributeConfigs = configs

		-- Promote the branch to normal (allocMode = 0) by allocating secondNode
		spec.allocMode = 0
		spec:AllocNode(secondNode)
		runCallback("OnFrame")

		-- firstAttr is promoted to allocMode 0, but MUST keep Intelligence (not be overwritten to Strength)
		assert.are.equals(0, spec.nodes[firstAttr.id].allocMode)
		assert.are.equals("Intelligence", spec.nodes[firstAttr.id].dn)
	end)

	it("supports Set N Only vs Shared + Set N reallocation and skips non-Str/Dex/Int attribute nodes", function()
		local spec = build.spec
		-- Allocate 2 shared nodes (allocMode 0) as Strength and 1 Set 2 node (allocMode 2) as Strength
		spec.attributeIndex = 1
		local sharedNodes = allocNextAttributeNodes(spec, 2, 0)
		local set2Nodes = allocNextAttributeNodes(spec, 1, 2)
		assert.are.equals(0, spec.nodes[sharedNodes[1].id].allocMode)
		assert.are.equals(0, spec.nodes[sharedNodes[2].id].allocMode)
		assert.are.equals(2, spec.nodes[set2Nodes[1].id].allocMode)

		assert.is_true(AutoAttribute.HasWeaponSetAttributeNodes(spec, 2))
		assert.is_false(AutoAttribute.HasWeaponSetAttributeNodes(spec, 1))

		-- Configure Set 2 to prefer Intelligence exclusively
		local configs = AutoAttribute.CreateDefaultConfigs()
		configs[2].enabled = true
		configs[2].str.weight = 0
		configs[2].dex.weight = 0
		configs[2].int.weight = 100
		spec.autoAttributeConfigs = configs

		-- Reallocate Set 2 Only (includeShared = false): shared nodes stay Strength, Set 2 node becomes Intelligence
		AutoAttribute.AutoReallocAllAttributeNodes(spec, 2, false)
		runCallback("OnFrame")
		assert.are.equals("Strength", spec.nodes[sharedNodes[1].id].dn)
		assert.are.equals("Strength", spec.nodes[sharedNodes[2].id].dn)
		assert.are.equals("Intelligence", spec.nodes[set2Nodes[1].id].dn)

		-- Simulate a non-Str/Dex/Int attribute node (e.g. Pathfinder Traveller's Wisdom) on sharedNodes[1]
		spec.nodes[sharedNodes[1].id].dn = "Traveller's Wisdom Bonus"
		spec.hashOverrides[sharedNodes[1].id].dn = "Traveller's Wisdom Bonus"

		-- Reallocate Shared + Set 2 (includeShared = true): sharedNodes[2] becomes Intelligence, simulated custom node is untouched
		AutoAttribute.AutoReallocAllAttributeNodes(spec, 2, true)
		runCallback("OnFrame")
		assert.are.equals("Traveller's Wisdom Bonus", spec.nodes[sharedNodes[1].id].dn)
		assert.are.equals("Intelligence", spec.nodes[sharedNodes[2].id].dn)
		assert.are.equals("Intelligence", spec.nodes[set2Nodes[1].id].dn)
	end)

	it("returns an accurate reallocation summary and skips work when no nodes need to change", function()
		local spec = build.spec
		spec.attributeIndex = 1 -- Strength
		allocNextAttributeNodes(spec, 2, 0)

		local configs = AutoAttribute.CreateDefaultConfigs()
		configs[1].enabled = true
		configs[1].str.weight = 0
		configs[1].dex.weight = 0
		configs[1].int.weight = 100
		spec.autoAttributeConfigs = configs

		local summary = AutoAttribute.AutoReallocAllAttributeNodes(spec, 1, true)
		assert.is_not_nil(summary)
		assert.are.equals(1, summary.targetWeaponSet)
		assert.is_true(summary.includeShared)
		assert.is_false(summary.hasWeaponSetNodes)
		assert.are.equals(2, summary.totalChanged)
		assert.are.equals(2, summary.scopes.shared.nodeCount)
		assert.are.equals(2, summary.scopes.shared.changed)
		assert.are.equals(2, summary.scopes.shared.before.str)
		assert.are.equals(0, summary.scopes.shared.after.str)
		assert.are.equals(2, summary.scopes.shared.after.int)
		assert.are.equals(2, summary.scopes.shared.transitions.str.int)
		assert.is_true(summary.attributes.after.str < summary.attributes.before.str)
		assert.is_true(summary.attributes.after.int > summary.attributes.before.int)

		-- Second run when already optimal should make 0 changes and not push an undo state
		runCallback("OnFrame")
		local undoCountBefore = #spec.undo
		local noopSummary = AutoAttribute.AutoReallocAllAttributeNodes(spec, 1, true)
		assert.is_not_nil(noopSummary)
		assert.are.equals(0, noopSummary.totalChanged)
		assert.are.equals(0, noopSummary.scopes.shared.changed)
		assert.are.equals(noopSummary.attributes.before.int, noopSummary.attributes.after.int)
		assert.are.equals(undoCountBefore, #spec.undo)
	end)

	it("preserves existing node assignments and keeps Shared nodes preferentially over Weapon Set N nodes", function()
		local spec = build.spec
		spec.attributeIndex = 1 -- Strength
		local sharedNodes = allocNextAttributeNodes(spec, 1, 0)
		local set1Nodes = allocNextAttributeNodes(spec, 1, 1)

		-- Cap Strength at (current Str - 5) so target counts are 1 Strength + 1 Intelligence
		local currentStr = build.calcsTab.mainEnv.player.output.Str
		local configs = AutoAttribute.CreateDefaultConfigs()
		configs[1].enabled = true
		configs[1].str = { weight = 100, max = currentStr - 5, useMaxVal = true }
		configs[1].dex = { weight = 0, max = nil, useMaxVal = false }
		configs[1].int = { weight = 100, max = nil, useMaxVal = false }
		spec.autoAttributeConfigs = configs

		local summary = AutoAttribute.AutoReallocAllAttributeNodes(spec, 1, true)
		assert.is_not_nil(summary)
		assert.is_true(summary.hasWeaponSetNodes)
		assert.are.equals(1, summary.totalChanged)

		-- Shared node stays Strength; Weapon Set 1 node absorbs the change to Intelligence
		assert.are.equals("Strength", spec.nodes[sharedNodes[1].id].dn)
		assert.are.equals("Intelligence", spec.nodes[set1Nodes[1].id].dn)
		assert.are.equals(0, summary.scopes.shared.changed)
		assert.are.equals(1, summary.scopes.shared.before.str)
		assert.are.equals(1, summary.scopes.shared.after.str)
		assert.are.equals(1, summary.scopes.weaponSet.changed)
		assert.are.equals(1, summary.scopes.weaponSet.before.str)
		assert.are.equals(1, summary.scopes.weaponSet.after.int)
		assert.are.equals(1, summary.scopes.weaponSet.transitions.str.int)
	end)

	it("restores previous attribute node assignments via spec:Undo() after reallocation", function()
		local spec = build.spec
		spec.attributeIndex = 1 -- Strength
		local nodes = allocNextAttributeNodes(spec, 2, 0)
		spec:AddUndoState()

		local configs = AutoAttribute.CreateDefaultConfigs()
		configs[1].enabled = true
		configs[1].str.weight = 0
		configs[1].dex.weight = 0
		configs[1].int.weight = 100
		spec.autoAttributeConfigs = configs

		local summary = AutoAttribute.AutoReallocAllAttributeNodes(spec, 1, true)
		assert.are.equals(2, summary.totalChanged)
		assert.are.equals("Intelligence", spec.nodes[nodes[1].id].dn)
		assert.are.equals("Intelligence", spec.nodes[nodes[2].id].dn)

		spec:Undo()
		build.buildFlag = true
		runCallback("OnFrame")

		assert.are.equals("Strength", spec.nodes[nodes[1].id].dn)
		assert.are.equals("Strength", spec.nodes[nodes[2].id].dn)
	end)

	it("preserves autoAttributeConfigs when resetting the passive tree", function()
		local spec = build.spec
		local configs = AutoAttribute.CreateDefaultConfigs()
		configs[1].enabled = true
		configs[1].str.weight = 3
		configs[1].dex.weight = 1
		configs[1].int.weight = 0
		spec.autoAttributeConfigs = configs

		allocNextAttributeNodes(spec, 2, 0)
		spec:ResetNodes()
		runCallback("OnFrame")

		assert.are.same(configs, spec.autoAttributeConfigs)
	end)

	it("applies useForAllSets override when allocating and reallocating for the other weapon set", function()
		local spec = build.spec
		local configs = AutoAttribute.CreateDefaultConfigs()
		configs[1].enabled = true
		configs[1].useForAllSets = true
		configs[1].str.weight = 0
		configs[1].dex.weight = 100
		configs[1].int.weight = 0
		-- Set 2 is disabled and configured for Intelligence, but Set 1 overrides both sets
		configs[2].enabled = false
		configs[2].str.weight = 0
		configs[2].dex.weight = 0
		configs[2].int.weight = 100
		spec.autoAttributeConfigs = configs

		assert.are.equals(1, AutoAttribute.ActiveAutoAttributeSetIdx(build, 2, configs))
		assert.is_true(AutoAttribute.IsEnabledForAllocMode(build, 2))

		local set2Nodes = allocNextAttributeNodes(spec, 1, 2)
		assert.are.equals("Dexterity", spec.nodes[set2Nodes[1].id].dn)

		-- Switch Set 1 preference to Strength and reallocate Set 2 Only -> Set 1 override applies
		configs[1].str.weight = 100
		configs[1].dex.weight = 0
		local summary = AutoAttribute.AutoReallocAllAttributeNodes(spec, 2, false)
		assert.is_not_nil(summary)
		assert.are.equals(1, summary.totalChanged)
		assert.are.equals("Strength", spec.nodes[set2Nodes[1].id].dn)
	end)

	it("bypasses auto-allocation when manualAttribute is true (hotkey override)", function()
		local spec = build.spec
		local configs = AutoAttribute.CreateDefaultConfigs()
		configs[1].enabled = true
		configs[1].str.weight = 0
		configs[1].dex.weight = 0
		configs[1].int.weight = 100
		spec.autoAttributeConfigs = configs

		local candidates = findReachableAttributeNodes(spec, 4)
		local target = candidates[1]
		assert.is_not_nil(target)

		spec.allocMode = 0
		spec.attributeIndex = AutoAttribute.GetOptionIndex(spec.tree.nodes[target.id], "str")
		spec:AllocNode(target, nil, true)
		runCallback("OnFrame")

		assert.are.equals("Strength", spec.nodes[target.id].dn)
	end)

	it("auto-allocates attribute nodes along an explicit altPath", function()
		local spec = build.spec
		local configs = AutoAttribute.CreateDefaultConfigs()
		configs[1].enabled = true
		configs[1].str.weight = 0
		configs[1].dex.weight = 100
		configs[1].int.weight = 0
		spec.autoAttributeConfigs = configs

		local candidates = findReachableAttributeNodes(spec, 4)
		local target = candidates[1]
		assert.is_not_nil(target)
		assert.is_not_nil(target.path)

		local explicitPath = { }
		for _, pathNode in ipairs(target.path) do
			table.insert(explicitPath, pathNode)
		end
		spec.allocMode = 0
		spec:AllocNode(target, explicitPath)
		runCallback("OnFrame")

		assert.are.equals("Dexterity", spec.nodes[target.id].dn)
	end)

	it("precalculates attribute bonuses from unallocated non-attribute nodes along a path (including small passive effect)", function()
		local env = build.calcsTab.mainEnv
		local modList = new("ModList"):ModList()
		modList:NewMod("Str", "BASE", 30, "TestNode")
		local unallocNode = { id = 999991, alloc = false, allocMode = 0, type = "Normal", modList = modList }
		local allocNode = { id = 999992, alloc = true, allocMode = 0, type = "Normal", modList = modList }
		local attrNode = { id = 999993, alloc = false, allocMode = 0, isAttribute = true, type = "Normal", modList = new("ModList"):ModList() }

		-- Only unallocNode should be counted; already-allocated node must be skipped
		local offsets = AutoAttribute.PrecalcPathAttrResults(build, env, { unallocNode, allocNode, attrNode })
		assert.is_not_nil(offsets)
		assert.are.equals(30, offsets.str.base)
		assert.are.equals(0, offsets.dex.base)
		assert.are.equals(0, offsets.int.base)

		-- With +50% increased SmallPassiveSkillEffect (e.g. Time-Lost jewel), buildModListForNode scales small passive Str
		env.player.modDB:NewMod("SmallPassiveSkillEffect", "INC", 50, "TestTimeLostJewel")
		local scaledOffsets = AutoAttribute.PrecalcPathAttrResults(build, env, { unallocNode, attrNode })
		assert.is_not_nil(scaledOffsets)
		assert.are.equals(45, scaledOffsets.str.base)
	end)

	it("resolves off-set weapon set env via CALCULATOR pass without mutating useSecondWeaponSet", function()
		-- Lock main socket group to Weapon Set 1 only
		build.skillsTab:PasteSocketGroup("Fireball 1/0  1\n")
		local group = build.skillsTab.socketGroupList[#build.skillsTab.socketGroupList]
		group.set1 = true
		group.set2 = false
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		build.itemsTab.activeItemSet.useSecondWeaponSet = false
		runCallback("OnFrame")

		assert.are.equals(1, build.calcsTab.mainEnv.weaponSet)

		local envCache = { }
		local set2Env = AutoAttribute.GetWeaponSetEnv(build, 2, envCache)
		assert.is_not_nil(set2Env)
		assert.are.equals(2, set2Env.weaponSet)
		-- Must not mutate activeItemSet.useSecondWeaponSet or mainEnv.weaponSet
		assert.is_false(build.itemsTab.activeItemSet.useSecondWeaponSet)
		assert.are.equals(1, build.calcsTab.mainEnv.weaponSet)
		-- Second call hits cache
		assert.are.equals(set2Env, AutoAttribute.GetWeaponSetEnv(build, 2, envCache))
	end)

	it("follows mainEnv.weaponSet when useSecondWeaponSet disagrees with the Main Skill's locked weapon set", function()
		build.skillsTab:PasteSocketGroup("Fireball 1/0  1\n")
		local group = build.skillsTab.socketGroupList[#build.skillsTab.socketGroupList]
		build.mainSocketGroup = #build.skillsTab.socketGroupList

		-- Main Skill locked to Set 1 while ItemsTab toggle is on Set 2
		group.set1 = true
		group.set2 = false
		build.itemsTab.activeItemSet.useSecondWeaponSet = true
		build.buildFlag = true
		runCallback("OnFrame")

		assert.are.equals(1, AutoAttribute.GetActiveWeaponSet(build))
		assert.are.equals(1, AutoAttribute.ResolveTargetWeaponSet(build, 0))
		assert.are.equals(2, AutoAttribute.ResolveTargetWeaponSet(build, 2))

		-- Main Skill locked to Set 2 while ItemsTab toggle is on Set 1
		group.set1 = false
		group.set2 = true
		build.itemsTab.activeItemSet.useSecondWeaponSet = false
		build.buildFlag = true
		runCallback("OnFrame")

		assert.are.equals(2, AutoAttribute.GetActiveWeaponSet(build))
		assert.are.equals(2, AutoAttribute.ResolveTargetWeaponSet(build, 0))
		assert.are.equals(1, AutoAttribute.ResolveTargetWeaponSet(build, 1))
	end)

	it("supports 3+ weapon sets for configs, XML round-trip, active set resolution, and node filtering", function()
		local configs = AutoAttribute.CreateDefaultConfigs(3)
		configs[3].enabled = true
		configs[3].str.weight = 1
		configs[3].dex.weight = 2
		configs[3].int.weight = 3

		-- XML round-trip preserves WeaponSet3
		local xmlNode = AutoAttribute.SaveToXML(configs)
		assert.is_not_nil(xmlNode)
		assert.are.equals(3, #xmlNode)
		assert.are.equals("WeaponSet3", xmlNode[3].elem)
		local loaded = AutoAttribute.LoadFromXML(xmlNode)
		assert.are.same(configs, loaded)

		-- Active weapon set resolution with PR #2684 APIs (GetWeaponSetCount + activeItemSet.weaponSet)
		local mockBuild = {
			itemsTab = {
				GetWeaponSetCount = function() return 3 end,
				activeItemSet = { weaponSet = 3 },
			},
			spec = { autoAttributeConfigs = configs },
		}
		assert.are.equals(3, AutoAttribute.GetWeaponSetCount(mockBuild))
		assert.are.equals(3, AutoAttribute.GetActiveWeaponSet(mockBuild))
		assert.are.equals(3, AutoAttribute.ResolveTargetWeaponSet(mockBuild, 0))
		assert.are.equals(3, AutoAttribute.ResolveTargetWeaponSet(mockBuild, 3))
		assert.are.equals(3, AutoAttribute.ActiveAutoAttributeSetIdx(mockBuild, 3, configs))
		assert.is_true(AutoAttribute.IsEnabledForAllocMode(mockBuild, 3))

		-- Override from Set 1 applies to Set 3 as well
		configs[1].useForAllSets = true
		assert.are.equals(1, AutoAttribute.ActiveAutoAttributeSetIdx(mockBuild, 3, configs))
		configs[1].useForAllSets = false

		-- If Set 3 had useForAllSets enabled but build drops back to 2 weapon sets:
		-- 1) Hidden Set 3 must not override Set 1/2 (no lockout)
		-- 2) SaveToXML with maxWeaponSets prunes Set 3 on build save
		configs[3].useForAllSets = true
		local mockBuild2Sets = {
			itemsTab = {
				GetWeaponSetCount = function() return 2 end,
				activeItemSet = { weaponSet = 1 },
			},
			spec = { autoAttributeConfigs = configs },
		}
		assert.are.equals(1, AutoAttribute.ActiveAutoAttributeSetIdx(mockBuild2Sets, 1, configs))
		assert.are.equals(2, AutoAttribute.ActiveAutoAttributeSetIdx(mockBuild2Sets, 2, configs))
		local prunedXml = AutoAttribute.SaveToXML(configs, AutoAttribute.GetWeaponSetCount(mockBuild2Sets))
		assert.are.equals(2, #prunedXml)
		assert.are.equals("WeaponSet2", prunedXml[2].elem)
		configs[3].useForAllSets = false

		-- Node filtering recognizes allocMode == 3 nodes
		local fakeSpec = {
			allocNodes = {
				[101] = { id = 101, isAttribute = true, allocMode = 0, dn = "Strength" },
				[102] = { id = 102, isAttribute = true, allocMode = 3, dn = "Intelligence" },
			},
		}
		assert.is_true(AutoAttribute.HasWeaponSetAttributeNodes(fakeSpec, 3))
		local set3Only = AutoAttribute.GetEligibleAttributeNodes(fakeSpec, 3, false)
		assert.are.equals(1, #set3Only)
		assert.are.equals(102, set3Only[1].id)
		local sharedAndSet3 = AutoAttribute.GetEligibleAttributeNodes(fakeSpec, 3, true)
		assert.are.equals(2, #sharedAndSet3)
	end)

	it("omits XML when unconfigured, round-trips deterministically when configured, and preserves configs on CopyTree", function()
		-- Unconfigured spec emits no AutoAttributeConfigs XML
		assert.is_nil(AutoAttribute.SaveToXML(build.spec.autoAttributeConfigs))

		-- Configure and round-trip via XML
		local configs = AutoAttribute.CreateDefaultConfigs()
		configs[1].enabled = true
		configs[1].useAttrReq = true
		configs[1].str.weight = 1
		configs[1].dex.weight = 2
		configs[1].int.weight = 3
		configs[1].str.max = 120
		configs[1].str.useMaxVal = true
		configs[2].enabled = false
		configs[2].ignoreEquipmentMods = true
		configs[2].ignoreJewelMods = false
		configs[2].useForAllSets = false
		build.spec.autoAttributeConfigs = configs

		local xmlNode = AutoAttribute.SaveToXML(configs)
		assert.is_not_nil(xmlNode)
		assert.are.equals("AutoAttributeConfigs", xmlNode.elem)
		assert.are.equals("WeaponSet1", xmlNode[1].elem)
		assert.are.equals("WeaponSet2", xmlNode[2].elem)
		assert.are.equals("str", xmlNode[1][1].elem)
		assert.are.equals("dex", xmlNode[1][2].elem)
		assert.are.equals("int", xmlNode[1][3].elem)
		-- Nil max/weight values are omitted from XML attributes
		assert.is_nil(xmlNode[1][2].attrib.max)
		assert.is_nil(xmlNode[2][1].attrib.weight)

		local loaded = AutoAttribute.LoadFromXML(xmlNode)
		assert.are.same(configs, loaded)

		-- Legacy ignoreItemMods="true" maps to both ignoreEquipmentMods and ignoreJewelMods
		local legacyXml = {
			elem = "AutoAttributeConfigs",
			{
				elem = "WeaponSet1",
				attrib = { enabled = "true", ignoreItemMods = "true", useAttrReq = "false", useForAllSets = "false" },
			},
		}
		local legacyLoaded = AutoAttribute.LoadFromXML(legacyXml)
		assert.is_true(legacyLoaded[1].ignoreEquipmentMods)
		assert.is_true(legacyLoaded[1].ignoreJewelMods)

		-- Unexpected/malformed XML structure uses defaults instead of failing
		local malformedXml = {
			elem = "AutoAttributeConfigs",
			"unexpected text node",
			{
				elem = "WeaponSet1",
				-- missing attrib table
				"unexpected inner text",
				{ elem = "unknownChild" },
				{ elem = "str", attrib = { weight = "5", max = "nil", useMaxVal = "false" } },
			},
		}
		local malformedLoaded = AutoAttribute.LoadFromXML(malformedXml)
		assert.is_not_nil(malformedLoaded)
		assert.are.equals(5, malformedLoaded[1].str.weight)
		assert.is_nil(malformedLoaded[1].str.max)
		assert.is_false(malformedLoaded[1].enabled)

		-- TreeTab:CopyTree preserves configs
		local copiedSpec = build.treeTab:CopyTree(build.treeTab.activeSpec, "Copied Tree")
		assert.are.same(configs, copiedSpec.autoAttributeConfigs)
		-- Mutating copiedSpec does not affect original spec
		copiedSpec.autoAttributeConfigs[1].str.weight = 99
		assert.are.equals(1, build.spec.autoAttributeConfigs[1].str.weight)
	end)

	describe("GetAutoAttribute unit matrix", function()
		local function makeConfig(overrides)
			local configSet = AutoAttribute.CreateDefaultConfigs()[1]
			for key, value in pairs(overrides) do
				if key == "str" or key == "dex" or key == "int" then
					for subKey, subValue in pairs(value) do
						configSet[key][subKey] = subValue
					end
				else
					configSet[key] = value
				end
			end
			return configSet
		end

		local function createMockPlayerAttr(strTotal, dexTotal, intTotal)
			return {
				str = { total = strTotal, base = strTotal, mult = 1 },
				dex = { total = dexTotal, base = dexTotal, mult = 1 },
				int = { total = intTotal, base = intTotal, mult = 1 },
			}
		end

		-- SCENARIO 1: Basic Weight Ratios
		describe("Basic Weight Ratios", function()
			it("should choose highest weighted attribute when all have equal totals", function()
				local configSet = makeConfig({
					enabled = true,
					str = { weight = 1 },
					dex = { weight = 2 },
					int = { weight = 7 },
				})

				local attrKey = AutoAttribute.GetAutoAttribute(configSet, nil, createMockPlayerAttr(30, 30, 30))
				assert.are.equals("int", attrKey)
			end)

			it("should balance towards target ratios with unequal starting values", function()
				local configSet = makeConfig({
					enabled = true,
					str = { weight = 3 },
					dex = { weight = 2 },
					int = { weight = 1 },
				})

				-- str is too low relative to its weight (3/6 = 50% target, but 10/60 = 16.7% actual)
				local attrKey = AutoAttribute.GetAutoAttribute(configSet, nil, createMockPlayerAttr(10, 25, 25))
				assert.are.equals("str", attrKey)
			end)

			it("should handle equal weights correctly", function()
				local configSet = makeConfig({
					enabled = true,
					str = { weight = 1 },
					dex = { weight = 1 },
					int = { weight = 1 },
				})

				local attrKey = AutoAttribute.GetAutoAttribute(configSet, nil, createMockPlayerAttr(30, 30, 30))
				assert.is_true(attrKey == "str" or attrKey == "dex" or attrKey == "int")
			end)
		end)

		-- SCENARIO 2: Maximum Value Constraints - All Combinations
		describe("Maximum Value Constraints", function()
			it("should exclude STR when at maximum and recalculate ratios", function()
				local configSet = makeConfig({
					enabled = true,
					str = { weight = 3, max = 40, useMaxVal = true },
					dex = { weight = 1 },
					int = { weight = 2 },
				})

				-- STR at max, dex:int should be 1:2 ratio
				local attrKey = AutoAttribute.GetAutoAttribute(configSet, nil, createMockPlayerAttr(40, 15, 15))
				assert.are.equals("int", attrKey)
			end)

			it("should exclude DEX when at maximum and recalculate ratios", function()
				local configSet = makeConfig({
					enabled = true,
					str = { weight = 1 },
					dex = { weight = 3, max = 50, useMaxVal = true },
					int = { weight = 2 },
				})

				-- DEX at max, str:int should be 1:2 ratio (with slight imbalance favoring int)
				local attrKey = AutoAttribute.GetAutoAttribute(configSet, nil, createMockPlayerAttr(10, 50, 19))
				assert.are.equals("int", attrKey)
			end)

			it("should exclude INT when at maximum and recalculate ratios", function()
				local configSet = makeConfig({
					enabled = true,
					str = { weight = 1 },
					dex = { weight = 2 },
					int = { weight = 7, max = 60, useMaxVal = true },
				})

				-- INT at max, str:dex should be 1:2 ratio (with slight imbalance favoring dex)
				local attrKey = AutoAttribute.GetAutoAttribute(configSet, nil, createMockPlayerAttr(10, 19, 60))
				assert.are.equals("dex", attrKey)
			end)

			it("should handle STR and DEX both at maximum", function()
				local configSet = makeConfig({
					enabled = true,
					str = { weight = 2, max = 40, useMaxVal = true },
					dex = { weight = 3, max = 50, useMaxVal = true },
					int = { weight = 1 },
				})

				local attrKey = AutoAttribute.GetAutoAttribute(configSet, nil, createMockPlayerAttr(40, 50, 30))
				assert.are.equals("int", attrKey)
			end)

			it("should handle STR and INT both at maximum", function()
				local configSet = makeConfig({
					enabled = true,
					str = { weight = 3, max = 45, useMaxVal = true },
					dex = { weight = 2 },
					int = { weight = 1, max = 35, useMaxVal = true },
				})

				local attrKey = AutoAttribute.GetAutoAttribute(configSet, nil, createMockPlayerAttr(45, 25, 35))
				assert.are.equals("dex", attrKey)
			end)

			it("should handle DEX and INT both at maximum", function()
				local configSet = makeConfig({
					enabled = true,
					str = { weight = 1 },
					dex = { weight = 2, max = 55, useMaxVal = true },
					int = { weight = 4, max = 65, useMaxVal = true },
				})

				local attrKey = AutoAttribute.GetAutoAttribute(configSet, nil, createMockPlayerAttr(20, 55, 65))
				assert.are.equals("str", attrKey)
			end)

			it("should maintain correct 1:2 ratio when third attribute is maxed", function()
				local configSet = makeConfig({
					enabled = true,
					str = { weight = 1 },
					dex = { weight = 2 },
					int = { weight = 7, max = 50, useMaxVal = true },
				})

				-- INT maxed, STR and DEX should follow 1:2 ratio
				-- STR is underrepresented (should be 10:20 for 1:2 ratio, but is 10:30)
				assert.are.equals("str", AutoAttribute.GetAutoAttribute(configSet, nil, createMockPlayerAttr(10, 30, 50)))

				-- When ratios are exact (15:30), should still choose str or dex, never int
				local attrKey2 = AutoAttribute.GetAutoAttribute(configSet, nil, createMockPlayerAttr(15, 30, 50))
				assert.is_true(attrKey2 == "str" or attrKey2 == "dex")

				-- When dex is underrepresented (20:30)
				assert.are.equals("dex", AutoAttribute.GetAutoAttribute(configSet, nil, createMockPlayerAttr(20, 30, 50)))
			end)

			it("should handle edge case where all attributes are at maximum", function()
				-- This should technically be impossible, but is only limited by the UI, so could still happen through e.g. corrupted save file
				local configSet = makeConfig({
					enabled = true,
					str = { weight = 1, max = 40, useMaxVal = true },
					dex = { weight = 2, max = 50, useMaxVal = true },
					int = { weight = 3, max = 60, useMaxVal = true },
				})

				-- Should return default ("str") when no attributes are eligible
				assert.are.equals("str", AutoAttribute.GetAutoAttribute(configSet, nil, createMockPlayerAttr(40, 50, 60)))
			end)
		end)

		-- Additional edge cases for robustness
		describe("Edge Cases", function()
			it("should handle zero weights", function()
				local configSet = makeConfig({
					enabled = true,
					str = { weight = 0 },
					dex = { weight = 0 },
					int = { weight = 0 },
				})

				local attrKey = AutoAttribute.GetAutoAttribute(configSet, nil, createMockPlayerAttr(30, 30, 30))
				assert.is_true(attrKey == "str" or attrKey == "dex" or attrKey == "int")
			end)

			it("should handle nil weights without errors", function()
				local configSet = makeConfig({
					enabled = true,
					str = { weight = nil },
					dex = { weight = nil },
					int = { weight = nil },
				})

				local attrKey = AutoAttribute.GetAutoAttribute(configSet, nil, createMockPlayerAttr(30, 30, 30))
				assert.is_true(attrKey == "str" or attrKey == "dex" or attrKey == "int")
			end)

			it("should handle nil max values without errors", function()
				local configSet = makeConfig({
					enabled = true,
					str = { max = nil, useMaxVal = true },
					dex = { max = nil, useMaxVal = true },
					int = { max = nil, useMaxVal = true },
				})

				local attrKey = AutoAttribute.GetAutoAttribute(configSet, nil, createMockPlayerAttr(30, 30, 30))
				assert.is_true(attrKey == "str" or attrKey == "dex" or attrKey == "int")
			end)

			it("should handle zero total attributes without division by zero", function()
				local configSet = makeConfig({
					enabled = true,
					str = { weight = 1 },
					dex = { weight = 2 },
					int = { weight = 3 },
				})

				local attrKey = AutoAttribute.GetAutoAttribute(configSet, nil, createMockPlayerAttr(0, 0, 0))
				assert.are.equals("int", attrKey)
			end)

			it("should handle very close ratios consistently", function()
				local configSet = makeConfig({
					enabled = true,
					str = { weight = 100 },
					dex = { weight = 100 },
					int = { weight = 100 },
				})

				-- Test with very close but not identical values
				-- Should choose dex or int (both are underrepresented compared to str), also purposely not choosing strength as an option because it's the fallback
				local attrKey = AutoAttribute.GetAutoAttribute(configSet, nil, createMockPlayerAttr(34, 33, 33))
				assert.is_true(attrKey == "dex" or attrKey == "int")
			end)
		end)
	end)
end)
