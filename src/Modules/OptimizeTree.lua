-- Reconnect the player's chosen passives using fewer ordinary attribute nodes.
-- Search on node sets only. Nothing here changes the spec or the undo stack.
local optimizeAllocation = LoadModule("Modules/OptimizeAllocation")
local function sorted(set)
	local list = { }
	for node in pairs(set) do
		list[#list + 1] = node
	end
	table.sort(list, function(a, b) return a.id < b.id end)
	return list
end

-- Keep the component connected to the active class. Remote allocations and
-- weapon-specific branches stay where they are, including their attachment points.
local function graph(spec, env, mode, excluded)
	local root
	for _, node in pairs(spec.allocNodes) do
		if node.type == "ClassStart" then
			root = node
			break
		end
	end
	if not root then return end
	local function ordinary(node)
		return not node.ascendancyName and not node.isFreeAllocate and (node.allocMode or 0) == 0
	end
	local original, queue = { [root] = true }, { root }
	for _, node in ipairs(queue) do
		for _, other in ipairs(node.linked) do
			if other.alloc and ordinary(other) and not original[other] then
				original[other] = true
				queue[#queue + 1] = other
			end
		end
	end
	local locked = { }
	for _, node in ipairs(queue) do
		for _, other in ipairs(node.linked) do
			if other.alloc and not original[other] then
				locked[node] = true
			end
		end
	end
	local travel, minor, wanted, eligible = { }, { }, { }, { }
	local function classify(node)
		-- Remove excluded candidates before building links so they cannot
		-- connect two branches or substitute for an equivalent small passive.
		if excluded and excluded[node.id] and not node.alloc then return end
		if node.type ~= "Normal" and not (mode and (node.type == "Notable" or node.type == "Keystone")) then return end
		if locked[node] or not ordinary(node) or node.id >= 65536
			or (node.alloc and not original[node]) or env.grantedPassives[node.id] or node.isGrantedPassive
			or node.isMultipleChoice or node.isMultipleChoiceOption or node.isMultipleChoiceVariant
			or node.isJewelSocket or node.containJewelSocket or node.unlockConstraint or node.variantRequirement
			or node.conqueredBy or (node.intuitiveLeapLikesAffecting and node.intuitiveLeapLikesAffecting[1])
			or spec.ignoredNodes[node.id] then
			return
		end
		if mode then
			if not node.isAttribute and not spec.hashOverrides[node.id] then eligible[node] = true end
		elseif node.isAttribute then
			local override = spec.hashOverrides[node.id]
			if not override or override.dn == "Strength" or override.dn == "Dexterity" or override.dn == "Intelligence" then
				travel[node] = true
			end
		elseif node.modKey and node.modKey ~= "" and not spec.hashOverrides[node.id] then
			-- Compare both the parsed modifiers and their complete wording. Two
			-- identical passives in different jewel radii may not have the same effect.
			local key = node.modKey .. "\n" .. table.concat(node.sd, "\n")
			for i, radius in ipairs(env.radiusJewelList) do
				if radius.nodes[node.id] then key = key .. "|" .. i end
			end
			minor[node] = key
			if original[node] then wanted[key] = true end
		end
	end
	for _, node in pairs(spec.nodes) do classify(node) end
	local links = { }
	for _, node in pairs(spec.nodes) do
		if original[node] or travel[node] or wanted[minor[node]] or eligible[node] then
			links[node] = { }
		end
	end
	for node, list in pairs(links) do
		for _, other in ipairs(node.linked) do
			if links[other] then list[#list + 1] = other end
		end
		table.sort(list, function(a, b)
			if original[a] ~= original[b] then return original[a] == true end
			return a.id < b.id
		end)
	end
	return root, original, travel, minor, links, eligible
end

-- Find unavoidable junctions with a depth-first traversal from the class.
-- If a child's subtree contains a required node and cannot reach an ancestor
-- of its parent without going through that parent, the parent is mandatory.
local function junctions(root, links, blocked, chosen)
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

return function(spec, env, checkpoint, mode, excluded)
	local root, original, travel, minor, links, eligible = graph(spec, env, mode, excluded)
	if not root then return end
	if mode then
		return optimizeAllocation(spec.build.calcsTab, mode, checkpoint, {
			root = root, original = original, links = links, eligible = eligible, junctions = junctions,
		})
	end
	local locked, counts, initial, bonuses = { }, { }, 0, 0
	for node in pairs(original) do
		local key = minor[node]
		if travel[node] then
			initial = initial + 1
		elseif key then
			counts[key] = (counts[key] or 0) + 1
			bonuses = bonuses + 1
		else
			locked[node] = true
		end
	end
	if initial == 0 then return end
	local nodes = sorted(links)
	local best, cost, changes = original, initial, 0
	local function preferExisting(a, b)
		if travel[a] ~= travel[b] then return not travel[a] end
		if original[a] ~= original[b] then return original[a] == true end
		return a.id < b.id
	end

	-- Branch and bound. Minimise travel first, then minimise the number of
	-- new allocations. The original tree wins every tie at its current cost.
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
			limit = cost + (added < changes and 1 or 0)
			if paid >= limit then return end
			for _, node in ipairs(nodes) do
				if not chosen[node] and (need[minor[node]] == 0 or travel[node] and paid + 1 >= limit) then
					blocked[node] = true
				end
			end
			local forced, reachable = junctions(root, links, blocked, chosen)
			for _, node in ipairs(required) do if not reachable[node] then return end end

			-- At equal cost we must replace every unreachable original node
			-- beyond the points saved. Use this to rule out unnecessary edits.
			local replacements = cost - initial
			for node in pairs(original) do
				if not reachable[node] then replacements = replacements + 1 end
			end
			if replacements >= changes then limit = cost end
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
			if paid + extra > cost or paid + extra == cost and added >= changes then return end
			blocked[node] = true
		end
	end

	search(locked, { })
	if cost == initial then return end
	local add, remove = { }, { }
	for node in pairs(original) do if not best[node] then remove[node] = true end end
	for node in pairs(best) do if not original[node] then add[node] = true end end
	return { add = add, remove = remove, saved = initial - cost }
end
