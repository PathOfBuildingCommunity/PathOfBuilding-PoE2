describe("Defence in Offence/Defence", function()
	local base = {
		CombinedDPS = 100, Life = 3000, LifeUnreserved = 3000, Armour = 0, Evasion = 5000,
		EnergyShield = 0, LifeRegenRecovery = 0, EnergyShieldRegenRecovery = 0,
		FireResist = 70, EffectiveAverageBlockChance = 40, BlockEffect = 100,
	}
	local function score(changes)
		local after = setmetatable(changes, { __index = base })
		local _, defence, tie = common.classes.CalcsTab:CalculateCombinedOffDefStat(after, base)
		return defence, tie
	end

	it("keeps the existing weights and only favours existing layers on ties", function()
		local armour, newLayer = score({ Armour = 1000 })
		local evasion, existing = score({ Evasion = 6000 })
		assert.are.equal(0.1, armour)
		assert.are.equal(armour, evasion)
		assert.is_true(existing > newLayer)
		assert.are.equal(0.1, score({ EnergyShield = 300 }))
		assert.are.equal(0.1, score({ LifeUnreserved = 3300 }))
	end)

	it("uses capped resistances, effective block and usable recoup", function()
		assert.are.equal(0, score({ FireResistOverCap = 10 }))
		assert.are.near(0.4 / 3 * 5 / 30, score({ FireResist = 75 }), 1e-9)
		assert.are.near(5 / 60, score({ EffectiveAverageBlockChance = 45 }), 1e-9)
		assert.are.near(-20 / 60, score({ BlockEffect = 50 }), 1e-9)
		assert.are.equal(0.05, score({ LifeRecoupPerSecond = 5, ManaRecoupPerSecond = 7, EnergyShieldRecoupPerSecond = 9 }))
		assert.are.equal(0, score({ LifeRecoupPerSecond = 5, CannotGainLife = true }))
	end)

	it("scores recoup speed and damage taken from mana even in the fast calculator", function()
		newBuild()
		local function output(text)
			build.configTab.input.customMods = text
			build.configTab:BuildModList()
			build.buildFlag = true
			runCallback("OnFrame")
			runCallback("OnFrame")
			local calc = build.calcsTab:GetMiscCalculator()
			return calc({ }, false, nil, true)
		end
		local mods = "8% of Damage taken Recouped as Mana\n8% of Damage taken Recouped as Life\n"
		local before = output(mods)
		local after = output(mods .. "20% of Damage is taken from Mana before Life\n25% increased speed of Recoup Effects")
		assert.are.equal(0, before.DefensiveManaRecoup)
		assert.are.near(1.25, after.DefensiveManaRecoup, 1e-9)
		local _, defence = build.calcsTab:CalculateCombinedOffDefStat(after, before)
		assert.are.near(0.015, defence, 1e-9)
	end)

	it("keeps DPS first and breaks equal defence ties in Show Best", function()
		local function passive(id, stats)
			local n = { id = id, linked = { }, power = { }, stats = stats }
			n.path = { n }
			return n
		end
		local a = passive(1, { Armour = 1000 })
		local b = passive(2, { Evasion = 6000 })
		local spec = { nodes = { a, b } }
		local function calc(override)
			local node = next(override.addNodes)
			return node and setmetatable(node.stats, { __index = base }) or base
		end
		local tab = setmetatable({
			build = { spec = spec }, nodePowerMaxDepth = 1,
			miscCalculator = { calc, base }, mainEnv = { grantedPassives = { } },
		}, common.classes.CalcsTab)
		local best = { }
		tab:BuildBestPassives(best)
		assert.is_true(best.nodes[b])
		a.stats.CombinedDPS = 101
		tab:BuildBestPassives(best)
		assert.is_true(best.nodes[a])
	end)
end)

