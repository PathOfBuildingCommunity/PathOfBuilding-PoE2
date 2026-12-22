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
		local function runBuilder(func)
			local builder = coroutine.create(func)
			repeat
				assert(coroutine.resume(builder, calcsTab))
			until coroutine.status(builder) == "dead"
		end
		runBuilder(calcsTab.PowerBuilder)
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

		-- A useful path must not colour a node with no gain of its own.
		calcsTab.nodePowerPerPoint = true
		runBuilder(calcsTab.PowerBuilder)
		assert.are.equal(0, hidden.power.heatMapStat)
		assert.are.equal(10, adjacent.power.heatMapStat)
		assert.are.equal(15, calcsTab.powerMax.singleStat)
		assert.are.equal(10, visible.power.singleStat)
		assert.are.equal(30, visible.power.pathPower)
		assert.is_nil(visible.power.pathPowerPending)
	end)

	it("colours each stat by the path per point only when the passive itself improves that stat", function()
		newBuild()
		local damage, life = { }, { }
		local left = { type = "Normal", modKey = "same", pathDist = 2, power = { } }
		local right = { type = "Normal", modKey = "same", pathDist = 2, power = { } }
		local defensive = { type = "Normal", modKey = "defensive", pathDist = 2, power = { } }
		local neutral = { type = "Normal", modKey = "ailment", pathDist = 3, power = { } }
		left.path = { left, damage }
		right.path = { right, life }
		defensive.path = { defensive, damage }
		neutral.path = { neutral, damage, life }
		local base = {
			CombinedDPS = 100, Life = 3000, LifeUnreserved = 3000, Armour = 0, Evasion = 0,
			EnergyShield = 0, LifeRegenRecovery = 0, EnergyShieldRegenRecovery = 0,
		}
		local tab = setmetatable({
			nodePowerPerPoint = true,
			mainEnv = { grantedPassives = { }, radiusJewelList = { } },
			build = { spec = { nodes = { left, right, defensive, neutral }, tree = { clusterNodeMap = { } } } },
			miscCalculator = { function(override)
				local nodes = override.addNodes
				local output = copyTable(base)
				output.CombinedDPS = 100 + ((nodes[left] or nodes[right]) and 10 or 0) + (nodes[damage] and 30 or 0)
				output.LifeUnreserved = 3000 + (nodes[defensive] and 300 or 0) + (nodes[life] and 600 or 0)
				return output
			end, base },
		}, common.classes.CalcsTab)
		tab:PowerBuilder()
		assert.are.equal(0.10, left.power.offence)
		assert.are.equal(0.10, right.power.offence)
		assert.are.equal(0.20, left.power.heatMapOffence)
		assert.are.equal(0, left.power.heatMapDefence)
		assert.are.equal(0.05, right.power.heatMapOffence)
		assert.are.equal(0, right.power.heatMapDefence)
		assert.are.equal(0, defensive.power.heatMapOffence)
		assert.are.equal(0.05, defensive.power.heatMapDefence)
		assert.are.equal(0, neutral.power.heatMapOffence)
		assert.are.equal(0, neutral.power.heatMapDefence)
		assert.are.equal(0.20, tab.powerMax.offence)
		assert.are.equal(0.05, tab.powerMax.defence)
	end)

	it("weights recoup by hit type and includes speed in each resource's power", function()
		newBuild()
		local stats = {}
		for _, stat in ipairs(build.treeTab.powerStatList) do
			if stat.stat then stats[stat.stat] = stat end
		end
		local calcs, nodes = build.calcsTab, build.spec.nodes
		local calc, base = calcs:GetMiscCalculator()
		for _, id in ipairs({ 13542, 48774 }) do -- 20% elemental or physical
			local after = calc({ addNodes = { [nodes[id]] = true } })
			assert.are.near(0.4 * 20 / 8, calcs:CalculatePowerStat(stats.LifeRecoupPerSecond, after, base), 0.00001)
		end
		-- Glazed Flesh gives 4% to all resources. Left Ventricle adds 20% speed.
		local after = calc({ addNodes = { [nodes[23939]] = true, [nodes[4091]] = true } })
		for _, resource in ipairs({ "Life", "Mana", "EnergyShield" }) do
			local stat = stats[resource .. "RecoupPerSecond"]
			assert.are.near(0.6, calcs:CalculatePowerStat(stat, after, base), 0.00001)
		end
	end)

	it("counts skill effect duration increases and reductions separately from ailment duration", function()
		newBuild()
		local calcs, nodes = build.calcsTab, build.spec.nodes
		local stat
		for _, entry in ipairs(build.treeTab.powerStatList) do
			if entry.stat == "SkillEffectDurationInc" then stat = entry end
		end
		local calc, base = calcs:GetMiscCalculator()
		-- 8% increased and 4% reduced. Protraction also has a separate 15% ailment bonus.
		local combined = calc({ addNodes = { [nodes[19746]] = true, [nodes[71]] = true } })
		local protraction = calc({ addNodes = { [nodes[54998]] = true } })
		assert.are.equal(4, calcs:CalculatePowerStat(stat, combined, base))
		assert.are.equal(20, calcs:CalculatePowerStat(stat, protraction, base))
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
end)
