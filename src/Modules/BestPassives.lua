-- Path of Building
--
-- Suggest a connected set of passives without changing the active spec.
-- The function at the end of this file runs the search. Each plan contains
-- only new passives. Existing allocations stay fixed throughout the search.
--
-- 1. getBranches builds a tree from PoB's shortest paths to reachable nodes.
-- 2. makePlans splits the budget among branches, counting shared travel nodes
--    once. It uses individual node values to shortlist plans at each cost.
-- 3. evaluate asks PoB to score each shortlisted plan as a whole. Two nodes
--    can be worth more together than their individual scores suggest.
-- 4. reroute looks for better connections through other selected branches
--    using links that the original shortest paths may have missed.
-- 5. refine spends spare points and tries single-node swaps. refill then tries
--    a small group of changes that can include some of the refunded nodes.
-- 6. exchange tries replacements from one point up to the full budget. It
--    can replace one branch with two that only improve the score together.
-- 7. After a successful exchange, refine the winner and search again until
--    another pass finds no improvement or there are no alternatives left.
--
-- The search is heuristic. A strong combination can miss the shortlist
-- when the individual node values underestimate its effect.

-- For Offence/Defence, compare Combined DPS first and use defence to break ties.
-- For a single selected stat the secondary score is always zero.
local function better(score, defence, other)
	return score > other.score or score == other.score and defence > other.defence
end

local function byId(a, b)
	return a.id < b.id
end

local function sortedNodes(set)
	local list = { }
	for node in pairs(set) do
		table.insert(list, node)
	end
	table.sort(list, byId)
	return list
end

local function isRemote(node)
	return node.intuitiveLeapLikesAffecting and node.intuitiveLeapLikesAffecting[1] and #node.path > 1
end

