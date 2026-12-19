describe("TestTrapShieldChannelTotemWording", function()
	local function recalc()
		build.configTab:BuildModList()
		build.modFlag = true
		build.buildFlag = true
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")
		return build.calcsTab.mainEnv
	end

	local function findNodeWithLine(pattern)
		for id, node in pairs(build.spec.tree.nodes) do
			for i, line in ipairs(node.sd or {}) do
				if line:match(pattern) then
					return id, node, i
				end
			end
		end
	end

	local function assertNodeParsed(pattern)
		local nodeId, node, index = findNodeWithLine(pattern)
		assert.is_not_nil(node)
		assert.is_not_nil(node.mods[index].list)
		assert.is_nil(node.mods[index].extra)
		return nodeId
	end

	before_each(function()
		newBuild()
		runCallback("OnFrame")
	end)

	it("parses Trap Limit as the active trap limit", function()
		local list, extra = modLib.parseMod("+1 to Trap Limit")
		assert.is_nil(extra)
		assert.are.equal(1, #list)
		assert.are.equal("ActiveTrapLimit", list[1].name)
		assert.are.equal("BASE", list[1].type)
		assert.are.equal(1, list[1].value)

		local nodeId = assertNodeParsed("^%+1 to Trap Limit$")
		local before = recalc().modDB:Sum("BASE", nil, "ActiveTrapLimit")
		build.spec.allocNodes[nodeId] = build.spec.nodes[nodeId]
		assert.are.equal(before + 1, recalc().modDB:Sum("BASE", nil, "ActiveTrapLimit"))
	end)

	it("parses Maximum Elemental Resistances while you have a Totem as maximum resistances", function()
		local list, extra = modLib.parseMod("+1% to Maximum Elemental Resistances while you have a Totem")
		assert.is_nil(extra)
		assert.are.equal(1, #list)
		assert.are.equal("ElementalResistMax", list[1].name)
		assert.are.equal("BASE", list[1].type)
		assert.are.equal(1, list[1].value)
		assert.are.equal("Condition", list[1][1].type)
		assert.are.equal("HaveTotem", list[1][1].var)

		assertNodeParsed("^%+1%% to Maximum Elemental Resistances while you have a Totem$")
	end)

	it("parses Mana Cost Efficiency of Channelling Skills as a channelling-only mod", function()
		local list, extra = modLib.parseMod("25% increased Mana Cost Efficiency of Channelling Skills")
		assert.is_nil(extra)
		assert.are.equal(1, #list)
		assert.are.equal("ManaCostEfficiency", list[1].name)
		assert.are.equal("INC", list[1].type)
		assert.are.equal(25, list[1].value)
		assert.are.equal("SkillType", list[1][1].type)
		assert.are.equal(SkillType.Channel, list[1][1].skillType)

		assertNodeParsed("Mana Cost Efficiency of Channelling Skills")
	end)

	it("parses Damage with Shield Skills as a shield-skill-only mod", function()
		local list, extra = modLib.parseMod("50% increased Damage with Shield Skills")
		assert.is_nil(extra)
		assert.are.equal(1, #list)
		assert.are.equal("Damage", list[1].name)
		assert.are.equal("INC", list[1].type)
		assert.are.equal(50, list[1].value)
		assert.are.equal("SkillType", list[1][1].type)
		assert.are.equal(SkillType.ShieldSkill, list[1][1].skillType)

		assertNodeParsed("^50%% increased Damage with Shield Skills$")
		assertNodeParsed("Damage with Shield Skills per 2%% Chance to Block")
	end)
end)
