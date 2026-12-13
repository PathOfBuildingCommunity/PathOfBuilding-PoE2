describe("TestTotemCostAndBleedWording", function()
	local function recalc()
		build.configTab:BuildModList()
		build.modFlag = true
		build.buildFlag = true
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")
		return build.calcsTab.mainOutput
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

	before_each(function()
		newBuild()
		runCallback("OnFrame")
	end)

	it("parses Mana Cost Efficiency of Skills used by Totems as a totem-only mod", function()
		local list, extra = modLib.parseMod("12% increased Mana Cost Efficiency of Skills used by Totems")
		assert.is_nil(extra)
		assert.are.equal(1, #list)
		assert.are.equal("ManaCostEfficiency", list[1].name)
		assert.are.equal("INC", list[1].type)
		assert.are.equal(12, list[1].value)
		assert.are.equal(KeywordFlag.Totem, list[1].keywordFlags)

		local _, node, index = findNodeWithLine("Mana Cost Efficiency of Skills used by Totems")
		assert.is_not_nil(node)
		assert.is_not_nil(node.mods[index].list)
		assert.is_nil(node.mods[index].extra)
	end)

	it("makes Unaffected by Bleeding remove the bleed effect on you", function()
		local list, extra = modLib.parseMod("Unaffected by Bleeding")
		assert.is_nil(extra)
		assert.are.equal(1, #list)
		assert.are.equal("SelfBleedEffect", list[1].name)
		assert.are.equal("MORE", list[1].type)
		assert.are.equal(-100, list[1].value)

		local nodeId, node, index = findNodeWithLine("^Unaffected by Bleeding$")
		assert.is_not_nil(node)
		assert.is_nil(node.mods[index].extra)

		assert.are.equal(100, recalc().SelfBleedEffect)
		build.spec.allocNodes[nodeId] = build.spec.nodes[nodeId]
		assert.are.equal(0, recalc().SelfBleedEffect)
	end)
end)
