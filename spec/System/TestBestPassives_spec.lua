describe("Show Best", function()
	local findBestPassives = LoadModule("Modules/BestPassives")
	local spec, root

	before_each(function()
		root = { id = 0, linked = { }, alloc = true }
		spec = { nodes = { [0] = root } }
	end)

	local function add(parent, score, defence)
		local node = {
			id = #spec.nodes + 1, linked = { parent }, path = { },
			power = { singleStat = score, defence = defence },
		}
		spec.nodes[node.id] = node
		table.insert(parent.linked, node)
		node.path[1] = node
		for _, other in ipairs(parent.path or { }) do
			table.insert(node.path, other)
		end
		return node
	end

	local function sum(nodes)
		local score, defence = 0, 0
		for node in pairs(nodes) do
			score = score + (node.power.singleStat or 0)
			defence = defence + (node.power.defence or 0)
		end
		return score, defence
	end

	local function solve(points, evaluate, granted, previous, reference, excluded, required)
		return findBestPassives(spec, granted or { }, points, evaluate or sum, function() end, previous, reference, excluded, required)
	end

	it("routes around excluded travel and rejects excluded nodes in cached plans", function()
		local blocked, keystone = add(root, 1), add(root, 500)
		local target = add(blocked, 100)
		local a = add(root, 0)
		local b = add(a, 0)
		table.insert(b.linked, target)
		table.insert(target.linked, b)
		local excluded = { [blocked.id] = true, [keystone.id] = true }
		local old = { [blocked] = true, [target] = true }
		local function score(nodes)
			assert.is_nil(nodes[blocked])
			assert.is_nil(nodes[keystone])
			return sum(nodes)
		end
		local nodes, count = solve(3, score, nil, old, { [keystone] = true }, excluded)
		assert.are.equal(3, count)
		assert.is_true(nodes[a] and nodes[b] and nodes[target])
		assert.are.equal(blocked, target.path[2])
		local _, tooFar = solve(2, score, nil, old, nil, excluded)
		assert.are.equal(0, tooFar)
	end)

	it("fits the most required passives before comparing gains, counting shared travel once", function()
		local a, b = add(root, 1), add(root, 2)
		local left, right = add(a, -10), add(b, 0)
		local shared = add(root, 0)
		for _, n in ipairs({ left, right }) do
			table.insert(n.linked, shared)
			table.insert(shared.linked, n)
		end
		local tempting = add(add(root, 500), 500)
		local required = { [left.id] = true, [right.id] = true, [tempting.id] = true }
		local both, cost = solve(3, nil, nil, nil, nil, nil, required)
		assert.are.equal(3, cost)
		assert.is_true(both[shared] and both[left] and both[right])
		local one = solve(2, nil, nil, nil, nil, nil, required)
		assert.is_true(one[tempting])
		local detour = solve(2, nil, nil, nil, nil, { [tempting.id] = true }, required)
		assert.is_true(detour[b] and detour[right])
	end)

	it("keeps temporary marks mutually exclusive across previews until the search is closed", function()
		newBuild()
		local calcs, controls = build.calcsTab, build.treeTab.controls
		controls.treeHeatMap.changeFunc(true)
		controls.showBest:Click()
		build.treeTab:ToggleSearchExclusion(56349)
		build.treeTab:ToggleSearchExclusion(45918)
		calcs.powerBuildFlag = true
		calcs:BuildPower()
		assert.is_true(calcs.best.excluded[56349] and calcs.best.excluded[45918])
		controls.optimizeDefense:Click()
		assert.is_nil(calcs.best)
		assert.is_true(build.treeTab.travel.excluded[56349])
		build.treeTab:ToggleSearchMark(56349, "required")
		assert.is_nil(build.treeTab.travel.excluded[56349])
		assert.is_true(build.treeTab.travel.required[56349])
		build.treeTab:ToggleSearchMark(45918, "required")
		assert.matches("2 required nodes unreachable", build.treeTab:RequiredNodeWarning(build.treeTab.travel))
		build.treeTab:ToggleSearchExclusion(45918)
		controls.optimizeOffense:Click()
		controls.optimizeTree:Click()
		controls.showBest:Click()
		assert.is_nil(build.treeTab.travel)
		assert.is_true(calcs.best.required[56349])
		assert.matches("1 required node unreachable", build.treeTab:RequiredNodeWarning(calcs.best))
		assert.is_nil(calcs.best.excluded[56349])
		assert.is_true(calcs.best.excluded[45918])
		controls.showBest:Click()
		assert.is_nil(calcs.best)
		controls.showBest:Click()
		assert.is_nil(calcs.best.excluded)
		assert.is_nil(calcs.best.required)
		controls.treeHeatMap.changeFunc(false)
		assert.is_nil(calcs.best)
	end)

	it("caches exact sets only for one search and keeps equal-looking passives distinct", function()
		local a, b = add(root, 1), add(root, 1)
		local preferred, seen = b, { }
		local function score(nodes)
			local key = (nodes[a] and 1 or 0) + (nodes[b] and 2 or 0)
			assert.is_nil(seen[key])
			seen[key] = true
			return nodes[preferred] and 2 or 1, 0
		end
		assert.is_true(solve(1, score)[b])
		assert.is_true(seen[1] and seen[2])
		preferred, seen = a, { }
		assert.is_true(solve(1, score)[a])
	end)

	it("preserves worker plan order, shared paths and close scores", function()
		local input = "0 0 0\n0 0 0\n1 1 100\n2 1.0000000000000002 0\n"
		assert.are.equal("2 4 1 3", LoadModule("Modules/BestPassives", "workerPlans", 2, 2, input))
		input = "0 0 0\n0 2 0\n1 3 0\n1 3 0\n"
		assert.are.equal("1 3 4", LoadModule("Modules/BestPassives", "workerPlans", 3, 1, input))
	end)

	it("scores the same allocations in order when workers finish backwards and one fails", function()
		for i = 1, 530 do
			add(root, i % 7, i % 3)
		end
		local function key(nodes)
			local ids = { }
			for node in pairs(nodes) do
				table.insert(ids, node.id)
			end
			table.sort(ids)
			return table.concat(ids, ",")
		end
		local visits, nextVisit = { }, 1
		local expected = solve(6, function(nodes)
			table.insert(visits, key(nodes))
			return sum(nodes)
		end)
		local jobs, scripts = { }, { subScripts = { }, RegisterSubScript = launch.RegisterSubScript }
		local env = setmetatable({
			launch = scripts,
			os = { getenv = function() return "4" end },
			GetScriptPath = function() return "." end,
			LaunchSubScript = function(script, _, _, ...)
				table.insert(jobs, assert(loadstring(script))(...))
				return #jobs
			end,
		}, { __index = _G })
		local parallel = setfenv(assert(loadfile("Modules/BestPassives.lua")), env)()
		local tab = setmetatable({ build = { }, best = { }, BuildBestPassives = function(self, best)
			best.nodes = parallel(spec, { }, 6, function(nodes)
				assert.are.equal(visits[nextVisit], key(nodes))
				nextVisit = nextVisit + 1
				return sum(nodes)
			end, function() end)
		end }, common.classes.CalcsTab)
		repeat
			tab:BuildPower()
			for id = #jobs, 1, -1 do
				if scripts.subScripts[id] then
					if id == 1 then
						launch.OnSubError(scripts, id, "simulated failure")
					else
						launch.OnSubFinished(scripts, id, jobs[id])
					end
				end
			end
		until tab.best.nodes
		assert.is_true(#jobs >= 2)
		assert.are.equal(#visits + 1, nextVisit)
		assert.are.equal(key(expected), key(tab.best.nodes))
	end)

	it("visits prefetched candidates in serial order even when scores arrive backwards", function()
		for i = 1, 80 do add(root, i % 4, i % 2) end
		local function key(nodes)
			local ids = { }
			for node in pairs(nodes) do table.insert(ids, node.id) end
			table.sort(ids)
			return table.concat(ids, ",")
		end
		local visits, nextVisit, hits = { }, 1, 0
		local expected = solve(4, function(nodes)
			visits[#visits + 1] = key(nodes)
			return sum(nodes)
		end)
		local function batch(trials)
			local results = { }
			for i = #trials, 1, -1 do results[i] = { sum(trials[i]) } end
			return results
		end
		local actual = findBestPassives(spec, { }, 4, function(nodes, raw)
			assert.are.equal(visits[nextVisit], key(nodes))
			nextVisit = nextVisit + 1
			if raw then
				hits = hits + 1
				assert.same({ sum(nodes) }, raw)
				return unpack(raw)
			end
			return sum(nodes)
		end, function() end, nil, nil, nil, nil, batch)
		assert.is_true(hits > 0)
		assert.are.equal(#visits + 1, nextVisit)
		assert.are.equal(key(expected), key(actual))
	end)

	it("pays for three shared travel nodes once and takes both notables", function()
		local tempting = add(add(root), 14)
		local first = add(root)
		local second = add(first)
		local third = add(second)
		local left, right = add(third, 20), add(third, 20)
		local small = solve(2)
		assert.is_true(small[tempting])
		local nodes, count = solve(5)
		assert.are.equal(5, count)
		assert.is_true(nodes[first] and nodes[second] and nodes[third] and nodes[left] and nodes[right])
		assert.is_nil(nodes[tempting])
		assert.is_nil(left.alloc)
	end)

	it("prioritises any DPS gain and spends spare points on defence", function()
		local defence = add(root, 0, 100)
		local offence = add(root, 0.001)
		add(root, 0, 50)
		local one = solve(1)
		assert.is_true(one[offence])
		local two = solve(2)
		assert.is_true(two[offence] and two[defence])
		offence.power.singleStat = 0
		assert.is_true(solve(1)[defence])
	end)

	it("checks whole allocations when their effects are not additive", function()
		local a, b = add(root, 10), add(root, 9)
		local c = add(root, 8)
		local nodes = solve(2, function(set)
			if set[b] and set[c] then
				return 50, 0
			end
			return sum(set)
		end)
		assert.is_true(nodes[b] and nodes[c])
		assert.is_nil(nodes[a])
	end)

	it("finds a stronger three-point branch plus a separate passive before four points are refunded", function()
		local trunk = add(root, 100)
		local cold = trunk
		for i = 1, 4 do
			cold = add(cold, 5)
		end
		local speed = add(add(add(trunk, 1), 1), 1)
		local spell = add(trunk, 4.5)
		-- The standalone estimates favour damage. On the completed build,
		-- cast speed wins, but no single swap can reach the notable.
		for i = 1, 25 do
			add(trunk, 4)
		end
		local function score(nodes)
			local damage = sum(nodes)
			if nodes[trunk] and nodes[speed] then
				damage = damage + 18 + (nodes[spell] and 3 or 0)
			end
			return damage, 0
		end
		local nodes, count = solve(5, score)
		assert.are.equal(5, count)
		assert.are.equal(128.5, (score(nodes)))
		assert.is_true(nodes[trunk] and nodes[speed] and nodes[spell])
		assert.is_nil(nodes[cold])
		assert.are.equal(1, speed.power.singleStat)
	end)

	it("can fund one branch from separate leaves without trading away DPS for defence", function()
		local trunk = add(root, 100)
		for i = 1, 4 do
			add(trunk, 5)
		end
		local tip = add(add(add(add(trunk, 1), 1), 1), 1)
		for i = 1, 25 do
			add(trunk, 4)
		end
		local bonus = 15
		local function score(nodes)
			if nodes[tip] then
				for _, node in ipairs(tip.path) do
					assert.is_true(nodes[node])
				end
				return sum(nodes) + bonus, 1000
			end
			return sum(nodes)
		end
		assert.is_nil(solve(5, score)[tip])
		bonus = 17
		assert.is_true(solve(5, score)[tip])
	end)

	it("rechecks replacements of every size, including a 50-point branch", function()
		local trunk = add(root, 100)
		local current, alternative = trunk, trunk
		local tips = { }
		for i = 1, 50 do
			current = add(current, 5)
			alternative = add(alternative, 1)
			tips[i] = alternative
		end
		-- High estimates keep the alternative out of the initial shortlist.
		-- The interaction is only visible after the entire path is taken.
		for i = 1, 25 do
			add(trunk, 4)
		end
		for size = 1, 50 do
			local function score(nodes)
				local value = sum(nodes)
				if nodes[tips[size]] then
					value = value + 4 * size + 1
				end
				return value, 0
			end
			local nodes, count = solve(51, score)
			assert.are.equal(51, count)
			assert.are.equal(351, (score(nodes)))
			assert.is_true(nodes[tips[size]])
			assert.is_nil(nodes[current])
		end
	end)

	it("exchanges one 12-point branch for two that only win together", function()
		local trunk = add(root, 100)
		local function branch(count, score)
			local tip = trunk
			for i = 1, count do
				tip = add(tip, score)
			end
			return tip
		end
		local current = branch(12, 5)
		local left, right = branch(5, 1), branch(7, 1)
		for i = 1, 25 do
			add(trunk, 4)
		end
		local function score(nodes)
			-- Each path alone loses two compared to the same number of
			-- points on the original branch. Taking both gains six.
			return sum(nodes) + (nodes[left] and 18 or 0) + (nodes[right] and 26 or 0)
				+ (nodes[left] and nodes[right] and 10 or 0), 0
		end
		local nodes, count = solve(13, score)
		assert.are.equal(13, count)
		assert.are.equal(166, (score(nodes)))
		assert.is_true(nodes[left] and nodes[right])
		assert.is_nil(nodes[current])
	end)

	it("keeps the better finished score when a wider shortlist changes the starting pair", function()
		local picks = { }
		for value = 10, 3, -1 do
			picks[value] = add(root, value)
		end
		local partner = add(root, -1)
		local function score(set)
			if set[picks[10]] and set[partner] then
				return 33, 0
			elseif set[picks[6]] and set[picks[5]] then
				return 23, 0
			end
			return sum(set)
		end
		-- The 23-point pair wins the wider shortlist. The 19-point pair
		-- can reach 33 by replacing one node, while the 23-point pair cannot.
		local nodes = solve(2, score)
		assert.are.equal(33, (score(nodes)))
	end)

	it("accepts a class-start alternative only if it preserves the live objective", function()
		local damage, defence = add(root, 10), add(root, 9, 1000)
		local nodes = solve(1, nil, nil, nil, { [defence] = true })
		assert.is_true(nodes[damage])
		defence.power.singleStat = 10
		nodes = solve(1, nil, nil, nil, { [damage] = true })
		assert.is_true(nodes[defence])
	end)

	it("rescores the previous recommendation after a green node is allocated", function()
		local starter = add(root)
		starter.alloc = true
		local a, b = add(root, 1), add(root, 1)
		local previous = { [starter] = true, [a] = true, [b] = true }
		-- Many stronger standalone estimates crowd the best pair out of the shortlist.
		for i = 1, 10 do
			add(root, 3)
		end
		local nodes, count = solve(2, function(set)
			assert.is_nil(set[starter])
			if set[a] and set[b] then
				return 50, 0
			end
			return sum(set)
		end, nil, previous)
		assert.are.equal(2, count)
		assert.is_true(nodes[a] and nodes[b])
		assert.is_nil(nodes[starter])
		-- A new calculation can still replace the old pair when its bonus disappears.
		assert.are.equal(6, (sum(solve(2, sum, nil, previous))))
	end)

	it("rejects a previous selection that lost its connection to the tree", function()
		local entry = add(root)
		local target = add(entry, 20)
		local useful = add(root, 10)
		local nodes = solve(2, function(set)
			if set[target] then
				assert.is_true(set[entry])
			end
			return sum(set)
		end, nil, { [target] = true, [useful] = true })
		assert.is_true(nodes[entry] and nodes[target])
	end)

	it("swaps two travel nodes for two damage nodes after a new link becomes available", function()
		local start = add(root, 40)
		local travel = add(start)
		local junction = add(travel)
		local upper = add(junction, 50)
		local lower = add(start, 30)
		local link = add(lower, -1)
		local damage = add(upper, 8)
		local other = add(damage, 10)
		table.insert(link.linked, other)
		table.insert(other.linked, link)
		for i = 1, 30 do
			add(root, 12)
		end
		local nodes, count = solve(6, function(set)
			local score = sum(set)
			return score + (set[upper] and set[link] and 26 or 0), 0
		end)
		assert.are.equal(6, count)
		assert.is_true(nodes[upper] and nodes[link] and nodes[damage] and nodes[other])
		assert.is_nil(nodes[travel])
		assert.is_nil(nodes[junction])
	end)

	it("replaces a six-point route with a three-point link and spends the saved points", function()
		local left = root
		for i = 1, 7 do
			left = add(left, 2)
		end
		left = add(left, 100)
		local right = add(root, 0, 10)
		local travel = right
		for i = 1, 5 do
			travel = add(travel)
		end
		local junction = add(travel, 100)
		local link = add(add(add(junction), 8), 10)
		-- This edge is not part of either default path from the class start.
		table.insert(link.linked, left)
		table.insert(left.linked, link)
		local extra = add(add(add(root, 1), 1), 1)

		local nodes, count = solve(15)
		assert.is_true(nodes[left] and nodes[junction] and nodes[link])
		assert.is_nil(nodes[right])
		assert.is_true(nodes[extra])
		assert.are.equal(15, count)
		assert.are.equal(235, (sum(nodes)))
	end)

	it("removes a redundant four-point route through a shared junction and reinvests the points", function()
		-- The Sorceress start has two routes to Raw Power. A second loop
		-- connects Raw Power back to the upper tree through Elemental Force.
		local first = add(root)
		local second = add(first)
		local junction = add(second)
		local fourth = add(junction)
		local upper = add(fourth, 10)
		local rawPower = add(junction, 20)
		local spellDamage = add(add(add(root, 10), 8), 8)
		table.insert(spellDamage.linked, rawPower)
		table.insert(rawPower.linked, spellDamage)
		local elementalForce = add(add(add(rawPower, 8), 10), 20)
		local link = add(add(upper, 8), 10)
		table.insert(elementalForce.linked, link)
		table.insert(link.linked, elementalForce)
		local extra = add(add(add(add(root, 1), 1), 1), 1)

		local nodes, count = solve(14)
		for _, travel in ipairs({ first, second, junction, fourth }) do
			assert.is_nil(nodes[travel])
		end
		assert.is_true(nodes[rawPower] and nodes[upper] and nodes[spellDamage] and nodes[elementalForce])
		assert.is_true(nodes[extra])
		assert.are.equal(14, count)
	end)

	it("keeps a necessary travel node even when a remote passive links to the destination", function()
		local entry = add(root)
		local destination = add(entry, 20)
		local remote = add(add(root), 10)
		remote.intuitiveLeapLikesAffecting = { true }
		table.insert(remote.linked, destination)
		table.insert(destination.linked, remote)

		local nodes, count = solve(3)
		assert.is_true(nodes[entry] and nodes[destination] and nodes[remote])
		assert.are.equal(3, count)
	end)

	it("keeps a node that adds defence in combination and drops a spare with no benefit", function()
		local offence, defence, spare = add(root, 10), add(root), add(root)
		local nodes, count = solve(3, function(set)
			return sum(set), set[offence] and set[defence] and 1 or 0
		end)
		assert.is_true(nodes[offence] and nodes[defence])
		assert.is_nil(nodes[spare])
		assert.are.equal(2, count)
	end)

	it("never reconnects a branch to its own descendants", function()
		local entry = add(root)
		local junction = add(entry, 20)
		local tip = add(add(junction, 10), 10)
		table.insert(tip.linked, junction)
		table.insert(junction.linked, tip)
		local nodes, count = solve(4)
		assert.is_true(nodes[entry] and nodes[junction] and nodes[tip])
		assert.are.equal(4, count)
	end)

	it("ignores granted, unreachable and ascendancy nodes and never spends a zero budget", function()
		local granted = add(root, 100)
		add(root, 100).ascendancyName = "Other"
		add(root, 100).path = nil
		local useful = add(root, 1)
		local nodes, count = solve(5, nil, { [granted.id] = true })
		assert.are.equal(1, count)
		assert.is_true(nodes[useful])
		local _, none = solve(0)
		assert.are.equal(0, none)
	end)

	it("limits only All to the remaining passive points", function()
		local tab = setmetatable({ build = { remainingPassivePoints = 4 } }, common.classes.CalcsTab)
		assert.are.equal(4, tab:GetBestPointBudget())
		for _, depth in ipairs({ 5, 10, 15, 12 }) do
			tab.nodePowerMaxDepth = depth
			assert.are.equal(depth, tab:GetBestPointBudget())
		end
		tab.build.remainingPassivePoints = 0
		tab.nodePowerMaxDepth = nil
		assert.are.equal(0, tab:GetBestPointBudget())
	end)

	it("reconstructs the class-start plan without a previous preview and keeps the live tree intact", function()
		newBuild()
		local active, calcs = build.spec, build.calcsTab
		local starter = active.nodes[56651]
		local nextNode = active.nodes[35234]
		local otherStart = active.nodes[13828]
		active:AllocNode(starter)
		local originalPath = nextNode.path
		local function calculate(override)
			assert.is_true(override.removeNodes[starter])
			local nodes = override.addNodes or { }
			return (nodes[starter] and 10 or 0) + (nodes[nextNode] and 5 or 0)
		end
		local function score(output, base)
			return output - base, 0
		end
		local nodes = calcs:BestFromClassStart(1, calculate, score, function() end)
		assert.is_true(nodes[nextNode])
		assert.is_nil(nodes[starter])
		local filtered = calcs:BestFromClassStart(1, calculate, score, function() end, { [nextNode.id] = true })
		assert.is_nil(filtered[nextNode])
		assert.are.equal(originalPath, nextNode.path)
		assert.are.equal(1, active:CountAllocNodes())
		active:AllocNode(otherStart)
		local incompatible = calcs:BestFromClassStart(1, calculate, score, function() end)
		assert.is_nil(incompatible)
		assert.are.equal(2, active:CountAllocNodes())
		assert.is_true(otherStart.alloc)
	end)

	local function allocationTooltip(button)
		button.tooltipFunc(button.tooltip)
		local lines = { }
		for _, line in ipairs(button.tooltip.lines) do
			if line.text then table.insert(lines, line.text) end
		end
		return table.concat(lines, "\n")
	end

	it("previews the whole route using the green point count and current attribute choice", function()
		newBuild()
		local controls, calcs, spec = build.treeTab.controls, build.calcsTab, build.spec
		spec:SelectClass(spec.tree.classNameMap.Sorceress)
		spec:AllocNode(spec.nodes[4739])
		build.skillsTab:PasteSocketGroup("Ice Nova 10/0 1")
		controls.treeHeatMap.changeFunc(true)
		build.buildFlag = true
		runCallback("OnFrame")
		runCallback("OnFrame")
		local before = calcs.mainOutput.CombinedDPS
		local green = { }
		for _, id in ipairs({ 18845, 1755, 41965, 51184, 22314, 22821, 3823, 10192, 60230, 56935 }) do
			green[spec.nodes[id]] = true
		end
		calcs.nodePowerMaxDepth = 12
		calcs.powerBuildFlag = false
		calcs.best = { nodes = green, count = 10 }
		local button = controls.allocateBest
		assert.matches("+5 Strength ^8[+0.50 per point]", allocationTooltip(button), nil, true)
		local first = build.treeTab:BestAllocationPreview(calcs.best)
		assert.are.equal(first, build.treeTab:BestAllocationPreview(calcs.best))
		spec.attributeIndex = spec:GetAttributeIndexForNodeId(56935, "Intelligence")
		calcs.powerStat = { stat = "Int", label = "Intelligence" }
		assert.are.equal("Add 10 points     Intelligence +15", build.treeTab:BestAllocationPreview(calcs.best).summary)
		calcs.powerStat = nil
		local preview = allocationTooltip(button)
		local summary = calcs.best.preview.summary
		assert.matches("10 normal passive points", preview, nil, true)
		assert.matches("+15 Intelligence ^8[+1.50 per point]", preview, nil, true)
		for mode = 1, 2 do
			local text = allocationTooltip(controls["allocateBestSet" .. mode])
			assert.matches("10 Weapon Set " .. mode .. " points", text, nil, true)
			assert.matches("+15 Intelligence", text, nil, true)
		end
		assert.are.equal(1, spec:CountAllocNodes())
		assert.is_nil(spec.hashOverrides[56935])
		for node in pairs(green) do assert.are.equal(0, node.allocMode) end

		button:Click()
		runCallback("OnFrame")
		runCallback("OnFrame")
		local gain = calcs.mainOutput.CombinedDPS - before
		local percent = gain / before * 100
		assert.are.equal(string.format("Add 10 points     Combined DPS %+.2f%%", percent), summary)
		assert.matches(string.format("%+.1f Combined DPS (%+.1f%%) ^8[%+.1f (%+.1f%%) per point]",
			gain, percent, gain / 10, percent / 10), preview, nil, true)
		assert.not_matches("per point", allocationTooltip(button), nil, true)
	end)

	it("allocates only the green route and undoes the entire selection in one step", function()
		newBuild()
		local tree, calcs, active = build.treeTab, build.calcsTab, build.spec
		active:SelectClass(active.tree.classNameMap.Sorceress)
		active:AllocNode(active.nodes[4739])
		active.attributeIndex = active:GetAttributeIndexForNodeId(56935, "Intelligence")
		tree.controls.treeHeatMap.changeFunc(true)
		calcs.nodePowerMaxDepth = 12
		calcs.powerBuildFlag = false
		local button = tree.controls.allocateBest
		local green = { }
		-- Reach the upper attribute through Raw Power and Elemental Force,
		-- bypassing the four attributes on its default path.
		for _, id in ipairs({ 18845, 1755, 41965, 51184, 22314, 22821, 3823, 10192, 60230, 56935 }) do
			green[active.nodes[id]] = true
		end
		calcs.best = { nodes = green, count = 10 }
		active.allocMode = 1
		build.remainingPassivePoints = 0
		assert.is_true(button:IsEnabled())
		button:Click()
		assert.are.equal(11, active:CountAllocNodes())
		for node in pairs(green) do
			assert.is_true(node.alloc)
			assert.are.equal(0, node.allocMode)
		end
		assert.are.equal(1, active.allocMode)
		assert.are.equal("Intelligence", active.nodes[56935].dn)
		assert.is_nil(calcs.best)
		assert.is_true(build.buildFlag)
		active:Undo()
		assert.are.equal(1, active:CountAllocNodes())
		assert.is_true(active.nodes[4739].alloc)
		active:Redo()
		assert.are.equal(11, active:CountAllocNodes())
	end)

	it("allocates the entire preview to the chosen weapon set in one undo step", function()
		for mode = 1, 2 do
			newBuild()
			local controls, calcs, spec = build.treeTab.controls, build.calcsTab, build.spec
			controls.treeHeatMap.changeFunc(true)
			calcs.powerBuildFlag = false
			local first, travel = spec.nodes[56651], spec.nodes[38143]
			calcs.best = { nodes = { [first] = true, [travel] = true }, count = 2 }
			spec.allocMode = 3 - mode -- Keep the other set selected for manual edits.
			controls["allocateBestSet" .. mode]:Click()

			local total, _, _, _, set1, set2 = spec:CountAllocNodes()
			assert.are.equal(2, total)
			assert.are.equal(mode == 1 and 2 or 0, set1)
			assert.are.equal(mode == 2 and 2 or 0, set2)
			assert.are.equal(3 - mode, spec.allocMode)
			assert.is_nil(calcs.best)
			spec:Undo()
			assert.are.equal(0, spec:CountAllocNodes())
			assert.are.equal(0, spec.nodes[first.id].allocMode)
			assert.are.equal(0, spec.nodes[travel.id].allocMode)
			spec:Redo()
			assert.are.equal(mode, spec.nodes[first.id].allocMode)
			assert.are.equal(mode, spec.nodes[travel.id].allocMode)
		end
	end)

	it("never spends normal points from a set button on a keystone or jewel socket", function()
		newBuild()
		local controls, calcs = build.treeTab.controls, build.calcsTab
		controls.treeHeatMap.changeFunc(true)
		calcs.powerBuildFlag = false
		for _, id in ipairs({ 56349, 23788 }) do
			local path = build.spec.nodes[id].path
			local nodes = { }
			for _, node in ipairs(path) do nodes[node] = true end
			calcs.nodePowerMaxDepth = #path
			calcs.best = { nodes = nodes, count = #path }
			assert.is_true(controls.allocateBest:IsEnabled())
			for mode = 1, 2 do
				local button = controls["allocateBestSet" .. mode]
				assert.is_false(button:IsEnabled())
				button:Click()
				assert.are.equal(0, build.spec:CountAllocNodes())
				assert.are.equal(nodes, calcs.best.nodes)
			end
		end
	end)

	it("ignores incomplete, empty, stale and over-budget previews", function()
		newBuild()
		local tree, calcs = build.treeTab, build.calcsTab
		tree.controls.treeHeatMap.changeFunc(true)
		local button = tree.controls.allocateBest
		calcs.powerBuildFlag = false
		calcs.nodePowerMaxDepth = 1
		assert.are.equal(false, button:IsEnabled())
		calcs.best = { progress = 50 }
		assert.are.equal(false, button:IsEnabled())
		calcs.best = { nodes = { }, count = 0 }
		assert.are.equal(false, button:IsEnabled())
		calcs.best = { nodes = { [build.spec.nodes[56651]] = true, [build.spec.nodes[38143]] = true }, count = 2 }
		assert.are.equal(false, button:IsEnabled())
		calcs.nodePowerMaxDepth = 2
		calcs.powerBuildFlag = true
		assert.are.equal(false, button:IsEnabled())
		button:Click()
		assert.are.equal(0, build.spec:CountAllocNodes())
	end)

	it("allows a running preview to be cancelled or invalidated between frames", function()
		local completed = 0
		local tab = setmetatable({
			build = { },
			best = { },
			PowerBuilder = function() end,
			BuildBestPassives = function(self, best)
				coroutine.yield()
				completed = completed + 1
				best.nodes = { }
			end,
		}, common.classes.CalcsTab)
		tab:BuildPower()
		assert.are.equal("suspended", coroutine.status(tab.best.builder))
		tab.best = nil
		tab:BuildPower()
		assert.are.equal(0, completed)

		tab.best = { }
		tab:BuildPower()
		tab.powerBuildFlag = true
		tab:BuildPower()
		assert.is_nil(tab.best.builder)
		tab:BuildPower()
		assert.are.equal(0, completed)
		tab:BuildPower()
		assert.are.equal(1, completed)

		newBuild()
		local tree = build.treeTab
		tree.controls.treeHeatMap.changeFunc(true)
		tree.controls.showBest:Click()
		tree:Draw({ x = 0, y = 0, width = 1024, height = 768 }, { { type = "KeyDown", key = "ESCAPE" } })
		assert.is_nil(build.calcsTab.best)
		assert.is_true(tree.viewer.showHeatMap)
	end)
end)
