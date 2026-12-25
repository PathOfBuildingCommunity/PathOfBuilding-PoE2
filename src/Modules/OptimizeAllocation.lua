-- Optimise one role at the current point cost. All calculations below are
-- overrides on the current build. Only ApplyTravelPlan edits the live spec.
local findBestPassives = LoadModule("Modules/BestPassives")
local routes = LoadModule("Modules/PassiveRoutes")
local epsilon = 1e-9

-- Measure a passive in context, including its interactions with other passives.
-- Only unambiguous, allocated small neighbours vote on a mixed node. Resolving
-- them in a separate pass keeps the result independent of iteration order.
local function classify(graph, calculate, allocated, checkpoint)
	local roles, mixed = { }, { }
	for i, node in ipairs(allocated) do
		if graph.eligible[node] then
			local offence, defence = calculate({ [node] = true })
			if offence < -epsilon and defence < -epsilon then
				mixed[node] = true
			elseif offence < -epsilon then
				roles[node] = "Offense"
			elseif defence < -epsilon then
				roles[node] = "Defense"
			end
		end
		checkpoint(i / #allocated)
	end
	for node in pairs(mixed) do
		local votes = 0
		for _, other in ipairs(graph.links[node]) do
			if other.type == "Normal" and not mixed[other] then
				if roles[other] == "Defense" then votes = votes + 1 end
				if roles[other] == "Offense" then votes = votes - 1 end
			end
		end
		roles[node] = votes > 0 and "Defense" or "Offense"
	end
	return roles
end

-- Show Best starts from a virtual root. Build its paths outwards from the
-- fixed passives, leaving the real tree, heatmap and hover paths alone.
local function branches(graph, fixed, budget)
	local spec, queue, copies = { nodes = { } }, { }, { }
	for node in pairs(fixed) do queue[#queue + 1] = node end
	local fixedCount = #queue
	table.sort(queue, function(a, b) return a.id < b.id end)
	for _, node in ipairs(queue) do
		local parent = copies[node]
		if not parent or #parent.path < budget then
			for _, other in ipairs(graph.links[node]) do
				if not fixed[other] and not copies[other] then
					local proxy = { id = other.id, live = other, linked = { } }
					proxy.path = { proxy }
					if parent then
						for _, step in ipairs(parent.path) do table.insert(proxy.path, step) end
					end
					copies[other], spec.nodes[other.id] = proxy, proxy
					queue[#queue + 1] = other
				end
			end
		end
	end
	for node, proxy in pairs(copies) do
		for _, other in ipairs(graph.links[node]) do
			if copies[other] then table.insert(proxy.linked, copies[other]) end
		end
	end
	return spec, copies, queue, fixedCount
end

-- Two fixed branches may have been connected through a refunded passive.
-- A full candidate must reconnect every branch to the actual class start.
local function connected(graph, remove, add)
	local seen, queue = { [graph.root] = true }, { graph.root }
	for _, node in ipairs(queue) do
		for _, other in ipairs(graph.links[node]) do
			if not seen[other] and (add[other] or graph.original[other] and not remove[other]) then
				seen[other] = true
				queue[#queue + 1] = other
			end
		end
	end
	for node in pairs(graph.original) do
		if not remove[node] and not seen[node] then return false end
	end
	for node in pairs(add) do if not seen[node] then return false end end
	return true
end

-- For equal-cost swaps every fixed island has to remain connected to
-- the class. Solve on the live links before translating back to proxies.
local function connectRequired(graph, fixed, copies, budget, checkpoint, complete, evaluate)
	local paid, targets = { }, { }
	for node in pairs(copies) do
		paid[node] = true
		if graph.required[node.id] then targets[#targets + 1] = node end
	end
	-- Nodes beyond the budget cannot connect the fixed set for free.
	local links = { }
	for node, neighbours in pairs(graph.links) do
		if fixed[node] or paid[node] then
			local list = { }
			for _, other in ipairs(neighbours) do
				if fixed[other] or paid[other] then list[#list + 1] = other end
			end
			links[node] = list
		end
	end
	if #targets == 0 then return end
	local function toProxies(plan)
		local seed = { }
		for node in pairs(plan) do
			if copies[node] then seed[copies[node]] = true end
		end
		return seed
	end
	local paths = { root = graph.root, links = links, travel = paid }
	paths.scoreFull = function(plan) evaluate(toProxies(plan)) end
	return routes.required(paths, fixed, budget, targets, checkpoint, function(plan, cost, changes, report)
		complete(toProxies(plan), cost, report)
	end)
end

local function wins(candidate, tie, best, bestTie)
	return not best or candidate.included > best.included or candidate.included == best.included and
		(candidate.gain > best.gain or candidate.gain == best.gain and
			(tie > bestTie or tie == bestTie and candidate.count < best.count))
end

local function search(graph, fixed, mode, calculate, checkpoint, run)
	local movable, budget = { }, 0
	for node in pairs(graph.original) do
		if not fixed[node] then
			movable[node] = true
			budget = budget + 1
		end
	end
	if budget == 0 then return end
	local spec, copies, queue, fixedCount = branches(graph, fixed, budget)
	local previous = { }
	for node in pairs(movable) do previous[copies[node]] = true end

	-- Always compare to the original build, even after refunding the entire
	-- budget. Shift the search scores so that its empty plan has value zero.
	local function score(remove, add, raw)
		local offence, defence, reinforcement
		if raw then
			offence, defence, reinforcement = raw[1], raw[2], raw[3]
		else
			offence, defence, reinforcement = calculate(remove, add)
		end
		if mode == "Offense" then return offence, 0 end
		return defence, reinforcement
	end
	local empty, emptyTie = score(movable)
	local best, bestTie
	local function override(nodes)
		local add, remove, count, swaps, included = { }, { }, 0, 0, 0
		for proxy in pairs(nodes) do
			count = count + 1
			if not movable[proxy.live] then
				add[proxy.live] = true
				swaps = swaps + 1
				if graph.required and graph.required[proxy.id] then included = included + 1 end
			end
		end
		for node in pairs(movable) do
			if not nodes[copies[node]] then remove[node] = true end
		end
		if count == budget and not connected(graph, remove, add) then return end
		return add, remove, count, swaps, included
	end
	local function batch(trials, report)
		local jobs, indices, values = { }, { }, { }
		for i, nodes in ipairs(trials) do
			local add, remove = override(nodes)
			if add then
				jobs[#jobs + 1] = { override = { addNodes = add, removeNodes = remove } }
				indices[#jobs] = i
			end
		end
		local results = run(jobs, report)
		for i, index in ipairs(indices) do values[index] = results[i] end
		return values
	end
	local function evaluate(nodes, raw)
		local add, remove, count, swaps, included = override(nodes)
		if not add then return -1e20, 0 end
		local gain, tie = score(remove, add, raw)
		-- Show Best can prefer leaving points unspent. Retain the best legal
		-- equal-cost swap encountered during any stage of its search.
		if count == budget and swaps > 0 and (included > 0 or gain > epsilon) then
			local candidate = { mode = mode, add = add, remove = remove, saved = 0, gain = gain,
				count = swaps, included = included, required = graph.required }
			if wins(candidate, tie, best, bestTie) then best, bestTie = candidate, tie end
		end
		return gain - empty, tie - emptyTie
	end

	-- Score each reachable path as a whole. Its marginal gain seeds the
	-- shortlist even when the first few passives do little individually.
	local paths = { }
	for i = fixedCount + 1, #queue do
		local proxy = copies[queue[i]]
		local path = { }
		for _, step in ipairs(proxy.path) do path[step] = true end
		paths[i - fixedCount] = path
	end
	local scores = run and batch(paths, function(p) checkpoint(0.10 * p) end)
	for i = fixedCount + 1, #queue do
		local proxy = copies[queue[i]]
		local value, tie = evaluate(paths[i - fixedCount], scores and scores[i - fixedCount])
		local parent = proxy.path[2]
		proxy.value, proxy.tie = value, tie
		proxy.power = {
			singleStat = value - (parent and parent.value or 0),
			defence = tie - (parent and parent.tie or 0),
		}
		checkpoint(0.10 * (i - fixedCount) / (#queue - fixedCount))
	end
	-- Show Best reserves nearly half its range for optional extra rounds.
	-- Most swaps finish after the first exchange. Keep a smaller reserve
	-- here so these searches don't jump from half done straight to Apply.
	local function report(progress)
		local estimate = math.min(1.75 * progress, 0.90 + 0.10 * progress)
		checkpoint(0.10 + 0.90 * estimate)
	end
	if graph.required then
		spec.connectRequired = function(complete)
			return connectRequired(graph, fixed, copies, budget, report, complete, evaluate)
		end
	end
	findBestPassives(spec, { }, budget, evaluate, report, previous, nil, nil, graph.required, run and batch)
	return best, bestTie
end

return function(calcs, mode, checkpoint, graph)
	local calc, base = calcs:GetMiscCalculator()
	local function calculate(remove, add)
		checkpoint()
		local output = calc({ removeNodes = remove, addNodes = add }, false, nil, true)
		return calcs:CalculateCombinedOffDefStat(output, base)
	end
	local parent, queue = { [graph.root] = graph.root }, { graph.root }
	for _, node in ipairs(queue) do
		for _, other in ipairs(graph.links[node]) do
			if graph.original[other] and not parent[other] then
				parent[other] = node
				queue[#queue + 1] = other
			end
		end
	end
	-- Map classification and both optional search passes to one estimate.
	local function phase(start, size)
		return function(progress) checkpoint(start + size * progress) end
	end
	local roles = classify(graph, calculate, queue, phase(0, 0.03))
	-- A small passive with no measured effect may be the way into a
	-- cluster. Include it only when its whole branch serves this role.
	-- Standalone utility passives and other branches stay fixed.
	local fixed, children, protected = { }, { }, { }
	for i = #queue, 1, -1 do
		local node = queue[i]
		local connector = not roles[node] and graph.eligible[node] and node.type == "Normal"
			and children[node] and not protected[node]
		if graph.required and graph.required[node.id] or roles[node] ~= mode and not connector then fixed[node] = true end
		children[parent[node]] = true
		if fixed[node] or protected[node] then protected[parent[node]] = true end
	end
	-- Reuse the pathing search's articulation test to avoid spending search
	-- time on a passive no possible route can bypass.
	local mandatory = graph.junctions(graph.root, graph.links, { }, fixed)
	for node in pairs(mandatory) do fixed[node] = true end

	-- If the refunds separate fixed branches, disconnected combinations
	-- can crowd legal ones out of the shortlist. Also search with the
	-- original connections retained so ordinary leaf swaps still compete.
	local anchored, changed = { [graph.root] = true }, false
	for node in pairs(fixed) do
		local step = node
		while not anchored[step] do
			if not fixed[step] then changed = true end
			anchored[step] = true
			step = parent[step]
		end
	end
	-- Weight the two searches by the number of points each can move.
	local first, second = 0, 0
	for node in pairs(graph.original) do
		if not fixed[node] then first = first + 1 end
		if changed and not anchored[node] then second = second + 1 end
	end
	if first == 0 then return end
	local split = 0.03 + 0.97 * first / (first + second)
	local run = calcs.PassiveBatch and calcs:PassiveBatch(data.powerStatList[1])
	local best, tie = search(graph, fixed, mode, calculate, phase(0.03, split - 0.03), run)
	if second > 0 then
		local other, otherTie = search(graph, anchored, mode, calculate, phase(split, 1 - split), run)
		if other and wins(other, otherTie, best, tie) then return other end
	end
	return best
end