describe("Reallocate offensive and defensive passives", function()
	local optimize = LoadModule("Modules/OptimizeTree")
	local spec, root, env
	local function node(parent, offence, defence, allocated, kind)
		local n = { id = #spec.nodes + 1, type = kind or "Normal", linked = { },
			alloc = allocated, offence = offence, defence = defence }
		spec.nodes[n.id] = n
		if allocated then spec.allocNodes[n.id] = n end
		if parent then
			table.insert(parent.linked, n)
			table.insert(n.linked, parent)
		end
		return n
	end
	local function run(mode, excluded, required)
		return optimize(spec, env, function() end, mode, excluded, required)
	end
	before_each(function()
		local calcs = { }
		function calcs:GetMiscCalculator()
			return function(override) return override end
		end
		function calcs:CalculateCombinedOffDefStat(override)
			local o, d = 0, 0
			for n in pairs(override.removeNodes) do o, d = o - n.offence, d - n.defence end
			for n in pairs(override.addNodes or { }) do o, d = o + n.offence, d + n.defence end
			return o, d, 0
		end
		spec = { nodes = { }, allocNodes = { }, hashOverrides = { }, ignoredNodes = { }, build = { calcsTab = calcs } }
		env = { grantedPassives = { }, radiusJewelList = { } }
		root = node(nil, 0, 0, true, "ClassStart")
	end)

	it("follows allocated small neighbours for mixed passives and defaults to Offense", function()
		local small = node(root, 0, 2, true)
		local mixed = node(small, 2, 1, true, "Notable")
		local isolated = node(root, 1, 1, true, "Notable")
		node(isolated, 0, 1, false)
		local attack = node(root, 10, 0, false)
		local guard = node(root, 0, 10, false)
		local off, def = run("Offense"), run("Defense")
		assert.is_true(off.remove[isolated] and off.add[attack])
		assert.is_nil(off.remove[mixed])
		assert.is_true(def.remove[mixed] and def.add[guard])
		assert.is_nil(def.remove[isolated])
		local excluded = { [attack.id] = true, [guard.id] = true }
		assert.is_nil(run("Offense", excluded))
		assert.is_nil(run("Defense", excluded))
	end)

	it("protects allocated requirements and accepts a loss to satisfy another one", function()
		local held = node(root, 1, 0, true)
		local old = node(root, 10, 0, true)
		local guard = node(root, 0, 5, true)
		local target = node(root, 0, 0, false)
		local required = { [held.id] = true, [target.id] = true }
		local attack = run("Offense", nil, required)
		assert.is_true(attack.remove[old] and attack.add[target])
		assert.is_nil(attack.remove[held])
		assert.are.equal(-10, attack.gain)
		local defense = run("Defense", nil, required)
		assert.is_true(defense.remove[guard] and defense.add[target])
		assert.are.equal(-5, defense.gain)
		required[guard.id] = true
		assert.is_nil(run("Defense", nil, required))
	end)

	it("scores equal-cost routes to a protected branch with no spare points", function()
		local a = node(root, 1, 0, true)
		local b = node(a, 1, 0, true)
		local locked = node(b, 4, 0, true)
		node(locked, 1, 0, true)
		local target = node(locked, 3, 0, false)
		local alt = node(node(root, 7, 0, false), 1, 0, false)
		table.insert(alt.linked, locked)
		table.insert(locked.linked, alt)
		local plan = run("Offense", nil, { [locked.id] = true, [target.id] = true })
		assert.is_true(plan.add[alt] and plan.add[target] and plan.remove[a] and plan.remove[b])
		assert.are.equal(8, plan.gain)
	end)

	it("protects travel, other roles, sockets and weapon set anchors", function()
		local travel = node(root, 7, 0, true)
		travel.isAttribute = true
		local anchor = node(travel, 1, 0, true)
		node(anchor, 1, 0, true).allocMode = 1
		node(travel, 0, 5, true)
		node(travel, 0, 0, true, "Socket")
		local replace = node(anchor, 1, 0, true)
		local blocked = node(root, 100, 0, false)
		blocked.isAttribute = true
		node(blocked, 200, 0, false)
		local good = node(travel, 2, 0, false)
		local result = run("Offense")
		assert.are.equal(1, result.count)
		assert.is_true(result.add[good] and result.remove[replace])
		assert.is_nil(run("Defense"))
		good.offence = 1
		assert.is_nil(run("Offense"))
	end)

	it("can reconnect a fixed branch through a better minor at the same cost", function()
		local old = node(root, 1, 0, true)
		local fixed = node(old, 0, 5, true)
		local better = node(root, 2, 0, false)
		table.insert(better.linked, fixed)
		table.insert(fixed.linked, better)
		local plan = run("Offense")
		assert.is_true(plan.remove[old] and plan.add[better])
		assert.is_nil(plan.remove[fixed])
	end)

	it("can move a neutral minor leading to a notable but keeps unrelated utility", function()
		local old = node(root, 0, 0, true)
		local goal = node(old, 4, 0, true, "Notable")
		local utility = node(root, 0, 0, true)
		local new = node(root, 0, 0, false)
		local better = node(new, 6, 0, false, "Notable")
		local plan = run("Offense")
		assert.is_true(plan.remove[old] and plan.remove[goal])
		assert.is_true(plan.add[new] and plan.add[better])
		assert.is_nil(plan.remove[utility])
		assert.is_nil(run("Offense", { [new.id] = true }))
	end)

	it("rejects disconnected swaps even if an alternate connection exists", function()
		local old = node(root, 1, 0, true)
		local fixed = node(old, 0, 5, true)
		local side = node(root, 2, 0, true)
		local detour = node(root, 0, 0, false)
		table.insert(detour.linked, fixed)
		table.insert(fixed.linked, detour)
		local good = node(root, 10, 0, false)
		local plan = run("Offense")
		assert.is_true(plan.add[good] and plan.remove[side])
		assert.is_nil(plan.remove[old])
	end)

	it("previews, cancels, applies and undoes both modes on a Sorceress", function()
		newBuild()
		local s, tab = build.spec, build.treeTab
		s:SelectClass(s.tree.classNameMap.Sorceress)
		build.skillsTab:PasteSocketGroup("Ice Nova 10/0 1")
		s.attributeIndex = 3
		s:AllocNode(s.nodes[48821])
		s:AllocNode(s.nodes[15408])
		s:ResetUndo()
		local function refresh()
			build.buildFlag = true
			runCallback("OnFrame")
			runCallback("OnFrame")
		end
		refresh()
		local count, original = s:CountAllocNodes(), { }
		for id, n in pairs(s.allocNodes) do original[id] = n.dn end
		assert.are.equal("^7Optimize:", tab.controls.optimizeLabel:GetProperty("label"))
		assert.are.equal("Pathing", tab.controls.optimizeTree:GetProperty("label"))
		assert.are.equal("Offense", tab.controls.optimizeOffense:GetProperty("label"))
		assert.are.equal("Defense", tab.controls.optimizeDefense:GetProperty("label"))
		for _, width in ipairs({ 640, 712, 768, 1280, 1608, 2248 }) do
			tab:Draw({ x = 0, y = 0, width = width, height = 900 }, { })
			for _, row in ipairs({
				{ "reset", "versionText", "versionSelect" },
				{ "treeSearch", "optimizeLabel", "optimizeTree", "optimizeOffense", "optimizeDefense" },
			}) do
				local previous
				for _, name in ipairs(row) do
					local control = tab.controls[name]
					local x, y = control:GetPos()
					if previous then
						local px, py = previous:GetPos()
						assert.is_true(px + previous:GetSize() < x and math.abs(py - y) < 5)
					end
					assert.is_true(x + control:GetSize() <= width)
					previous = control
				end
			end
		end
		tab.controls.optimizeOffense:Click()
		s:AddUndoState()
		tab:UpdateTravelSearch()
		assert.is_nil(tab.travel)
		for _, mode in ipairs({ "Offense", "Defense" }) do
			local button = tab.controls["optimize"..mode]
			button:Click()
			assert.are.equal("Cancel 0%", button:GetProperty("label"))
			button:Click()
			assert.is_nil(tab.travel)
			button:Click()
			-- Force frame-budget yields even when the headless clock is fixed.
			local originalTime, now = GetTime, 0
			_G.GetTime = function() now = now + 8 return now end
			local ok, err = pcall(function()
				local previous = 0
				while tab.travel and not tab.travel.plan do
					local label = button:GetProperty("label")
					local value = tonumber(label:match("^Cancel (%d+)%%$"))
					assert.is_true(value >= previous and value < 100)
					assert.is_true(DrawStringWidth(16, "VAR", label) < button.width)
					previous = value
					tab:UpdateTravelSearch()
				end
				assert.is_true(previous > 0)
			end)
			_G.GetTime = originalTime
			assert(ok, err)
			assert.are.equal("Apply", button:GetProperty("label"))
			-- A right-click invalidates Apply immediately, even with the heatmap off.
			local blocked = next(tab.travel.plan.add)
			tab:ToggleSearchExclusion(blocked.id)
			assert.are.equal("Cancel 0%", button:GetProperty("label"))
			while tab.travel.thread do tab:UpdateTravelSearch() end
			assert.is_falsy(tab.travel.plan and tab.travel.plan.add[blocked])
			tab:ToggleSearchExclusion(blocked.id)
			while tab.travel.thread do tab:UpdateTravelSearch() end
			assert.is_nil(tab.travel.excluded)
			assert.are.equal("Apply", button:GetProperty("label"))
			local plan = tab.travel.plan
			local calc, baseOutput = build.calcsTab:GetMiscCalculator()
			local expected = calc({ addNodes = plan.add, removeNodes = plan.remove })
			button.tooltipFunc(new("Tooltip"):Tooltip())
			for node in pairs(plan.add) do assert.is_falsy(node.alloc or node.isAttribute) end
			for node in pairs(plan.remove) do assert.is_true(node.alloc and not node.isAttribute) end
			button:Click()
			refresh()
			assert.are.equal(count, s:CountAllocNodes())
			local _, actual = build.calcsTab:GetMiscCalculator()
			local o, d = build.calcsTab:CalculateCombinedOffDefStat(actual, baseOutput)
			assert.are.near(plan.gain, mode == "Offense" and o or d, 1e-9)
			assert.are.near(expected.CombinedDPS, actual.CombinedDPS, 1e-9)
			for id, name in pairs(original) do
				if s.nodes[id].isAttribute then assert.are.equal(name, s.allocNodes[id].dn) end
			end
			s:Undo()
			refresh()
			for id, name in pairs(original) do assert.are.equal(name, s.allocNodes[id].dn) end
		end
	end)
end)
