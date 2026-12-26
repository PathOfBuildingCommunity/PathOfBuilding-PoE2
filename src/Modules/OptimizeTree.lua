-- Reconnect the player's chosen passives using fewer ordinary attribute nodes.
-- Search on node sets only. Nothing here changes the spec or the undo stack.
local optimizeAllocation = LoadModule("Modules/OptimizeAllocation")
local routes = LoadModule("Modules/PassiveRoutes")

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

return function(spec, env, checkpoint, mode, excluded, required)
	local root, original, travel, minor, links, eligible = graph(spec, env, mode, excluded)
	if not root then return end
	if mode then
		return optimizeAllocation(spec.build.calcsTab, mode, checkpoint, {
			root = root, original = original, links = links, eligible = eligible, junctions = routes.junctions, required = required,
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
	if initial == 0 and not required then return end
	local paths = {
		root = root, links = links, original = original, travel = travel,
		minor = minor, counts = counts, bonuses = bonuses,
	}
	local targets = { }
	for id in pairs(required or { }) do
		local node = spec.nodes[id]
		if original[node] then
			locked[node] = true
		elseif links[node] then
			targets[#targets + 1] = node
		end
	end
	local best, cost, changes
	local selected = routes.required(paths, locked, initial, targets, function() checkpoint() end, function(plan, paid, added)
		if not best or paid < cost or paid == cost and added < changes then
			best, cost, changes = plan, paid, added
		end
	end)
	if not selected then
		best, cost = routes.shortest(paths, locked, initial, checkpoint)
	end
	if not best then return end
	local add, remove = { }, { }
	for node in pairs(original) do if not best[node] then remove[node] = true end end
	for node in pairs(best) do if not original[node] then add[node] = true end end
	return { add = add, remove = remove, saved = initial - cost, required = required }
end
