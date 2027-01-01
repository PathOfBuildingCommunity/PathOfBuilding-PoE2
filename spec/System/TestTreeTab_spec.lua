describe("TreeTab", function()
	before_each(function()
		newBuild()
	end)

	it("splits quoted tree searches without interpreting their contents as patterns", function()
		local viewer = build.treeTab.viewer
		local viewport = { x = 0, y = 0, width = 1920, height = 1080 }
		viewer.searchStr = 'Life "[" "10%" "Attack Speed"'
		viewer:Draw(build, viewport, {})
		assert.are.same({ "[", "10%", "attack speed", "life" }, viewer.searchParams)

		viewer.searchStr = "Fire Damage"
		viewer:Draw(build, viewport, {})
		assert.are.same({ "fire", "damage" }, viewer.searchParams)
		viewer.searchStr = ""
		viewer:Draw(build, viewport, {})
		assert.are.same({}, viewer.searchParams)
	end)

	it("Draws after switching between tree versions with different connector assets", function()
		local viewer = build.treeTab.viewer
		local viewport = { x = 0, y = 0, width = 1920, height = 1080 }
		viewer.zoom = 0.5
		viewer:Draw(build, viewport, {})

		local oldSpec = new("PassiveSpec"):PassiveSpec(build, "0_1")
		table.insert(build.treeTab.specList, oldSpec)
		build.treeTab:SetActiveSpec(#build.treeTab.specList)
		viewer:Draw(build, viewport, {})

		build.treeTab:SetActiveSpec(1)
		viewer:Draw(build, viewport, {})
	end)

	local function lucidDreaming()
		local spec = build.spec
		spec:SelectClass(spec.tree.classNameMap.Monk)
		spec:SelectAscendClass(spec.tree.ascendNameMap["Acolyte of Chayula"].ascendClassId)
		local node = spec.nodes[spec.tree.ascendancyMap["lucid dreaming"].id]
		assert.is_true(node.isMultipleChoiceVariant)
		return node
	end

	it("chooses and changes a multiple-choice variant through the popup", function()
		local node = lucidDreaming()
		local first, second = node.options[1].name, node.options[2].name
		assert.are_not.equal(first, second)
		build.treeTab:ModifyVariantPopup(node)
		local controls = main.popups[1].controls
		assert.are.equals(#node.options, #controls.variantSelect.list)
		for index, option in ipairs(node.options) do
			assert.are.equals(option.name, controls.variantSelect.list[index])
		end
		controls.variantSelect:SetSel(2)
		controls.save:Click()
		assert.is_true(node.alloc)
		assert.are.equals(second, node.dn)

		build.treeTab:ModifyVariantPopup(node)
		controls = main.popups[1].controls
		assert.are.equals(2, controls.variantSelect.selIndex)
		controls.variantSelect:SetSel(1)
		controls.close:Click()
		assert.are.equals(second, node.dn)

		build.treeTab:ModifyVariantPopup(node)
		controls = main.popups[1].controls
		controls.variantSelect:SetSel(1)
		controls.save:Click()
		assert.are.equals(first, node.dn)
	end)

	it("reveals and allocates only the chosen Warband's passives", function()
		local spec = build.spec
		spec:SelectClass(spec.tree.classNameMap.Duelist)
		spec:SelectAscendClass(spec.tree.ascendNameMap["Master at Arms"].ascendClassId)
		local lessons = spec.nodes[635]
		local preview = spec.nodes[65349]
		local warbands = {
			{ 52449, 15479, 29066, 15234 },
			{ 40578, 26959, 54987, 38214 },
			{ 2349, 5252, 9029, 62321 },
		}
		assert.is_true(spec:IsNodeVariantVisible(preview))
		assert.is_nil(preview.path)
		for _, ids in ipairs(warbands) do
			for _, id in ipairs(ids) do
				assert.is_false(spec:IsNodeVariantVisible(spec.nodes[id]))
				assert.is_nil(spec.nodes[id].path)
			end
		end

		for choice, ids in ipairs(warbands) do
			build.treeTab:ModifyVariantPopup(lessons)
			local controls = main.popups[1].controls
			controls.variantSelect:SetSel(choice)
			controls.save:Click()
			assert.is_true(lessons.alloc)
			assert.is_false(spec:IsNodeVariantVisible(preview))
			for otherChoice, otherIds in ipairs(warbands) do
				for _, id in ipairs(otherIds) do
					local node = spec.nodes[id]
					assert.are.equals(choice == otherChoice, spec:IsNodeVariantVisible(node))
					assert.are.equals(choice == otherChoice, node.path ~= nil)
					assert.is_nil(spec.allocNodes[id])
				end
			end
			spec:AllocNode(spec.nodes[ids[1]])
			assert.is_true(spec.nodes[ids[1]].alloc)
		end

		local xml = { }
		spec:Save(xml)
		local restored = new("PassiveSpec"):PassiveSpec(build, latestTreeVersion)
		restored:Load(xml, "warband-test.xml")
		assert.are.equals("Brinerot", restored.nodes[635].dn)
		assert.is_true(restored.nodes[2349].alloc)
		assert.is_nil(restored.nodes[40578].path)

		local linked = new("PassiveSpec"):PassiveSpec(build, latestTreeVersion)
		assert.is_nil(linked:DecodeURL(spec:EncodeURL()))
		assert.are.equals("Brinerot", linked.nodes[635].dn)
		assert.is_true(linked.nodes[2349].alloc)

		spec:Undo()
		assert.are.equals("Mutewind", lessons.dn)
		assert.is_false(spec:IsNodeVariantVisible(spec.nodes[2349]))
		spec:Redo()
		assert.are.equals("Brinerot", lessons.dn)
		spec:DeallocNode(lessons)
		assert.are.equals("Lessons in War", lessons.dn)
		assert.is_true(spec:IsNodeVariantVisible(preview))
		assert.is_nil(spec.allocNodes[2349])
	end)

	it("distinguishes variants with the same name", function()
		build.treeTab:ModifyVariantPopup(build.spec.nodes[15622])
		local options = main.popups[1].controls.variantSelect.list
		assert.are.equals(4, #options)
		assert.matches("Leylines", options[1])
		assert.matches("Remnants of Kalguur", options[2])
		assert.matches("Conductive Runes", options[3])
		assert.matches("Fragments Of The Past", options[4])
		main:ClosePopup()
	end)

	it("shows the hovered or selected variant's stats in the dropdown tooltip", function()
		local node = lucidDreaming()
		build.treeTab:ModifyVariantPopup(node)
		local dropdown = main.popups[1].controls.variantSelect
		local tooltip = dropdown.tooltip

		local function checkTooltip(mode, index)
			dropdown.tooltipFunc(tooltip, mode, index)
			local stats = node.options[index].sd
			assert.is_true(#stats > 0)
			assert.are.equals(#stats, #tooltip.lines)
			for i, stat in ipairs(stats) do
				assert.are.equals("^7" .. stat, tooltip.lines[i].text)
			end
		end

		checkTooltip("HOVER", 1)
		checkTooltip("HOVER", 2)
		checkTooltip("BODY", 1)
		dropdown.tooltipFunc(tooltip, "OUT", 1)
		assert.are.equals(0, #tooltip.lines)
		main:ClosePopup()
	end)

	it("Compare overlay highlights a node allocated in a different weapon set (issue #2189)", function()
		local spec = build.spec
		local node
		for _, other in ipairs(spec.nodes[spec.curClass.startNodeId].linked) do
			if other.type == "Normal" and not other.ascendancyName then
				node = other
				break
			end
		end
		assert.is_not_nil(node)
		spec.allocMode = 1
		spec:AllocNode(node)
		spec.allocMode = 0
		assert.is_true(node.alloc)
		assert.are.equals(1, node.allocMode)

		-- The compared tree has the same node, but allocated outside of weapon sets
		local compareSpec = build.treeTab:CopyTree(1, "Compare")
		local compareNode = compareSpec.nodes[node.id]
		assert.is_true(compareNode.alloc)
		compareNode.allocMode = 0

		local viewer = build.treeTab.viewer
		viewer.compareSpec = compareSpec
		assert.are.same({ 0, 0, 1 }, { viewer:GetCompareNodeColor(node, compareNode, spec, build) })

		-- The same weapon set in both trees is not a difference
		compareNode.allocMode = 1
		assert.are.same({ 1, 1, 1 }, { viewer:GetCompareNodeColor(node, compareNode, spec, build) })
		compareNode.allocMode = 0

		-- The overlay uses that colour when it draws the node
		local origGetCompareNodeColor = viewer.GetCompareNodeColor
		local drawnColor
		viewer.GetCompareNodeColor = function(self, drawnNode, ...)
			local r, g, b = origGetCompareNodeColor(self, drawnNode, ...)
			if drawnNode == node then
				drawnColor = { r, g, b }
			end
			return r, g, b
		end
		local ok, err = pcall(viewer.Draw, viewer, build, { x = 0, y = 0, width = 1920, height = 1080 }, {})
		viewer.GetCompareNodeColor = nil
		viewer.compareSpec = nil
		assert.is_true(ok, err)
		assert.are.same({ 0, 0, 1 }, drawnColor)
	end)

	describe("CopyTree", function()
		it("Copies a tree spec with a new name", function()
			local newTitle = "Copied Tree"
			local newSpec = build.treeTab:CopyTree(1, newTitle)

			assert.is_not.same(build.treeTab.specList[1], newSpec)
			assert.are.equals(newTitle, newSpec.title)
		end)

		it("Copies tree version from source spec", function()
			local newSpec = build.treeTab:CopyTree(1, "Copy Test")

			assert.are.equals(build.treeTab.specList[1].treeVersion, newSpec.treeVersion)
		end)

		it("Copies jewels from source spec", function()
			local newSpec = build.treeTab:CopyTree(1, "Copy Test")

			assert.are.same(build.treeTab.specList[1].jewels, newSpec.jewels)
		end)

		it("Deep copies jewel allocations", function()
			local newSpec = build.treeTab:CopyTree(1, "Copy Test")

			-- Modify source jewels
			build.treeTab.specList[1].jewels["test_node"] = "test_item"

			-- Copy should have been independent
			assert.is_nil(newSpec.jewels["test_node"])
		end)

		it("Returns new spec with next ID", function()
			local newSpec = build.treeTab:CopyTree(1, "Copy Test")

			assert.are.equals(2, newSpec.id)
		end)

		it("Adds copied spec to specList", function()
			build.treeTab:CopyTree(1, "Copy Test")

			assert.are.equals(2, #build.treeTab.specList)
			assert.is_not_nil(build.treeTab.specList[2])
		end)

		it("Copies the default spec with a suffix", function()
			local newSpec = build.treeTab:CopyTree(1)

			assert.are.equals("Default (Copy)", newSpec.title)
		end)

		it("Appends suffix to source title when no name provided", function()
			build.treeTab.specList[1].title = "My Tree"
			local newSpec = build.treeTab:CopyTree(1)

			assert.are.equals("My Tree (Copy)", newSpec.title)
		end)

		it("Copies allocNodes, weaponSets, and class info via undo state", function()
			-- Get an existing allocated node (class start node is always allocated)
			local classStartNodeId = build.treeTab.specList[1].curClass.startNodeId
			local classStartNode = build.treeTab.specList[1].allocNodes[classStartNodeId]

			-- Set allocMode on the node
			classStartNode.allocMode = 1

			-- Set class/ascendancy
			build.treeTab.specList[1].curClassId = 1
			build.treeTab.specList[1].curAscendClassId = 1

			-- Add a hash override
			build.treeTab.specList[1].hashOverrides = { [100] = { isAttribute = true, dn = "Strength" } }

			local newSpec = build.treeTab:CopyTree(1, "Copy Test")

			-- weaponSets should be copied via allocMode on nodes
			assert.are.equals(1, newSpec.allocNodes[classStartNodeId].allocMode)

			-- class info should be copied
			assert.are.equals(build.treeTab.specList[1].curClassId, newSpec.curClassId)
			assert.are.equals(build.treeTab.specList[1].curAscendClassId, newSpec.curAscendClassId)

			-- hashOverrides should be deep copied
			assert.is_not_nil(newSpec.hashOverrides)
			assert.is_not_nil(newSpec.hashOverrides[100])
			assert.are.equals("Strength", newSpec.hashOverrides[100].dn)
		end)

		it("Copies node notes", function()
			local sourceSpec = build.treeTab.specList[1]
			local nodeId = sourceSpec.curClass.startNodeId
			sourceSpec.nodeNotes[nodeId] = "Keep this note"

			local newSpec = build.treeTab:CopyTree(1, "Copy Test")

			assert.are.equals("Keep this note", newSpec.nodeNotes[nodeId])
			sourceSpec.nodeNotes[nodeId] = "Changed"
			assert.are.equals("Keep this note", newSpec.nodeNotes[nodeId])
		end)

		it("Handles copying when source has no jewels", function()
			build.treeTab.specList[1].jewels = {}
			local newSpec = build.treeTab:CopyTree(1, "Copy Test")

			assert.are.same({}, newSpec.jewels)
		end)

		it("Handles copying when source has no allocNodes", function()
			local oldAlloc = build.treeTab.specList[1].allocNodes
			build.treeTab.specList[1].allocNodes = nil
			-- CreateUndoState needs allocNodes to exist, so we set it to empty table
			-- but the original spec may have had no allocations
			build.treeTab.specList[1].allocNodes = {}
			local newSpec = build.treeTab:CopyTree(1, "Copy Test")
			build.treeTab.specList[1].allocNodes = oldAlloc

			assert.is_not_nil(newSpec)
		end)
	end)

	describe("CopyTree integration", function()
		it("Copies multiple times with unique IDs", function()
			local copy1 = build.treeTab:CopyTree(1, "Copy 1")
			local copy2 = build.treeTab:CopyTree(1, "Copy 2")

			assert.are.equals(2, copy1.id)
			assert.are.equals(3, copy2.id)
		end)

		it("Copies from copied spec", function()
			local copy1 = build.treeTab:CopyTree(1, "Copy 1")
			local copy2 = build.treeTab:CopyTree(2, "Copy 2")

			assert.are.equals(copy1.treeVersion, copy2.treeVersion)
			assert.are.equals("Copy 2", copy2.title)
		end)
	end)

	describe("SpecStateManagement", function()
		it("Preserves tree allocations across spec switches", function()
			build.treeTab:CopyTree(1, "Copy 1")

			-- Allocate a node in original
			build.treeTab.specList[1].allocNodes = { [1] = true }

			build.treeTab:SetActiveSpec(1)
			assert.is_not_nil(build.treeTab.specList[1].allocNodes[1])

			build.treeTab:SetActiveSpec(2)
			build.treeTab.specList[2].allocNodes = { [2] = true }

			build.treeTab:SetActiveSpec(1)
			assert.is_not_nil(build.treeTab.specList[1].allocNodes[1])
			assert.is_nil(build.treeTab.specList[1].allocNodes[2])
		end)
	end)

	describe("Power stat calculation", function()
		it("uses minion output for non-FullDPS stats when minion output is available", function()
			local selection = { stat = "AverageDamage" }
			local outputWithNode = { AverageDamage = 10, Minion = { AverageDamage = 250 } }
			local baseOutput = { AverageDamage = 10, Minion = { AverageDamage = 100 } }

			assert.are.equals(150, build.calcsTab:CalculatePowerStat(selection, outputWithNode, baseOutput))
		end)

		it("uses player output for FullDPS even when minion output is available", function()
			local selection = { stat = "FullDPS" }
			local outputWithNode = { FullDPS = 250, Minion = { FullDPS = 1000 } }
			local baseOutput = { FullDPS = 100, Minion = { FullDPS = 1000 } }

			assert.are.equals(150, build.calcsTab:CalculatePowerStat(selection, outputWithNode, baseOutput))
		end)
	end)

	it("finds timeless jewel seeds, adds the jewel, conquers the tree with it and copies a trade search", function()
		-- In game, Heroic Tragedy 5998 in socket 60735 turns Staggering Wounds into Natural Energies
		local naturalEnergies
		for _, legionNode in pairs(build.spec.tree.legion.nodes) do
			if legionNode.dn == "Natural Energies" then
				naturalEnergies = legionNode.id
			end
		end
		build.timelessData.jewelType = { id = 6 }
		build.timelessData.conquerorType = { id = 3 }
		build.timelessData.jewelSocket = { id = 60735 }
		build.timelessData.searchList = naturalEnergies .. ", 1, 0, 0"
		build.treeTab:FindTimelessJewel()
		local controls = main.popups[1].controls
		controls.searchButton.onClick()

		local results = build.timelessData.searchResults
		local index
		for i, result in ipairs(results) do
			if result.seed == 5998 then
				index = i
			end
		end
		assert.is_not_nil(index)
		assert.is_truthy(isValueInArray(results[index][naturalEnergies].targetNodeNames, "Staggering Wounds"))

		controls.searchResults:OnSelClick(index, results[index], true)
		local item = build.itemsTab.items[build.itemsTab.itemOrderList[#build.itemsTab.itemOrderList]]
		assert.are.equal("Heroic Tragedy", item.title:match("^Heroic Tragedy"))
		assert.are.equal(5998, item.jewelData.conqueredBy.id)
		assert.are.same({ id = 2, type = "kalguur" }, item.jewelData.conqueredBy.conqueror)

		build.spec:AllocNode(build.spec.nodes[60735])
		build.spec.jewels[60735] = item.id
		build.itemsTab.sockets[60735]:SetSelItemId(item.id)
		build.spec:BuildAllDependsAndPaths()
		assert.are.equal("Natural Energies", build.spec.nodes[61104].dn)

		local copied
		local originalCopy = _G.Copy
		_G.Copy = function(text) copied = text end
		controls.searchTradeButton.onClick()
		_G.Copy = originalCopy
		assert.is_truthy(copied:find("/trade2/search/poe2/", 1, true))
		while main.popups[1] do
			main:ClosePopup()
		end
	end)

	it("generates timeless jewel fallback weights for stats that the build does and doesn't have", function()
		build.timelessData.jewelType = { id = 6 }
		build.timelessData.conquerorType = { id = 2 }
		build.timelessData.jewelSocket = { id = 60735 }
		build.treeTab:FindTimelessJewel()
		local controls = main.popups[1].controls
		local function generate(stat)
			for index, entry in ipairs(controls.fallbackWeightsList.list) do
				if entry.stat == stat then
					controls.fallbackWeightsList.selIndex = index
				end
			end
			assert.are.equal(stat, controls.fallbackWeightsList.list[controls.fallbackWeightsList.selIndex].stat)
			controls.fallbackWeightsButton.onClick()
			local weights = { }
			for id, weight in controls.searchListFallback.buf:gmatch("([%w_]+), ([^,]+), [^\n]+") do
				weights[id] = tonumber(weight)
			end
			return weights
		end

		-- The build has no minion
		assert.are.same({ }, generate("MinionLife"))
		-- Less damage taken is better, so its weights are positive too
		for _, stat in ipairs({ "Life", "LightningTakenHit" }) do
			local weights = generate(stat)
			assert.is_not_nil(next(weights))
			for _, weight in pairs(weights) do
				assert.is_true(weight > 0)
			end
		end
		main:ClosePopup()
	end)
end)
