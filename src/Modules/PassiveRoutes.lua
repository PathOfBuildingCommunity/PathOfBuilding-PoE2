-- Find minimum-cost connected sets for Pathing and required-node previews.
-- Costs count ordinary travel in Pathing and every unfixed passive in the
-- other searches. The caller supplies only legal links for the current mode.
local routes = { }

local function sorted(set)
	local list = { }
	for node in pairs(set) do
		list[#list + 1] = node
	end
	table.sort(list, function(a, b) return a.id < b.id end)
	return list
end

-- Find unavoidable junctions with a depth-first traversal from the class.
-- If a child's subtree contains a required node and cannot reach an ancestor
-- of its parent without going through that parent, the parent is mandatory.
function routes.junctions(root, links, blocked, chosen)
	local order, low, forced, index = { }, { }, { }, 0
	local function visit(node, parent)
		index = index + 1
		order[node], low[node] = index, index
		local required = chosen[node]
		for _, other in ipairs(links[node]) do
			if not blocked[other] and other ~= parent then
				if order[other] then
					low[node] = math.min(low[node], order[other])
				else
					if visit(other, node) then
						if low[other] >= order[node] then forced[node] = true end
						required = true
					end
					low[node] = math.min(low[node], low[other])
				end
			end
		end
		return required
	end
	visit(root)
	return forced, order
end

-- Lower bound by directed cuts. Orient any solution towards the class start.
-- Each extra travel node pays one point on its link to its parent. Treat all
-- small bonuses as free here, even if a real solution cannot take them all.
-- Grow a region from each required node along free links. If it cannot reach
-- the start, every solution must pay for at least one link leaving the region.
-- Make ALL those exits free before counting another point. This prevents
-- double counting, even when several branches use the same path.
local function lowerBound(root, links, travel, chosen, blocked, required, limit, checkpoint)
	local free, pending, queue = { }, { }, { }
	local points, smallest = 0, nil
	for _, node in ipairs(required) do
		if node ~= root then
			pending[node] = true
			queue[#queue + 1] = node
		end
	end
	for i, start in ipairs(queue) do
		if i % 16 == 0 then checkpoint() end
		if pending[start] then
			pending[start] = nil
			local seen, region, border = { [start] = true }, { start }, { }
			for _, node in ipairs(region) do
				local pay = travel[node] and not chosen[node]
				local outside = false
				for _, other in ipairs(links[node]) do
					if not seen[other] and not blocked[other] then
						if pay and not (free[node] and free[node][other]) then
							outside = true
						else
							seen[other] = true
							region[#region + 1] = other
						end
					end
				end
				if outside then border[#border + 1] = node end
				if seen[root] then break end
			end
			if not seen[root] then
				points = points + 1
				if points >= limit then return limit end
				-- Some neighbours may have been reached later from inside the region.
				local cut = { }
				for _, node in ipairs(border) do
					local exits = free[node] or { }
					local added = false
					for _, other in ipairs(links[node]) do
						if not seen[other] and not blocked[other] then
							exits[other] = true
							added = true
						end
					end
					if added then
						free[node] = exits
						cut[#cut + 1] = node
					end
				end
				if #cut == 0 then return limit end
				if not smallest or #cut < #smallest then smallest = cut end
				-- Grow the merged region again after the other branches get a turn.
				for _, node in ipairs(region) do pending[node] = nil end
				pending[start] = true
				queue[#queue + 1] = start
			end
		end
	end
	return points, smallest, free
end

-- Starting at the class, follow the above links in reverse. Each layer costs
-- one point beyond the lower bound. No solution below the limit can reach
-- the first unaffordable layer, so exclude it and check for new forced nodes.
local function excludeDistant(root, links, travel, chosen, blocked, free, limit)
	local queue, seen = { root }, { [root] = true }
	for distance = 1, limit do
		local nextLayer = { }
		for _, node in ipairs(queue) do
			for _, other in ipairs(links[node]) do
				if not seen[other] and not blocked[other] then
					if chosen[other] or not travel[other] or (free[other] and free[other][node]) then
						seen[other] = true
						queue[#queue + 1] = other
					else
						nextLayer[other] = true
					end
				end
			end
		end
		queue = { }
		for node in pairs(nextLayer) do
			if not seen[node] then
				seen[node] = true
				queue[#queue + 1] = node
				if distance == limit then blocked[node] = true end
			end
		end
		if #queue == 0 then return false end
	end
	return true
end

-- With all paid cuts resolved, the free paths may still require incompatible
-- bonuses. Connect the component with the fewest exits first. A single
-- connected component still needs an exit if some bonuses are missing.
local function nextChoices(links, chosen, blocked, required, missing)
	local seen, smallest = { }, nil
	for _, start in ipairs(required) do
		if not seen[start] then
			local group, exits, adjacent = { start }, { }, { }
			seen[start] = true
			for _, node in ipairs(group) do
				for _, other in ipairs(links[node]) do
					if not seen[other] and not blocked[other] then
						if chosen[other] then
							seen[other] = true
							group[#group + 1] = other
						elseif not adjacent[other] then
							adjacent[other] = true
							exits[#exits + 1] = other
						end
					end
				end
			end
			if #group == #required and missing == 0 then return nil end
			if not smallest or #exits < #smallest then smallest = exits end
		end
	end
	return smallest
end

-- A loose budget (e.g. All) is a poor bound for connecting two nearby
-- passives. Grow from the connected free nodes to the nearest target each
-- time. One target is exact, several give an upper bound for the search.
local function initialRoute(graph, chosen, budget)
	local route, remaining, cost = { [graph.root] = true }, 0, 0
	local start = { graph.root }
	for _, node in ipairs(start) do
		for _, other in ipairs(graph.links[node]) do
			if not route[other] and not graph.travel[other] then
				route[other] = true
				start[#start + 1] = other
			end
		end
	end
	for node in pairs(chosen) do
		if not route[node] then
			if not graph.travel[node] then return end -- disconnected fixed islands
			remaining = remaining + 1
		end
	end
	while remaining > 0 do
		local parents, queue, target = { }, { }, nil
		for _, node in ipairs(start) do queue[#queue + 1] = node end
		for _, node in ipairs(queue) do
			if chosen[node] and not route[node] then
				target = node
				break
			end
			for _, other in ipairs(graph.links[node]) do
				if not route[other] and not parents[other] then
					parents[other] = node
					queue[#queue + 1] = other
				end
			end
		end
		if not target then return end
		while not route[target] do
			cost = cost + 1
			if cost > budget then return end
			route[target] = true
			start[#start + 1] = target
			target = parents[target]
		end
		remaining = remaining - 1
	end
	return route, cost
end

local function shortest(graph, locked, budget, checkpoint, requestedCount)
	local root, links, travel, minor = graph.root, graph.links, graph.travel, graph.minor or { }
	local original = graph.original or locked
	local counts, bonuses = graph.counts or { }, graph.bonuses or 0
	-- A newly required passive can justify an equal-cost reroute.
	local best, cost, changes = nil, budget + (requestedCount and 1 or 0), 0
	if not graph.original then
		local route, price = initialRoute(graph, locked, budget)
		if route then
			best, cost = route, price
			if requestedCount == 1 then return best, cost, 0 end
		end
	end
	local nodes = sorted(links)
	local function preferExisting(a, b)
		if travel[a] ~= travel[b] then return not travel[a] end
		if original[a] ~= original[b] then return original[a] == true end
		return a.id < b.id
	end

	-- Branch and bound. Minimise travel first, then minimise the number of
	-- new allocations. The original tree wins every tie at its current cost.
	local function compareTies(added)
		return graph.original and added < changes or graph.scoreFull and cost == budget
	end
	local function search(chosen, blocked)
		local required, paid, added, missing, limit, changed
		repeat
			checkpoint()
			required, paid, added, missing = { }, 0, 0, bonuses
			local need = copyTable(counts, true)
			for _, node in ipairs(nodes) do
				if chosen[node] then
					required[#required + 1] = node
					if not original[node] then added = added + 1 end
					if travel[node] then
						paid = paid + 1
					elseif minor[node] then
						local key = minor[node]
						need[key] = need[key] - 1
						if need[key] < 0 then return end
						missing = missing - 1
					end
				end
			end
			limit = cost + (compareTies(added) and 1 or 0)
			if paid >= limit then return end
			for _, node in ipairs(nodes) do
				if not chosen[node] and (need[minor[node]] == 0 or travel[node] and paid + 1 >= limit) then
					blocked[node] = true
				end
			end
			local forced, reachable = routes.junctions(root, links, blocked, chosen)
			for _, node in ipairs(required) do if not reachable[node] then return end end

			-- At equal cost we must replace every unreachable original node
			-- beyond the points saved. Use this to rule out unnecessary edits.
			local replacements = cost - budget
			for node in pairs(original) do
				if not reachable[node] then replacements = replacements + 1 end
			end
			if graph.original and replacements >= changes then limit = cost end
			if paid >= limit then return end

			-- All reachable copies of a bonus are mandatory if just enough remain.
			local available = { }
			for node in pairs(reachable) do
				local key = minor[node]
				if key and not chosen[node] then available[key] = (available[key] or 0) + 1 end
			end
			for key, count in pairs(need) do
				if (available[key] or 0) < count then return end
			end
			changed = false
			for node in pairs(reachable) do
				local key = minor[node]
				if not chosen[node] and (forced[node] or key and need[key] == available[key]) then
					chosen[node] = true
					changed = true
				end
			end
		until not changed

		local extra, choices, free = lowerBound(root, links, travel, chosen, blocked, required, limit - paid, checkpoint)
		if paid + extra >= limit then return end
		if extra > 0 and excludeDistant(root, links, travel, chosen, blocked, free, limit - paid - extra) then
			return search(chosen, blocked)
		end
		choices = choices or nextChoices(links, chosen, blocked, required, missing)
		if not choices then
			-- Fixed branches can have several equally short connections.
			-- With no points left, score each complete swap directly.
			if graph.scoreFull and paid == budget then graph.scoreFull(chosen) end
			best, cost, changes = chosen, paid, added
			return
		end

		-- Every completion needs at least one of these nodes. Partition by
		-- the first one it uses, without restricting how many others it takes.
		table.sort(choices, preferExisting)
		for _, node in ipairs(choices) do
			local branch = copyTable(chosen, true)
			branch[node] = true
			search(branch, copyTable(blocked, true))
			if paid + extra > cost or paid + extra == cost and not compareTies(added) then return end
			blocked[node] = true
		end
	end

	search(locked, { })
	return best, cost, changes
end

-- Try larger subsets first. Once any subset fits, still compare all others
-- of that size using the actual objective. No numeric DPS bonus can outweigh
-- a required node, and an impossible request never blocks the other ones.
function routes.required(graph, locked, budget, targets, checkpoint, visit)
	local found, requestedCount = false, nil
	local chosen = copyTable(locked, true)
	local function selectTargets(first, remaining, paid, progress, span)
		checkpoint(progress)
		if remaining == 0 then
			local plan, cost, changes = shortest(graph, copyTable(chosen, true), budget, function()
				checkpoint(progress)
			end, requestedCount)
			if plan then
				found = true
				visit(plan, cost, changes, function(p) checkpoint(progress + span * p) end)
			end
			return
		end
		local step = span / (#targets - first - remaining + 2)
		for index = first, #targets - remaining + 1 do
			local node = targets[index]
			local used = paid + (graph.travel[node] and 1 or 0)
			if used <= budget then
				chosen[node] = true
				selectTargets(index + 1, remaining - 1, used, progress, step)
				chosen[node] = nil
			end
			progress = progress + step
		end
	end
	table.sort(targets, function(a, b) return a.id < b.id end)
	for count = math.min(#targets, budget + (graph.bonuses or 0)), 1, -1 do
		requestedCount = count
		selectTargets(1, count, 0, 0, 1)
		if found then return true end
	end
	return false
end

routes.shortest = shortest
return routes
