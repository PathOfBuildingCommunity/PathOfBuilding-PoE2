describe("TestPassiveSpec", function()
	before_each(function()
		newBuild()
	end)

	it("shares the Lich start and opens adjacent passives for Abyssal Lich", function()
		local spec = build.spec
		local abyssal = spec.tree.ascendNameMap["Abyssal Lich"]
		local start = spec.nodes[spec.tree.ascendNameMap.Lich.ascendClass.startNodeId]
		spec:SelectClass(abyssal.classId)
		spec:SelectAscendClass(abyssal.ascendClassId)
		assert.is_true(start.alloc)
		assert.are.equal(start, spec.allocNodes[start.id])

		local adjacent
		for _, node in ipairs(start.linked) do
			if node.ascendancyName then
				adjacent = node
				break
			end
		end
		assert.are.equal(1, #adjacent.path)
		spec:AllocNode(adjacent)
		assert.is_true(adjacent.alloc)
		spec:SelectAscendClass(0)
		assert.is_nil(spec.allocNodes[start.id])
	end)

	local function firstLoadedSocketNode(spec)
		for nodeId in pairs(spec.tree.sockets) do
			if spec.nodes[nodeId] then
				return nodeId
			end
		end
	end

	local function findNodeByName(spec, name)
		for nodeId, node in pairs(spec.nodes) do
			if node.name == name or node.dn == name then
				return nodeId, node
			end
		end
	end

	local function firstNormalJewelSocket(spec)
		for nodeId, node in pairs(spec.nodes) do
			if node.isJewelSocket and node.name == "Jewel Socket" then
				return nodeId, node
			end
		end
	end

	local function normalJewelSockets(spec, count)
		local sockets = { }
		for nodeId, node in pairs(spec.nodes) do
			if node.isJewelSocket and node.name == "Jewel Socket" then
				table.insert(sockets, { nodeId = nodeId, node = node })
			end
		end
		table.sort(sockets, function(a, b) return a.nodeId < b.nodeId end)
		if count then
			while #sockets > count do
				table.remove(sockets)
			end
		end
		return sockets
	end

	local function makeAmulet(rawMod)
		local item = new("Item"):Item([[
Rarity: RARE
Test Locket
Gold Amulet
--------
Item Level: 80
--------
]] .. (rawMod or "") .. [[
]])
		return item
	end

	local function makeCustomAmulet(rawMod)
		local item = makeAmulet(rawMod)
		build.itemsTab:AddItem(item, true)
		build.itemsTab.slots["Amulet"]:SetSelItemId(item.id)
		build.buildFlag = true
		return item
	end

	local function socketJewel(nodeId, raw)
		local item = new("Item"):Item(raw)
		build.itemsTab:AddItem(item, true)
		build.spec.jewels[nodeId] = item.id
		if build.itemsTab.sockets[nodeId] then
			build.itemsTab.sockets[nodeId]:SetSelItemId(item.id)
		end
		build.buildFlag = true
		return item
	end

	local function socketIntJewel(nodeId)
		return socketJewel(nodeId, [[
Rarity: RARE
Test Mind
Sapphire
--------
Item Level: 80
--------
+10 to Intelligence
]])
	end

	it("ignores stale jewel socket item ids when loading saved builds", function()
		local spec = new("PassiveSpec"):PassiveSpec(build, latestTreeVersion)
		local socketNodeId = firstLoadedSocketNode(spec)

		spec:Load({
			attrib = { title = "Stale Socket Test" },
			{
				elem = "Sockets",
				{
					elem = "Socket",
					attrib = {
						nodeId = tostring(socketNodeId),
						itemId = "999999",
					}
				}
			}
		}, "stale_socket.xml")

		assert.is_nil(spec.jewels[socketNodeId])
	end)

	it("does not crash when radius helpers see a stale jewel socket item id", function()
		local spec = new("PassiveSpec"):PassiveSpec(build, latestTreeVersion)
		local socketNodeId = firstLoadedSocketNode(spec)
		spec.jewels[socketNodeId] = 999999

		local ok, err = pcall(function()
			return spec:NodesInIntuitiveLeapLikeRadius(spec.nodes[socketNodeId])
		end)

		assert.is_true(ok, err)
	end)

	it("grants Zarokh's Gift as an active free sinister jewel socket from item mods", function()
		makeCustomAmulet("Allocates Zarokh's Gift")
		runCallback("OnFrame")

		local nodeId, node = findNodeByName(build.spec, "Zarokh's Gift")
		assert.is_not_nil(nodeId)
		assert.is_true(node.isJewelSocket)
		assert.is_not_nil(build.spec.allocNodes[nodeId])
		assert.is_true(build.spec.allocNodes[nodeId].isFreeAllocate)
		assert.is_true(build.spec.allocNodes[nodeId].isGrantedPassive)
		assert.is_not_nil(build.itemsTab.sockets[nodeId])
		assert.is_false(build.itemsTab.sockets[nodeId].inactive)

		local pointsUsed = build.spec:CountAllocNodes()
		assert.are.equals(0, pointsUsed)

		local xml = { }
		build.spec:Save(xml)
		local savedNodeIds = { }
		for savedNodeId in xml.attrib.nodes:gmatch("%d+") do
			savedNodeIds[tonumber(savedNodeId)] = true
		end
		assert.is_nil(savedNodeIds[nodeId])
	end)

	it("jewel socketed in item-granted Zarokh's Gift contributes in the same recompute", function()
		makeCustomAmulet("Allocates Zarokh's Gift")
		runCallback("OnFrame")

		local nodeId = assert(findNodeByName(build.spec, "Zarokh's Gift"))
		local beforeInt = build.calcsTab.mainOutput.Int or 0

		socketJewel(nodeId, [[
Rarity: RARE
Test Mind
Sapphire
--------
Item Level: 80
--------
+10 to Intelligence
]])
		runCallback("OnFrame")

		assert.True((build.calcsTab.mainOutput.Int or 0) >= beforeInt + 10)
	end)

	it("does not apply radius effects from jewels in item-granted Zarokh's Gift", function()
		makeCustomAmulet("Allocates Zarokh's Gift")
		runCallback("OnFrame")

		local nodeId = assert(findNodeByName(build.spec, "Zarokh's Gift"))
		local beforeInt = build.calcsTab.mainOutput.Int or 0
		local jewel = socketJewel(nodeId, [[
Rarity: RARE
Test Mind
Time-Lost Sapphire
--------
Item Level: 80
--------
+10 to Intelligence
]])
		runCallback("OnFrame")

		assert.are.equals(beforeInt + 10, build.calcsTab.mainOutput.Int or 0)
		assert.is_nil(jewel.jewelRadiusData and jewel.jewelRadiusData[nodeId])
		for _, radiusJewel in pairs(build.calcsTab.mainEnv.radiusJewelList) do
			assert.are_not.equals(nodeId, radiusJewel.nodeId)
		end
	end)

	it("builds opposite-set skill contexts with radius jewels", function()
		local nodeId, node = firstNormalJewelSocket(build.spec)
		build.spec:AllocNode(node)
		socketJewel(nodeId, [[
Rarity: RARE
Test Mind
Time-Lost Sapphire
--------
Radius: Large
--------
Item Level: 80
--------
+10 to Intelligence
]])
		build.skillsTab:PasteSocketGroup("Spark 20/0  1")
		build.skillsTab:PasteSocketGroup("Elemental Weakness 20/0  1")
		build.skillsTab.socketGroupList[1].set1 = true
		build.skillsTab.socketGroupList[1].set2 = false
		build.skillsTab.socketGroupList[2].set1 = false
		build.skillsTab.socketGroupList[2].set2 = true
		build.mainSocketGroup = 1
		build.buildFlag = true

		assert.has_no.errors(function()
			runCallback("OnFrame")
		end)
		assert.True(#build.calcsTab.mainEnv.radiusJewelList > 0)
		assert.are.equals(2, build.calcsTab.mainEnv.weaponSetEnvs[2].weaponSet)
	end)

	it("sums increased and reduced small passive skill effects from radius jewels", function()
		local socketId, socketNode, smallNode
		for _, socket in ipairs(normalJewelSockets(build.spec)) do
			for _, node in pairs(socket.node.nodesInRadius[3]) do
				if node.type == "Normal" and not node.isAttribute and not node.ascendancyName then
					socketId, socketNode, smallNode = socket.nodeId, socket.node, node
					break
				end
			end
			if smallNode then break end
		end
		build.spec:AllocNode(socketNode)
		build.spec:AllocNode(build.spec.nodes[smallNode.id])

		local function damageWithEffects(effects)
			local lines = { "Rarity: RARE", "Test Mind", "Time-Lost Sapphire", "Radius: Large", "Implicits: 0" }
			for _, effect in ipairs(effects) do
				table.insert(lines, effect .. " Effect of Small Passive Skills in Radius")
			end
			socketJewel(socketId, table.concat(lines, "\n"))
			local node = build.spec.allocNodes[smallNode.id]
			node.modList = new("ModList"):ModList()
			node.modList:NewMod("Damage", "INC", 100, "Test")
			build.buildFlag = true
			runCallback("OnFrame")
			return build.calcsTab.mainEnv.allocNodes[smallNode.id].finalModList:Sum("INC", nil, "Damage")
		end

		assert.are.equals(140, damageWithEffects({ "50% increased", "20% reduced", "10% increased" }))
		assert.are.equals(80, damageWithEffects({ "10% increased", "30% reduced" }))
	end)

	it("does not apply jewel socket passive skill effect to jewels in item-granted Zarokh's Gift", function()
		local normalNodeId, normalNode = firstNormalJewelSocket(build.spec)
		build.spec:AllocNode(normalNode)
		socketJewel(normalNodeId, [[
Rarity: UNIQUE
The Adorned
Diamond
--------
Limited to: 1
--------
100% increased Effect of Jewel Socket Passive Skills containing Corrupted Magic Jewels
]])
		makeCustomAmulet("Allocates Zarokh's Gift")
		runCallback("OnFrame")

		local zarokhNodeId = assert(findNodeByName(build.spec, "Zarokh's Gift"))
		local beforeInt = build.calcsTab.mainOutput.Int or 0
		socketJewel(zarokhNodeId, [[
Rarity: MAGIC
Test Mind
Sapphire
--------
Item Level: 80
--------
+10 to Intelligence
Corrupted
]])
		runCallback("OnFrame")

		assert.are.equals(beforeInt + 10, build.calcsTab.mainOutput.Int or 0)
	end)

	it("calculator replacement without Zarokh's Gift ignores jewels in stale granted sockets", function()
		makeCustomAmulet("Allocates Zarokh's Gift")
		runCallback("OnFrame")

		local nodeId = assert(findNodeByName(build.spec, "Zarokh's Gift"))
		socketIntJewel(nodeId)
		runCallback("OnFrame")

		local intWithSocket = build.calcsTab.mainOutput.Int or 0
		local calcFunc = build.calcsTab:GetMiscCalculator()
		local output = calcFunc({ repSlotName = "Amulet", repItem = makeAmulet("") }, false)

		assert.are.equals(intWithSocket - 10, output.Int or 0)
		assert.is_not_nil(build.spec.allocNodes[nodeId])
	end)

	it("calculator replacement granting Zarokh's Gift uses socket jewels without mutating the build spec", function()
		makeCustomAmulet("")
		runCallback("OnFrame")

		local nodeId = assert(findNodeByName(build.spec, "Zarokh's Gift"))
		local baseInt = build.calcsTab.mainOutput.Int or 0
		assert.is_nil(build.spec.allocNodes[nodeId])

		socketIntJewel(nodeId)
		runCallback("OnFrame")
		assert.are.equals(baseInt, build.calcsTab.mainOutput.Int or 0)

		local calcFunc = build.calcsTab:GetMiscCalculator()
		local output = calcFunc({ repSlotName = "Amulet", repItem = makeAmulet("Allocates Zarokh's Gift") }, false)

		assert.are.equals(baseInt + 10, output.Int or 0)
		assert.is_nil(build.spec.allocNodes[nodeId])
	end)

	it("does not allow unique jewels in item-granted Zarokh's Gift", function()
		makeCustomAmulet("Allocates Zarokh's Gift")
		runCallback("OnFrame")

		local nodeId = assert(findNodeByName(build.spec, "Zarokh's Gift"))
		local voices = new("Item"):Item([[
Rarity: UNIQUE
Voices
Sapphire
--------
Limited to: 1
Allocates 2 Sinister Jewel sockets
Corrupted
]])
		build.itemsTab:AddItem(voices, true)

		assert.is_false(build.itemsTab:IsItemValidForSlot(voices, "Jewel " .. nodeId))

		build.spec.jewels[nodeId] = voices.id
		build.itemsTab.sockets[nodeId]:SetSelItemId(voices.id)
		build.buildFlag = true
		runCallback("OnFrame")

		assert.is_nil(build.spec.allocNodes[62152])
		assert.is_nil(build.spec.allocNodes[26178])
	end)

	it("resolves Voices sinister socket grants by alias order", function()
		local nodes = build.spec:ResolveGrantedPassiveNodes({ type = "SinisterJewelSockets", count = 3 })
		assert.are.equals(3, #nodes)
		assert.are.equals("voices_jewel_slot1", nodes[1].aliasPassiveSocket)
		assert.are.equals("voices_jewel_slot2", nodes[2].aliasPassiveSocket)
		assert.are.equals("voices_jewel_slot3__", nodes[3].aliasPassiveSocket)
	end)

	it("Voices grants free Sinister Jewel sockets from an active tree jewel", function()
		local hostNodeId, hostNode = firstNormalJewelSocket(build.spec)
		build.spec:AllocNode(hostNode)
		socketJewel(hostNodeId, [[
Rarity: UNIQUE
Voices
Sapphire
--------
Limited to: 1
Allocates 3 Sinister Jewel sockets
Corrupted
]])

		runCallback("OnFrame")

		local activeSinister = { }
		for _, node in pairs(build.spec.allocNodes) do
			if node.sinister then
				activeSinister[node.aliasPassiveSocket] = true
				assert.is_true(node.isFreeAllocate)
			end
		end
		assert.is_true(activeSinister["voices_jewel_slot1"])
		assert.is_true(activeSinister["voices_jewel_slot2"])
		assert.is_true(activeSinister["voices_jewel_slot3__"])
		assert.is_nil(activeSinister["voices_jewel_slot4"])
	end)

	it("removes Voices-granted sockets when the Voices jewel is removed", function()
		local hostNodeId, hostNode = firstNormalJewelSocket(build.spec)
		build.spec:AllocNode(hostNode)
		socketJewel(hostNodeId, [[
Rarity: UNIQUE
Voices
Sapphire
--------
Limited to: 1
Allocates 2 Sinister Jewel sockets
Corrupted
]])
		runCallback("OnFrame")
		assert.is_not_nil(build.spec.allocNodes[62152])

		build.spec.jewels[hostNodeId] = 0
		if build.itemsTab.sockets[hostNodeId] then
			build.itemsTab.sockets[hostNodeId]:SetSelItemId(0)
		end
		build.buildFlag = true
		runCallback("OnFrame")

		assert.is_nil(build.spec.allocNodes[62152])
		assert.is_nil(build.spec.allocNodes[26178])
	end)

	it("does not remove a user-allocated passive when an item grant goes away", function()
		local nodeId, node = findNodeByName(build.spec, "Acceleration")
		assert.is_not_nil(nodeId)
		build.spec:AllocNode(node)
		local pointsUsed = build.spec:CountAllocNodes()
		assert.is_true(pointsUsed > 0)

		makeCustomAmulet("Allocates Acceleration")
		runCallback("OnFrame")
		assert.is_not_nil(build.spec.allocNodes[nodeId])
		assert.is_nil(build.spec.allocNodes[nodeId].isFreeAllocate)

		build.itemsTab.slots["Amulet"]:SetSelItemId(0)
		build.buildFlag = true
		runCallback("OnFrame")

		assert.is_not_nil(build.spec.allocNodes[nodeId])
		assert.are.equals(pointsUsed, build.spec:CountAllocNodes())
	end)

	it("does not persist ordinary anoint notables as granted tree allocations", function()
		local nodeId = assert(findNodeByName(build.spec, "Acceleration"))
		runCallback("OnFrame")
		assert.are.equals(1, build.calcsTab.mainOutput.MovementSpeedMod)

		makeCustomAmulet("Allocates Acceleration")
		runCallback("OnFrame")

		assert.is_nil(build.spec.allocNodes[nodeId])
		assert.is_true(build.calcsTab.mainEnv.grantedPassives[nodeId])
		assert.are.equals(1.03, build.calcsTab.mainOutput.MovementSpeedMod)
	end)

	it("anoint tooltip comparison includes jewels in a prospective Zarokh's Gift socket", function()
		makeCustomAmulet("")
		runCallback("OnFrame")

		local zarokhNodeId, zarokhNode = assert(findNodeByName(build.spec, "Zarokh's Gift"))
		socketIntJewel(zarokhNodeId)
		build.itemsTab.displayItem = makeAmulet("")

		local capturedBase
		local capturedNew
		local originalAddStatComparesToTooltip = build.AddStatComparesToTooltip
		build.AddStatComparesToTooltip = function(_, tooltip, outputBase, outputNew)
			capturedBase = outputBase
			capturedNew = outputNew
			return 1
		end
		build.itemsTab:AppendAnointTooltip({ AddLine = function() end }, zarokhNode)
		build.AddStatComparesToTooltip = originalAddStatComparesToTooltip

		assert.are.equals((capturedBase.Int or 0) + 10, capturedNew.Int or 0)
		assert.is_nil(build.spec.allocNodes[zarokhNodeId])
	end)

	it("removes secondary socket grants from jewels in a removed granted socket", function()
		makeCustomAmulet("Allocates Zarokh's Gift")
		runCallback("OnFrame")

		local zarokhNodeId = assert(findNodeByName(build.spec, "Zarokh's Gift"))
		socketJewel(zarokhNodeId, [[
Rarity: RARE
Test Eye
Sapphire
--------
Item Level: 80
--------
Allocates 2 Sinister Jewel sockets
]])
		runCallback("OnFrame")
		assert.is_not_nil(build.spec.allocNodes[62152])
		assert.is_not_nil(build.spec.allocNodes[26178])

		build.itemsTab.slots["Amulet"]:SetSelItemId(0)
		build.buildFlag = true
		runCallback("OnFrame")

		assert.is_nil(build.spec.allocNodes[zarokhNodeId])
		assert.is_nil(build.spec.allocNodes[62152])
		assert.is_nil(build.spec.allocNodes[26178])
	end)

	it("replaces Zarokh's Gift with an ordinary amulet anoint and removes the socket jewel effect", function()
		makeCustomAmulet("Allocates Zarokh's Gift")
		runCallback("OnFrame")

		local zarokhNodeId = assert(findNodeByName(build.spec, "Zarokh's Gift"))
		local accelerationNodeId = assert(findNodeByName(build.spec, "Acceleration"))
		local baseInt = build.calcsTab.mainOutput.Int or 0
		socketIntJewel(zarokhNodeId)
		runCallback("OnFrame")
		assert.are.equals(baseInt + 10, build.calcsTab.mainOutput.Int or 0)

		local amulet = makeAmulet("Allocates Acceleration")
		build.itemsTab:AddItem(amulet, true)
		build.itemsTab.slots["Amulet"]:SetSelItemId(amulet.id)
		build.buildFlag = true
		runCallback("OnFrame")

		assert.is_nil(build.spec.allocNodes[zarokhNodeId])
		assert.are.equals(baseInt, build.calcsTab.mainOutput.Int or 0)
		assert.is_true(build.calcsTab.mainEnv.grantedPassives[accelerationNodeId])
		assert.are.equals(1.03, build.calcsTab.mainOutput.MovementSpeedMod)
	end)

	it("ignores grants from duplicate limited Voices jewels", function()
		local sockets = normalJewelSockets(build.spec, 2)
		assert.are.equals(2, #sockets)
		build.spec:AllocNode(sockets[1].node)
		build.spec:AllocNode(sockets[2].node)
		socketJewel(sockets[1].nodeId, [[
Rarity: UNIQUE
Voices
Sapphire
--------
Limited to: 1
Allocates 2 Sinister Jewel sockets
Corrupted
]])
		socketJewel(sockets[2].nodeId, [[
Rarity: UNIQUE
Voices
Sapphire
--------
Limited to: 1
Allocates 3 Sinister Jewel sockets
Corrupted
]])

		runCallback("OnFrame")

		local activeSinister = { }
		for _, node in pairs(build.spec.allocNodes) do
			if node.sinister then
				activeSinister[node.aliasPassiveSocket] = true
			end
		end
		assert.is_true(activeSinister["voices_jewel_slot1"])
		assert.is_true(activeSinister["voices_jewel_slot2"])
		assert.is_nil(activeSinister["voices_jewel_slot3__"])
	end)

	it("jewel socketed in a Voices-granted Sinister socket contributes in the same recompute", function()
		local hostNodeId, hostNode = firstNormalJewelSocket(build.spec)
		build.spec:AllocNode(hostNode)
		socketJewel(hostNodeId, [[
Rarity: UNIQUE
Voices
Sapphire
--------
Limited to: 1
Allocates 3 Sinister Jewel sockets
Corrupted
]])
		runCallback("OnFrame")

		local beforeInt = build.calcsTab.mainOutput.Int or 0
		socketJewel(62152, [[
Rarity: RARE
Test Mind
Sapphire
--------
Item Level: 80
--------
+10 to Intelligence
]])
		runCallback("OnFrame")

		assert.True((build.calcsTab.mainOutput.Int or 0) >= beforeInt + 10)
	end)

	it("remaps legacy class ids only for trees before 0.4", function()
		local function loadClass(treeVersion, classId)
			local spec = new("PassiveSpec"):PassiveSpec(build, latestTreeVersion)
			spec.treeVersion = treeVersion
			spec:Load({
				attrib = {
					title = "Legacy Class Test",
					classId = tostring(classId),
					ascendClassId = "0",
					nodes = "",
				}
			}, "legacy_class.xml")
			return spec.curClassName
		end

		assert.are.equals("Witch", loadClass("0_1", 3))
		assert.are.equals("Huntress", loadClass("0_2", 1))
		assert.are.equals("Monk", loadClass("0_3", 6))
		assert.are.equals("Witch", loadClass("0_4", 1))
	end)

	local function allocNode(spec, nodeId, allocMode)
		local node = spec.nodes[nodeId]
		spec.allocMode = allocMode
		spec:AllocNode(node)
		assert.are.equals(allocMode, node.allocMode)
		return node
	end

	it("rebuilds an allocated jewel socket's distance from the class start", function()
		local socket = build.spec.nodes[60735]
		build.spec:AllocNode(socket)

		assert.True(socket.distanceToClassStart > 0)
	end)

	it("normal passive allocation promotes the shortest path instead of using a longer detour", function()
		local spec = build.spec
		allocNode(spec, 56651, 0)
		local weaponSetNode = allocNode(spec, 38143, 1)
		assert.are.equals("Strength", weaponSetNode.dn)

		local reachableNode = spec.nodes[43923]
		assert.are.equals("Accuracy", reachableNode.dn)

		spec.allocMode = 0
		spec:AllocNode(reachableNode)

		assert.True(reachableNode.alloc)
		assert.are.equals(0, reachableNode.allocMode)
		assert.are.equals(0, weaponSetNode.allocMode)
	end)

	it("normal passive allocation preserves an unused weapon-set path", function()
		local spec = build.spec
		allocNode(spec, 56651, 0)
		allocNode(spec, 35324, 0)
		allocNode(spec, 35660, 1)
		allocNode(spec, 18548, 1)

		local promotedNode = spec.nodes[28992]
		assert.are.equals("Honed Instincts", promotedNode.dn)

		spec.allocMode = 0
		spec:AllocNode(promotedNode)

		assert.True(promotedNode.alloc)
		assert.are.equals(0, promotedNode.allocMode)
		assert.are.equals(1, spec.nodes[18548].allocMode)
		assert.are.equals(1, spec.nodes[35660].allocMode)
	end)

	it("normal passive allocation promotes a required weapon-set path", function()
		local spec = build.spec
		allocNode(spec, 35660, 1)
		allocNode(spec, 18548, 1)

		local promotedNode = spec.nodes[28992]
		assert.are.equals("Honed Instincts", promotedNode.dn)

		spec.allocMode = 0
		spec:AllocNode(promotedNode)

		assert.True(promotedNode.alloc)
		assert.are.equals(0, promotedNode.allocMode)
		assert.are.equals(0, spec.nodes[18548].allocMode)
		assert.are.equals(0, spec.nodes[35660].allocMode)
	end)

	it("weapon-set allocation cannot originate from another weapon set path", function()
		local spec = build.spec
		allocNode(spec, 56651, 0)
		allocNode(spec, 35324, 0)
		allocNode(spec, 35660, 1)
		allocNode(spec, 18548, 1)

		local weaponSet2Node = spec.nodes[28992]
		assert.are.equals("Honed Instincts", weaponSet2Node.dn)

		spec.allocMode = 2
		spec:AllocNode(weaponSet2Node)

		assert.True(weaponSet2Node.alloc)
		assert.are.equals(2, weaponSet2Node.allocMode)
		assert.are.equals(1, spec.nodes[18548].allocMode)
		assert.are.equals(1, spec.nodes[35660].allocMode)
	end)

	it("saves and loads weapon set 3 passives", function()
		allocNode(build.spec, 35660, 3)
		allocNode(build.spec, 18548, 3)
		loadBuildFromXML(build:SaveDB("test"))
		assert.are.equals(3, build.spec.nodes[35660].allocMode)
		assert.are.equals(3, build.spec.nodes[18548].allocMode)
	end)

	it("weapon-set allocation paths around jewel sockets", function()
		local spec = build.spec
		allocNode(spec, 3775, 0)
		local socket = spec.nodes[23788]
		assert.are.equals("Jewel Socket", socket.dn)
		assert.truthy(isValueInArray(spec.nodes[11153].path, socket))

		allocNode(spec, 11153, 1)

		assert.are_not.equals(true, socket.alloc)
	end)

	it("normal passives cannot stay connected through weapon-set-only paths", function()
		local spec = build.spec
		allocNode(spec, 56651, 0)
		allocNode(spec, 35234, 0)
		allocNode(spec, 6789, 0)
		allocNode(spec, 4313, 0)
		allocNode(spec, 28992, 0)
		allocNode(spec, 35660, 1)
		allocNode(spec, 18548, 1)

		spec:DeallocNode(spec.nodes[4313])

		assert.are_not.equals(true, spec.nodes[28992].alloc)
		assert.True(spec.nodes[35660].alloc)
		assert.True(spec.nodes[18548].alloc)
		assert.are.equals(1, spec.nodes[35660].allocMode)
		assert.are.equals(1, spec.nodes[18548].allocMode)
	end)

	it("unlocked nodes connect their constraint nodes and are removed with them", function()
		local spec = build.spec
		local aspect = spec.nodes[48549] -- Aspect of the Sisters
		local viridi, solaris, lunaris = spec.nodes[24344], spec.nodes[29530], spec.nodes[53835]
		assert.are.same({ viridi.id, solaris.id, lunaris.id }, aspect.unlockConstraint.nodes)

		-- Path to Lunaris' Despair only, then import the other three as the character API returns them
		spec:AllocNode(lunaris)
		local hashList = { aspect.id, viridi.id, solaris.id }
		for id in pairs(spec.allocNodes) do
			table.insert(hashList, id)
		end
		local function importNodes(hashes)
			spec:ImportFromNodeList(nil, spec.curClassId, spec.curAscendClassId, 0, hashes, { }, { }, { })
		end
		importNodes(hashList)
		assert.is_true(aspect.alloc)
		assert.is_true(viridi.alloc)
		assert.is_true(solaris.alloc)
		assert.is_true(lunaris.alloc)

		-- Removing a constraint node removes Aspect and the nodes that only Aspect connects
		assert.is_truthy(isValueInArray(solaris.depends, aspect))
		assert.is_truthy(isValueInArray(solaris.depends, viridi))
		spec:DeallocNode(solaris)
		assert.is_false(aspect.alloc)
		assert.is_false(viridi.alloc)
		assert.is_false(solaris.alloc)
		assert.is_true(lunaris.alloc)

		-- Without Viridi's Will, Aspect is locked and cannot connect Solaris' Wrath
		table.remove(hashList, 2)
		importNodes(hashList)
		assert.is_false(aspect.alloc)
		assert.is_false(solaris.alloc)
		assert.is_true(lunaris.alloc)
	end)

	it("switching an attribute node's attribute leaves the tree every spec shares as it was", function()
		local spec = build.spec
		local attributeId
		for nodeId, treeNode in pairs(spec.tree.nodes) do
			if treeNode.isAttribute and spec.nodes[nodeId] and (not attributeId or nodeId < attributeId) then
				attributeId = nodeId
			end
		end
		local modList = rawget(spec.tree.nodes[attributeId], "modList")
		local function fields(object)
			local list = { }
			for key, value in next, object do
				table.insert(list, tostring(key) .. "=" .. tostring(value))
			end
			table.sort(list)
			return table.concat(list, " ")
		end
		local before = fields(modList)
		for i = 1, 6 do
			spec:SwitchAttributeNode(attributeId, (i % 3) + 1)
		end
		spec:SwitchAttributeNode(attributeId, 3)
		assert.are.equals(before, fields(modList))
		assert.are.equals("Intelligence", spec.hashOverrides[attributeId].dn)
		assert.are.same({ "+5 to Intelligence" }, spec.hashOverrides[attributeId].sd)
	end)

	it("saves and restores multiple-choice variant overrides without changing the shared tree", function()
		local spec = build.spec
		local nodeId, node = findNodeByName(spec, "Lucid Dreaming")
		assert.is_not_nil(nodeId)
		local original = spec.tree.nodes[nodeId]
		spec:SelectClass(spec.tree.classNameMap.Monk)
		spec:SelectAscendClass(spec.tree.ascendNameMap["Acolyte of Chayula"].ascendClassId)
		local first, second = original.options[1], original.options[2]
		assert.is_true(spec:SwitchVariantNode(nodeId, first.effectId))
		spec:AllocNode(node)
		assert.is_true(node.alloc)
		assert.are.equals(first.name, node.dn)
		assert.are.same(first.sd, node.sd)
		assert.is_false(spec:SwitchVariantNode(nodeId, -1))
		assert.are.equals(first.effectId, spec.hashOverrides[nodeId].variantEffectId)
		assert.are.equals("Lucid Dreaming", original.dn)

		local xml = { }
		spec:Save(xml)
		local restored = new("PassiveSpec"):PassiveSpec(build, latestTreeVersion)
		restored:Load(xml, "variant-test.xml")
		assert.is_true(restored.nodes[nodeId].alloc)
		assert.are.equals(first.effectId, restored.hashOverrides[nodeId].variantEffectId)
		assert.are.equals(first.name, restored.nodes[nodeId].dn)

		local state = spec:CreateUndoState()
		assert.is_true(spec:SwitchVariantNode(nodeId, second.effectId))
		spec:BuildAllDependsAndPaths()
		assert.are.equals(second.name, node.dn)
		spec:RestoreUndoState(state)
		assert.are.equals(first.name, spec.nodes[nodeId].dn)
		local older = new("PassiveSpec"):PassiveSpec(build, "0_5")
		older:ImportFromNodeList(nil, older.curClassId, 0, 0, { }, { }, copyTable(spec.hashOverrides, true), { })
		assert.is_nil(older.hashOverrides[nodeId])
		assert.are.equals("Lucid Dreaming", older.nodes[nodeId].dn)
		spec:DeallocNode(spec.nodes[nodeId])
		assert.is_nil(spec.hashOverrides[nodeId])
	end)

	it("loads a Path Seeker choice stored as a parent override without replacing an explicit choice", function()
		local spec = build.spec
		spec:SelectClass(spec.tree.classNameMap.Ranger)
		spec:SelectAscendClass(spec.tree.ascendNameMap.Pathfinder.ascendClassId)
		local seekerId, seeker = findNodeByName(spec, "Path Seeker")
		local warriorId = findNodeByName(spec, "Path of the Warrior")
		local sorceressId, sorceress = findNodeByName(spec, "Path of the Sorceress")
		spec:AllocNode(seeker)

		local function reload()
			local xml = { }
			spec:Save(xml)
			for _, child in ipairs(xml) do
				if child.elem == "Overrides" then
					table.insert(child, { elem = "VariantOverride", attrib = { nodeId = tostring(seekerId), effectId = tostring(warriorId) } })
				end
			end
			local restored = new("PassiveSpec"):PassiveSpec(build, latestTreeVersion)
			restored:Load(xml, "path-seeker-legacy.xml")
			return restored
		end

		local restored = reload()
		assert.is_true(restored.nodes[warriorId].alloc)
		spec:AllocNode(sorceress)
		restored = reload()
		assert.is_true(restored.nodes[sorceressId].alloc)
		assert.is_not_true(restored.nodes[warriorId].alloc)
	end)

	it("restores Path Seeker choices and removes passives that lose their starting point", function()
		local spec = build.spec
		spec:SelectClass(spec.tree.classNameMap.Ranger)
		spec:SelectAscendClass(spec.tree.ascendNameMap.Pathfinder.ascendClassId)
		local _, seeker = findNodeByName(spec, "Path Seeker")
		local warriorId, warrior = findNodeByName(spec, "Path of the Warrior")
		local _, sorceress = findNodeByName(spec, "Path of the Sorceress")
		spec:AllocNode(seeker)
		spec:AllocNode(warrior)

		local warriorStart = spec.nodes[spec.tree.classStartNodeNameMap.Warrior]
		local warriorNode
		for _, candidate in ipairs(warriorStart.linked) do
			if candidate.type == "Normal" and candidate.path and #candidate.path == 1 then
				warriorNode = candidate
				break
			end
		end
		assert.is_not_nil(warriorNode)
		spec:AllocNode(warriorNode)
		assert.is_true(warriorNode.alloc)

		local xml = { }
		spec:Save(xml)
		local restored = new("PassiveSpec"):PassiveSpec(build, latestTreeVersion)
		restored:Load(xml, "path-seeker-test.xml")
		assert.is_true(restored.nodes[warriorId].alloc)
		assert.is_true(restored.nodes[warriorNode.id].alloc)

		local state = spec:CreateUndoState()
		spec:AllocNode(sorceress)
		assert.is_true(sorceress.alloc)
		assert.is_false(warrior.alloc)
		assert.is_false(warriorNode.alloc)
		spec:RestoreUndoState(state)
		assert.is_true(spec.nodes[warriorId].alloc)
		assert.is_true(spec.nodes[warriorNode.id].alloc)
	end)

	it("prunes orphan nodes near unallocated Keystones while preserving nodes near allocated Keystones", function()
		local spec = build.spec

		-- Find an ascendancy node that grants AllocateFromNodeRadius from Keystones (e.g. Entwined Realities)
		local keystoneRadiusNode, radiusMap
		for _, node in pairs(spec.nodes) do
			if node.ascendancyName and node.modList and node.modList:HasMod("LIST", nil, "AllocateFromNodeRadius") then
				for _, entry in ipairs(node.modList:List(nil, "AllocateFromNodeRadius")) do
					if entry.from == "Keystone" then
						keystoneRadiusNode = node
						radiusMap = entry
						break
					end
				end
			end
			if keystoneRadiusNode then
				break
			end
		end
		assert.is_not_nil(keystoneRadiusNode)

		-- Select the class and ascendancy owning that node and allocate the ascendancy path to it
		local classId, ascendClassId
		for cId, classData in pairs(spec.tree.classes) do
			for aId, ascData in pairs(classData.ascendancies) do
				if ascData.name == keystoneRadiusNode.ascendancyName then
					classId, ascendClassId = cId, aId
					break
				end
			end
			if classId then
				break
			end
		end
		assert.is_not_nil(classId)
		spec:SelectClass(classId)
		spec:SelectAscendClass(ascendClassId)
		spec:AllocNode(keystoneRadiusNode)
		assert.is_true(keystoneRadiusNode.alloc)

		-- Find a Keystone with an allocatable node inside its radius that is not on the path to the Keystone
		local targetKeystone, orphanNode
		for _, keyNode in pairs(spec.tree.keystoneMap) do
			if not spec.allocNodes[keyNode.id] and keyNode.nodesInRadius and keyNode.nodesInRadius[radiusMap.radiusIndex] then
				local liveKeystone = spec.nodes[keyNode.id]
				if liveKeystone and liveKeystone.path then
					local onPath = { }
					for _, pathNode in ipairs(liveKeystone.path) do
						onPath[pathNode.id] = true
						for _, linkedNode in ipairs(pathNode.linked) do
							onPath[linkedNode.id] = true
						end
					end
					for nodeId in pairs(keyNode.nodesInRadius[radiusMap.radiusIndex]) do
						local candidate = spec.nodes[nodeId]
						if candidate and not candidate.alloc and not onPath[candidate.id] and isValueInArray(radiusMap.to, candidate.type) then
							targetKeystone = liveKeystone
							orphanNode = candidate
							break
						end
					end
				end
			end
			if orphanNode then
				break
			end
		end
		assert.is_not_nil(targetKeystone)
		assert.is_not_nil(orphanNode)

		-- Negative control: an orphan node near an unallocated Keystone must be pruned
		assert.is_falsy(orphanNode.alloc)
		spec.allocNodes[orphanNode.id] = orphanNode
		orphanNode.alloc = true
		spec:BuildAllDependsAndPaths()
		assert.is_nil(spec.allocNodes[orphanNode.id])
		assert.is_falsy(orphanNode.alloc)

		-- Positive control: once targetKeystone is allocated, orphanNode inside its radius stays allocated
		spec:AllocNode(targetKeystone)
		assert.is_true(targetKeystone.alloc)
		spec.allocNodes[orphanNode.id] = orphanNode
		orphanNode.alloc = true
		spec:BuildAllDependsAndPaths()
		assert.is_not_nil(spec.allocNodes[orphanNode.id])
		assert.is_true(orphanNode.alloc)

		-- Deallocating targetKeystone must prune orphanNode again
		spec:DeallocNode(targetKeystone)
		assert.is_falsy(targetKeystone.alloc)
		assert.is_nil(spec.allocNodes[orphanNode.id])
		assert.is_falsy(orphanNode.alloc)
	end)
end)
