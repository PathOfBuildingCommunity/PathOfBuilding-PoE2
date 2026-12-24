describe("Optimize tree", function()
	local optimize = LoadModule("Modules/OptimizeTree")
	local spec, env, start
	local function node(kind, label, allocated)
		local n = {
			id = #spec.nodes + 1, type = kind, alloc = allocated ~= false,
			linked = { }, modKey = label or "", sd = { label },
		}
		spec.nodes[n.id] = n
		if n.alloc then spec.allocNodes[n.id] = n end
		return n
	end
	local function travel(allocated)
		local n = node("Normal", nil, allocated)
		n.isAttribute = true
		return n
	end
	local function link(...)
		local path = { ... }
		for i = 2, #path do
			local a, b = path[i-1], path[i]
			table.insert(a.linked, b)
			table.insert(b.linked, a)
		end
	end
	local function search(excluded, required)
		return optimize(spec, env, function() end, nil, excluded, required)
	end
	before_each(function()
		spec = { nodes = { }, allocNodes = { }, hashOverrides = { }, ignoredNodes = { } }
		env = { grantedPassives = { }, radiusJewelList = { } }
		start = node("ClassStart")
	end)

	it("locks required travel and only accepts a zero-saving reroute for a new requirement", function()
		local old, replacement, goal = travel(), travel(false), node("Notable")
		link(start, old, goal)
		link(start, replacement, goal)
		assert.is_nil(search())
		local required = { [replacement.id] = true }
		local plan = search(nil, required)
		assert.are.equal(0, plan.saved)
		assert.is_true(plan.add[replacement] and plan.remove[old])
		required[old.id] = true
		assert.is_nil(search(nil, required))
	end)

	it("keeps locked destinations and shares a new junction between branches", function()
		local a, b, c = node("Notable"), node("Keystone"), node("Socket")
		local joint = travel(false)
		for _, destination in ipairs({ a, b, c }) do
			link(start, travel(), travel(), destination)
			link(joint, destination)
		end
		link(start, joint)
		local plan = search()
		assert.are.equal(5, plan.saved)
		assert.is_true(plan.add[joint])
		assert.is_false(joint.alloc)
		assert.is_nil(search({ [joint.id] = true }))
		for n in pairs(plan.remove) do
			assert.is_true(n.isAttribute)
			assert.is_true(n.alloc)
		end
	end)

	it("can move a whole chain to the other side without losing any minor bonus", function()
		local goal = node("Notable")
		local a, b = node("Normal", "cast"), node("Normal", "cold")
		local x, y = node("Normal", "cold", false), node("Normal", "cast", false)
		link(start, travel(), travel(), a, b, goal)
		link(start, x, y, goal)
		local plan = search()
		assert.are.equal(2, plan.saved)
		assert.is_true(plan.remove[a] and plan.remove[b] and plan.add[x] and plan.add[y])
		assert.is_nil(search({ [x.id] = true }))
	end)

	it("can move disconnected minor bonuses together to eliminate a travel point", function()
		local goal = node("Notable")
		local old = travel()
		local a, b = node("Normal", "cast"), node("Normal", "cold")
		local x, y = node("Normal", "cast", false), node("Normal", "cold", false)
		link(start, old, goal)
		link(start, a)
		link(start, b)
		-- Neither swap alone connects the goal without the attribute node.
		link(start, x, y, goal)
		local plan = search()
		assert.are.equal(1, plan.saved)
		assert.is_true(plan.remove[old] and plan.remove[a] and plan.remove[b])
		assert.is_true(plan.add[x] and plan.add[y])
	end)

	it("prefers fewer changes between equally short routes", function()
		local goal, extra = node("Notable"), travel()
		local middle = travel()
		link(start, travel(false), goal)
		link(start, middle, goal)
		link(start, extra)
		local plan = search()
		assert.are.equal(1, plan.saved)
		assert.is_true(plan.remove[extra])
		assert.is_nil(next(plan.add))
	end)

	it("colours both sides of a reroute up to the shared endpoint", function()
		newBuild()
		local s, tab = build.spec, build.treeTab
		s:SelectClass(s.tree.classNameMap.Sorceress)
		local root, children = nil, { }
		for _, node in ipairs(s.nodes[next(s.allocNodes)].linked) do
			if node.type == "Normal" then
				root = node.id
				for _, other in ipairs(node.linked) do
					if other.type == "Normal" then table.insert(children, other) end
				end
				break
			end
		end
		local a, b = unpack(children)
		s.attributeIndex = 1
		s:AllocNode(a)
		build.buildFlag = true
		runCallback("OnFrame")
		runCallback("OnFrame")
		local viewer = tab.viewer
		viewer.zoom, viewer.zoomX, viewer.zoomY = 0.65, 0, 0
		local function check(oldColour, newColour)
			viewer:Draw(build, { x = 0, y = 0, width = 1280, height = 720 }, { })
			local colours = { }
			for _, list in pairs(viewer.connectorQueue) do
				for i = 1, list.n do
					local c = list[i]
					if c.nodeId1 == root then colours[c.nodeId2] = c.colour end
					if c.nodeId2 == root then colours[c.nodeId1] = c.colour end
				end
			end
			assert.are.equal(oldColour, colours[a.id])
			assert.are.equal(newColour, colours[b.id])
		end
		tab.travel = { plan = { remove = { [a] = true }, add = { [b] = true } } }
		check("^xFF0000", "^x00FF00")
		tab.travel = nil
		check("^xFFFFFF", "^xFFFFFF")
	end)

	it("rejects different bonuses, different jewel effects and mismatched quantities", function()
		local goal = node("Notable")
		local a, b, c = node("Normal", "8%"), node("Normal", "6%", false), node("Normal", "8%", false)
		link(start, travel(), a, goal)
		link(start, b, goal)
		assert.is_nil(search())
		b.modKey = a.modKey
		assert.is_nil(search())
		b.sd = a.sd
		env.radiusJewelList = { { nodes = { [b.id] = true } } }
		assert.is_nil(search())
		env.radiusJewelList = { }
		b.linked, goal.linked = { start }, { a }
		link(b, c, goal)
		assert.is_nil(search())
	end)

	it("preserves weapon set anchors, remote allocations and special travel choices", function()
		local anchor, weapon, remote, special = travel(), travel(), travel(), travel()
		weapon.allocMode = 1
		remote.intuitiveLeapLikesAffecting = { start }
		spec.hashOverrides[special.id] = { dn = "Special effect" }
		link(start, anchor, weapon)
		link(start, special)
		assert.is_nil(search())
	end)

	it("does not offer an equal cost swap or use an unallocated notable as travel", function()
		local goal = node("Notable")
		link(start, travel(), travel(), goal)
		link(start, travel(false), travel(false), goal)
		link(start, node("Notable", nil, false), goal)
		assert.is_nil(search())
	end)

	it("previews a refund and supports cancelling and undoing the entire change", function()
		newBuild()
		local s, tab = build.spec, build.treeTab
		s:SelectClass(s.tree.classNameMap.Sorceress)
		local target
		for _, n in pairs(s.nodes) do
			if n.isAttribute and n.path and (not target or #n.path < #target.path) then target = n end
		end
		s.attributeIndex = 3
		s:AllocNode(target)
		s:ResetUndo()
		build.buildFlag = true
		runCallback("OnFrame")
		-- Automatic level selection can queue another calculation after allocating.
		runCallback("OnFrame")
		local before, attribute = s:CountAllocNodes(), target.dn
		local button = tab.controls.optimizeTree
		local function preview()
			button:Click()
			repeat tab:UpdateTravelSearch() until not tab.travel or tab.travel.plan
			assert.are.equal("Apply", button:GetProperty("label"))
			assert.are.equal(before, s:CountAllocNodes())
		end
		preview()
		tab:Draw({ x = 0, y = 0, width = 1280, height = 720 }, { { type = "KeyDown", key = "ESCAPE" } })
		assert.is_nil(tab.travel)
		preview()
		s:AddUndoState()
		button:Click()
		assert.are.equal(before, s:CountAllocNodes())
		preview()
		local saved = tab.travel.plan.saved
		button:Click()
		assert.are.equal(before - saved, s:CountAllocNodes())
		assert.is_nil(s.hashOverrides[target.id])
		s:Undo()
		assert.are.equal(before, s:CountAllocNodes())
		assert.are.equal(attribute, s.nodes[target.id].dn)
		s:Redo()
		assert.are.equal(before - saved, s:CountAllocNodes())
	end)
end)