-- Turn the spec's existing shortest paths into branches sharing a virtual root.
-- Empty travel nodes belong here even though PowerBuilder skips their calculations.
local function getBranches(spec, granted, budget, excluded)
	local children = { [spec] = { } }
	local parents, count = { }, 0
	local needsDetour = false
	for id, node in pairs(spec.nodes) do
		local path = node.path
		if not node.alloc and not granted[id] and not (excluded and excluded[id]) and not node.ascendancyName and not node.isFreeAllocate
			and not node.isMultipleChoiceOption and node.type ~= "Mastery" and path and #path > 0 then
			local leap = node.intuitiveLeapLikesAffecting and node.intuitiveLeapLikesAffecting[1]
			local parent = leap and spec or path[2] or spec
			-- A passive allocated remotely is not a new starting point.
			if not isRemote(parent) and (leap or #path <= budget and (not node.pathRoot or (node.pathRoot.allocMode or 0) == 0)) then
				children[parent] = children[parent] or { }
				table.insert(children[parent], node)
				parents[node] = parent
				if excluded and parent ~= spec and excluded[parent.id] then needsDetour = true end
				count = count + 1
			end
		end
	end
	for _, list in pairs(children) do
		table.sort(list, byId)
	end
	return children, parents, count, needsDetour
end

-- Keep a short list per point cost. A pair of back references is enough to
-- reconstruct a whole allocation, without copying sets in the inner loop.
local function insertPlan(list, left, right, limit)
	local score = left.score + right.score
	local defence = left.defence + right.defence
	if #list == limit and not better(score, defence, list[limit]) then
		return
	end
	if limit == 1 then
		list[1] = { score = score, defence = defence, left = left, right = right }
		return
	end
	local pos = #list + 1
	while pos > 1 and better(score, defence, list[pos - 1]) do
		pos = pos - 1
	end
	table.insert(list, pos, { score = score, defence = defence, left = left, right = right })
	list[limit + 1] = nil
end

local function collect(plan, nodes, order)
	if plan.left then
		collect(plan.left, nodes, order)
		collect(plan.right, nodes, order)
	elseif plan.node then
		if order then
			order[#order + 1] = plan.node
		else
			nodes[plan.node] = true
		end
	end
end

-- Look for links from a branch to another part of the current proposal.
-- A route back to a descendant would leave the whole branch disconnected.
local function findLinks(start, limit, spec, nodes, parents, cut, visit)
	local queue = { start }
	local distance, previous = { [start] = 0 }, { }
	for _, node in ipairs(queue) do
		local anchor
		if parents[node] == spec then
			anchor = spec
		else
			for _, other in ipairs(node.linked) do
				if parents[other] and not distance[other] and not isRemote(other) then
					if nodes[other] then
						local ancestor = other
						while ancestor ~= spec and ancestor ~= start and not cut[ancestor] do
							ancestor = parents[ancestor]
						end
						if ancestor == spec then
							anchor = other
						end
					elseif distance[node] < limit then
						distance[other] = distance[node] + 1
						previous[other] = node
						table.insert(queue, other)
					end
				end
			end
		end
		if anchor then
			visit(node, anchor, previous, distance[node])
		end
	end
end

-- A shortest route from the original build can be wasteful once a second
-- branch is selected. Compare detours against the same starting allocation
-- before committing the best one, so node ID order doesn't decide which side
-- of a loop we keep.
local function reroute(best, spec, parents, evaluate, checkpoint, progress)
	local nodes, count = best.nodes, best.count
	local uses = { }
	for node in pairs(nodes) do
		local parent = parents[node]
		uses[parent] = (uses[parent] or 0) + 1
	end
	local replacement
	for _, start in ipairs(sortedNodes(nodes)) do
		-- Only remove the chain up to the nearest shared junction.
		local cut, length = { }, 0
		local parent = parents[start]
		while parent ~= spec and uses[parent] == 1 do
			cut[parent] = true
			length = length + 1
			parent = parents[parent]
		end
		if length > 0 then
			findLinks(start, length, spec, nodes, parents, cut, function(node, anchor, previous, cost)
				local trial, links = { }, { }
				for old in pairs(nodes) do
					if not cut[old] then
						trial[old] = true
					end
				end
				while node do
					trial[node] = true
					links[node] = anchor
					anchor, node = node, previous[node]
				end
				local score, defence = evaluate(trial)
				local size = count - length + cost
				if better(score, defence, best) or (score == best.score and defence == best.defence and size < best.count) then
					best.nodes, best.count = trial, size
					best.score, best.defence = score, defence
					replacement = links
				end
				checkpoint(progress)
			end)
		end
		checkpoint(progress)
	end
	if replacement then
		for node, anchor in pairs(replacement) do
			parents[node] = anchor
		end
	end
	return replacement ~= nil
end

-- A junction in the shortest-path tree may be bypassed by other selected
-- branches. Check reachability through the actual links before spending its point.
local function connected(nodes, count, roots, parents)
	local seen, queue = { }, { }
	for _, node in ipairs(roots) do
		if nodes[node] then
			seen[node] = true
			table.insert(queue, node)
		end
	end
	for _, node in ipairs(queue) do
		if not isRemote(node) then
			for _, other in ipairs(node.linked) do
				if nodes[other] and not seen[other] then
					seen[other] = true
					if parents then
						parents[other] = node
					end
					table.insert(queue, other)
				end
			end
		end
	end
	return #queue == count
end

-- Include the original starting points as well as neighbours unlocked by
-- the proposed allocation. Remotely allocated nodes cannot extend a path.
local function adjacent(nodes, eligible, roots)
	local candidates = { }
	for _, node in ipairs(roots) do
		if not nodes[node] then
			candidates[node] = true
		end
	end
	for node in pairs(nodes) do
		if not isRemote(node) then
			for _, other in ipairs(node.linked) do
				if eligible[other] and not nodes[other] then
					candidates[other] = true
				end
			end
		end
	end
	return sortedNodes(candidates)
end

-- Compare all accessible additions against the original score, even when
-- trying to replace a node. A swap must improve the whole allocation.
local function addBest(best, eligible, roots, removed, evaluate, checkpoint, from, to, prefetch)
	local nodes, replacement = best.nodes
	local list = adjacent(nodes, eligible, roots)
	if prefetch and #list >= 32 then
		local trials = { }
		for _, node in ipairs(list) do
			if node ~= removed then
				local trial = copyTable(nodes, true)
				trial[node] = true
				trials[#trials + 1] = trial
			end
		end
		prefetch(trials)
	end
	for i, node in ipairs(list) do
		if node ~= removed then
			nodes[node] = true
			local score, defence = evaluate(nodes)
			nodes[node] = nil
			if better(score, defence, best) then
				best.score, best.defence = score, defence
				replacement = node
			end
			checkpoint(from + (to - from) * (i / #list))
		end
	end
	if replacement then
		nodes[replacement] = true
		return true
	end
end

local function refine(best, budget, eligible, roots, evaluate, checkpoint, from, to, prefetch)
	local nodes = best.nodes
	-- Each successful swap requires another scan of the removable nodes.
	-- Bound that work per call. Larger branch exchanges have their own pass.
	local swapLimit = 8
	local swaps, progress = 0, from
	-- A removal can create another round of additions. Re-estimate the work
	-- left at each round instead of exhausting the progress range too early.
	local function nextRound()
		local remaining = budget - best.count + swapLimit - swaps + 1
		return progress + (to - progress) / remaining
	end
	while true do
		while best.count < budget do
			local finish = nextRound()
			local added = addBest(best, eligible, roots, nil, evaluate, checkpoint, progress, finish, prefetch)
			progress = finish
			if not added then
				break
			end
			best.count = best.count + 1
		end
		-- Recheck after each change. An addition can complete a loop, and
		-- removing one travel node can make another one indispensable.
		local remove
		local finish = nextRound()
		local split = swaps == swapLimit and finish or progress + (finish - progress) * 0.2
		for i, node in ipairs(sortedNodes(nodes)) do
			nodes[node] = nil
			if connected(nodes, best.count - 1, roots) then
				local score, defence = evaluate(nodes)
				if not remove or better(score, defence, remove) then
					remove = { node = node, score = score, defence = defence }
				end
			end
			nodes[node] = true
			checkpoint(progress + (split - progress) * (i / best.count))
		end
		if not remove then
			break
		end
		nodes[remove.node] = nil
		if not better(best.score, best.defence, remove) then
			-- Keep the freed point even if there is no useful replacement.
			best.count = best.count - 1
			best.score, best.defence = remove.score, remove.defence
			progress = split
		elseif swaps < swapLimit and addBest(best, eligible, roots, remove.node, evaluate, checkpoint, split, finish, prefetch) then
			swaps = swaps + 1
			progress = finish
		else
			nodes[remove.node] = true
			break
		end
	end
end

-- Taking some green nodes can change both the shortest paths and the initial
-- power estimates. Keep the remaining plan if it still wins on the current build.
local function reconsider(best, previous, budget, eligible, roots, evaluate)
	local nodes, count = { }, 0
	for node in pairs(previous) do
		if not node.alloc then
			if not eligible[node] then
				return
			end
			nodes[node] = true
			count = count + 1
		end
	end
	if count > 0 and count <= budget and connected(nodes, count, roots) then
		local score, defence = evaluate(nodes)
		if better(score, defence, best) or (score == best.score and defence == best.defence and count == best.count) then
			best.nodes, best.count = nodes, count
			best.score, best.defence = score, defence
			return true
		end
	end
end

local function planLimit(budget)
	-- Aim for about 480 candidates across all costs. Keep a few alternatives
	-- per cost on large trees and cap the work per branch on small budgets.
	return math.max(4, math.min(24, math.floor(480 / budget)))
end

local function makePlans(spec, children, budget, checkpoint, powers, width)
	local limit = width or planLimit(budget)
	local processed = 0
	-- Tree knapsack. Choose how many points to spend in each child branch.
	-- The parent has already been paid for once, no matter how many children win.
	local function solve(node, points)
		local plans = { }
		local cost = node == spec and 0 or 1
		local power = powers and powers[node] or node.power or { }
		plans[cost] = { { node = node ~= spec and node or nil, score = power.singleStat or 0, defence = power.defence or 0 } }
		for _, child in ipairs(children[node] or { }) do
			if points <= cost then
				break
			end
			local branch = solve(child, points - cost)
			-- Descending costs ensure the same child cannot be selected twice.
			for used = math.min(#plans, points - 1), cost, -1 do
				for extra = 1, math.min(#branch, points - used) do
					local size = used + extra
					plans[size] = plans[size] or { }
					for _, left in ipairs(plans[used]) do
						for _, right in ipairs(branch[extra]) do
							insertPlan(plans[size], left, right, limit)
						end
					end
				end
				if not width or used == cost then
					checkpoint(processed)
				end
			end
			processed = processed + 1
		end
		return plans
	end
	return solve(spec, budget)
end

-- These short-lived workers run the recursive branch planner independently
-- of the calculator pool. Number the nodes in breadth-first order to preserve
-- each parent's child order.
local function workerPlans(points, width, input)
	local children, powers = { }, { [0] = { } }
	local index = 0
	for parent, score, defence in input:gmatch("(%d+) (%S+) (%S+)\n") do
		parent = tonumber(parent)
		index = index + 1
		children[parent] = children[parent] or { }
		table.insert(children[parent], index)
		powers[index] = { singleStat = assert(tonumber(score)), defence = assert(tonumber(defence)) }
	end
	local plans = makePlans(0, children, points, function() end, powers, width)
	local indices = { }
	for _, plan in ipairs(plans[points]) do
		collect(plan, nil, indices)
	end
	return table.concat(indices, " ")
end

if ... == "workerPlans" then
	return workerPlans(select(2, ...))
end

local workerScript = [[
	local path, points, width, input = ...
	return assert(loadfile(path))("workerPlans", points, width, input)
]]

local function startWorker(job, spec, powers)
	if coroutine.running() then
		return
	end
	local indices, input = { [spec] = 0 }, { }
	for i, node in ipairs(job.queue) do
		indices[node] = i
		local power = powers[node]
		-- 17 significant digits round-trip a double without changing ties.
		power.text = power.text or string.format(" %.17g %.17g\n", power.singleStat, power.defence)
		input[i] = indices[job.parents[node]] .. power.text
	end
	local path = GetScriptPath() .. "/Modules/BestPassives.lua"
	local id = LaunchSubScript(workerScript, "", "", path, job.points, job.width, table.concat(input))
	if id then
		local result = { id = id, start = GetTime() }
		launch:RegisterSubScript(id, function(value) result.value = value end)
		job.result = result
	end
end

local function readWorker(job)
	local result = job.result
	if not result then
		return
	end
	-- After two seconds, let planBatch recompute the job locally so a stalled
	-- worker cannot block the search or cause a candidate to be skipped.
	while launch.subScripts[result.id] and GetTime() - result.start < 2000 do
		coroutine.yield()
	end
	if type(result.value) ~= "string" then
		return
	end
	local nodes = { }
	for index in result.value:gmatch("%d+") do
		local node = job.queue[tonumber(index)]
		if not node then
			return
		end
		table.insert(nodes, node)
	end
	if #nodes > 0 and #nodes <= job.width * job.points and #nodes % job.points == 0 then
		return nodes
	end
end

-- Only independent calls to makePlans run in parallel. Score the returned
-- plans in submission order so worker timing cannot affect how ties are resolved.
-- Flush pending plans before the next calculator call on the main thread.
local function planBatch(spec, powers, report)
	local threads = tonumber(os.getenv("NUMBER_OF_PROCESSORS")) or 1
	if threads < 2 or not coroutine.running() or not LaunchSubScript or not launch or not launch.subScripts
		or not launch.RegisterSubScript or not GetScriptPath or GetScriptPath() == "" then
		return
	end
	-- One job runs locally. Reuse the hardware budget while calculators
	-- are idle, keeping the original limit on hosts without a pool.
	local size, pending = math.min(main and main.powerReportPool and main.activePowerReportWorkers or 4, threads), { }
	return function(job)
		if job then
			pending[#pending + 1] = job
			if #pending < size then
				return
			end
		end
		if #pending == 0 then
			return
		end
		for i = 1, #pending - 1 do
			-- BuildPower handles this request outside the search coroutine.
			coroutine.yield(function() startWorker(pending[i], spec, powers) end)
			report()
		end
		local last = pending[#pending]
		local localPlans = last.plan()
		for _, task in ipairs(pending) do
			local nodes = readWorker(task)
			if nodes then
				for start = 1, #nodes, task.points do
					local trial = copyTable(task.base, true)
					for i = start, start + task.points - 1 do
						trial[nodes[i]] = true
					end
					task.consider(trial, task.points)
					report()
				end
			else
				-- No worker support, a thread error, or a timeout is harmless.
				task.score(task == last and localPlans or task.plan())
			end
		end
		pending = { }
	end
end

-- Removing just one leaf can never pay for a branch behind several travel
-- nodes. Cut whole subtrees from a spanning tree of the current selection.
-- For each cost, also try combining a cut with the best smaller refund.
local function refund(best, points, roots, evaluate, report)
	local parent, cuts = { }, { }
	if not connected(best.nodes, best.count, roots, parent) then
		return
	end
	local ordered = sortedNodes(best.nodes)
	for _, node in ipairs(ordered) do
		local ancestor = node
		while ancestor do
			local cut = cuts[ancestor] or { }
			if #cut > points then
				break
			end
			cut[#cut + 1] = node
			cuts[ancestor] = cut
			ancestor = parent[ancestor]
		end
	end
	local kept = { [0] = best }
	for cost = 1, points do
		for i, node in ipairs(ordered) do
			local cut = cuts[node]
			local base = kept[cost - #cut]
			if base and base.nodes[node] then
				local nodes = copyTable(base.nodes, true)
				local overlap = false
				for _, other in ipairs(cut) do
					if not nodes[other] then
						overlap = true
						break
					end
					nodes[other] = nil
				end
				if not overlap then
					local score, defence = evaluate(nodes)
					if not kept[cost] or better(score, defence, kept[cost]) then
						kept[cost] = { nodes = nodes, score = score, defence = defence }
					end
				end
			end
			report((cost - 1 + i / #ordered) / points)
		end
	end
	return kept[points]
end

local function prefetchPlans(plans, limit, prefetch, report)
	if not prefetch then return end
	local trials = { }
	for cost = 1, limit do
		for _, plan in ipairs(plans[cost] or { }) do
			local nodes = { }
			collect(plan, nodes)
			trials[#trials + 1] = nodes
		end
	end
	prefetch(trials, report)
end

-- Estimate how much each selected branch contributes to the finished tree.
-- Cutting a subtree leaves a connected proposal. Subtract the children's
-- contributions so the planner doesn't count them twice.
local function retainedPlans(best, spec, roots, evaluate, report, prefetch)
	if best.count == 0 then
		return { [0] = best }
	end
	local parents, children, powers = { }, { }, { }
	connected(best.nodes, best.count, roots, parents)
	local ordered = sortedNodes(best.nodes)
	for _, node in ipairs(ordered) do
		local parent = parents[node] or spec
		children[parent] = children[parent] or { }
		table.insert(children[parent], node)
		powers[node] = { singleStat = 0, defence = 0 }
	end
	local function cut(nodes, node)
		nodes[node] = nil
		for _, child in ipairs(children[node] or { }) do
			cut(nodes, child)
		end
	end
	local trials = { }
	for i, node in ipairs(ordered) do
		local nodes = copyTable(best.nodes, true)
		cut(nodes, node)
		trials[i] = nodes
	end
	if prefetch then prefetch(trials, function(p) report(0.25 * p) end) end
	for i, node in ipairs(ordered) do
		local score, defence = evaluate(trials[i])
		local loss, lostDefence = best.score - score, best.defence - defence
		local power, parent = powers[node], powers[parents[node]]
		power.singleStat = power.singleStat + loss
		power.defence = power.defence + lostDefence
		if parent then
			parent.singleStat = parent.singleStat - loss
			parent.defence = parent.defence - lostDefence
		end
		report(0.25 * i / best.count)
	end
	local plans = makePlans(spec, children, best.count, function() report(0.25) end, powers)
	prefetchPlans(plans, best.count - 1, prefetch, function(p) report(0.25 + 0.75 * p) end)
	local retained = { [0] = { nodes = { }, score = 0, defence = 0 }, [best.count] = best }
	for count = 1, best.count - 1 do
		for i, plan in ipairs(plans[count]) do
			local nodes = { }
			collect(plan, nodes)
			local score, defence = evaluate(nodes)
			if not retained[count] or better(score, defence, retained[count]) then
				retained[count] = { nodes = nodes, score = score, defence = defence }
			end
			report(0.25 + 0.75 * ((count - 1 + i / #plans[count]) / (best.count - 1)))
		end
	end
	return retained
end

-- Start at the retained nodes and search only outside the original proposal.
-- Otherwise re-buying the refunded nodes can crowd genuine alternatives out
-- of the shortlist, especially when comparing one branch with two others.
local function alternatives(spec, base, original, eligible, roots, points, checkpoint)
	local queue, parents, depth = { }, { }, { [spec] = 0 }
	local children = { [spec] = { } }
	local function visit(parent, node)
		if eligible[node] and not original[node] and not parents[node] then
			parents[node] = parent
			depth[node] = depth[parent] + 1
			table.insert(queue, node)
			children[parent] = children[parent] or { }
			table.insert(children[parent], node)
		end
	end
	for _, node in ipairs(adjacent(base, eligible, roots)) do
		visit(spec, node)
	end
	for i, node in ipairs(queue) do
		if i % 128 == 0 then
			checkpoint()
		end
		if depth[node] < points and not isRemote(node) then
			for _, other in ipairs(node.linked) do
				visit(node, other)
			end
		end
	end
	return queue, parents, children
end

-- The first route reaching a node supplies its estimate for every larger
-- exchange. Group several sizes so even sparse frontiers can keep workers busy.
local function queuePaths(spec, base, tree, powers, seen, trials)
	local queue, parents = tree[1], tree[2]
	for _, node in ipairs(queue) do
		if not powers[node] and not seen[node] then
			seen[node] = true
			local nodes, step = copyTable(base.nodes, true), node
			while step ~= spec do
				nodes[step] = true
				step = parents[step]
			end
			trials[#trials + 1] = nodes
		end
	end
end

-- The initial local search can take back some of its refunded passives.
-- The wider search excludes the entire original proposal from additions so
-- repurchasing it cannot crowd out a genuinely different branch.
local function tryBranches(spec, base, localSearch, tree, points, powers, consider, report, batch)
	local queue, parents, children = tree[1], tree[2], tree[3]
	local flushed = false
	for i, node in ipairs(queue) do
		if not powers[node] then
			if batch and not flushed then
				batch()
				flushed = true
			end
			local nodes = copyTable(base.nodes, true)
			local before, defence, cost = base.score, base.defence, 1
			nodes[node] = true
			local parent = parents[node]
			while parent ~= spec do
				nodes[parent] = true
				before = before + powers[parent].singleStat
				defence = defence + powers[parent].defence
				cost = cost + 1
				parent = parents[parent]
			end
			local score, totalDefence = consider(nodes, cost, true)
			powers[node] = { singleStat = score - before, defence = totalDefence - defence }
			report(0.7 * (i / #queue))
		end
	end
	if #queue >= points or localSearch then
		-- We repeat the planner for each exchange size. Use a smaller target
		-- (96 instead of 480) but keep at least one slot even for large swaps.
		local width = math.max(1, math.min(planLimit(points), math.floor(96 / points)))
		local function plan()
			return makePlans(spec, children, points, function(done)
				report(0.7 + 0.2 * (done / #queue))
			end, powers, width)
		end
		local function score(plans)
			local first = localSearch and 1 or points
			for cost = first, #plans do
				for i, candidate in ipairs(plans[cost]) do
					local nodes = copyTable(base.nodes, true)
					collect(candidate, nodes)
					consider(nodes, cost)
					report(0.9 + 0.1 * ((cost - first + i / #plans[cost]) / (#plans - first + 1)))
				end
			end
		end
		-- For small queues, avoid the cost of serialising the tree for a worker.
		if batch and not localSearch and #queue >= 512 then
			batch({ points = points, width = width, queue = queue, parents = parents,
				base = base.nodes, plan = plan, score = score, consider = consider })
		else
			if batch then
				batch()
			end
			score(plan())
		end
	end
end

-- Keep the previous short-range result as a starting candidate. The cost
-- of this first pass has no bearing on the range of subsequent exchanges.
local function refill(best, spec, eligible, roots, points, evaluate, report, prefetch)
	local base = refund(best, points, roots, evaluate, function(p) report(0.15 * p) end)
	if not base then
		return
	end
	local retained, changed = best.count - points, false
	local function consider(nodes, cost, estimate)
		local score, defence = evaluate(nodes)
		if not estimate and better(score, defence, best) then
			best.nodes, best.count = nodes, retained + cost
			best.score, best.defence = score, defence
			changed = true
		end
		return score, defence
	end
	local tree = { alternatives(spec, base.nodes, base.nodes, eligible, roots, points, function() report(0.15) end) }
	if prefetch then
		local trials = { }
		queuePaths(spec, base, tree, { }, { }, trials)
		prefetch(trials, function(p) report(0.15 + 0.6 * p) end)
	end
	tryBranches(spec, base, true, tree, points, { }, consider, function(p) report(0.15 + 0.85 * p) end)
	return changed
end

-- Compare exchanges of every size against the same starting proposal. Use
-- a path's first accessible build to estimate its value, then always score
-- the actual combination before accepting a change.
local function exchange(best, spec, budget, eligible, roots, evaluate, report, prefetch)
	local retained = retainedPlans(best, spec, roots, evaluate, function(p) report(0.15 * p) end, prefetch)
	local powers, winner = { }, best
	local progress = 0.15
	local batch = planBatch(spec, powers, function() report(progress) end)
	local trees = { }
	for points = 1, budget do
		local count = math.min(best.count, budget - points)
		local function consider(nodes, cost)
			local score, defence = evaluate(nodes)
			if better(score, defence, winner) then
				winner = { nodes = nodes, count = count + cost, score = score, defence = defence }
			end
			return score, defence
		end
		local function step(fraction)
			progress = math.max(progress, 0.15 + 0.85 * math.sqrt((points - 1 + fraction) / budget))
			report(progress)
		end
		if not trees[points] then
			local trials, seen = { }, { }
			local limit = prefetch and math.min(points + 11, budget) or points
			for size = points, limit do
				local base = retained[math.min(best.count, budget - size)]
				local tree = { alternatives(spec, base.nodes, best.nodes, eligible, roots, size, function() step(0) end) }
				trees[size] = tree
				if prefetch then queuePaths(spec, base, tree, powers, seen, trials) end
			end
			if prefetch then prefetch(trials, function(p) step(p * 0.7) end) end
		end
		tryBranches(spec, retained[count], false, trees[points], points, powers, consider, step, batch)
		trees[points] = nil
		step(1)
	end
	if batch then
		batch()
	end
	return winner
end

-- A score is valid only for this build, stat and invocation. Include the
-- exact node IDs: identical modifiers can behave differently near jewels.
local function cachedEvaluator(evaluate, parallel)
	local cache, ready = { }, { }
	local function keyOf(nodes)
		local ids = { }
		for node in pairs(nodes) do
			ids[#ids + 1] = node.id
		end
		table.sort(ids)
		return table.concat(ids, ",")
	end
	-- Prefetch only the calculator output. Visiting plans in the original
	-- order preserves side effects, ties and the order of subsequent searches.
	local function prefetch(trials, report)
		if #trials < 32 then return end
		local jobs, keys, seen = { }, { }, { }
		for _, nodes in ipairs(trials) do
			local key = keyOf(nodes)
			if not cache[key] and not ready[key] and not seen[key] then
				jobs[#jobs + 1] = nodes
				keys[#jobs], seen[key] = key, true
			end
		end
		if #jobs >= 32 then
			local scores = parallel(jobs, report)
			for index, key in ipairs(keys) do ready[key] = scores[index] end
		end
	end
	local function get(nodes)
		local key = keyOf(nodes)
		local entry = cache[key]
		if not entry then
			local score, defence = evaluate(nodes, ready[key])
			entry = { score, defence }
			cache[key] = entry
			ready[key] = nil
		end
		return entry[1], entry[2]
	end
	return get, parallel and prefetch
end

local function search(spec, children, parents, total, budget, evaluate, checkpoint, previous, reference, parallel)
	-- A custom range can exceed the number of reachable passives.
	budget = math.min(budget, total)
	if budget <= 0 then
		return { }, 0
	end
	local prefetch
	evaluate, prefetch = cachedEvaluator(evaluate, parallel)
	-- Track a second starting plan using only the top 12 or 4 estimates per
	-- cost. Refining a different starting point can lead to a better result.
	local shortlist = budget <= 15 and 12 or 4
	local limit = planLimit(budget)
	-- The phase boundaries below only control the progress bar. Refinement
	-- accounts for a larger share of the work as the budget grows.
	local planEnd = math.min(0.10, budget / 1000)
	-- Only the initial refill uses four points. Later exchanges can use the full budget.
	local localPoints = 4
	local searchEnd = budget > 1 and (reference and 0.85 or 0.33) or 1
	local refineEnd = budget > localPoints and 0.75 * searchEnd or searchEnd
	local scoreEnd = planEnd + (refineEnd * 0.93 - planEnd) * limit / (limit + budget / 4)

	-- Standalone scores are only estimates. Score the actual combinations with
	-- PoB's calculator so interacting passives can change the winning allocation.
	local plans = makePlans(spec, children, budget, function(processed)
		checkpoint(planEnd * processed / total)
	end)
	prefetchPlans(plans, budget, prefetch, function(p) checkpoint(planEnd + (scoreEnd - planEnd) * p) end)
	local best = { score = 0, defence = 0, nodes = { }, count = 0 }
	local narrow = best
	local function wins(candidate, other)
		return better(candidate.score, candidate.defence, other) or (other.count > 0 and candidate.count > other.count
			and candidate.score == other.score and candidate.defence == other.defence)
	end
	for cost, list in ipairs(plans) do
		for index, plan in ipairs(list) do
			local nodes = { }
			collect(plan, nodes)
			local score, defence = evaluate(nodes)
			local candidate = { score = score, defence = defence, nodes = nodes, count = cost }
			if wins(candidate, best) then
				best = candidate
			end
			if index <= shortlist and wins(candidate, narrow) then
				narrow = candidate
			end
			checkpoint(planEnd + (scoreEnd - planEnd) * ((cost - 1 + index / #list) / #plans))
		end
	end
	local roots = children[spec]
	local function improve(plan, links, from, to, prior)
		local function report(progress)
			checkpoint(from + (to - from) * progress)
		end
		local function tryRoutes(start)
			local changed = false
			-- A new connection can expose another shortcut. Limit each round to four scans.
			for pass = 0, 3 do
				if not reroute(plan, spec, links, evaluate, report, start + 0.005 * pass) then
					break
				end
				changed = true
			end
			return changed
		end
		tryRoutes(0)
		refine(plan, budget, links, roots, evaluate, report, 0.02, 0.97, prefetch)
		local changed = prior and reconsider(plan, prior, budget, links, roots, evaluate)
		-- Swaps can open a better route between two branches. Rebuild the
		-- parent links from the selected nodes before trying whole paths again.
		connected(plan.nodes, plan.count, roots, links)
		if tryRoutes(0.97) or changed then
			refine(plan, budget, links, roots, evaluate, report, 0.99, 1, prefetch)
		end
	end
	-- A wider shortlist can have a better initial winner but a worse local
	-- optimum. If the starting plans differ, finish both before comparing.
	if narrow ~= best and narrow.count > 0 then
		local middle = (scoreEnd + refineEnd) / 2
		improve(narrow, copyTable(parents, true), scoreEnd, middle)
		improve(best, parents, middle, refineEnd, previous)
		if better(narrow.score, narrow.defence, best) then
			best = narrow
		end
	else
		improve(best, parents, scoreEnd, refineEnd, previous)
	end
	if best.count > localPoints and refill(best, spec, parents, roots, localPoints, evaluate, function(progress)
		checkpoint(refineEnd + (0.96 * searchEnd - refineEnd) * progress)
	end, prefetch) then
		refine(best, budget, parents, roots, evaluate, checkpoint, 0.96 * searchEnd, searchEnd, prefetch)
	end
	-- In All mode, CalcsTab can supply a full search from the class start.
	-- Reuse it if the remaining nodes score higher on the current build, or
	-- tie at the same cost. That plan has already gone through exchange.
	if reference and reconsider(best, reference, budget, parents, roots, evaluate) then
		return best.nodes, best.count
	end
	-- An exchange can unlock new routes or change the value of other stats.
	-- Search again after a gain, retaining the best completed proposal.
	local progress = searchEnd
	while budget > 1 and total > best.count do
		local finish = progress + (1 - progress) / 3
		local split = progress + 0.90 * (finish - progress)
		local winner = exchange(best, spec, budget, parents, roots, evaluate, function(p)
			checkpoint(progress + (split - progress) * p)
		end, prefetch)
		if winner == best then
			break
		end
		refine(winner, budget, parents, roots, evaluate, checkpoint, split, finish, prefetch)
		best = winner
		progress = finish
	end
	return best.nodes, best.count
end

local routes = LoadModule("Modules/PassiveRoutes")

-- Treat every valid first step as adjacent to a single, free starting node.
-- Remotely allocated nodes can be destinations but cannot extend a route.
local function connectRequired(spec, parents, roots, budget, required, checkpoint, visit)
	local root = { id = -1 }
	local links, paid, targets = { [root] = roots }, { }, { }
	for node, parent in pairs(parents) do
		paid[node] = true
		local list = parent == spec and { root } or { }
		if not isRemote(node) then
			for _, other in ipairs(node.linked) do
				if parents[other] and not isRemote(other) then list[#list + 1] = other end
			end
		end
		links[node] = list
		if required[node.id] then targets[#targets + 1] = node end
	end
	return routes.required({ root = root, links = links, travel = paid }, { [root] = true }, budget, targets, checkpoint,
		function(seed, cost, changes, report)
			seed[root] = nil
			visit(seed, cost, report)
		end)
end

-- Removing a connector first can disconnect a required branch. Try
-- inserting its replacement first, including bridges between two clusters.
local function swapConnector(plan, seed, required, parents, roots, evaluate, report)
	local first, bridges = { }, { }
	for _, node in ipairs(roots) do first[node] = true end
	for _, node in ipairs(adjacent(plan.nodes, parents, roots)) do
		local links = first[node] and 1 or 0
		for _, other in ipairs(node.linked) do
			if plan.nodes[other] and not isRemote(other) then links = links + 1 end
		end
		if links >= 2 and not isRemote(node) then bridges[#bridges + 1] = node end
	end
	local refund, add
	for _, node in ipairs(sortedNodes(seed)) do
		if plan.nodes[node] and not required[node.id] then
			plan.nodes[node] = nil
			for _, other in ipairs(bridges) do
				plan.nodes[other] = true
				if connected(plan.nodes, plan.count, roots) then
					local score, defence = evaluate(plan.nodes)
					if better(score, defence, plan) then
						plan.score, plan.defence = score, defence
						refund, add = node, other
					end
				end
				plan.nodes[other] = nil
				report(0.99)
			end
			plan.nodes[node] = true
		end
	end
	if refund then
		plan.nodes[refund], plan.nodes[add] = nil, true
	end
end

return function(spec, granted, budget, evaluate, checkpoint, previous, reference, excluded, required, parallel)
	local children, parents, total, needsDetour = getBranches(spec, granted, budget, excluded)
	if needsDetour then
		-- An excluded parent breaks PoB's default path. Reuse the exchange
		-- search to find reachable alternatives without changing the live tree.
		local reachable
		reachable, parents, children = alternatives(spec, { }, { }, parents, children[spec], budget, function() checkpoint(0) end)
		total = #reachable
	end
	if not required or budget <= 0 then
		return search(spec, children, parents, total, budget, evaluate, checkpoint, previous, reference, parallel)
	end

	-- Reserve the cheapest connection before shortlisting stat gains. Even a
	-- zero-value or detrimental requirement must survive every refund pass.
	local roots, winner = children[spec], nil
	local function complete(seed, cost, report)
		local base, tie = evaluate(seed)
		local function combine(extra)
			local nodes = copyTable(seed, true)
			for node in pairs(extra) do nodes[node] = true end
			return nodes
		end
		local function gain(extra, raw)
			local primary, defence = evaluate(combine(extra), raw)
			return primary - base, defence - tie
		end
		local function batch(trials, progress)
			local combined = { }
			for i, trial in ipairs(trials) do combined[i] = combine(trial) end
			return parallel(combined, progress)
		end
		local nodes, count = copyTable(seed, true), cost
		if cost < budget then
			local queue, links, branches = alternatives(spec, seed, seed, parents, roots, budget - cost, function() report(0) end)
			local extra, used = search(spec, branches, links, #queue, budget - cost, gain, function(p) report(0.9 * p) end, nil, nil, parallel and batch)
			nodes, count = combine(extra), cost + used
		end
		local score, defence = evaluate(nodes)
		local candidate = { nodes = nodes, count = count, score = score, defence = defence }

		-- Let the route change too, provided it still contains the selected
		-- requirements. A direct path can be worse than one via another cluster.
		local function keepTargets(trial)
			for id in pairs(required) do
				local target = spec.nodes[id]
				if seed[target] and not trial[target] then return -math.huge, 0 end
			end
			return evaluate(trial)
		end
		local links = copyTable(parents, true)
		connected(candidate.nodes, count, roots, links)
		reroute(candidate, spec, links, keepTargets, report, 0.9)
		refine(candidate, budget, links, roots, keepTargets, report, 0.91, 0.99)
		swapConnector(candidate, seed, required, parents, roots, evaluate, report)
		if not winner or better(candidate.score, candidate.defence, winner) then winner = candidate end
	end
	if spec.connectRequired then
		spec.connectRequired(complete)
	else
		connectRequired(spec, parents, roots, budget, required, checkpoint, complete)
	end
	if winner then return winner.nodes, winner.count end
	return search(spec, children, parents, total, budget, evaluate, checkpoint, previous, reference, parallel)
end
