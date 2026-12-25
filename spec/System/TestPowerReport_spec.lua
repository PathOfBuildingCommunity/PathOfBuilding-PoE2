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

	it("keeps item ranges in the worker snapshot without replacing the live modifiers", function()
		newBuild()
		local item = new("Item"):Item([[Rarity: RARE
Test Jewel
Ruby
Implicits: 0
{range:0.667}+(10-20) to Strength]])
		build.itemsTab:AddItem(item, true)
		local mods = item.explicitModLines
		local range = mods[1].range
		assert.is_not_nil(range)
		local snapshot, normal = { }, { }
		local yielded = false
		build.itemsTab:Save(snapshot, function() yielded = true end)
		assert.is_true(yielded)
		assert.is_true(item.explicitModLines == mods)
		assert.are.equal(range, mods[1].range)
		build.itemsTab:Save(normal)
		assert.are.same(normal, snapshot)
	end)

	it("keeps unsaved notes and tree searches dirty after a report snapshot", function()
		newBuild()
		local notes, viewer = build.notesTab, build.treeTab.viewer
		local savedNotes, savedSearch = notes.lastContent, viewer.searchStrSaved
		notes.controls.edit:SetText("work in progress")
		viewer.searchStr = "speed"
		build.configTab.modFlag, build.treeTab.modFlag = true, true
		assert.is_string(build:SaveDB("power report", function() end))
		assert.are.equal(savedNotes, notes.lastContent)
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

describe("Power Report workers", function()
	local json = require("dkjson")
	local pool, ids, now
	local originalLaunch, originalPath, originalScripts, originalMessage, originalRequest, originalTime
	before_each(function()
		originalLaunch, originalPath, originalScripts = LaunchSubScript, GetScriptPath, launch.subScripts
		originalMessage, originalRequest, originalTime = PowerReportWorkerMessage, PowerReportWorkerRequest, GetTime
		launch.subScripts, ids, now = { }, { }, 0
		_G.GetTime = function() return now end
		_G.GetScriptPath = function() return "." end
		_G.LaunchSubScript = function(_, _, _, id)
			table.insert(ids, id)
			return id
		end
		pool = LoadModule("Modules/PowerReportWorker")
	end)

	after_each(function()
		_G.LaunchSubScript, _G.GetScriptPath, launch.subScripts = originalLaunch, originalPath, originalScripts
		_G.PowerReportWorkerMessage, _G.PowerReportWorkerRequest, _G.GetTime = originalMessage, originalRequest, originalTime
	end)

	-- Stand in for SimpleGraphic's message delivery, leaving scheduling to the pool.
	local function receive(id)
		local raw = PowerReportWorkerRequest(id)
		if raw and raw ~= "stop" then
			local request = json.decode(raw)
			return request, function(result)
				PowerReportWorkerMessage(id, request.generation, request.seq, json.encode(result))
			end
		end
	end

	local function warm()
		for _, id in ipairs(ids) do
			PowerReportWorkerMessage(id, 0, 0, "warm")
		end
	end

	local function job(id)
		return { override = { addNodes = { [{ id = id }] = true } } }
	end

	it("preserves an infinite maximum hit for an immune character", function()
		local stats = LoadModule("Modules/PowerReportStats")
		local metric = { stat = "ChaosMaximumHitTaken" }
		local encoded = stats.encode({ ChaosMaximumHitTaken = math.huge }, metric)
		assert.are.equal(math.huge, stats.decode(encoded, metric.stat).ChaosMaximumHitTaken)
	end)

	it("preserves minion values and applies damage-taken transforms only once", function()
		local stats = LoadModule("Modules/PowerReportStats")
		local output = { Life = 300, Minion = { Life = 70 }, FireTakenHit = 12.25 }
		local checked = 0
		for _, metric in ipairs(data.powerStatList) do
			if metric.stat == "MinionLife" or metric.stat == "FireTakenHit" then
				local restored = stats.decode(stats.encode(output, metric), metric.stat)
				assert.are.equal(metric.stat == "MinionLife" and 70 or -12.25,
					data.powerStatList.GetFromOutput(restored, metric))
				checked = checked + 1
			end
		end
		assert.are.equal(2, checked)
	end)

	it("discards a stale hover and retries a lost comparison without counting it as a score", function()
		pool.Warm(3)
		warm()
		local report = pool.Start(3, "<build/>", "FullDPS", 100)
		for _, id in ipairs(ids) do
			local _, reply = receive(id)
			reply(100)
		end
		local tab = setmetatable({
			build = { spec = { allocMode = 0 } }, mainEnv = { grantedPassives = { } },
			powerReportWorker = report, powerBuilder = true,
		}, common.classes.CalcsTab)
		local node = { id = 5, intuitiveLeapLikesAffecting = { } }
		local other = { id = 8, alloc = true }
		node.path = { node, other }
		local first = tab:UpdatePowerReportHover(node)
		now = 99
		tab:UpdatePowerReportHover(node)
		assert.is_nil(report.hover)
		local work = job(node.id)
		local evaluate, progress = report:Evaluator({ work }, error)
		local builder = coroutine.create(function() return evaluate(work.override) end)
		local score
		local function hoverReply()
			assert(coroutine.resume(builder))
			local helper, respond
			for _, id in ipairs(ids) do
				local request, reply = receive(id)
				if request and request.tooltip then
					helper, respond = id, reply
				elseif request then
					score = reply
				end
			end
			assert.is_not_nil(respond)
			return respond, helper
		end
		now = 100
		tab:UpdatePowerReportHover(node)
		local stale = hoverReply()
		local second = tab:UpdatePowerReportHover(other)
		stale({ { Life = "1" }, { Life = "2" } })
		assert.is_nil(first.outputs)
		assert.is_nil(second.outputs)
		now = 200
		tab:UpdatePowerReportHover(other)
		local _, lost = hoverReply()
		launch:OnSubError(lost, "lost worker")
		local retry = hoverReply()
		retry({ { Life = "120", Minion = { Life = "17" } } })
		assert.are.equal(17, second.outputs[1].Minion.Life)
		assert.are.equal(0, progress())
		score({ 130 })
		local ok, output = coroutine.resume(builder)
		assert(ok)
		assert.are.equal(130, output.FullDPS)
		assert.are.equal(1, progress())
		tab:CancelPowerReportWorker()
		assert.is_nil(tab:UpdatePowerReportHover(other))
	end)

	it("resumes after the local sample and retries an incomplete batch off the UI", function()
		pool.Warm(3)
		local report = pool.Start(3, "<build/>", "FullDPS", 100)
		local jobs = { job(1), job(2), job(3), job(4), job(5) }
		local evaluate, progress = report:Evaluator(jobs, error, 1)
		assert.are.equal(1, progress())
		local builder = coroutine.create(function()
			for i = 2, #jobs do
				assert.are.equal(i, evaluate(jobs[i].override).FullDPS)
			end
		end)
		assert(coroutine.resume(builder))
		warm()
		local failedBatch = false
		while coroutine.status(builder) ~= "dead" do
			assert(coroutine.resume(builder))
			local received = false
			for _, id in ipairs(ids) do
				local request, reply = receive(id)
				if request then
					received = true
					for _, task in ipairs(request.jobs or { }) do
						assert.are_not.equal(1, task.add[1], "the desktop already scored the first node")
					end
					if request.snapshot then
						reply(100)
					elseif not failedBatch then
						failedBatch = true
						reply({ })
					else
						local scores = { }
						for i, task in ipairs(request.jobs) do
							scores[i] = task.add[1]
						end
						reply(scores)
					end
				end
			end
			assert(received or coroutine.status(builder) == "dead", "no worker made progress")
		end
		assert.is_true(failedBatch)
		assert.are.equal(#jobs, progress())
	end)

	it("rescores an optimizer batch locally if the first passive disagrees despite a matching baseline", function()
		pool.Warm(1)
		warm()
		local report = pool.Start(1, "<build/>", "FullDPS", 100, { stat = "FullDPS" })
		local _, ready = receive(ids[1])
		ready(100)
		local jobs = { job(1), job(2), job(3), job(4) }
		local evaluate = report:Evaluator(jobs, function(override)
			return { FullDPS = 100 + next(override.addNodes).id }
		end)
		assert.are.equal(101, evaluate(jobs[1].override).FullDPS)
		local request, reply = receive(ids[1])
		assert.are.equal(2, #request.jobs)
		reply({ 999, 1000 })
		for i = 2, #jobs do
			assert.are.equal(100 + i, evaluate(jobs[i].override).FullDPS)
		end
	end)

	it("stops instead of scoring on the UI when all baselines disagree", function()
		pool.Warm(3)
		warm()
		local report = pool.Start(3, "<build/>", "FullDPS", 100)
		for _, id in ipairs(ids) do
			local _, reply = receive(id)
			reply(99)
		end
		local work = job(1)
		local evaluate = report:Evaluator({ work }, error)
		local failure
		local tab = setmetatable({
			build = {
				treeTab = { FailPowerReport = function(_, message) failure = message end },
				powerBuilderCallback = function() error("published a partial report") end,
			},
			powerBuilder = coroutine.create(function() evaluate(work.override) end),
			powerReportWorker = report,
		}, common.classes.CalcsTab)
		tab:BuildPower()
		assert.matches("No Power Report workers", failure)
		assert.is_nil(tab.powerBuilder)
		assert.is_nil(tab.powerReportWorker)
	end)
end)
