-- Ascendancy notables handled by Modules/Ascendancy.lua and the related calc changes.
describe("Ascendancies", function()
	local function esc(s)
		return (tostring(s):gsub("&", "&amp;"):gsub("<", "&lt;"):gsub(">", "&gt;"):gsub('"', "&quot;"))
	end

	-- Nodes from the class start through the Ascendancy start to the target node.
	local function pathTo(tree, id)
		local target = assert(tree.nodes[id])
		local info = assert(tree.ascendNameMap[target.ascendancyName])
		local start = info.ascendClass.startNodeId
		local todo, prev = { start }, { [start] = true }
		local i = 1
		while todo[i] and not prev[id] do
			for _, nextId in ipairs(tree.nodes[todo[i]].linkedId or {}) do
				if tree.nodes[nextId].ascendancyName == target.ascendancyName and not prev[nextId] then
					prev[nextId] = todo[i]
					table.insert(todo, nextId)
				end
			end
			i = i + 1
		end
		assert(prev[id], "unreachable "..target.dn)
		local nodes = { info.class.startNodeId }
		local cur = id
		while cur ~= true do
			table.insert(nodes, 2, cur)
			cur = prev[cur]
		end
		return nodes, info
	end

	-- Loads a level 80 build with the node allocated, one main skill and optional items/second skill.
	-- opts: config, skill, statSet, items = { { slot, raw, active } }, extra (skill id, not in Full DPS)
	local function evaluate(id, opts)
		opts = opts or {}
		local tree = build.spec.tree
		local nodes, info = pathTo(tree, id)
		local classId, ascendId
		for cid, class in pairs(tree.classes) do
			for aid, asc in pairs(class.classes or {}) do
				if asc.name == info.ascendClass.name then classId, ascendId = cid, aid end
			end
		end
		local t = { '<?xml version="1.0" encoding="UTF-8"?>\n<PathOfBuilding2>\n' }
		local function w(s) t[#t + 1] = s end
		w(string.format('<Build level="80" targetVersion="0_1" className="%s" ascendClassName="%s" mainSocketGroup="1" characterLevelAutoMode="false" viewMode="CALCS"/>\n',
			esc(info.class.name), esc(info.ascendClass.name)))
		w(string.format('<Tree activeSpec="1"><Spec treeVersion="%s" classId="%d" ascendClassId="%d" secondaryAscendClassId="0" nodes="%s" masteryEffects=""/></Tree>\n',
			latestTreeVersion, classId, ascendId, table.concat(nodes, ",")))
		w('<Items activeItemSet="1">\n')
		for i, item in ipairs(opts.items or {}) do
			w(string.format('<Item id="%d">\n%s\n</Item>\n', i, esc(item.raw)))
		end
		w('<ItemSet id="1" useSecondWeaponSet="false">\n')
		for i, item in ipairs(opts.items or {}) do
			w(string.format('<Slot name="%s" itemId="%d"%s/>\n', esc(item.slot), i, item.active and ' active="true"' or ""))
		end
		w('</ItemSet>\n</Items>\n<Skills activeSkillSet="1" sortGemsByDPS="true"><SkillSet id="1">\n')
		local skill = opts.skill or "FireballPlayer"
		local statSet = opts.statSet and string.format('<StatSetIndex grantedEffect="%s" index="%d"/><StatSetCalcsIndex grantedEffect="%s" index="%d"/>',
			skill, opts.statSet, skill, opts.statSet) or ""
		w(string.format('<Skill enabled="true" includeInFullDPS="true" mainActiveSkill="1"><Gem skillId="%s" level="18" quality="0" enabled="true" count="1">%s</Gem></Skill>\n', skill, statSet))
		if opts.extra then
			w(string.format('<Skill enabled="true" includeInFullDPS="false" mainActiveSkill="1"><Gem skillId="%s" level="1" quality="0" enabled="true" count="1"/></Skill>\n', opts.extra))
		end
		w('</SkillSet></Skills>\n<Config activeConfigSet="1"><ConfigSet id="1">\n')
		for k, v in pairs(opts.config or {}) do
			local kind = type(v) == "boolean" and "boolean" or type(v) == "number" and "number" or "string"
			w(string.format('<Input name="%s" %s="%s"/>\n', esc(k), kind, esc(v)))
		end
		w('</ConfigSet></Config>\n</PathOfBuilding2>\n')
		loadBuildFromXML(table.concat(t), "Ascendancy test")
		assert.is_true(build.spec.allocNodes[id] ~= nil, "allocation failed "..id)
		return build.calcsTab.mainOutput, build.calcsTab.mainEnv
	end

	before_each(function()
		newBuild()
	end)

	it("allocates and evaluates every selectable Ascendancy notable", function()
		local count = 0
		for id, node in pairs(build.spec.tree.nodes) do
			-- Blank Warband slots only take an effect chosen on the parent node.
			local placeholder = node.variantRequirement and not node.variantRequirement.effectId
			if node.ascendancyName and node.sd and not node.isAscendancyStart and not placeholder then
				local out = evaluate(id)
				assert.is_true(out.Life > 0, node.dn)
				assert.is_true(out.AverageHit == out.AverageHit, node.dn.." has NaN damage")
				count = count + 1
			end
		end
		assert.is_true(count > 400)
	end)

	it("Covenants grant 10% more of their damage type at gem level 1", function()
		local cases = {
			{ "CovenantOfBeidatPlayer", "FireballPlayer", nil, "TotalDPS" },
			{ "CovenantOfGhorrPlayer", "EssenceDrainPlayer", 2, "TotalDot" },
			{ "CovenantOfKtashPlayer", "SummonInfernalHoundPlayer", nil, "FullDPS" },
		}
		for _, c in ipairs(cases) do
			local before = evaluate(17754, { skill = c[2], statSet = c[3] })[c[4]]
			local after = evaluate(17754, { skill = c[2], statSet = c[3], extra = c[1] })[c[4]]
			assert.is_true(before > 0, c[1])
			-- Hit damage is rounded per hit, which moves small hits by about 1%.
			assert.are.near(1.1, after / before, 0.015)
		end
		-- Ghorr only affects damage over time.
		local hit = evaluate(17754, { skill = "EssenceDrainPlayer", statSet = 1 }).TotalDPS
		assert.are.near(hit, evaluate(17754, { skill = "EssenceDrainPlayer", statSet = 1, extra = "CovenantOfGhorrPlayer" }).TotalDPS, 0.0001)
		local _, env = evaluate(17754, { skill = "SummonInfernalHoundPlayer", extra = "CovenantOfKtashPlayer" })
		assert.are.near(1.1, env.minion.modDB:More(nil, "Damage"), 0.0001)
	end)

	it("Enduring Elixirs reports recovery overwritten by early flask reuse", function()
		-- Ultimate Life Flask lasts 3 seconds.
		local items = { { slot = "Flask 1", active = true, raw = "Rarity: NORMAL\nUltimate Life Flask" } }
		local out = evaluate(41619, { items = items })
		assert.are.near(3, out.AscFlaskTime, 0.0001)
		assert.is_nil(out.AscFlaskLost)
		out = evaluate(41619, { items = items, config = { ascFlaskInterval = 2000 } })
		assert.are.near(2, out.AscFlaskTime, 0.0001)
		assert.are.near(1, out.AscFlaskLost, 0.0001)
		out = evaluate(41619, { items = items, config = { ascFlaskInterval = 5000 } })
		assert.are.near(3, out.AscFlaskTime, 0.0001)
		assert.is_true((out.AscFlaskLost or 0) == 0)
	end)

	it("Loyal Pack summons three Infernal Hounds", function()
		local single = evaluate(17754, { skill = "SummonInfernalHoundPlayer" })
		assert.are.equals(1, single.ActiveMinionLimit)
		local singleDPS = single.FullDPS
		local pack = evaluate(10694, { skill = "SummonInfernalHoundPlayer" })
		assert.are.equals(3, pack.ActiveMinionLimit)
		assert.are.near(3 * singleDPS, pack.FullDPS, 0.01)
	end)

	it("Queen's Procession scales with Swarm's Advance stacks", function()
		local ring = { { slot = "Ring 1", raw = "Rarity: RARE\nTest Ring\nIron Ring\n--------\nAdds 100 to 150 Physical Damage to Attacks" } }
		local base = evaluate(38813, { skill = "QueensProcessionReservationPlayer", items = ring, config = { ascSwarmAdvance = 0 } }).AverageHit
		local stacked = evaluate(38813, { skill = "QueensProcessionReservationPlayer", items = ring, config = { ascSwarmAdvance = 50 } }).AverageHit
		assert.is_true(base > 0)
		-- 50 stacks double the hit, give or take rounding.
		assert.are.near(2, stacked / base, 0.02)
	end)

	it("Pyromantic Pact costs more mana for more damage", function()
		local low = evaluate(34419, { config = { pactManaPercent = 0 } })
		local high = evaluate(34419, { config = { pactHighMana = true } })
		assert.is_true(high.ManaCost > low.ManaCost)
		assert.is_true(high.AverageHit > low.AverageHit)
	end)

	it("Price of Power adds damage per removable Power Charge", function()
		local without = evaluate(2516).AverageHit
		local with = evaluate(2516, { config = { usePowerCharges = true } })
		assert.are.equals(3, with.RemovablePowerCharges)
		assert.is_true(with.AverageHit > without)
	end)
end)
