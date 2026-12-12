describe("BaryanicLeylines", function()
	before_each(function()
		newBuild()
		build.characterLevelAutoMode = false
	end)

	teardown(function()
		-- newBuild() takes care of resetting everything in setup()
	end)

	local function selectDiscipleOfVarashta(spec)
		spec:SelectClass(spec.tree.classNameMap.Sorceress)
		for ascendClassId, ascendClass in pairs(spec.curClass.classes) do
			if ascendClass.name == "Disciple of Varashta" then
				spec:SelectAscendClass(ascendClassId)
				break
			end
		end
	end

	local function allocSingleNode(spec, node)
		node.alloc = true
		spec.allocNodes[node.id] = node
	end

	local function findNodeByName(spec, name)
		for nodeId, node in pairs(spec.nodes) do
			if node.name == name or node.dn == name then
				return nodeId, node
			end
		end
	end

	local function normalJewelSockets(spec)
		local sockets = { }
		for nodeId, node in pairs(spec.nodes) do
			if node.isJewelSocket and node.name == "Jewel Socket" and node.nodesInRadius then
				table.insert(sockets, { nodeId = nodeId, node = node })
			end
		end
		table.sort(sockets, function(a, b) return a.nodeId < b.nodeId end)
		return sockets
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

	local function findExpandedBandNode(spec, baseRadiusIndex, upgradedRadiusIndex, wantType)
		for _, entry in ipairs(normalJewelSockets(spec)) do
			local baseNodes = entry.node.nodesInRadius[baseRadiusIndex]
			local upgradedNodes = entry.node.nodesInRadius[upgradedRadiusIndex]
			if baseNodes and upgradedNodes then
				for nodeId, node in pairs(upgradedNodes) do
					if not baseNodes[nodeId] and node.type == wantType and not node.isAttribute then
						return entry.nodeId, entry.node, nodeId, spec.nodes[nodeId]
					end
				end
			end
		end
	end

	local function findOverlappingSocketsAndNode(spec, radiusIndex, radiusScale, wantType)
		local sockets = normalJewelSockets(spec)
		for i = 1, #sockets do
			local nodesA = spec.tree:GetNodesInRadius(sockets[i].node, radiusIndex, radiusScale)
			if nodesA then
				for j = i + 1, #sockets do
					local nodesB = spec.tree:GetNodesInRadius(sockets[j].node, radiusIndex, radiusScale)
					if nodesB then
						for nodeId, node in pairs(nodesA) do
							if nodesB[nodeId] and node.type == wantType and not node.isAttribute then
								return sockets[i].nodeId, sockets[i].node, sockets[j].nodeId, sockets[j].node, nodeId, spec.nodes[nodeId]
							end
						end
					end
				end
			end
		end
	end

	it("parses Non-Unique Time-Lost Jewel radius modifier", function()
		build.configTab.input.customMods = "\z
		Non-Unique Time-Lost Jewels have 40% increased radius\n\z
		"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.are.equals(40, build.calcsTab.mainEnv.modDB:Sum("INC", nil, "NonUniqueTimeLostJewelRadius"))
	end)

	it("resolveTimeLostRadiusIndex returns upgraded tier at 40% and falls back otherwise", function()
		-- Each base tier (Small..Very Large) maps to a +40% counterpart whose outer
		-- radius is base * 1.4 (Small 1000 -> 1400).
		assert.are.equals(1400, data.jewelRadius[data.resolveTimeLostRadiusIndex(1, 40)].outer)
		assert.are.equals(1610, data.jewelRadius[data.resolveTimeLostRadiusIndex(2, 40)].outer)
		assert.are.equals(1820, data.jewelRadius[data.resolveTimeLostRadiusIndex(3, 40)].outer)
		assert.are.equals(2100, data.jewelRadius[data.resolveTimeLostRadiusIndex(4, 40)].outer)

		-- No upgrade tier exists below 40%, so the base index is returned unchanged.
		assert.are.equals(1, data.resolveTimeLostRadiusIndex(1, 0))
		assert.are.equals(1, data.resolveTimeLostRadiusIndex(1, 39))
		assert.are.equals(1, data.resolveTimeLostRadiusIndex(1, nil))
	end)

	it("expands non-unique Time-Lost jewel radius when Baryanic Leylines is allocated", function()
		selectDiscipleOfVarashta(build.spec)
		local socketId, socketNode, expandedNodeId, expandedNode = findExpandedBandNode(build.spec, 1, 13, "Normal")
		assert.is_not_nil(socketId)
		assert.is_not_nil(expandedNodeId)

		local jewel = socketJewel(socketId, [[
Rarity: RARE
Test Time-Lost
Time-Lost Ruby
--------
Radius: Small
--------
Item Level: 80
--------
Small Passive Skills in Radius also grant +20 to Maximum Life
]])
		allocSingleNode(build.spec, socketNode)
		allocSingleNode(build.spec, expandedNode)
		runCallback("OnFrame")

		local lifeWithout = build.calcsTab.mainOutput.Life
		assert.are.equals(1, build.spec:GetJewelRadiusIndex(jewel))

		local _, baryanicNode = findNodeByName(build.spec, "Baryanic Leylines")
		assert.is_not_nil(baryanicNode)
		allocSingleNode(build.spec, baryanicNode)
		build.buildFlag = true
		runCallback("OnFrame")

		assert.are.equals(13, build.spec:GetJewelRadiusIndex(jewel))
		assert.True(build.calcsTab.mainOutput.Life >= lifeWithout + 20)
	end)

	it("does not expand Unique Time-Lost jewel radius when Baryanic Leylines is allocated", function()
		selectDiscipleOfVarashta(build.spec)
		local socketId, socketNode, expandedNodeId, expandedNode = findExpandedBandNode(build.spec, 1, 13, "Normal")
		assert.is_not_nil(socketId)
		assert.is_not_nil(expandedNodeId)

		local jewel = socketJewel(socketId, [[
Rarity: UNIQUE
Against the Darkness
Time-Lost Diamond
--------
Radius: Small
--------
Item Level: 80
--------
Small Passive Skills in Radius also grant +20 to Maximum Life
]])
		allocSingleNode(build.spec, socketNode)
		allocSingleNode(build.spec, expandedNode)
		runCallback("OnFrame")

		local lifeWithout = build.calcsTab.mainOutput.Life

		local _, baryanicNode = findNodeByName(build.spec, "Baryanic Leylines")
		assert.is_not_nil(baryanicNode)
		allocSingleNode(build.spec, baryanicNode)
		build.buildFlag = true
		runCallback("OnFrame")

		assert.are.equals(1, build.spec:GetJewelRadiusIndex(jewel))
		assert.are.equals(lifeWithout, build.calcsTab.mainOutput.Life)
	end)

	it("expands non-unique Time-Lost jewel radius when granted via custom modifiers", function()
		local socketId, socketNode, expandedNodeId, expandedNode = findExpandedBandNode(build.spec, 1, 13, "Normal")
		assert.is_not_nil(socketId)
		assert.is_not_nil(expandedNodeId)

		local jewel = socketJewel(socketId, [[
Rarity: RARE
Test Time-Lost
Time-Lost Ruby
--------
Radius: Small
--------
Item Level: 80
--------
Small Passive Skills in Radius also grant +20 to Maximum Life
]])
		allocSingleNode(build.spec, socketNode)
		allocSingleNode(build.spec, expandedNode)
		runCallback("OnFrame")

		local lifeWithout = build.calcsTab.mainOutput.Life
		assert.are.equals(1, build.spec:GetJewelRadiusIndex(jewel))

		build.configTab.input.customMods = "Non-Unique Time-Lost Jewels have 40% increased radius"
		build.configTab:BuildModList()
		build.buildFlag = true
		runCallback("OnFrame")

		assert.are.equals(13, build.spec:GetJewelRadiusIndex(jewel))
		assert.True(build.calcsTab.mainOutput.Life >= lifeWithout + 20)
	end)

	it("scales non-unique Time-Lost jewel radius arbitrarily from gear and stacks with Baryanic Leylines", function()
		selectDiscipleOfVarashta(build.spec)
		local socketId, socketNode
		local farNodeId, farNode
		for _, entry in ipairs(normalJewelSockets(build.spec)) do
			local nodes140 = build.spec.tree:GetNodesInRadius(entry.node, 1, 1.4)
			local nodes340 = build.spec.tree:GetNodesInRadius(entry.node, 1, 3.4)
			for nodeId, node in pairs(nodes340) do
				if not nodes140[nodeId] and node.type == "Normal" and not node.isAttribute then
					socketId, socketNode = entry.nodeId, entry.node
					farNodeId, farNode = nodeId, build.spec.nodes[nodeId]
					break
				end
			end
			if farNodeId then break end
		end
		assert.is_not_nil(farNodeId)

		local _, baryanicNode = findNodeByName(build.spec, "Baryanic Leylines")
		assert.is_not_nil(baryanicNode)
		local jewel = socketJewel(socketId, [[
Rarity: RARE
Test Time-Lost
Time-Lost Ruby
--------
Radius: Small
--------
Item Level: 80
--------
Small Passive Skills in Radius also grant +20 to Maximum Life
]])
		allocSingleNode(build.spec, baryanicNode)
		allocSingleNode(build.spec, socketNode)
		allocSingleNode(build.spec, farNode)
		runCallback("OnFrame")

		local lifeAt140 = build.calcsTab.mainOutput.Life
		assert.are.equals(1.4, build.spec:GetNonUniqueTimeLostJewelRadiusScale(jewel))

		local amulet = new("Item"):Item([[
Rarity: RARE
Test Amulet
Gold Amulet
--------
Item Level: 80
--------
Non-Unique Time-Lost Jewels have 200% increased radius
]])
		build.itemsTab:AddItem(amulet, true)
		build.itemsTab.slots["Amulet"]:SetSelItemId(amulet.id)
		build.buildFlag = true
		runCallback("OnFrame")

		assert.are.equals(3.4, build.spec:GetNonUniqueTimeLostJewelRadiusScale(jewel))
		assert.True(build.calcsTab.mainOutput.Life >= lifeAt140 + 20)
	end)

	it("applies modifiers from multiple overlapping Time-Lost jewels to a shared node", function()
		selectDiscipleOfVarashta(build.spec)
		local socketAId, socketANode, socketBId, socketBNode, sharedNodeId, sharedNode = findOverlappingSocketsAndNode(build.spec, 4, 3.4, "Normal")
		assert.is_not_nil(sharedNodeId)

		local _, baryanicNode = findNodeByName(build.spec, "Baryanic Leylines")
		assert.is_not_nil(baryanicNode)
		build.configTab.input.customMods = "Non-Unique Time-Lost Jewels have 200% increased radius"
		build.configTab:BuildModList()
		allocSingleNode(build.spec, baryanicNode)
		allocSingleNode(build.spec, socketANode)
		allocSingleNode(build.spec, socketBNode)
		allocSingleNode(build.spec, sharedNode)
		build.buildFlag = true
		runCallback("OnFrame")

		local lifeBefore = build.calcsTab.mainOutput.Life
		local manaBefore = build.calcsTab.mainOutput.Mana

		socketJewel(socketAId, [[
Rarity: RARE
Test Time-Lost A
Time-Lost Ruby
--------
Radius: Small
--------
Item Level: 80
--------
Upgrades Radius to Very Large
Small Passive Skills in Radius also grant +20 to Maximum Life
]])
		socketJewel(socketBId, [[
Rarity: RARE
Test Time-Lost B
Time-Lost Sapphire
--------
Radius: Small
--------
Item Level: 80
--------
Upgrades Radius to Very Large
Small Passive Skills in Radius also grant +15 to Maximum Mana
]])
		allocSingleNode(build.spec, baryanicNode)
		allocSingleNode(build.spec, socketANode)
		allocSingleNode(build.spec, socketBNode)
		allocSingleNode(build.spec, sharedNode)
		build.buildFlag = true
		runCallback("OnFrame")

		assert.True(build.calcsTab.mainOutput.Life >= lifeBefore + 20)
		assert.True(build.calcsTab.mainOutput.Mana >= manaBefore + 15)
	end)
end)
