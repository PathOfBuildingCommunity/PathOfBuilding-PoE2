describe("CompareTab damage gap", function()
	local snapshot = LoadModule("Classes/CompareSnapshot")
	local gap = LoadModule("Classes/CompareDamageGap")

	before_each(function()
		newBuild()
		build.skillsTab:PasteSocketGroup("Spark 10/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		build.skillsTab.socketGroupList[build.mainSocketGroup].includeInFullDPS = true
		build.buildFlag = true
		runCallback("OnFrame")
	end)

	local function clone(source)
		return new("CompareEntry"):CompareEntry(snapshot.xml(source), "Target")
	end

	local function row(rows, label)
		for _, value in ipairs(rows) do
			if value.label == label then return value end
		end
		assert.fail("Missing step " .. label)
	end

	it("measures cumulative effects and leaves both inputs and calculation caches intact", function()
		local target = clone(build)
		local items = target.itemsTab
		local item = new("Item"):Item("Rarity: Rare\nLight Loop\nGold Ring\nImplicits: 0\n30% increased Lightning Damage")
		items:AddItem(item, true)
		items.slots["Ring 1"]:SetSelItemId(item.id)
		items:PopulateSlots()
		target.skillsTab.socketGroupList[target.mainSocketGroup].gemList[1].level = 15
		target.configTab.input.enemyLightningResist = 10
		target.configTab:BuildModList()
		target:Rebuild()

		local cache, env = GlobalCache.cachedData, build.calcsTab.mainEnv
		local raw, mods = item.raw, item.explicitModLines
		local current, other = snapshot.sections(build), snapshot.sections(target)
		local steps = gap.analyse(build.compareTab, target)
		assert.is_not_nil(steps)
		for _, metric in ipairs({ "CombinedDPS", "FullDPS" }) do
			local rows, delta = gap.rows(steps, metric)
			assert.is_true(row(rows, "Configuration").change > 0)
			assert.is_true(row(rows, "Gear").change > 0)
			assert.are.equal(0, row(rows, "Passive tree + jewels").change)
			assert.is_true(row(rows, "Skills + supports").change > 0)
			local total = 0
			for _, change in ipairs(rows) do total = total + (change.change or 0) end
			assert.is_true(math.abs(total - delta) < 0.00001)
			assert.are.equal(target.calcsTab.mainOutput[metric] - build.calcsTab.mainOutput[metric], delta)
		end
		assert.are.equal(cache, GlobalCache.cachedData)
		assert.are.equal(env, build.calcsTab.mainEnv)
		assert.are.equal(raw, item.raw)
		assert.are.equal(mods, item.explicitModLines)
		assert.same(current, snapshot.sections(build))
		assert.same(other, snapshot.sections(target))
	end)

	it("counts tree jewels with the passive tree even when both inventories use the same item ID", function()
		build.spec:AllocNode(build.spec.nodes[60735])
		local items = build.itemsTab
		local jewel = new("Item"):Item("Rarity: Rare\nBlue Stone\nSapphire\nImplicits: 0\n30% increased Lightning Damage")
		items:AddItem(jewel, true)
		items.slots["Jewel 60735"]:SetSelItemId(jewel.id)
		items:PopulateSlots()
		build.buildFlag = true
		runCallback("OnFrame")
		local target = clone(build)
		local other = new("Item"):Item("Rarity: Rare\nOther Stone\nSapphire\nImplicits: 0\n10% increased Lightning Damage")
		other.id = jewel.id
		target.itemsTab:AddItem(other, true)
		target.itemsTab:PopulateSlots()
		target:Rebuild()

		local steps = gap.analyse(build.compareTab, target)
		local rows = gap.rows(steps, "CombinedDPS")
		assert.are.equal(0, row(rows, "Gear").change)
		assert.is_true(row(rows, "Passive tree + jewels").change < 0)
		assert.are.equal(0, row(rows, "Level + remaining").change)
	end)

	it("supports temporary builds and switching DPS metrics without applying edits", function()
		local primary = clone(build)
		local target = clone(primary)
		local popup = gap.open({ primaryBuild = primary }, target)
		local view = { x = 0, y = 0, width = 1920, height = 1080 }
		popup:Draw(view)
		assert.are.equal("FullDPS", popup.controls.metric.list[1].key)
		popup.controls.metric:SetSel(2)
		popup:Draw(view)
		popup.controls.close:Click()
		assert.are.equal(primary.calcsTab.mainOutput.CombinedDPS, target.calcsTab.mainOutput.CombinedDPS)
	end)

	it("omits percentages when starting from zero", function()
		local rows, delta, percent = gap.rows({
			{ label = "Current", stats = { CombinedDPS = 0 } },
			{ label = "Isolated copy", stats = { CombinedDPS = 0 } },
			{ label = "Gear", stats = { CombinedDPS = 20 } },
		}, "CombinedDPS")
		assert.are.equal(20, delta)
		assert.is_nil(percent)
		assert.is_nil(row(rows, "Gear").percent)
	end)

	it("restores shared state after a failed calculation", function()
		local cache, assignments = GlobalCache.cachedData, GlobalGemAssignments
		local radius, maxRadius = data.jewelRadius, data.maxJewelRadius
		local temporary = { MAIN = {}, CALCS = {}, CALCULATOR = {} }
		local ok, err = snapshot.run(function()
			assert.are.equal(temporary, GlobalCache.cachedData)
			assert.is_false(assignments == GlobalGemAssignments)
			data.jewelRadius, data.maxJewelRadius = {}, -1
			error("intentional calculation error")
		end, temporary)
		assert.is_false(ok)
		assert.is_truthy(err:find("intentional calculation error"))
		assert.are.equal(cache, GlobalCache.cachedData)
		assert.are.equal(assignments, GlobalGemAssignments)
		assert.are.equal(radius, data.jewelRadius)
		assert.are.equal(maxRadius, data.maxJewelRadius)
	end)
end)
