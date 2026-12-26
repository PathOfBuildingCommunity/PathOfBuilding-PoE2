describe("PowerReportListControl", function()
	local PowerReportListControl

	before_each(function()
		LoadModule("Classes/PowerReportListControl")
		PowerReportListControl = common.classes.PowerReportListControl
	end)

	local function relist(originalList, showClusters, allocated)
		local control = {
			originalList = originalList,
			showClusters = showClusters or false,
			allocated = allocated or false,
		}
		PowerReportListControl.ReList(control)
		return control.list
	end

	it("Show Unallocated excludes allocated nodes", function()
		local list = relist({
			{ name = "allocated", power = 10, pathDist = 1, allocated = true },
			{ name = "unallocated", power = 5, pathDist = 1, allocated = false },
		}, false, false)

		assert.are.equal(1, #list)
		assert.are.equal("unallocated", list[1].name)
	end)

	it("Show Allocated includes allocated nodes", function()
		local list = relist({
			{ name = "allocated", power = -10, pathDist = 1, allocated = true },
			{ name = "unallocated", power = 5, pathDist = 1, allocated = false },
		}, false, true)

		assert.are.equal(1, #list)
		assert.are.equal("allocated", list[1].name)
	end)
end)

describe("PowerBuilder", function()
	it("calculates multi-node paths for report rows and keeps standalone heat map scores", function()
		newBuild()
		local connector = { }
		local hidden = { type = "Normal", modKey = "hidden", pathDist = 2, power = { } }
		local visible = { type = "Notable", modKey = "visible", pathDist = 2, power = { } }
		local mastery = { type = "Mastery", modKey = "mastery", pathDist = 2, power = { } }
		local allocated = { type = "Normal", modKey = "allocated", alloc = true, pathDist = 0, power = { } }
		local adjacent = { type = "Normal", modKey = "adjacent", pathDist = 1, power = { } }
		for _, node in ipairs({ hidden, visible, mastery }) do
			node.path = { node, connector }
		end
		allocated.depends = { allocated, connector }
		adjacent.path = { adjacent }

		local pathCalls = 0
		local calcsTab = setmetatable({
			powerStat = { stat = "TotalDPS" },
			mainEnv = { grantedPassives = { }, radiusJewelList = { } },
			build = {
				treeTab = build.treeTab,
				spec = { nodes = { hidden, visible, mastery, allocated, adjacent }, tree = { clusterNodeMap = { } } },
			},
			miscCalculator = { function(override)
				local nodes = override.addNodes or override.removeNodes
				local dps = 100
				if nodes[connector] then
					pathCalls = pathCalls + 1
					dps = override.removeNodes and 90 or 130
				elseif not nodes[hidden] and not nodes[allocated] then
					dps = 110
				end
				return { TotalDPS = dps }
			end, { TotalDPS = 100 } },
		}, common.classes.CalcsTab)
		local function runBuilder(func, prepareWorker)
			local builder = coroutine.create(func)
			repeat
				assert(coroutine.resume(builder, calcsTab, prepareWorker))
			until coroutine.status(builder) == "dead"
		end
		local prepared = false
		runBuilder(calcsTab.PowerBuilder, function()
			-- The tree draws between snapshot slices, before scoring begins.
			assert.are.equal(0, calcsTab.powerMax.singleStat)
			prepared = true
			coroutine.yield()
		end)
		assert.is_true(prepared)
		assert.are.equal(0, pathCalls)
		assert.is_true(visible.power.pathPowerPending)
		runBuilder(calcsTab.PathPowerBuilder)

		assert.are.equal(2, pathCalls)
		assert.is_nil(visible.power.pathPowerPending)
		assert.are.equal(0, hidden.power.singleStat)
		assert.are.equal(10, mastery.power.singleStat)
		assert.are.equal(10, adjacent.power.pathPower)
		assert.are.equal(30, visible.power.pathPower)
		assert.are.equal(0, allocated.power.singleStat)
		assert.are.equal(-10, allocated.power.pathPower)

		-- Helpers transport this same scalar. A flat MinionLife field would read as zero.
		calcsTab.powerStat = { stat = "MinionLife" }
		calcsTab.miscCalculator = { function(override)
			local nodes = override.addNodes or override.removeNodes
			return { Minion = { Life = nodes[connector] and 130 or 110 } }
		end, { Minion = { Life = 100 } } }
		runBuilder(calcsTab.PowerBuilder)
		runBuilder(calcsTab.PathPowerBuilder)
		assert.are.equal(10, visible.power.singleStat)
		assert.are.equal(30, visible.power.pathPower)
	end)

	it("marks power stats that only the EHP pass sets as requiresEHP", function()
		newBuild()
		local calcFunc = build.calcsTab:GetMiscCalculator()
		local withEHP = calcFunc({ }, false, nil, false)
		local withoutEHP = calcFunc({ }, false, nil, true)
		for _, powerStat in ipairs(data.powerStatList) do
			if powerStat.stat and withEHP[powerStat.stat] ~= nil and withoutEHP[powerStat.stat] == nil then
				assert.is_true(powerStat.requiresEHP, powerStat.stat .. " is only set by the EHP pass")
			end
		end
	end)

	it("keeps item ranges in the worker snapshot without replacing the live modifiers", function()
		newBuild()
		local item = new("Item"):Item([[Rarity: RARE
Test Jewel
Ruby
Implicits: 0
{range:0.667}+(10-20) to Strength]])
		build.itemsTab:AddItem(item, true)
		local rune = { line = "+5 to Strength", rune = true }
		item.runeModLines = { rune }
		item.socketedAugmentItemEffectModifier = 0.2
		local mods = item.explicitModLines
		local range = mods[1].range
		assert.is_not_nil(range)
		local snapshot, normal = { }, { }
		local yielded = false
		build.itemsTab:Save(snapshot, function() yielded = true end)
		assert.is_true(yielded)
		assert.is_nil(rune.displayValueScalar)
		assert.is_true(item.explicitModLines == mods)
		assert.are.equal(range, mods[1].range)
		build.itemsTab:Save(normal)
		assert.are.same(normal, snapshot)
	end)

	it("preserves the notes editor and unsaved tree search during a report snapshot", function()
		newBuild()
		local notes, viewer = build.notesTab, build.treeTab.viewer
		local savedSearch = viewer.searchStrSaved
		notes.controls.edit:SetText("^1work in progress")
		notes:SetShowColorCodes(true)
		local displayedNotes = notes.controls.edit.buf
		viewer.searchStr = "speed"
		build.configTab.modFlag, build.treeTab.modFlag = true, true
		assert.is_string(build:SaveDB("power report", function() end))
		assert.is_true(notes.showColorCodes)
		assert.are.equal(displayedNotes, notes.controls.edit.buf)
		assert.are.equal(savedSearch, viewer.searchStrSaved)
		assert.is_true(build.configTab.modFlag and build.treeTab.modFlag)
	end)

	it("refreshes the report without discarding pending character edits", function()
		newBuild()
		build.buildFlag = false
		build.calcsTab.powerBuildFlag = false
		build.treeTab:SetPowerCalc({ stat = "TotalDPS" })
		assert.is_false(build.buildFlag)
		assert.is_true(build.calcsTab.powerBuildFlag)
		build.buildFlag = true
		build.treeTab:SetPowerCalc({ stat = "TotalDPS" })
		assert.is_true(build.buildFlag)
	end)

	it("draws the first heat map during a spec switch and stops it on the P shortcut", function()
		newBuild()
		build.viewMode = "TREE"
		local tree = build.treeTab
		local viewport = { x = 0, y = 0, width = 1920, height = 1080 }
		table.insert(tree.specList, new("PassiveSpec"):PassiveSpec(build, build.spec.treeVersion))
		local toggle = { type = "KeyDown", key = "p" }
		tree:Draw(viewport, { { type = "KeyDown", key = "DOWN" }, toggle })
		assert.are.equal(2, tree.activeSpec)
		assert.is_true(tree.viewer.showHeatMap)
		runCallback("OnFrame")
		assert.is_not_nil(build.calcsTab.powerBuilder)
		tree:Draw(viewport, { toggle })
		assert.is_nil(build.calcsTab.powerBuilder)
		assert.is_false(tree.powerBuilderToastActive)
	end)
end)
